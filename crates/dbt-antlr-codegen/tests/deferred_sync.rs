#![cfg(feature = "generator")]
// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Bo Lin
//! Integration tests for the deferred error sync of generated parsers: a
//! block syncs only on a cold path, and only where its subrule cannot end the
//! rule. The runtime-testsuite cases `DeferredSync/*` check the recovery
//! itself in all parser modes.

mod common;

use common::grammars_dir;
use dbt_antlr_codegen::OptimizationOptions;
use dbt_antlr_codegen::emission::{EmitOptions, emit_files_with_options};

#[derive(Clone, Copy, Debug)]
enum Mode {
    Adaptive,
    StaticParserDfa,
    StaticDfaOnly,
}

const MODES: [Mode; 3] = [Mode::Adaptive, Mode::StaticParserDfa, Mode::StaticDfaOnly];

fn emit_parser(grammar_file: &str, parser_file: &str, mode: Mode) -> String {
    let mut optimization = OptimizationOptions::new();
    match mode {
        Mode::Adaptive => {}
        Mode::StaticParserDfa => {
            optimization.static_parser_dfa(true);
        }
        Mode::StaticDfaOnly => {
            optimization.static_dfa_only(true);
        }
    }
    let output = emit_files_with_options(
        &grammars_dir().join(grammar_file),
        &[grammars_dir()],
        &EmitOptions::default(),
        &optimization,
    )
    .unwrap_or_else(|error| panic!("{grammar_file} ({mode:?}): {error:?}"));
    output
        .files
        .into_iter()
        .find(|file| file.name == parser_file)
        .unwrap_or_else(|| panic!("{parser_file} emitted"))
        .content
}

/// Asserts that every sync of a generated parser is on a cold path: in an
/// `if` or `while` condition after failed `_la` tests, or in the default arm
/// of an LL(1) match.
fn assert_sync_calls_are_cold(src: &str, what: &str) {
    let lines = src.lines().collect::<Vec<_>>();
    for (index, line) in lines.iter().enumerate() {
        let trimmed = line.trim_start();
        let previous = index.checked_sub(1).map_or("", |i| lines[i].trim());
        if line.contains("err_handler.sync(") {
            let in_condition = (trimmed.starts_with("if !(") || trimmed.starts_with("while !("))
                && line.contains(") && recog.err_handler.sync(");
            assert!(
                in_condition,
                "{what}: eager sync at line {}: {line}",
                index + 1
            );
        }
        if line.contains(".sync_or_no_alt(") {
            assert_eq!(
                previous,
                "_ => {",
                "{what}: sync_or_no_alt outside a default arm at line {}",
                index + 1
            );
        }
    }
}

/// The function of rule `name`, up to the next rule.
fn rule_body<'s>(src: &'s str, name: &str) -> &'s str {
    let start = src
        .find(&format!("fn _{name}("))
        .or_else(|| src.find(&format!("fn {name}_rec(")))
        .unwrap_or_else(|| panic!("no function for rule {name}"));
    let rest = &src[start..];
    let end = rest.find("\n//-------------------").unwrap_or(rest.len());
    &rest[..end]
}

#[test]
fn generated_parsers_sync_only_on_cold_paths() {
    for (grammar, parser_file) in [
        ("CSV.g4", "csvparser.rs"),
        ("parser/DeferredSync.g4", "deferredsyncparser.rs"),
        ("parser/GuardExpr.g4", "guardexprparser.rs"),
        ("parser/InlineAlias.g4", "inlinealiasparser.rs"),
        ("parser/ParenExpr.g4", "parenexprparser.rs"),
    ] {
        for mode in MODES {
            let src = emit_parser(grammar, parser_file, mode);
            assert_sync_calls_are_cold(&src, &format!("{grammar} ({mode:?})"));
        }
    }
}

#[test]
fn deferred_sync_skips_blocks_that_can_end_the_rule() {
    for mode in MODES {
        let src = emit_parser("parser/DeferredSync.g4", "deferredsyncparser.rs", mode);
        let count = |rule: &str, pattern: &str| rule_body(&src, rule).matches(pattern).count();
        let what = format!("DeferredSync.g4 ({mode:?})");

        // A rule-trailing loop never syncs: the eager sync has no effect
        // where the subrule can end the rule.
        assert!(!rule_body(&src, "trailStar").contains("sync"), "{what}");
        // A rule-trailing `(...)+` block syncs only at its block start.
        assert_eq!(count("trailPlus", "err_handler.sync("), 1, "{what}");

        // A bounded LL(1) loop syncs at the loop entry and the loop back.
        assert_eq!(count("ll1Star", "err_handler.sync("), 2, "{what}");
        assert_eq!(count("ll1Plus", "err_handler.sync("), 2, "{what}");
        // The choice at the block start of `('a' ID | 'b' ID)+` syncs for
        // the block, so the loop adds only the sync at its loop back.
        assert_eq!(count("altPlus", "err_handler.sync("), 1, "{what}");
        assert_eq!(count("altPlus", "sync_or_no_alt("), 1, "{what}");
        assert_eq!(count("altPlus", "input.la(1)"), 3, "{what}");

        assert_eq!(count("ll1Alt", "sync_or_no_alt("), 1, "{what}");
        assert_eq!(count("ll1Opt", "err_handler.sync("), 1, "{what}");
        assert_eq!(count("ll1OptSingle", "err_handler.sync("), 1, "{what}");

        let predict_sync = match mode {
            Mode::Adaptive => "adaptive_predict_sync(",
            Mode::StaticParserDfa | Mode::StaticDfaOnly => "dfa_predict_sync(",
        };
        assert_eq!(count("dfaStar", predict_sync), 2, "{what}");
        assert_eq!(count("dfaPlus", predict_sync), 1, "{what}");
        assert_eq!(count("dfaPlus", "err_handler.sync("), 1, "{what}");
        assert_eq!(count("dfaAlt", predict_sync), 1, "{what}");
        assert_eq!(count("dfaOpt", predict_sync), 1, "{what}");

        // The precedence loop of a left-recursive rule ends the rule, so only
        // its primary block syncs.
        assert!(!rule_body(&src, "expr").contains("predict_sync("), "{what}");
        assert_eq!(count("expr", "sync_or_no_alt("), 1, "{what}");
    }
}

/// A follow set over more than two bit windows uses the bit table test.
#[test]
fn large_follow_sets_use_a_bit_table() {
    let tokens = (0..70).map(|index| format!("T{index}")).collect::<Vec<_>>();
    let grammar = format!(
        "grammar LargeFollow;\ns : 'x'* ({}) ;\n{}\n",
        tokens.join(" | "),
        tokens
            .iter()
            .map(|token| format!("{token} : '{}' ;", token.to_lowercase()))
            .collect::<Vec<_>>()
            .join("\n")
    );
    let dir = std::env::temp_dir().join(format!("dbt-deferred-sync-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("temp dir");
    let path = dir.join("LargeFollow.g4");
    std::fs::write(&path, grammar).expect("grammar written");
    let output = emit_files_with_options(
        &path,
        std::slice::from_ref(&dir),
        &EmitOptions::default(),
        &OptimizationOptions::new(),
    )
    .expect("emission succeeds");
    std::fs::remove_dir_all(&dir).expect("temp dir removed");
    let src = &output
        .files
        .iter()
        .find(|file| file.name == "largefollowparser.rs")
        .expect("largefollowparser.rs emitted")
        .content;
    // 'x' is token type 1, and T0..T69 are 2..71: bits 3..72 of the table.
    assert!(
        src.contains("token_set_contains(&[0xfffffffffffffff8, 0x1ff], _la)"),
        "{src}"
    );
    assert_sync_calls_are_cold(src, "LargeFollow.g4");
}
