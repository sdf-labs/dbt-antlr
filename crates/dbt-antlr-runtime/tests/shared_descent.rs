// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Bo Lin
//! Shared-descent groups: the runtime protocol (the neutral parse, the resume
//! of its subtree, and the listener muting and replay around them).
//!
//! The protocol tests drive the calls directly on the adaptive `GuardExpr.g4`
//! parser, outside of any rule: `value` plays the shared rule.

#[rustfmt::skip]
mod gen {
    // Generated parsers/lexers: lint with the codegen template, not here.
    #![allow(clippy::all, warnings)]
    pub mod guardexprlexer;
    pub mod guardexprparser;
}

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use dbt_antlr_runtime::common_token_stream::CommonTokenStream;
use dbt_antlr_runtime::errors::ANTLRError;
use dbt_antlr_runtime::int_stream::IntStream;
use dbt_antlr_runtime::recognizer::Recognizer;
use dbt_antlr_runtime::rule_context::RuleContext;
use dbt_antlr_runtime::token::Token;
use dbt_antlr_runtime::token_factory::CommonTokenFactory;
use dbt_antlr_runtime::tree::{
    ErrorNode, NodeInner, NodeKindType, ParseTreeListener, TerminalNode, TreeNode,
};
use dbt_antlr_runtime::trees::string_tree;
use dbt_antlr_runtime::Parser;
use dbt_antlr_runtime::{Arena, InputStream};

use crate::gen::guardexprlexer::GuardExprLexer;
use crate::gen::guardexprparser::{
    GuardExprParser, GuardExpr_EOF, GuardExpr_T__1, GuardExpr_T__2, GuardExpr_T__3, RULE_expr,
    RULE_value,
};

use common::CollectingErrorListener;

/// Records parse listener events as text, prefixed with its tag.
#[derive(Clone, Default)]
struct RecordingListener {
    tag: &'static str,
    events: Rc<RefCell<Vec<String>>>,
}

impl RecordingListener {
    fn record(&self, event: String) {
        self.events
            .borrow_mut()
            .push(format!("{}{event}", self.tag));
    }
}

impl<'arena, Node, Tok> ParseTreeListener<'arena, Node, Tok> for RecordingListener
where
    Node: NodeKindType<'arena, Tok>,
    Tok: Token + 'arena,
{
    fn visit_terminal(&mut self, node: &TerminalNode<'_, 'arena, Tok>) -> Result<(), ANTLRError> {
        self.record(format!("token {}", node.symbol.get_text()));
        Ok(())
    }

    fn visit_error_node(&mut self, node: &ErrorNode<'_, 'arena, Tok>) -> Result<(), ANTLRError> {
        self.record(format!("error {}", node.symbol.get_text()));
        Ok(())
    }

    fn enter_every_rule(
        &mut self,
        ctx: &TreeNode<'_, 'arena, Node, Tok>,
    ) -> Result<(), ANTLRError> {
        self.record(format!("enter {}", ctx.get_rule_index()));
        Ok(())
    }

    fn exit_every_rule(&mut self, ctx: &TreeNode<'_, 'arena, Node, Tok>) -> Result<(), ANTLRError> {
        self.record(format!("exit {}", ctx.get_rule_index()));
        Ok(())
    }
}

/// The parser of `input` with a recording parse listener and a collecting
/// error listener.
macro_rules! with_parser {
    ($input:expr, |$parser:ident, $events:ident, $errors:ident| $body:block) => {
        Arena::with(|arena| {
            let lexer =
                GuardExprLexer::<_, CommonTokenFactory>::new(arena, InputStream::new($input));
            let mut $parser = GuardExprParser::new(arena, CommonTokenStream::new(lexer));
            let listener = RecordingListener::default();
            let $events = listener.events.clone();
            $parser.add_parse_listener(Box::new(listener));
            let errors = CollectingErrorListener::default();
            let $errors = errors.messages.clone();
            $parser.remove_error_listeners();
            $parser.add_error_listener(Box::new(errors));
            $body
        })
    };
}

#[test]
fn neutral_parse_is_muted_and_resumes_its_subtree() {
    with_parser!("( a ) = b", |parser, events, errors| {
        // `( a )` is one `value`; the group has no prefix.
        let neutral = parser.begin_neutral_parse(&[], 0);
        let node = parser.value().expect("the neutral parse succeeds");
        assert_eq!(parser.input.la(1), GuardExpr_T__1, "the tail is `=`");
        let tail = parser.input.index();
        assert!(events.borrow().is_empty(), "the neutral parse is muted");
        parser.resume_neutral_parse(neutral, node.as_node(), RULE_value);
        assert_eq!(parser.input.index(), 0, "the stream is rewound");
        assert!(!parser.descent_ready(), "the re-descent is pending");

        // Another rule is not the shared rule.
        assert_eq!(node.as_node().get_invoking_state(), -1);
        assert!(parser.resume_take(RULE_value + 1, 42).unwrap().is_none());
        let taken = parser
            .resume_take(RULE_value, 42)
            .unwrap()
            .expect("the shared rule takes the kept subtree");
        assert!(std::ptr::eq(taken, node.as_node()));
        assert_eq!(taken.get_invoking_state(), 42);
        assert_eq!(parser.input.index(), tail, "the stream moves to the tail");
        assert!(parser.descent_ready());
        assert_eq!(
            string_tree(taken, parser.get_rule_names()),
            "(value ( (expr (value a)) ))"
        );
        // The muted events are replayed in parse order.
        assert_eq!(
            *events.borrow(),
            [
                "enter 4", "token (", "enter 2", "enter 4", "token a", "exit 4", "exit 2",
                "token )", "exit 4",
            ]
        );
        assert!(errors.borrow().is_empty());
    });
}

#[test]
fn resume_at_another_position_parses_normally() {
    with_parser!("a ( b )", |parser, events, _errors| {
        let neutral = parser.begin_neutral_parse(&[], 0);
        let node = parser.value().unwrap();
        parser.resume_neutral_parse(neutral, node.as_node(), RULE_value);
        // The re-descent reaches the shared rule one token later: the kept
        // subtree of `a` does not belong there.
        parser.input.consume();
        assert!(parser.resume_take(RULE_value, -1).unwrap().is_none());
        assert!(parser.descent_ready(), "the re-descent is over");
        let value = parser.value().unwrap();
        assert_eq!(
            string_tree(value, parser.get_rule_names()),
            "(value ( (expr (value b)) ))"
        );
        assert_eq!(events.borrow().first().map(String::as_str), Some("enter 4"));
    });
}

#[test]
fn abort_neutral_parse_releases_and_unmutes() {
    with_parser!("a", |parser, events, _errors| {
        let neutral = parser.begin_neutral_parse(&[], 0);
        parser.abort_neutral_parse(neutral);
        assert!(parser.descent_ready());
        let _ = parser.value().unwrap();
        assert!(!events.borrow().is_empty(), "parse listeners are unmuted");
    });
}

#[test]
fn neutral_parse_skips_the_prefix_by_consuming() {
    // `NOT` is the one-token prefix; the shared rule starts at `a`.
    with_parser!("NOT a", |parser, _events, _errors| {
        let neutral = parser.begin_neutral_parse(&[], 1);
        let node = parser.value().unwrap();
        assert_eq!(parser.input.la(1), GuardExpr_EOF);
        assert_eq!(string_tree(node, parser.get_rule_names()), "(value a)");
        parser.resume_neutral_parse(neutral, node.as_node(), RULE_value);
        assert_eq!(parser.input.la(1), GuardExpr_T__3, "rewound to `NOT`");
        parser.input.consume();
        let taken = parser.resume_take(RULE_value, -1).unwrap().unwrap();
        assert!(std::ptr::eq(taken, node.as_node()));
    });
}
/// The listener events and the tree of a normal parse of `expr`.
fn live_expr_events(input: &'static str) -> (Vec<String>, String) {
    with_parser!(input, |parser, events, _errors| {
        let expr = parser.expr().unwrap();
        let tree = string_tree(expr, parser.get_rule_names());
        let events = events.borrow().clone();
        (events, tree)
    })
}

#[test]
fn left_recursive_shared_rule_resumes_like_a_live_parse() {
    let input = "a AND ( b OR c ) ;";
    let (live_events, live_tree) = live_expr_events(input);
    with_parser!(input, |parser, events, errors| {
        let neutral = parser.begin_neutral_parse(&[], 0);
        let node = parser.expr().unwrap();
        assert_eq!(parser.input.la(1), GuardExpr_T__2);
        parser.resume_neutral_parse(neutral, node.as_node(), RULE_expr);
        assert_eq!(node.as_node().get_invoking_state(), -1);
        let taken = parser.resume_take(RULE_expr, 77).unwrap().unwrap();
        assert_eq!(taken.get_invoking_state(), 77);
        assert_eq!(string_tree(taken, parser.get_rule_names()), live_tree);
        assert_eq!(parser.input.la(1), GuardExpr_T__2);
        // The replay fires the events in the order of the live parse, which
        // exits the previous context before it enters the recursion context.
        assert_eq!(*events.borrow(), live_events);
        assert!(errors.borrow().is_empty());
    });
}

#[test]
fn replay_dispatches_each_event_to_every_listener_in_order() {
    with_parser!("( a )", |parser, events, _errors| {
        parser.add_parse_listener(Box::new(RecordingListener {
            tag: "second ",
            events: events.clone(),
        }));
        let neutral = parser.begin_neutral_parse(&[], 0);
        let node = parser.value().unwrap();
        parser.resume_neutral_parse(neutral, node.as_node(), RULE_value);
        parser.resume_take(RULE_value, -1).unwrap().unwrap();
        let events = events.borrow().clone();
        assert_eq!(
            events[..4],
            ["enter 4", "second enter 4", "token (", "second token ("]
        );
        assert_eq!(events[events.len() - 2..], ["second exit 4", "exit 4"]);
    });
}

#[test]
fn stale_resume_is_dropped_once_the_stream_passes_it() {
    with_parser!("a b", |parser, _events, _errors| {
        let neutral = parser.begin_neutral_parse(&[], 0);
        let node = parser.value().unwrap();
        parser.resume_neutral_parse(neutral, node.as_node(), RULE_value);
        assert!(!parser.descent_ready());
        parser.input.consume();
        assert!(
            parser.descent_ready(),
            "the re-descent passed the shared rule"
        );
        assert!(parser.resume_take(RULE_value, -1).unwrap().is_none());
    });
}

#[test]
fn nested_neutral_parses_replay_every_event_once() {
    let input = "( ( a ) )";
    let live_events = with_parser!(input, |parser, events, _errors| {
        let _ = parser.value().unwrap();
        let out = events.borrow().clone();
        out
    });
    with_parser!(input, |parser, events, errors| {
        let outer = parser.begin_neutral_parse(&[], 0);
        let inner = parser.begin_neutral_parse(&[], 1);
        let inner_node = parser.expr().unwrap();
        assert!(events.borrow().is_empty(), "inner neutral parse is muted");
        parser.resume_neutral_parse(inner, inner_node.as_node(), RULE_expr);
        assert!(
            events.borrow().is_empty(),
            "outer neutral parse stays muted"
        );
        let outer_node = parser.value().unwrap();
        assert!(
            events.borrow().is_empty(),
            "outer neutral parse is still muted"
        );
        parser.resume_neutral_parse(outer, outer_node.as_node(), RULE_value);
        let taken = parser.resume_take(RULE_value, -1).unwrap().unwrap();
        assert!(std::ptr::eq(taken, outer_node.as_node()));
        assert_eq!(*events.borrow(), live_events);
        let enters = events
            .borrow()
            .iter()
            .filter(|e| e.starts_with("enter"))
            .count();
        let exits = events
            .borrow()
            .iter()
            .filter(|e| e.starts_with("exit"))
            .count();
        assert_eq!(enters, exits);
        assert!(errors.borrow().is_empty());
    });
}

#[test]
fn no_descent_starts_in_the_sll_prediction_mode() {
    with_parser!("a", |parser, _events, _errors| {
        assert!(parser.descent_ready());
        parser
            .get_interpreter()
            .set_prediction_mode(dbt_antlr_runtime::PredictionMode::SLL);
        assert!(!parser.descent_ready());
    });
}
