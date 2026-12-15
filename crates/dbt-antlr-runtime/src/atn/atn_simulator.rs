use std::cell::OnceCell;
use std::fmt::{Debug, Error, Formatter};
use std::ops::Deref;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, RwLock};
use std::vec::Vec;

use crate::atn::atn_config_set::{ATNConfigSet, ConfigSet, LexerATNConfigSet};
use crate::atn::prediction_context::PredictionContextCache;
use crate::atn::ATN;
use crate::bump_pool::ScratchSlot;
use crate::dfa::static_lexer_dfa::StaticLexerTables;
use crate::dfa::static_parser_dfa::StaticParserTables;
use crate::dfa::{EdgeSetStore, DFA};
use crate::errors::ANTLRError;
use crate::Arena;

#[cfg(feature = "perf-counters")]
use crate::atn::predict_timing;

pub type LexerATNSimulatorManager = ATNSimulatorMan<LexerATNConfigSet<'static>>;
pub type ParserATNSimulatorManager = ATNSimulatorMan<ATNConfigSet<'static>>;

pub trait IATNSimulator<'sim, CS>
where
    CS: ConfigSet<'sim>,
{
    fn atn(&self) -> &'static ATN;
    fn shared_context_cache(&self) -> &'sim PredictionContextCache<'sim>;
    fn decision_to_dfa(&self, decision: usize) -> Option<&'sim DFA<'sim, CS>>;
}

pub(crate) struct SimulatorCaches<'sim, CS>
where
    CS: ConfigSet<'sim> + 'sim,
{
    shared_context_cache: Arc<NotifyOnDrop<PredictionContextCache<'sim>>>,
    decision_to_dfa: Arc<NotifyOnDrop<Vec<DFA<'sim, CS>>>>,
}
pub(crate) trait CacheProvider<'sim, CS: ConfigSet<'sim>> {
    fn acquire_caches(&self) -> SimulatorCaches<'sim, CS>;
}

pub struct BaseATNSimulator<'sim, CS>
where
    CS: ConfigSet<'sim> + 'sim,
{
    pub atn: &'static ATN,
    pub(crate) static_lexer_tables: Option<&'static StaticLexerTables>,
    pub(crate) static_parser_tables: Option<&'static StaticParserTables>,
    manager: &'sim (dyn CacheProvider<'sim, CS> + 'sim),
    caches: OnceCell<SimulatorCaches<'sim, CS>>,
    allocation_limit_bytes: usize,
    pub(crate) scratch: ScratchSlot,

    #[cfg(feature = "perf-counters")]
    pub(crate) adaptive_predict_invocations: &'static AtomicUsize,
    #[cfg(feature = "perf-counters")]
    pub(crate) adaptive_predict_full_ll_invocations: &'static AtomicUsize,
    #[cfg(feature = "perf-counters")]
    pub(crate) adaptive_predict_time: predict_timing::Sink,
    #[cfg(feature = "perf-counters")]
    pub(crate) full_ll_time: predict_timing::Sink,
}

impl<'sim, CS: ConfigSet<'sim>> Debug for BaseATNSimulator<'sim, CS> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        f.write_str("BaseATNSimulator { .. }")
    }
}

macro_rules! dfa_sum_method {
    ($name:ident, $inner:ident) => {
        pub fn $name(&self) -> usize {
            self.caches.get().map_or(0, |caches| {
                caches.decision_to_dfa.iter().map(|dfa| dfa.$inner()).sum()
            })
        }
    };
    ($name:ident) => {
        dfa_sum_method!($name, $name);
    };
}

impl<'sim, CS: ConfigSet<'sim>> BaseATNSimulator<'sim, CS> {
    #[inline]
    fn caches(&self) -> &SimulatorCaches<'sim, CS> {
        if let Some(caches) = self.caches.get() {
            caches
        } else {
            self.init_caches()
        }
    }

    #[cold]
    #[inline(never)]
    fn init_caches(&self) -> &SimulatorCaches<'sim, CS> {
        self.caches.get_or_init(|| self.manager.acquire_caches())
    }

    pub fn total_allocated_bytes(&self) -> usize {
        self.context_cache_bytes() + self.dfa_bytes() + self.edge_set_bytes()
    }

    pub fn context_cache_bytes(&self) -> usize {
        self.caches
            .get()
            .map_or(0, |caches| caches.shared_context_cache.allocated_bytes())
    }

    pub fn edge_set_bytes(&self) -> usize {
        self.caches.get().map_or(0, |caches| {
            caches
                .decision_to_dfa
                .iter()
                .next()
                .map_or(0, |dfa| dfa.edge_set_bytes())
        })
    }

    /// The static parser DFA tables of the simulator, `None` when the parser
    /// was generated without `--static-parser-dfa`.
    #[inline]
    pub fn static_parser_tables(&self) -> Option<&'static StaticParserTables> {
        self.static_parser_tables
    }

    dfa_sum_method!(dfa_bytes, allocated_bytes);
    dfa_sum_method!(dfa_state_bytes);

    #[inline]
    pub fn check_allocation_limit(&self) -> Result<(), ANTLRError> {
        if self.allocation_limit_bytes > 0
            && self.total_allocated_bytes() > self.allocation_limit_bytes
        {
            Err(ANTLRError::dfa_cache_limit_exceeded(
                self.allocation_limit_bytes,
                self.context_cache_bytes(),
                self.dfa_bytes(),
            ))
        } else {
            Ok(())
        }
    }
}

impl<'sim, CS: ConfigSet<'sim>> IATNSimulator<'sim, CS> for BaseATNSimulator<'sim, CS> {
    fn atn(&self) -> &'static ATN {
        self.atn
    }

    fn shared_context_cache(&self) -> &'sim PredictionContextCache<'sim> {
        let caches = self.caches();
        unsafe {
            std::mem::transmute::<&PredictionContextCache<'sim>, &'sim PredictionContextCache<'sim>>(
                &caches.shared_context_cache,
            )
        }
    }

    #[inline]
    fn decision_to_dfa(&self, decision: usize) -> Option<&'sim DFA<'sim, CS>> {
        self.caches()
            .decision_to_dfa
            .get(decision)
            .map(|dfa| unsafe { std::mem::transmute::<&DFA<'sim, CS>, &'sim DFA<'sim, CS>>(dfa) })
    }
}

pub struct ATNSimulatorMan<CS>
where
    CS: ConfigSet<'static> + 'static,
{
    atn: &'static ATN,
    static_lexer_tables: Option<&'static StaticLexerTables>,
    static_parser_tables: Option<&'static StaticParserTables>,
    allocation_limit_bytes: AtomicUsize,
    is_resetting: AtomicBool,
    shared_context_cache: RwLock<Arc<NotifyOnDrop<PredictionContextCache<'static>>>>,
    decision_to_dfa: RwLock<Arc<NotifyOnDrop<Vec<DFA<'static, CS>>>>>,
    context_cache_sentinel: SentinelGuard,
    decision_to_dfa_sentinel: SentinelGuard,

    #[cfg(feature = "perf-counters")]
    adaptive_predict_invocations: &'static AtomicUsize,
    #[cfg(feature = "perf-counters")]
    adaptive_predict_full_ll_invocations: &'static AtomicUsize,
    #[cfg(feature = "perf-counters")]
    adaptive_predict_time: &'static predict_timing::Accumulator,
    #[cfg(feature = "perf-counters")]
    full_ll_time: &'static predict_timing::Accumulator,
}

impl<CS> Debug for ATNSimulatorMan<CS>
where
    CS: ConfigSet<'static> + 'static,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ATNSimulatorMan").finish_non_exhaustive()
    }
}

impl<CS: ConfigSet<'static> + 'static> ATNSimulatorMan<CS> {
    pub fn new(atn: &'static ATN) -> Self {
        Self::with_parts(atn, None, None)
    }

    /// Manager for a generated lexer with static DFA tables
    /// (`--static-lexer-dfa`): simulators built from this manager tokenize
    /// through the table walker, with the ATN kept for the lazy fallback of
    /// escape edges and modes without a table. See
    /// [`crate::dfa::static_lexer_dfa::StaticLexerTables`].
    ///
    /// Panics when the tables reference invalid ATN states or lexer actions.
    pub fn new_with_static_lexer_tables(
        atn: &'static ATN,
        tables: &'static StaticLexerTables,
    ) -> Self {
        tables.validate_for_atn(atn);
        Self::with_parts(atn, Some(tables), None)
    }

    /// Manager for a generated parser with static parser DFA tables
    /// (`--static-parser-dfa`): `BaseParser::dfa_predict` predicts from the
    /// tables, and the ATN stays for the adaptive fallback of the escape
    /// states. See [`crate::dfa::static_parser_dfa::StaticParserTables`].
    ///
    /// Panics when the tables reference invalid ATN decisions or states.
    pub fn new_with_static_parser_tables(
        atn: &'static ATN,
        tables: &'static StaticParserTables,
    ) -> Self {
        if let Err(error) = tables.validate_for_atn(atn) {
            panic!("invalid static parser DFA tables: {error}; regenerate the parser");
        }
        Self::with_parts(atn, None, Some(tables))
    }

    /// Manager for an ATN-less lexer: one whose grammar the tool proved
    /// fully static (`--static-lexer-dfa`) and whose generated code therefore
    /// embeds only the static lexer tables, no ATN. The simulator built
    /// from this manager tokenizes off `tables` alone; its `atn` is a
    /// shared empty sentinel and its lazy DFA vec is empty, so any
    /// (unreachable) attempt to drive it down the general simulator path
    /// fails instead of silently mis-tokenizing.
    ///
    /// Panics when the tables carry ATN-relative references (escape
    /// continuations).
    pub fn new_static_lexer(tables: &'static StaticLexerTables) -> Self {
        let atn = empty_lexer_atn();
        tables.validate_for_atn(atn);
        Self::with_parts(atn, Some(tables), None)
    }

    fn with_parts(
        atn: &'static ATN,
        static_lexer_tables: Option<&'static StaticLexerTables>,
        static_parser_tables: Option<&'static StaticParserTables>,
    ) -> Self {
        let context_cache_sentinel = SentinelGuard::new();
        let decision_to_dfa_sentinel = SentinelGuard::new();
        let decision_to_dfa = NotifyOnDrop::new(make_dfa_vec::<CS>(atn), &decision_to_dfa_sentinel);
        let shared_context_cache =
            NotifyOnDrop::new(PredictionContextCache::new(), &context_cache_sentinel);

        Self {
            atn,
            static_lexer_tables,
            static_parser_tables,
            allocation_limit_bytes: AtomicUsize::new(0),
            is_resetting: AtomicBool::new(false),
            shared_context_cache: RwLock::new(Arc::new(shared_context_cache)),
            decision_to_dfa: RwLock::new(Arc::new(decision_to_dfa)),
            context_cache_sentinel,
            decision_to_dfa_sentinel,

            #[cfg(feature = "perf-counters")]
            adaptive_predict_invocations: Box::leak(Box::new(AtomicUsize::new(0))),
            #[cfg(feature = "perf-counters")]
            adaptive_predict_full_ll_invocations: Box::leak(Box::new(AtomicUsize::new(0))),
            #[cfg(feature = "perf-counters")]
            adaptive_predict_time: predict_timing::new_accumulator(),
            #[cfg(feature = "perf-counters")]
            full_ll_time: predict_timing::new_accumulator(),
        }
    }

    #[inline]
    pub fn get_simulator<'a: 'sim, 'sim>(
        &'a self,
        // Only used to ground the 'sim lifetime:
        _: &'sim Arena,
    ) -> BaseATNSimulator<'sim, CS::TransmutedType<'sim>> {
        BaseATNSimulator {
            atn: self.atn,
            static_lexer_tables: self.static_lexer_tables,
            static_parser_tables: self.static_parser_tables,
            manager: self,
            caches: OnceCell::new(),
            allocation_limit_bytes: self.get_allocation_limit_bytes(),
            scratch: ScratchSlot::new(),

            #[cfg(feature = "perf-counters")]
            adaptive_predict_invocations: self.adaptive_predict_invocations,
            #[cfg(feature = "perf-counters")]
            adaptive_predict_full_ll_invocations: self.adaptive_predict_full_ll_invocations,
            #[cfg(feature = "perf-counters")]
            adaptive_predict_time: predict_timing::sink(self.adaptive_predict_time),
            #[cfg(feature = "perf-counters")]
            full_ll_time: predict_timing::sink(self.full_ll_time),
        }
    }

    pub fn set_allocation_limit_bytes(&self, threshold: usize) {
        self.allocation_limit_bytes
            .store(threshold, Ordering::Relaxed);
    }

    pub fn get_allocation_limit_bytes(&self) -> usize {
        self.allocation_limit_bytes.load(Ordering::Relaxed)
    }

    #[cfg(feature = "perf-counters")]
    pub fn adaptive_predict_invocations(&self) -> usize {
        self.adaptive_predict_invocations.load(Ordering::Relaxed)
    }

    #[cfg(feature = "perf-counters")]
    pub fn adaptive_predict_full_ll_invocations(&self) -> usize {
        self.adaptive_predict_full_ll_invocations
            .load(Ordering::Relaxed)
    }

    #[cfg(feature = "perf-counters")]
    pub fn adaptive_predict_time_ns(&self) -> u64 {
        predict_timing::read_ns(self.adaptive_predict_time)
    }

    #[cfg(feature = "perf-counters")]
    pub fn full_ll_time_ns(&self) -> u64 {
        predict_timing::read_ns(self.full_ll_time)
    }

    #[allow(dead_code)]
    pub(crate) fn reset_dfa(&self) {
        let is_resetting = self.is_resetting.swap(true, Ordering::AcqRel);
        if is_resetting {
            return;
        }

        let new_decision_to_dfa = Arc::new(NotifyOnDrop::new(
            make_dfa_vec::<CS>(self.atn),
            &self.decision_to_dfa_sentinel,
        ));
        let mut dfa_lock = self.decision_to_dfa.write().unwrap();
        *dfa_lock = new_decision_to_dfa;
        // Drain all outstanding references to the old DFA vector before
        // releasing the write lock -- not necessary for correctness, but
        // prevents having multiple DFA vectors in memory at the same time
        self.decision_to_dfa_sentinel.wait();
        self.is_resetting.store(false, Ordering::Release);
    }

    pub(crate) fn reset_all(&self) {
        let is_resetting = self.is_resetting.swap(true, Ordering::AcqRel);
        if is_resetting {
            return;
        }

        let new_decision_to_dfa = Arc::new(NotifyOnDrop::new(
            make_dfa_vec::<CS>(self.atn),
            &self.decision_to_dfa_sentinel,
        ));
        let new_shared_context_cache = Arc::new(NotifyOnDrop::new(
            PredictionContextCache::new(),
            &self.context_cache_sentinel,
        ));

        let mut dfa_lock = self.decision_to_dfa.write().unwrap();
        let mut cache_lock = self.shared_context_cache.write().unwrap();

        *dfa_lock = new_decision_to_dfa;
        *cache_lock = new_shared_context_cache;

        // Drain all outstanding references to the old DFA vector and context
        // cache before releasing the write locks -- not necessary for
        // correctness, but prevents having multiple DFA vectors and context
        // caches in memory at the same time
        self.decision_to_dfa_sentinel.wait();
        self.context_cache_sentinel.wait();

        self.is_resetting.store(false, Ordering::Release);
    }
}
impl<'sim, CS: ConfigSet<'static> + 'static> CacheProvider<'sim, CS::TransmutedType<'sim>>
    for ATNSimulatorMan<CS>
{
    fn acquire_caches(&self) -> SimulatorCaches<'sim, CS::TransmutedType<'sim>> {
        let dfa_lock = self.decision_to_dfa.read().unwrap();
        SimulatorCaches {
            shared_context_cache: unsafe {
                std::mem::transmute::<
                    Arc<NotifyOnDrop<PredictionContextCache<'_>>>,
                    Arc<NotifyOnDrop<PredictionContextCache<'_>>>,
                >(self.shared_context_cache.read().unwrap().clone())
            },
            decision_to_dfa: unsafe {
                std::mem::transmute::<
                    Arc<NotifyOnDrop<Vec<DFA<'_, CS>>>>,
                    Arc<NotifyOnDrop<Vec<DFA<'_, <CS as ConfigSet<'_>>::TransmutedType<'_>>>>>,
                >(dfa_lock.clone())
            },
        }
    }
}

/// ATN sentinel for [`ATNSimulatorMan::new_static_lexer`]: a valid but
/// empty lexer ATN (no states, no decisions, no modes), so the lazy-DFA
/// machinery has nothing to work with and every ATN-driven code path
/// fails fast instead of silently mis-tokenizing.
fn empty_lexer_atn() -> &'static ATN {
    static EMPTY_LEXER_ATN: std::sync::LazyLock<ATN> =
        std::sync::LazyLock::new(|| ATN::new(crate::atn::atn_type::ATNType::Lexer, 0));
    &EMPTY_LEXER_ATN
}

fn make_dfa_vec<'x, CS: ConfigSet<'x>>(atn: &'static ATN) -> Vec<DFA<'x, CS>> {
    let edge_store = Arc::new(EdgeSetStore::new(atn));
    (0..atn.decision_to_state.len())
        .map(|decision| {
            DFA::<CS>::new(
                atn.get_decision_state(decision as i32),
                decision as i32,
                Arc::clone(&edge_store),
            )
        })
        .collect()
}

#[derive(Clone)]
struct SentinelGuard(Arc<(Mutex<bool>, Condvar)>);

impl SentinelGuard {
    fn new() -> Self {
        Self(Arc::new((Mutex::new(false), Condvar::new())))
    }

    fn wait(&self) {
        let (lock, cvar) = &*self.0;
        let mut guard = lock.lock().expect("SentinelGuard mutex poisoned");
        while !*guard {
            guard = cvar.wait(guard).expect("SentinelGuard condvar wait failed");
        }
        *guard = false;
    }

    fn notify(&self) {
        let (lock, cvar) = &*self.0;
        let mut guard = lock.lock().expect("SentinelGuard mutex poisoned");
        *guard = true;
        cvar.notify_all();
    }
}

struct NotifyOnDrop<T> {
    value: T,
    sentinel: SentinelGuard,
}

impl<T> NotifyOnDrop<T> {
    fn new(value: T, sentinel: &SentinelGuard) -> Self {
        Self {
            value,
            sentinel: sentinel.clone(),
        }
    }
}

impl<T> Deref for NotifyOnDrop<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

impl<T> Debug for NotifyOnDrop<T>
where
    T: Debug,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        self.value.fmt(f)
    }
}

impl<T> Drop for NotifyOnDrop<T> {
    fn drop(&mut self) {
        self.sentinel.notify();
    }
}
