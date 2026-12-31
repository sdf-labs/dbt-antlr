// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Konstantin Vyatkin
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::rc::Rc;

use petgraph::algo::tarjan_scc;
use petgraph::graph::DiGraph;

use super::super::diagnostic::{CompilationError, Diagnostic, Severity};
use super::super::model::{BuildStateId, RuleId, SemanticGrammar};
use dbt_antlr_runtime::atn::ATN;
use dbt_antlr_runtime::atn::atn_state::ATNStateType;
use dbt_antlr_runtime::atn::transition::{
    AtomTransition, RangeTransition, RuleTransition, Transition, TransitionType,
};

use super::runtime_build::usize_to_i32;

const EOF_TOKEN_TYPE: i32 = -1;
const MIN_USER_TOKEN_TYPE: i32 = 1;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct DecisionLookahead {
    pub(crate) state: usize,
    pub(crate) alternatives: Vec<Option<Vec<(i32, i32)>>>,
    pub(crate) disjoint: bool,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct ParserAnalysis {
    pub(crate) decision_lookahead: Vec<DecisionLookahead>,
    pub(crate) nullable_rules: BTreeSet<RuleId>,
    pub(crate) recursive_components: Vec<Vec<RuleId>>,
    pub(crate) diagnostics: Vec<Diagnostic>,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct ParserCheckSite {
    pub(super) rule: RuleId,
    pub(super) start: usize,
    pub(super) stop: usize,
}

#[derive(Clone, Debug, Default)]
pub(super) struct ParserCheckSites {
    pub(super) closures: Vec<ParserCheckSite>,
    pub(super) optionals: Vec<ParserCheckSite>,
}

impl ParserCheckSites {
    pub(super) fn compact(
        state_map: &BTreeMap<BuildStateId, usize>,
        closures: impl IntoIterator<Item = (RuleId, BuildStateId, BuildStateId)>,
        optionals: impl IntoIterator<Item = (RuleId, BuildStateId, BuildStateId)>,
    ) -> Self {
        Self {
            closures: compact_sites(state_map, closures),
            optionals: compact_sites(state_map, optionals),
        }
    }
}

fn compact_sites(
    state_map: &BTreeMap<BuildStateId, usize>,
    sites: impl IntoIterator<Item = (RuleId, BuildStateId, BuildStateId)>,
) -> Vec<ParserCheckSite> {
    sites
        .into_iter()
        .filter_map(|(rule, start, stop)| {
            Some(ParserCheckSite {
                rule,
                start: *state_map.get(&start)?,
                stop: *state_map.get(&stop)?,
            })
        })
        .collect()
}

pub(crate) fn analyze_parser(
    grammar: &SemanticGrammar,
    atn: &ATN,
    check_sites: &ParserCheckSites,
) -> Result<ParserAnalysis, CompilationError> {
    let analyzer = LookAnalyzer::new(atn);
    let mut diagnostics = epsilon_diagnostics(grammar, atn, check_sites, &analyzer);
    if has_errors(&diagnostics) {
        return Err(CompilationError::new(diagnostics));
    }

    let nullable_rule_indices = nullable_rule_indices(atn);
    let recursive_components = left_recursive_components(grammar, atn, &nullable_rule_indices);
    diagnostics.extend(recursion_diagnostics(grammar, &recursive_components));
    if has_errors(&diagnostics) {
        return Err(CompilationError::new(diagnostics));
    }

    let nullable_rules = nullable_rule_indices
        .iter()
        .filter_map(|index| grammar.unit.rules.get(*index).map(|rule| rule.id))
        .collect();
    let decision_lookahead = decision_lookahead(atn, &analyzer);
    Ok(ParserAnalysis {
        decision_lookahead,
        nullable_rules,
        recursive_components,
        diagnostics,
    })
}

fn has_errors(diagnostics: &[Diagnostic]) -> bool {
    diagnostics
        .iter()
        .any(|diagnostic| diagnostic.severity == Severity::Error)
}

fn epsilon_diagnostics(
    grammar: &SemanticGrammar,
    atn: &ATN,
    check_sites: &ParserCheckSites,
    analyzer: &LookAnalyzer<'_>,
) -> Vec<Diagnostic> {
    let rules = grammar
        .unit
        .rules
        .iter()
        .map(|rule| (rule.id, rule))
        .collect::<BTreeMap<_, _>>();
    let mut diagnostics = Vec::new();
    for site in &check_sites.closures {
        let look = analyzer.look(
            usize_to_i32(site.start),
            Some(usize_to_i32(site.stop)),
            true,
            true,
        );
        let rule = rules[&site.rule];
        if look.epsilon {
            let (code, message) = if rule.left_recursion.is_some() {
                (
                    "G4A002",
                    format!(
                        "left recursive rule {} contains a left recursive alternative which can be followed by the empty string",
                        rule.name
                    ),
                )
            } else {
                (
                    "G4A001",
                    format!(
                        "rule {} contains a closure whose body can match an empty string",
                        rule.name
                    ),
                )
            };
            diagnostics.push(Diagnostic::error(code, rule.span.clone(), message));
        }
        if look.contains(EOF_TOKEN_TYPE) {
            diagnostics.push(Diagnostic::error(
                "G4A003",
                rule.span.clone(),
                format!(
                    "rule {} contains a closure whose body can match EOF",
                    rule.name
                ),
            ));
        }
    }

    for site in &check_sites.optionals {
        let mut bypasses = 0;
        let mut warned = false;
        let start = usize_to_i32(site.start);
        let stop = usize_to_i32(site.stop);
        for transition in atn.get_state(start).get_transitions() {
            let target = transition.get_target().get_state_number();
            if target == stop {
                bypasses += 1;
                continue;
            }
            let look = analyzer.look(target, Some(stop), true, true);
            if look.epsilon {
                let rule = rules[&site.rule];
                diagnostics.push(Diagnostic::warning(
                    "G4A004",
                    rule.span.clone(),
                    format!(
                        "rule {} contains an optional block with an alternative that can match an empty string",
                        rule.name
                    ),
                ));
                warned = true;
                break;
            }
        }
        if !warned {
            debug_assert_eq!(
                bypasses,
                1,
                "optional block must have one bypass: site={site:?}, targets={:?}",
                atn.get_state(start)
                    .get_transitions()
                    .iter()
                    .map(|transition| transition.get_target().get_state_number())
                    .collect::<Vec<_>>()
            );
        }
    }
    diagnostics
}

pub(super) fn nullable_rule_indices(atn: &ATN) -> BTreeSet<usize> {
    let mut nullable = BTreeSet::new();
    loop {
        let previous = nullable.len();
        for (rule, (start, stop)) in atn
            .rule_to_start_state
            .iter()
            .zip(&atn.rule_to_stop_state)
            .enumerate()
        {
            if epsilon_reaches(
                atn,
                start.get_state_number(),
                stop.get_state_number(),
                &nullable,
            ) {
                nullable.insert(rule);
            }
        }
        if nullable.len() == previous {
            return nullable;
        }
    }
}

fn epsilon_reaches(atn: &ATN, start: i32, stop: i32, nullable_rules: &BTreeSet<usize>) -> bool {
    let mut pending = vec![start];
    let mut visited = BTreeSet::new();
    while let Some(state) = pending.pop() {
        if state == stop {
            return true;
        }
        if !visited.insert(state) {
            continue;
        }
        for transition in atn.get_state(state).get_transitions() {
            if let Some(rule_edge) = transition.try_as::<RuleTransition>() {
                let rule_index =
                    usize::try_from(rule_edge.rule_index()).expect("rule index is not negative");
                if nullable_rules.contains(&rule_index) {
                    pending.push(rule_edge.follow_state.get_state_number());
                }
            } else if transition.is_epsilon() {
                pending.push(transition.get_target().get_state_number());
            }
        }
    }
    false
}

/// The rules that each rule can call before it reads a token, by rule index.
///
/// `nullable_rules` holds the indices of the rules that can match the empty
/// string. Thus the walk also continues after a call of such a rule.
pub(crate) fn left_corner_rules(
    atn: &ATN,
    nullable_rules: &BTreeSet<usize>,
) -> Vec<BTreeSet<usize>> {
    let mut left_corners = vec![BTreeSet::new(); atn.rule_to_start_state.len()];
    for (rule, start) in atn.rule_to_start_state.iter().enumerate() {
        collect_left_corners(
            atn,
            start.get_state_number(),
            nullable_rules,
            &mut left_corners[rule],
        );
    }
    left_corners
}

pub(super) fn left_recursive_components(
    grammar: &SemanticGrammar,
    atn: &ATN,
    nullable_rules: &BTreeSet<usize>,
) -> Vec<Vec<RuleId>> {
    let left_corners = left_corner_rules(atn, nullable_rules);

    let mut petgraph = DiGraph::<RuleId, ()>::new();
    let nodes = grammar
        .unit
        .rules
        .iter()
        .map(|rule| (rule.id, petgraph.add_node(rule.id)))
        .collect::<Vec<_>>();
    for (source, targets) in left_corners.iter().enumerate() {
        for target in targets {
            petgraph.add_edge(nodes[source].1, nodes[*target].1, ());
        }
    }

    let mut components = tarjan_scc(&petgraph)
        .into_iter()
        .filter_map(|component| {
            let cyclic = component.len() > 1
                || component
                    .first()
                    .is_some_and(|node| petgraph.find_edge(*node, *node).is_some());
            cyclic.then(|| {
                let mut rules = component
                    .into_iter()
                    .map(|node| petgraph[node])
                    .collect::<Vec<_>>();
                let first = rules
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, rule)| **rule)
                    .map_or(0, |(index, _)| index);
                rules.rotate_left(first);
                rules
            })
        })
        .collect::<Vec<_>>();
    components.sort();
    components
}

fn collect_left_corners(
    atn: &ATN,
    start: i32,
    nullable_rules: &BTreeSet<usize>,
    result: &mut BTreeSet<usize>,
) {
    let mut pending = vec![start];
    let mut visited = BTreeSet::new();
    while let Some(state) = pending.pop() {
        let atn_state = atn.get_state(state);
        if !visited.insert(state) || atn_state.state_type() == ATNStateType::RuleStop {
            continue;
        }
        for transition in atn_state.get_transitions() {
            if let Some(rule_edge) = transition.try_as::<RuleTransition>() {
                let rule_index =
                    usize::try_from(rule_edge.rule_index()).expect("rule index is not negative");
                result.insert(rule_index);
                if nullable_rules.contains(&rule_index) {
                    pending.push(rule_edge.follow_state.get_state_number());
                }
            } else if transition.is_epsilon() {
                pending.push(transition.get_target().get_state_number());
            }
        }
    }
}

pub(super) fn recursion_diagnostics(
    grammar: &SemanticGrammar,
    components: &[Vec<RuleId>],
) -> Vec<Diagnostic> {
    let rules = grammar
        .unit
        .rules
        .iter()
        .map(|rule| (rule.id, rule))
        .collect::<BTreeMap<_, _>>();
    components
        .iter()
        .filter_map(|component| {
            let first = rules.get(component.first()?)?;
            let names = component
                .iter()
                .filter_map(|rule| rules.get(rule).map(|rule| rule.name.as_str()))
                .collect::<Vec<_>>()
                .join(", ");
            let mut diagnostic = Diagnostic::error(
                "G4A005",
                first.span.clone(),
                format!("mutually left-recursive rules: [{names}]"),
            );
            for rule in component.iter().skip(1).filter_map(|rule| rules.get(rule)) {
                diagnostic =
                    diagnostic.with_related(rule.span.clone(), "cycle member is declared here");
            }
            Some(diagnostic)
        })
        .collect()
}

fn decision_lookahead(atn: &ATN, analyzer: &LookAnalyzer<'_>) -> Vec<DecisionLookahead> {
    atn.decision_to_state
        .iter()
        .map(|state_ref| {
            let state_number = state_ref.get_state_number();
            let state = atn.get_state(state_number);
            let transitions = state.get_transitions();
            let alternatives = if state.is_nongreedy_decision() == Some(true) {
                vec![None; transitions.len() + 1]
            } else {
                transitions
                    .iter()
                    .map(|transition| {
                        let look = analyzer.look(
                            transition.get_target().get_state_number(),
                            None,
                            false,
                            false,
                        );
                        (!look.hit_predicate && !look.ranges.is_empty()).then_some(look.ranges)
                    })
                    .collect()
            };
            let disjoint = alternatives_are_disjoint(&alternatives);
            DecisionLookahead {
                state: usize::try_from(state_number).expect("state number is not negative"),
                alternatives,
                disjoint,
            }
        })
        .collect()
}

fn alternatives_are_disjoint(alternatives: &[Option<Vec<(i32, i32)>>]) -> bool {
    let mut combined = Vec::new();
    for alternative in alternatives {
        let Some(alternative) = alternative else {
            return false;
        };
        if alternative
            .iter()
            .any(|range| range_overlaps_any(*range, &combined))
        {
            return false;
        }
        combined = normalize_ranges(
            &combined
                .into_iter()
                .chain(alternative.iter().copied())
                .collect::<Vec<_>>(),
        );
    }
    true
}

fn range_overlaps_any(range: (i32, i32), ranges: &[(i32, i32)]) -> bool {
    ranges
        .iter()
        .any(|other| range.0 <= other.1 && other.0 <= range.1)
}

pub(super) struct LookAnalyzer<'a> {
    atn: &'a ATN,
    rule_looks: RefCell<Vec<Vec<Rc<RuleLook>>>>,
}

impl<'a> LookAnalyzer<'a> {
    pub(super) fn new(atn: &'a ATN) -> Self {
        Self {
            atn,
            rule_looks: RefCell::new(vec![Vec::new(); atn.rule_to_start_state.len()]),
        }
    }

    pub(super) fn look(
        &self,
        start: i32,
        stop: Option<i32>,
        context_none: bool,
        see_through_predicates: bool,
    ) -> LookResult {
        let mut frame = LookFrame::default();
        let mut active = vec![false; self.atn.rule_to_start_state.len()];
        let mut epsilon = false;
        let mut pending = vec![start];
        let mut visited = HashSet::new();
        while let Some(state) = pending.pop() {
            if !visited.insert(state) {
                continue;
            }
            if stop == Some(state) && context_none {
                epsilon = true;
                continue;
            }
            let atn_state = self.atn.get_state(state);
            if atn_state.state_type() == ATNStateType::RuleStop {
                if context_none {
                    epsilon = true;
                    continue;
                }
                if atn_state.get_transitions().is_empty() {
                    frame.ranges.push((EOF_TOKEN_TYPE, EOF_TOKEN_TYPE));
                    continue;
                }
            }
            for transition in atn_state.get_transitions() {
                self.follow_transition(
                    transition,
                    &mut active,
                    see_through_predicates,
                    &mut pending,
                    &mut frame,
                );
            }
        }
        LookResult {
            ranges: normalize_ranges(&frame.ranges),
            epsilon,
            hit_predicate: frame.hit_predicate,
        }
    }

    /// Returns the look of `rule` from its start state to its stop state.
    ///
    /// `active` marks the rules on the call stack. The look does not enter
    /// an active rule again.
    fn rule_look(
        &self,
        rule: usize,
        active: &mut [bool],
        see_through_predicates: bool,
    ) -> Rc<RuleLook> {
        active[rule] = true;
        let known = self.rule_looks.borrow()[rule]
            .iter()
            .find(|look| look.matches(see_through_predicates, active))
            .cloned();
        if let Some(known) = known {
            active[rule] = false;
            return known;
        }

        let mut frame = LookFrame {
            tested: Some(BTreeSet::new()),
            ..LookFrame::default()
        };
        let mut reaches_stop = false;
        let mut pending = vec![self.atn.rule_to_start_state[rule].get_state_number()];
        let mut visited = HashSet::new();
        while let Some(state) = pending.pop() {
            if !visited.insert(state) {
                continue;
            }
            let atn_state = self.atn.get_state(state);
            if atn_state.state_type() == ATNStateType::RuleStop {
                reaches_stop = true;
                continue;
            }
            for transition in atn_state.get_transitions() {
                self.follow_transition(
                    transition,
                    active,
                    see_through_predicates,
                    &mut pending,
                    &mut frame,
                );
            }
        }
        let tested = frame.tested.unwrap_or_default();
        let look = Rc::new(RuleLook {
            see_through_predicates,
            tested: tested
                .into_iter()
                .map(|tested| (tested, active[tested]))
                .collect(),
            ranges: normalize_ranges(&frame.ranges),
            reaches_stop,
            hit_predicate: frame.hit_predicate,
        });
        active[rule] = false;
        self.rule_looks.borrow_mut()[rule].push(Rc::clone(&look));
        look
    }

    fn follow_transition(
        &self,
        transition: &Transition,
        active: &mut [bool],
        see_through_predicates: bool,
        pending: &mut Vec<i32>,
        frame: &mut LookFrame,
    ) {
        match transition.transition_type() {
            TransitionType::Rule => {
                let rule_edge = transition
                    .try_as::<RuleTransition>()
                    .expect("rule transition");
                let rule_index =
                    usize::try_from(rule_edge.rule_index()).expect("rule index is not negative");
                if let Some(tested) = &mut frame.tested {
                    tested.insert(rule_index);
                }
                if active[rule_index] {
                    return;
                }
                debug_assert_eq!(
                    transition.get_target().get_state_number(),
                    self.atn.rule_to_start_state[rule_index].get_state_number()
                );
                let callee = self.rule_look(rule_index, active, see_through_predicates);
                if let Some(tested) = &mut frame.tested {
                    tested.extend(callee.tested.iter().map(|(rule, _)| *rule));
                }
                frame.ranges.extend(callee.ranges.iter().copied());
                frame.hit_predicate |= callee.hit_predicate;
                if callee.reaches_stop {
                    pending.push(rule_edge.follow_state.get_state_number());
                }
            }
            TransitionType::Predicate | TransitionType::PrecedencePredicate => {
                if see_through_predicates {
                    pending.push(transition.get_target().get_state_number());
                } else {
                    frame.hit_predicate = true;
                }
            }
            TransitionType::Epsilon | TransitionType::Action => {
                pending.push(transition.get_target().get_state_number());
            }
            TransitionType::Atom => {
                let atom = transition
                    .try_as::<AtomTransition>()
                    .expect("atom transition");
                frame.ranges.push((atom.label(), atom.label()));
            }
            TransitionType::Range => {
                let range = transition
                    .try_as::<RangeTransition>()
                    .expect("range transition");
                frame.ranges.push((range.start(), range.stop()));
            }
            TransitionType::Set => {
                for interval in transition.get_label().expect("set label").as_slice() {
                    frame.ranges.push((interval.a, interval.b));
                }
            }
            TransitionType::NotSet => {
                let ranges = transition
                    .get_label()
                    .expect("not-set label")
                    .as_slice()
                    .iter()
                    .map(|interval| (interval.a, interval.b))
                    .collect::<Vec<_>>();
                frame.ranges.extend(complement_ranges(
                    &ranges,
                    MIN_USER_TOKEN_TYPE,
                    self.atn.max_token_type,
                ));
            }
            TransitionType::Wildcard => {
                frame
                    .ranges
                    .push((MIN_USER_TOKEN_TYPE, self.atn.max_token_type));
            }
        }
    }
}

#[derive(Default)]
struct LookFrame {
    ranges: Vec<(i32, i32)>,
    hit_predicate: bool,
    tested: Option<BTreeSet<usize>>,
}

/// The look of one called rule, from its start state to its stop state.
///
/// A look inside a called rule does not read the frames of its callers. The
/// result depends only on the rule, on the predicate mode, and on the active
/// rules that the look does not enter. `tested` holds each rule that the look
/// tried to call, and whether that rule was active. The result is correct for
/// each call stack that agrees on all of these rules.
struct RuleLook {
    see_through_predicates: bool,
    tested: Vec<(usize, bool)>,
    ranges: Vec<(i32, i32)>,
    reaches_stop: bool,
    hit_predicate: bool,
}

impl RuleLook {
    fn matches(&self, see_through_predicates: bool, active: &[bool]) -> bool {
        self.see_through_predicates == see_through_predicates
            && self
                .tested
                .iter()
                .all(|(rule, was_active)| active[*rule] == *was_active)
    }
}

#[derive(Default)]
pub(super) struct LookResult {
    ranges: Vec<(i32, i32)>,
    pub(super) epsilon: bool,
    hit_predicate: bool,
}

impl LookResult {
    pub(super) fn contains(&self, symbol: i32) -> bool {
        self.ranges
            .iter()
            .any(|(start, stop)| *start <= symbol && symbol <= *stop)
    }
}

fn complement_ranges(ranges: &[(i32, i32)], minimum: i32, maximum: i32) -> Vec<(i32, i32)> {
    if maximum < minimum {
        return Vec::new();
    }
    let ranges = normalize_ranges(ranges);
    let mut complement = Vec::new();
    let mut cursor = minimum;
    for (start, stop) in ranges {
        if stop < minimum || start > maximum {
            continue;
        }
        let start = start.max(minimum);
        let stop = stop.min(maximum);
        if cursor < start {
            complement.push((cursor, start - 1));
        }
        cursor = stop.saturating_add(1);
        if cursor > maximum {
            return complement;
        }
    }
    if cursor <= maximum {
        complement.push((cursor, maximum));
    }
    complement
}

fn normalize_ranges(ranges: &[(i32, i32)]) -> Vec<(i32, i32)> {
    let mut ranges = ranges.to_vec();
    ranges.sort_unstable();
    let mut normalized: Vec<(i32, i32)> = Vec::with_capacity(ranges.len());
    for (start, stop) in ranges {
        let (start, stop) = if start <= stop {
            (start, stop)
        } else {
            (stop, start)
        };
        if let Some((_, previous_stop)) = normalized.last_mut()
            && start <= previous_stop.saturating_add(1)
        {
            *previous_stop = (*previous_stop).max(stop);
        } else {
            normalized.push((start, stop));
        }
    }
    normalized
}
