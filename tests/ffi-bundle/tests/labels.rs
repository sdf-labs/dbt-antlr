//! Tests of the element labels of the C ABI (`AntlrRuleInfo::label_tables`).
//!
//! The tests read the labels in the same way as the static inline accessors
//! of `antlr.h` (`antlr_node_label_table`, `antlr_label_token`, and the
//! others).

use std::ffi::{c_char, c_void};
use std::fmt::Write as _;
use std::mem::offset_of;

use dbt_antlr_ffi_test_bundle::GRAMMAR_NAMES;
use dbt_antlr_runtime::ffi::{
    ANTLR_LABEL_NO_RULE, ANTLR_LABEL_RULE, ANTLR_LABEL_RULE_LIST, ANTLR_LABEL_TOKEN,
    ANTLR_LABEL_TOKEN_LIST, ANTLR_NODE_TAG_FIRST_RULE, ANTLR_STATUS_OK, ANTLR_TOKEN_EOF,
    ANTLR_TOKEN_TYPE_BITS, AntlrGrammarInfo, AntlrLabelInfo, AntlrListLabel, AntlrRuleInfo,
    AntlrSession, AntlrSessionInfo, AntlrStr, AntlrToken, AntlrTreeNode, antlr_grammar_info,
    antlr_grammar_lookup, antlr_parse, antlr_session_free, antlr_session_info,
    antlr_token_text_fallback,
};

fn grammar_id(name: &str) -> i32 {
    assert!(GRAMMAR_NAMES.contains(&name));
    // SAFETY: `name` is readable.
    unsafe { antlr_grammar_lookup(name.as_ptr().cast(), name.len()) }
}

fn grammar_info(name: &str) -> &'static AntlrGrammarInfo {
    // SAFETY: Grammar descriptions are static.
    unsafe { &*antlr_grammar_info(grammar_id(name)) }
}

fn text(view: AntlrStr) -> &'static str {
    // SAFETY: The tests read only static views.
    unsafe { view.as_str() }.expect("present string")
}

fn rules(grammar: &AntlrGrammarInfo) -> &[AntlrRuleInfo] {
    // SAFETY: The rules table has `rule_count` entries.
    unsafe { std::slice::from_raw_parts(grammar.rules, grammar.rule_count as usize) }
}

fn alt_labels(rule: &AntlrRuleInfo) -> Vec<&'static str> {
    // SAFETY: The table has `alt_label_count` entries.
    let labels =
        unsafe { std::slice::from_raw_parts(rule.alt_labels, rule.alt_label_count as usize) };
    labels.iter().map(|label| text(*label)).collect()
}

/// The label tables of `rule`: one for each alternative label, then one for
/// the nodes without an alternative label.
fn label_tables(rule: &AntlrRuleInfo) -> Vec<&[AntlrLabelInfo]> {
    // SAFETY: The table has `alt_label_count + 1` entries.
    let tables =
        unsafe { std::slice::from_raw_parts(rule.label_tables, rule.alt_label_count as usize + 1) };
    tables
        .iter()
        // SAFETY: Each table has `label_count` labels.
        .map(|table| unsafe {
            std::slice::from_raw_parts(table.labels, table.label_count as usize)
        })
        .collect()
}

/// `antlr_node_label_table`.
fn node_labels<'g>(grammar: &'g AntlrGrammarInfo, node: &AntlrTreeNode) -> &'g [AntlrLabelInfo] {
    let rule = &rules(grammar)[usize::from(node.node_tag - ANTLR_NODE_TAG_FIRST_RULE)];
    label_tables(rule)[usize::from(node.label_tag)]
}

/// A pointer to the field of `label` in `node`.
fn field<T>(node: &AntlrTreeNode, label: &AntlrLabelInfo) -> *const T {
    // SAFETY: The label table of the node gives an offset inside the node.
    unsafe {
        std::ptr::from_ref(node)
            .cast::<u8>()
            .add(label.offset as usize)
            .cast()
    }
}

/// `antlr_label_token`.
fn label_token<'n>(node: &'n AntlrTreeNode, label: &AntlrLabelInfo) -> Option<&'n AntlrToken> {
    assert_eq!(label.kind, ANTLR_LABEL_TOKEN);
    // SAFETY: The field holds a token pointer or NULL.
    unsafe { field::<*const AntlrToken>(node, label).read().as_ref() }
}

/// Converts the value of a rule label field to its node.
fn rule_node<'n>(value: *const c_void, label: &AntlrLabelInfo) -> &'n AntlrTreeNode {
    // SAFETY: The value points `target_offset` bytes into a live node.
    unsafe { &*value.cast::<u8>().sub(label.target_offset as usize).cast() }
}

/// `antlr_label_rule`.
fn label_rule<'n>(node: &'n AntlrTreeNode, label: &AntlrLabelInfo) -> Option<&'n AntlrTreeNode> {
    assert_eq!(label.kind, ANTLR_LABEL_RULE);
    // SAFETY: The field holds a pointer into a node, or NULL.
    let value = unsafe { field::<*const c_void>(node, label).read() };
    (!value.is_null()).then(|| rule_node(value, label))
}

/// `antlr_label_list`.
fn label_list<'n>(node: &'n AntlrTreeNode, label: &AntlrLabelInfo) -> &'n AntlrListLabel {
    assert!(label.kind == ANTLR_LABEL_TOKEN_LIST || label.kind == ANTLR_LABEL_RULE_LIST);
    // SAFETY: The field is a list.
    unsafe { &*field::<AntlrListLabel>(node, label) }
}

/// The values of a list label (`antlr_label_list_value`).
fn list_values(list: &AntlrListLabel) -> &[*const c_void] {
    let values = if list.cap == 0 {
        // SAFETY: `cap == 0` selects the inline slots.
        unsafe { list.storage.inline_slots.as_ptr() }
    } else {
        // SAFETY: `cap != 0` selects the spilled array.
        unsafe { list.storage.spilled }
    };
    // SAFETY: The list has `len` values.
    unsafe { std::slice::from_raw_parts(values, list.len as usize) }
}

/// A parse session that frees itself.
struct Session {
    input: Box<[u8]>,
    raw: *mut AntlrSession,
}

impl Session {
    fn parse(grammar: &str, rule_index: u32, input: &str) -> Self {
        let input: Box<[u8]> = input.as_bytes().into();
        // SAFETY: `input` stays alive and unchanged until `drop` frees the
        // session.
        let raw = unsafe {
            antlr_parse(
                grammar_id(grammar),
                rule_index,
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

    fn root(&self) -> &AntlrTreeNode {
        let info = self.info();
        assert_eq!(info.status, ANTLR_STATUS_OK);
        // SAFETY: A session with the OK status has a root.
        unsafe { &*info.root }
    }

    fn token_text(&self, token: &AntlrToken) -> String {
        let info = self.info();
        let shift = 32 - ANTLR_TOKEN_TYPE_BITS;
        let token_type = (token.type_and_channel << shift) >> shift;
        if token.source == info.primary_source && token_type != ANTLR_TOKEN_EOF {
            let start = usize::try_from(token.start).expect("input token");
            let end = usize::try_from(token.stop + 1).expect("input token");
            return format!("'{}'", String::from_utf8_lossy(&self.input[start..end]));
        }
        let mut len = 0;
        // SAFETY: `token` belongs to this live session.
        let raw = unsafe { antlr_token_text_fallback(token, &mut len) };
        assert!(!raw.is_null());
        // SAFETY: The text has `len` bytes of UTF-8.
        let fallback = unsafe { std::slice::from_raw_parts(raw.cast::<u8>(), len) };
        String::from_utf8_lossy(fallback).into_owned()
    }

    /// The rule name, the alternative label, and the input text of a rule
    /// node, for example `item#assign "a = 1"`.
    fn describe(&self, grammar: &AntlrGrammarInfo, node: &AntlrTreeNode) -> String {
        let rule = &rules(grammar)[usize::from(node.node_tag - ANTLR_NODE_TAG_FIRST_RULE)];
        let mut description = text(rule.name).to_owned();
        if let Some(label) = alt_labels(rule).get(usize::from(node.label_tag)) {
            write!(description, "#{label}").expect("write to a string");
        }
        // SAFETY: `node` is a rule node of this live session.
        let body = unsafe { node.body.rule };
        // SAFETY: The start and stop tokens of a rule node are NULL or live.
        let (start, stop) = unsafe { (body.start.as_ref(), body.stop.as_ref()) };
        let span = match (start, stop) {
            (Some(start), Some(stop)) if start.start >= 0 && stop.stop >= start.start => {
                let start = usize::try_from(start.start).expect("input offset");
                let end = usize::try_from(stop.stop + 1).expect("input offset");
                String::from_utf8_lossy(&self.input[start..end]).into_owned()
            }
            _ => String::new(),
        };
        format!("{description} {span:?}")
    }

    /// Checks the value of a rule label, and describes it.
    fn rule_value(
        &self,
        grammar: &AntlrGrammarInfo,
        node: &AntlrTreeNode,
        label: &AntlrLabelInfo,
        target: &AntlrTreeNode,
    ) -> String {
        assert_eq!(
            i32::from(target.node_tag - ANTLR_NODE_TAG_FIRST_RULE),
            label.target_rule,
            "the target of label {}",
            text(label.name),
        );
        // SAFETY: `target` is a rule node of this live session.
        let parent = unsafe { target.body.rule.parent };
        assert_eq!(
            parent,
            std::ptr::from_ref(node),
            "the parent of label {}",
            text(label.name)
        );
        self.describe(grammar, target)
    }

    /// A description of each rule node and its labels, in tree order.
    fn label_dump(&self, grammar_name: &str) -> String {
        let grammar = grammar_info(grammar_name);
        let mut dump = String::new();
        self.dump_node(grammar, self.root(), &mut dump);
        dump
    }

    fn dump_node(&self, grammar: &AntlrGrammarInfo, node: &AntlrTreeNode, dump: &mut String) {
        if node.node_tag < ANTLR_NODE_TAG_FIRST_RULE {
            return;
        }
        writeln!(dump, "{}", self.describe(grammar, node)).expect("write to a string");
        for label in node_labels(grammar, node) {
            let value = match label.kind {
                ANTLR_LABEL_TOKEN => label_token(node, label)
                    .map_or_else(|| "NULL".to_owned(), |token| self.token_text(token)),
                ANTLR_LABEL_RULE => label_rule(node, label).map_or_else(
                    || "NULL".to_owned(),
                    |target| self.rule_value(grammar, node, label, target),
                ),
                ANTLR_LABEL_TOKEN_LIST => {
                    let values: Vec<String> = list_values(label_list(node, label))
                        .iter()
                        // SAFETY: The values of a token list are live tokens.
                        .map(|&value| self.token_text(unsafe { &*value.cast::<AntlrToken>() }))
                        .collect();
                    format!("[{}]", values.join(", "))
                }
                ANTLR_LABEL_RULE_LIST => {
                    let values: Vec<String> = list_values(label_list(node, label))
                        .iter()
                        .map(|&value| {
                            self.rule_value(grammar, node, label, rule_node(value, label))
                        })
                        .collect();
                    format!("[{}]", values.join(", "))
                }
                kind => panic!("unknown label kind {kind}"),
            };
            writeln!(dump, "  {} = {value}", text(label.name)).expect("write to a string");
        }
        // SAFETY: `node` is a rule node of this live session.
        let children = unsafe { node.body.rule.children };
        let slots = if children.cap == 0 {
            // SAFETY: `cap == 0` selects the inline slots.
            unsafe { children.storage.inline_slots.as_ptr() }
        } else {
            // SAFETY: `cap != 0` selects the spilled array.
            unsafe { children.storage.spilled }
        };
        for index in 0..children.len as usize {
            // SAFETY: The array has `len` live children.
            self.dump_node(grammar, unsafe { &**slots.add(index) }, dump);
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        // SAFETY: The session is live, and nothing uses it after this call.
        unsafe { antlr_session_free(self.raw) };
    }
}

/// A description of all label tables of a grammar.
fn table_dump(grammar_name: &str) -> String {
    let grammar = grammar_info(grammar_name);
    let rule_names: Vec<&str> = rules(grammar).iter().map(|rule| text(rule.name)).collect();
    let mut dump = String::new();
    for rule in rules(grammar) {
        let alt_labels = alt_labels(rule);
        let tables = label_tables(rule);
        assert_eq!(tables.len(), alt_labels.len() + 1);
        for (index, table) in tables.iter().enumerate() {
            let context = alt_labels.get(index).map_or_else(
                || text(rule.name).to_owned(),
                |label| format!("{}#{label}", text(rule.name)),
            );
            write!(dump, "{context}:").expect("write to a string");
            for label in *table {
                let kind = match label.kind {
                    ANTLR_LABEL_TOKEN => "token",
                    ANTLR_LABEL_TOKEN_LIST => "token list",
                    ANTLR_LABEL_RULE => "rule",
                    ANTLR_LABEL_RULE_LIST => "rule list",
                    kind => panic!("unknown label kind {kind}"),
                };
                write!(dump, " {} ({kind}", text(label.name)).expect("write to a string");
                if label.target_rule == ANTLR_LABEL_NO_RULE {
                    assert_eq!(label.target_offset, 0);
                } else {
                    let target = usize::try_from(label.target_rule).expect("a rule index");
                    let target = rule_names[target];
                    write!(dump, " {target}").expect("write to a string");
                }
                write!(dump, ")").expect("write to a string");
            }
            writeln!(dump).expect("write to a string");
        }
    }
    dump
}

#[test]
fn label_tables_hold_only_the_labels_of_the_grammar() {
    insta::assert_snapshot!("labelkinds_tables", table_dump("labelkinds"));
    insta::assert_snapshot!("labels_tables", table_dump("labels"));
}

#[test]
fn rule_labels_point_into_the_target_node() {
    let grammar = grammar_info("labelkinds");
    let rules = rules(grammar);
    let body_offset = u32::try_from(offset_of!(AntlrTreeNode, body)).expect("small");
    let file_labels = label_tables(&rules[0])[0];
    // `item` has labeled alternatives: its context enum overlays the node.
    assert_eq!(text(file_labels[0].name), "items");
    assert_eq!(file_labels[0].target_offset, 0);
    // `expr` has no labeled alternatives: its context is the node body.
    let assign_labels = label_tables(&rules[1])[0];
    assert_eq!(text(assign_labels[1].name), "value");
    assert_eq!(assign_labels[1].target_offset, body_offset);
}

#[test]
fn labels_read_the_values_of_the_parse() {
    let input = "a = 1 * 2 + 3;\n\
                 p, q, r, s, t : u;\n\
                 + - + - + (4);\n\
                 ! x y z w v;\n\
                 call f;\n\
                 opt;\n\
                 opt g 5;\n\
                 ? ? ? ?;\n\
                 % a ; 7;\n";
    let session = Session::parse("labelkinds", 0, input);
    assert_eq!(session.info().syntax_error_count, 0);
    insta::assert_snapshot!("labelkinds_parse", session.label_dump("labelkinds"));

    let session = Session::parse("labels", 1, "1 + a * (2)");
    assert_eq!(session.info().syntax_error_count, 0);
    insta::assert_snapshot!("labels_parse", session.label_dump("labels"));
}

#[test]
fn list_labels_spill_out_of_the_node() {
    let session = Session::parse("labelkinds", 0, "a = 1; b = 2; c = 3; d = 4;");
    let grammar = grammar_info("labelkinds");
    let root = session.root();
    let items = &node_labels(grammar, root)[0];
    assert_eq!(text(items.name), "items");
    let list = label_list(root, items);
    assert_eq!(list.len, 4);
    assert_ne!(list.cap, 0);

    let session = Session::parse("labelkinds", 0, "a = 1; b = 2; c = 3;");
    let root = session.root();
    let list = label_list(root, &node_labels(grammar, root)[0]);
    assert_eq!(list.len, 3);
    assert_eq!(list.cap, 0);
}

#[test]
fn labels_after_error_recovery() {
    // The first item has no viable alternative, so its context has no
    // alternative label and no labels. The parser conjures the missing `ID`
    // of the `name` label in the second item.
    let session = Session::parse("labelkinds", 0, "= 1; call ;");
    assert_eq!(session.info().syntax_error_count, 2);
    insta::assert_snapshot!("labelkinds_recovery", session.label_dump("labelkinds"));
}
