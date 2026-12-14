use std::convert::TryFrom;
use std::fmt::{Debug, Formatter};
use std::hash::Hasher;
use std::mem::{ManuallyDrop, MaybeUninit};
use std::ops::Deref;
use std::pin::Pin;
use std::ptr::NonNull;
use std::sync::atomic::{AtomicI32, AtomicPtr, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use crate::arena::{is_ref_in_arena, is_slice_in_arena};
use crate::atn::atn_config_set::{
    ATNConfigSet, ConfigSet, LexerATNConfigSet, MutableConfigSet, MutableLexerATNConfigSet,
};
use crate::atn::atn_simulator::IATNSimulator;
use crate::atn::atn_state::{ATNStateRef, ATNStateType, StarLoopEntryState};
use crate::atn::lexer_action::LexerAction;
use crate::atn::lexer_action_executor::LexerActionExecutor;
use crate::atn::prediction_context::NoopHasherBuilder;
use crate::atn::semantic_context::SemanticContext;
use crate::atn::ATN;
use crate::vocabulary::Vocabulary;

mod dfa_serializer;
mod dfa_state;
#[cfg(feature = "static-dfa-build")]
pub mod static_dfa_build;
pub mod static_lexer_dfa;
pub mod static_parser_dfa;

use bit_set::BitSet;
pub use dfa_serializer::DFASerializer;
pub use dfa_state::DFAState;
pub use dfa_state::PredPrediction;
pub use dfa_state::ProposedDFAState;
pub(crate) use dfa_state::{ERROR_DFA_STATE_REF, ERROR_LEXER_DFA_STATE_REF};
use hashbrown::{Equivalent, HashSet};

pub type LexerDFA<'sim> = DFA<'sim, LexerATNConfigSet<'sim>>;
pub type ParserDFA<'sim> = DFA<'sim, ATNConfigSet<'sim>>;
pub use crate::dfa::dfa_state::{LexerDFAState, ParserDFAState};

///Helper trait for scope management and temporary values not living long enough
pub(crate) trait ScopeExt: Sized {
    fn run<T, F: FnOnce(&Self) -> T>(&self, f: F) -> T {
        f(self)
    }

    //apply
    fn modify_with<F: FnOnce(&mut Self)>(mut self, f: F) -> Self {
        f(&mut self);
        self
    }
    //apply_inplace
    fn apply<F: FnOnce(&mut Self)>(&mut self, f: F) -> &mut Self {
        f(self);
        self
    }
}

impl<Any: Sized> ScopeExt for Any {}

// 16 chunks should be enough for anyone
const CHUNK_INDEX_BIT_COUNT: u32 = 4;
const MAX_NUM_CHUNKS: u32 = 1 << CHUNK_INDEX_BIT_COUNT;
const INITIAL_CHUNK_BITS: u32 = 5;

pub struct DFA<'sim, CS>
where
    CS: ConfigSet<'sim> + 'sim,
{
    /// ATN state from which this DFA creation was started from
    pub atn_start_state: ATNStateRef,

    pub decision: i32,

    /// Set of all DFA states.
    states: Mutex<DFAStateStore<'sim, CS>>,
    chunks: *const StateStoreRoots<'sim, CS>,

    /// Backing store for all edges
    edges: Arc<EdgeSetStore<'sim, CS>>,

    /// Initial DFA state
    s0: AtomicPtr<DFAState<'sim, CS>>,

    precedence_state: Option<Pin<Box<DFAState<'sim, CS>>>>,

    /// Dynamic DFA states materialized from static table continuations, one
    /// per continuation slot. The slots belong to this decision's DFA, so the
    /// state is interned at most once per escape state.
    continuations: OnceLock<Box<[AtomicI32]>>,

    allocated_bytes: AtomicUsize,
    dfa_state_bytes: AtomicUsize,
}

impl<'sim, CS> Debug for DFA<'sim, CS>
where
    CS: ConfigSet<'sim> + 'sim,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DFA")
            .field("atn_start_state", &self.atn_start_state)
            .field("decision", &self.decision)
            .finish_non_exhaustive()
    }
}

impl<'sim, CS> DFA<'sim, CS>
where
    CS: ConfigSet<'sim> + 'sim,
{
    // ---- Begin direct Java port ----
    pub fn new(
        atn_start_state: ATNStateRef,
        decision: i32,
        edge_store: Arc<EdgeSetStore<'sim, CS>>,
    ) -> DFA<'sim, CS> {
        let state_store = DFAStateStore::new();
        let chunks = &*state_store.chunks as *const StateStoreRoots<'sim, CS>;

        // SAFETY: self-reference cast
        let edge_store_ref = unsafe {
            std::mem::transmute::<&EdgeSetStore<'sim, CS>, &'sim EdgeSetStore<'sim, CS>>(
                &edge_store,
            )
        };

        let precedence_state = if is_precedence_atn_state(atn_start_state) {
            let mut precedence_state =
                DFAState::new(0, CS::new_empty(), edge_store_ref.make_edge_set(), &[]);
            precedence_state.set_accept_state(false);
            precedence_state.set_requires_full_context(false);
            // Pre-allocate edges for the precedence state:
            let _ = precedence_state.edges.as_ref();

            Some(Box::pin(precedence_state))
        } else {
            None
        };

        DFA {
            atn_start_state,
            decision,
            states: Mutex::new(state_store),
            chunks,
            edges: edge_store,
            s0: AtomicPtr::new(precedence_state.as_ref().map_or(std::ptr::null_mut(), |s| {
                &**s as *const DFAState<'sim, CS> as *mut DFAState<'sim, CS>
            })),
            precedence_state,
            continuations: OnceLock::new(),
            allocated_bytes: AtomicUsize::new(0),
            dfa_state_bytes: AtomicUsize::new(0),
        }
    }

    #[inline]
    pub fn set_edge(
        &self,
        from_state: &'sim DFAState<'sim, CS>,
        symbol: usize,
        to_state: &'sim DFAState<'sim, CS>,
    ) {
        assert!(
            !from_state.is_error_state(),
            "cannot set edge from error state"
        );
        from_state.edges.set(symbol, to_state);
    }

    #[inline]
    pub fn get_edge(
        &self,
        from_state: &'sim DFAState<'sim, CS>,
        symbol: usize,
    ) -> Option<&'sim DFAState<'sim, CS>> {
        let slot = from_state.edges.get(symbol)?;
        unsafe { slot.resolve(self) }
    }

    #[inline]
    pub fn get_error_state(&self) -> &'sim DFAState<'sim, CS> {
        CS::error_state()
    }

    pub fn is_precedence_dfa(&self) -> bool {
        self.precedence_state.is_some()
    }

    /// Return a list of all states in this DFA, ordered by state number. (Only
    /// used by the serializer and test code, not performance-sensitive.)
    pub fn get_states(&self) -> Vec<&'sim DFAState<'sim, CS>> {
        let mut states = self
            .states
            .lock()
            .expect("StateStore lock poisoned")
            .values()
            .collect::<Vec<_>>();
        states.sort_by_key(|s| s.state_number());
        states
    }

    pub fn enumerate_edges(
        &self,
    ) -> Vec<(&'sim DFAState<'sim, CS>, usize, &'sim DFAState<'sim, CS>)> {
        self.get_states()
            .into_iter()
            .flat_map(|state| {
                state
                    .edges
                    .slots_if_init()
                    .iter()
                    .enumerate()
                    .filter_map(move |(symbol, slot)| {
                        let target = unsafe { slot.resolve(self)? };
                        if target.is_error_state() {
                            None
                        } else {
                            Some((state, symbol, target))
                        }
                    })
            })
            .collect()
    }

    pub fn to_string(&self, vocabulary: &dyn Vocabulary) -> String {
        if self.s0().is_none() {
            return String::new();
        }

        format!(
            "{}",
            DFASerializer::new(self, &|x| vocabulary
                .get_display_name(x as i32 - 1)
                .into_owned(),)
        )
    }

    pub fn to_lexer_string(&self) -> String {
        if self.s0().is_none() {
            return String::new();
        }
        format!(
            "{}",
            DFASerializer::new(self, &|x| format!(
                "'{}'",
                char::try_from(x as u32).unwrap()
            ))
        )
    }
    // ---- End direct Java port ----

    pub fn len(&self) -> usize {
        self.states.lock().expect("StateStore lock poisoned").len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[inline]
    pub fn s0(&self) -> Option<&'sim DFAState<'sim, CS>> {
        let x = self.s0.load(Ordering::Relaxed);
        if x.is_null() {
            None
        } else {
            Some(unsafe { &*x })
        }
    }

    pub fn set_s0(&self, s: &'sim DFAState<'sim, CS>) {
        self.s0.store(
            s as *const DFAState<'sim, CS> as *mut DFAState<'sim, CS>,
            Ordering::Relaxed,
        );
    }

    // pub fn set_s0_configs<'ephemeral, ECS>(
    //     &self,
    //     configs: ECS,
    //     cache: &'sim PredictionContextCache<'sim>,
    // ) where
    //     ECS: ConfigSet<'ephemeral, FinalizedType<'sim> = CS> + 'ephemeral,
    // {
    //     let s0 = self
    //         .precedence_state
    //         .as_ref()
    //         .map(|s| &**s)
    //         .expect("Can not set s0 configs on a non-precedence DFA");

    //     let states = self.states.lock().expect("StateStore lock poisoned");
    //     let configs = configs.finalize(cache, &states);

    //     unsafe {
    //         // Note: the old configs should be an empty set, so we shouldn't be
    //         // leaking anything here.
    //         std::ptr::write(&s0.configs as *const CS as *mut CS, configs);
    //     }
    // }

    pub fn add_state<'ephemeral, ECS>(
        &self,
        proposed: ProposedDFAState<'ephemeral, ECS>,
        recog: &impl IATNSimulator<'sim, CS>,
    ) -> &'sim DFAState<'sim, CS>
    where
        'sim: 'ephemeral,
        ECS: MutableConfigSet<'ephemeral, FinalizedType<'sim> = CS> + 'ephemeral,
    {
        let mut state_store = self.states.lock().expect("StateStore lock poisoned");

        let proposed = {
            let mut proposed = proposed;
            if let Some(existing) =
                state_store.get(ProposedDFAStateKey::from_proposed(&mut proposed))
            {
                return existing;
            }
            proposed
        };

        let state = proposed.finalize(
            recog.shared_context_cache(),
            &state_store,
            self.edge_store().make_edge_set(),
        );
        let res = state_store.add(state);

        // Push the updated memory usage up to the DFA, outside of the lock:
        self.allocated_bytes
            .store(state_store.allocated_bytes(), Ordering::Relaxed);
        self.dfa_state_bytes
            .store(state_store.allocated_chunk_bytes, Ordering::Relaxed);

        res
    }

    #[inline]
    fn edge_store(&self) -> &'sim EdgeSetStore<'sim, CS> {
        // SAFETY: self-reference cast
        unsafe {
            std::mem::transmute::<&EdgeSetStore<'sim, CS>, &'sim EdgeSetStore<'sim, CS>>(
                &self.edges,
            )
        }
    }

    pub fn allocated_bytes(&self) -> usize {
        self.allocated_bytes.load(Ordering::Relaxed)
    }

    pub fn dfa_state_bytes(&self) -> usize {
        self.dfa_state_bytes.load(Ordering::Relaxed)
    }

    pub fn edge_set_bytes(&self) -> usize {
        self.edge_store().allocated_bytes()
    }
}

impl<'sim> DFA<'sim, LexerATNConfigSet<'sim>> {
    pub fn add_lexer_state<'ephemeral>(
        &self,
        proposed: ProposedDFAState<'ephemeral, MutableLexerATNConfigSet<'ephemeral>>,
        recog: &impl IATNSimulator<'sim, LexerATNConfigSet<'sim>>,
    ) -> &'sim DFAState<'sim, LexerATNConfigSet<'sim>>
    where
        'sim: 'ephemeral,
    {
        let mut state_store = self.states.lock().expect("StateStore lock poisoned");

        let proposed = {
            let mut proposed = proposed;
            if let Some(existing) =
                state_store.get(ProposedDFAStateKey::from_proposed(&mut proposed))
            {
                return existing;
            }
            proposed
        };

        let mut state = proposed.finalize(
            recog.shared_context_cache(),
            &state_store,
            self.edge_store().make_edge_set(),
        );
        let rule_index = state
            .configs()
            .get_items()
            .find(|c| c.get_state().state_type() == ATNStateType::RuleStop)
            .map(|c| {
                let rule_index = c.get_state().get_rule_index();
                (
                    recog.atn().rule_to_token_type[rule_index as usize],
                    c.get_lexer_executor(),
                )
            });
        if let Some((prediction, exec)) = rule_index {
            state.set_prediction(prediction);
            state.set_lexer_action_executor(exec);
            state.set_accept_state(true);
        }
        let res = state_store.add(state);

        // Push the updated memory usage up to the DFA, outside of the lock:
        self.allocated_bytes
            .store(state_store.allocated_bytes(), Ordering::Relaxed);
        self.dfa_state_bytes
            .store(state_store.allocated_chunk_bytes, Ordering::Relaxed);

        res
    }
}

unsafe impl<'sim, CS> Send for DFA<'sim, CS> where CS: ConfigSet<'sim> + 'sim {}
unsafe impl<'sim, CS> Sync for DFA<'sim, CS> where CS: ConfigSet<'sim> + 'sim {}

impl<'sim> DFA<'sim, ATNConfigSet<'sim>> {
    #[inline]
    pub fn get_precedence_start_state(
        &self,
        precedence: i32,
    ) -> Option<&'sim ParserDFAState<'sim>> {
        // FIXME: this should return ANTLRError
        assert!(
            self.is_precedence_dfa(),
            "dfa is supposed to be precedence here"
        );

        self.s0()
            .and_then(|state| self.get_edge(state, precedence as usize))
    }

    pub fn set_precedence_start_state(
        &self,
        precedence: i32,
        start_state: &'sim ParserDFAState<'sim>,
    ) {
        // FIXME: this should return ANTLRError
        assert!(
            self.is_precedence_dfa(),
            "set_precedence_start_state called for not precedence dfa"
        );

        if precedence < 0 {
            return;
        }
        let precedence = precedence as usize;

        self.set_edge(
            self.s0()
                .expect("a precedence dfa's s0 state is never null"),
            precedence,
            start_state,
        );
    }

    pub fn get_state(&self, state_number: i32) -> Option<&'sim ParserDFAState<'sim>> {
        if state_number == -1 {
            return Some(self.get_error_state());
        }
        if state_number < 0 || state_number as usize >= self.len() {
            return None;
        }

        Some(unsafe {
            (*DFAStateId::new(state_number).deref_unchecked(self.chunks)).assume_init_ref()
        })
    }

    /// The dynamic state materialized from continuation `slot`, if it is
    /// already cached.
    ///
    /// Continuations are post-closure, input-independent config sets, so the
    /// first escape materializes the state and every later escape of the same
    /// state reuses it instead of rebuilding the config set.
    #[inline]
    pub fn get_continuation_state(
        &self,
        slot: usize,
    ) -> Option<&'sim DFAState<'sim, ATNConfigSet<'sim>>> {
        let slots = self.continuations.get()?;
        let state_number = slots.get(slot)?.load(Ordering::Acquire);
        if state_number == UNMATERIALIZED_CONTINUATION {
            return None;
        }
        Some(unsafe {
            (*DFAStateId::new(state_number).deref_unchecked(self.chunks)).assume_init_ref()
        })
    }

    /// Caches the dynamic state materialized from continuation `slot`.
    #[inline]
    pub fn set_continuation_state(
        &self,
        slot: usize,
        total_slots: usize,
        state: &'sim DFAState<'sim, ATNConfigSet<'sim>>,
    ) {
        let slots = self.continuations.get_or_init(|| {
            let mut slots = Vec::with_capacity(total_slots);
            slots.resize_with(total_slots, || AtomicI32::new(UNMATERIALIZED_CONTINUATION));
            slots.into_boxed_slice()
        });
        if let Some(slot) = slots.get(slot) {
            slot.store(state.state_number(), Ordering::Release);
        }
    }
}

/// Slot value of a continuation that was not materialized yet.
const UNMATERIALIZED_CONTINUATION: i32 = i32::MIN;

fn is_precedence_atn_state(atn_start_state: ATNStateRef) -> bool {
    matches!(
        atn_start_state.try_as(),
        Some(StarLoopEntryState {
            is_precedence: true,
            ..
        })
    )
}

#[derive(Clone)]
struct DFAStateKey<'sim, CS>(NonNull<DFAState<'sim, CS>>)
where
    CS: ConfigSet<'sim> + 'sim;

unsafe impl<'sim, CS> Send for DFAStateKey<'sim, CS> where CS: ConfigSet<'sim> + 'sim {}

impl<'sim, CS> DFAStateKey<'sim, CS>
where
    CS: ConfigSet<'sim> + 'sim,
{
    fn from_state(entry: &'sim DFAState<'sim, CS>) -> Self {
        DFAStateKey(NonNull::from(entry))
    }

    #[inline(always)]
    pub fn as_ref(&self) -> &'sim DFAState<'sim, CS> {
        // SAFETY: `self` can only be constructed from a valid reference to a
        // DFAState backed by the DFAStateStore arena:
        unsafe { self.0.as_ref() }
    }
}

impl<'sim, CS> Deref for DFAStateKey<'sim, CS>
where
    CS: ConfigSet<'sim> + 'sim,
{
    type Target = DFAState<'sim, CS>;

    fn deref(&self) -> &Self::Target {
        self.as_ref()
    }
}

impl<'sim, CS> PartialEq for DFAStateKey<'sim, CS>
where
    CS: ConfigSet<'sim> + 'sim,
{
    fn eq(&self, other: &Self) -> bool {
        self.as_ref() == other.as_ref()
    }
}

impl<'sim, CS> Eq for DFAStateKey<'sim, CS> where CS: ConfigSet<'sim> + 'sim {}

impl<'sim, CS> std::hash::Hash for DFAStateKey<'sim, CS>
where
    CS: ConfigSet<'sim> + 'sim,
{
    fn hash<H: Hasher>(&self, state: &mut H) {
        let configs = self.as_ref().configs();
        let hash = configs.hash_code();
        state.write_u64(hash);
    }
}

impl<'sim, CS> Debug for DFAStateKey<'sim, CS>
where
    CS: ConfigSet<'sim> + 'sim,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "DFAStateKey({:p})", self.0)
    }
}

struct ProposedDFAStateKey<'scratch, MCS>(NonNull<ProposedDFAState<'scratch, MCS>>)
where
    MCS: MutableConfigSet<'scratch> + 'scratch;

impl<'scratch, MCS> ProposedDFAStateKey<'scratch, MCS>
where
    MCS: MutableConfigSet<'scratch> + 'scratch,
{
    fn from_proposed(proposed: &mut ProposedDFAState<'scratch, MCS>) -> Self {
        ProposedDFAStateKey(NonNull::from(proposed))
    }

    #[inline(always)]
    fn as_ref(&self) -> &'scratch ProposedDFAState<'scratch, MCS> {
        // SAFETY: `self` can only be constructed from a valid reference to a
        // ProposedDFAState:
        unsafe { self.0.as_ref() }
    }
}

impl<'scratch, MCS> std::hash::Hash for ProposedDFAStateKey<'scratch, MCS>
where
    MCS: MutableConfigSet<'scratch> + 'scratch,
{
    fn hash<H: Hasher>(&self, state: &mut H) {
        let proposed = self.as_ref();
        let hash = proposed.configs.hash_code();
        state.write_u64(hash);
    }
}

impl<'scratch, 'sim, MCS> Equivalent<DFAStateKey<'sim, MCS::FinalizedType<'sim>>>
    for ProposedDFAStateKey<'scratch, MCS>
where
    'sim: 'scratch,
    MCS: MutableConfigSet<'scratch> + 'scratch,
{
    fn equivalent(&self, other: &DFAStateKey<'sim, MCS::FinalizedType<'sim>>) -> bool {
        let proposed = self.as_ref();
        let other = other.as_ref();

        proposed.configs.eq_config_set(other.configs())
    }
}

type StateStoreRoots<'sim, CS> = [*mut MaybeUninit<DFAState<'sim, CS>>; MAX_NUM_CHUNKS as usize];

/// The shared allocation surface for ATNConfig finalization and value promotion.
///
/// This trait exists so that [`ATNConfig`]/[`LexerATNConfig`] structs can be
/// shared between the runtime and the toolside static DFA builder: on the
/// runtime side it's implemented by [`DFAStateStore`]; on the tool side it's
/// implemented by [`BuildStore`] (gated by feature `static-dfa-build`)
pub(crate) trait FinalizeStore<'sim> {
    fn alloc_semantic_context(
        &self,
        f: impl FnOnce() -> SemanticContext<'sim>,
    ) -> &'sim SemanticContext<'sim>;

    fn contains_semantic_context_slice(&self, slice: &[SemanticContext]) -> bool;

    fn alloc_semantic_context_slice<I>(&self, iter: I) -> &'sim [SemanticContext<'sim>]
    where
        I: IntoIterator<Item = SemanticContext<'sim>>,
        I::IntoIter: ExactSizeIterator;

    fn alloc_lexer_action_slice(
        &self,
        len: usize,
        f: impl FnMut(usize) -> LexerAction,
    ) -> &'sim [LexerAction];

    fn contains_lexer_action_slice(&self, slice: &[LexerAction]) -> bool;

    fn alloc_lexer_action_executor(
        &self,
        f: impl FnOnce() -> LexerActionExecutor<'sim>,
    ) -> &'sim LexerActionExecutor<'sim>;
    fn alloc_config_slice<AC, I>(&self, iter: I) -> &'sim [AC]
    where
        I: IntoIterator<Item = AC>,
        I::IntoIter: ExactSizeIterator;
}

#[derive(Debug)]
pub struct DFAStateStore<'sim, CS>
where
    CS: ConfigSet<'sim> + 'sim,
{
    map: ManuallyDrop<HashSet<DFAStateKey<'sim, CS>, NoopHasherBuilder, &'sim bumpalo::Bump>>,
    chunks: Pin<Box<StateStoreRoots<'sim, CS>>>,
    arena: Pin<Box<bumpalo::Bump>>,

    allocated_chunk_bytes: usize,
}

macro_rules! define_arena {
    ($method:ident, $field:ident) => {
        fn $method(&self) -> &'sim bumpalo::Bump {
            // SAFETY: self-reference cast
            unsafe { std::mem::transmute::<&bumpalo::Bump, &'sim bumpalo::Bump>(&self.$field) }
        }
    };
}

impl<'sim, CS> DFAStateStore<'sim, CS>
where
    CS: ConfigSet<'sim> + 'sim,
{
    pub fn new() -> Self {
        let arena = Box::pin(bumpalo::Bump::new());
        let arena_ref =
            // SAFETY: self-reference cast
            unsafe { std::mem::transmute::<&bumpalo::Bump, &'sim bumpalo::Bump>(&arena) };
        DFAStateStore {
            map: ManuallyDrop::new(HashSet::with_hasher_in(NoopHasherBuilder {}, arena_ref)),
            chunks: Box::pin([std::ptr::null_mut(); MAX_NUM_CHUNKS as usize]),
            arena,
            allocated_chunk_bytes: 0,
        }
    }

    #[inline]
    fn get<'scratch, ECS>(
        &self,
        key: ProposedDFAStateKey<'scratch, ECS>,
    ) -> Option<&'sim DFAState<'sim, CS>>
    where
        'sim: 'scratch,
        ECS: MutableConfigSet<'scratch, FinalizedType<'sim> = CS> + 'scratch,
    {
        self.map.get(&key).map(|k| k.as_ref())
    }

    pub fn add(&mut self, dfa: DFAState<'sim, CS>) -> &'sim DFAState<'sim, CS> {
        let state_number = self.map.len() as i32;
        debug_assert!(
            state_number == dfa.state_number(),
            "DFAState added to store has state number {}, but expected {}",
            dfa.state_number(),
            state_number
        );

        let id = DFAStateId::new(state_number);
        let (chunk_index, offset) = id.split_index();

        if offset == 0 {
            // This is a new chunk, so we need to allocate it:
            assert!(
                chunk_index < MAX_NUM_CHUNKS,
                "exceeded maximum number of DFA states ({})",
                MAX_NUM_CHUNKS
            );
            let chunk_size = DFAStateId::chunk_size(chunk_index);
            let layout = std::alloc::Layout::array::<MaybeUninit<DFAState<'sim, CS>>>(chunk_size)
                .expect("layout should be valid since chunk_size is bounded");
            self.chunks[chunk_index as usize] = unsafe {
                let ptr = std::alloc::alloc(layout);
                if ptr.is_null() {
                    std::alloc::handle_alloc_error(layout);
                }
                ptr as *mut MaybeUninit<DFAState<'sim, CS>>
            };
            self.allocated_chunk_bytes += layout.size();
        }

        let value = unsafe {
            let chunk_ptr = self.chunks[chunk_index as usize];
            let slot_ptr = &mut *chunk_ptr.add(offset as usize);
            slot_ptr.write(dfa);
            slot_ptr.assume_init_ref()
        };

        let is_new = self.map.insert(DFAStateKey::from_state(value));
        debug_assert!(is_new);
        value
    }

    pub fn values<'a>(&'a self) -> impl Iterator<Item = &'sim DFAState<'sim, CS>> + 'a {
        self.map.iter().map(|key| key.as_ref())
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    pub fn alloc_bitset(&self, f: impl FnOnce() -> BitSet) -> &'sim BitSet {
        self.bitset_store().alloc_with(f)
    }

    pub fn contains_bitset(&self, bitset: &BitSet) -> bool {
        is_ref_in_arena(bitset, self.bitset_store())
    }

    pub fn alloc_semantic_context(
        &self,
        f: impl FnOnce() -> SemanticContext<'sim>,
    ) -> &'sim SemanticContext<'sim> {
        self.semantic_context_store().alloc_with(f)
    }

    pub fn contains_semantic_context(&self, context: &SemanticContext) -> bool {
        is_ref_in_arena(context, self.semantic_context_store())
    }

    pub fn alloc_semantic_context_slice<I>(&self, iter: I) -> &'sim [SemanticContext<'sim>]
    where
        I: IntoIterator<Item = SemanticContext<'sim>>,
        I::IntoIter: ExactSizeIterator,
    {
        self.semantic_context_store().alloc_slice_fill_iter(iter)
    }

    pub fn contains_semantic_context_slice(&self, slice: &[SemanticContext]) -> bool {
        is_slice_in_arena(slice, self.semantic_context_store())
    }

    pub(crate) fn alloc_lexer_action_slice(
        &self,
        len: usize,
        f: impl FnMut(usize) -> LexerAction,
    ) -> &'sim [LexerAction] {
        self.lexer_store().alloc_slice_fill_with(len, f)
    }

    pub(crate) fn contains_lexer_action_slice(&self, slice: &[LexerAction]) -> bool {
        is_slice_in_arena(slice, self.lexer_store())
    }

    pub(crate) fn alloc_lexer_action_executor(
        &self,
        f: impl FnOnce() -> LexerActionExecutor<'sim>,
    ) -> &'sim LexerActionExecutor<'sim> {
        self.lexer_store().alloc_with(f)
    }
    pub(crate) fn alloc_pred_prediction_slice<I>(&self, iter: I) -> &'sim [PredPrediction<'sim>]
    where
        I: IntoIterator<Item = PredPrediction<'sim>>,
        I::IntoIter: ExactSizeIterator,
    {
        self.pred_prediction_store().alloc_slice_fill_iter(iter)
    }

    define_arena!(bitset_store, arena);
    define_arena!(semantic_context_store, arena);
    define_arena!(lexer_store, arena);
    define_arena!(config_store, arena);
    define_arena!(pred_prediction_store, arena);

    pub fn allocated_bytes(&self) -> usize {
        self.arena.allocated_bytes() + self.allocated_chunk_bytes
    }
}

impl<'sim, CS> FinalizeStore<'sim> for DFAStateStore<'sim, CS>
where
    CS: ConfigSet<'sim> + 'sim,
{
    fn alloc_semantic_context(
        &self,
        f: impl FnOnce() -> SemanticContext<'sim>,
    ) -> &'sim SemanticContext<'sim> {
        DFAStateStore::alloc_semantic_context(self, f)
    }

    fn contains_semantic_context_slice(&self, slice: &[SemanticContext]) -> bool {
        DFAStateStore::contains_semantic_context_slice(self, slice)
    }

    fn alloc_semantic_context_slice<I>(&self, iter: I) -> &'sim [SemanticContext<'sim>]
    where
        I: IntoIterator<Item = SemanticContext<'sim>>,
        I::IntoIter: ExactSizeIterator,
    {
        DFAStateStore::alloc_semantic_context_slice(self, iter)
    }

    fn alloc_lexer_action_slice(
        &self,
        len: usize,
        f: impl FnMut(usize) -> LexerAction,
    ) -> &'sim [LexerAction] {
        DFAStateStore::alloc_lexer_action_slice(self, len, f)
    }

    fn contains_lexer_action_slice(&self, slice: &[LexerAction]) -> bool {
        DFAStateStore::contains_lexer_action_slice(self, slice)
    }

    fn alloc_lexer_action_executor(
        &self,
        f: impl FnOnce() -> LexerActionExecutor<'sim>,
    ) -> &'sim LexerActionExecutor<'sim> {
        DFAStateStore::alloc_lexer_action_executor(self, f)
    }
    fn alloc_config_slice<AC, I>(&self, iter: I) -> &'sim [AC]
    where
        I: IntoIterator<Item = AC>,
        I::IntoIter: ExactSizeIterator,
    {
        self.config_store().alloc_slice_fill_iter(iter)
    }
}

impl<'sim, CS> Default for DFAStateStore<'sim, CS>
where
    CS: ConfigSet<'sim> + 'sim,
{
    fn default() -> Self {
        Self::new()
    }
}

impl<'sim, CS> Drop for DFAStateStore<'sim, CS>
where
    CS: ConfigSet<'sim> + 'sim,
{
    fn drop(&mut self) {
        // First drop all DFAState objects
        self.map.iter().for_each(|key| unsafe {
            std::ptr::drop_in_place(
                key.as_ref() as *const DFAState<'sim, CS> as *mut DFAState<'sim, CS>
            );
        });
        // Then deallocate all chunks
        let nstates = self.map.len() as i32;
        if nstates > 0 {
            let last_id = DFAStateId::new(nstates - 1);
            let last_chunk_index = last_id.split_index().0;
            for chunk_index in 0..=last_chunk_index {
                let chunk_size = DFAStateId::chunk_size(chunk_index);
                let layout =
                    std::alloc::Layout::array::<MaybeUninit<DFAState<'sim, CS>>>(chunk_size)
                        .expect("layout should be valid since chunk_size is bounded");
                unsafe {
                    std::alloc::dealloc(self.chunks[chunk_index as usize] as *mut u8, layout);
                }
            }
        }
    }
}

struct DFAStateId(u32);

impl DFAStateId {
    fn new(state_number: i32) -> Self {
        DFAStateId(state_number as u32)
    }

    #[inline(always)]
    fn split_index(&self) -> (u32, u32) {
        if self.0 < (1 << INITIAL_CHUNK_BITS) {
            (0, self.0)
        } else {
            let k = self.0.ilog2();
            let chunk_index = k - INITIAL_CHUNK_BITS + 1;
            let index_in_chunk = self.0 & !(1 << k);
            (chunk_index, index_in_chunk)
        }
    }

    #[inline(always)]
    unsafe fn deref_unchecked<'sim, CS>(
        &self,
        roots: *const StateStoreRoots<'sim, CS>,
    ) -> *mut MaybeUninit<DFAState<'sim, CS>>
    where
        CS: ConfigSet<'sim> + 'sim,
    {
        let (chunk_index, index_in_chunk) = self.split_index();
        unsafe {
            (*roots)
                .get_unchecked(chunk_index as usize)
                .add(index_in_chunk as usize)
        }
    }

    #[inline(always)]
    fn chunk_size(chunk_index: u32) -> usize {
        if chunk_index == 0 {
            1 << INITIAL_CHUNK_BITS
        } else {
            1 << (chunk_index + INITIAL_CHUNK_BITS - 1)
        }
    }
}

#[cfg(test)]
mod dfa_state_id_tests {
    use super::*;

    #[test]
    fn test_dfa_state_id() {
        let test_cases = [
            (0, (0, 0)),
            (1, (0, 1)),
            (31, (0, 31)),
            (32, (1, 0)),
            (33, (1, 1)),
            (63, (1, 31)),
            (64, (2, 0)),
            (65, (2, 1)),
            (127, (2, 63)),
            (128, (3, 0)),
            (255, (3, 127)),
            (256, (4, 0)),
        ];

        for (input, expected) in test_cases.iter() {
            let id = DFAStateId::new(*input);
            assert_eq!(id.split_index(), *expected);
        }
    }
}

pub trait EdgeSlot: Debug + Send + Sync {
    fn empty() -> Self;

    fn store_target<'sim, CS>(&self, target: &'sim DFAState<'sim, CS>)
    where
        CS: ConfigSet<'sim> + 'sim;

    /// # Safety
    ///
    /// The slot must be empty or hold a target that `store_target` stored with
    /// the `'sim` and `CS` of `dfa`. That target must be a state in `dfa` or
    /// `dfa.get_error_state()`.
    unsafe fn resolve<'sim, CS>(&self, dfa: &DFA<'sim, CS>) -> Option<&'sim DFAState<'sim, CS>>
    where
        CS: ConfigSet<'sim> + 'sim;
}

impl EdgeSlot for AtomicI32 {
    #[inline(always)]
    fn empty() -> Self {
        AtomicI32::new(i32::MIN)
    }

    #[inline(always)]
    fn store_target<'sim, CS>(&self, target: &'sim DFAState<'sim, CS>)
    where
        CS: ConfigSet<'sim> + 'sim,
    {
        self.store(target.state_number(), Ordering::Release);
    }

    #[inline(always)]
    unsafe fn resolve<'sim, CS>(&self, dfa: &DFA<'sim, CS>) -> Option<&'sim DFAState<'sim, CS>>
    where
        CS: ConfigSet<'sim> + 'sim,
    {
        let target = self.load(Ordering::Acquire);
        if target == i32::MIN {
            return None;
        }
        if target == -1 {
            return Some(dfa.get_error_state());
        }
        let target =
            unsafe { (*DFAStateId::new(target).deref_unchecked(dfa.chunks)).assume_init_ref() };
        Some(target)
    }
}

impl EdgeSlot for AtomicPtr<()> {
    #[inline(always)]
    fn empty() -> Self {
        AtomicPtr::new(std::ptr::null_mut())
    }

    #[inline(always)]
    fn store_target<'sim, CS>(&self, target: &'sim DFAState<'sim, CS>)
    where
        CS: ConfigSet<'sim> + 'sim,
    {
        self.store(
            target as *const DFAState<'sim, CS> as *mut (),
            Ordering::Release,
        );
    }

    #[inline(always)]
    unsafe fn resolve<'sim, CS>(&self, _dfa: &DFA<'sim, CS>) -> Option<&'sim DFAState<'sim, CS>>
    where
        CS: ConfigSet<'sim> + 'sim,
    {
        let ptr = self.load(Ordering::Acquire);
        if ptr.is_null() {
            None
        } else {
            Some(unsafe { &*(ptr as *const DFAState<'sim, CS>) })
        }
    }
}

#[derive(Debug)]
struct EdgeSet<'sim, CS>
where
    CS: ConfigSet<'sim> + 'sim,
{
    edges: OnceLock<Box<[CS::EdgeSlot]>>,
    store: *const EdgeSetStore<'sim, CS>,
}

impl<'sim, CS> EdgeSet<'sim, CS>
where
    CS: ConfigSet<'sim> + 'sim,
{
    fn new(store: &'sim EdgeSetStore<'sim, CS>) -> Self {
        EdgeSet {
            edges: OnceLock::new(),
            store,
        }
    }

    // For error states and other sentinels:
    fn new_invalid() -> Self {
        EdgeSet {
            edges: OnceLock::new(),
            store: std::ptr::null(),
        }
    }

    #[inline(always)]
    fn as_ref(&self) -> &[CS::EdgeSlot] {
        self.edges.get_or_init(|| {
            assert!(
                !self.store.is_null(),
                "Attempted to access edge set for invalid DFA state"
            );
            unsafe { &*self.store }.alloc_edge_set()
        })
    }

    #[inline(always)]
    fn get(&self, index: usize) -> Option<&CS::EdgeSlot> {
        self.edges.get()?.get(index)
    }

    fn set(&self, index: usize, target: &'sim DFAState<'sim, CS>) {
        if let Some(slot) = self.as_ref().get(index) {
            slot.store_target(target);
        } else {
            panic!("Invalid token index for edge set");
        }
    }

    fn slots_if_init(&self) -> &[CS::EdgeSlot] {
        self.edges.get().map_or(&[], |edges| edges)
    }
}

// SAFETY: the `store` pointer is not mutatable after initialization:
unsafe impl<'sim, CS> Send for EdgeSet<'sim, CS> where CS: ConfigSet<'sim> + 'sim {}
unsafe impl<'sim, CS> Sync for EdgeSet<'sim, CS> where CS: ConfigSet<'sim> + 'sim {}

pub struct EdgeSetStore<'sim, CS>
where
    CS: ConfigSet<'sim> + 'sim,
{
    set_size: usize,
    allocated_bytes: AtomicUsize,

    _marker: std::marker::PhantomData<&'sim CS>,
}

impl<'sim, CS> EdgeSetStore<'sim, CS>
where
    CS: ConfigSet<'sim> + 'sim,
{
    pub fn new(atn: &'static ATN) -> Self {
        EdgeSetStore {
            set_size: CS::calc_edge_set_size(atn),
            allocated_bytes: AtomicUsize::new(0),
            _marker: std::marker::PhantomData,
        }
    }

    fn make_edge_set(&'sim self) -> EdgeSet<'sim, CS> {
        EdgeSet::new(self)
    }

    fn alloc_edge_set(&self) -> Box<[CS::EdgeSlot]> {
        let mut edge_set = Box::new_uninit_slice(self.set_size);
        edge_set.iter_mut().for_each(|slot| {
            slot.write(CS::EdgeSlot::empty());
        });
        self.allocated_bytes
            .fetch_add(size_of::<CS::EdgeSlot>() * self.set_size, Ordering::Relaxed);
        unsafe { edge_set.assume_init() }
    }

    pub fn allocated_bytes(&self) -> usize {
        self.allocated_bytes.load(Ordering::Relaxed)
    }
}

impl<'sim, CS> Debug for EdgeSetStore<'sim, CS>
where
    CS: ConfigSet<'sim> + 'sim,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EdgeSetStore")
            .field("set_size", &self.set_size)
            .field(
                "allocated_bytes",
                &self.allocated_bytes.load(Ordering::Relaxed),
            )
            .finish()
    }
}

#[cfg(test)]
mod edge_slot_tests {
    use std::sync::LazyLock;

    use super::*;
    use crate::atn::atn_config::{ATNConfig, LexerATNConfig};
    use crate::atn::atn_config_set::{MutableATNConfigSet, MutableLexerATNConfigSet};
    use crate::atn::atn_state::{ATNState, BaseATNState, BasicState};
    use crate::atn::atn_type::ATNType;
    use crate::atn::lexer_atn_simulator::LEXER_DFA_EDGE_SET_SIZE;
    use crate::atn::prediction_context::{PredictionContextCache, PredictionContextRef};

    fn build_test_atn(grammar_type: ATNType, max_token_type: i32, num_states: usize) -> ATN {
        let mut atn = ATN::new(grammar_type, max_token_type);
        atn.alloc_states(num_states);
        for i in 0..num_states {
            let state: ATNState =
                BasicState::create(BaseATNState::new(i as i32, 0, ATNStateType::Basic as i32));
            atn.add_state(state);
        }
        atn
    }

    fn add_parser_state<'sim>(
        dfa: &ParserDFA<'sim>,
        cache: &'sim PredictionContextCache<'sim>,
        atn_state: ATNStateRef,
        alt: i32,
    ) -> &'sim ParserDFAState<'sim> {
        let scratch = bumpalo::Bump::new();
        let mut configs = MutableATNConfigSet::new(&scratch, false);
        configs.add(ATNConfig::new(
            atn_state,
            alt,
            Some(PredictionContextRef::new_empty()),
        ));
        let proposed = ProposedDFAState::new(configs);
        let mut store = dfa.states.lock().unwrap();
        let state = proposed.finalize(cache, &store, dfa.edge_store().make_edge_set());
        store.add(state)
    }

    fn add_lexer_state<'sim>(
        dfa: &LexerDFA<'sim>,
        cache: &'sim PredictionContextCache<'sim>,
        atn_state: ATNStateRef,
        alt: i32,
    ) -> &'sim LexerDFAState<'sim> {
        let scratch = bumpalo::Bump::new();
        let mut configs = MutableLexerATNConfigSet::new(&scratch);
        configs.add(LexerATNConfig::new(
            atn_state,
            alt,
            PredictionContextRef::new_empty(),
        ));
        let proposed = ProposedDFAState::new(configs);
        let mut store = dfa.states.lock().unwrap();
        let state = proposed.finalize(cache, &store, dfa.edge_store().make_edge_set());
        store.add(state)
    }

    #[test]
    fn edge_set_and_edge_slot_sizes() {
        assert_eq!(
            size_of::<EdgeSet<'_, ATNConfigSet<'_>>>(),
            size_of::<EdgeSet<'_, LexerATNConfigSet<'_>>>()
        );
        assert_eq!(
            size_of::<<ATNConfigSet<'_> as ConfigSet<'_>>::EdgeSlot>(),
            size_of::<AtomicI32>()
        );
        assert_eq!(
            size_of::<<LexerATNConfigSet<'_> as ConfigSet<'_>>::EdgeSlot>(),
            size_of::<AtomicPtr<()>>()
        );
    }

    #[test]
    fn atomic_ptr_edge_slot_roundtrip() {
        static ATN_INSTANCE: LazyLock<ATN> =
            LazyLock::new(|| build_test_atn(ATNType::Lexer, 10, 1));
        let atn: &'static ATN = &ATN_INSTANCE;
        let edge_store = Arc::new(EdgeSetStore::<LexerATNConfigSet<'_>>::new(atn));
        let state = Box::new(DFAState::new(
            0,
            LexerATNConfigSet::new_empty(),
            EdgeSet::new(&edge_store),
            &[],
        ));
        let dfa = LexerDFA::new(atn.make_state_ref(0), 0, Arc::clone(&edge_store));

        let slot = <AtomicPtr<()> as EdgeSlot>::empty();
        assert!(unsafe { slot.resolve(&dfa) }.is_none());

        let err = dfa.get_error_state();
        slot.store_target(err);
        let resolved_err = unsafe { slot.resolve(&dfa) }.unwrap();
        assert!(std::ptr::eq(resolved_err, err));
        assert!(resolved_err.is_error_state());

        let state_ref: &LexerDFAState<'_> = &state;
        slot.store_target(state_ref);
        let resolved = unsafe { slot.resolve(&dfa) }.unwrap();
        assert!(std::ptr::eq(resolved, state_ref));
        assert_eq!(resolved.state_number(), 0);

        dfa.set_edge(state_ref, b'a' as usize, state_ref);
        dfa.set_edge(state_ref, b'b' as usize, err);
        assert!(std::ptr::eq(
            dfa.get_edge(state_ref, b'a' as usize).unwrap(),
            state_ref
        ));
        assert!(std::ptr::eq(
            dfa.get_edge(state_ref, b'b' as usize).unwrap(),
            err
        ));
    }

    #[test]
    fn parser_dfa_edges_use_state_numbers() {
        static ATN_INSTANCE: LazyLock<ATN> =
            LazyLock::new(|| build_test_atn(ATNType::Parser, 10, 40));
        let atn: &'static ATN = &ATN_INSTANCE;
        static CACHE: LazyLock<PredictionContextCache<'static>> =
            LazyLock::new(PredictionContextCache::new);
        let cache: &'static PredictionContextCache<'static> = &CACHE;
        let edge_store = Arc::new(EdgeSetStore::<ATNConfigSet<'_>>::new(atn));
        let dfa = ParserDFA::new(atn.make_state_ref(0), 0, edge_store);

        let states: Vec<_> = (0..40)
            .map(|i| add_parser_state(&dfa, cache, atn.make_state_ref(i), 1))
            .collect();
        let (s0, s1, s2, s35) = (states[0], states[1], states[2], states[35]);

        assert!(dfa.get_edge(s0, 1).is_none());
        assert_eq!(dfa.edge_set_bytes(), 0);

        let err = dfa.get_error_state();
        assert!(err.is_error_state());
        assert!(dfa.get_edge(err, 0).is_none());

        dfa.set_edge(s0, 1, s1);
        dfa.set_edge(s0, 2, s35);
        dfa.set_edge(s0, 3, err);
        dfa.set_edge(s35, 4, s2);

        assert!(std::ptr::eq(dfa.get_edge(s0, 1).unwrap(), s1));
        assert!(std::ptr::eq(dfa.get_edge(s0, 2).unwrap(), s35));
        let got_err = dfa.get_edge(s0, 3).unwrap();
        assert!(got_err.is_error_state());
        assert!(std::ptr::eq(got_err, err));
        assert!(std::ptr::eq(dfa.get_edge(s35, 4).unwrap(), s2));
        assert!(dfa.get_edge(s0, 0).is_none());
        assert!(dfa.get_edge(s0, 999).is_none());
        assert!(dfa.get_edge(s2, 0).is_none());

        let enumerated: Vec<_> = dfa
            .enumerate_edges()
            .into_iter()
            .map(|(from, sym, to)| (from.state_number(), sym, to.state_number()))
            .collect();
        assert_eq!(enumerated, vec![(0, 1, 1), (0, 2, 35), (35, 4, 2)]);

        assert_eq!(dfa.edge_set_bytes(), 2 * (10 + 2) * size_of::<AtomicI32>());
    }

    #[test]
    fn lexer_dfa_edges_use_pointers() {
        static ATN_INSTANCE: LazyLock<ATN> =
            LazyLock::new(|| build_test_atn(ATNType::Lexer, 10, 40));
        let atn: &'static ATN = &ATN_INSTANCE;
        static CACHE: LazyLock<PredictionContextCache<'static>> =
            LazyLock::new(PredictionContextCache::new);
        let cache: &'static PredictionContextCache<'static> = &CACHE;
        let edge_store = Arc::new(EdgeSetStore::<LexerATNConfigSet<'_>>::new(atn));
        let dfa = LexerDFA::new(atn.make_state_ref(0), 0, edge_store);

        let states: Vec<_> = (0..40)
            .map(|i| add_lexer_state(&dfa, cache, atn.make_state_ref(i), 1))
            .collect();
        let (s0, s1, s2, s35) = (states[0], states[1], states[2], states[35]);
        dfa.set_s0(s0);

        assert!(dfa.get_edge(s0, b'a' as usize).is_none());
        assert_eq!(dfa.edge_set_bytes(), 0);

        let err = dfa.get_error_state();
        assert!(err.is_error_state());
        assert!(dfa.get_edge(err, b'a' as usize).is_none());

        dfa.set_edge(s0, b'a' as usize, s1);
        dfa.set_edge(s0, b'b' as usize, s35);
        dfa.set_edge(s0, b'c' as usize, err);
        dfa.set_edge(s35, b'z' as usize, s2);

        assert!(std::ptr::eq(dfa.get_edge(s0, b'a' as usize).unwrap(), s1));
        assert!(std::ptr::eq(dfa.get_edge(s0, b'b' as usize).unwrap(), s35));
        let got_err = dfa.get_edge(s0, b'c' as usize).unwrap();
        assert!(got_err.is_error_state());
        assert!(std::ptr::eq(got_err, err));
        assert!(std::ptr::eq(dfa.get_edge(s35, b'z' as usize).unwrap(), s2));
        assert!(dfa.get_edge(s0, b'd' as usize).is_none());
        assert!(dfa.get_edge(s0, LEXER_DFA_EDGE_SET_SIZE).is_none());
        assert!(dfa.get_edge(s2, b'a' as usize).is_none());

        dfa.set_edge(s0, b'a' as usize, s2);
        assert!(std::ptr::eq(dfa.get_edge(s0, b'a' as usize).unwrap(), s2));

        let enumerated: Vec<_> = dfa
            .enumerate_edges()
            .into_iter()
            .map(|(from, sym, to)| (from.state_number(), sym, to.state_number()))
            .collect();
        assert_eq!(
            enumerated,
            vec![
                (0, b'a' as usize, 2),
                (0, b'b' as usize, 35),
                (35, b'z' as usize, 2),
            ]
        );
        assert_eq!(
            dfa.to_lexer_string(),
            "s0-'a'->s2\ns0-'b'->s35\ns35-'z'->s2\n"
        );

        assert_eq!(
            dfa.edge_set_bytes(),
            2 * LEXER_DFA_EDGE_SET_SIZE * size_of::<AtomicPtr<()>>()
        );
    }
}
