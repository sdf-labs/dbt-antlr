// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Bo Lin
//! Static parser tables against the adaptive parser where the static analysis
//! must know who consumes the tokens after a decision rule returns.
//!
//! `LoopSibling.g4` continues after the exit of an operator loop with tokens
//! that the loop does not own: a new invocation of the rule reads the next
//! `'-'`, or an enclosing alternative still owes it. The tables of the loop
//! must leave the iterate/exit conflict to adaptive prediction. `LoopSubst.g4`
//! is the conflict that the tables do decide: an operator after a lambda body,
//! which an enclosing invocation of the loop can also consume.
//!
//! `PostfixSibling.g4` does the same after a skipped optional postfix: a new
//! invocation of the decision rule reads the tokens that the postfix would
//! take, so the take must defer on the stacks where that invocation follows.

#[rustfmt::skip]
mod gen {
    // Generated parsers/lexers: lint with the codegen template, not here.
    #![allow(clippy::all, warnings)]
    pub mod loopsiblinglexer;
    pub mod loopsiblingparser;
    pub mod loopsiblingparser_static;
    pub mod postfixsiblinglexer;
    pub mod postfixsiblingparser;
    pub mod postfixsiblingparser_static;
}

mod common;

use dbt_antlr_runtime::common_token_stream::CommonTokenStream;
use dbt_antlr_runtime::recognizer::Recognizer;
use dbt_antlr_runtime::token_factory::CommonTokenFactory;
use dbt_antlr_runtime::trees::string_tree;
use dbt_antlr_runtime::Parser;
use dbt_antlr_runtime::{Arena, InputStream};

use common::CollectingErrorListener;

/// The tree and the syntax errors of one parse.
#[derive(Debug, PartialEq)]
struct Outcome {
    tree: Result<String, String>,
    errors: Vec<String>,
}

impl Outcome {
    fn is_valid(&self) -> bool {
        self.tree.is_ok() && self.errors.is_empty()
    }
}

macro_rules! parse_fn {
    ($name:ident, $lexer:ty, $parser:ty, $rule:ident) => {
        fn $name(input: &str) -> Outcome {
            Arena::with(|arena| {
                let lexer = <$lexer>::new(arena, InputStream::new(input));
                let mut parser = <$parser>::new(arena, CommonTokenStream::new(lexer));
                let listener = CollectingErrorListener::default();
                let messages = listener.messages.clone();
                parser.remove_error_listeners();
                parser.add_error_listener(Box::new(listener));
                let tree = parser
                    .$rule()
                    .map(|tree| string_tree(tree, parser.get_rule_names()))
                    .map_err(|error| format!("{error:?}"));
                let errors = messages.borrow().clone();
                Outcome { tree, errors }
            })
        }
    };
}

parse_fn!(
    sibling_adaptive,
    gen::loopsiblinglexer::LoopSiblingLexer<'_, '_, _, CommonTokenFactory>,
    gen::loopsiblingparser::LoopSiblingParser<'_, '_, _, _>,
    start
);
parse_fn!(
    sibling_static,
    gen::loopsiblinglexer::LoopSiblingLexer<'_, '_, _, CommonTokenFactory>,
    gen::loopsiblingparser_static::LoopSiblingParser<'_, '_, _, _>,
    start
);

parse_fn!(
    postfix_adaptive,
    gen::postfixsiblinglexer::PostfixSiblingLexer<'_, '_, _, CommonTokenFactory>,
    gen::postfixsiblingparser::PostfixSiblingParser<'_, '_, _, _>,
    start
);
parse_fn!(
    postfix_static,
    gen::postfixsiblinglexer::PostfixSiblingLexer<'_, '_, _, CommonTokenFactory>,
    gen::postfixsiblingparser_static::PostfixSiblingParser<'_, '_, _, _>,
    start
);

/// Every sentence of `tokens` with `1..=max_len` tokens.
fn sentences(tokens: &[&str], max_len: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut current: Vec<Vec<&str>> = vec![Vec::new()];
    for _ in 0..max_len {
        let mut next = Vec::new();
        for prefix in &current {
            for token in tokens {
                let mut sentence = prefix.clone();
                sentence.push(token);
                out.push(sentence.join(" "));
                next.push(sentence);
            }
        }
        current = next;
    }
    out
}

/// Every short sentence over the tokens of `LoopSibling.g4`: the static parser
/// accepts exactly the sentences that the adaptive parser accepts, with the
/// same trees.
#[test]
fn short_sentences_parse_like_the_adaptive_parser() {
    let tokens = [";", "-", "!", "with", "pair", "a"];
    let mut valid = 0;
    for input in sentences(&tokens, 6) {
        let adaptive = sibling_adaptive(&input);
        let parsed = sibling_static(&input);
        assert_eq!(parsed.is_valid(), adaptive.is_valid(), "{input:?}");
        if adaptive.is_valid() {
            valid += 1;
            assert_eq!(parsed, adaptive, "{input:?}");
        }
    }
    assert!(valid > 0, "the enumeration reaches the valid sentences");

    let mut valid = 0;
    let bodies = sentences(&["-", "?", "a"], 7)
        .into_iter()
        .map(|body| format!("if {body}"))
        .chain(
            sentences(&["-", "?", "!", "a"], 7)
                .into_iter()
                .map(|body| format!("opt {body}")),
        )
        .chain(
            sentences(&["+", "*", ":", "a"], 7)
                .into_iter()
                .map(|body| format!("prec {body}")),
        );
    for input in bodies {
        let adaptive = sibling_adaptive(&input);
        let parsed = sibling_static(&input);
        assert_eq!(parsed.is_valid(), adaptive.is_valid(), "{input:?}");
        if adaptive.is_valid() {
            valid += 1;
            assert_eq!(parsed, adaptive, "{input:?}");
        }
    }
    assert!(valid > 0, "the enumeration reaches the valid sentences");
}

/// Every short sentence over the tokens of `r`, and every `with`, `cont` and
/// `mid` sentence over the tokens of `q`, `c` and `m`: the static parser
/// accepts exactly the sentences that the adaptive parser accepts, with the
/// same trees.
#[test]
fn short_postfix_sentences_parse_like_the_adaptive_parser() {
    let mut inputs = sentences(&[";", "(", ")", "A", "-", "B"], 5);
    for (keyword, tokens, len) in [
        ("with", &["[", "]", "X", "A", "-", "B"][..], 5),
        ("cont", &["A", "-", "B", "C", "!"][..], 6),
        ("mid", &["A", "-", "B", "!"][..], 7),
    ] {
        inputs.extend(
            sentences(tokens, len)
                .into_iter()
                .map(|body| format!("{keyword} {body}")),
        );
    }
    let mut valid = 0;
    for input in inputs {
        let adaptive = postfix_adaptive(&input);
        let parsed = postfix_static(&input);
        assert_eq!(parsed.is_valid(), adaptive.is_valid(), "{input:?}");
        if adaptive.is_valid() {
            valid += 1;
            assert_eq!(parsed, adaptive, "{input:?}");
        }
    }
    assert!(valid > 0, "the enumeration reaches the valid sentences");
}
