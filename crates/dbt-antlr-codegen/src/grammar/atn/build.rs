// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Konstantin Vyatkin
use std::collections::BTreeMap;

use dbt_antlr_runtime::atn::ATN;
use dbt_antlr_runtime::atn::atn_state::{
    ATNStateRef, ATNStateType, BaseATNState, BasicBlockStartState, BasicState, BlockEndState,
    LoopEndState, PlusBlockStartState, PlusLoopBackState, RuleStartState, RuleStopState,
    StarBlockStartState, StarLoopEntryState, StarLoopbackState, TokenStartState,
};
use dbt_antlr_runtime::atn::atn_type::ATNType;
use dbt_antlr_runtime::atn::transition::{
    ActionTransition, AtomTransition, EpsilonTransition, NotSetTransition,
    PrecedencePredicateTransition, PredicateTransition, RangeTransition, RuleTransition,
    SetTransition, Transition, WildcardTransition,
};
use dbt_antlr_runtime::interval_set::{IntervalSet, IntervalSetBuf};

use super::super::model::{
    BuildStateId, BuildTransitionId, FinalizedStateId, FinalizedTransitionId, ModelNodeId,
};
use super::super::provenance::{
    AtnProvenance, Origin, ProvenanceIndex, SyntheticReason, extend_unique,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum BuildTransitionKind {
    Epsilon,
    Atom(i32),
    Range {
        start: i32,
        stop: i32,
    },
    Set(Vec<(i32, i32)>),
    NotSet(Vec<(i32, i32)>),
    Wildcard,
    Rule {
        rule_index: usize,
        follow: BuildStateId,
        precedence: i32,
    },
    Predicate {
        rule_index: usize,
        predicate_index: usize,
        context_dependent: bool,
    },
    Action {
        rule_index: usize,
        action_index: Option<usize>,
        context_dependent: bool,
    },
    Precedence(i32),
}

#[derive(Clone, Debug)]
pub(crate) struct BuildTransition {
    pub(crate) target: BuildStateId,
    pub(crate) kind: BuildTransitionKind,
    pub(crate) origins: Vec<Origin>,
}

pub(crate) struct BuildTransitionSpec {
    pub(crate) source: BuildStateId,
    pub(crate) target: BuildStateId,
    pub(crate) kind: BuildTransitionKind,
    pub(crate) prepend: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct BuildState {
    pub(crate) id: BuildStateId,
    pub(crate) kind: ATNStateType,
    pub(crate) rule_index: Option<usize>,
    pub(crate) end_state: Option<BuildStateId>,
    pub(crate) loop_back_state: Option<BuildStateId>,
    pub(crate) non_greedy: bool,
    pub(crate) left_recursive_rule: bool,
    pub(crate) transitions: Vec<BuildTransitionId>,
    pub(crate) active: bool,
    pub(crate) origins: Vec<Origin>,
}

pub(crate) struct FinalizedAtn {
    pub(crate) atn: ATN,
    pub(crate) state_map: BTreeMap<BuildStateId, usize>,
    pub(crate) model_transitions: BTreeMap<ModelNodeId, Vec<FinalizedTransitionId>>,
    pub(crate) provenance: AtnProvenance,
}

#[derive(Clone, Debug)]
pub(crate) struct BuildGraph {
    pub(crate) max_token_type: i32,
    pub(crate) states: Vec<BuildState>,
    pub(crate) transitions: Vec<BuildTransition>,
    pub(crate) decisions: Vec<BuildStateId>,
    pub(crate) rule_starts: Vec<BuildStateId>,
    pub(crate) rule_stops: Vec<BuildStateId>,
    pub(crate) model_transitions: BTreeMap<ModelNodeId, Vec<BuildTransitionId>>,
}

impl BuildGraph {
    pub(crate) const fn new(max_token_type: i32) -> Self {
        Self {
            max_token_type,
            states: Vec::new(),
            transitions: Vec::new(),
            decisions: Vec::new(),
            rule_starts: Vec::new(),
            rule_stops: Vec::new(),
            model_transitions: BTreeMap::new(),
        }
    }

    pub(crate) fn add_state(
        &mut self,
        kind: ATNStateType,
        rule_index: Option<usize>,
        origins: impl IntoIterator<Item = Origin>,
    ) -> BuildStateId {
        let id = BuildStateId::new(
            u32::try_from(self.states.len()).expect("ATN state count exceeds u32"),
        );
        let mut unique_origins = Vec::new();
        extend_unique(&mut unique_origins, origins);
        self.states.push(BuildState {
            id,
            kind,
            rule_index,
            end_state: None,
            loop_back_state: None,
            non_greedy: false,
            left_recursive_rule: false,
            transitions: Vec::new(),
            active: true,
            origins: unique_origins,
        });
        id
    }

    pub(crate) fn add_synthetic_state(
        &mut self,
        kind: ATNStateType,
        rule_index: Option<usize>,
        reason: SyntheticReason,
        owner: ModelNodeId,
        provenance: &ProvenanceIndex,
    ) -> BuildStateId {
        let mut origins = provenance.origins(owner).to_vec();
        origins.push(Origin::Synthetic { reason, owner });
        self.add_state(kind, rule_index, origins)
    }

    pub(crate) fn add_transition(
        &mut self,
        spec: BuildTransitionSpec,
        origins: impl IntoIterator<Item = Origin>,
    ) -> BuildTransitionId {
        let BuildTransitionSpec {
            source,
            target,
            kind,
            prepend,
        } = spec;
        if let Some(existing) = self.state(source).transitions.iter().copied().find(|id| {
            let transition = self.transition(*id);
            transition.target == target && transition.kind == kind
        }) {
            self.record_transition_origins(existing, origins);
            return existing;
        }
        let id = BuildTransitionId::new(
            u32::try_from(self.transitions.len()).expect("ATN transition count exceeds u32"),
        );
        let mut unique_origins = Vec::new();
        extend_unique(&mut unique_origins, origins);
        self.transitions.push(BuildTransition {
            target,
            kind,
            origins: unique_origins,
        });
        let transitions = &mut self.state_mut(source).transitions;
        if prepend {
            transitions.insert(0, id);
        } else {
            transitions.push(id);
        }
        id
    }

    pub(crate) fn record_transition_origins(
        &mut self,
        id: BuildTransitionId,
        origins: impl IntoIterator<Item = Origin>,
    ) {
        extend_unique(&mut self.transition_mut(id).origins, origins);
    }

    pub(crate) fn add_synthetic_transition(
        &mut self,
        spec: BuildTransitionSpec,
        reason: SyntheticReason,
        owner: ModelNodeId,
        provenance: &ProvenanceIndex,
    ) -> BuildTransitionId {
        let mut origins = provenance.origins(owner).to_vec();
        origins.push(Origin::Synthetic { reason, owner });
        let transition = self.add_transition(spec, origins);
        self.record_model_transition(owner, transition);
        transition
    }

    pub(crate) fn record_model_transition(
        &mut self,
        owner: ModelNodeId,
        transition: BuildTransitionId,
    ) {
        let transitions = self.model_transitions.entry(owner).or_default();
        if !transitions.contains(&transition) {
            transitions.push(transition);
        }
    }

    pub(crate) fn state(&self, id: BuildStateId) -> &BuildState {
        &self.states[id.index()]
    }

    pub(crate) fn state_mut(&mut self, id: BuildStateId) -> &mut BuildState {
        &mut self.states[id.index()]
    }

    pub(crate) fn transition(&self, id: BuildTransitionId) -> &BuildTransition {
        &self.transitions[id.index()]
    }

    pub(crate) fn transition_mut(&mut self, id: BuildTransitionId) -> &mut BuildTransition {
        &mut self.transitions[id.index()]
    }

    pub(crate) fn remove_state(&mut self, id: BuildStateId) {
        self.state_mut(id).active = false;
    }

    pub(crate) fn add_decision(&mut self, state: BuildStateId) {
        self.decisions.push(state);
    }

    pub(crate) fn finalize(mut self, grammar_type: ATNType) -> FinalizedAtn {
        let mut state_map = BTreeMap::new();
        for state in self.states.iter().filter(|state| state.active) {
            let compact = state_map.len();
            state_map.insert(state.id, compact);
        }

        let rule_starts = self
            .rule_starts
            .iter()
            .map(|state| state_map[state])
            .collect::<Vec<_>>();
        let rule_stops = self
            .rule_stops
            .iter()
            .map(|state| state_map[state])
            .collect::<Vec<_>>();

        let mut atn = ATN::new(grammar_type, self.max_token_type);
        atn.alloc_states(state_map.len());
        for state in self.states.iter().filter(|state| state.active) {
            let state_number = state_map[&state.id];
            let base = BaseATNState::new(
                usize_to_i32(state_number),
                state.rule_index.map_or(-1, usize_to_i32),
                state_type_id(state.kind),
            );
            let runtime = match state.kind {
                ATNStateType::Invalid => continue,
                ATNStateType::Basic => BasicState::create(base),
                ATNStateType::RuleStart => {
                    let stop = state
                        .rule_index
                        .and_then(|rule_index| rule_stops.get(rule_index).copied());
                    RuleStartState::create(base, state_ref(&atn, stop), state.left_recursive_rule)
                }
                ATNStateType::BasicBlockStart => BasicBlockStartState::create(
                    base,
                    -1,
                    state.non_greedy,
                    state_ref(
                        &atn,
                        state
                            .end_state
                            .and_then(|target| state_map.get(&target).copied()),
                    ),
                ),
                ATNStateType::PlusBlockStart => PlusBlockStartState::create(
                    base,
                    -1,
                    state.non_greedy,
                    state_ref(
                        &atn,
                        state
                            .end_state
                            .and_then(|target| state_map.get(&target).copied()),
                    ),
                    ATNStateRef::invalid(),
                ),
                ATNStateType::StarBlockStart => StarBlockStartState::create(
                    base,
                    -1,
                    state.non_greedy,
                    state_ref(
                        &atn,
                        state
                            .end_state
                            .and_then(|target| state_map.get(&target).copied()),
                    ),
                ),
                ATNStateType::TokenStart => TokenStartState::create(base, -1, state.non_greedy),
                ATNStateType::RuleStop => RuleStopState::create(base),
                ATNStateType::BlockEnd => BlockEndState::create(base, ATNStateRef::invalid()),
                ATNStateType::StarLoopback => StarLoopbackState::create(base),
                ATNStateType::StarLoopEntry => StarLoopEntryState::create(
                    base,
                    -1,
                    state.non_greedy,
                    ATNStateRef::invalid(),
                    false,
                ),
                ATNStateType::PlusLoopBack => PlusLoopBackState::create(base, -1, state.non_greedy),
                ATNStateType::LoopEnd => LoopEndState::create(
                    base,
                    state_ref(
                        &atn,
                        state
                            .loop_back_state
                            .and_then(|target| state_map.get(&target).copied()),
                    ),
                ),
            };
            atn.add_state(runtime);
        }

        atn.rule_to_start_state = state_refs(&atn, &rule_starts);
        atn.rule_to_stop_state = state_refs(&atn, &rule_stops);
        for (decision_number, decision) in self
            .decisions
            .iter()
            .filter_map(|state| state_map.get(state).copied())
            .enumerate()
        {
            let reference = atn.make_state_ref(usize_to_i32(decision));
            atn.decision_to_state.push(reference);
            if let Some(field) = atn.get_state_mut(usize_to_i32(decision)).get_decision_mut() {
                *field = usize_to_i32(decision_number);
            }
        }

        let mut atn_provenance = AtnProvenance::default();
        let mut transition_ids = BTreeMap::new();
        for state in self.states.into_iter().filter(|state| state.active) {
            let source = state_map[&state.id];
            let state_id = FinalizedStateId::new(source);
            atn_provenance.record_state(state_id, state.origins);
            debug_assert!(
                state.kind != ATNStateType::RuleStop || state.transitions.is_empty(),
                "factories must not add outgoing transitions to rule stop states",
            );
            for transition_id in state.transitions {
                let edge = &mut self.transitions[transition_id.index()];
                let Some(&target_number) = state_map.get(&edge.target) else {
                    continue;
                };
                let target = atn.make_state_ref(usize_to_i32(target_number));
                let runtime = build_runtime_transition(&atn, &edge.kind, target, &state_map);
                let edge_index = atn
                    .get_state_mut(usize_to_i32(source))
                    .add_transition(runtime);
                let finalized_id = FinalizedTransitionId::new(state_id, edge_index);
                atn_provenance.record_transition(finalized_id, std::mem::take(&mut edge.origins));
                transition_ids.insert(transition_id, finalized_id);
            }
        }

        let model_transitions = self
            .model_transitions
            .into_iter()
            .filter_map(|(model, transitions)| {
                let transitions = transitions
                    .into_iter()
                    .filter_map(|transition| transition_ids.get(&transition).copied())
                    .collect::<Vec<_>>();
                (!transitions.is_empty()).then_some((model, transitions))
            })
            .collect();

        add_rule_return_edges(&mut atn);
        if atn.grammar_type == ATNType::Parser {
            mark_precedence_decisions(&mut atn);
        }

        FinalizedAtn {
            atn,
            state_map,
            model_transitions,
            provenance: atn_provenance,
        }
    }
}

pub(crate) fn usize_to_i32(value: usize) -> i32 {
    i32::try_from(value).expect("ATN value exceeds i32")
}

const fn state_type_id(kind: ATNStateType) -> i32 {
    match kind {
        ATNStateType::Invalid => 0,
        ATNStateType::Basic => 1,
        ATNStateType::RuleStart => 2,
        ATNStateType::BasicBlockStart => 3,
        ATNStateType::PlusBlockStart => 4,
        ATNStateType::StarBlockStart => 5,
        ATNStateType::TokenStart => 6,
        ATNStateType::RuleStop => 7,
        ATNStateType::BlockEnd => 8,
        ATNStateType::StarLoopback => 9,
        ATNStateType::StarLoopEntry => 10,
        ATNStateType::PlusLoopBack => 11,
        ATNStateType::LoopEnd => 12,
    }
}

fn state_ref(atn: &ATN, number: Option<usize>) -> ATNStateRef {
    number.map_or(ATNStateRef::invalid(), |number| {
        atn.make_state_ref(usize_to_i32(number))
    })
}

fn state_refs(atn: &ATN, numbers: &[usize]) -> Vec<ATNStateRef> {
    numbers
        .iter()
        .map(|&number| atn.make_state_ref(usize_to_i32(number)))
        .collect()
}

fn runtime_set(ranges: &[(i32, i32)]) -> &'static IntervalSet {
    let mut set = IntervalSetBuf::new();
    for &(start, stop) in ranges {
        debug_assert!(start <= stop, "transition set range is reversed");
        set.add_range(start, stop);
    }
    // The runtime ATN and DFA infrastructure keeps one static ATN per process
    // and never frees it. Finalization runs before analysis, so a grammar that
    // fails analysis still leaks these interval sets.
    set.into_static()
}

fn build_runtime_transition(
    atn: &ATN,
    kind: &BuildTransitionKind,
    target: ATNStateRef,
    state_map: &BTreeMap<BuildStateId, usize>,
) -> Transition {
    match kind {
        BuildTransitionKind::Epsilon => EpsilonTransition::create(target, 0),
        BuildTransitionKind::Atom(label) => AtomTransition::create(target, *label),
        BuildTransitionKind::Range { start, stop } => {
            RangeTransition::create(target, *start, *stop)
        }
        BuildTransitionKind::Set(ranges) => SetTransition::create(target, runtime_set(ranges)),
        BuildTransitionKind::NotSet(ranges) => {
            NotSetTransition::create(target, runtime_set(ranges))
        }
        BuildTransitionKind::Wildcard => WildcardTransition::create(target),
        BuildTransitionKind::Rule {
            rule_index,
            follow,
            precedence,
        } => RuleTransition::create(
            target,
            atn.make_state_ref(usize_to_i32(state_map[follow])),
            usize_to_i32(*rule_index),
            *precedence,
        ),
        BuildTransitionKind::Predicate {
            rule_index,
            predicate_index,
            context_dependent,
        } => PredicateTransition::create(
            target,
            *context_dependent,
            usize_to_i32(*rule_index),
            usize_to_i32(*predicate_index),
        ),
        BuildTransitionKind::Action {
            rule_index,
            action_index,
            context_dependent,
        } => ActionTransition::create(
            target,
            *context_dependent,
            usize_to_i32(*rule_index),
            action_index.map_or(-1, usize_to_i32),
            0,
        ),
        BuildTransitionKind::Precedence(precedence) => {
            PrecedencePredicateTransition::create(target, *precedence)
        }
    }
}

fn add_rule_return_edges(atn: &mut ATN) {
    let mut return_edges = Vec::new();
    for state in atn.iter_states() {
        for transition in state.get_transitions() {
            let Some(rule) = transition.try_as::<RuleTransition>() else {
                continue;
            };
            let rule_index = rule.get_target().get_rule_index();
            let index = usize::try_from(rule_index).expect("rule index is not negative");
            let left_recursive = atn.rule_to_start_state[index]
                .try_as::<RuleStartState>()
                .is_some_and(|start| start.is_left_recursive);
            let precedence_return = if left_recursive && rule.precedence() == 0 {
                rule_index
            } else {
                -1
            };
            return_edges.push((
                atn.rule_to_stop_state[index],
                rule.follow_state,
                precedence_return,
            ));
        }
    }
    for (stop, follow, precedence_return) in return_edges {
        atn.get_state_mut(stop.get_state_number())
            .add_transition(EpsilonTransition::create(follow, precedence_return));
    }
}

fn mark_precedence_decisions(atn: &mut ATN) {
    let candidates = atn
        .iter_states()
        .filter(|state| state.state_type() == ATNStateType::StarLoopEntry)
        .map(|state| state.get_state_number())
        .collect::<Vec<_>>();
    for state in candidates {
        let Ok(rule_index) = usize::try_from(atn.get_state(state).get_rule_index()) else {
            continue;
        };
        let left_recursive = atn
            .rule_to_start_state
            .get(rule_index)
            .and_then(|start| start.try_as::<RuleStartState>())
            .is_some_and(|start| start.is_left_recursive);
        if !left_recursive {
            continue;
        }
        let Some(loop_end) = atn
            .get_state(state)
            .get_transitions()
            .last()
            .map(|transition| transition.get_target())
        else {
            continue;
        };
        let leads_to_rule_stop = loop_end.state_type() == ATNStateType::LoopEnd
            && loop_end.has_epsilon_only_transitions()
            && loop_end
                .get_transitions()
                .first()
                .is_some_and(|transition| {
                    transition.get_target().state_type() == ATNStateType::RuleStop
                });
        if leads_to_rule_stop
            && let Some(entry) = atn.get_state_mut(state).try_as_mut::<StarLoopEntryState>()
        {
            entry.is_precedence = true;
        }
    }
}
