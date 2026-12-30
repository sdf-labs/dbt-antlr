//! Comprehensive dynamic client tests for `dbt_antlr_runtime::ffi::client`.
//!
//! Mirrors the Python dynamic test matrix (`test_tree.py`, `test_tokens.py`,
//! `test_lex.py`, `test_errors.py`, `test_labels.py`, `test_lifecycle.py`) plus
//! Rust-specific owned-input provenance, keepalive drop ordering, and
//! concurrency tests.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};
use std::thread;

use dbt_antlr_ffi_test_bundle as _;
use dbt_antlr_runtime::ffi::client::{
    ErrorOrigin, Grammar, GrammarBundle, GrammarError, LabelKind, LabelValue, LoadError, NodeKind,
    NodeView, ParseError, SyntaxDiagnostic, Tree,
};
use dbt_antlr_runtime::ffi::{
    ANTLR_ABI_VERSION, ANTLR_LEXER_DEFAULT_MODE, ANTLR_TOKEN_DEFAULT_CHANNEL, ANTLR_TOKEN_EOF,
    ANTLR_TOKEN_HIDDEN_CHANNEL, BundleApi,
};

// Serializes the global `set_arena_allocation_limit` test against sibling parse
// tests when running in a single process (such as `cargo test` or Miri).
static ARENA_LIMIT_LOCK: RwLock<()> = RwLock::new(());

fn parse_lock() -> RwLockReadGuard<'static, ()> {
    ARENA_LIMIT_LOCK
        .read()
        .unwrap_or_else(|poison| poison.into_inner())
}

fn exclusive_limit_lock() -> RwLockWriteGuard<'static, ()> {
    ARENA_LIMIT_LOCK
        .write()
        .unwrap_or_else(|poison| poison.into_inner())
}

fn linked_bundle() -> GrammarBundle {
    // SAFETY: `dbt-antlr-ffi-test-bundle` exports the `antlr_*` symbols.
    unsafe { GrammarBundle::from_linked() }.expect("linked bundle should satisfy ABI version")
}

fn grammar(name: &str) -> Grammar {
    linked_bundle()
        .grammar(name)
        .unwrap_or_else(|err| panic!("expected grammar `{name}`: {err}"))
}

fn collect_leaves<'s>(tree: Tree<'s>, out: &mut Vec<Tree<'s>>) {
    if !tree.is_rule() {
        out.push(tree);
        return;
    }
    for child in tree {
        collect_leaves(child, out);
    }
}

fn collect_tokens<'s>(tree: Tree<'s>) -> Vec<dbt_antlr_runtime::ffi::client::Token<'s>> {
    let mut leaves = Vec::new();
    collect_leaves(tree, &mut leaves);
    leaves
        .into_iter()
        .map(|leaf| leaf.symbol().expect("leaf must have a token"))
        .collect()
}

// ---------------------------------------------------------------------------
// Tree navigation, spans, and text (test_tree.py)
// ---------------------------------------------------------------------------

#[test]
fn rule_nodes_and_leaves() {
    let _guard = parse_lock();
    let csv = grammar("csv");
    let session = csv
        .parse_by_name("csvFile", "a,b\nc\n")
        .expect("valid CSV parse");
    let root = session.root();

    assert_eq!(root.kind(), NodeKind::Rule);
    assert!(root.is_rule() && !root.is_terminal() && !root.is_error());
    assert!(matches!(root.classify(), NodeView::Rule(_)));
    assert_eq!(root.rule_index(), Some(0));
    assert_eq!(root.rule_name(), Some("csvFile"));
    assert_eq!(root.rule_info().map(|r| r.name()), Some("csvFile"));
    assert_eq!(root.parent(), None);
    assert_eq!(root.symbol(), None);
    assert_eq!(root.alt_label(), None);
    assert_eq!(root.alt_label_index(), None);
    assert_eq!(format!("{root:?}"), "<Tree rule csvFile>");

    let rule_node = root.as_rule().expect("root is rule");
    assert_eq!(rule_node.rule_index(), 0);
    assert_eq!(rule_node.rule_name(), "csvFile");
    assert_eq!(rule_node.as_tree(), root);
    assert_eq!(format!("{rule_node:?}"), "<RuleNode csvFile>");

    let header_row = root.child(0).unwrap().child(0).unwrap();
    assert_eq!(header_row.rule_name(), Some("row"));
    assert!(header_row.invoking_state() >= 0);

    let comma = header_row.child(1).unwrap();
    assert_eq!(comma.kind(), NodeKind::Terminal);
    assert!(comma.is_terminal() && !comma.is_rule() && !comma.is_error());
    assert_eq!(comma.rule_index(), None);
    assert_eq!(comma.rule_name(), None);
    assert_eq!(comma.rule_info(), None);
    assert_eq!(comma.len(), 0);
    assert!(comma.is_empty());
    assert_eq!(comma.children().len(), 0);
    assert_eq!(comma.child(0), None);
    assert_eq!(format!("{comma:?}"), "<TerminalNode \",\">");

    let term = comma.as_terminal().expect("comma is terminal");
    assert_eq!(term.symbol().text(), ",");
    assert_eq!(
        term.symbol().token_type(),
        csv.token_type_by_name("','").unwrap()
    );
    assert_eq!(term.as_tree(), comma);
    assert!(matches!(comma.classify(), NodeView::Terminal(t) if t == term));
}

#[test]
fn children_sequence_and_iterators() {
    let _guard = parse_lock();
    let csv = grammar("csv");
    let session = csv
        .parse_by_name("csvFile", "a,b,c\nd\n")
        .expect("valid CSV parse");
    let row = session.root().child(0).unwrap().child(0).unwrap();

    assert_eq!(row.len(), 6);
    assert!(!row.is_empty());

    let texts: Vec<String> = row.into_iter().map(|child| child.get_text()).collect();
    assert_eq!(texts, ["a", ",", "b", ",", "c", "\n"]);

    let children = row.children();
    assert_eq!(children.len(), 6);
    assert!(!children.is_empty());
    assert_eq!(children.get(0), row.child(0));
    assert_eq!(children.get(5), row.child(5));
    assert_eq!(children.get(6), None);

    let rev_texts: Vec<String> = row.children().rev().map(|c| c.get_text()).collect();
    assert_eq!(rev_texts, ["\n", "c", ",", "b", ",", "a"]);
    assert_eq!(row.children().nth(2).unwrap().get_text(), "b");
    assert_eq!(row.children().nth(6), None);
}

#[test]
fn inline_and_spilled_children() {
    let _guard = parse_lock();
    let csv = grammar("csv");
    let session = csv
        .parse_by_name("csvFile", "a\nb,c,d,e,f\n")
        .expect("valid CSV parse");
    let root = session.root();

    let inline_row = root.child(0).unwrap().child(0).unwrap();
    let spilled_row = root.child(1).unwrap();
    assert_eq!(inline_row.len(), 2);
    assert_eq!(spilled_row.len(), 10);

    let spilled_texts: Vec<String> = spilled_row.children().map(|c| c.get_text()).collect();
    assert_eq!(
        spilled_texts,
        ["b", ",", "c", ",", "d", ",", "e", ",", "f", "\n"]
    );
    for row in [inline_row, spilled_row] {
        for child in row {
            assert_eq!(child.parent(), Some(row));
        }
    }
}

#[test]
fn parent_identity_and_hashing() {
    let _guard = parse_lock();
    let csv = grammar("csv");
    let session = csv
        .parse_by_name("csvFile", "a,b\nc\n")
        .expect("valid CSV parse");
    let root = session.root();
    let row = root.child(0).unwrap().child(0).unwrap();
    let field = row.child(0).unwrap();

    assert_eq!(field.parent(), Some(row));
    assert_eq!(
        field
            .parent()
            .and_then(|n| n.parent())
            .and_then(|n| n.parent()),
        Some(root)
    );
    assert_eq!(row.child(1).unwrap().parent(), Some(row));
    assert_eq!(row.child(0), row.child(0));
    assert_ne!(row.child(0), row.child(2));

    let seen: HashMap<Tree<'_>, usize> = row.children().enumerate().map(|(i, c)| (c, i)).collect();
    assert_eq!(seen.get(&row.child(2).unwrap()), Some(&2));

    let parents: HashSet<Option<Tree<'_>>> = row.children().map(|c| c.parent()).collect();
    assert_eq!(parents.len(), 1);
}

#[test]
fn children_and_tokens_by_kind() {
    let _guard = parse_lock();
    let csv = grammar("csv");
    let rule_field = csv.rule_index("field").unwrap();
    let rule_row = csv.rule_index("row").unwrap();
    let comma_ty = csv.token_type_by_name("','").unwrap();
    let string_ty = csv.token_type_by_name("STRING").unwrap();
    let text_ty = csv.token_type_by_name("TEXT").unwrap();

    let session = csv
        .parse_by_name("csvFile", "a,\"b\",\nx\n")
        .expect("valid CSV parse");
    let row = session.root().child(0).unwrap().child(0).unwrap();

    let fields: Vec<Tree<'_>> = row.children_by_rule(rule_field).collect();
    let field_texts: Vec<String> = fields.iter().map(Tree::get_text).collect();
    assert_eq!(field_texts, ["a", "\"b\"", ""]);
    assert_eq!(row.child_by_rule(rule_field, 1), Some(fields[1]));
    assert_eq!(row.child_by_rule(rule_field, 3), None);
    assert_eq!(row.child_by_rule(rule_row, 0), None);
    assert_eq!(row.child_by_rule(u32::MAX, 0), None);

    assert_eq!(row.child_by_rule_name("field", 1), Some(fields[1]));
    assert_eq!(row.children_by_rule_name("field").count(), 3);
    assert_eq!(row.children_by_rule_name("missing_rule").count(), 0);

    let rev_fields: Vec<Tree<'_>> = row.children_by_rule(rule_field).rev().collect();
    assert_eq!(rev_fields, vec![fields[2], fields[1], fields[0]]);

    let commas: Vec<_> = row.tokens_by_type(comma_ty).collect();
    let comma_starts: Vec<i32> = commas.iter().map(|t| t.start_byte()).collect();
    assert_eq!(comma_starts, [1, 5]);
    assert_eq!(row.token_by_type(comma_ty, 1), Some(commas[1]));
    assert_eq!(row.token_by_type(comma_ty, 2), None);
    assert_eq!(
        row.tokens_by_type(comma_ty).rev().collect::<Vec<_>>(),
        vec![commas[1], commas[0]]
    );
    assert_eq!(
        fields[1].token_by_type(string_ty, 0).map(|t| t.text()),
        Some("\"b\"")
    );
    assert_eq!(fields[1].token_by_type(text_ty, 0), None);
}

#[test]
fn alt_labels() {
    let _guard = parse_lock();
    let labels = grammar("labels");

    let session = labels
        .parse_by_name("e", "1 + a * (2)")
        .expect("valid labels parse");
    let root = session.root();
    assert_eq!(root.rule_name(), Some("e"));
    assert_eq!(root.alt_label(), Some("add"));
    assert!(root.alt_label_index().is_some());
    assert_eq!(root.child(0).unwrap().alt_label(), Some("anInt"));
    let product = root.child(2).unwrap();
    assert_eq!(product.alt_label(), Some("mult"));
    assert_eq!(product.child(0).unwrap().alt_label(), Some("anID"));
    assert_eq!(product.child(2).unwrap().alt_label(), Some("parens"));
    assert_eq!(product.child(1).unwrap().alt_label(), None);
    assert_eq!(product.child(1).unwrap().alt_label_index(), None);

    let stmt_session = labels.parse_by_name("s", "{ 1 }").expect("valid s parse");
    let stmt = stmt_session.root();
    assert_eq!(stmt.alt_label(), None);
    assert_eq!(stmt.alt_label_index(), None);
    assert_eq!(stmt.child(1).unwrap().rule_name(), Some("blk"));
}

#[test]
fn get_text_and_source_text() {
    let _guard = parse_lock();
    let csv = grammar("csv");
    let text = "a , b\nc ,  d\n";
    let session = csv.parse_by_name("csvFile", text).expect("valid CSV parse");
    let root = session.root();

    assert_eq!(session.input(), text);
    assert_eq!(root.get_text(), "a,b\nc,d\n");
    assert_eq!(root.source_text(), text);

    let row = root.child(1).unwrap();
    assert_eq!(row.get_text(), "c,d\n");
    assert_eq!(row.source_text(), "c ,  d\n");
    assert_eq!(row.byte_span(), Some(6..13));
    assert_eq!(row.start_token().map(|t| t.text()), Some("c"));
    assert_eq!(row.stop_token().map(|t| t.text()), Some("\n"));
}

#[test]
fn empty_rule() {
    let _guard = parse_lock();
    let csv = grammar("csv");
    let session = csv
        .parse_by_name("csvFile", "a,\nb\n")
        .expect("valid CSV parse");
    let empty_field = session
        .root()
        .child(0)
        .unwrap()
        .child(0)
        .unwrap()
        .child(2)
        .unwrap();

    assert_eq!(empty_field.rule_name(), Some("field"));
    assert_eq!(empty_field.len(), 0);
    assert_eq!(empty_field.get_text(), "");
    assert_eq!(empty_field.source_text(), "");
    assert_eq!(empty_field.byte_span(), Some(2..2));
    assert!(
        empty_field.stop_token().unwrap().token_index()
            < empty_field.start_token().unwrap().token_index()
    );
}

#[test]
fn to_string_tree() {
    let _guard = parse_lock();
    let csv = grammar("csv");
    let session = csv
        .parse_by_name("csvFile", "a,b\nc\n")
        .expect("valid CSV parse");
    let root = session.root();
    assert_eq!(
        root.to_string_tree(),
        "(csvFile (hdr (row (field a) , (field b) \\n)) (row (field c) \\n))"
    );
    let row = root.child(0).unwrap().child(0).unwrap();
    assert_eq!(row.child(0).unwrap().to_string_tree(), "(field a)");
    assert_eq!(row.child(1).unwrap().to_string_tree(), ",");

    let labels = grammar("labels");
    let session = labels
        .parse_by_name("s", "{ 1 + 2 }")
        .expect("valid labels parse");
    assert_eq!(
        session.root().to_string_tree(),
        "(s { (blk (s (e (e 1) + (e 2)))) })"
    );
}

#[test]
fn eof_leaf() {
    let _guard = parse_lock();
    let keywords = grammar("keywords");
    let session = keywords
        .parse_by_name("from", "class a")
        .expect("valid keywords parse");
    let root = session.root();
    let eof = root.child(root.len() - 1).unwrap();

    assert!(eof.is_terminal());
    assert_eq!(eof.symbol().unwrap().token_type(), ANTLR_TOKEN_EOF);
    assert_eq!(eof.get_text(), "<EOF>");
    assert_eq!(eof.source_text(), "");
    assert_eq!(eof.byte_span(), Some(7..7));
    assert_eq!(root.get_text(), "classa<EOF>");
    assert_eq!(root.source_text(), "class a");
}

// ---------------------------------------------------------------------------
// Tokens, UTF-8 byte spans, and locations (test_tokens.py)
// ---------------------------------------------------------------------------

#[test]
fn token_fields_and_debug() {
    let _guard = parse_lock();
    let csv = grammar("csv");
    let text_ty = csv.token_type_by_name("TEXT").unwrap();
    let comma_ty = csv.token_type_by_name("','").unwrap();

    let session = csv
        .parse_by_name("csvFile", "ab,cd\nx\n")
        .expect("valid CSV parse");
    let tokens = collect_tokens(session.root());
    let (ab, comma, cd, newline) = (tokens[0], tokens[1], tokens[2], tokens[3]);

    assert_eq!(
        (ab.token_type(), ab.channel(), ab.token_index()),
        (text_ty, ANTLR_TOKEN_DEFAULT_CHANNEL, 0)
    );
    assert_eq!(ab.token_name(), Some("TEXT"));
    assert_eq!(
        (ab.start_byte(), ab.stop_byte(), ab.byte_span()),
        (0, 1, Some(0..2))
    );
    assert_eq!((comma.token_type(), comma.text()), (comma_ty, ","));
    assert_eq!(cd.token_index(), 2);
    assert_eq!(newline.text(), "\n");
    assert_eq!(format!("{ab:?}"), "<Token TEXT \"ab\">");
}

#[test]
fn multibyte_input_borrowed_bytes_and_owned() {
    let _guard = parse_lock();
    let csv = grammar("csv");
    let rule_csv = csv.rule_index("csvFile").unwrap();
    // "é" has 2 UTF-8 bytes, "€" has 3, and "𝄞" has 4.
    let text = "é,€𝄞\n\"ü\",b\n";

    let sessions = [
        csv.parse(rule_csv, text).unwrap(),
        csv.parse_bytes(rule_csv, text.as_bytes()).unwrap(),
        csv.parse_owned(rule_csv, text.as_bytes().to_vec()).unwrap(),
    ];

    for session in &sessions {
        let root = session.root();
        let tokens = collect_tokens(root);
        let texts: Vec<&str> = tokens.iter().map(|t| t.text()).collect();
        assert_eq!(texts, ["é", ",", "€𝄞", "\n", "\"ü\"", ",", "b", "\n"]);

        let spans: Vec<_> = tokens.iter().map(|t| t.byte_span()).collect();
        assert_eq!(
            spans,
            [
                Some(0..2),
                Some(2..3),
                Some(3..10),
                Some(10..11),
                Some(11..15),
                Some(15..16),
                Some(16..17),
                Some(17..18),
            ]
        );
        let bounds: Vec<_> = tokens[..3]
            .iter()
            .map(|t| (t.start_byte(), t.stop_byte()))
            .collect();
        assert_eq!(bounds, [(0, 1), (2, 2), (3, 9)]);

        let positions: Vec<_> = tokens.iter().map(|t| t.location()).collect();
        assert_eq!(
            positions,
            [
                (1, 0),
                (1, 1),
                (1, 2),
                (1, 4),
                (2, 0),
                (2, 3),
                (2, 4),
                (2, 5)
            ]
        );
        assert_eq!(root.child(0).unwrap().source_text(), "é,€𝄞\n");
        assert_eq!(root.child(1).unwrap().byte_span(), Some(11..18));
        assert_eq!(root.get_text(), text);
    }
}

#[test]
fn invalid_utf8_returns_error() {
    let _guard = parse_lock();
    let csv = grammar("csv");
    let bad = b"ok\n\xff\n";

    assert!(matches!(
        csv.parse_bytes(0, bad),
        Err(ParseError::InvalidUtf8 { .. })
    ));
    assert!(matches!(
        csv.parse_owned(0, bad.to_vec()),
        Err(ParseError::InvalidUtf8 { .. })
    ));
    assert!(matches!(
        csv.parse_recovering_bytes(0, bad),
        Err(ParseError::InvalidUtf8 { .. })
    ));
    assert!(matches!(
        csv.lex_bytes(ANTLR_LEXER_DEFAULT_MODE, bad),
        Err(ParseError::InvalidUtf8 { .. })
    ));
    assert!(matches!(
        csv.lex_owned(ANTLR_LEXER_DEFAULT_MODE, bad.to_vec()),
        Err(ParseError::InvalidUtf8 { .. })
    ));
}

#[test]
fn token_identity_and_hashing() {
    let _guard = parse_lock();
    let csv = grammar("csv");
    let comma_ty = csv.token_type_by_name("','").unwrap();

    let session = csv
        .parse_by_name("csvFile", "a,b\nc\n")
        .expect("valid CSV parse");
    let row = session.root().child(0).unwrap().child(0).unwrap();
    let comma_from_child = row.child(1).unwrap().symbol().unwrap();
    let comma_from_query = row.token_by_type(comma_ty, 0).unwrap();
    let newline = row.child(3).unwrap().symbol().unwrap();

    assert_eq!(comma_from_child, comma_from_query);
    assert_ne!(comma_from_child, newline);
    let set: HashSet<_> = [comma_from_child, comma_from_query].into_iter().collect();
    assert_eq!(set.len(), 1);
    assert_eq!(
        row.start_token(),
        row.child(0).unwrap().child(0).unwrap().symbol()
    );
}

#[test]
fn tokens_with_eof_type_have_eof_text() {
    let _guard = parse_lock();
    let keywords = grammar("keywords");
    let session = keywords
        .parse_by_name("from", "class a end lambda b")
        .expect("valid keywords parse");
    let root = session.root();
    let end = root.child(root.len() - 1).unwrap();

    assert_eq!(end.symbol().unwrap().token_type(), ANTLR_TOKEN_EOF);
    assert_eq!(end.symbol().unwrap().text(), "<EOF>");
    assert_eq!(end.get_text(), "<EOF>");
    assert_eq!(end.byte_span(), Some(8..11));
    assert_eq!(end.source_text(), "end");
    assert_eq!(root.get_text(), "classa<EOF>");
}

// ---------------------------------------------------------------------------
// Lex sessions, modes, channels, and lexer errors (test_lex.py)
// ---------------------------------------------------------------------------

#[test]
fn lex_all_channels_and_token_list_api() {
    let _guard = parse_lock();
    let csv = grammar("csv");
    let session = csv.lex("a, b\n").expect("valid lex");
    let tokens = session.tokens();

    assert_eq!(tokens.len(), 6);
    assert!(!tokens.is_empty());
    assert!(tokens.syntax_errors().is_empty());
    assert!(!session.has_errors());
    assert_eq!(format!("{tokens:?}"), "<TokenList of 6 tokens>");

    let summary: Vec<_> = tokens
        .iter()
        .map(|t| (t.token_name(), t.text(), t.channel()))
        .collect();
    assert_eq!(
        summary,
        [
            (Some("TEXT"), "a", ANTLR_TOKEN_DEFAULT_CHANNEL),
            (Some("','"), ",", ANTLR_TOKEN_DEFAULT_CHANNEL),
            (Some("WS"), " ", ANTLR_TOKEN_HIDDEN_CHANNEL),
            (Some("TEXT"), "b", ANTLR_TOKEN_DEFAULT_CHANNEL),
            (Some("'\\n'"), "\n", ANTLR_TOKEN_DEFAULT_CHANNEL),
            (Some("EOF"), "<EOF>", ANTLR_TOKEN_DEFAULT_CHANNEL),
        ]
    );

    let indices: Vec<i32> = tokens.iter().map(|t| t.token_index()).collect();
    assert_eq!(indices, [0, 1, 2, 3, 4, 5]);
    let spans: Vec<_> = tokens.iter().map(|t| t.byte_span()).collect();
    assert_eq!(
        spans,
        [
            Some(0..1),
            Some(1..2),
            Some(2..3),
            Some(3..4),
            Some(4..5),
            Some(5..5),
        ]
    );
    assert_eq!(tokens.at(0), tokens.get(0).unwrap());
    assert_eq!(tokens.get(6), None);
    assert_eq!(format!("{:?}", tokens.at(5)), "<Token EOF \"<EOF>\">");

    let rev: Vec<_> = tokens.iter().rev().collect();
    assert_eq!(rev.len(), 6);
    assert_eq!(rev[0], tokens.at(5));
    assert_eq!(rev[5], tokens.at(0));
}

#[test]
fn lex_omits_skipped_tokens() {
    let _guard = parse_lock();
    let labels = grammar("labels");
    let session = labels.lex("1 +\na").expect("valid lex");
    let summary: Vec<_> = session
        .tokens()
        .iter()
        .map(|t| (t.token_name(), t.text(), t.token_index()))
        .collect();
    assert_eq!(
        summary,
        [
            (Some("INT"), "1", 0),
            (Some("'+'"), "+", 1),
            (Some("ID"), "a", 2),
            (Some("EOF"), "<EOF>", 3),
        ]
    );
}

#[test]
fn lex_keeps_hidden_and_custom_channel_tokens() {
    let _guard = parse_lock();
    let keywords = grammar("keywords");
    let session = keywords
        .lex("class // note\n#pragma x\nid")
        .expect("valid lex");
    let summary: Vec<_> = session
        .tokens()
        .iter()
        .map(|t| (t.token_name(), t.text(), t.channel()))
        .collect();
    assert_eq!(
        summary,
        [
            (Some("CLASS"), "class", ANTLR_TOKEN_DEFAULT_CHANNEL),
            (Some("COMMENT"), "// note", ANTLR_TOKEN_HIDDEN_CHANNEL),
            (Some("DIRECTIVE"), "#pragma x", 2),
            (Some("ID"), "id", ANTLR_TOKEN_DEFAULT_CHANNEL),
            (Some("EOF"), "<EOF>", ANTLR_TOKEN_DEFAULT_CHANNEL),
        ]
    );
}

#[test]
fn lex_multibyte_spans_and_locations() {
    let _guard = parse_lock();
    let keywords = grammar("keywords");
    let text = "\"héllo\"\nclass \"wörld\"";

    let sessions = [
        keywords.lex(text).unwrap(),
        keywords
            .lex_bytes(ANTLR_LEXER_DEFAULT_MODE, text.as_bytes())
            .unwrap(),
        keywords
            .lex_owned(ANTLR_LEXER_DEFAULT_MODE, text.as_bytes().to_vec())
            .unwrap(),
    ];

    for session in &sessions {
        let rows: Vec<_> = session
            .tokens()
            .iter()
            .map(|t| (t.token_name(), t.text(), t.byte_span(), t.location()))
            .collect();
        assert_eq!(
            rows,
            [
                (Some("OPEN"), "\"", Some(0..1), (1, 0)),
                (Some("TEXT"), "héllo", Some(1..7), (1, 1)),
                (Some("CLOSE"), "\"", Some(7..8), (1, 6)),
                (Some("CLASS"), "class", Some(9..14), (2, 0)),
                (Some("OPEN"), "\"", Some(15..16), (2, 6)),
                (Some("TEXT"), "wörld", Some(16..22), (2, 7)),
                (Some("CLOSE"), "\"", Some(22..23), (2, 12)),
                (Some("EOF"), "<EOF>", Some(23..23), (2, 13)),
            ]
        );
        let tok1 = session.tokens().at(1);
        assert_eq!((tok1.start_byte(), tok1.stop_byte()), (1, 6));
    }
}

#[test]
fn lex_replaced_text_and_eof_remap() {
    let _guard = parse_lock();
    let keywords = grammar("keywords");
    let session = keywords.lex("\"a\\\"b\" end lambda").expect("valid lex");
    let tokens = session.tokens();
    let summary: Vec<_> = tokens.iter().map(|t| (t.token_name(), t.text())).collect();
    assert_eq!(
        summary,
        [
            (Some("OPEN"), "\""),
            (Some("TEXT"), "a"),
            (Some("ESCAPE"), "\""),
            (Some("TEXT"), "b"),
            (Some("CLOSE"), "\""),
            (Some("EOF"), "<EOF>"),
        ]
    );
    assert_eq!(tokens.at(2).byte_span(), Some(2..4));
    assert_eq!(tokens.at(5).byte_span(), Some(7..10));
}

#[test]
fn lex_empty_input_gives_eof_token() {
    let _guard = parse_lock();
    let keywords = grammar("keywords");
    let session = keywords.lex("").expect("empty lex");
    let tokens = session.tokens();
    assert_eq!(tokens.len(), 1);
    let eof = tokens.at(0);
    assert_eq!(
        (eof.token_type(), eof.text(), eof.token_index()),
        (ANTLR_TOKEN_EOF, "<EOF>", 0)
    );
    assert_eq!(
        (eof.start_byte(), eof.stop_byte(), eof.byte_span()),
        (0, -1, Some(0..0))
    );
    assert_eq!(eof.location(), (1, 0));
}

#[test]
fn lex_modes_and_invalid_mode() {
    let _guard = parse_lock();
    let keywords = grammar("keywords");
    let quoted_mode = 1;

    let session = keywords
        .lex_mode(quoted_mode, "class \\n end")
        .expect("quoted mode lex");
    let summary: Vec<_> = session
        .tokens()
        .iter()
        .map(|t| (t.token_name(), t.text()))
        .collect();
    assert_eq!(
        summary,
        [
            (Some("TEXT"), "class "),
            (Some("ESCAPE"), "n"),
            (Some("TEXT"), " end"),
            (Some("EOF"), "<EOF>"),
        ]
    );

    for bad_mode in [2, u32::MAX] {
        let err = keywords
            .lex_mode(bad_mode, "a")
            .expect_err("unknown mode should fail");
        assert!(matches!(
            err,
            ParseError::InvalidMode { mode, .. } if mode == bad_mode
        ));
    }
}

#[test]
fn lexer_errors_strict_recovering_and_panic() {
    let _guard = parse_lock();
    let keywords = grammar("keywords");

    let err = keywords
        .lex("class 1 a")
        .expect_err("strict lex should reject unrecognized token");
    assert_eq!(err.to_string(), "line 1:6 token recognition error at: '1'");
    assert_eq!(err.syntax_errors().len(), 1);
    let diag = &err.syntax_errors()[0];
    assert_eq!(diag.origin, ErrorOrigin::Lexer);
    assert_eq!((diag.token_type, diag.token_index), (None, None));
    assert_eq!(
        (diag.start_byte, diag.stop_byte, diag.byte_span()),
        (Some(6), None, None)
    );

    let recovered = keywords
        .lex_recovering(ANTLR_LEXER_DEFAULT_MODE, "class 1 a")
        .expect("recovering lex should succeed");
    assert!(recovered.has_errors());
    assert_eq!(recovered.syntax_errors().len(), 1);
    assert_eq!(
        recovered.syntax_errors()[0].message,
        "token recognition error at: '1'"
    );
    let texts: Vec<&str> = recovered.tokens().iter().map(|t| t.text()).collect();
    assert_eq!(texts, ["class", "a", "<EOF>"]);

    let panic_err = keywords
        .lex("!")
        .expect_err("panicking lexer action should return Fatal");
    assert!(matches!(
        panic_err,
        ParseError::Fatal { ref message, .. } if message.contains("the lexer panicked: crash")
    ));
    assert_eq!(keywords.lex("class").unwrap().tokens().len(), 2);
}

// ---------------------------------------------------------------------------
// Syntax errors, recovery, panics, grammar errors, arena limit (test_errors.py)
// ---------------------------------------------------------------------------

const MISSING_PAREN: &str = "{ ( a + 1 }";

#[test]
fn syntax_errors_strict_and_recovery() {
    let _guard = parse_lock();
    let labels = grammar("labels");
    let rbrace_ty = labels.token_type_by_name("'}'").unwrap();

    let err = labels
        .parse_by_name("s", MISSING_PAREN)
        .expect_err("strict parse should reject missing paren");
    assert_eq!(err.to_string(), "line 1:10 missing ')' at '}'");
    let ParseError::Syntax { errors } = &err else {
        panic!("expected ParseError::Syntax, got {err:?}");
    };
    assert_eq!(errors.len(), 1);
    let diag: &SyntaxDiagnostic = &errors[0];
    assert_eq!(diag.line, 1);
    assert_eq!(diag.column, 10);
    assert_eq!(diag.message, "missing ')' at '}'");
    assert_eq!(diag.origin, ErrorOrigin::Parser);
    assert_eq!(diag.token_type, Some(rbrace_ty));
    assert_eq!(
        (diag.start_byte, diag.stop_byte, diag.byte_span()),
        (Some(10), Some(10), Some(10..11))
    );
    assert_eq!(diag.to_string(), "line 1:10 missing ')' at '}'");

    let session = labels
        .parse_recovering_by_name("s", MISSING_PAREN)
        .expect("recovering parse should succeed");
    let root = session.root();
    assert!(session.has_errors());
    assert_eq!(root.syntax_errors(), errors.as_ref());
    assert_eq!(
        root.to_string_tree(),
        "(s { (blk (s (e ( (e (e a) + (e 1)) <missing ')'>))) })"
    );

    let parens = root.child(1).unwrap().child(0).unwrap().child(0).unwrap();
    assert_eq!(parens.alt_label(), Some("parens"));
    let missing = parens.child(parens.len() - 1).unwrap();
    assert_eq!(missing.kind(), NodeKind::Error);
    assert!(missing.is_error());
    assert!(matches!(missing.classify(), NodeView::Error(_)));
    let err_node = missing.as_error().expect("missing is ErrorNode");
    let token = err_node.symbol();
    assert_eq!(token.text(), "<missing ')'>");
    assert_eq!(
        (token.start_byte(), token.stop_byte(), token.token_index()),
        (-1, -1, -1)
    );
    assert_eq!(token.byte_span(), None);
    assert_eq!(missing.byte_span(), None);
    assert_eq!(missing.source_text(), "");
    assert_eq!(missing.get_text(), "<missing ')'>");
    assert_eq!(token.location(), (1, 10));
    assert_eq!(parens.get_text(), "(a+1<missing ')'>");
    assert_eq!(parens.source_text(), "( a + 1");
    assert_eq!(format!("{err_node:?}"), "<ErrorNode \"<missing ')'>\">");

    let clean = labels
        .parse_recovering_by_name("s", "{ (a) }")
        .expect("clean recovering parse");
    assert!(!clean.has_errors());
    assert!(clean.syntax_errors().is_empty());
}

#[test]
fn extraneous_tokens_and_lexer_errors_in_parse() {
    let _guard = parse_lock();
    let labels = grammar("labels");
    let session = labels
        .parse_recovering_by_name("s", "{ 1 1 }")
        .expect("recovering parse");
    assert_eq!(session.syntax_errors().len(), 1);
    assert_eq!(
        session.syntax_errors()[0].message,
        "extraneous input '1' expecting '}'"
    );
    let errors: Vec<Tree<'_>> = session.root().children().filter(Tree::is_error).collect();
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].get_text(), "1");
    assert_eq!(errors[0].source_text(), "1");
    assert_eq!(errors[0].symbol().unwrap().byte_span(), Some(4..5));

    let csv = grammar("csv");
    let csv_session = csv
        .parse_recovering_by_name("csvFile", "a\n\"open\n")
        .expect("recovering CSV parse");
    let lexer_errors: Vec<_> = csv_session
        .syntax_errors()
        .iter()
        .filter(|e| e.origin == ErrorOrigin::Lexer)
        .collect();
    assert!(!lexer_errors.is_empty());
    let first = lexer_errors[0];
    assert!(first.message.starts_with("token recognition error at: "));
    assert_eq!(
        (first.line, first.column, first.start_byte),
        (2, 0, Some(2))
    );
    assert_eq!(first.token_type, None);
}

#[test]
fn parser_panic_and_rule_errors() {
    let _guard = parse_lock();
    let keywords = grammar("keywords");

    let err = keywords
        .parse_by_name("from", "class a boom")
        .expect_err("panicking parser action should return Fatal");
    assert!(matches!(
        err,
        ParseError::Fatal { ref message, .. } if message.contains("the parser panicked: boom")
    ));
    assert_eq!(
        keywords
            .parse_by_name("from", "class a")
            .unwrap()
            .root()
            .get_text(),
        "classa<EOF>"
    );

    let entry_flags: Vec<bool> = keywords.rules().iter().map(|r| r.is_entry()).collect();
    assert_eq!(entry_flags, [true, true, true, true, false, true]);
    assert_eq!(keywords.rule_index("nested"), Some(4));

    assert!(matches!(
        keywords.parse(4, "x"),
        Err(ParseError::InvalidRule { rule_index: 4, .. })
    ));
    assert!(matches!(
        keywords.parse(99, "x"),
        Err(ParseError::InvalidRule { rule_index: 99, .. })
    ));
    assert!(matches!(
        keywords.parse_by_name("no_such_rule", "x"),
        Err(ParseError::InvalidRuleName { ref rule_name, .. }) if rule_name == "no_such_rule"
    ));
}

#[test]
fn grammar_metadata_caching_and_abi_mismatch() {
    let _guard = parse_lock();
    let bundle = linked_bundle();

    assert!(matches!(
        bundle.grammar("CSV"),
        Err(GrammarError::NotFound { ref name }) if name == "CSV"
    ));

    let g1 = bundle.grammar("csv").expect("csv grammar");
    let g2 = bundle.grammar("csv").expect("cached csv grammar");
    assert_eq!(g1, g2);
    assert_eq!(g1.bundle(), &bundle);
    assert_eq!(g1.name(), "csv");
    assert_eq!(g1.id(), 0);

    let rule_names: Vec<&str> = g1.rules().iter().map(|r| r.name()).collect();
    assert_eq!(rule_names, ["csvFile", "hdr", "row", "field"]);
    assert_eq!(g1.rule_index("row"), Some(2));
    assert_eq!(g1.rule_by_name("row").map(|r| r.index()), Some(2));
    assert_eq!(g1.token_name(5), Some("TEXT"));
    assert_eq!(g1.token_name(1), Some("','"));
    assert_eq!(g1.token_name(ANTLR_TOKEN_EOF), Some("EOF"));
    assert_eq!(g1.token_name(99), None);
    assert_eq!(g1.token_type_by_name("EOF"), Some(ANTLR_TOKEN_EOF));
    assert_eq!(g1.token_type_by_name("TEXT"), Some(5));
    assert_eq!(g1.token_type_by_name("','"), Some(1));
    assert_eq!(g1.token_type_by_name("UNKNOWN"), None);

    extern "C" fn wrong_abi_version() -> u32 {
        ANTLR_ABI_VERSION + 1
    }

    let mut bad_api = bundle.api();
    bad_api.abi_version = wrong_abi_version;
    let err = unsafe { GrammarBundle::from_api(bad_api) }
        .expect_err("wrong ABI version must be rejected");
    assert_eq!(
        err,
        LoadError::AbiMismatch {
            expected: ANTLR_ABI_VERSION,
            actual: ANTLR_ABI_VERSION + 1,
        }
    );
}

#[test]
fn arena_allocation_limit() {
    let _guard = exclusive_limit_lock();
    let bundle = linked_bundle();
    let csv = bundle.grammar("csv").unwrap();
    let big = "a,b,c\n".repeat(100);

    let supported = bundle.set_arena_allocation_limit(1024);
    assert_eq!(supported, cfg!(feature = "arena-allocation-limit"));
    if !supported {
        return;
    }

    struct ResetLimit(GrammarBundle);
    impl Drop for ResetLimit {
        fn drop(&mut self) {
            let _ = self.0.set_arena_allocation_limit(0);
        }
    }
    let _reset = ResetLimit(bundle.clone());

    let err = csv
        .parse_by_name("csvFile", &big)
        .expect_err("parse above arena limit should fail");
    assert!(matches!(
        err,
        ParseError::Fatal { ref message, .. } if message.contains("limit")
    ));
    assert_eq!(csv.lex(&big).unwrap().tokens().len(), 601);

    assert!(bundle.set_arena_allocation_limit(0));
    let session = csv
        .parse_by_name("csvFile", &big)
        .expect("parse after clearing limit should succeed");
    assert_eq!(session.root().len(), 100);
}

// ---------------------------------------------------------------------------
// Dynamic element labels (test_labels.py)
// ---------------------------------------------------------------------------

const ALL_ALTERNATIVES: &str = "\
a = 1 * 2 + 3;\n\
p, q, r, s, t : u;\n\
+ - + - + (4);\n\
! x y z w v;\n\
call f;\n\
opt;\n\
opt g 5;\n\
? ? ? ?;\n\
% a ; 7;\n";

#[test]
fn dynamic_element_labels_all_four_kinds() {
    let _guard = parse_lock();
    let lk = grammar("labelkinds");
    let session = lk
        .parse_by_name("file", ALL_ALTERNATIVES)
        .expect("valid labelkinds parse");
    let file = session.root();

    let table = file.label_table().expect("file has label table");
    assert_eq!(table.len(), 2);
    assert_eq!(table.by_name("items").unwrap().kind(), LabelKind::RuleList);
    assert_eq!(table.by_name("end").unwrap().kind(), LabelKind::Token);

    let items_list = match file.label("items").unwrap() {
        LabelValue::RuleList(list) => list,
        other => panic!("expected RuleList, got {other:?}"),
    };
    let items: Vec<Tree<'_>> = items_list.iter().collect();
    assert_eq!(items.len(), 9);
    assert_eq!(items_list.len(), 9);
    assert_eq!(items_list.get(0), Some(items[0]));
    assert_eq!(items_list.get(9), None);
    assert_eq!(file.label_rule_list(0), items_list);
    assert_eq!(
        items.iter().map(|n| n.alt_label()).collect::<Vec<_>>(),
        [
            Some("assign"),
            Some("declare"),
            Some("signed"),
            Some("negated"),
            Some("invoke"),
            Some("optional"),
            Some("optional"),
            Some("marked"),
            Some("wildcard"),
        ]
    );

    let LabelValue::Token(Some(end_tok)) = file.label("end").unwrap() else {
        panic!("expected end token");
    };
    assert_eq!(end_tok.token_type(), ANTLR_TOKEN_EOF);
    assert_eq!(file.label_token(1), Some(end_tok));

    let [
        assign,
        declare,
        signed,
        negated,
        invoke,
        empty_opt,
        present_opt,
        marked,
        wildcard,
    ] = items.try_into().unwrap();

    // assign: key=ID value=expr
    let LabelValue::Token(Some(key)) = assign.label("key").unwrap() else {
        panic!("expected key token");
    };
    assert_eq!(key.text(), "a");
    let LabelValue::Rule(Some(value)) = assign.label("value").unwrap() else {
        panic!("expected value rule");
    };
    assert_eq!(value.rule_name(), Some("expr"));
    assert_eq!(value.parent(), Some(assign));
    assert_eq!(assign.label_rule(1), Some(value));

    // declare: names+=ID (spilled list of 5) + type=typeRef
    let LabelValue::TokenList(names) = declare.label("names").unwrap() else {
        panic!("expected names token list");
    };
    assert_eq!(
        names.iter().map(|t| t.text()).collect::<Vec<_>>(),
        ["p", "q", "r", "s", "t"]
    );
    assert_eq!(
        names.iter().rev().map(|t| t.text()).collect::<Vec<_>>(),
        ["t", "s", "r", "q", "p"]
    );
    assert_eq!(names.get(2).map(|t| t.text()), Some("r"));
    assert_eq!(names.get(5), None);
    assert_eq!(declare.label_token_list(0), names);
    let LabelValue::Rule(Some(type_ref)) = declare.label("type").unwrap() else {
        panic!("expected type rule");
    };
    assert_eq!(type_ref.source_text(), "u");

    // signed: sign=('+'|'-') signs+=('+'|'-') start=atom
    let LabelValue::Token(Some(sign)) = signed.label("sign").unwrap() else {
        panic!("expected sign");
    };
    assert_eq!(sign.text(), "+");
    let LabelValue::TokenList(signs) = signed.label("signs").unwrap() else {
        panic!("expected signs");
    };
    assert_eq!(
        signs.iter().map(|t| t.text()).collect::<Vec<_>>(),
        ["-", "+", "-", "+"]
    );
    let LabelValue::Rule(Some(start_atom)) = signed.label("start").unwrap() else {
        panic!("expected start atom");
    };
    let LabelValue::Rule(Some(inner)) = start_atom.label("inner").unwrap() else {
        panic!("expected inner expr");
    };
    assert_eq!(inner.source_text(), "4");

    // negated: not=ID rest+=ID
    let LabelValue::Token(Some(not_tok)) = negated.label("not").unwrap() else {
        panic!("expected not token");
    };
    assert_eq!(not_tok.text(), "x");
    let LabelValue::TokenList(rest) = negated.label("rest").unwrap() else {
        panic!("expected rest tokens");
    };
    assert_eq!(
        rest.iter().map(|t| t.text()).collect::<Vec<_>>(),
        ["y", "z", "w", "v"]
    );

    // invoke: callee=call
    let LabelValue::Rule(Some(callee)) = invoke.label("callee").unwrap() else {
        panic!("expected callee");
    };
    let LabelValue::Token(Some(callee_name)) = callee.label("name").unwrap() else {
        panic!("expected callee name");
    };
    assert_eq!(callee_name.text(), "f");

    // optional: empty vs present
    assert_eq!(empty_opt.label("first"), Some(LabelValue::Token(None)));
    assert_eq!(empty_opt.label("second"), Some(LabelValue::Token(None)));
    let LabelValue::Token(Some(first)) = present_opt.label("first").unwrap() else {
        panic!("expected first");
    };
    let LabelValue::Token(Some(second)) = present_opt.label("second").unwrap() else {
        panic!("expected second");
    };
    assert_eq!((first.text(), second.text()), ("g", "5"));

    // marked: marks+='?'
    let LabelValue::TokenList(marks) = marked.label("marks").unwrap() else {
        panic!("expected marks");
    };
    assert_eq!(
        marks.iter().map(|t| t.text()).collect::<Vec<_>>(),
        ["?", "?", "?", "?"]
    );

    // wildcard: wild=wildcards (head=. tail+=.)
    let LabelValue::Rule(Some(wild)) = wildcard.label("wild").unwrap() else {
        panic!("expected wild");
    };
    let LabelValue::Token(Some(head)) = wild.label("head").unwrap() else {
        panic!("expected head");
    };
    let LabelValue::TokenList(tail) = wild.label("tail").unwrap() else {
        panic!("expected tail");
    };
    assert_eq!(head.text(), "a");
    assert_eq!(
        tail.iter().map(|t| t.text()).collect::<Vec<_>>(),
        [";", "7"]
    );

    // Verify `labels()` iterator yields all entries in table order.
    let assign_label_names: Vec<&str> = assign.labels().map(|(info, _)| info.name()).collect();
    assert_eq!(assign_label_names, ["key", "value"]);
    let rev_names: Vec<&str> = assign.labels().rev().map(|(info, _)| info.name()).collect();
    assert_eq!(rev_names, ["value", "key"]);
}

#[test]
fn dynamic_labels_left_recursion_alt_labels_recovery_and_mismatches() {
    let _guard = parse_lock();
    let lk = grammar("labelkinds");

    // Left-recursive rule `expr`
    let session = lk
        .parse_by_name("expr", "1 * 2 + 3")
        .expect("valid expr parse");
    let add = session.root();
    assert_eq!(add.label("left"), Some(LabelValue::Rule(None)));
    assert_eq!(add.label("op"), Some(LabelValue::Token(None)));
    assert_eq!(add.label("value"), Some(LabelValue::Rule(None)));
    let LabelValue::RuleList(operands) = add.label("operands").unwrap() else {
        panic!("expected operands");
    };
    let operand_texts: Vec<&str> = operands.iter().map(|n| n.source_text()).collect();
    assert_eq!(operand_texts, ["1 * 2", "3"]);
    let mult = operands.get(0).unwrap();
    let LabelValue::Token(Some(op)) = mult.label("op").unwrap() else {
        panic!("expected op");
    };
    assert_eq!(op.text(), "*");
    let LabelValue::RuleList(mult_ops) = mult.label("operands").unwrap() else {
        panic!("expected empty operands");
    };
    assert!(mult_ops.is_empty());

    // Labeled alternatives (`labels` grammar)
    let labels = grammar("labels");
    let labels_session = labels
        .parse_by_name("e", "1 + a * (2)")
        .expect("valid labels parse");
    let e_add = labels_session.root();
    let LabelValue::Rule(Some(e_b)) = e_add.label("b").unwrap() else {
        panic!("expected b");
    };
    assert_eq!(e_b.alt_label(), Some("mult"));
    let LabelValue::Token(Some(mult_op)) = e_b.label("op").unwrap() else {
        panic!("expected op");
    };
    assert_eq!(mult_op.text(), "*");
    let LabelValue::Rule(Some(parens)) = e_b.label("b").unwrap() else {
        panic!("expected parens");
    };
    let LabelValue::Rule(Some(x)) = parens.label("x").unwrap() else {
        panic!("expected x");
    };
    assert_eq!(x.source_text(), "2");

    // Error recovery: broken item uses fallback `rule_label_table` (empty)
    let rec_session = lk
        .parse_recovering_by_name("file", "= 1; call ;")
        .expect("recovering parse");
    let file = rec_session.root();
    let items: Vec<Tree<'_>> = file.label_rule_list(0).iter().collect();
    let (broken, invoke) = (items[0], items[1]);
    assert_eq!(broken.alt_label(), None);
    assert!(broken.label_table().unwrap().is_empty());
    assert_eq!(broken.label("key"), None);
    let LabelValue::Rule(Some(callee)) = invoke.label("callee").unwrap() else {
        panic!("expected callee");
    };
    let LabelValue::Token(Some(missing_name)) = callee.label("name").unwrap() else {
        panic!("expected conjured name");
    };
    assert_eq!(missing_name.text(), "<missing ID>");
    assert_eq!(missing_name.token_index(), -1);

    // Mismatched index/kind and leaf nodes safely return None / empty lists
    assert_eq!(file.label_token(0), None); // index 0 is RuleList, not Token
    assert_eq!(file.label_token(99), None);
    assert!(file.label_token_list(0).is_empty());
    assert!(file.label_rule_list(1).is_empty());
    let leaf = add.child(1).unwrap();
    assert!(leaf.is_terminal());
    assert_eq!(leaf.label_table(), None);
    assert_eq!(leaf.labels().len(), 0);
    assert_eq!(leaf.label("op"), None);
    assert_eq!(leaf.label_token(0), None);
    assert!(leaf.label_token_list(0).is_empty());
    assert_eq!(leaf.label_rule(0), None);
    assert!(leaf.label_rule_list(0).is_empty());
}

// ---------------------------------------------------------------------------
// Lifecycle, keepalive drop order, owned-input provenance, and threads
// (test_lifecycle.py + Miri soundness checks)
// ---------------------------------------------------------------------------

#[test]
fn keepalive_stays_alive_until_last_session_drops_across_threads() {
    let _guard = parse_lock();
    let dropped = Arc::new(AtomicBool::new(false));

    struct DropFlag(Arc<AtomicBool>);
    impl Drop for DropFlag {
        fn drop(&mut self) {
            self.0.store(true, Ordering::SeqCst);
        }
    }

    // SAFETY: `dbt-antlr-ffi-test-bundle` exports the linked `antlr_*` symbols.
    let api = unsafe { BundleApi::from_linked() }.unwrap();
    let bundle =
        unsafe { GrammarBundle::from_api_with_keepalive(api, DropFlag(Arc::clone(&dropped))) }
            .unwrap();
    let csv = bundle.grammar("csv").unwrap();
    let rule_csv = csv.rule_index("csvFile").unwrap();

    let parse_session = csv
        .parse_owned(rule_csv, b"a,b\nc,d\n".to_vec())
        .expect("owned parse");
    let lex_session = csv
        .lex_owned(ANTLR_LEXER_DEFAULT_MODE, b"x, y\n".to_vec())
        .expect("owned lex");

    // Drop the bundle and grammar handles; sessions must keep the library alive.
    drop(csv);
    drop(bundle);
    assert!(
        !dropped.load(Ordering::SeqCst),
        "keepalive must stay alive while sessions exist"
    );

    // Move both sessions to another thread, read them, and drop them there.
    let (tree_text, token_texts) = thread::spawn(move || {
        let root = parse_session.root();
        let tree_text = (
            root.get_text(),
            root.source_text().to_owned(),
            root.to_string_tree(),
            root.child(1).unwrap().start_token().unwrap().location(),
        );
        let token_texts: Vec<String> = lex_session
            .tokens()
            .iter()
            .map(|t| t.text().to_owned())
            .collect();
        drop(parse_session);
        drop(lex_session);
        (tree_text, token_texts)
    })
    .join()
    .expect("worker thread should succeed");

    assert_eq!(tree_text.0, "a,b\nc,d\n");
    assert_eq!(tree_text.1, "a,b\nc,d\n");
    assert_eq!(
        tree_text.2,
        "(csvFile (hdr (row (field a) , (field b) \\n)) (row (field c) , (field d) \\n))"
    );
    assert_eq!(tree_text.3, (2, 0));
    assert_eq!(token_texts, ["x", ",", " ", "y", "\n", "<EOF>"]);
    assert!(
        dropped.load(Ordering::SeqCst),
        "keepalive must drop once all sessions, grammars, and bundles drop"
    );
}

#[test]
fn concurrent_reads_across_threads() {
    let _guard = parse_lock();
    let labels = grammar("labels");
    let parse_session = labels
        .parse_recovering_by_name("s", MISSING_PAREN)
        .expect("recovering parse");
    let lex_session = labels.lex("1 + a * (2)").expect("valid lex");

    let iterations = if cfg!(miri) { 3 } else { 40 };
    let expected_parse = (
        "(s { (blk (s (e ( (e (e a) + (e 1)) <missing ')'>))) })".to_owned(),
        "{(a+1<missing ')'>}".to_owned(),
        "<missing ')'>".to_owned(),
        (1u32, 10i32),
        ("}".to_owned(), 1u32, 10i32),
    );
    let expected_lex: Vec<(String, (u32, i32))> = lex_session
        .tokens()
        .iter()
        .map(|t| (t.text().to_owned(), t.location()))
        .collect();

    thread::scope(|scope| {
        let mut handles = Vec::new();
        for _ in 0..4 {
            let ps = &parse_session;
            let ls = &lex_session;
            let exp_p = &expected_parse;
            let exp_l = &expected_lex;
            handles.push(scope.spawn(move || {
                for _ in 0..iterations {
                    let root = ps.root();
                    let missing = root
                        .child(1)
                        .unwrap()
                        .child(0)
                        .unwrap()
                        .child(0)
                        .unwrap()
                        .children()
                        .next_back()
                        .unwrap();
                    let stop = root.stop_token().unwrap();
                    let actual_p = (
                        root.to_string_tree(),
                        root.get_text(),
                        missing.symbol().unwrap().text().to_owned(),
                        missing.symbol().unwrap().location(),
                        (stop.text().to_owned(), stop.line(), stop.column()),
                    );
                    assert_eq!(&actual_p, exp_p);

                    let actual_l: Vec<(String, (u32, i32))> = ls
                        .tokens()
                        .iter()
                        .map(|t| (t.text().to_owned(), t.location()))
                        .collect();
                    assert_eq!(&actual_l, exp_l);
                }
            }));
        }
        for handle in handles {
            handle.join().expect("reader thread should succeed");
        }
    });
}

#[test]
fn owned_input_empty_and_moved_provenance() {
    let _guard = parse_lock();
    let keywords = grammar("keywords");

    // Empty owned input (exercises Box<[u8]> of len 0 through Box::into_raw / from_raw).
    let empty_lex = keywords
        .lex_owned(ANTLR_LEXER_DEFAULT_MODE, Vec::new())
        .expect("empty owned lex");
    let moved_empty = std::hint::black_box(empty_lex);
    assert_eq!(moved_empty.tokens().len(), 1);
    assert_eq!(moved_empty.tokens().at(0).text(), "<EOF>");
    assert_eq!(moved_empty.tokens().at(0).byte_span(), Some(0..0));

    // Non-empty owned input moved multiple times by value before reading.
    let csv = grammar("csv");
    let rule_csv = csv.rule_index("csvFile").unwrap();
    let owned_parse = csv
        .parse_owned(rule_csv, "é,€𝄞\n\"ü\",b\n".to_owned().into_bytes())
        .expect("owned multibyte parse");
    let boxed_session = Box::new(owned_parse);
    let unboxed_session = *boxed_session;
    let root = unboxed_session.root();
    assert_eq!(root.source_text(), "é,€𝄞\n\"ü\",b\n");
    assert_eq!(root.get_text(), "é,€𝄞\n\"ü\",b\n");
}
