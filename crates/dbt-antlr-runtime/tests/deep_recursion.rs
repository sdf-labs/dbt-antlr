// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Bo Lin
//! The thread stack check of rule functions with arguments.
//!
//! `nest` in `DeepArgs.g4` calls itself with an `int` and a `String`
//! argument. With the `deep-recursion` feature, its thread stack check calls
//! `nest` again on a new segment of the thread stack and moves the arguments
//! to that call.

#[rustfmt::skip]
mod gen {
    // Generated parsers/lexers: lint with the codegen template, not here.
    #![allow(clippy::all, warnings)]
    pub mod deepargslexer;
    pub mod deepargsparser;
}

use dbt_antlr_runtime::common_token_stream::CommonTokenStream;
use dbt_antlr_runtime::errors::ANTLRError;
use dbt_antlr_runtime::token_factory::CommonTokenFactory;
use dbt_antlr_runtime::{Arena, InputStream};

use crate::gen::deepargslexer::DeepArgsLexer;
use crate::gen::deepargsparser::{DeepArgsParser, NestContextAttrs, StartContextAttrs};

/// Parses `depth` nested parentheses and returns the depth and the label of
/// the innermost `nest`.
fn innermost_nest(depth: usize) -> Result<(i32, String), ANTLRError> {
    let input = "(".repeat(depth) + "a+b" + &")".repeat(depth);
    Arena::with(|arena| {
        let lexer = DeepArgsLexer::<_, CommonTokenFactory>::new(arena, InputStream::new(&input));
        let mut parser = DeepArgsParser::new(arena, CommonTokenStream::new(lexer));
        let start = parser.start()?;
        let mut nest = start.nest().expect("nest");
        while let Some(inner) = nest.nest() {
            nest = inner;
        }
        assert!(nest.expr().is_some());
        Ok((*nest.get_depth(), nest.get_label().clone()))
    })
}

#[test]
fn rule_arguments_reach_the_innermost_context() {
    assert_eq!(innermost_nest(3).ok(), Some((3, String::from("top"))));
}

// Without the thread stack check, this depth overflows the 256 KiB thread
// stack.
#[cfg(feature = "deep-recursion")]
#[test]
#[serial_test::serial(nesting_limits)]
fn rule_with_arguments_grows_the_thread_stack() {
    const DEPTH: usize = 10_000;

    let innermost = std::thread::Builder::new()
        .stack_size(256 * 1024)
        .spawn(|| innermost_nest(DEPTH).map_err(|err| err.to_string()))
        .unwrap()
        .join()
        .unwrap();
    assert_eq!(innermost, Ok((DEPTH as i32, String::from("top"))));
}

// One million levels need more room than `THREAD_STACK_MAX_SEGMENTS` segments
// give, in debug and in release builds.
#[cfg(feature = "deep-recursion")]
#[test]
#[serial_test::serial(nesting_limits)]
fn rule_fails_past_the_nesting_limit() {
    use dbt_antlr_runtime::errors::NestingLimitExceededError;
    use std::error::Error as _;

    let result = std::thread::Builder::new()
        .stack_size(256 * 1024)
        .spawn(|| {
            let error = innermost_nest(1_000_000).unwrap_err();
            let limit_exceeded = error
                .source()
                .is_some_and(|err| err.is::<NestingLimitExceededError>());
            (limit_exceeded, innermost_nest(3).ok())
        })
        .unwrap()
        .join()
        .unwrap();
    assert_eq!(result, (true, Some((3, String::from("top")))));
}

#[cfg(feature = "deep-recursion")]
#[test]
#[serial_test::serial(nesting_limits)]
fn rule_respects_runtime_nesting_limits() {
    use dbt_antlr_runtime::errors::NestingLimitExceededError;
    use dbt_antlr_runtime::{get_nesting_limits, set_nesting_limits};
    use std::error::Error as _;

    struct ResetNestingLimits((usize, usize));
    impl Drop for ResetNestingLimits {
        fn drop(&mut self) {
            set_nesting_limits(self.0 .0, self.0 .1);
        }
    }

    const DEPTH: usize = 10_000;
    let saved = get_nesting_limits();
    let _guard = ResetNestingLimits(saved);

    set_nesting_limits(0, saved.1);
    let failed = std::thread::Builder::new()
        .stack_size(256 * 1024)
        .spawn(|| {
            let error = innermost_nest(DEPTH).unwrap_err();
            error
                .source()
                .is_some_and(|err| err.is::<NestingLimitExceededError>())
        })
        .unwrap()
        .join()
        .unwrap();
    assert!(failed);

    set_nesting_limits(saved.0, saved.1);
    let succeeded = std::thread::Builder::new()
        .stack_size(256 * 1024)
        .spawn(|| innermost_nest(DEPTH).map_err(|err| err.to_string()))
        .unwrap()
        .join()
        .unwrap();
    assert_eq!(succeeded, Ok((DEPTH as i32, String::from("top"))));
}
