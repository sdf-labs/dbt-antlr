use std::fmt::{Debug, Error, Formatter};
use std::hash::{Hash, Hasher};

use crate::atn::atn_state::ATNStateRef;
use crate::atn::lexer_action_executor::LexerActionExecutor;
use crate::atn::prediction_context::PredictionContextRef;
use crate::atn::semantic_context::SemanticContext;
use crate::dfa::FinalizeStore;
use crate::PredictionContextCache;

pub trait ATNConfigType<'ephemeral>: PartialEq + Eq + Hash + Debug + Clone {}

const SUPPRESS_PRECEDENCE_FILTER: i32 = 0x40000000;

/// Taint bits of the compile-time parser DFA analysis (feature
/// `static-dfa-build`, see [`crate::analysis`]).
///
/// The analysis keeps them in its own per-config side maps instead of on
/// [`ATNConfig::reaches_into_outer_context`]: a config set's taint must not
/// become part of the DFA state identity, or the same set reached by two paths
/// would intern as two states.
pub const BOUNDARY_TAINT: i32 = 1;
pub const PRECPRED_TAINT: i32 = 2;
pub const WIDENED_TAINT: i32 = 4;
/// A config of a precedence decision that consumed input outside the operator
/// loop: the token belongs to neither an enclosing invocation of the loop nor
/// an invocation that such a loop started.
pub const FOREIGN_CONSUME_TAINT: i32 = 8;
/// Reserved for the guarded-take and guarded-iterate analyses: a position an
/// exit lineage had to pass through.
pub const ROOTED_TAINT: i32 = 16;
pub const PRED_TAINT: i32 = 32;
/// The config was reached at least once *without* popping the decision
/// boundary. The boundary analysis has to keep both facts: a config that is
/// reached both inside the decision and through a boundary pop is "mixed
/// usage", and mixed usage is never trusted, no matter which path is found
/// first.
pub const INTERIOR_TAINT: i32 = 64;
/// The config popped the decision boundary and then called a rule from a
/// position outside the discipline of its decision: the operator loop of a
/// precedence decision, or the take path of an optional-postfix decision. The
/// tokens that the config consumes from then on are foreign to the decision.
/// Widening and merged contexts can remove the frame of that call, so the
/// analysis keeps this fact as taint and not in the context.
pub const FOREIGN_LINEAGE_TAINT: i32 = 128;
/// The boundary chase returned the config into the rule of its decision, in
/// the middle of an alternative of an enclosing invocation. The config has not
/// reached the decision state since then. Until it does, it consumes and calls
/// for that alternative, not for the decision.
pub const MIDWAY_TAINT: i32 = 256;

/// The set holds at least one path that has not been rooted yet. A
/// [`ROOTED_TAINT`] path and a clean path can merge at the same
/// `(state, alternative)` key, and the OR-ed taint then claims that the clean
/// path is rooted too. The analysis keeps both facts so that the next foreign
/// consumption still collects the clean path's guard roots, and clears this
/// bit once that consumption roots every branch of its context.
pub const UNROOTED_TAINT: i32 = 512;

/// A [`ROOTED_TAINT`] path and a path without it merged at the same
/// `(state, alternative)` key. The key keeps the fact after its unrooted paths
/// have collected their roots, because a later boundary pop opens a caller
/// frame that the roots collected so far do not describe.
pub const MIXED_ROOT_TAINT: i32 = 1024;

#[derive(Clone)]
pub struct ATNConfig<'ephemeral> {
    state: ATNStateRef,
    alt: i32,
    context: Option<PredictionContextRef<'ephemeral>>,
    semantic_context: &'ephemeral SemanticContext<'ephemeral>,
    pub reaches_into_outer_context: i32,
}

impl Eq for ATNConfig<'_> {}

impl PartialEq for ATNConfig<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.get_state() == other.get_state()
            && self.get_alt() == other.get_alt()
            && self.context == other.context
            && self.semantic_context == other.semantic_context
            && self.is_precedence_filter_suppressed() == other.is_precedence_filter_suppressed()
    }
}

impl Hash for ATNConfig<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        state.write_i32(self.get_state().get_state_number());
        state.write_i32(self.get_alt());
        match self.get_context() {
            None => state.write_i32(0),
            Some(c) => c.hash(state),
        }
        self.semantic_context.hash(state);
    }
}

impl Debug for ATNConfig<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        f.write_fmt(format_args!(
            "({:?},{},[{}]",
            self.state,
            self.alt,
            self.context.unwrap()
        ))?;
        if self.reaches_into_outer_context > 0 {
            f.write_fmt(format_args!(",up={}", self.reaches_into_outer_context))?;
        }

        f.write_str(")")
    }
}

impl<'ephemeral> ATNConfigType<'ephemeral> for ATNConfig<'ephemeral> {}

impl<'ephemeral> ATNConfig<'ephemeral> {
    pub fn new(
        state: ATNStateRef,
        alt: i32,
        context: Option<PredictionContextRef<'ephemeral>>,
    ) -> Self {
        ATNConfig {
            state,
            alt,
            context,
            semantic_context: &SemanticContext::NONE,
            reaches_into_outer_context: 0,
        }
    }

    pub fn with_semantic_context(
        self,
        semantic_context: &'ephemeral SemanticContext<'ephemeral>,
    ) -> Self {
        ATNConfig {
            semantic_context,
            ..self
        }
    }

    pub fn with_state(self, state: ATNStateRef) -> Self {
        Self { state, ..self }
    }

    pub fn with_prediction_context(
        self,
        context: Option<impl Into<PredictionContextRef<'ephemeral>>>,
    ) -> Self {
        ATNConfig {
            context: context.map(|c| c.into()),
            ..self
        }
    }

    pub(crate) fn finalize<'sim>(
        self,
        cache: &'sim PredictionContextCache,
        store: &impl FinalizeStore<'sim>,
    ) -> ATNConfig<'sim> {
        ATNConfig {
            context: self.context.map(|c| cache.get_shared_context(&c)),
            semantic_context: store.alloc_semantic_context(|| self.semantic_context.promote(store))
                as &'sim _,
            ..self
        }
    }

    pub fn get_state(&self) -> ATNStateRef {
        self.state
    }

    pub fn get_alt(&self) -> i32 {
        self.alt
    }

    pub fn get_context(&self) -> Option<PredictionContextRef<'ephemeral>> {
        self.context
    }

    pub fn semantic_context(&self) -> &'ephemeral SemanticContext<'ephemeral> {
        self.semantic_context
    }

    pub fn take_context(&mut self) -> PredictionContextRef<'ephemeral> {
        self.context.take().unwrap()
    }

    pub fn set_context(&mut self, context: PredictionContextRef<'ephemeral>) {
        self.context = Some(context);
    }

    pub fn get_reaches_into_outer_context(&self) -> i32 {
        self.reaches_into_outer_context
    }

    pub fn set_reaches_into_outer_context(&mut self, _v: i32) {
        self.reaches_into_outer_context = _v
    }

    #[inline]
    pub fn is_precedence_filter_suppressed(&self) -> bool {
        self.reaches_into_outer_context & SUPPRESS_PRECEDENCE_FILTER != 0
    }

    pub fn set_precedence_filter_suppressed(&mut self, value: bool) {
        if value {
            self.reaches_into_outer_context |= SUPPRESS_PRECEDENCE_FILTER;
        } else {
            self.reaches_into_outer_context &= !SUPPRESS_PRECEDENCE_FILTER;
        }
    }
}

#[derive(Clone)]
pub struct LexerATNConfig<'ephemeral> {
    base: ATNConfig<'ephemeral>,
    lexer_action_executor: usize, // Option<&'ephemeral LexerActionExecutor<'ephemeral>>,
                                  // passed_through_non_greedy_decision: bool,
}

const _: () = assert!(align_of::<LexerActionExecutor<'static>>() >= 2);
impl Debug for LexerATNConfig<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        f.write_fmt(format_args!(
            "LexerATNConfig({:?},lexer_action_executor={:?},passed_through_non_greedy_decision={})",
            self.base,
            self.get_lexer_executor(),
            self.has_passed_through_non_greedy_decision()
        ))
    }
}

impl Hash for LexerATNConfig<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.base.hash(state);

        state.write_i32(if self.has_passed_through_non_greedy_decision() {
            1
        } else {
            0
        });
        match self.get_lexer_executor() {
            None => state.write_i32(0),
            Some(ex) => ex.hash(state),
        }
    }
}

impl<'ephemeral> PartialEq for LexerATNConfig<'ephemeral> {
    fn eq(&self, other: &Self) -> bool {
        self.base == other.base
            && self.has_passed_through_non_greedy_decision()
                == other.has_passed_through_non_greedy_decision()
            && self.get_lexer_executor() == other.get_lexer_executor()
    }
}

impl Eq for LexerATNConfig<'_> {}

impl<'ephemeral> ATNConfigType<'ephemeral> for LexerATNConfig<'ephemeral> {}

impl<'ephemeral> LexerATNConfig<'ephemeral> {
    pub fn new(state: ATNStateRef, alt: i32, context: PredictionContextRef<'ephemeral>) -> Self {
        let base = ATNConfig::new(state, alt, Some(context));
        LexerATNConfig {
            base,
            lexer_action_executor: 0,
            // passed_through_non_greedy_decision: false,
        }
    }

    pub fn with_state(self, state: ATNStateRef) -> Self {
        let passed_through_non_greedy_decision = self.has_passed_through_non_greedy_decision()
            || state.is_nongreedy_decision() == Some(true);
        Self {
            base: self.base.with_state(state),
            lexer_action_executor: self.lexer_action_executor & !1
                | (passed_through_non_greedy_decision as usize),
        }
    }

    pub fn with_prediction_context(
        self,
        context: Option<impl Into<PredictionContextRef<'ephemeral>>>,
    ) -> Self {
        Self {
            base: self.base.with_prediction_context(context),
            ..self
        }
    }

    pub(crate) fn finalize<'sim>(
        self,
        cache: &'sim PredictionContextCache,
        store: &impl FinalizeStore<'sim>,
    ) -> LexerATNConfig<'sim> {
        let has_passed_through_non_greedy_decision = self.has_passed_through_non_greedy_decision();
        let lexer_action_executor = self
            .get_lexer_executor()
            .map(|ex| store.alloc_lexer_action_executor(|| ex.promote(store)));
        LexerATNConfig {
            base: self.base.finalize(cache, store),
            lexer_action_executor: lexer_action_executor
                .map_or(0, |ex| (ex as *const LexerActionExecutor) as usize)
                | (has_passed_through_non_greedy_decision as usize),
        }
    }

    pub(crate) fn with_lexer_executor(
        self,
        lexer_action_executor: Option<&'ephemeral LexerActionExecutor>,
    ) -> Self {
        let has_passed_through_non_greedy_decision = self.has_passed_through_non_greedy_decision();
        let lexer_action_executor =
            lexer_action_executor.map_or(0, |ex| (ex as *const LexerActionExecutor) as usize);
        Self {
            lexer_action_executor: lexer_action_executor
                | (has_passed_through_non_greedy_decision as usize),
            ..self
        }
    }

    pub fn get_state(&self) -> ATNStateRef {
        self.base.get_state()
    }

    pub fn get_alt(&self) -> i32 {
        self.base.get_alt()
    }

    pub fn get_context(&self) -> Option<PredictionContextRef<'ephemeral>> {
        self.base.get_context()
    }

    pub fn semantic_context(&self) -> &'ephemeral SemanticContext<'ephemeral> {
        self.base.semantic_context()
    }

    pub fn take_context(&mut self) -> PredictionContextRef<'ephemeral> {
        self.base.take_context()
    }

    pub fn set_context(&mut self, context: PredictionContextRef<'ephemeral>) {
        self.base.set_context(context);
    }

    pub fn get_reaches_into_outer_context(&self) -> i32 {
        self.base.get_reaches_into_outer_context()
    }

    pub fn set_reaches_into_outer_context(&mut self, v: i32) {
        self.base.set_reaches_into_outer_context(v);
    }

    #[inline]
    pub fn is_precedence_filter_suppressed(&self) -> bool {
        self.base.is_precedence_filter_suppressed()
    }

    pub fn set_precedence_filter_suppressed(&mut self, v: bool) {
        self.base.set_precedence_filter_suppressed(v);
    }

    #[inline]
    pub(crate) fn get_lexer_executor(&self) -> Option<&'ephemeral LexerActionExecutor<'ephemeral>> {
        let ptr = self.lexer_action_executor & !1;
        if ptr == 0 {
            None
        } else {
            Some(unsafe { &*(ptr as *const LexerActionExecutor) })
        }
    }

    #[inline]
    pub fn has_passed_through_non_greedy_decision(&self) -> bool {
        (self.lexer_action_executor & 1) != 0
    }

    /// Sets the non-greedy bit directly. The static lexer DFA resume path
    /// uses it to rebuild a config with the exact serialized flag
    /// (`with_state` can only set the bit, never clear it).
    pub(crate) fn set_passed_through_non_greedy_decision(&mut self, v: bool) {
        self.lexer_action_executor = (self.lexer_action_executor & !1) | (v as usize);
    }
}
