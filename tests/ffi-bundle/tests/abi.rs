//! Tests of the C ABI of `dbt_antlr_runtime::ffi`, through the entry points of
//! the test bundle.

use std::ffi::c_char;
use std::ptr;

use dbt_antlr_ffi_test_bundle::GRAMMAR_NAMES;
use dbt_antlr_runtime::ffi::{
    ANTLR_ABI_VERSION, ANTLR_ERROR_ORIGIN_LEXER, ANTLR_ERROR_ORIGIN_PARSER,
    ANTLR_LEXER_DEFAULT_MODE, ANTLR_NODE_TAG_ERROR, ANTLR_NODE_TAG_FIRST_RULE,
    ANTLR_NODE_TAG_TERMINAL, ANTLR_STATUS_FATAL, ANTLR_STATUS_INVALID_GRAMMAR,
    ANTLR_STATUS_INVALID_INPUT, ANTLR_STATUS_INVALID_MODE, ANTLR_STATUS_INVALID_RULE,
    ANTLR_STATUS_INVALID_UTF8, ANTLR_STATUS_OK, ANTLR_TOKEN_DEFAULT_CHANNEL, ANTLR_TOKEN_EOF,
    ANTLR_TOKEN_HIDDEN_CHANNEL, AntlrGrammarInfo, AntlrSession, AntlrSessionInfo, AntlrStr,
    AntlrToken, AntlrTreeNode, BundleApi, antlr_abi_version, antlr_grammar_info,
    antlr_grammar_lookup, antlr_lex, antlr_node_to_string_tree, antlr_parse, antlr_session_free,
    antlr_session_info, antlr_string_free, antlr_token_location, antlr_token_text_fallback,
};

fn grammar_id(name: &str) -> i32 {
    // SAFETY: `name` is readable.
    unsafe { antlr_grammar_lookup(name.as_ptr().cast(), name.len()) }
}

fn grammar_info(name: &str) -> &'static AntlrGrammarInfo {
    // SAFETY: Grammar descriptions are static.
    let info = unsafe { &*antlr_grammar_info(grammar_id(name)) };
    // SAFETY: The static grammar descriptor has valid pointers for its counts.
    unsafe { info.validate() }.expect("valid grammar descriptor");
    info
}

fn text(view: AntlrStr) -> &'static str {
    // SAFETY: The tests read only static views or views of live sessions.
    unsafe { view.as_str() }.expect("present string")
}

/// A session that frees itself.
struct Session {
    input: Box<[u8]>,
    raw: *mut AntlrSession,
}

// SAFETY: A live `AntlrSession` is read-only across threads and can drop
// on any thread once exclusive access is restored.
unsafe impl Send for Session {}
// SAFETY: See the `Send` implementation.
unsafe impl Sync for Session {}

/// The type of `antlr_parse` and `antlr_lex`.
type EntryFn = unsafe extern "C" fn(i32, u32, *const c_char, usize) -> *mut AntlrSession;

impl Session {
    fn parse(grammar: &str, rule_index: u32, input: impl AsRef<[u8]>) -> Self {
        Self::start(antlr_parse, grammar, rule_index, input)
    }

    fn lex(grammar: &str, mode: u32, input: impl AsRef<[u8]>) -> Self {
        Self::start(antlr_lex, grammar, mode, input)
    }

    /// Starts a session with `entry`, which is `antlr_parse` or `antlr_lex`.
    fn start(entry: EntryFn, grammar: &str, index: u32, input: impl AsRef<[u8]>) -> Self {
        let grammar_id = grammar_id(grammar);
        let input: Box<[u8]> = input.as_ref().into();
        // SAFETY: `input` stays alive and unchanged until `drop` frees the
        // session.
        let raw = unsafe {
            entry(
                grammar_id,
                index,
                input.as_ptr().cast::<c_char>(),
                input.len(),
            )
        };
        assert!(!raw.is_null());
        Self { input, raw }
    }

    fn info(&self) -> &AntlrSessionInfo {
        // SAFETY: The session is live.
        unsafe { &*antlr_session_info(self.raw) }
    }

    fn root(&self) -> *const AntlrTreeNode {
        let info = self.info();
        assert_eq!(info.status, ANTLR_STATUS_OK, "{}", self.message());
        assert!(info.tokens.is_null(), "a parse session has no tokens");
        assert_eq!(info.token_count, 0);
        assert!(!info.root.is_null());
        info.root
    }

    fn tokens(&self) -> Vec<&AntlrToken> {
        let info = self.info();
        assert_eq!(info.status, ANTLR_STATUS_OK, "{}", self.message());
        assert!(info.root.is_null(), "a lex session has no tree");
        assert!(!info.tokens.is_null());
        assert!(info.token_count > 0);
        // SAFETY: A lex session with the OK status has `token_count` tokens.
        let tokens = unsafe { std::slice::from_raw_parts(info.tokens, info.token_count) };
        // SAFETY: The token pointers point into the live session.
        tokens.iter().map(|&token| unsafe { &*token }).collect()
    }

    /// Makes sure that the session failed with `status` and has no result.
    fn assert_failure(&self, status: i32) {
        let info = self.info();
        assert_eq!(info.status, status, "{}", self.message());
        assert!(info.root.is_null());
        assert!(info.tokens.is_null());
        assert_eq!(info.token_count, 0);
        assert!(!self.message().is_empty());
    }

    fn message(&self) -> &str {
        // SAFETY: The session is live.
        unsafe { self.info().message.as_str() }.unwrap_or_default()
    }

    fn errors(&self) -> Vec<(u8, u32, i32, String)> {
        let info = self.info();
        (0..info.syntax_error_count)
            .map(|index| {
                // SAFETY: The session is live and has `syntax_error_count` errors.
                let error = unsafe { &*info.syntax_errors.add(index) };
                (
                    error.origin,
                    error.line,
                    error.column,
                    text(error.message).to_owned(),
                )
            })
            .collect()
    }

    fn string_tree(&self, node: *const AntlrTreeNode) -> String {
        let mut len = 0;
        // SAFETY: `node` belongs to this live session.
        let raw = unsafe { antlr_node_to_string_tree(self.raw, node, &mut len) };
        assert!(!raw.is_null());
        // SAFETY: The string has `len` bytes of UTF-8.
        let tree =
            unsafe { std::str::from_utf8_unchecked(std::slice::from_raw_parts(raw.cast(), len)) }
                .to_owned();
        // SAFETY: The string came from `antlr_node_to_string_tree`.
        unsafe { antlr_string_free(raw, len) };
        tree
    }

    /// The text of `token`, from the input when the token slices it.
    fn token_text(&self, token: &AntlrToken) -> String {
        let info = self.info();
        if token.source == info.primary_source && token.token_type() != ANTLR_TOKEN_EOF {
            let start = usize::try_from(token.start).expect("input token");
            let end = usize::try_from(token.stop + 1).expect("input token");
            return String::from_utf8(self.input[start..end].to_vec()).expect("UTF-8");
        }
        let mut len = 0;
        // SAFETY: `token` belongs to this live session.
        let raw = unsafe { antlr_token_text_fallback(token, &mut len) };
        assert!(!raw.is_null());
        // SAFETY: The text has `len` bytes of UTF-8.
        unsafe { std::str::from_utf8_unchecked(std::slice::from_raw_parts(raw.cast(), len)) }
            .to_owned()
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        // SAFETY: The session is live, and nothing uses it after this call.
        unsafe { antlr_session_free(self.raw) };
    }
}

/// The symbolic name of the type of `token` (or its literal name when the
/// type has no symbolic name), or `EOF`.
fn token_name(grammar: &str, token: &AntlrToken) -> &'static str {
    let token_type = token.token_type();
    if token_type == ANTLR_TOKEN_EOF {
        return "EOF";
    }
    let info = grammar_info(grammar);
    let index = usize::try_from(token_type).expect("a grammar token type");
    // SAFETY: The name tables have their counts of entries.
    let (symbolic, literal) = unsafe { (info.symbolic_names_slice(), info.literal_names_slice()) };
    let name = |names: &[AntlrStr]| {
        // SAFETY: The name tables are static.
        names.get(index).and_then(|name| unsafe { name.as_str() })
    };
    name(symbolic)
        .or_else(|| name(literal))
        .expect("a named token type")
}

fn leaf_token<'a>(node: *const AntlrTreeNode) -> &'a AntlrToken {
    // SAFETY: The caller passes a live leaf node.
    assert!(!unsafe { AntlrTreeNode::is_rule(node) });
    // SAFETY: The leaf symbol points to a live token in the session.
    unsafe { &*AntlrTreeNode::leaf_symbol(node) }
}

fn leaves(node: *const AntlrTreeNode, out: &mut Vec<*const AntlrTreeNode>) {
    // SAFETY: `node` points to a live node in the session.
    if !unsafe { AntlrTreeNode::is_rule(node) } {
        out.push(node);
    } else {
        // SAFETY: `node` is a live rule node.
        for &child in unsafe { AntlrTreeNode::rule_children_slice(node) } {
            leaves(child, out);
        }
    }
}

#[test]
fn registry_names_and_describes_the_grammars() {
    for (id, name) in GRAMMAR_NAMES.iter().enumerate() {
        assert_eq!(grammar_id(name), i32::try_from(id).expect("small"));
    }
    assert_eq!(grammar_id("CSV"), -1);
    assert_eq!(grammar_id(""), -1);
    // SAFETY: A NULL name has no bytes to read.
    assert_eq!(unsafe { antlr_grammar_lookup(ptr::null(), 3) }, -1);
    // SAFETY: The grammar IDs are not valid.
    unsafe {
        assert!(antlr_grammar_info(-1).is_null());
        let past_last = i32::try_from(GRAMMAR_NAMES.len()).expect("small");
        assert!(antlr_grammar_info(past_last).is_null());
    }

    let csv = grammar_info("csv");
    assert_eq!(text(csv.name), "CSV");
    // SAFETY: The rules table has `rule_count` entries.
    let rules = unsafe { csv.rules_slice() };
    let names: Vec<&str> = rules.iter().map(|rule| text(rule.name)).collect();
    assert_eq!(names, ["csvFile", "hdr", "row", "field"]);
    // SAFETY: The name tables have their counts of entries.
    let symbolic = unsafe { csv.symbolic_names_slice() };
    // SAFETY: Absent views have a NULL pointer, present ones are static.
    assert_eq!(unsafe { symbolic[5].as_str() }, Some("TEXT"));
    assert_eq!(unsafe { symbolic[1].as_str() }, None);
    // SAFETY: See above.
    let literal = unsafe { csv.literal_names_slice() };
    assert_eq!(unsafe { literal[1].as_str() }, Some("','"));

    let labels = grammar_info("labels");
    // SAFETY: The rules table has `rule_count` entries.
    let e = &unsafe { labels.rules_slice() }[1];
    assert_eq!(text(e.name), "e");
    // SAFETY: The labels table has `alt_label_count` entries.
    let alt_labels: Vec<&str> = unsafe { e.alt_labels_slice() }
        .iter()
        .map(|label| text(*label))
        .collect();
    assert_eq!(
        alt_labels,
        ["add", "parens", "mult", "dec", "anID", "anInt", "inc"]
    );

    let keywords = grammar_info("keywords");
    // SAFETY: The rules table has `rule_count` entries.
    let rules = unsafe { keywords.rules_slice() };
    let entries: Vec<(&str, bool)> = rules
        .iter()
        .map(|rule| (text(rule.name), rule.is_entry))
        .collect();
    assert_eq!(
        entries,
        [
            ("from", true),
            ("statement", true),
            ("class", true),
            ("lambda", true),
            ("nested", false),
            ("boom", true),
        ]
    );
}

#[test]
fn csv_tree_reads_through_the_overlay() {
    let input = "a,b,c,d\nx\n";
    let session = Session::parse("csv", 0, input);
    assert!(session.errors().is_empty());
    let root = session.root();
    // SAFETY: `root` is a live rule node.
    assert_eq!(
        unsafe { AntlrTreeNode::node_tag(root) },
        ANTLR_NODE_TAG_FIRST_RULE
    );
    // SAFETY: The root is a rule node.
    assert!(unsafe { AntlrTreeNode::rule_body(root) }.parent.is_null());
    assert_eq!(
        session.string_tree(root),
        "(csvFile (hdr (row (field a) , (field b) , (field c) , (field d) \\n)) (row (field x) \\n))"
    );

    // SAFETY: `root` is a live rule node.
    let &[hdr, row] = (unsafe { AntlrTreeNode::rule_children_slice(root) }) else {
        panic!("csvFile has two children");
    };
    // SAFETY: `hdr` is a live rule node.
    let header_row = unsafe { AntlrTreeNode::rule_children_slice(hdr) }[0];
    // SAFETY: Both nodes are live rule nodes.
    let header_row_body = unsafe { AntlrTreeNode::rule_body(header_row) };
    let row_body = unsafe { AntlrTreeNode::rule_body(row) };
    assert!(ptr::eq(header_row_body.parent, hdr));
    assert_eq!(header_row_body.children.len, 8);
    assert_ne!(
        header_row_body.children.cap, 0,
        "the row spills its children"
    );
    assert_eq!(row_body.children.len, 2);
    assert_eq!(
        row_body.children.cap, 0,
        "the row keeps its children inline"
    );

    let mut leaf_nodes = Vec::new();
    leaves(root, &mut leaf_nodes);
    let texts: Vec<String> = leaf_nodes
        .iter()
        .map(|&leaf| session.token_text(leaf_token(leaf)))
        .collect();
    assert_eq!(texts, ["a", ",", "b", ",", "c", ",", "d", "\n", "x", "\n"]);
    for &leaf in &leaf_nodes {
        // SAFETY: `leaf` is a live leaf node.
        assert_eq!(
            unsafe { AntlrTreeNode::node_tag(leaf) },
            ANTLR_NODE_TAG_TERMINAL
        );
        assert_eq!(leaf_token(leaf).source, session.info().primary_source);
    }
}

#[test]
fn token_locations_count_code_points() {
    let input = "é,\"ü\"\nab,c\n";
    let session = Session::parse("csv", 0, input);
    let mut leaf_nodes = Vec::new();
    leaves(session.root(), &mut leaf_nodes);
    let locations: Vec<(String, u32, i32)> = leaf_nodes
        .iter()
        .map(|&leaf| {
            let token = leaf_token(leaf);
            let (mut line, mut column) = (0, 0);
            // SAFETY: The token belongs to a live session.
            assert!(unsafe { antlr_token_location(token, &mut line, &mut column) });
            (session.token_text(token), line, column)
        })
        .collect();
    assert_eq!(
        locations,
        [
            ("é".to_owned(), 1, 0),
            (",".to_owned(), 1, 1),
            ("\"ü\"".to_owned(), 1, 2),
            ("\n".to_owned(), 1, 5),
            ("ab".to_owned(), 2, 0),
            (",".to_owned(), 2, 2),
            ("c".to_owned(), 2, 3),
            ("\n".to_owned(), 2, 4),
        ]
    );
}

#[test]
fn recovery_keeps_error_nodes_and_conjured_tokens() {
    let session = Session::parse("labels", 0, "{ ( a + 1 }");
    let errors = session.errors();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].0, ANTLR_ERROR_ORIGIN_PARSER);
    assert_eq!(errors[0].3, "missing ')' at '}'");

    let root = session.root();
    let mut leaf_nodes = Vec::new();
    leaves(root, &mut leaf_nodes);
    let conjured: Vec<*const AntlrTreeNode> = leaf_nodes
        .iter()
        .copied()
        // SAFETY: Each leaf is a live node in the session.
        .filter(|&leaf| unsafe { AntlrTreeNode::node_tag(leaf) } == ANTLR_NODE_TAG_ERROR)
        .collect();
    let [missing] = conjured[..] else {
        panic!("one error node: {}", session.string_tree(root));
    };
    let token = leaf_token(missing);
    assert_ne!(token.source, session.info().primary_source);
    assert_eq!((token.start, token.stop, token.token_index), (-1, -1, -1));
    assert_eq!(session.token_text(token), "<missing ')'>");
    assert_eq!(
        session.string_tree(root),
        "(s { (blk (s (e ( (e (e a) + (e 1)) <missing ')'>))) })"
    );
}

#[test]
fn labeled_alternatives_set_the_label_tag() {
    let session = Session::parse("labels", 1, "1 + a * 2");
    let root = session.root();
    let labels = grammar_info("labels");
    // SAFETY: The rules table has `rule_count` entries.
    let e = &unsafe { labels.rules_slice() }[1];
    // SAFETY: The alt labels table has `alt_label_count` entries.
    let alt_labels = unsafe { e.alt_labels_slice() };
    let label = |node: *const AntlrTreeNode| {
        // SAFETY: `node` is a live rule node.
        let tag = usize::from(unsafe { AntlrTreeNode::label_tag(node) });
        text(alt_labels[tag])
    };
    assert_eq!(label(root), "add");
    // SAFETY: `root` is a live rule node.
    let operands = unsafe { AntlrTreeNode::rule_children_slice(root) };
    assert_eq!(label(operands[0]), "anInt");
    assert_eq!(label(operands[2]), "mult");
}

#[test]
fn lexer_errors_have_no_token() {
    let session = Session::parse("csv", 0, "a\n\"open\n");
    let errors = session.errors();
    assert_eq!(errors[0].0, ANTLR_ERROR_ORIGIN_LEXER, "{errors:?}");
    assert!(
        errors[0].3.starts_with("token recognition error at: "),
        "{errors:?}"
    );
}

#[test]
fn failures_report_a_status_and_a_message() {
    let session = Session::parse("keywords", 0, b"class \xff");
    session.assert_failure(ANTLR_STATUS_INVALID_UTF8);

    let session = Session::parse("keywords", 4, "x");
    session.assert_failure(ANTLR_STATUS_INVALID_RULE);
    assert_eq!(
        session.message(),
        "rule 4 of grammar KeywordsParser cannot start a parse"
    );

    let session = Session::parse("keywords", 99, "x");
    session.assert_failure(ANTLR_STATUS_INVALID_RULE);

    let session = Session::parse("missing", 0, "x");
    session.assert_failure(ANTLR_STATUS_INVALID_GRAMMAR);

    let session = Session::parse("keywords", 0, "class a boom");
    session.assert_failure(ANTLR_STATUS_FATAL);
    assert_eq!(session.message(), "the parser panicked: boom");

    let session = Session::parse("keywords", 0, "class !");
    session.assert_failure(ANTLR_STATUS_FATAL);
    assert_eq!(
        session.message(),
        "the parser panicked: crash",
        "antlr_parse reports a panic of a lexer action as a parser panic"
    );

    let session = Session::parse("keywords", 0, "class a lambda b");
    assert!(session.errors().is_empty());
    assert_eq!(
        session.string_tree(session.root()),
        "(from (statement (class class a)) (statement (lambda lambda (nested b))) <EOF>)"
    );
}

#[test]
fn empty_input_parses_to_the_eof_token() {
    let session = Session::parse("keywords", 0, "");
    assert!(session.errors().is_empty());
    let root = session.root();
    assert_eq!(session.string_tree(root), "(from <EOF>)");
    // SAFETY: `root` is a live rule node.
    let &[eof] = (unsafe { AntlrTreeNode::rule_children_slice(root) }) else {
        panic!("from has one child");
    };
    // SAFETY: `eof` is a live leaf node.
    assert_eq!(
        unsafe { AntlrTreeNode::node_tag(eof) },
        ANTLR_NODE_TAG_TERMINAL
    );
    let token = leaf_token(eof);
    assert_eq!(token.token_type(), ANTLR_TOKEN_EOF);
    assert_eq!(token.source, session.info().primary_source);
    assert_eq!((token.start, token.stop), (0, -1));
    assert_eq!(session.token_text(token), "<EOF>");
}

#[test]
fn tokens_with_the_eof_type_have_the_eof_text() {
    // The lexer gives `end` the EOF type, so the parse stops at it.
    let session = Session::parse("keywords", 0, "class a end lambda b");
    assert!(session.errors().is_empty());
    let root = session.root();
    assert_eq!(
        session.string_tree(root),
        "(from (statement (class class a)) <EOF>)"
    );
    // SAFETY: `root` is a live rule node.
    let end = leaf_token(unsafe { AntlrTreeNode::rule_children_slice(root) }[1]);
    assert_eq!(end.token_type(), ANTLR_TOKEN_EOF);
    assert_eq!(end.source, session.info().primary_source);
    assert_eq!((end.start, end.stop), (8, 10));
    assert_eq!(session.token_text(end), "<EOF>");
}

#[test]
fn null_pointers_are_ignored() {
    // SAFETY: The entry points accept NULL pointers.
    unsafe {
        antlr_session_free(ptr::null_mut());
        antlr_string_free(ptr::null_mut(), 0);
        assert!(antlr_session_info(ptr::null()).is_null());
        let (mut line, mut column, mut len) = (0, 0, 0);
        assert!(!antlr_token_location(ptr::null(), &mut line, &mut column));
        assert!(antlr_token_text_fallback(ptr::null(), &mut len).is_null());
    }
    let session = Session::parse("csv", 0, "a\nb\n");
    let mut leaf_nodes = Vec::new();
    leaves(session.root(), &mut leaf_nodes);
    let token = leaf_token(leaf_nodes[0]);
    let mut len = 0;
    // SAFETY: NULL pointers have no effect.
    unsafe {
        assert!(antlr_node_to_string_tree(ptr::null(), session.root(), &mut len).is_null());
        assert!(antlr_node_to_string_tree(session.raw, ptr::null(), &mut len).is_null());
        assert!(antlr_node_to_string_tree(session.raw, session.root(), ptr::null_mut()).is_null());
        let mut line = 0;
        assert!(!antlr_token_location(token, &mut line, ptr::null_mut()));
        assert!(antlr_token_text_fallback(token, ptr::null_mut()).is_null());
    }

    let csv = grammar_id("csv");
    // SAFETY: A NULL input is valid with length 0 and rejected otherwise.
    unsafe {
        let empty = antlr_parse(csv, 0, ptr::null(), 0);
        assert_eq!((*antlr_session_info(empty)).status, ANTLR_STATUS_OK);
        antlr_session_free(empty);
        let invalid = antlr_parse(csv, 0, ptr::null(), 1);
        assert_eq!(
            (*antlr_session_info(invalid)).status,
            ANTLR_STATUS_INVALID_INPUT
        );
        assert!(
            antlr_node_to_string_tree(invalid, session.root(), &mut len).is_null(),
            "a session without a parse tree formats no node"
        );
        antlr_session_free(invalid);
    }
}

#[test]
fn abi_version_matches_constant() {
    // SAFETY: `antlr_abi_version` has no preconditions.
    assert_eq!(unsafe { antlr_abi_version() }, ANTLR_ABI_VERSION);
}

#[test]
fn bundle_api_from_linked_resolves_and_runs() {
    // SAFETY: This test binary links `dbt_antlr_ffi_test_bundle`.
    let api = unsafe { BundleApi::from_linked() }.expect("linked bundle matches ABI version");
    let name = "csv";
    // SAFETY: `name` is readable.
    let id = unsafe { (api.grammar_lookup)(name.as_ptr().cast(), name.len()) };
    assert!(id >= 0);
    // SAFETY: `id` is a valid grammar ID.
    let info = unsafe { &*(api.grammar_info)(id) };
    // SAFETY: Static grammar descriptor is valid.
    unsafe { info.validate() }.expect("valid grammar descriptor");
    assert_eq!(text(info.name), "CSV");
    let input = "a,b\n";
    // SAFETY: `input` outlives the session.
    let raw = unsafe { (api.parse)(id, 0, input.as_ptr().cast(), input.len()) };
    assert!(!raw.is_null());
    // SAFETY: `raw` is a live session.
    let session_info = unsafe { &*(api.session_info)(raw) };
    assert_eq!(session_info.status, ANTLR_STATUS_OK);
    assert!(!session_info.root.is_null());
    // SAFETY: `raw` is a live session and nothing uses it after free.
    unsafe { (api.session_free)(raw) };
}

#[test]
fn concurrent_reads_and_parses_are_thread_safe() {
    let session = Session::parse("csv", 0, "α,β\nγ,δ\n");
    std::thread::scope(|scope| {
        for index in 0..4 {
            let shared = &session;
            scope.spawn(move || {
                let mut leaf_nodes = Vec::new();
                leaves(shared.root(), &mut leaf_nodes);
                let texts: Vec<_> = leaf_nodes
                    .iter()
                    .map(|&node| shared.token_text(leaf_token(node)))
                    .collect();
                assert_eq!(texts, ["α", ",", "β", "\n", "γ", ",", "δ", "\n"]);
                let (mut line, mut column) = (0, -1);
                // SAFETY: The token belongs to the live shared session.
                assert!(unsafe {
                    antlr_token_location(leaf_token(leaf_nodes[6]), &mut line, &mut column)
                });
                assert_eq!((line, column), (2, 2));
                assert_eq!(
                    shared.string_tree(shared.root()),
                    "(csvFile (hdr (row (field α) , (field β) \\n)) (row (field γ) , (field δ) \\n))"
                );

                let local = Session::parse("labels", 1, format!("{index} + a * 2"));
                assert_eq!(
                    local.string_tree(local.root()),
                    format!("(e (e {index}) + (e (e a) * (e 2)))")
                );
            });
        }
    });
    std::thread::spawn(move || drop(session))
        .join()
        .expect("cross-thread session drop succeeds");
}

/// The name, the text, and the channel of each token of a lex session.
fn lexed(session: &Session, grammar: &str) -> Vec<(&'static str, String, i32)> {
    session
        .tokens()
        .into_iter()
        .map(|token| {
            (
                token_name(grammar, token),
                session.token_text(token),
                token.channel(),
            )
        })
        .collect()
}

fn named(tokens: &[(&'static str, &str, i32)]) -> Vec<(&'static str, String, i32)> {
    tokens
        .iter()
        .map(|&(name, text, channel)| (name, text.to_owned(), channel))
        .collect()
}

const DEFAULT: i32 = ANTLR_TOKEN_DEFAULT_CHANNEL;
const HIDDEN: i32 = ANTLR_TOKEN_HIDDEN_CHANNEL;

#[test]
fn lex_gives_the_tokens_of_all_channels_in_order() {
    let input = "a, b\n";
    let session = Session::lex("csv", ANTLR_LEXER_DEFAULT_MODE, input);
    assert!(session.errors().is_empty());
    assert_eq!(
        lexed(&session, "csv"),
        named(&[
            ("TEXT", "a", DEFAULT),
            ("','", ",", DEFAULT),
            ("WS", " ", HIDDEN),
            ("TEXT", "b", DEFAULT),
            ("'\\n'", "\n", DEFAULT),
            ("EOF", "<EOF>", DEFAULT),
        ])
    );
    let tokens = session.tokens();
    for (index, token) in tokens.iter().enumerate() {
        assert_eq!(token.token_index, i32::try_from(index).expect("small"));
        assert_eq!(token.source, session.info().primary_source);
    }
    let spans: Vec<(i32, i32)> = tokens
        .iter()
        .map(|token| (token.start, token.stop))
        .collect();
    assert_eq!(spans, [(0, 0), (1, 1), (2, 2), (3, 3), (4, 4), (5, 4)]);
}

#[test]
fn lex_omits_skipped_tokens() {
    let session = Session::lex("labels", 0, "1 +\na");
    assert!(session.errors().is_empty());
    assert_eq!(
        lexed(&session, "labels"),
        named(&[
            ("INT", "1", DEFAULT),
            ("'+'", "+", DEFAULT),
            ("ID", "a", DEFAULT),
            ("EOF", "<EOF>", DEFAULT),
        ])
    );
    let indexes: Vec<i32> = session
        .tokens()
        .iter()
        .map(|token| token.token_index)
        .collect();
    assert_eq!(indexes, [0, 1, 2, 3]);
}

#[test]
fn lex_keeps_hidden_and_custom_channel_tokens() {
    let session = Session::lex("keywords", 0, "class // note\n#pragma x\nid");
    assert!(session.errors().is_empty());
    assert_eq!(
        lexed(&session, "keywords"),
        named(&[
            ("CLASS", "class", DEFAULT),
            ("COMMENT", "// note", HIDDEN),
            ("DIRECTIVE", "#pragma x", 2),
            ("ID", "id", DEFAULT),
            ("EOF", "<EOF>", DEFAULT),
        ])
    );
}

/// The name, the text, the start and stop offsets, and the line and column
/// of a token.
type Located = (&'static str, String, (i32, i32), (u32, i32));

#[test]
fn lex_spans_and_locations_of_multi_byte_text() {
    let session = Session::lex("keywords", 0, "\"héllo\"\nclass \"wörld\"");
    assert!(session.errors().is_empty());
    let tokens: Vec<Located> = session
        .tokens()
        .into_iter()
        .map(|token| {
            let (mut line, mut column) = (0, -1);
            // SAFETY: The token belongs to a live session.
            assert!(unsafe { antlr_token_location(token, &mut line, &mut column) });
            (
                token_name("keywords", token),
                session.token_text(token),
                (token.start, token.stop),
                (line, column),
            )
        })
        .collect();
    assert_eq!(
        tokens,
        [
            ("OPEN", "\"".to_owned(), (0, 0), (1, 0)),
            ("TEXT", "héllo".to_owned(), (1, 6), (1, 1)),
            ("CLOSE", "\"".to_owned(), (7, 7), (1, 6)),
            ("CLASS", "class".to_owned(), (9, 13), (2, 0)),
            ("OPEN", "\"".to_owned(), (15, 15), (2, 6)),
            ("TEXT", "wörld".to_owned(), (16, 21), (2, 7)),
            ("CLOSE", "\"".to_owned(), (22, 22), (2, 12)),
            ("EOF", "<EOF>".to_owned(), (23, 22), (2, 13)),
        ]
    );
}

#[test]
fn lex_text_fallback_gives_the_runtime_text() {
    // `end` has the EOF type, so the token list stops at it.
    let session = Session::lex("keywords", 0, "\"a\\\"b\" end lambda");
    assert!(session.errors().is_empty());
    assert_eq!(
        lexed(&session, "keywords"),
        named(&[
            ("OPEN", "\"", DEFAULT),
            ("TEXT", "a", DEFAULT),
            ("ESCAPE", "\"", DEFAULT),
            ("TEXT", "b", DEFAULT),
            ("CLOSE", "\"", DEFAULT),
            ("EOF", "<EOF>", DEFAULT),
        ])
    );
    let tokens = session.tokens();
    let escape = tokens[2];
    assert_ne!(
        escape.source,
        session.info().primary_source,
        "a token with replaced text does not slice the input"
    );
    assert_eq!((escape.start, escape.stop), (2, 3));
    let end = tokens[5];
    assert_eq!(end.source, session.info().primary_source);
    assert_eq!((end.start, end.stop), (7, 9));
}

#[test]
fn lex_of_empty_input_gives_the_eof_token() {
    let session = Session::lex("keywords", 0, "");
    assert!(session.errors().is_empty());
    assert!(!session.info().primary_source.is_null());
    let [eof] = session.tokens()[..] else {
        panic!("one token");
    };
    assert_eq!(eof.token_type(), ANTLR_TOKEN_EOF);
    assert_eq!(eof.source, session.info().primary_source);
    assert_eq!((eof.start, eof.stop, eof.token_index), (0, -1, 0));
    assert_eq!(session.token_text(eof), "<EOF>");
}

#[test]
fn lex_starts_in_the_given_mode() {
    let session = Session::lex("keywords", ANTLR_LEXER_DEFAULT_MODE, "a \"b c\" d");
    assert_eq!(
        lexed(&session, "keywords"),
        named(&[
            ("ID", "a", DEFAULT),
            ("OPEN", "\"", DEFAULT),
            ("TEXT", "b c", DEFAULT),
            ("CLOSE", "\"", DEFAULT),
            ("ID", "d", DEFAULT),
            ("EOF", "<EOF>", DEFAULT),
        ])
    );

    let session = Session::lex("keywords", 0, "class end");
    assert_eq!(
        lexed(&session, "keywords"),
        named(&[("CLASS", "class", DEFAULT), ("EOF", "<EOF>", DEFAULT)])
    );

    let session = Session::lex("keywords", 1, "class \\n end");
    assert!(session.errors().is_empty());
    assert_eq!(
        lexed(&session, "keywords"),
        named(&[
            ("TEXT", "class ", DEFAULT),
            ("ESCAPE", "n", DEFAULT),
            ("TEXT", " end", DEFAULT),
            ("EOF", "<EOF>", DEFAULT),
        ])
    );
}

#[test]
fn lex_rejects_modes_that_the_lexer_does_not_have() {
    for (grammar, mode) in [("keywords", 2), ("keywords", u32::MAX), ("csv", 1)] {
        let session = Session::lex(grammar, mode, "a");
        session.assert_failure(ANTLR_STATUS_INVALID_MODE);
        assert!(session.errors().is_empty(), "{grammar} {mode}");
    }
    assert_eq!(
        Session::lex("keywords", 2, "a").message(),
        "the lexer of grammar KeywordsParser has no mode 2"
    );
}

#[test]
fn lex_recovers_from_lexer_errors() {
    let session = Session::lex("keywords", 0, "class 1 a");
    assert_eq!(
        session.errors(),
        [(
            ANTLR_ERROR_ORIGIN_LEXER,
            1,
            6,
            "token recognition error at: '1'".to_owned()
        )]
    );
    // SAFETY: The session has one syntax error.
    let error = unsafe { &*session.info().syntax_errors };
    assert_eq!(
        (error.token_type, error.token_index, error.start, error.stop),
        (0, -1, 6, -1)
    );
    assert_eq!(
        lexed(&session, "keywords"),
        named(&[
            ("CLASS", "class", DEFAULT),
            ("ID", "a", DEFAULT),
            ("EOF", "<EOF>", DEFAULT),
        ])
    );
    let indexes: Vec<i32> = session
        .tokens()
        .iter()
        .map(|token| token.token_index)
        .collect();
    assert_eq!(indexes, [0, 1, 2]);
}

#[test]
fn lex_failures_report_a_status_and_a_message() {
    let session = Session::lex("keywords", 0, "class !");
    session.assert_failure(ANTLR_STATUS_FATAL);
    assert_eq!(session.message(), "the lexer panicked: crash");

    let session = Session::lex("keywords", 0, "boom");
    assert_eq!(
        lexed(&session, "keywords"),
        named(&[("BOOM", "boom", DEFAULT), ("EOF", "<EOF>", DEFAULT)]),
        "parser actions do not run"
    );

    Session::lex("missing", 0, "x").assert_failure(ANTLR_STATUS_INVALID_GRAMMAR);
    Session::lex("keywords", 0, b"class \xff").assert_failure(ANTLR_STATUS_INVALID_UTF8);

    let csv = grammar_id("csv");
    // SAFETY: A NULL input is valid with length 0 and rejected otherwise.
    unsafe {
        let empty = antlr_lex(csv, 0, ptr::null(), 0);
        let info = &*antlr_session_info(empty);
        assert_eq!(info.status, ANTLR_STATUS_OK);
        assert_eq!(info.token_count, 1);
        assert_eq!((&**info.tokens).token_type(), ANTLR_TOKEN_EOF);
        antlr_session_free(empty);
        let invalid = antlr_lex(csv, 0, ptr::null(), 1);
        let info = &*antlr_session_info(invalid);
        assert_eq!(info.status, ANTLR_STATUS_INVALID_INPUT);
        assert!(info.tokens.is_null());
        antlr_session_free(invalid);
    }
}

#[test]
fn lex_sessions_format_no_node() {
    let parsed = Session::parse("csv", 0, "a\n");
    let lexed = Session::lex("csv", 0, "a\n");
    assert_eq!(lexed.tokens().len(), 3);
    let mut len = 0;
    // SAFETY: A session without a parse tree does not read `node`.
    let tree = unsafe { antlr_node_to_string_tree(lexed.raw, parsed.root(), &mut len) };
    assert!(tree.is_null());
}

#[test]
fn concurrent_reads_and_lexes_are_thread_safe() {
    let session = Session::lex("keywords", 1, "α\\β\nγ");
    std::thread::scope(|scope| {
        for index in 0..4 {
            let shared = &session;
            scope.spawn(move || {
                let tokens = shared.tokens();
                let texts: Vec<String> = tokens
                    .iter()
                    .map(|token| shared.token_text(token))
                    .collect();
                assert_eq!(texts, ["α", "β", "\nγ", "<EOF>"]);
                let (mut line, mut column) = (0, -1);
                // SAFETY: The token belongs to the live shared session.
                assert!(unsafe { antlr_token_location(tokens[3], &mut line, &mut column) });
                assert_eq!((line, column), (2, 1));

                let local = Session::lex("labels", 0, format!("{index} + a"));
                let names: Vec<&str> = local
                    .tokens()
                    .into_iter()
                    .map(|token| token_name("labels", token))
                    .collect();
                assert_eq!(names, ["INT", "'+'", "ID", "EOF"]);
            });
        }
    });
    std::thread::spawn(move || drop(session))
        .join()
        .expect("cross-thread session drop succeeds");
}
