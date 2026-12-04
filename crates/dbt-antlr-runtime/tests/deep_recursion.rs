// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Bo Lin
//! The stack guard of rule functions with arguments.
//!
//! `nest` in `DeepArgs.g4` calls itself with an `int` and a `String`
//! argument. With the `deep-recursion` feature, its stack guard calls `nest`
//! again on a new stack segment and moves the arguments to that call.

#[rustfmt::skip]
mod gen {
    // Generated parsers/lexers: lint with the codegen template, not here.
    #![allow(clippy::all, warnings)]
    pub mod deepargslexer;
    pub mod deepargsparser;
}

use dbt_antlr_runtime::common_token_stream::CommonTokenStream;
use dbt_antlr_runtime::token_factory::CommonTokenFactory;
use dbt_antlr_runtime::{Arena, InputStream};

use crate::gen::deepargslexer::DeepArgsLexer;
use crate::gen::deepargsparser::{DeepArgsParser, NestContextAttrs, StartContextAttrs};

/// Parses `depth` nested parentheses and returns the depth and the label of
/// the innermost `nest`.
fn innermost_nest(depth: usize) -> (i32, String) {
    let input = "(".repeat(depth) + "a+b" + &")".repeat(depth);
    Arena::with(|arena| {
        let lexer = DeepArgsLexer::<_, CommonTokenFactory>::new(arena, InputStream::new(&input));
        let mut parser = DeepArgsParser::new(arena, CommonTokenStream::new(lexer));
        let start = parser.start().expect("parse error");
        let mut nest = start.nest().expect("nest");
        while let Some(inner) = nest.nest() {
            nest = inner;
        }
        assert!(nest.expr().is_some());
        (*nest.get_depth(), nest.get_label().clone())
    })
}

#[test]
fn rule_arguments_reach_the_innermost_context() {
    assert_eq!(innermost_nest(3), (3, String::from("top")));
}

// Without the guard, this depth overflows the 256 KiB thread stack.
#[cfg(all(feature = "deep-recursion", not(target_family = "wasm")))]
#[test]
fn guarded_rule_with_arguments_grows_the_stack() {
    const DEPTH: usize = 10_000;

    let innermost = std::thread::Builder::new()
        .stack_size(256 * 1024)
        .spawn(|| innermost_nest(DEPTH))
        .unwrap()
        .join()
        .unwrap();
    assert_eq!(innermost, (DEPTH as i32, String::from("top")));
}
