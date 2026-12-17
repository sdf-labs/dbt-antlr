//! Base parser implementation
use std::borrow::{Borrow, Cow};
use std::cell::Cell;

use std::hash::Hasher;

#[cfg(feature = "perf-counters")]
use crate::atn::predict_timing;
#[cfg(feature = "perf-counters")]
use std::sync::atomic::Ordering;

use bit_set::BitSet;
use hashbrown::{DefaultHashBuilder, HashMap, HashSet};

use crate::atn::atn_config::ATNConfig;
use crate::atn::atn_config_set::{ATNConfigSet, MutableATNConfigSet};
use crate::atn::atn_simulator::{BaseATNSimulator, IATNSimulator};
use crate::atn::atn_state::{
    ATNState, ATNStateRef, ATNStateType, StarLoopEntryState, ATNSTATE_BLOCK_END,
};
use crate::atn::{ATN, INVALID_ALT};
use crate::dfa::{DFAState, PredPrediction, ProposedDFAState, DFA};
use crate::error_strategy::{sync_and_predict_again, ErrorStrategy, ErrorStrategyDelegate};
use crate::errors::ANTLRError;
use crate::int_stream::EOF;
use crate::parser::Parser;

use crate::atn::prediction_context::{
    NoopHasherBuilder, PredictionContext, PredictionContextCache, PredictionContextRef,
};
use crate::atn::prediction_mode::*;
use crate::atn::semantic_context::SemanticContext;
use crate::token::{OwningToken, Token, TOKEN_EOF, TOKEN_EPSILON};

use crate::atn::transition::{
    ActionTransition, PrecedencePredicateTransition, PredicateTransition, RuleTransition,
    Transition, TransitionType,
};
use crate::rule_context::RuleContext;
use crate::token_factory::TokenFactory;
use crate::token_stream::TokenStream;

/// ### The embodiment of the adaptive LL(*), ALL(*), parsing strategy.
///
/// <p>
/// The basic complexity of the adaptive strategy makes it harder to understand.
/// We begin with ATN simulation to build paths in a DFA. Subsequent prediction
/// requests go through the DFA first. If they reach a state without an edge for
/// the current symbol, the algorithm fails over to the ATN simulation to
/// complete the DFA path for the current input (until it finds a conflict state
/// or uniquely predicting state).</p>
///
/// <p>
/// All of that is done without using the outer context because we want to create
/// a DFA that is not dependent upon the rule invocation stack when we do a
/// prediction. One DFA works in all contexts. We avoid using context not
/// necessarily because it's slower, although it can be, but because of the DFA
/// caching problem. The closure routine only considers the rule invocation stack
/// created during prediction beginning in the decision rule. For example, if
/// prediction occurs without invoking another rule's ATN, there are no context
/// stacks in the configurations. When lack of context leads to a conflict, we
/// don't know if it's an ambiguity or a weakness in the strong LL(*) parsing
/// strategy (versus full LL(*)).</p>
///
/// <p>
/// When SLL yields a configuration set with conflict, we rewind the input and
/// retry the ATN simulation, this time using full outer context without adding
/// to the DFA. Configuration context stacks will be the full invocation stacks
/// from the start rule. If we get a conflict using full context, then we can
/// definitively say we have a true ambiguity for that input sequence. If we
/// don't get a conflict, it implies that the decision is sensitive to the outer
/// context. (It is not context-sensitive in the sense of context-sensitive
/// grammars.)</p>
///
/// <p>
/// The next time we reach this DFA state with an SLL conflict, through DFA
/// simulation, we will again retry the ATN simulation using full context mode.
/// This is slow because we can't save the results and have to "interpret" the
/// ATN each time we get that input.</p>
#[derive(Debug)]
pub struct ParserATNSimulator<'sim> {
    base: BaseATNSimulator<'sim, ATNConfigSet<'sim>>,
    prediction_mode: Cell<PredictionMode>,
    start_index: Cell<isize>,
}

/// Just a local helper structure to spoil function parameters as little as possible
struct Local<'input, 'arena, 'sim, 'scratch, 'cache, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
{
    outer_context: Option<&'arena dyn RuleContext<'arena>>,
    dfa_ref: &'sim DFA<'sim, ATNConfigSet<'sim>>,
    merge_cache: &'cache mut MergeCache<'scratch>,
    precedence: i32,
    state: i32,
    parser: &'cache mut (dyn Parser<'input, 'arena, TF> + 'cache),
}

impl<'input, 'arena, 'sim, 'scratch, 'cache, TF> Local<'input, 'arena, 'sim, 'scratch, 'cache, TF>
where
    'input: 'arena,
    TF: TokenFactory<'input, 'arena> + 'arena,
{
    fn input(&mut self) -> &mut dyn TokenStream<'input, 'arena, TF> {
        self.parser.get_input_stream_mut()
    }
    // fn seek(&mut self, i: isize) { self.input().seek(i) }
    fn outer_context(&self) -> Option<&'arena dyn RuleContext<'arena>> {
        self.outer_context
    }

    fn scratch(&self) -> &'scratch bumpalo::Bump {
        self.merge_cache.scratch
    }
}

impl<'sim> ParserATNSimulator<'sim> {
    /// creates new `ParserATNSimulator`
    pub fn new(base: BaseATNSimulator<'sim, ATNConfigSet<'sim>>) -> Self {
        ParserATNSimulator {
            base,
            prediction_mode: Cell::new(PredictionMode::LL),
            start_index: Cell::new(0),
        }
    }

    pub fn total_allocated_bytes(&self) -> usize {
        self.base.total_allocated_bytes()
    }

    /// The static parser DFA tables of the parser, `None` when it was
    /// generated without `--static-parser-dfa`.
    #[inline]
    pub fn static_parser_tables(
        &self,
    ) -> Option<&'static crate::dfa::static_parser_dfa::StaticParserTables> {
        self.base.static_parser_tables()
    }

    /// Returns current prediction mode
    pub fn get_prediction_mode(&self) -> PredictionMode {
        self.prediction_mode.get()
    }

    /// Sets current prediction mode
    pub fn set_prediction_mode(&self, v: PredictionMode) {
        self.prediction_mode.set(v)
    }

    /// Called by generated parser to choose an alternative when LL(1) parsing
    /// is not enough
    #[inline]
    pub fn adaptive_predict<'input, 'arena, TF, P>(
        &self,
        decision: i32,
        state: i32,
        parser: &mut P,
    ) -> Result<i32, ANTLRError>
    where
        'input: 'arena,
        'arena: 'sim,
        TF: TokenFactory<'input, 'arena> + 'arena,
        P: Parser<'input, 'arena, TF>,
    {
        // The error strategy type of generated parsers, so that this form and
        // `adaptive_predict_sync` share one copy of `adaptive_predict_with`.
        self.adaptive_predict_with(
            decision,
            state,
            parser,
            None::<&mut ErrorStrategyDelegate<'input, 'arena, TF>>,
        )
    }

    /// Predicts like [`Self::adaptive_predict`], and syncs at `state` with
    /// `err_handler` when the prediction finds no viable alternative.
    ///
    /// Generated parsers use this form at decisions whose subrule cannot end
    /// the rule. After each sync that consumed tokens, the prediction starts
    /// again.
    #[inline]
    pub fn adaptive_predict_sync<'input, 'arena, TF, P, E>(
        &self,
        decision: i32,
        state: i32,
        parser: &mut P,
        err_handler: &mut E,
    ) -> Result<i32, ANTLRError>
    where
        'input: 'arena,
        'arena: 'sim,
        TF: TokenFactory<'input, 'arena> + 'arena,
        P: Parser<'input, 'arena, TF>,
        E: ErrorStrategy<'input, 'arena, TF>,
    {
        self.adaptive_predict_with(decision, state, parser, Some(err_handler))
    }

    /// The prediction of [`Self::adaptive_predict`] and
    /// [`Self::adaptive_predict_sync`].
    ///
    /// The compiler makes a copy of this function for each parser type. Thus
    /// it contains only the DFA walk of [`Self::predict_warm`], which must use
    /// the concrete token stream of the parser to be fast. The ATN simulation
    /// gets the parser as a `dyn Parser`.
    #[inline(never)]
    fn adaptive_predict_with<'input, 'arena, TF, P, E>(
        &self,
        decision: i32,
        state: i32,
        parser: &mut P,
        err_handler: Option<&mut E>,
    ) -> Result<i32, ANTLRError>
    where
        'input: 'arena,
        'arena: 'sim,
        TF: TokenFactory<'input, 'arena> + 'arena,
        P: Parser<'input, 'arena, TF>,
        E: ErrorStrategy<'input, 'arena, TF>,
    {
        #[cfg(feature = "perf-counters")]
        let span = predict_timing::Span::start();
        let predicted = match self.predict_warm(decision, state, parser) {
            Some(predicted) => predicted,
            None => self.predict(decision, state, parser.as_dyn_parser_mut()),
        };
        #[cfg(feature = "perf-counters")]
        span.charge(self.base.adaptive_predict_time);
        match (predicted, err_handler) {
            (Err(error), Some(err_handler)) => {
                sync_and_predict_again(parser, err_handler, state, error, |parser| {
                    self.adaptive_predict(decision, state, parser)
                })
            }
            (predicted, _) => predicted,
        }
    }

    /// Predicts like [`Self::adaptive_predict`] for a type-erased parser.
    pub(crate) fn adaptive_predict_dyn<'input, 'arena, TF>(
        &self,
        decision: i32,
        state: i32,
        parser: &mut (dyn Parser<'input, 'arena, TF> + '_),
    ) -> Result<i32, ANTLRError>
    where
        'input: 'arena,
        'arena: 'sim,
        TF: TokenFactory<'input, 'arena> + 'arena,
    {
        #[cfg(feature = "perf-counters")]
        let span = predict_timing::Span::start();
        let predicted = self.predict(decision, state, parser);
        #[cfg(feature = "perf-counters")]
        span.charge(self.base.adaptive_predict_time);
        predicted
    }

    #[inline(never)]
    fn warm_start(
        &self,
        decision: i32,
        precedence: i32,
    ) -> Option<(
        &'sim DFA<'sim, ATNConfigSet<'sim>>,
        &'sim DFAState<'sim, ATNConfigSet<'sim>>,
    )> {
        let dfa = self
            .decision_to_dfa(decision as usize)
            .expect("decision is valid");
        let start = if dfa.is_precedence_dfa() {
            dfa.get_precedence_start_state(precedence)
        } else {
            dfa.s0()
        }?;
        Some((dfa, start))
    }

    /// Predicts with the DFA of `decision`, if the DFA has a path for the
    /// input.
    ///
    /// If the walk reaches an SLL conflict that needs full context, this
    /// function continues with the full context prediction at the conflict.
    ///
    /// Returns `None` if the walk reaches a missing edge, the error state, or
    /// a prediction with predicates. In these cases, the input stays at the
    /// decision start, and [`Self::predict`] must predict.
    #[inline(always)]
    fn predict_warm<'input, 'arena, TF, P>(
        &self,
        decision: i32,
        state: i32,
        parser: &mut P,
    ) -> Option<Result<i32, ANTLRError>>
    where
        'input: 'arena,
        'arena: 'sim,
        TF: TokenFactory<'input, 'arena> + 'arena,
        P: Parser<'input, 'arena, TF>,
    {
        enum Stop<'sim> {
            Alt(i32),
            Miss,
            Conflict(&'sim DFAState<'sim, ATNConfigSet<'sim>>),
        }

        let (dfa, mut previous) = self.warm_start(decision, parser.get_precedence())?;
        let sll = self.prediction_mode.get() == PredictionMode::SLL;
        let input = parser.get_input_stream_mut();
        let start_index = input.index();
        let mark = input.mark();
        let mut cursor = start_index;
        let mut token = input.la(1);
        let stop = loop {
            let Some(next) = dfa.get_edge(previous, (token + 1) as usize) else {
                break Stop::Miss;
            };
            if next.is_error_state() {
                break Stop::Miss;
            }
            if next.requires_full_context() && !sll {
                break Stop::Conflict(next);
            }
            if next.is_accept_state() {
                if next.predicates().is_empty() {
                    break Stop::Alt(next.prediction());
                }
                break Stop::Miss;
            }
            previous = next;
            if token != EOF {
                (cursor, token) = input.next_lookahead(cursor);
            }
        };
        let predicted = match stop {
            Stop::Alt(alt) => {
                #[cfg(feature = "perf-counters")]
                self.base
                    .adaptive_predict_invocations
                    .fetch_add(1, Ordering::Relaxed);
                Some(Ok(alt))
            }
            Stop::Miss => None,
            Stop::Conflict(conflict) => Some(self.predict_at_conflict(
                decision,
                state,
                parser.as_dyn_parser_mut(),
                conflict,
                start_index,
                cursor,
            )),
        };
        parser.get_input_stream_mut().release(mark);
        predicted
    }

    /// Predicts at the DFA state `conflict`, an SLL conflict that needs full
    /// context (see [`Self::exec_atn_at_conflict`]).
    #[inline(never)]
    fn predict_at_conflict<'input, 'arena, TF>(
        &self,
        decision: i32,
        state: i32,
        parser: &mut (dyn Parser<'input, 'arena, TF> + '_),
        conflict: &'sim DFAState<'sim, ATNConfigSet<'sim>>,
        start_index: isize,
        conflict_index: isize,
    ) -> Result<i32, ANTLRError>
    where
        'input: 'arena,
        'arena: 'sim,
        TF: TokenFactory<'input, 'arena> + 'arena,
    {
        #[cfg(feature = "perf-counters")]
        self.base
            .adaptive_predict_invocations
            .fetch_add(1, Ordering::Relaxed);

        self.start_index.set(start_index);
        parser.get_input_stream_mut().seek(conflict_index);
        let result = {
            let scratch = self.base.scratch.acquire();
            let mut merge_cache = MergeCache::new(&scratch);
            let mut local = Local {
                outer_context: parser.get_current_context().map(|ctx| ctx as _),
                dfa_ref: self
                    .decision_to_dfa(decision as usize)
                    .expect("decision is valid"),
                merge_cache: &mut merge_cache,
                precedence: parser.get_precedence(),
                state,
                parser,
            };
            self.exec_atn_at_conflict(&mut local, conflict)
        };
        parser.get_input_stream_mut().seek(start_index);
        result
    }

    /// Predicts with the ATN simulation, and adds the new states to the DFA.
    #[inline(never)]
    fn predict<'input, 'arena, TF>(
        &self,
        decision: i32,
        state: i32,
        parser: &mut (dyn Parser<'input, 'arena, TF> + '_),
    ) -> Result<i32, ANTLRError>
    where
        'input: 'arena,
        'arena: 'sim,
        TF: TokenFactory<'input, 'arena> + 'arena,
    {
        #[cfg(feature = "perf-counters")]
        self.base
            .adaptive_predict_invocations
            .fetch_add(1, Ordering::Relaxed);

        self.start_index.set(parser.get_input_stream_mut().index());
        let scratch = self.base.scratch.acquire();
        let mut merge_cache = MergeCache::new(&scratch);

        let mut local = Local {
            outer_context: parser.get_current_context().map(|ctx| ctx as _),
            dfa_ref: self
                .decision_to_dfa(decision as usize)
                .expect("decision is valid"),
            merge_cache: &mut merge_cache,
            precedence: parser.get_precedence(),
            state,
            parser,
        };
        //        4!("adaptive_predict decision {}, is_prec {}",decision,local.dfa.is_precedence_dfa());

        let m = local.input().mark();

        let result = (|| -> Result<i32, ANTLRError> {
            let s0 = {
                let dfa = local.dfa_ref;

                if dfa.is_precedence_dfa() {
                    dfa.get_precedence_start_state(
                        local.precedence, /*parser.get_precedence()*/
                    )
                } else {
                    dfa.s0()
                }
            };

            let s0 = if let Some(s) = s0 {
                s
            } else {
                let s0_closure = self.compute_start_state(
                    local.dfa_ref.borrow().atn_start_state,
                    // PredictionContext::from_rule_context::<'a,T::Node>(self.atn(), empty_ctx::<T::Node>().as_ref()),
                    PredictionContextRef::new_empty(),
                    false,
                    &mut local,
                )?;

                if local.dfa_ref.is_precedence_dfa() {
                    let dfa_ref = local.dfa_ref;

                    let s0_closure_updated = self.apply_precedence_filter(&s0_closure, &mut local);
                    // dfa_ref.set_s0_configs(s0_closure, self.shared_context_cache());
                    let new_s0 =
                        self.add_dfastate(dfa_ref, ProposedDFAState::new(s0_closure_updated))?;

                    dfa_ref.set_precedence_start_state(local.precedence, new_s0);
                    new_s0
                } else {
                    let dfa_ref = local.dfa_ref;
                    let s0 = self.add_dfastate(dfa_ref, ProposedDFAState::new(s0_closure))?;
                    dfa_ref.set_s0(s0);
                    s0
                }
            };

            self.exec_atn(&mut local, s0)
        })();

        local.input().seek(self.start_index.get());
        local.input().release(m);
        //        println!("result = {}", result);

        result
    }

    /// Prediction for a static table state where the construction found an SLL
    /// conflict (Tier 1 handoff).
    ///
    /// The static walk reached this state by consuming the same lookahead the
    /// lazy simulation would have consumed, and Stage 1 SLL has already
    /// terminated in conflict. In SLL mode the conflict's lowest alternative is
    /// the answer, so prediction is O(1). In LL mode the answer needs the
    /// parser's outer context, so prediction restarts at Stage 2 directly
    /// instead of re-walking `la(1)..la(k)` through Stage 1 to rediscover the
    /// conflict.
    #[inline(never)]
    pub fn adaptive_predict_conflict<'input, 'arena, TF>(
        &self,
        decision: i32,
        state: i32,
        sll_min_alt: i32,
        parser: &mut (dyn Parser<'input, 'arena, TF> + '_),
    ) -> Result<i32, ANTLRError>
    where
        'input: 'arena,
        'arena: 'sim,
        TF: TokenFactory<'input, 'arena> + 'arena,
    {
        let dfa_ref = self
            .decision_to_dfa(decision as usize)
            .expect("decision is valid");
        // A precedence loop restart has to reapply the precedence filter, which
        // only the lazy path does, so those decisions take it.
        if dfa_ref.is_precedence_dfa() {
            return self.adaptive_predict_dyn(decision, state, parser);
        }
        match self.prediction_mode.get() {
            PredictionMode::SLL => return Ok(sll_min_alt),
            // Exact-ambiguity detection reports through the ambiguity path of
            // `adaptive_predict`, so that mode keeps the lazy route.
            PredictionMode::LL_EXACT_AMBIG_DETECTION => {
                return self.adaptive_predict_dyn(decision, state, parser)
            }
            PredictionMode::LL => {}
        }

        // The caller rewound the input to the decision start and keeps its own
        // mark, so this routine neither marks again nor rewinds first.
        let start_index = parser.get_input_stream_mut().index();
        self.start_index.set(start_index);
        let scratch = self.base.scratch.acquire();
        let mut merge_cache = MergeCache::new(&scratch);
        let mut local = Local {
            outer_context: parser.get_current_context().map(|ctx| ctx as _),
            dfa_ref,
            merge_cache: &mut merge_cache,
            precedence: parser.get_precedence(),
            state,
            parser,
        };

        let outer_context = match local.outer_context() {
            Some(outer_context) => PredictionContext::from_rule_context_with_neutral(
                self.atn(),
                outer_context,
                local.parser.neutral_call_sites(),
                local.merge_cache.scratch,
            ),
            None => PredictionContextRef::new_empty(),
        };
        let s0_closure = self.compute_start_state(
            local.dfa_ref.atn_start_state,
            outer_context,
            true,
            &mut local,
        )?;
        // Unlike `exec_atn`, this path does not report
        // `report_attempting_full_context`: the table state carries the
        // conflicting alternatives but not the config set that report prints,
        // and the diagnostic listeners are only attached to adaptive parsers.
        let result = self.exec_atn_with_full_context(&mut local, s0_closure);
        local.input().seek(start_index);
        result
    }

    /// Resumes Stage 1 SLL prediction from a static table's frontier escape
    /// state (Tier 2 handoff).
    ///
    /// The input stands on the token the table walk stopped at, so the lookahead
    /// continues exactly there. The continuation is the closed SLL config set
    /// the construction stopped at: it is materialized into a dynamic DFA state
    /// on the first escape of that state and reused afterwards, which removes
    /// the double-walk penalty of restarting Stage 1 from the decision start.
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    pub fn resume_from_continuation<'input, 'arena, TF>(
        &self,
        decision: i32,
        state: i32,
        slot: usize,
        total_slots: usize,
        continuation: crate::dfa::static_parser_dfa::ContinuationView<'_>,
        start_index: isize,
        parser: &mut (dyn Parser<'input, 'arena, TF> + '_),
    ) -> Result<i32, ANTLRError>
    where
        'input: 'arena,
        'arena: 'sim,
        TF: TokenFactory<'input, 'arena> + 'arena,
    {
        self.start_index.set(start_index);
        let scratch = self.base.scratch.acquire();
        let mut merge_cache = MergeCache::new(&scratch);
        let mut local = Local {
            outer_context: parser.get_current_context().map(|ctx| ctx as _),
            dfa_ref: self
                .decision_to_dfa(decision as usize)
                .expect("decision is valid"),
            merge_cache: &mut merge_cache,
            precedence: parser.get_precedence(),
            state,
            parser,
        };

        let s_cont = match local.dfa_ref.get_continuation_state(slot) {
            Some(state) => state,
            None => {
                match self.materialize_continuation(&mut local, continuation, slot, total_slots) {
                    Ok(state) => state,
                    Err(error) => {
                        local.input().seek(start_index);
                        return Err(error);
                    }
                }
            }
        };

        let result = self.exec_atn(&mut local, s_cont);
        local.input().seek(start_index);
        result
    }

    /// Materializes the dynamic DFA state of a continuation and caches it in
    /// the decision's continuation slot.
    fn materialize_continuation<'input, 'arena, 'scratch, 'cache, TF>(
        &self,
        local: &mut Local<'input, 'arena, 'sim, 'scratch, 'cache, TF>,
        continuation: crate::dfa::static_parser_dfa::ContinuationView<'_>,
        slot: usize,
        total_slots: usize,
    ) -> Result<&'sim DFAState<'sim, ATNConfigSet<'sim>>, ANTLRError>
    where
        'input: 'arena,
        'sim: 'scratch,
        TF: TokenFactory<'input, 'arena> + 'arena,
    {
        let atn = self.atn();
        // The context DAG is topological, so every parent is built before the
        // node that names it.
        let mut contexts: Vec<PredictionContextRef<'scratch>> =
            Vec::with_capacity(continuation.num_contexts());
        for node in continuation.contexts() {
            let context = match node {
                [edge] => PredictionContext::new_singleton(
                    (edge.return_state >= 0).then(|| context_ref(&contexts, edge.parent)),
                    return_state_ref(atn, edge.return_state),
                ),
                edges => {
                    let parents = local
                        .scratch()
                        .alloc_slice_fill_iter(edges.iter().map(|edge| {
                            (edge.return_state >= 0).then(|| context_ref(&contexts, edge.parent))
                        }));
                    let return_states = local.scratch().alloc_slice_fill_iter(
                        edges
                            .iter()
                            .map(|edge| return_state_ref(atn, edge.return_state)),
                    );
                    PredictionContext::new_array(parents, return_states)
                }
            };
            contexts.push(PredictionContextRef::from(local.scratch().alloc(context)));
        }

        let mut configs = MutableATNConfigSet::new(local.scratch(), false);
        for config in continuation.configs() {
            let mut atn_config = ATNConfig::new(
                atn.make_state_ref(config.state),
                config.alt,
                Some(context_ref(&contexts, config.context)),
            );
            atn_config.set_reaches_into_outer_context(config.outer_depth);
            configs.add_cached(atn_config, local.merge_cache);
        }
        let state = self.add_dfastate(local.dfa_ref, ProposedDFAState::new(configs))?;
        local
            .dfa_ref
            .set_continuation_state(slot, total_slots, state);
        Ok(state)
    }

    #[allow(non_snake_case)]
    fn exec_atn<'input, 'arena, 'scratch, 'cache, TF>(
        &self,
        local: &mut Local<'input, 'arena, 'sim, 'scratch, 'cache, TF>,
        s0: &'sim DFAState<'sim, ATNConfigSet<'sim>>,
    ) -> Result<i32, ANTLRError>
    where
        'input: 'arena,
        'sim: 'scratch,
        TF: TokenFactory<'input, 'arena> + 'arena,
    {
        let mut previousD = s0;

        let mut token = local.input().la(1);

        loop {
            //            println!("exec atn loop previous D {}",previousD as i32 -1);
            let D = if let Some(s) = local.dfa_ref.get_edge(previousD, (token + 1) as usize) {
                s
            } else {
                self.compute_target_state(previousD, token, local)?
            };

            if D.is_error_state() {
                let err = self.no_viable_alt(local, self.start_index.get());
                local.input().seek(self.start_index.get());
                let alt = self.get_syn_valid_or_sem_invalid_alt_that_finished_decision_entry_rule(
                    previousD.configs().get_items(),
                    previousD.configs().full_context(),
                    local,
                );
                if alt != INVALID_ALT {
                    return Ok(alt);
                }
                return Err(err);
            }

            let dfa = local.dfa_ref;
            let Dstate = D;
            if Dstate.requires_full_context() && self.prediction_mode.get() != PredictionMode::SLL {
                return self.exec_atn_at_conflict(local, Dstate);
            }

            if Dstate.is_accept_state() {
                if Dstate.predicates().is_empty() {
                    //                    println!("prediction !!{}",Dstate.prediction);
                    return Ok(Dstate.prediction());
                }

                let stop_index = local.input().index();
                local.input().seek(self.start_index.get());

                let alts = self.eval_semantic_context(local, Dstate.predicates(), true);
                match alts.len() {
                    0 => return Err(self.no_viable_alt(local, self.start_index.get())),
                    1 => return Ok(alts.iter().next().unwrap() as i32),
                    _ => {
                        let ecs =
                            MutableATNConfigSet::from_config_set(local.scratch(), Dstate.configs());
                        self.report_ambiguity(
                            dfa,
                            self.start_index.get(),
                            stop_index,
                            false,
                            &alts,
                            &ecs,
                            local.parser,
                        );
                        return Ok(alts.iter().next().unwrap() as i32);
                    }
                }
            }
            previousD = D;

            if token != EOF {
                local.input().consume();
                token = local.input().la(1);
            }
        }
    }

    /// Predicts at the DFA state `conflict`, an SLL conflict that needs full
    /// context. The input stands on the token that led into `conflict`.
    fn exec_atn_at_conflict<'input, 'arena, 'scratch, 'cache, TF>(
        &self,
        local: &mut Local<'input, 'arena, 'sim, 'scratch, 'cache, TF>,
        conflict: &'sim DFAState<'sim, ATNConfigSet<'sim>>,
    ) -> Result<i32, ANTLRError>
    where
        'input: 'arena,
        'sim: 'scratch,
        TF: TokenFactory<'input, 'arena> + 'arena,
    {
        let dfa = local.dfa_ref;
        let mut conflicting_alts = Cow::Borrowed(conflict.configs().conflicting_alts());
        if !conflict.predicates().is_empty() {
            let conflict_index = local.input().index();
            if conflict_index != self.start_index.get() {
                local.input().seek(self.start_index.get())
            }

            conflicting_alts =
                Cow::Owned(self.eval_semantic_context(local, conflict.predicates(), true));
            if conflicting_alts.len() == 1 {
                return Ok(conflicting_alts.iter().next().unwrap() as i32);
            }

            if conflict_index != self.start_index.get() {
                local.input().seek(conflict_index)
            }
        }

        self.report_attempting_full_context(
            dfa,
            &conflicting_alts,
            conflict.configs(),
            self.start_index.get(),
            local.input().index(),
            local.parser,
        );

        let s0_closure = self.compute_start_state(
            dfa.atn_start_state,
            match local.outer_context() {
                Some(outer_context) => PredictionContext::from_rule_context_with_neutral(
                    self.atn(),
                    outer_context,
                    local.parser.neutral_call_sites(),
                    local.merge_cache.scratch,
                ),
                None => PredictionContextRef::new_empty(),
            },
            true,
            local,
        )?;

        self.exec_atn_with_full_context(local, s0_closure)
    }

    #[allow(non_snake_case)]
    fn compute_target_state<'input, 'arena, 'scratch, 'cache, TF>(
        &self,
        // dfa: &mut DFA,
        previousD: &'sim DFAState<'sim, ATNConfigSet<'sim>>,
        t: i32,
        local: &mut Local<'input, 'arena, 'sim, 'scratch, 'cache, TF>,
    ) -> Result<&'sim DFAState<'sim, ATNConfigSet<'sim>>, ANTLRError>
    where
        'input: 'arena,
        'sim: 'scratch,
        TF: TokenFactory<'input, 'arena> + 'arena,
    {
        //        println!("source config {:?}",dfa.states.read()[previousD].configs.as_ref());
        let reach = {
            let closure = previousD.configs();
            self.compute_reach_set(closure.get_items(), t, false, local)?
        };

        let Some(reach) = reach else {
            self.add_dfaedge(local.dfa_ref, previousD, t, local.dfa_ref.get_error_state());
            return Ok(local.dfa_ref.get_error_state());
        };

        let predicted_alt = self.get_unique_alt(&reach);
        //        println!("predicted_alt {}",predicted_alt);

        let mut D = ProposedDFAState::new(reach);

        if predicted_alt != INVALID_ALT {
            D.is_accept_state = true;
            D.configs.set_unique_alt(predicted_alt);
            D.prediction = predicted_alt
        } else if Self::all_configs_in_rule_stop_state(&D.configs)
            || has_sll_conflict_terminating_prediction(
                local.scratch(),
                self.prediction_mode.get(),
                &D.configs,
            )
        {
            let alts = self.get_conflicting_alts(local.scratch(), &D.configs);
            D.prediction = alts.iter().next().unwrap() as i32;
            D.configs.set_conflicting_alts(alts);
            D.requires_full_context = true;
            D.is_accept_state = true;
        }

        //        println!("target config {:?}",&D.configs);
        if D.is_accept_state && D.configs.has_semantic_context() {
            let decision_state = self.atn().decision_to_state[local.dfa_ref.decision as usize];
            self.predicate_dfa_state(local.scratch(), &mut D, &decision_state);
            //            println!("predicates compute target {:?}",&D.predicates);
            if !D.predicates.is_empty() {
                D.prediction = INVALID_ALT
            }
        }

        let dfa_ref = local.dfa_ref;
        let D = self.add_dfastate(dfa_ref, D)?;
        self.add_dfaedge(dfa_ref, previousD, t, D);
        Ok(D)
    }

    fn predicate_dfa_state<'scratch>(
        &self,
        scratch: &'scratch bumpalo::Bump,
        proposed_state: &mut ProposedDFAState<'scratch, MutableATNConfigSet<'scratch>>,
        decision_state: &ATNState,
    ) {
        let nalts = decision_state.get_transitions().len();
        let alts_to_collect_preds_from =
            self.get_conflicting_alts_or_unique_alt(&proposed_state.configs);
        let alt_to_pred = self.get_preds_for_ambig_alts(
            scratch,
            &alts_to_collect_preds_from,
            &proposed_state.configs,
            nalts,
        );
        if let Some(alt_to_pred) = alt_to_pred {
            proposed_state.predicates =
                self.get_predicate_predictions(scratch, &alts_to_collect_preds_from, alt_to_pred);
            proposed_state.prediction = INVALID_ALT;
        } else {
            proposed_state.prediction = alts_to_collect_preds_from
                .iter()
                .next()
                .unwrap_or(0 /*in java it is -1 but looks like 0 is good enough*/)
                as i32;
        }
    }

    #[inline(never)]
    fn exec_atn_with_full_context<'input, 'arena, 'scratch, 'cache, TF>(
        &self,
        local: &mut Local<'input, 'arena, 'sim, 'scratch, 'cache, TF>,
        s0: MutableATNConfigSet<'scratch>,
    ) -> Result<i32, ANTLRError>
    where
        'input: 'arena,
        'sim: 'scratch,
        TF: TokenFactory<'input, 'arena> + 'arena,
    {
        #[cfg(feature = "perf-counters")]
        let span = predict_timing::Span::start();
        let predicted = self.exec_atn_full_context::<TF>(local, s0);
        #[cfg(feature = "perf-counters")]
        span.charge(self.base.full_ll_time);
        predicted
    }

    #[inline(always)]
    fn exec_atn_full_context<'input, 'arena, 'scratch, 'cache, TF>(
        &self,
        local: &mut Local<'input, 'arena, 'sim, 'scratch, 'cache, TF>,
        // _D: &DFAState,
        s0: MutableATNConfigSet<'scratch>,
    ) -> Result<i32, ANTLRError>
    where
        'input: 'arena,
        'sim: 'scratch,
        TF: TokenFactory<'input, 'arena> + 'arena,
    {
        #[cfg(feature = "perf-counters")]
        self.base
            .adaptive_predict_full_ll_invocations
            .fetch_add(1, Ordering::Relaxed);

        let full_ctx = true;
        let mut found_exact_ambig = false;
        let mut prev = s0;
        local.input().seek(self.start_index.get());
        let mut t = local.input().la(1);
        let mut predicted_alt;

        loop {
            //            println!("full_ctx loop");

            let reach = self.compute_reach_set(prev.get_items(), t, full_ctx, local)?;
            prev = match reach {
                None => {
                    local.input().seek(self.start_index.get());
                    let alt = self
                        .get_syn_valid_or_sem_invalid_alt_that_finished_decision_entry_rule(
                            prev.get_items(),
                            prev.full_context(),
                            local,
                        );
                    if alt != INVALID_ALT {
                        return Ok(alt);
                    }
                    return Err(self.no_viable_alt(local, self.start_index.get()));
                }
                Some(x) => x,
            };

            let alt_sub_sets = get_conflicting_alt_subsets(local.scratch(), &prev);
            prev.set_unique_alt(self.get_unique_alt(&prev));
            if prev.get_unique_alt() != INVALID_ALT {
                predicted_alt = prev.get_unique_alt();
                break;
            }
            if self.prediction_mode.get() != PredictionMode::LL_EXACT_AMBIG_DETECTION {
                predicted_alt = resolves_to_just_one_viable_alt(alt_sub_sets.values());
                if predicted_alt != INVALID_ALT {
                    break;
                }
            } else if all_subsets_conflict(alt_sub_sets.values())
                && all_subsets_equal(alt_sub_sets.values())
            {
                found_exact_ambig = true;
                predicted_alt = get_single_viable_alt(alt_sub_sets.values());
                break;
            }

            if t != TOKEN_EOF {
                local.input().consume();
                t = local.input().la(1);
            }
        }

        let dfa = local.dfa_ref;
        if prev.get_unique_alt() != INVALID_ALT {
            self.report_context_sensitivity(
                dfa,
                predicted_alt,
                &prev,
                self.start_index.get(),
                local.input().index(),
                local.parser,
            );
            return Ok(predicted_alt);
        }
        self.report_ambiguity(
            dfa,
            self.start_index.get(),
            local.input().index(),
            found_exact_ambig,
            &prev.get_alts(),
            &prev,
            local.parser,
        );

        Ok(predicted_alt)
    }

    // ATNConfigSet is pretty big so should be boxed to move it cheaper
    fn compute_reach_set<'a, 'input, 'arena, 'scratch, 'cache, TF>(
        &self,
        closure: impl Iterator<Item = &'a ATNConfig<'scratch>>,
        t: i32,
        full_ctx: bool,
        local: &mut Local<'input, 'arena, 'sim, 'scratch, 'cache, TF>,
    ) -> Result<Option<MutableATNConfigSet<'scratch>>, ANTLRError>
    where
        'scratch: 'a,
        'input: 'arena,
        'sim: 'scratch,
        TF: TokenFactory<'input, 'arena> + 'arena,
    {
        //        println!("in computeReachSet, starting closure: {:?}",closure);
        let mut intermediate = MutableATNConfigSet::new(local.scratch(), full_ctx);

        let mut skipped_stop_states = bumpalo::collections::Vec::new_in(local.scratch());

        for c in closure {
            let state = c.get_state();
            if state.state_type() == ATNStateType::RuleStop {
                assert!(c.get_context().unwrap().is_empty());
                if full_ctx || t == TOKEN_EOF {
                    skipped_stop_states.push(c);
                }
                continue;
            }

            for tr in state.get_transitions() {
                self.get_reachable_target(tr, t).map(|target| {
                    let added = c.clone().with_state(target);
                    intermediate.add_cached(added, local.merge_cache)
                });
            }
        }
        //        println!("intermediate {:?}",intermediate);

        let mut look_to_end_of_rule = false;
        let mut reach = if skipped_stop_states.is_empty()
            && t != TOKEN_EOF
            && (intermediate.length() == 1 || self.get_unique_alt(&intermediate) != INVALID_ALT)
        {
            look_to_end_of_rule = true;
            intermediate
        } else {
            let mut reach = MutableATNConfigSet::new(local.scratch(), full_ctx);
            let mut closure_busy = HashSet::new_in(local.scratch());
            //            println!("calc reach {:?}",intermediate.length());

            for c in intermediate.into_iter() {
                let treat_eofas_epsilon = t == TOKEN_EOF;
                self.closure(
                    c,
                    &mut reach,
                    &mut closure_busy,
                    false,
                    full_ctx,
                    treat_eofas_epsilon,
                    local,
                )?;
            }
            //            println!("calc reach {:?}",reach);
            reach
        };

        if t == TOKEN_EOF {
            reach = self.remove_all_configs_not_in_rule_stop_state(
                reach,
                look_to_end_of_rule,
                local.merge_cache,
            );
        }

        if !skipped_stop_states.is_empty()
            && (!full_ctx || !Self::has_config_in_rule_stop_state(&reach))
        {
            for c in skipped_stop_states {
                reach.add_cached(c.clone(), local.merge_cache);
            }
        }
        //        println!("result?");
        if reach.is_empty() {
            return Ok(None);
        }

        //        println!("result {:?}",&reach);
        Ok(Some(reach))
    }

    fn has_config_in_rule_stop_state(configs: &MutableATNConfigSet) -> bool {
        configs
            .get_items()
            .any(|c| c.get_state().state_type() == ATNStateType::RuleStop)
    }

    fn all_configs_in_rule_stop_state(configs: &MutableATNConfigSet) -> bool {
        configs
            .get_items()
            .all(|c| c.get_state().state_type() == ATNStateType::RuleStop)
    }

    fn remove_all_configs_not_in_rule_stop_state<'a>(
        &self,
        configs: MutableATNConfigSet<'a>,
        look_to_end_of_rule: bool,
        merge_cache: &mut MergeCache<'a>,
    ) -> MutableATNConfigSet<'a> {
        if Self::all_configs_in_rule_stop_state(&configs) {
            return configs;
        }

        // We own `configs`, so we can remove in place instead of creating a
        // new instance.
        let mut result = MutableATNConfigSet::new(merge_cache.scratch, configs.full_context());
        for c in configs.into_iter() {
            let state = c.get_state();
            if state.state_type() == ATNStateType::RuleStop {
                result.add_cached(c, merge_cache);
                continue;
            }

            if look_to_end_of_rule && state.has_epsilon_only_transitions() {
                let next_tokens = self.atn().next_tokens(&state);
                if next_tokens.contains(TOKEN_EPSILON) {
                    let end_of_rule_state =
                        self.atn().rule_to_stop_state[state.get_rule_index() as usize];
                    result.add_cached(c.clone().with_state(end_of_rule_state), merge_cache);
                }
            }
        }

        result
    }

    fn compute_start_state<'input, 'arena, 'scratch, 'cache, TF>(
        &self,
        a: ATNStateRef,
        initial_ctx: PredictionContextRef<'scratch>,
        full_ctx: bool,
        local: &mut Local<'input, 'arena, 'sim, 'scratch, 'cache, TF>,
    ) -> Result<MutableATNConfigSet<'scratch>, ANTLRError>
    where
        'input: 'arena,
        'sim: 'scratch,
        TF: TokenFactory<'input, 'arena> + 'arena,
    {
        //        let initial_ctx = PredictionContext::prediction_context_from_rule_context(self.atn(),ctx);
        let mut configs = MutableATNConfigSet::new(local.scratch(), full_ctx);
        //        println!("initial {:?}",initial_ctx);
        //        println!("initial state {:?}",a);

        for (i, tr) in a.get_transitions().iter().enumerate() {
            let target = tr.get_target();
            let c = ATNConfig::new(target, (i + 1) as i32, Some(initial_ctx));
            let mut closure_busy = HashSet::new_in(local.scratch());
            self.closure(
                c,
                &mut configs,
                &mut closure_busy,
                true,
                full_ctx,
                false,
                local,
            )?;
        }
        //        println!("start state {:?}",configs);

        Ok(configs)
    }

    fn apply_precedence_filter<'input, 'arena, 'scratch, 'cache, TF>(
        &self,
        configs: &MutableATNConfigSet<'scratch>,
        local: &mut Local<'input, 'arena, 'sim, 'scratch, 'cache, TF>,
    ) -> MutableATNConfigSet<'scratch>
    where
        'input: 'arena,
        TF: TokenFactory<'input, 'arena> + 'arena,
    {
        //println!("apply_precedence_filter");
        let mut states_from_alt1 = HashMap::new_in(local.scratch());
        let mut config_set = MutableATNConfigSet::new(local.scratch(), configs.full_context());

        for config in configs.get_items() {
            if config.get_alt() != 1 {
                continue;
            }

            let updated_sem_ctx = config
                .semantic_context()
                .eval_precedence(local.scratch(), local.parser);

            if let Some(updated_sem_ctx) = updated_sem_ctx {
                states_from_alt1.insert(config.get_state(), config.get_context());

                if updated_sem_ctx != config.semantic_context() {
                    config_set.add_cached(
                        ATNConfig::new(config.get_state(), config.get_alt(), config.get_context())
                            .with_semantic_context(
                                local.merge_cache.alloc(updated_sem_ctx.clone()),
                            ),
                        local.merge_cache,
                    );
                } else {
                    config_set.add_cached(config.clone(), local.merge_cache);
                }
            }
        }

        for config in configs.get_items() {
            if config.get_alt() == 1 {
                continue;
            }
            if !config.is_precedence_filter_suppressed() {
                if let Some(context) = states_from_alt1.get(&config.get_state()) {
                    if *context == config.get_context() {
                        continue;
                    }
                }
            }
            config_set.add(config.clone());
        }

        config_set
    }

    fn get_reachable_target(&self, trans: &Transition, ttype: i32) -> Option<ATNStateRef> {
        if trans.matches(ttype, 0, self.atn().max_token_type) {
            return Some(trans.get_target());
        }
        None
    }

    fn get_preds_for_ambig_alts<'scratch>(
        &self,
        scratch: &'scratch bumpalo::Bump,
        ambig_alts: &BitSet,
        configs: &MutableATNConfigSet<'scratch>,
        nalts: usize,
    ) -> Option<Vec<SemanticContext<'scratch>>> {
        let mut alt_to_pred = bumpalo::collections::Vec::with_capacity_in(nalts + 1, scratch);
        alt_to_pred.resize(nalts + 1, None);
        for c in configs.get_items() {
            let alt = c.get_alt() as usize;
            if ambig_alts.contains(alt) {
                alt_to_pred[alt] = Some(SemanticContext::or(
                    scratch,
                    alt_to_pred[alt].as_ref(),
                    Some(c.semantic_context()),
                ));
            }
        }

        let alt_to_pred: Vec<SemanticContext> = alt_to_pred
            .into_iter()
            .map(|it| {
                if let Some(inner) = it {
                    inner
                } else {
                    SemanticContext::NONE
                }
            })
            .collect();

        let npred_alts = alt_to_pred
            .iter()
            .filter(|it| **it != SemanticContext::NONE)
            .count();

        if npred_alts == 0 {
            return None;
        }
        Some(alt_to_pred)
    }

    fn get_predicate_predictions<'scratch>(
        &self,
        scratch: &'scratch bumpalo::Bump,
        ambig_alts: &BitSet,
        alt_to_pred: Vec<SemanticContext<'scratch>>,
    ) -> &'scratch [PredPrediction<'scratch>] {
        let mut pairs = bumpalo::collections::Vec::with_capacity_in(alt_to_pred.len(), scratch);
        let mut contains_predicate = false;
        for (i, pred) in alt_to_pred.into_iter().enumerate().skip(1) {
            if pred != SemanticContext::NONE {
                contains_predicate = true
            }

            if ambig_alts.contains(i) {
                pairs.push(PredPrediction {
                    alt: i as i32,
                    pred,
                })
            }
        }
        if !contains_predicate {
            return &[];
        }

        pairs.into_bump_slice()
    }

    fn get_syn_valid_or_sem_invalid_alt_that_finished_decision_entry_rule<
        'a,
        'input,
        'arena,
        'scratch,
        'cache,
        TF,
    >(
        &self,
        configs: impl Iterator<Item = &'a ATNConfig<'scratch>>,
        full_context: bool,
        local: &mut Local<'input, 'arena, 'sim, 'scratch, 'cache, TF>,
    ) -> i32
    where
        'scratch: 'a,
        'input: 'arena,
        TF: TokenFactory<'input, 'arena> + 'arena,
    {
        let (sem_valid_configs, sem_invalid_configs) =
            self.split_according_to_semantic_validity(configs, full_context, local);

        let alt = self.get_alt_that_finished_decision_entry_rule(&sem_valid_configs);
        if alt != INVALID_ALT {
            return alt;
        }

        if !sem_invalid_configs.is_empty() {
            let alt = self.get_alt_that_finished_decision_entry_rule(&sem_invalid_configs);
            if alt != INVALID_ALT {
                return alt;
            }
        }

        INVALID_ALT
    }

    fn split_according_to_semantic_validity<'a, 'input, 'arena, 'scratch, 'cache, TF>(
        &self,
        configs: impl Iterator<Item = &'a ATNConfig<'scratch>>,
        full_context: bool,
        local: &mut Local<'input, 'arena, 'sim, 'scratch, 'cache, TF>,
    ) -> (MutableATNConfigSet<'scratch>, MutableATNConfigSet<'scratch>)
    where
        'scratch: 'a,
        'input: 'arena,
        TF: TokenFactory<'input, 'arena> + 'arena,
    {
        let mut succeeded = MutableATNConfigSet::new(local.scratch(), full_context);
        let mut failed = MutableATNConfigSet::new(local.scratch(), full_context);
        for c in configs {
            let clone = c.clone();
            if c.semantic_context() != &SemanticContext::NONE {
                let predicate_eval_result =
                    self.eval_predicate(local, c.semantic_context(), c.get_alt(), full_context);
                if predicate_eval_result {
                    succeeded.add(clone);
                } else {
                    failed.add(clone);
                }
            } else {
                succeeded.add(clone);
            }
        }
        (succeeded, failed)
    }

    fn get_alt_that_finished_decision_entry_rule(&self, configs: &MutableATNConfigSet) -> i32 {
        let mut min_alt = i32::MAX;
        for c in configs.get_items() {
            let has_empty_path = c.get_context().map(|x| x.has_empty_path()) == Some(true);
            let is_stop = c.get_state().state_type() == ATNStateType::RuleStop;
            if c.get_reaches_into_outer_context() > 0 || (is_stop && has_empty_path) {
                min_alt = min_alt.min(c.get_alt());
            }
        }

        if min_alt == i32::MAX {
            INVALID_ALT
        } else {
            min_alt
        }
    }

    fn eval_semantic_context<'input, 'arena, 'scratch, 'cache, TF>(
        &self,
        local: &mut Local<'input, 'arena, 'sim, 'scratch, 'cache, TF>,
        pred_predictions: &'sim [PredPrediction<'sim>],
        complete: bool,
    ) -> BitSet
    where
        'input: 'arena,
        TF: TokenFactory<'input, 'arena> + 'arena,
    {
        let mut predictions = BitSet::new();
        for pred in pred_predictions {
            if pred.pred == SemanticContext::NONE {
                predictions.insert(pred.alt as usize);

                if !complete {
                    break;
                }
                continue;
            }

            let full_ctx = false;
            let predicate_evaluation_result =
                self.eval_predicate(local, &pred.pred, pred.alt, full_ctx);

            if predicate_evaluation_result {
                predictions.insert(pred.alt as usize);
                if !complete {
                    break;
                }
            }
        }
        predictions
    }

    fn eval_predicate<'input, 'arena, 'scratch, 'cache, TF>(
        &self,
        local: &mut Local<'input, 'arena, 'sim, 'scratch, 'cache, TF>,
        pred: &SemanticContext,
        _alt: i32,
        _full_ctx: bool,
    ) -> bool
    where
        'input: 'arena,
        TF: TokenFactory<'input, 'arena> + 'arena,
    {
        pred.evaluate(local.parser)
    }

    #[allow(clippy::too_many_arguments)]
    fn closure<'input, 'arena, 'scratch, 'cache, TF>(
        &self,
        config: ATNConfig<'scratch>,
        configs: &mut MutableATNConfigSet<'scratch>,
        closure_busy: &mut HashSet<ATNConfig<'scratch>, DefaultHashBuilder, &bumpalo::Bump>,
        collect_predicates: bool,
        full_ctx: bool,
        treat_eofas_epsilon: bool,
        local: &mut Local<'input, 'arena, 'sim, 'scratch, 'cache, TF>,
    ) -> Result<(), ANTLRError>
    where
        'input: 'arena,
        TF: TokenFactory<'input, 'arena> + 'arena,
    {
        //        println!("cl{}", config.get_state());
        let initial_depth = 0;
        //        local.merge_cache.clear();

        self.closure_checking_stop_state(
            config,
            configs,
            closure_busy,
            collect_predicates,
            full_ctx,
            initial_depth,
            treat_eofas_epsilon,
            local,
        )?;
        assert!(!full_ctx || !configs.get_dips_into_outer_context());
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn closure_checking_stop_state<'input, 'arena, 'scratch, 'cache, TF>(
        &self,
        mut config: ATNConfig<'scratch>,
        configs: &mut MutableATNConfigSet<'scratch>,
        closure_busy: &mut HashSet<ATNConfig<'scratch>, DefaultHashBuilder, &bumpalo::Bump>,
        collect_predicates: bool,
        full_ctx: bool,
        depth: i32,
        treat_eofas_epsilon: bool,
        local: &mut Local<'input, 'arena, 'sim, 'scratch, 'cache, TF>,
    ) -> Result<(), ANTLRError>
    where
        'input: 'arena,
        TF: TokenFactory<'input, 'arena> + 'arena,
    {
        crate::check_thread_stack!(self.closure_checking_stop_state(
            config,
            configs,
            closure_busy,
            collect_predicates,
            full_ctx,
            depth,
            treat_eofas_epsilon,
            local,
        ));
        if config.get_state().state_type() == ATNStateType::RuleStop {
            if !config.get_context().unwrap().is_empty() {
                let temp = config.get_context().unwrap();
                if temp.get_return_state(temp.length() - 1) == ATNStateRef::empty_return() {
                    if full_ctx {
                        let new_config = config
                            .clone()
                            .with_state(config.get_state())
                            .with_prediction_context(Some(PredictionContextRef::new_empty()));
                        configs.add_cached(new_config, local.merge_cache);
                    } else {
                        self.closure_work(
                            config.clone(),
                            configs,
                            closure_busy,
                            collect_predicates,
                            full_ctx,
                            depth,
                            treat_eofas_epsilon,
                            local,
                        )?;
                    }
                }
                let context = config.take_context();
                for i in 0..context.length() {
                    if context.get_return_state(i) == ATNStateRef::empty_return() {
                        assert!(
                            i == context.length() - 1,
                            "EMPTY_RETURN_STATE is not last for some reason, please report error"
                        );
                        continue;
                    }
                    let return_state = context.get_return_state(i) as ATNStateRef;
                    let new_ctx = context.get_parent(i);
                    let mut c = ATNConfig::new(return_state, config.get_alt(), new_ctx)
                        .with_semantic_context(config.semantic_context());
                    c.set_reaches_into_outer_context(config.get_reaches_into_outer_context());
                    assert!(depth > i32::MIN);
                    self.closure_checking_stop_state(
                        c,
                        configs,
                        closure_busy,
                        collect_predicates,
                        full_ctx,
                        depth - 1,
                        treat_eofas_epsilon,
                        local,
                    )?;
                }
                return Ok(());
            } else if full_ctx {
                configs.add_cached(config, local.merge_cache);
                return Ok(());
            }
        }
        self.closure_work(
            config,
            configs,
            closure_busy,
            collect_predicates,
            full_ctx,
            depth,
            treat_eofas_epsilon,
            local,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn closure_work<'input, 'arena, 'scratch, 'cache, TF>(
        &self,
        config: ATNConfig<'scratch>,
        configs: &mut MutableATNConfigSet<'scratch>,
        closure_busy: &mut HashSet<ATNConfig<'scratch>, DefaultHashBuilder, &bumpalo::Bump>,
        collect_predicates: bool,
        full_ctx: bool,
        depth: i32,
        treat_eofas_epsilon: bool,
        local: &mut Local<'input, 'arena, 'sim, 'scratch, 'cache, TF>,
    ) -> Result<(), ANTLRError>
    where
        'input: 'arena,
        TF: TokenFactory<'input, 'arena> + 'arena,
    {
        let p = config.get_state();
        if !p.has_epsilon_only_transitions() {
            configs.add_cached(config.clone(), local.merge_cache);
        }

        for (i, tr) in p.get_transitions().iter().enumerate() {
            if i == 0 && self.can_drop_loop_entry_edge_in_left_recursive_rule(&config) {
                continue;
            }

            let continue_collecting =
                !matches!(tr.transition_type(), TransitionType::Action) && collect_predicates;
            let c = self.get_epsilon_target(
                &config,
                tr,
                continue_collecting,
                depth == 0,
                full_ctx,
                treat_eofas_epsilon,
                local,
            );
            if let Some(mut c) = c {
                let mut new_depth = depth;
                if config.get_state().state_type() == ATNStateType::RuleStop {
                    assert!(!full_ctx);

                    let dfa = local.dfa_ref;
                    if dfa.is_precedence_dfa() {
                        let outermost_precedence_return = tr
                            .try_as::<crate::atn::transition::EpsilonTransition>()
                            .unwrap()
                            .outermost_precedence_return();
                        if outermost_precedence_return == dfa.atn_start_state.get_rule_index() {
                            c.set_precedence_filter_suppressed(true);
                        }
                    }

                    c.reaches_into_outer_context += 1;
                    if !closure_busy.insert(c.clone()) {
                        continue;
                    }
                    configs.set_dips_into_outer_context(true);
                    assert!(new_depth > i32::MIN);
                    new_depth -= 1;
                } else {
                    if !tr.is_epsilon() && !closure_busy.insert(c.clone()) {
                        continue;
                    }

                    if matches!(tr.transition_type(), TransitionType::Rule) && new_depth >= 0 {
                        new_depth += 1
                    }
                }

                self.closure_checking_stop_state(
                    c,
                    configs,
                    closure_busy,
                    continue_collecting,
                    full_ctx,
                    new_depth,
                    treat_eofas_epsilon,
                    local,
                )?;
            };
        }
        Ok(())
    }

    fn can_drop_loop_entry_edge_in_left_recursive_rule(&self, _config: &ATNConfig) -> bool {
        let state = _config.get_state();

        if let Some(StarLoopEntryState { is_precedence, .. }) = state.try_as() {
            if !is_precedence
                || _config.get_context().unwrap().is_empty()
                || _config.get_context().unwrap().has_empty_path()
            {
                return false;
            }
        } else {
            return false;
        }

        let pred_ctx = _config.get_context().unwrap();
        let ctx_len = pred_ctx.length();
        for i in 0..ctx_len {
            let return_state = pred_ctx.get_return_state(i);
            if return_state.get_rule_index() != state.get_rule_index() {
                return false;
            }
        }

        let decision_start_state = state.get_transitions()[0].get_target();
        let block_end_state = decision_start_state
            .get_decision_end_state()
            .expect("should be decision state");

        for i in 0..ctx_len {
            let return_state = pred_ctx.get_return_state(i);
            if return_state.get_transitions().len() != 1
                || !return_state.get_transitions()[0].is_epsilon()
            {
                return false;
            }
            let return_state_target = return_state.get_transitions()[0].get_target();
            if return_state.get_state_type_id() == ATNSTATE_BLOCK_END
                && return_state_target == state
            {
                continue;
            }
            if return_state == block_end_state {
                continue;
            }
            if return_state_target == block_end_state {
                continue;
            }

            if return_state_target.get_state_type_id() == ATNSTATE_BLOCK_END
                && return_state_target.get_transitions().len() == 1
                && return_state_target.get_transitions()[0].is_epsilon()
                && return_state_target.get_transitions()[0].get_target() == state
            {
                continue;
            }

            return false;
        }

        true
    }
    //
    //    fn get_rule_name(&self, index: i32) -> String { unimplemented!() }

    #[allow(clippy::too_many_arguments)]
    fn get_epsilon_target<'input, 'arena, 'scratch, 'cache, TF>(
        &self,
        config: &ATNConfig<'scratch>,
        t: &Transition,
        collect_predicates: bool,
        in_context: bool,
        full_ctx: bool,
        treat_eofas_epsilon: bool,
        local: &mut Local<'input, 'arena, 'sim, 'scratch, 'cache, TF>,
    ) -> Option<ATNConfig<'scratch>>
    where
        'input: 'arena,
        TF: TokenFactory<'input, 'arena> + 'arena,
    {
        match t.transition_type() {
            TransitionType::Epsilon => Some(config.clone().with_state(t.get_target())),
            TransitionType::Rule => Some(self.rule_transition(
                config,
                t.try_as::<RuleTransition>().unwrap(),
                local.merge_cache,
            )),
            TransitionType::Predicate => self.pred_transition(
                config,
                t.try_as::<PredicateTransition>().unwrap(),
                collect_predicates,
                in_context,
                full_ctx,
                local,
            ),
            TransitionType::Action => {
                Some(self.action_transition(config, t.try_as::<ActionTransition>().unwrap()))
            }
            TransitionType::PrecedencePredicate => self.precedence_transition(
                config,
                t.try_as::<PrecedencePredicateTransition>().unwrap(),
                collect_predicates,
                in_context,
                full_ctx,
                local,
            ),
            TransitionType::Atom | TransitionType::Set | TransitionType::Range => {
                if treat_eofas_epsilon && t.matches(TOKEN_EOF, 0, 1) {
                    Some(config.clone().with_state(t.get_target()))
                } else {
                    None
                }
            }
            TransitionType::NotSet | TransitionType::Wildcard => None,
        }
    }

    fn action_transition<'a>(&self, config: &ATNConfig<'a>, t: &ActionTransition) -> ATNConfig<'a> {
        config.clone().with_state(t.get_target())
    }

    fn precedence_transition<'input, 'arena, 'scratch, 'cache, TF>(
        &self,
        config: &ATNConfig<'scratch>,
        pt: &PrecedencePredicateTransition,
        collect_predicates: bool,
        in_context: bool,
        full_ctx: bool,
        local: &mut Local<'input, 'arena, 'sim, 'scratch, 'cache, TF>,
    ) -> Option<ATNConfig<'scratch>>
    where
        'input: 'arena,
        TF: TokenFactory<'input, 'arena> + 'arena,
    {
        if collect_predicates && in_context {
            if full_ctx {
                let curr_pos = local.input().index();
                local.input().seek(self.start_index.get());
                let prec_succeeds = self.eval_predicate(
                    local,
                    local.scratch().alloc(pt.get_predicate().unwrap()) as &_,
                    config.get_alt(),
                    full_ctx,
                );
                local.input().seek(curr_pos);
                if prec_succeeds {
                    return Some(config.clone().with_state(pt.get_target()));
                }
            } else {
                let new_sem_ctx = SemanticContext::and(
                    local.scratch(),
                    Some(config.semantic_context()),
                    pt.get_predicate()
                        .map(|pred| local.scratch().alloc(pred) as &_),
                );
                return Some(
                    config
                        .clone()
                        .with_state(pt.get_target())
                        .with_semantic_context(local.scratch().alloc(new_sem_ctx)),
                );
            }
        } else {
            return Some(config.clone().with_state(pt.get_target()));
        }

        None
    }

    fn pred_transition<'input, 'arena, 'scratch, 'cache, TF>(
        &self,
        config: &ATNConfig<'scratch>,
        pt: &PredicateTransition,
        collect_predicates: bool,
        in_context: bool,
        full_ctx: bool,
        local: &mut Local<'input, 'arena, 'sim, 'scratch, 'cache, TF>,
    ) -> Option<ATNConfig<'scratch>>
    where
        'input: 'arena,
        TF: TokenFactory<'input, 'arena> + 'arena,
    {
        #[allow(clippy::nonminimal_bool)]
        if collect_predicates && (!pt.is_ctx_dependent() || (pt.is_ctx_dependent() && in_context)) {
            if full_ctx {
                let curr_pos = local.input().index();
                local.input().seek(self.start_index.get());
                let prec_succeeds = self.eval_predicate(
                    local,
                    local.scratch().alloc(pt.get_predicate().unwrap()) as &_,
                    config.get_alt(),
                    full_ctx,
                );
                local.input().seek(curr_pos);
                if prec_succeeds {
                    return Some(config.clone().with_state(pt.get_target()));
                }
            } else {
                let new_sem_ctx = SemanticContext::and(
                    local.scratch(),
                    Some(config.semantic_context()),
                    pt.get_predicate()
                        .map(|pred| local.scratch().alloc(pred) as &_),
                );
                return Some(
                    config
                        .clone()
                        .with_state(pt.get_target())
                        .with_semantic_context(local.scratch().alloc(new_sem_ctx)),
                );
            }
        } else {
            return Some(config.clone().with_state(pt.get_target()));
        }

        None
    }

    fn rule_transition<'scratch>(
        &self,
        config: &ATNConfig<'scratch>,
        t: &RuleTransition,
        merge_cache: &mut MergeCache<'scratch>,
    ) -> ATNConfig<'scratch> {
        assert!(config.get_context().is_some());

        let new_ctx = PredictionContext::new_singleton(config.get_context(), t.follow_state);
        config
            .clone()
            .with_state(t.get_target())
            .with_prediction_context(Some(merge_cache.alloc(new_ctx)))
    }

    fn get_conflicting_alts<'scratch>(
        &self,
        scratch: &'scratch bumpalo::Bump,
        configs: &MutableATNConfigSet<'scratch>,
    ) -> BitSet {
        let altsets = get_conflicting_alt_subsets(scratch, configs);
        get_alts(altsets.into_values())
    }

    fn get_conflicting_alts_or_unique_alt<'scratch>(
        &self,
        configs: &'scratch MutableATNConfigSet<'scratch>,
    ) -> Cow<'scratch, BitSet> {
        if configs.get_unique_alt() != INVALID_ALT {
            let mut bitset = BitSet::new();
            bitset.insert(configs.get_unique_alt() as usize);
            Cow::Owned(bitset)
        } else {
            Cow::Borrowed(configs.conflicting_alts())
        }
    }
    //
    //    fn get_token_name(&self, t: i32) -> String { unimplemented!() }
    //
    //    fn get_lookahead_name(&self, input: TokenStream) -> String { unimplemented!() }
    //
    //    fn dump_dead_end_configs(&self, nvae: * NoViableAltError) { unimplemented!() }
    //
    fn no_viable_alt<'input, 'arena, 'scratch, 'cache, TF>(
        &self,
        local: &mut Local<'input, 'arena, 'sim, 'scratch, 'cache, TF>,
        start_index: isize,
    ) -> ANTLRError
    where
        'input: 'arena,
        TF: TokenFactory<'input, 'arena> + 'arena,
    {
        let start_token = local.parser.get_input_stream().get(start_index);
        let start_token = OwningToken::from(start_token as &dyn Token);
        let offending_token = local.input().lt(1).unwrap();
        let offending_token = OwningToken::from(offending_token as &dyn Token);
        ANTLRError::no_alt_full(local.parser, local.state, start_token, offending_token)
    }

    fn get_unique_alt(&self, configs: &MutableATNConfigSet) -> i32 {
        let mut alt = INVALID_ALT;
        for c in configs.get_items() {
            if alt == INVALID_ALT {
                alt = c.get_alt()
            } else if c.get_alt() != alt {
                return INVALID_ALT;
            }
        }

        alt
    }

    fn add_dfaedge(
        &self,
        dfa: &'sim DFA<'sim, ATNConfigSet<'sim>>,
        from: &'sim DFAState<'sim, ATNConfigSet<'sim>>,
        t: i32,
        to: &'sim DFAState<'sim, ATNConfigSet<'sim>>,
    ) -> &'sim DFAState<'sim, ATNConfigSet<'sim>> {
        if t < -1 || t > self.atn().max_token_type {
            return to;
        }
        dfa.set_edge(from, (t + 1) as usize, to);

        to
    }

    fn add_dfastate<'scratch>(
        &self,
        dfa: &'sim DFA<'sim, ATNConfigSet<'sim>>,
        state: ProposedDFAState<'scratch, MutableATNConfigSet<'scratch>>,
    ) -> Result<&'sim DFAState<'sim, ATNConfigSet<'sim>>, ANTLRError> {
        self.base.check_allocation_limit()?;

        Ok(dfa.add_state(state, self))
    }

    fn report_attempting_full_context<'input, 'arena, TF>(
        &self,
        dfa: &DFA<'sim, ATNConfigSet<'sim>>,
        conflicting_alts: &BitSet,
        configs: &ATNConfigSet<'sim>,
        start_index: isize,
        stop_index: isize,
        parser: &(dyn Parser<'input, 'arena, TF> + '_),
    ) where
        'input: 'arena,
        TF: TokenFactory<'input, 'arena> + 'arena,
    {
        parser.report_attempting_full_context(
            dfa,
            start_index,
            stop_index,
            conflicting_alts,
            configs,
        )
    }

    fn report_context_sensitivity<'input, 'arena, 'scratch, TF>(
        &self,
        dfa: &DFA<'sim, ATNConfigSet<'sim>>,
        prediction: i32,
        configs: &MutableATNConfigSet<'scratch>,
        start_index: isize,
        stop_index: isize,
        parser: &(dyn Parser<'input, 'arena, TF> + '_),
    ) where
        'input: 'arena,
        TF: TokenFactory<'input, 'arena> + 'arena,
    {
        parser.report_context_sensitivity(dfa, start_index, stop_index, prediction, configs)
    }

    #[allow(clippy::too_many_arguments)]
    fn report_ambiguity<'input, 'arena, 'scratch, TF>(
        &self,
        dfa: &DFA<'sim, ATNConfigSet<'sim>>,
        start_index: isize,
        stop_index: isize,
        exact: bool,
        ambig_alts: &BitSet,
        configs: &MutableATNConfigSet<'scratch>,
        parser: &(dyn Parser<'input, 'arena, TF> + '_),
    ) where
        'input: 'arena,
        TF: TokenFactory<'input, 'arena> + 'arena,
    {
        parser.report_ambiguity(dfa, start_index, stop_index, exact, ambig_alts, configs)
    }
}

impl<'sim> IATNSimulator<'sim, ATNConfigSet<'sim>> for ParserATNSimulator<'sim> {
    fn shared_context_cache(&self) -> &'sim PredictionContextCache<'sim> {
        self.base.shared_context_cache()
    }

    fn atn(&self) -> &'static ATN {
        self.base.atn()
    }

    #[inline]
    fn decision_to_dfa(&self, decision: usize) -> Option<&'sim DFA<'sim, ATNConfigSet<'sim>>> {
        self.base.decision_to_dfa(decision)
    }
}

/// Interning cache for prediction context merges, backed by a scratch bump
/// arena.
///
/// The compile-time parser DFA analysis (feature `static-dfa-build`) shares it
/// with the lazy simulator's closure, so build-time config sets merge contexts
/// exactly the way the runtime does.
pub struct MergeCache<'scratch> {
    map: HashMap<
        MergeKey<'scratch>,
        PredictionContextRef<'scratch>,
        NoopHasherBuilder,
        &'scratch bumpalo::Bump,
    >,

    scratch: &'scratch bumpalo::Bump,
}

impl std::fmt::Debug for MergeCache<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MergeCache")
            .field("entries", &self.map.len())
            .finish_non_exhaustive()
    }
}

impl<'scratch> MergeCache<'scratch> {
    pub fn new(scratch: &'scratch bumpalo::Bump) -> Self {
        Self {
            map: HashMap::with_hasher_in(NoopHasherBuilder {}, scratch),
            scratch,
        }
    }

    pub fn scratch(&self) -> &'scratch bumpalo::Bump {
        self.scratch
    }

    pub fn alloc_vec<T>(&self, capacity: usize) -> bumpalo::collections::Vec<'scratch, T> {
        bumpalo::collections::Vec::with_capacity_in(capacity, self.scratch)
    }

    pub fn alloc<T>(&self, value: T) -> &'scratch mut T {
        self.scratch.alloc(value)
    }

    pub fn get(&self, key: &MergeKey) -> Option<PredictionContextRef<'scratch>> {
        self.map.get(key).copied()
    }

    pub fn insert(&mut self, key: MergeKey<'scratch>, value: PredictionContextRef<'scratch>) {
        self.map.insert(key, value);
    }
}

#[derive(Eq, Debug)]
pub struct MergeKey<'scratch> {
    pub left: PredictionContextRef<'scratch>,
    pub right: PredictionContextRef<'scratch>,
}

impl PartialEq for MergeKey<'_> {
    fn eq(&self, other: &Self) -> bool {
        (self.left == other.left && self.right == other.right)
            || (self.left == other.right && self.right == other.left)
    }
}

impl std::hash::Hash for MergeKey<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        let h1 = self.left.hash_code();
        let h2 = self.right.hash_code();

        // Commutative sum
        let sum = (h1 as u64).wrapping_add(h2 as u64);
        // Commutative product (optional extra entropy)
        let product = (h1 as u64).wrapping_mul(h2 as u64);

        // Combine and mix
        let mut combined = sum ^ product.rotate_right(32);

        // Apply a fast mixer (e.g., SplitMix64)
        combined = (combined ^ (combined >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        combined = (combined ^ (combined >> 27)).wrapping_mul(0x94d049bb133111eb);

        state.write_u64(combined ^ (combined >> 31));
    }
}

impl<'scratch> MergeKey<'scratch> {
    pub fn new(
        left: PredictionContextRef<'scratch>,
        right: PredictionContextRef<'scratch>,
    ) -> Self {
        Self { left, right }
    }

    pub fn reverse(self) -> Self {
        Self {
            left: self.right,
            right: self.left,
        }
    }
}

/// The prediction context a continuation node index names.
fn context_ref<'a>(contexts: &[PredictionContextRef<'a>], index: u32) -> PredictionContextRef<'a> {
    if index == crate::dfa::static_parser_dfa::EMPTY_CONTEXT {
        PredictionContextRef::new_empty()
    } else {
        contexts[index as usize]
    }
}

/// The return state that a continuation return state number names. A negative
/// number names the empty return state.
fn return_state_ref(atn: &ATN, return_state: i32) -> ATNStateRef {
    if return_state < 0 {
        ATNStateRef::empty_return()
    } else {
        atn.make_state_ref(return_state)
    }
}

#[cfg(all(test, feature = "deep-recursion"))]
mod tests {
    use std::error::Error as _;
    use std::sync::LazyLock;

    use super::*;
    use crate::arena::Arena;
    use crate::atn::atn_state::{
        BaseATNState, BasicState, PlusLoopBackState, RuleStopState, ATNSTATE_BASIC,
        ATNSTATE_PLUS_LOOP_BACK, ATNSTATE_RULE_STOP,
    };
    use crate::atn::atn_type::ATNType;
    use crate::atn::transition::{AtomTransition, EpsilonTransition};
    use crate::atn::ParserATNSimulatorManager;
    use crate::bump_pool;
    use crate::common_token_stream::CommonTokenStream;
    use crate::errors::NestingLimitExceededError;
    use crate::int_stream::IntStream;
    use crate::parser_interpreter::ParserInterpreter;
    use crate::token_factory::CommonTokenFactory;
    use crate::token_source::TokenSource;
    use crate::vocabulary::VocabularyImpl;

    const STOP_STATE: i32 = 0;
    const STEP_STATE: i32 = 1;
    const TERMINAL_STATE: i32 = 2;
    const DECISION_STATE: i32 = 3;
    const LOOP_STATE: i32 = 4;

    static TEST_ATN: LazyLock<&'static ATN> = LazyLock::new(|| {
        let mut atn = ATN::new(ATNType::Parser, 1);
        atn.alloc_states(5);

        atn.add_state(RuleStopState::create(BaseATNState::new(
            STOP_STATE,
            0,
            ATNSTATE_RULE_STOP,
        )));
        atn.add_state(BasicState::create(BaseATNState::new(
            STEP_STATE,
            0,
            ATNSTATE_BASIC,
        )));
        atn.add_state(BasicState::create(BaseATNState::new(
            TERMINAL_STATE,
            0,
            ATNSTATE_BASIC,
        )));
        atn.add_state(PlusLoopBackState::create(
            BaseATNState::new(DECISION_STATE, 0, ATNSTATE_PLUS_LOOP_BACK),
            0,
            false,
        ));
        atn.add_state(BasicState::create(BaseATNState::new(
            LOOP_STATE,
            0,
            ATNSTATE_BASIC,
        )));

        let stop_ref = atn.make_state_ref(STOP_STATE);
        let terminal_ref = atn.make_state_ref(TERMINAL_STATE);
        let decision_ref = atn.make_state_ref(DECISION_STATE);
        let loop_ref = atn.make_state_ref(LOOP_STATE);

        atn.get_state_mut(STEP_STATE)
            .add_transition(EpsilonTransition::create(stop_ref, -1));
        atn.get_state_mut(TERMINAL_STATE)
            .add_transition(AtomTransition::create(terminal_ref, 1));
        atn.get_state_mut(LOOP_STATE)
            .add_transition(EpsilonTransition::create(loop_ref, -1));
        atn.decision_to_state.push(decision_ref);

        atn.into_static()
    });

    struct EmptyTokenSource<'input, 'arena> {
        factory: CommonTokenFactory<'input, 'arena>,
    }

    impl<'input, 'arena> TokenSource<'input, 'arena, CommonTokenFactory<'input, 'arena>>
        for EmptyTokenSource<'input, 'arena>
    where
        'input: 'arena,
    {
        fn next_token(
            &mut self,
        ) -> &'arena mut <CommonTokenFactory<'input, 'arena> as TokenFactory<'input, 'arena>>::Tok
        {
            self.factory
                .create::<crate::input_stream::InputStream<'input>>(
                    None, TOKEN_EOF, None, 0, -1, -1,
                )
        }

        fn get_input_stream(&mut self) -> Option<&mut dyn IntStream> {
            None
        }

        fn get_source_name(&self) -> String {
            String::from("test")
        }

        fn get_token_factory(&self) -> &CommonTokenFactory<'input, 'arena> {
            &self.factory
        }

        fn get_dfa_string(&self) -> String {
            String::new()
        }
    }

    fn run_closure_on_small_stack(
        build_start: impl for<'a> FnOnce(&'static ATN, &'a bumpalo::Bump) -> ATNConfig<'a>
            + Send
            + 'static,
    ) -> Result<Vec<i32>, ANTLRError> {
        std::thread::Builder::new()
            .stack_size(256 * 1024)
            .spawn(move || {
                bump_pool::with_isolated_pool(|_| {
                    let atn = *TEST_ATN;
                    let manager = ParserATNSimulatorManager::new(atn);
                    Arena::with(|arena| {
                        let sim = ParserATNSimulator::new(manager.get_simulator(arena));
                        let source = EmptyTokenSource {
                            factory: CommonTokenFactory::new(arena),
                        };
                        let mut parser = ParserInterpreter::new(
                            arena,
                            "test.g4",
                            Box::new(VocabularyImpl::new::<&str, _>([].iter(), [].iter(), None)),
                            &["r0"],
                            atn,
                            CommonTokenStream::new(source),
                        );

                        let scratch = bumpalo::Bump::new();
                        let mut merge_cache = MergeCache::new(&scratch);
                        let start_config = build_start(atn, &scratch);
                        let mut configs = MutableATNConfigSet::new(&scratch, true);
                        let mut closure_busy = HashSet::new_in(&scratch);
                        let mut local = Local {
                            outer_context: None,
                            dfa_ref: sim.decision_to_dfa(0).expect("decision 0"),
                            merge_cache: &mut merge_cache,
                            precedence: 0,
                            state: 0,
                            parser: &mut *parser,
                        };

                        sim.closure(
                            start_config,
                            &mut configs,
                            &mut closure_busy,
                            false,
                            true,
                            false,
                            &mut local,
                        )?;

                        Ok(configs
                            .get_items()
                            .map(|c| c.get_state().get_state_number())
                            .collect())
                    })
                })
            })
            .unwrap()
            .join()
            .unwrap()
    }

    #[test]
    fn closure_grows_thread_stack_on_deep_chain() {
        const DEPTH: usize = 2_000;

        let states = run_closure_on_small_stack(|atn, scratch| {
            let stop_ref = atn.make_state_ref(STOP_STATE);
            let step_ref = atn.make_state_ref(STEP_STATE);
            let terminal_ref = atn.make_state_ref(TERMINAL_STATE);

            let mut ctx =
                PredictionContextRef::from(scratch.alloc(PredictionContext::new_singleton(
                    Some(PredictionContextRef::new_empty()),
                    terminal_ref,
                )));
            for _ in 0..DEPTH {
                ctx = PredictionContextRef::from(
                    scratch.alloc(PredictionContext::new_singleton(Some(ctx), step_ref)),
                );
            }
            ATNConfig::new(stop_ref, 1, Some(ctx))
        })
        .expect("closure should grow the thread stack instead of overflowing");

        assert_eq!(states, vec![TERMINAL_STATE]);
    }

    #[test]
    fn closure_returns_nesting_limit_exceeded_on_unbounded_recursion() {
        let err = run_closure_on_small_stack(|atn, _scratch| {
            ATNConfig::new(
                atn.make_state_ref(LOOP_STATE),
                1,
                Some(PredictionContextRef::new_empty()),
            )
        })
        .expect_err("unbounded epsilon cycle should hit the nesting limit");

        assert!(
            err.source()
                .is_some_and(|source| source.is::<NestingLimitExceededError>()),
            "expected NestingLimitExceededError, got {err:?}"
        );
    }
}
