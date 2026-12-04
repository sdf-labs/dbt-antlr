// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Bo Lin
//! Stack-guard placement for generated parser rule functions.
//!
//! Each generated rule function wraps its body in `parse_rule!`. A guarded
//! rule runs `run_rule_body`, which grows the stack when remaining stack space
//! drops below `STACKER_RED_ZONE_BYTES`.
//!
//! Eliding the guard on a rule removes that check on the hot path. This pass
//! operates on the compiled parser ATN graph and optional static DFA tables:
//! it keeps every rule guarded if it contains opaque user code, breaks every
//! cycle in the call graph, and bounds every unguarded call chain to at most
//! [`MAX_UNGUARDED_RULE_FRAMES`] consecutive frames.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use petgraph::algo::tarjan_scc;
use petgraph::graph::DiGraph;

use crate::grammar::atn::{
    AtnStateKind, CompiledParser, DecisionLookahead, FinalizedAtnGraph, FinalizedTransitionKind,
};
use crate::grammar::model::{Block, Element, ElementKind, Rule};
use crate::optimization::{AtnFallback, StaticParserTables};

/// Maximum number of consecutive unguarded `parse_rule!` frames on any call path.
pub(crate) const MAX_UNGUARDED_RULE_FRAMES: usize = 3;

/// Computes the `stack_guard` flag for every rule in `compiled`.
pub(crate) fn compute_stack_guards(
    compiled: &CompiledParser,
    static_tables: Option<&StaticParserTables>,
) -> Vec<bool> {
    let (callees, force_guard) = extract_call_graph(compiled, static_tables);
    assign_guards_for_graph(&callees, &force_guard)
}

fn assign_guards_for_graph(callees: &[BTreeSet<usize>], force_guard: &[bool]) -> Vec<bool> {
    let n = callees.len();
    debug_assert_eq!(n, force_guard.len());

    let graph = build_subgraph(&(0..n).collect::<Vec<_>>(), callees);
    let components = tarjan_scc(&graph);

    let mut guarded = vec![true; n];
    let mut unguarded_depth = vec![0_usize; n];

    for component in components {
        let rules: Vec<usize> = component.into_iter().map(|node| graph[node]).collect();
        if rules.len() == 1 && !callees[rules[0]].contains(&rules[0]) {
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
        for g in cycle_guards {
            guarded[g] = true;
            unguarded_depth[g] = 0;
        }
        for u in remaining_rev_topo {
            assign_dag_node(u, callees, force_guard, &mut guarded, &mut unguarded_depth);
        }
    }

    #[cfg(debug_assertions)]
    verify_invariants(&guarded, callees, force_guard);

    guarded
}

fn assign_dag_node(
    u: usize,
    callees: &[BTreeSet<usize>],
    force_guard: &[bool],
    guarded: &mut [bool],
    unguarded_depth: &mut [usize],
) {
    if force_guard[u] {
        guarded[u] = true;
        unguarded_depth[u] = 0;
        return;
    }

    let max_callee_depth = callees[u]
        .iter()
        .map(|&callee| unguarded_depth[callee])
        .max()
        .unwrap_or(0);
    let depth = max_callee_depth + 1;
    if depth <= MAX_UNGUARDED_RULE_FRAMES {
        guarded[u] = false;
        unguarded_depth[u] = depth;
    } else {
        guarded[u] = true;
        unguarded_depth[u] = 0;
    }
}

fn select_cycle_guards(
    component: &[usize],
    callees: &[BTreeSet<usize>],
    force_guard: &[bool],
) -> (BTreeSet<usize>, Vec<usize>) {
    let mut fvs: BTreeSet<usize> = component
        .iter()
        .copied()
        .filter(|&u| force_guard[u] || callees[u].contains(&u))
        .collect();

    loop {
        let remaining: Vec<usize> = component
            .iter()
            .copied()
            .filter(|u| !fvs.contains(u))
            .collect();
        let sub_graph = build_subgraph(&remaining, callees);
        let sub_sccs = tarjan_scc(&sub_graph);

        let cyclic_sccs: Vec<Vec<usize>> = sub_sccs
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

fn pick_cycle_hub(cyclic_sccs: &[Vec<usize>], callees: &[BTreeSet<usize>]) -> usize {
    let mut best = None;

    for scc in cyclic_sccs {
        let members: BTreeSet<usize> = scc.iter().copied().collect();
        let mut in_deg: BTreeMap<usize, usize> = BTreeMap::new();
        let mut out_deg: BTreeMap<usize, usize> = BTreeMap::new();

        for &u in &members {
            in_deg.entry(u).or_insert(0);
            out_deg.entry(u).or_insert(0);
            for &v in &callees[u] {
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

fn build_subgraph(nodes: &[usize], callees: &[BTreeSet<usize>]) -> DiGraph<usize, ()> {
    let mut graph = DiGraph::<usize, ()>::with_capacity(nodes.len(), nodes.len());
    let mut index_map = BTreeMap::new();
    for &u in nodes {
        index_map.insert(u, graph.add_node(u));
    }
    for &u in nodes {
        let from = index_map[&u];
        for &v in &callees[u] {
            if let Some(&to) = index_map.get(&v) {
                graph.add_edge(from, to, ());
            }
        }
    }
    graph
}

fn extract_call_graph(
    compiled: &CompiledParser,
    static_tables: Option<&StaticParserTables>,
) -> (Vec<BTreeSet<usize>>, Vec<bool>) {
    let rules = &compiled.semantic.unit.rules;
    let n = rules.len();
    let mut callees = vec![BTreeSet::new(); n];
    let mut force_guard: Vec<bool> = rules.iter().map(rule_has_user_code).collect();

    let mut has_user_sempreds = false;
    for transition in &compiled.graph.transitions {
        match transition.kind {
            FinalizedTransitionKind::Rule { rule_index, .. } => {
                if let Some(caller) = compiled.graph.states[transition.source].rule_index {
                    if caller < n && rule_index < n {
                        callees[caller].insert(rule_index);
                    } else if caller < n {
                        force_guard[caller] = true;
                    }
                }
            }
            FinalizedTransitionKind::Predicate { rule_index, .. } => {
                has_user_sempreds = true;
                if rule_index < n {
                    force_guard[rule_index] = true;
                }
            }
            _ => {}
        }
    }

    let decision_looks: BTreeMap<usize, &DecisionLookahead> = compiled
        .analysis
        .decision_lookahead
        .iter()
        .map(|look| (look.state, look))
        .collect();

    for (decision, &state_idx) in compiled.graph.decisions.iter().enumerate() {
        let Some(owner) = compiled.graph.states[state_idx].rule_index else {
            continue;
        };
        if owner >= n {
            continue;
        }
        if let Some(plan) = static_tables.and_then(|tables| tables.descent(decision)) {
            for group in &plan.groups {
                if group.rule < n {
                    callees[owner].insert(group.rule);
                } else {
                    force_guard[owner] = true;
                }
            }
        }
        if has_user_sempreds
            && decision_can_adaptive_predict(
                &compiled.graph,
                decision,
                state_idx,
                decision_looks.get(&state_idx).copied(),
                static_tables,
            )
        {
            force_guard[owner] = true;
        }
    }

    (callees, force_guard)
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
fn verify_invariants(guarded: &[bool], callees: &[BTreeSet<usize>], force_guard: &[bool]) {
    let unguarded: Vec<usize> = guarded
        .iter()
        .enumerate()
        .filter_map(|(i, &is_guarded)| (!is_guarded).then_some(i))
        .collect();

    for &u in &unguarded {
        debug_assert!(
            !force_guard[u],
            "rule {u} has forced guard but was left unguarded"
        );
        debug_assert!(
            !callees[u].contains(&u),
            "self-recursive rule {u} was left unguarded"
        );
    }

    let sub = build_subgraph(&unguarded, callees);
    let sccs = tarjan_scc(&sub);
    let mut depth: BTreeMap<usize, usize> = BTreeMap::new();
    for scc in sccs {
        debug_assert_eq!(scc.len(), 1, "unguarded subgraph contains a directed cycle");
        let u = sub[scc[0]];
        let max_child = callees[u]
            .iter()
            .filter_map(|v| depth.get(v).copied())
            .max()
            .unwrap_or(0);
        let u_depth = max_child + 1;
        debug_assert!(
            u_depth <= MAX_UNGUARDED_RULE_FRAMES,
            "unguarded call chain from rule {u} has length {u_depth} > {MAX_UNGUARDED_RULE_FRAMES}"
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
            let dir = std::env::temp_dir()
                .join(format!("dbt-antlr-stack-guard-{}-{id}", std::process::id()));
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
        let guards = compute_stack_guards(compiled, static_tables);
        compiled
            .semantic
            .unit
            .rules
            .iter()
            .zip(guards)
            .map(|(rule, guarded)| (rule.name.clone(), guarded))
            .collect()
    }

    fn edges(n: usize, pairs: &[(usize, usize)]) -> Vec<BTreeSet<usize>> {
        let mut callees = vec![BTreeSet::new(); n];
        for &(from, to) in pairs {
            callees[from].insert(to);
        }
        callees
    }

    #[test]
    fn empty_graph_is_handled() {
        let guards = assign_guards_for_graph(&[], &[]);
        assert!(guards.is_empty());
    }

    #[test]
    fn linear_chain_guards_every_fourth_frame() {
        // 0 -> 1 -> 2 -> 3 -> 4 -> 5 -> 6 (leaf)
        let callees = edges(7, &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 6)]);
        let guards = assign_guards_for_graph(&callees, &[false; 7]);
        assert_eq!(guards, vec![false, false, false, true, false, false, false]);
    }

    #[test]
    fn diamond_dag_uses_longest_path() {
        // 0 -> 1 -> 2 -> 3 -> 4 (depth 5), plus shortcut 0 -> 4
        let callees = edges(5, &[(0, 1), (0, 4), (1, 2), (2, 3), (3, 4)]);
        let guards = assign_guards_for_graph(&callees, &[false; 5]);
        assert_eq!(guards, vec![false, true, false, false, false]);
    }

    #[test]
    fn self_recursive_rule_is_always_guarded() {
        let callees = edges(2, &[(0, 0), (0, 1)]);
        let guards = assign_guards_for_graph(&callees, &[false; 2]);
        assert_eq!(guards, vec![true, false]);
    }

    #[test]
    fn mutual_recursion_hub_and_spoke_guards_hub_only() {
        // Hub 0 calls 1, 2, 3; each calls back to 0.
        let callees = edges(4, &[(0, 1), (0, 2), (0, 3), (1, 0), (2, 0), (3, 0)]);
        let guards = assign_guards_for_graph(&callees, &[false; 4]);
        assert_eq!(guards, vec![true, false, false, false]);
    }

    #[test]
    fn long_cycle_enforces_both_cycle_break_and_stride_k() {
        // 0 -> 1 -> 2 -> 3 -> 4 -> 5 -> 0
        let callees = edges(6, &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 0)]);
        let guards = assign_guards_for_graph(&callees, &[false; 6]);
        assert_eq!(guards.iter().filter(|&&g| g).count(), 2);
        assert!(guards[0]);
        assert!(guards[2]);
    }

    #[test]
    fn multi_sub_cycle_scc_breaks_all_cycles() {
        // Two triangles sharing edge 0 <-> 1, plus inner cycle 2 <-> 3.
        let callees = edges(4, &[(0, 1), (1, 0), (0, 2), (2, 3), (3, 2), (3, 1)]);
        let guards = assign_guards_for_graph(&callees, &[false; 4]);
        assert!(guards.iter().any(|&g| g));
    }

    #[test]
    fn scc_calling_depth_three_dag_guards_non_fvs_member() {
        // Cycle 0 <-> 1; node 1 also calls DAG chain 2 -> 3 -> 4 (depth 3).
        let callees = edges(5, &[(0, 1), (1, 0), (1, 2), (2, 3), (3, 4)]);
        let guards = assign_guards_for_graph(&callees, &[false; 5]);
        assert_eq!(guards, vec![true, true, false, false, false]);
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
        let (callees, _) = extract_call_graph(compiled, Some(static_tables));
        let rule_index = |name: &str| {
            compiled
                .semantic
                .unit
                .rules
                .iter()
                .position(|r| r.name == name)
                .unwrap()
        };
        let top = rule_index("top");
        let expr = rule_index("expr");
        assert!(static_tables.shared_rules().any(|r| r == expr));
        assert!(callees[top].contains(&expr));
    }
}
