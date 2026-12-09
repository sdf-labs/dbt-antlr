// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Bo Lin
//! List labels (`+=`) and token labels of `ListLabels.g4`.
//!
//! The lists of list labels are in the arena of the parse. Thus a parse does
//! not leak heap memory when its arena drops.

#[rustfmt::skip]
mod gen {
    // Generated parsers/lexers: lint with the codegen template, not here.
    #![allow(clippy::all, warnings)]
    pub mod listlabelslexer;
    pub mod listlabelsparser;
}

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::ptr;

use dbt_antlr_runtime::common_token_stream::CommonTokenStream;
use dbt_antlr_runtime::parser_rule_context::ParserRuleContext;
use dbt_antlr_runtime::token::Token;
use dbt_antlr_runtime::token_factory::CommonTokenFactory;
use dbt_antlr_runtime::{Arena, InputStream};

use crate::gen::listlabelslexer::ListLabelsLexer;
use crate::gen::listlabelsparser::{
    FileContextAttrs, ItemContextAll, ListLabelsParser, PairContextAttrs, PowerContextAll,
    SignedContextAttrs, SumContextAttrs,
};

/// Counts the live heap bytes of the current thread: the bytes that the
/// thread allocated and did not free.
struct CountingAllocator;

thread_local! {
    static LIVE_BYTES: Cell<isize> = const { Cell::new(0) };
}

fn live_bytes() -> isize {
    LIVE_BYTES.with(Cell::get)
}

fn add_live_bytes(delta: isize) {
    let _ = LIVE_BYTES.try_with(|bytes| bytes.set(bytes.get() + delta));
}

// SAFETY: The methods forward to `System` and only update a counter.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: The caller upholds the contract of `GlobalAlloc::alloc`.
        let ptr = unsafe { System.alloc(layout) };
        if !ptr.is_null() {
            add_live_bytes(layout.size() as isize);
        }
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: The caller upholds the contract of `GlobalAlloc::dealloc`.
        unsafe { System.dealloc(ptr, layout) };
        add_live_bytes(-(layout.size() as isize));
    }
}

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

const INPUT: &str = "a = 1 * 2 | 3 + 4 * 5 | 6, b = 7, - + - 8 ^ 9 ^ 10, \
                     c = 11 | 12 | 13 | 14 | 15, @ q , ; ; x y z w v";

#[test]
fn list_labels_hold_the_labeled_elements() {
    Arena::with(|arena| {
        let lexer = ListLabelsLexer::<_, CommonTokenFactory>::new(arena, InputStream::new(INPUT));
        let mut parser = ListLabelsParser::new(arena, CommonTokenStream::new(lexer));
        let file = parser.file().expect("parse");

        assert_eq!(file.items.len(), 5);
        for (i, &item) in file.items.iter().enumerate() {
            assert!(ptr::eq(item, file.item(i).unwrap()));
        }
        let tags: Vec<_> = file.tags.iter().map(|tag| tag.get_text()).collect();
        assert_eq!(tags, ["x", "y", "z", "w", "v"]);

        let ItemContextAll::PairContext(a) = file.items[0] else {
            panic!("item 0 is not a pair");
        };
        assert_eq!(a.key.unwrap().get_text(), "a");
        let values: Vec<_> = a.values.iter().map(|value| value.get_text()).collect();
        assert_eq!(values, ["1*2", "3+4*5", "6"]);
        for (i, &value) in a.values.iter().enumerate() {
            assert!(ptr::eq(value, a.sum(i).unwrap()));
        }

        let product = a.values[0];
        assert_eq!(product.op.unwrap().get_text(), "*");
        let operands: Vec<_> = product.operands.iter().map(|sum| sum.get_text()).collect();
        assert_eq!(operands, ["1", "2"]);
        for (i, &operand) in product.operands.iter().enumerate() {
            assert!(ptr::eq(operand, product.sum(i).unwrap()));
        }
        let total = a.values[1];
        assert_eq!(total.op.unwrap().get_text(), "+");
        let operands: Vec<_> = total.operands.iter().map(|sum| sum.get_text()).collect();
        assert_eq!(operands, ["3", "4*5"]);

        let ItemContextAll::SignedContext(signed) = file.items[2] else {
            panic!("item 2 is not signed");
        };
        let signs: Vec<_> = signed.signs.iter().map(|sign| sign.get_text()).collect();
        assert_eq!(signs, ["-", "+", "-"]);
        let PowerContextAll::RaiseContext(outer) = signed.power().unwrap() else {
            panic!("the power of item 2 is not raised");
        };
        let bases: Vec<_> = outer.bases.iter().map(|power| power.get_text()).collect();
        assert_eq!(bases, ["8^9", "10"]);
        let PowerContextAll::RaiseContext(inner) = outer.bases[0] else {
            panic!("the first base of item 2 is not raised");
        };
        let bases: Vec<_> = inner.bases.iter().map(|power| power.get_text()).collect();
        assert_eq!(bases, ["8", "9"]);

        let ItemContextAll::PairContext(c) = file.items[3] else {
            panic!("item 3 is not a pair");
        };
        let values: Vec<_> = c.values.iter().map(|value| value.get_text()).collect();
        assert_eq!(values, ["11", "12", "13", "14", "15"]);

        let ItemContextAll::WildContext(wild) = file.items[4] else {
            panic!("item 4 is not wild");
        };
        assert_eq!(wild.any.unwrap().get_text(), "q");
        let picks: Vec<_> = wild.picks.iter().map(|pick| pick.get_text()).collect();
        assert_eq!(picks, [",", ";"]);
    });
}

/// The texts of the labels `one` and `many` of `wilds`.
fn wilds(input: &str) -> (Option<String>, Vec<String>) {
    Arena::with(|arena| {
        let lexer = ListLabelsLexer::<_, CommonTokenFactory>::new(arena, InputStream::new(input));
        let mut parser = ListLabelsParser::new(arena, CommonTokenStream::new(lexer));
        let wilds = parser.wilds().expect("parse");
        let one = wilds.one.map(|token| token.get_text().to_owned());
        let many = wilds.many.iter().map(|token| token.get_text().to_owned());
        (one, many.collect())
    })
}

#[test]
fn quantified_wildcards_hold_the_matched_tokens() {
    assert_eq!(wilds(""), (None, vec![]));
    assert_eq!(wilds("x"), (Some("x".to_owned()), vec![]));
    assert_eq!(wilds("["), (Some("[".to_owned()), vec![]));
    assert_eq!(
        wilds("[ a , ;"),
        (None, vec!["a".to_owned(), ",".to_owned(), ";".to_owned()])
    );
}

fn parse_once() -> usize {
    Arena::with(|arena| {
        let lexer = ListLabelsLexer::<_, CommonTokenFactory>::new(arena, InputStream::new(INPUT));
        let mut parser = ListLabelsParser::new(arena, CommonTokenStream::new(lexer));
        let file = parser.file().expect("parse");
        file.items.len() + file.tags.len()
    })
}

#[test]
fn a_parse_with_list_labels_frees_all_heap_memory() {
    // The first parses fill the DFA cache and put the bumps of their arenas
    // into the bump pool. The pool gives each thread its own shard, so the
    // next parses use the same bumps again. Thus a change of the count is a
    // leak.
    for _ in 0..10 {
        parse_once();
    }
    let before = live_bytes();
    for _ in 0..100 {
        assert_eq!(parse_once(), 10);
    }
    assert_eq!(live_bytes() - before, 0);
}
