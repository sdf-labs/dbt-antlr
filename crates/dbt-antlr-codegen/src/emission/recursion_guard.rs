// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Bo Lin
//! Recursion-guard placement for generated parser rule functions.
//!
//! Each generated rule function wraps its body in `parse_rule!`. A guarded
//! rule runs `run_rule_body`, which grows the stack when remaining stack space
//! drops below `STACKER_RED_ZONE_BYTES`.
//!
//! Eliding the guard on a rule removes that check on the hot path. This pass
//! operates on the compiled parser call graph and optional static DFA tables:
//! it keeps every rule guarded if it contains opaque user code, breaks every
//! cycle in the call graph, and bounds every unguarded call chain to at most
//! [`MAX_UNGUARDED_RULE_FRAMES`] consecutive frames.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use petgraph::algo::tarjan_scc;
use petgraph::graph::DiGraph;

use crate::grammar::atn::{AtnStateKind, CompiledParser, DecisionLookahead, FinalizedAtnGraph};
use crate::grammar::model::{Block, Element, ElementKind, Rule, RuleId};
use crate::optimization::{AtnFallback, StaticParserTables};

/// Maximum number of consecutive unguarded `parse_rule!` frames on any call path.
pub(crate) const MAX_UNGUARDED_RULE_FRAMES: usize = 3;

/// Returns the set of rules in `compiled` that require a recursion guard.
pub(crate) fn compute_recursion_guards(
    compiled: &CompiledParser,
    static_tables: Option<&StaticParserTables>,
) -> BTreeSet<RuleId> {
    let callees = call_graph_with_descent(compiled, static_tables);
    let force_guard = forced_guards(compiled, static_tables);
    assign_guards_for_graph(&callees, &force_guard)
}

fn assign_guards_for_graph(
    callees: &BTreeMap<RuleId, BTreeSet<RuleId>>,
    force_guard: &BTreeSet<RuleId>,
) -> BTreeSet<RuleId> {
    let all_rules: Vec<RuleId> = callees.keys().copied().collect();
    let graph = build_subgraph(&all_rules, callees);
    let components = tarjan_scc(&graph);

    let mut guarded = BTreeSet::new();
    let mut unguarded_depth: BTreeMap<RuleId, usize> = BTreeMap::new();

    for component in components {
        let rules: Vec<RuleId> = component.into_iter().map(|node| graph[node]).collect();
        if rules.len() == 1 && !callees[&rules[0]].contains(&rules[0]) {
            assign_dag_node(
                rules[0],
                callees,
                force_guard,
                &mut guarded,
                &mut unguarded_depth,
            );
            continue;
        }

        let (cycle_guards, remaining_rev_topo) = select_cycle_guards(&rules, callees, force_guard);
        for rule in cycle_guards {
            guarded.insert(rule);
            unguarded_depth.insert(rule, 0);
        }
        for rule in remaining_rev_topo {
            assign_dag_node(
                rule,
                callees,
                force_guard,
                &mut guarded,
                &mut unguarded_depth,
            );
        }
    }

    #[cfg(debug_assertions)]
    verify_invariants(&guarded, callees, force_guard);

    guarded
}

fn assign_dag_node(
    rule: RuleId,
    callees: &BTreeMap<RuleId, BTreeSet<RuleId>>,
    force_guard: &BTreeSet<RuleId>,
    guarded: &mut BTreeSet<RuleId>,
    unguarded_depth: &mut BTreeMap<RuleId, usize>,
) {
    if force_guard.contains(&rule) {
        guarded.insert(rule);
        unguarded_depth.insert(rule, 0);
        return;
    }

    let max_callee_depth = callees[&rule]
        .iter()
        .filter_map(|callee| unguarded_depth.get(callee).copied())
        .max()
        .unwrap_or(0);
    let depth = max_callee_depth + 1;
    if depth <= MAX_UNGUARDED_RULE_FRAMES {
        unguarded_depth.insert(rule, depth);
    } else {
        guarded.insert(rule);
        unguarded_depth.insert(rule, 0);
    }
}

fn select_cycle_guards(
    component: &[RuleId],
    callees: &BTreeMap<RuleId, BTreeSet<RuleId>>,
    force_guard: &BTreeSet<RuleId>,
) -> (BTreeSet<RuleId>, Vec<RuleId>) {
    let mut fvs: BTreeSet<RuleId> = component
        .iter()
        .copied()
        .filter(|rule| force_guard.contains(rule) || callees[rule].contains(rule))
        .collect();

    loop {
        let remaining: Vec<RuleId> = component
            .iter()
            .copied()
            .filter(|rule| !fvs.contains(rule))
            .collect();
        let sub_graph = build_subgraph(&remaining, callees);
        let sub_sccs = tarjan_scc(&sub_graph);

        let cyclic_sccs: Vec<Vec<RuleId>> = sub_sccs
            .iter()
            .filter(|scc| scc.len() > 1)
            .map(|scc| scc.iter().map(|&node| sub_graph[node]).collect())
            .collect();

        if cyclic_sccs.is_empty() {
            let rev_topo = sub_sccs.into_iter().map(|scc| sub_graph[scc[0]]).collect();
            return (fvs, rev_topo);
        }

        let hub = pick_cycle_hub(&cyclic_sccs, callees);
        fvs.insert(hub);
    }
}

fn pick_cycle_hub(
    cyclic_sccs: &[Vec<RuleId>],
    callees: &BTreeMap<RuleId, BTreeSet<RuleId>>,
) -> RuleId {
    let mut best = None;

    for scc in cyclic_sccs {
        let members: BTreeSet<RuleId> = scc.iter().copied().collect();
        let mut in_deg: BTreeMap<RuleId, usize> = BTreeMap::new();
        let mut out_deg: BTreeMap<RuleId, usize> = BTreeMap::new();

        for &u in &members {
            in_deg.entry(u).or_insert(0);
            out_deg.entry(u).or_insert(0);
            for &v in &callees[&u] {
                if members.contains(&v) {
                    *out_deg.entry(u).or_insert(0) += 1;
                    *in_deg.entry(v).or_insert(0) += 1;
                }
            }
        }

        for &u in &members {
            let ind = in_deg[&u];
            let outd = out_deg[&u];
            let key = (ind * outd, ind + outd, Reverse(u));
            if best.is_none_or(|(best_key, _)| key > best_key) {
                best = Some((key, u));
            }
        }
    }

    best.expect("cyclic_sccs is non-empty").1
}

fn build_subgraph(
    nodes: &[RuleId],
    callees: &BTreeMap<RuleId, BTreeSet<RuleId>>,
) -> DiGraph<RuleId, ()> {
    let mut graph = DiGraph::<RuleId, ()>::with_capacity(nodes.len(), nodes.len());
    let mut index_map = BTreeMap::new();
    for &u in nodes {
        index_map.insert(u, graph.add_node(u));
    }
    for &u in nodes {
        let from = index_map[&u];
        if let Some(targets) = callees.get(&u) {
            for &v in targets {
                if let Some(&to) = index_map.get(&v) {
                    graph.add_edge(from, to, ());
                }
            }
        }
    }
    graph
}

fn call_graph_with_descent(
    compiled: &CompiledParser,
    static_tables: Option<&StaticParserTables>,
) -> BTreeMap<RuleId, BTreeSet<RuleId>> {
    let mut callees: BTreeMap<RuleId, BTreeSet<RuleId>> = compiled
        .semantic
        .call_graph
        .iter()
        .map(|(&rule, targets)| (rule, targets.iter().copied().collect()))
        .collect();

    let Some(tables) = static_tables else {
        return callees;
    };

    let rules = &compiled.semantic.unit.rules;
    for (decision, &state_idx) in compiled.graph.decisions.iter().enumerate() {
        let Some(plan) = tables.descent(decision) else {
            continue;
        };
        let Some(owner) = compiled.graph.states[state_idx].rule else {
            continue;
        };
        let entry = callees.entry(owner).or_default();
        for group in &plan.groups {
            debug_assert!(group.rule < rules.len());
            if let Some(target) = rules.get(group.rule) {
                entry.insert(target.id);
            }
        }
    }

    callees
}

fn forced_guards(
    compiled: &CompiledParser,
    static_tables: Option<&StaticParserTables>,
) -> BTreeSet<RuleId> {
    let mut forced: BTreeSet<RuleId> = compiled
        .semantic
        .unit
        .rules
        .iter()
        .filter(|rule| rule_has_user_code(rule))
        .map(|rule| rule.id)
        .collect();

    let mut has_user_sempreds = false;
    for predicate in compiled.semantic.bindings.predicates.values() {
        if predicate.precedence.is_none() {
            has_user_sempreds = true;
            forced.insert(predicate.rule);
        }
    }

    if !has_user_sempreds {
        return forced;
    }

    let decision_looks: BTreeMap<usize, &DecisionLookahead> = compiled
        .analysis
        .decision_lookahead
        .iter()
        .map(|look| (look.state, look))
        .collect();

    for (decision, &state_idx) in compiled.graph.decisions.iter().enumerate() {
        let Some(owner) = compiled.graph.states[state_idx].rule else {
            continue;
        };
        if decision_can_adaptive_predict(
            &compiled.graph,
            decision,
            state_idx,
            decision_looks.get(&state_idx).copied(),
            static_tables,
        ) {
            forced.insert(owner);
        }
    }

    forced
}

fn rule_has_user_code(rule: &Rule) -> bool {
    !rule.actions.is_empty()
        || !rule.catches.is_empty()
        || rule.finally_action.is_some()
        || block_has_user_code(&rule.block)
}

fn block_has_user_code(block: &Block) -> bool {
    block
        .alternatives
        .iter()
        .any(|alt| alt.elements.iter().any(element_has_user_code))
}

fn element_has_user_code(element: &Element) -> bool {
    match &element.kind {
        ElementKind::Block(block) => block_has_user_code(block),
        ElementKind::Action { body, .. } => !body.is_empty(),
        ElementKind::RuleCall(call) => call.arguments.is_some(),
        ElementKind::Predicate {
            body,
            fail,
            precedence,
            ..
        } => {
            (precedence.is_none() && !body.is_empty())
                || fail.as_deref().is_some_and(|text| text.starts_with('{'))
        }
        ElementKind::Terminal(_)
        | ElementKind::Range(..)
        | ElementKind::Set { .. }
        | ElementKind::Epsilon => false,
    }
}

fn decision_is_ll1(
    graph: &FinalizedAtnGraph,
    state_idx: usize,
    look: Option<&DecisionLookahead>,
) -> bool {
    let state = &graph.states[state_idx];
    if state.non_greedy || !look.is_some_and(|lookahead| lookahead.disjoint) {
        return false;
    }
    match state.kind {
        AtnStateKind::StarLoopEntry | AtnStateKind::PlusLoopBack => graph
            .transitions
            .iter()
            .filter(|transition| transition.source == state_idx)
            .map(|transition| &graph.states[transition.target])
            .find(|target| target.kind != AtnStateKind::LoopEnd)
            .is_some_and(|block_start| block_start.transitions.len() == 1),
        _ => true,
    }
}

fn decision_can_adaptive_predict(
    graph: &FinalizedAtnGraph,
    decision: usize,
    state_idx: usize,
    look: Option<&DecisionLookahead>,
    static_tables: Option<&StaticParserTables>,
) -> bool {
    if static_tables.is_some_and(|tables| tables.atn_fallback() == AtnFallback::Forbidden) {
        return false;
    }
    if decision_is_ll1(graph, state_idx, look) {
        return false;
    }
    let Some(tables) = static_tables else {
        return true;
    };
    if !tables.has_table(decision) || graph.states[state_idx].non_greedy {
        return true;
    }
    tables.defers(decision) || tables.descent(decision).is_some()
}

#[cfg(debug_assertions)]
fn verify_invariants(
    guarded: &BTreeSet<RuleId>,
    callees: &BTreeMap<RuleId, BTreeSet<RuleId>>,
    force_guard: &BTreeSet<RuleId>,
) {
    let unguarded: Vec<RuleId> = callees
        .keys()
        .copied()
        .filter(|rule| !guarded.contains(rule))
        .collect();

    for &u in &unguarded {
        debug_assert!(
            !force_guard.contains(&u),
            "rule {u:?} has forced guard but was left unguarded"
        );
        debug_assert!(
            !callees[&u].contains(&u),
            "self-recursive rule {u:?} was left unguarded"
        );
    }

    let sub = build_subgraph(&unguarded, callees);
    let sccs = tarjan_scc(&sub);
    let mut depth: BTreeMap<RuleId, usize> = BTreeMap::new();
    for scc in sccs {
        debug_assert_eq!(scc.len(), 1, "unguarded subgraph contains a directed cycle");
        let u = sub[scc[0]];
        let max_child = callees[&u]
            .iter()
            .filter_map(|v| depth.get(v).copied())
            .max()
            .unwrap_or(0);
        let u_depth = max_child + 1;
        debug_assert!(
            u_depth <= MAX_UNGUARDED_RULE_FRAMES,
            "unguarded call chain from rule {u:?} has length {u_depth} > {MAX_UNGUARDED_RULE_FRAMES}"
        );
        depth.insert(u, u_depth);
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::*;
    use crate::grammar::compiler;
    use crate::grammar::loader::LoadOptions;
    use crate::optimization::{OptimizationOptions, OptimizationPlan};

    struct TempGrammar {
        dir: PathBuf,
        path: PathBuf,
    }

    impl TempGrammar {
        fn new(name: &str, content: &str) -> Self {
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let id = COUNTER.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!(
                "dbt-antlr-recursion-guard-{}-{id}",
                std::process::id()
            ));
            std::fs::create_dir_all(&dir).expect("create temp grammar dir");
            let path = dir.join(format!("{name}.g4"));
            std::fs::write(&path, content).expect("write temp grammar");
            Self { dir, path }
        }
    }

    impl Drop for TempGrammar {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    fn compile_and_guard(
        name: &str,
        grammar: &str,
        plan: &OptimizationPlan,
    ) -> BTreeMap<String, bool> {
        let temp = TempGrammar::new(name, grammar);
        let compilation = compiler::compile_with_plan(
            LoadOptions {
                roots: vec![temp.path.clone()],
                library_directories: Vec::new(),
            },
            plan,
        )
        .unwrap_or_else(|err| panic!("failed to compile {name}: {err:?}"));
        let (&parser_id, compiled) = compilation
            .parsers
            .iter()
            .next()
            .expect("compiled grammar has a parser");
        let static_tables = compilation.static_parser_tables(parser_id);
        let guards = compute_recursion_guards(compiled, static_tables);
        compiled
            .semantic
            .unit
            .rules
            .iter()
            .map(|rule| (rule.name.clone(), guards.contains(&rule.id)))
            .collect()
    }

    fn rule_id(index: u32) -> RuleId {
        RuleId::new(index)
    }

    fn edges(n: u32, pairs: &[(u32, u32)]) -> BTreeMap<RuleId, BTreeSet<RuleId>> {
        let mut callees: BTreeMap<RuleId, BTreeSet<RuleId>> =
            (0..n).map(|i| (rule_id(i), BTreeSet::new())).collect();
        for &(from, to) in pairs {
            callees
                .get_mut(&rule_id(from))
                .expect("from rule exists")
                .insert(rule_id(to));
        }
        callees
    }

    fn guard_flags(n: u32, guards: &BTreeSet<RuleId>) -> Vec<bool> {
        (0..n).map(|i| guards.contains(&rule_id(i))).collect()
    }

    #[test]
    fn empty_graph_is_handled() {
        let guards = assign_guards_for_graph(&BTreeMap::new(), &BTreeSet::new());
        assert!(guards.is_empty());
    }

    #[test]
    fn linear_chain_guards_every_fourth_frame() {
        let callees = edges(7, &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 6)]);
        let guards = assign_guards_for_graph(&callees, &BTreeSet::new());
        assert_eq!(
            guard_flags(7, &guards),
            vec![false, false, false, true, false, false, false]
        );
    }

    #[test]
    fn diamond_dag_uses_longest_path() {
        let callees = edges(5, &[(0, 1), (0, 4), (1, 2), (2, 3), (3, 4)]);
        let guards = assign_guards_for_graph(&callees, &BTreeSet::new());
        assert_eq!(
            guard_flags(5, &guards),
            vec![false, true, false, false, false]
        );
    }

    #[test]
    fn self_recursive_rule_is_always_guarded() {
        let callees = edges(2, &[(0, 0), (0, 1)]);
        let guards = assign_guards_for_graph(&callees, &BTreeSet::new());
        assert_eq!(guard_flags(2, &guards), vec![true, false]);
    }

    #[test]
    fn mutual_recursion_hub_and_spoke_guards_hub_only() {
        let callees = edges(4, &[(0, 1), (0, 2), (0, 3), (1, 0), (2, 0), (3, 0)]);
        let guards = assign_guards_for_graph(&callees, &BTreeSet::new());
        assert_eq!(guard_flags(4, &guards), vec![true, false, false, false]);
    }

    #[test]
    fn long_cycle_enforces_both_cycle_break_and_stride_k() {
        let callees = edges(6, &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 0)]);
        let guards = assign_guards_for_graph(&callees, &BTreeSet::new());
        assert_eq!(guards.len(), 2);
        assert!(guards.contains(&rule_id(0)));
        assert!(guards.contains(&rule_id(2)));
    }

    #[test]
    fn multi_sub_cycle_scc_breaks_all_cycles() {
        let callees = edges(4, &[(0, 1), (1, 0), (0, 2), (2, 3), (3, 2), (3, 1)]);
        let guards = assign_guards_for_graph(&callees, &BTreeSet::new());
        assert!(!guards.is_empty());
    }

    #[test]
    fn scc_calling_depth_three_dag_guards_non_fvs_member() {
        let callees = edges(5, &[(0, 1), (1, 0), (1, 2), (2, 3), (3, 4)]);
        let guards = assign_guards_for_graph(&callees, &BTreeSet::new());
        assert_eq!(
            guard_flags(5, &guards),
            vec![true, true, false, false, false]
        );
    }

    #[test]
    fn left_recursion_empty_action_and_precpred_stay_unguarded() {
        let guards = compile_and_guard(
            "SimpleLR",
            r#"
            grammar SimpleLR;
            a : a ID | ID ;
            ID : [a-z]+ ;
            "#,
            &OptimizationPlan::default(),
        );
        assert!(!guards["a"]);
    }

    #[test]
    fn user_code_forces_guard_on_rules() {
        let guards = compile_and_guard(
            "UserCode",
            r#"
            grammar UserCode;
            init_rule @init { let _ = 1; } : ID ;
            action_rule : ID { let _ = 2; } ;
            arg_caller : arg_callee[1] ;
            arg_callee[x: i32] : ID ;
            plain : ID ;
            ID : [a-z]+ ;
            "#,
            &OptimizationPlan::default(),
        );
        assert!(guards["init_rule"]);
        assert!(guards["action_rule"]);
        assert!(guards["arg_caller"]);
        assert!(!guards["arg_callee"]);
        assert!(!guards["plain"]);
    }

    #[test]
    fn hoisted_user_sempred_forces_guard_on_adaptive_predict_decisions() {
        let grammar = r#"
            grammar HoistedPred;
            ll1_only : A | B ;
            ambig : A B | A C ;
            pred_rule : {true}? A | B ;
            A : 'a' ;
            B : 'b' ;
            C : 'c' ;
        "#;
        let guards = compile_and_guard("HoistedPred", grammar, &OptimizationPlan::default());
        assert!(!guards["ll1_only"]);
        assert!(guards["ambig"]);
        assert!(guards["pred_rule"]);

        let hybrid = OptimizationPlan::from_options(&OptimizationOptions {
            static_parser_dfa: true,
            ..OptimizationOptions::default()
        })
        .expect("hybrid static-parser-dfa plan");
        let guards_hybrid = compile_and_guard("HoistedPred", grammar, &hybrid);
        assert!(!guards_hybrid["ll1_only"]);
        assert!(!guards_hybrid["ambig"]);
        assert!(guards_hybrid["pred_rule"]);
    }

    #[test]
    fn shared_descent_group_edge_is_included_in_call_graph() {
        let grammar = r#"
            grammar DescentChain;
            top : '(' expr ';' | '(' expr ',' ;
            expr : '(' expr ')' | ID ;
            ID : [a-z]+ ;
        "#;
        let plan = OptimizationPlan::from_options(&OptimizationOptions {
            static_parser_dfa: true,
            ..OptimizationOptions::default()
        })
        .expect("hybrid static-parser-dfa plan");
        let temp = TempGrammar::new("DescentChain", grammar);
        let compilation = compiler::compile_with_plan(
            LoadOptions {
                roots: vec![temp.path.clone()],
                library_directories: Vec::new(),
            },
            &plan,
        )
        .expect("compile DescentChain");
        let (&parser_id, compiled) = compilation.parsers.iter().next().expect("parser");
        let static_tables = compilation
            .static_parser_tables(parser_id)
            .expect("static parser tables");
        let callees = call_graph_with_descent(compiled, Some(static_tables));
        let rule_id_by_name = |name: &str| {
            compiled
                .semantic
                .unit
                .rules
                .iter()
                .find(|r| r.name == name)
                .unwrap()
                .id
        };
        let top = rule_id_by_name("top");
        let expr = rule_id_by_name("expr");
        let expr_index = compiled.semantic.recognizer.rule_numbers[&expr];
        assert!(static_tables.shared_rules().any(|r| r == expr_index));
        assert!(callees[&top].contains(&expr));
    }
}
