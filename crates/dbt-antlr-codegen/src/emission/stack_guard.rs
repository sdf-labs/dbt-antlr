// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Bo Lin
//! Stack-guard placement for generated parser rule functions.
//!
//! Each generated rule function wraps its body in `parse_rule!`. A guarded
//! rule runs `run_rule_body`, which grows the stack when remaining stack space
//! drops below `STACKER_RED_ZONE_BYTES`.
//!
//! Eliding the guard on a rule removes that check on the hot path. This pass
//! keeps every rule guarded if it contains opaque user code, breaks every cycle
//! in the emitted call graph, and bounds every unguarded call chain to at most
//! [`MAX_UNGUARDED_RULE_FRAMES`] consecutive frames.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use petgraph::algo::tarjan_scc;
use petgraph::graph::DiGraph;

use crate::emission::model::{
    ActionChunkModel, RuleActionFunctionModel, RuleFunctionModel, SrcOpModel,
};

/// Maximum number of consecutive unguarded `parse_rule!` frames on any call path.
pub(crate) const MAX_UNGUARDED_RULE_FRAMES: usize = 3;

/// Sets [`RuleFunctionModel::stack_guard`] for every rule in `funcs`.
pub(crate) fn assign_stack_guards(
    funcs: &mut [RuleFunctionModel],
    sempred_funcs: &[RuleActionFunctionModel],
) {
    let (callees, force_guard) = extract_call_graph(funcs, sempred_funcs);
    let n = funcs.len();

    let graph = build_subgraph(&(0..n).collect::<Vec<_>>(), &callees);
    let components = tarjan_scc(&graph);

    let mut guarded = vec![true; n];
    let mut unguarded_depth = vec![0_usize; n];

    for component in components {
        let rules: Vec<usize> = component.into_iter().map(|node| graph[node]).collect();
        if rules.len() == 1 && !callees[rules[0]].contains(&rules[0]) {
            let u = rules[0];
            assign_dag_node(
                u,
                &callees,
                &force_guard,
                &mut guarded,
                &mut unguarded_depth,
            );
            continue;
        }

        let (cycle_guards, remaining_rev_topo) =
            select_cycle_guards(&rules, &callees, &force_guard);
        for g in cycle_guards {
            guarded[g] = true;
            unguarded_depth[g] = 0;
        }
        for u in remaining_rev_topo {
            assign_dag_node(
                u,
                &callees,
                &force_guard,
                &mut guarded,
                &mut unguarded_depth,
            );
        }
    }

    for (func, is_guarded) in funcs.iter_mut().zip(guarded) {
        func.stack_guard = is_guarded;
    }

    #[cfg(debug_assertions)]
    verify_invariants(funcs, &callees, &force_guard);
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
    funcs: &[RuleFunctionModel],
    sempred_funcs: &[RuleActionFunctionModel],
) -> (Vec<BTreeSet<usize>>, Vec<bool>) {
    let name_to_index: BTreeMap<&str, usize> = funcs
        .iter()
        .enumerate()
        .map(|(i, func)| (func.name.as_str(), i))
        .collect();
    let sempred_rules: BTreeSet<usize> = sempred_funcs
        .iter()
        .filter(|sf| {
            sf.actions
                .iter()
                .any(|action| !is_precpred_chunks(&action.chunks))
        })
        .map(|sf| sf.rule_index)
        .collect();
    let has_sempreds = !sempred_rules.is_empty();

    let mut callees = vec![BTreeSet::new(); funcs.len()];
    let mut force_guard = vec![false; funcs.len()];

    for (i, func) in funcs.iter().enumerate() {
        let mut collector = OpCollector {
            name_to_index: &name_to_index,
            has_sempreds,
            callees: &mut callees[i],
            force_guard: func.named_actions.init.is_some()
                || func.named_actions.after.is_some()
                || func.finally_action.is_some()
                || !func.exceptions.is_empty()
                || sempred_rules.contains(&func.index),
        };

        collector.collect_ops(&func.code);
        collector.collect_ops(&func.postamble);
        force_guard[i] = collector.force_guard;
    }

    (callees, force_guard)
}

struct OpCollector<'a> {
    name_to_index: &'a BTreeMap<&'a str, usize>,
    has_sempreds: bool,
    callees: &'a mut BTreeSet<usize>,
    force_guard: bool,
}

impl OpCollector<'_> {
    fn collect_ops(&mut self, ops: &[SrcOpModel]) {
        for op in ops {
            self.collect_op(op);
        }
    }

    fn record_rule_call(&mut self, name: &str) {
        if let Some(&callee) = self.name_to_index.get(name) {
            self.callees.insert(callee);
        } else {
            self.force_guard = true;
        }
    }

    fn collect_op(&mut self, op: &SrcOpModel) {
        match op {
            SrcOpModel::CodeBlockForOuterMostAlt { preamble, ops, .. }
            | SrcOpModel::CodeBlockForAlt { preamble, ops, .. } => {
                self.collect_ops(preamble);
                self.collect_ops(ops);
            }
            SrcOpModel::LL1AltBlock {
                preamble,
                alts,
                error,
                ..
            } => {
                self.collect_ops(preamble);
                self.collect_ops(alts);
                self.collect_op(error);
            }
            SrcOpModel::LL1OptionalBlock { alts, error, .. } => {
                self.collect_ops(alts);
                self.collect_op(error);
            }
            SrcOpModel::LL1OptionalBlockSingleAlt {
                expr,
                alts,
                preamble,
                error,
                follow_expr,
                ..
            } => {
                self.collect_op(expr);
                self.collect_ops(alts);
                self.collect_ops(preamble);
                self.collect_op(error);
                self.collect_op(follow_expr);
            }
            SrcOpModel::LL1StarBlockSingleAlt {
                loop_expr,
                alts,
                preamble,
                iteration,
                ..
            }
            | SrcOpModel::LL1PlusBlockSingleAlt {
                loop_expr,
                alts,
                preamble,
                iteration,
                ..
            } => {
                self.collect_op(loop_expr);
                self.collect_ops(alts);
                self.collect_ops(preamble);
                self.collect_ops(iteration);
            }
            SrcOpModel::AltBlock { preamble, alts, .. } => {
                self.force_guard |= self.has_sempreds;
                self.collect_ops(preamble);
                self.collect_ops(alts);
            }
            SrcOpModel::DFAAltBlock {
                choice,
                preamble,
                alts,
            } => {
                self.force_guard |= self.has_sempreds && choice.table_can_defer;
                self.collect_ops(preamble);
                self.collect_ops(alts);
            }
            SrcOpModel::DescentAltBlock {
                choice,
                preamble,
                alts,
                groups,
            } => {
                let can_adaptive_predict =
                    choice.table_can_defer || groups.iter().any(|g| g.static_fallback.is_none());
                self.force_guard |= self.has_sempreds && can_adaptive_predict;
                self.collect_ops(preamble);
                self.collect_ops(alts);
                for group in groups {
                    self.record_rule_call(&group.rule_name);
                }
            }
            SrcOpModel::OptionalBlock { alts, .. } => {
                self.force_guard |= self.has_sempreds;
                self.collect_ops(alts);
            }
            SrcOpModel::DFAOptionalBlock { choice, alts } => {
                self.force_guard |= self.has_sempreds && choice.table_can_defer;
                self.collect_ops(alts);
            }
            SrcOpModel::StarBlock {
                alts, iteration, ..
            } => {
                self.force_guard |= self.has_sempreds;
                self.collect_ops(alts);
                self.collect_ops(iteration);
            }
            SrcOpModel::DFAStarBlock {
                choice,
                alts,
                iteration,
            } => {
                self.force_guard |= self.has_sempreds && choice.table_can_defer;
                self.collect_ops(alts);
                self.collect_ops(iteration);
            }
            SrcOpModel::PlusBlock { alts, error, .. } => {
                self.force_guard |= self.has_sempreds;
                self.collect_ops(alts);
                self.collect_op(error);
            }
            SrcOpModel::DFAPlusBlock {
                choice,
                alts,
                error,
            } => {
                self.force_guard |= self.has_sempreds && choice.table_can_defer;
                self.collect_ops(alts);
                self.collect_op(error);
            }
            SrcOpModel::MatchSet { expr, capture, .. }
            | SrcOpModel::MatchNotSet { expr, capture, .. } => {
                self.collect_op(expr);
                self.collect_op(capture);
            }
            SrcOpModel::InvokeRule {
                name,
                arg_exprs_chunks,
                ..
            } => {
                self.record_rule_call(name);
                if !arg_exprs_chunks.is_empty() {
                    self.force_guard = true;
                }
            }
            SrcOpModel::Action { chunks } => {
                if !chunks.is_empty() {
                    self.force_guard = true;
                }
            }
            SrcOpModel::SemPred {
                chunks,
                fail_chunks,
                ..
            } => {
                if !is_precpred_chunks(chunks) || fail_chunks.is_some() {
                    self.force_guard = true;
                }
            }
            SrcOpModel::MatchToken { .. }
            | SrcOpModel::AddToLabelList { .. }
            | SrcOpModel::Wildcard { .. }
            | SrcOpModel::TestSetInline { .. }
            | SrcOpModel::ThrowNoViableAlt
            | SrcOpModel::RecRuleSetStopToken
            | SrcOpModel::RecRuleSetPrevCtx
            | SrcOpModel::RecRuleAltStartAction { .. }
            | SrcOpModel::RecRuleLabeledAltStartAction { .. }
            | SrcOpModel::RecRuleReplaceContext { .. }
            | SrcOpModel::CaptureNextToken { .. }
            | SrcOpModel::CaptureNextTokenType { .. } => {}
        }
    }
}

fn is_precpred_chunks(chunks: &[ActionChunkModel]) -> bool {
    let [ActionChunkModel::ActionText { text, .. }] = chunks else {
        return false;
    };
    text.strip_prefix("recog.precpred(None, ")
        .and_then(|rest| rest.strip_suffix(')'))
        .is_some_and(|digits| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
}

#[cfg(debug_assertions)]
fn verify_invariants(
    funcs: &[RuleFunctionModel],
    callees: &[BTreeSet<usize>],
    force_guard: &[bool],
) {
    let mut unguarded = Vec::new();
    for (i, func) in funcs.iter().enumerate() {
        if force_guard[i] {
            debug_assert!(
                func.stack_guard,
                "rule `{}` has forced stack guard",
                func.name
            );
        }
        if !func.stack_guard {
            debug_assert!(
                !callees[i].contains(&i),
                "unguarded rule `{}` has a self-loop",
                func.name
            );
            unguarded.push(i);
        }
    }

    let u_graph = build_subgraph(&unguarded, callees);
    let u_sccs = tarjan_scc(&u_graph);
    let mut depth = vec![0_usize; funcs.len()];

    for scc in u_sccs {
        debug_assert_eq!(scc.len(), 1, "unguarded rule subgraph contains a cycle");
        let u = u_graph[scc[0]];
        let max_child = callees[u]
            .iter()
            .filter(|&&v| !funcs[v].stack_guard)
            .map(|&v| depth[v])
            .max()
            .unwrap_or(0);
        depth[u] = max_child + 1;
        debug_assert!(
            depth[u] <= MAX_UNGUARDED_RULE_FRAMES,
            "unguarded rule `{}` exceeds max frame stride ({} > {})",
            funcs[u].name,
            depth[u],
            MAX_UNGUARDED_RULE_FRAMES
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::emission::model::{
        ChoiceModel, ChunkContextModel, DescentGroupModel, IndexedActionModel,
        RuleNamedActionsModel, StructDeclModel,
    };

    fn empty_struct_decl(name: &str) -> StructDeclModel {
        StructDeclModel {
            name: name.to_owned(),
            escaped_name: name.to_owned(),
            derived_from_name: name.to_owned(),
            provide_copy_from: false,
            attrs: Vec::new(),
            getters: Vec::new(),
            signatures: Vec::new(),
            ctor_attrs: Vec::new(),
            token_decls: Vec::new(),
            token_type_decls: Vec::new(),
            token_list_decls: Vec::new(),
            rule_context_decls: Vec::new(),
            rule_context_list_decls: Vec::new(),
            attribute_decls: Vec::new(),
        }
    }

    fn rule(index: usize, name: &str, code: Vec<SrcOpModel>) -> RuleFunctionModel {
        RuleFunctionModel {
            name: name.to_owned(),
            escaped_name: name.to_owned(),
            modifiers: Vec::new(),
            ctx_type: format!("{name}Context"),
            index,
            node_tag: index as u16,
            start_state: 0,
            has_lookahead_block: false,
            left_recursive: false,
            resume_target: false,
            stack_guard: true,
            args: Vec::new(),
            locals: Vec::new(),
            code,
            rule_ctx: empty_struct_decl(name),
            alt_label_ctxs: Vec::new(),
            named_actions: RuleNamedActionsModel::default(),
            finally_action: None,
            postamble: Vec::new(),
            exceptions: Vec::new(),
        }
    }

    fn invoke(name: &str) -> SrcOpModel {
        SrcOpModel::InvokeRule {
            name: name.to_owned(),
            escaped_name: name.to_owned(),
            state_number: 0,
            ctx_name: format!("{name}Context"),
            precedence: None,
            labels: Vec::new(),
            arg_exprs_chunks: Vec::new(),
        }
    }

    fn text_chunk(text: &str) -> ActionChunkModel {
        ActionChunkModel::ActionText {
            ctx: ChunkContextModel::new("Ctx"),
            text: text.to_owned(),
        }
    }

    fn dummy_choice() -> ChoiceModel {
        ChoiceModel {
            state_number: 0,
            decision: 0,
            exit_alt: 0,
            block_start_state_number: 0,
            loop_back_state_number: 0,
            greedy: true,
            alt_look: Vec::new(),
            table_can_defer: false,
        }
    }

    fn guards(funcs: &[RuleFunctionModel]) -> Vec<bool> {
        funcs.iter().map(|f| f.stack_guard).collect()
    }

    #[test]
    fn linear_chain_places_guard_every_four_frames() {
        let mut funcs = vec![
            rule(0, "r0", vec![invoke("r1")]),
            rule(1, "r1", vec![invoke("r2")]),
            rule(2, "r2", vec![invoke("r3")]),
            rule(3, "r3", vec![invoke("r4")]),
            rule(4, "r4", vec![invoke("r5")]),
            rule(5, "r5", vec![invoke("r6")]),
            rule(6, "r6", vec![invoke("r7")]),
            rule(7, "r7", vec![invoke("r8")]),
            rule(8, "r8", vec![]),
        ];

        assign_stack_guards(&mut funcs, &[]);

        assert_eq!(
            guards(&funcs),
            vec![false, true, false, false, false, true, false, false, false]
        );
    }

    #[test]
    fn diamond_dag_uses_longest_branch() {
        let mut funcs = vec![
            rule(0, "top", vec![invoke("short"), invoke("b1")]),
            rule(1, "short", vec![invoke("leaf")]),
            rule(2, "b1", vec![invoke("b2")]),
            rule(3, "b2", vec![invoke("leaf")]),
            rule(4, "leaf", vec![]),
        ];

        assign_stack_guards(&mut funcs, &[]);

        assert_eq!(guards(&funcs), vec![true, false, false, false, false]);
    }

    #[test]
    fn self_loop_guarded_while_empty_synthetic_action_is_unguarded() {
        let mut funcs = vec![
            rule(0, "direct", vec![invoke("direct")]),
            rule(
                1,
                "lowered",
                vec![SrcOpModel::Action { chunks: Vec::new() }],
            ),
        ];

        assign_stack_guards(&mut funcs, &[]);

        assert_eq!(guards(&funcs), vec![true, false]);
    }

    #[test]
    fn mutual_recursion_hub_and_spoke_guards_hub_only() {
        let mut funcs = vec![
            rule(
                0,
                "expr",
                vec![invoke("paren"), invoke("call"), invoke("block")],
            ),
            rule(1, "paren", vec![invoke("expr"), invoke("leaf")]),
            rule(2, "call", vec![invoke("expr")]),
            rule(3, "block", vec![invoke("expr")]),
            rule(4, "leaf", vec![]),
        ];

        assign_stack_guards(&mut funcs, &[]);

        assert_eq!(guards(&funcs), vec![true, false, false, false, false]);
    }

    #[test]
    fn cycles_place_guards_within_stride_bound() {
        let mut cycle5 = vec![
            rule(0, "c0", vec![invoke("c1")]),
            rule(1, "c1", vec![invoke("c2")]),
            rule(2, "c2", vec![invoke("c3")]),
            rule(3, "c3", vec![invoke("c4")]),
            rule(4, "c4", vec![invoke("c0")]),
        ];
        assign_stack_guards(&mut cycle5, &[]);
        assert_eq!(guards(&cycle5), vec![true, true, false, false, false]);

        let mut cycle4 = vec![
            rule(0, "c0", vec![invoke("c1")]),
            rule(1, "c1", vec![invoke("c2")]),
            rule(2, "c2", vec![invoke("c3")]),
            rule(3, "c3", vec![invoke("c0")]),
        ];
        assign_stack_guards(&mut cycle4, &[]);
        assert_eq!(guards(&cycle4), vec![true, false, false, false]);
    }

    #[test]
    fn force_guard_covers_all_opaque_user_code_sources() {
        let mut with_init = rule(0, "with_init", vec![]);
        with_init.named_actions.init = Some(vec![text_chunk("foo();")]);

        let mut with_after = rule(1, "with_after", vec![]);
        with_after.named_actions.after = Some(vec![text_chunk("bar();")]);

        let mut with_finally = rule(2, "with_finally", vec![]);
        with_finally.finally_action = Some("cleanup();".to_owned());

        let mut with_exception = rule(3, "with_exception", vec![]);
        with_exception.exceptions = vec!["Err(e) => {}".to_owned()];

        let with_sempred_func = rule(4, "with_sempred_func", vec![]);
        let with_action = rule(
            5,
            "with_action",
            vec![SrcOpModel::Action {
                chunks: vec![text_chunk("side_effect();")],
            }],
        );
        let with_sempred_op = rule(
            6,
            "with_sempred_op",
            vec![SrcOpModel::SemPred {
                state_number: 0,
                chunks: vec![text_chunk("true")],
                predicate: "\"true\"".to_owned(),
                fail_chunks: None,
                msg: None,
            }],
        );
        let with_arg_expr = rule(
            7,
            "with_arg_expr",
            vec![SrcOpModel::InvokeRule {
                name: "callee".to_owned(),
                escaped_name: "callee".to_owned(),
                state_number: 0,
                ctx_name: "CalleeContext".to_owned(),
                precedence: None,
                labels: Vec::new(),
                arg_exprs_chunks: vec![text_chunk("compute()")],
            }],
        );
        let callee = rule(8, "callee", vec![]);
        let caller_of_forced = rule(9, "caller_of_forced", vec![invoke("with_init")]);

        let mut funcs = vec![
            with_init,
            with_after,
            with_finally,
            with_exception,
            with_sempred_func,
            with_action,
            with_sempred_op,
            with_arg_expr,
            callee,
            caller_of_forced,
        ];
        let sempred_funcs = vec![RuleActionFunctionModel {
            name: "with_sempred_func".to_owned(),
            escaped_name: "with_sempred_func".to_owned(),
            ctx_type: "WithSempredFuncContext".to_owned(),
            rule_index: 4,
            is_lexer: false,
            actions: vec![IndexedActionModel {
                index: 0,
                chunks: vec![text_chunk("check_pred()")],
            }],
        }];

        assign_stack_guards(&mut funcs, &sempred_funcs);

        assert_eq!(
            guards(&funcs),
            vec![true, true, true, true, true, true, true, true, false, false]
        );
    }

    #[test]
    fn descent_alt_block_records_shared_rule_edge() {
        let caller = rule(
            0,
            "caller",
            vec![SrcOpModel::DescentAltBlock {
                choice: dummy_choice(),
                preamble: Vec::new(),
                alts: Vec::new(),
                groups: vec![DescentGroupModel {
                    virtual_alt: 100,
                    call_sites: vec![1, 2],
                    prefix_len: 0,
                    rule_name: "r1".to_owned(),
                    invoke: "r1()".to_owned(),
                    tails: Vec::new(),
                    default_alt: 1,
                    static_fallback: None,
                }],
            }],
        );
        let mut funcs = vec![
            caller,
            rule(1, "r1", vec![invoke("r2")]),
            rule(2, "r2", vec![invoke("r3")]),
            rule(3, "r3", vec![]),
        ];

        assign_stack_guards(&mut funcs, &[]);

        assert_eq!(guards(&funcs), vec![true, false, false, false]);
    }

    #[test]
    fn scc_with_multiple_sub_cycles_breaks_all_cycles() {
        let mut funcs = vec![
            rule(0, "a0", vec![invoke("a1"), invoke("hub")]),
            rule(1, "a1", vec![invoke("a0")]),
            rule(2, "hub", vec![invoke("b0")]),
            rule(3, "b0", vec![invoke("b1")]),
            rule(4, "b1", vec![invoke("b0"), invoke("a1")]),
        ];

        assign_stack_guards(&mut funcs, &[]);

        assert!(funcs[0].stack_guard || funcs[1].stack_guard);
        assert!(funcs[3].stack_guard || funcs[4].stack_guard);
    }

    #[test]
    fn empty_parser_is_handled() {
        let mut funcs = Vec::new();
        assign_stack_guards(&mut funcs, &[]);
        assert!(funcs.is_empty());
    }

    #[test]
    fn scc_calling_depth_three_dag_guards_non_fvs_member() {
        let mut funcs = vec![
            rule(0, "c0", vec![invoke("c1")]),
            rule(1, "c1", vec![invoke("c0"), invoke("d1")]),
            rule(2, "d1", vec![invoke("d2")]),
            rule(3, "d2", vec![invoke("d3")]),
            rule(4, "d3", vec![]),
        ];

        assign_stack_guards(&mut funcs, &[]);

        assert_eq!(guards(&funcs), vec![true, true, false, false, false]);
    }

    #[test]
    fn hoisted_sempred_forces_guard_on_adaptive_predict_decisions() {
        let mut defer_choice = dummy_choice();
        defer_choice.table_can_defer = true;

        let make_funcs = || {
            vec![
                rule(0, "pred_owner", vec![]),
                rule(
                    1,
                    "adaptive_alt",
                    vec![SrcOpModel::AltBlock {
                        choice: dummy_choice(),
                        preamble: Vec::new(),
                        alts: Vec::new(),
                    }],
                ),
                rule(
                    2,
                    "dfa_defer",
                    vec![SrcOpModel::DFAAltBlock {
                        choice: defer_choice.clone(),
                        preamble: Vec::new(),
                        alts: Vec::new(),
                    }],
                ),
                rule(
                    3,
                    "dfa_no_defer",
                    vec![SrcOpModel::DFAAltBlock {
                        choice: dummy_choice(),
                        preamble: Vec::new(),
                        alts: Vec::new(),
                    }],
                ),
                rule(
                    4,
                    "descent_adaptive_fallback",
                    vec![SrcOpModel::DescentAltBlock {
                        choice: dummy_choice(),
                        preamble: Vec::new(),
                        alts: Vec::new(),
                        groups: vec![DescentGroupModel {
                            virtual_alt: 100,
                            call_sites: vec![1],
                            prefix_len: 0,
                            rule_name: "leaf".to_owned(),
                            invoke: "leaf()".to_owned(),
                            tails: Vec::new(),
                            default_alt: 1,
                            static_fallback: None,
                        }],
                    }],
                ),
                rule(
                    5,
                    "descent_static_only",
                    vec![SrcOpModel::DescentAltBlock {
                        choice: dummy_choice(),
                        preamble: Vec::new(),
                        alts: Vec::new(),
                        groups: vec![DescentGroupModel {
                            virtual_alt: 100,
                            call_sites: vec![1],
                            prefix_len: 0,
                            rule_name: "leaf".to_owned(),
                            invoke: "leaf()".to_owned(),
                            tails: Vec::new(),
                            default_alt: 1,
                            static_fallback: Some(1),
                        }],
                    }],
                ),
                rule(6, "leaf", vec![]),
            ]
        };

        let mut without_sempreds = make_funcs();
        assign_stack_guards(&mut without_sempreds, &[]);
        assert_eq!(
            guards(&without_sempreds),
            vec![false, false, false, false, false, false, false]
        );

        let sempred_funcs = vec![RuleActionFunctionModel {
            name: "pred_owner".to_owned(),
            escaped_name: "pred_owner".to_owned(),
            ctx_type: "PredOwnerContext".to_owned(),
            rule_index: 0,
            is_lexer: false,
            actions: vec![IndexedActionModel {
                index: 0,
                chunks: vec![text_chunk("check_pred()")],
            }],
        }];
        let mut with_sempreds = make_funcs();
        assign_stack_guards(&mut with_sempreds, &sempred_funcs);
        assert_eq!(
            guards(&with_sempreds),
            vec![true, true, true, false, true, false, false]
        );

        let precpred_only_funcs = vec![RuleActionFunctionModel {
            name: "pred_owner".to_owned(),
            escaped_name: "pred_owner".to_owned(),
            ctx_type: "PredOwnerContext".to_owned(),
            rule_index: 0,
            is_lexer: false,
            actions: vec![IndexedActionModel {
                index: 0,
                chunks: vec![text_chunk("recog.precpred(None, 3)")],
            }],
        }];
        let mut with_precpred_only = make_funcs();
        with_precpred_only[0].code.push(SrcOpModel::SemPred {
            state_number: 0,
            chunks: vec![text_chunk("recog.precpred(None, 3)")],
            predicate: "\"recog.precpred(None, 3)\"".to_owned(),
            fail_chunks: None,
            msg: None,
        });
        assign_stack_guards(&mut with_precpred_only, &precpred_only_funcs);
        assert_eq!(
            guards(&with_precpred_only),
            vec![false, false, false, false, false, false, false]
        );
    }
}
