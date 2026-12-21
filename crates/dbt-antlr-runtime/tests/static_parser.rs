// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Bo Lin
//! Integration tests for `--static-parser-dfa`: the `FuzzExpr.g4`
//! static-vs-adaptive differential, the `SDFA` table image reload, and the
//! frontier continuation reuse.

#[rustfmt::skip]
mod gen {
    // Generated parsers/lexers: lint with the codegen template, not here.
    #![allow(clippy::all, warnings)]
    pub mod fuzzexprlexer;
    pub mod fuzzexprparser;
    pub mod fuzzexprparser_static;
}

mod common;

use dbt_antlr_runtime::atn::atn_simulator::IATNSimulator;
use dbt_antlr_runtime::common_token_stream::CommonTokenStream;
use dbt_antlr_runtime::dfa::static_parser_dfa::StaticParserTables;
use dbt_antlr_runtime::int_stream::IntStream;
use dbt_antlr_runtime::recognizer::Recognizer;
use dbt_antlr_runtime::token_factory::CommonTokenFactory;
use dbt_antlr_runtime::trees::string_tree;
use dbt_antlr_runtime::Parser;
use dbt_antlr_runtime::{Arena, InputStream};

use common::CollectingErrorListener;

fn parse_fuzz_static(input: &str) -> Result<String, String> {
    Arena::with(|arena| {
        let lexer = gen::fuzzexprlexer::FuzzExprLexer::<_, CommonTokenFactory>::new(
            arena,
            InputStream::new(input),
        );
        let tokens = CommonTokenStream::new(lexer);
        let mut parser = gen::fuzzexprparser_static::FuzzExprParser::new(arena, tokens);
        let listener = CollectingErrorListener::default();
        let messages = listener.messages.clone();
        parser.remove_error_listeners();
        parser.add_error_listener(Box::new(listener));
        let tree = parser
            .s()
            .map(|ctx| string_tree(ctx, parser.get_rule_names()))
            .map_err(|e| format!("{e:?}"))?;
        let errors = messages.borrow().clone();
        if !errors.is_empty() {
            return Err(errors.join("; "));
        }
        Ok(tree)
    })
}

fn parse_fuzz_adaptive(input: &str) -> Result<String, String> {
    Arena::with(|arena| {
        let lexer = gen::fuzzexprlexer::FuzzExprLexer::<_, CommonTokenFactory>::new(
            arena,
            InputStream::new(input),
        );
        let tokens = CommonTokenStream::new(lexer);
        let mut parser = gen::fuzzexprparser::FuzzExprParser::new(arena, tokens);
        let listener = CollectingErrorListener::default();
        let messages = listener.messages.clone();
        parser.remove_error_listeners();
        parser.add_error_listener(Box::new(listener));
        let tree = parser
            .s()
            .map(|ctx| string_tree(ctx, parser.get_rule_names()))
            .map_err(|e| format!("{e:?}"))?;
        let errors = messages.borrow().clone();
        if !errors.is_empty() {
            return Err(errors.join("; "));
        }
        Ok(tree)
    })
}

fn assert_fuzz_equivalent(input: &str) {
    let static_result = parse_fuzz_static(input);
    let adaptive_result = parse_fuzz_adaptive(input);
    match (&static_result, &adaptive_result) {
        (Ok(static_tree), Ok(adaptive_tree)) => {
            assert_eq!(static_tree, adaptive_tree, "tree divergence on {input:?}");
        }
        (Err(_), Err(_)) => {}
        _ => panic!(
            "outcome divergence on {input:?}:\n  static:   {static_result:?}\n  adaptive: {adaptive_result:?}"
        ),
    }
}

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

fn gen_expr(rng: &mut Rng, depth: usize, out: &mut String) {
    if depth == 0 || rng.below(4) == 0 {
        match rng.below(6) {
            0 => out.push('x'),
            1 => out.push('1'),
            2 => out.push_str("as"),
            3 => out.push_str("a.b"),
            4 => {
                out.push_str("f(");
                gen_expr(rng, depth.saturating_sub(1), out);
                out.push(')');
            }
            _ => {
                out.push('(');
                gen_expr(rng, depth.saturating_sub(1), out);
                out.push(')');
            }
        }
        return;
    }
    match rng.below(7) {
        0 => {
            out.push_str("- ");
            gen_expr(rng, depth - 1, out);
        }
        1 => {
            gen_expr(rng, depth - 1, out);
            out.push('[');
            gen_expr(rng, depth - 1, out);
            out.push(']');
        }
        op => {
            gen_expr(rng, depth - 1, out);
            out.push_str([" ^ ", " * ", " / ", " + ", " - "][op - 2]);
            gen_expr(rng, depth - 1, out);
        }
    }
}

/// One `s` input: mostly items, sometimes a `let`, `pick`, or `alias`
/// statement.
fn gen_input(rng: &mut Rng) -> String {
    let mut out = String::new();
    match rng.below(10) {
        0 | 1 => {}
        2 => {
            out.push_str("pick ");
            let depth = 1 + rng.below(4);
            gen_expr(rng, depth, &mut out);
            if rng.below(2) == 0 {
                out.push_str(" as y");
            }
            return out;
        }
        3 => {
            out.push_str("alias ");
            let depth = 1 + rng.below(4);
            gen_expr(rng, depth, &mut out);
            if rng.below(2) == 0 {
                out.push_str(" as y");
            }
            out.push_str(" as z");
            return out;
        }
        _ => return gen_item_input(rng),
    }
    out.push_str("let ");
    let depth = 1 + rng.below(4);
    gen_expr(rng, depth, &mut out);
    if rng.below(2) == 0 {
        out.push_str(" = ");
        let depth = 1 + rng.below(3);
        gen_expr(rng, depth, &mut out);
    }
    out
}

/// One `s` input of the form `item, item, ... ;`.
fn gen_item_input(rng: &mut Rng) -> String {
    let mut out = String::new();
    let items = 1 + rng.below(3);
    for item in 0..items {
        if item > 0 {
            out.push_str(", ");
        }
        let depth = 1 + rng.below(4);
        gen_expr(rng, depth, &mut out);
        match rng.below(3) {
            0 => out.push_str(" as y"),
            1 => out.push_str(" as as"),
            _ => {}
        }
    }
    if rng.below(2) == 0 {
        out.push(';');
    }
    out
}

#[test]
fn fuzz_valid_expressions() {
    let mut rng = Rng(0x5EED_0001);
    for _ in 0..400 {
        let input = gen_input(&mut rng);
        assert!(
            parse_fuzz_adaptive(&input).is_ok(),
            "valid input had syntax error: {input:?}"
        );
        assert_fuzz_equivalent(&input);
    }
}

#[test]
fn fuzz_token_soup() {
    const TOKENS: &[&str] = &[
        "x", "1", "as", "+", "-", "*", "/", "^", "(", ")", "[", "]", ",", ";", ".", "f", "let", "=",
    ];
    let mut rng = Rng(0x5EED_0002);
    for _ in 0..400 {
        let len = rng.below(12);
        let mut input = String::new();
        for i in 0..len {
            if i > 0 {
                input.push(' ');
            }
            input.push_str(TOKENS[rng.below(TOKENS.len())]);
        }
        assert_fuzz_equivalent(&input);
    }
}

#[test]
fn fuzz_escape_corners() {
    for input in [
        "as",
        "as as as",
        "as.as as as",
        "a as as, as as a;",
        "x + as as y",
        "f(as) as as",
        "a[as] as x",
        "- as as as",
    ] {
        assert_fuzz_equivalent(input);
    }
}

#[test]
fn sdfa_image_reloads_in_place() {
    Arena::with(|arena| {
        let manager = gen::fuzzexprparser_static::parser_simulator_manager();
        let simulator = manager.get_simulator(arena);
        let tables = simulator
            .static_parser_tables()
            .expect("the parser has static tables");
        assert!(!tables.is_empty());

        let words: &'static [u32] = Box::leak(tables.words().to_vec().into_boxed_slice());
        // SAFETY: the words are the image of a generated parser.
        let reloaded = unsafe { StaticParserTables::from_image(words) }.expect("the image reloads");
        assert_eq!(reloaded.words(), tables.words());
        assert_eq!(reloaded.tables().len(), tables.tables().len());
        for (reloaded, table) in reloaded.tables().iter().zip(tables.tables()) {
            assert_eq!(reloaded.words(), table.words());
            for state in 0..table.num_states() as i32 {
                assert_eq!(reloaded.accept(state), table.accept(state));
            }
        }
    });
}

/// The `FuzzExpr.g4` decision of `binding : target '=' e | e`.
const BINDING: i32 = 5;

/// Walks a decision's static table over the tokens of `input` and returns the
/// escape state the walk leaves at, mirroring `BaseParser::dfa_predict`.
fn frontier_escape_state(
    table: &dbt_antlr_runtime::dfa::static_parser_dfa::StaticParserTable,
    input: &str,
) -> Option<i32> {
    let tokens = Arena::with(|arena| {
        let lexer = gen::fuzzexprlexer::FuzzExprLexer::<_, CommonTokenFactory>::new(
            arena,
            InputStream::new(input),
        );
        let mut tokens = CommonTokenStream::new(lexer);
        let mut types = Vec::new();
        loop {
            let token_type = tokens.la(1);
            types.push(token_type);
            if token_type == dbt_antlr_runtime::int_stream::EOF {
                break;
            }
            tokens.consume();
        }
        types
    });
    let mut state = 0_i32;
    for token in tokens {
        match table.accept(state) {
            accept if accept > 0 => return None,
            accept if accept < 0 => return Some(state),
            _ => {}
        }
        state = table.edge(state, token)?;
    }
    Some(state)
}

#[test]
fn frontier_escape_resumes_from_the_continuation() {
    Arena::with(|arena| {
        let manager = gen::fuzzexprparser_static::parser_simulator_manager();
        let simulator = manager.get_simulator(arena);
        let tables = simulator
            .static_parser_tables()
            .expect("the parser has static tables");

        // `binding : target '=' e | e` is the hybrid decision: its table stops
        // at the depth-4 frontier and carries the frontier config sets.
        let binding = tables
            .table(BINDING, 0)
            .expect("binding has a hybrid table");
        let escape_state =
            frontier_escape_state(binding, "a + b.c = y").expect("the walk leaves the table");
        let (slot, _) = binding
            .continuation(escape_state)
            .expect("the frontier escape carries a continuation");
        let input = "let a + b.c = y";

        let tree = {
            let lexer = gen::fuzzexprlexer::FuzzExprLexer::<_, CommonTokenFactory>::new(
                arena,
                InputStream::new(input),
            );
            let tokens = CommonTokenStream::new(lexer);
            let mut parser = gen::fuzzexprparser_static::FuzzExprParser::new(arena, tokens);
            parser
                .s()
                .map(|ctx| string_tree(ctx, parser.get_rule_names()))
                .expect("parse succeeds")
        };
        assert_eq!(tree, parse_fuzz_adaptive(input).unwrap());

        // The escape was resumed from the continuation: the frontier config
        // set is materialized in the dynamic DFA, keyed by its slot.
        let decision = simulator
            .decision_to_dfa(BINDING as usize)
            .expect("the binding decision exists");
        let state = decision
            .get_continuation_state(slot)
            .expect("the escape materialized its continuation state");
        assert!(
            state.state_number() >= 0,
            "the continuation state is a dynamic DFA state"
        );
    });
}

#[test]
fn continuation_state_is_reused_across_parses() {
    Arena::with(|arena| {
        let manager = gen::fuzzexprparser_static::parser_simulator_manager();
        let simulator = manager.get_simulator(arena);
        let tables = simulator
            .static_parser_tables()
            .expect("the parser has static tables");
        let binding = tables
            .table(BINDING, 0)
            .expect("binding has a hybrid table");
        let escape_state =
            frontier_escape_state(binding, "a + b.c = y").expect("the walk leaves the table");
        let (slot, _) = binding
            .continuation(escape_state)
            .expect("the frontier escape carries a continuation");
        let input = "let a + b.c = y";

        let mut numbers = Vec::new();
        for _ in 0..3 {
            let lexer = gen::fuzzexprlexer::FuzzExprLexer::<_, CommonTokenFactory>::new(
                arena,
                InputStream::new(input),
            );
            let tokens = CommonTokenStream::new(lexer);
            let mut parser = gen::fuzzexprparser_static::FuzzExprParser::new(arena, tokens);
            parser.s().expect("parse succeeds");

            let decision = simulator
                .decision_to_dfa(BINDING as usize)
                .expect("the binding decision exists");
            numbers.push(
                decision
                    .get_continuation_state(slot)
                    .expect("the continuation state is cached")
                    .state_number(),
            );
        }
        numbers.dedup();
        assert_eq!(
            numbers.len(),
            1,
            "every escape of the same state must reuse one continuation state, got {numbers:?}"
        );
    });
}
