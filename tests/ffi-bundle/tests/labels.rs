//! Tests of the element labels of the C ABI (`AntlrRuleInfo::label_tables`).
//!
//! The tests read the labels in the same way as the static inline accessors
//! of `antlr.h` (`antlr_node_label_table`, `antlr_label_token`, and the
//! others).

use std::ffi::c_char;
use std::fmt::Write as _;
use std::mem::offset_of;

use dbt_antlr_ffi_test_bundle::GRAMMAR_NAMES;
use dbt_antlr_runtime::ffi::{
    ANTLR_LABEL_NO_RULE, ANTLR_LABEL_RULE, ANTLR_LABEL_RULE_LIST, ANTLR_LABEL_TOKEN,
    ANTLR_LABEL_TOKEN_LIST, ANTLR_STATUS_OK, ANTLR_TOKEN_EOF, AntlrGrammarInfo, AntlrLabelInfo,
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
    let info = unsafe { &*antlr_grammar_info(grammar_id(name)) };
    // SAFETY: The static grammar descriptor has valid pointers for its counts.
    unsafe { info.validate() }.expect("valid grammar descriptor");
    info
}

fn text(view: AntlrStr) -> &'static str {
    // SAFETY: The tests read only static views.
    unsafe { view.as_str() }.expect("present string")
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

    fn root(&self) -> *const AntlrTreeNode {
        let info = self.info();
        assert_eq!(info.status, ANTLR_STATUS_OK);
        assert!(!info.root.is_null());
        info.root
    }

    fn token_text(&self, token: &AntlrToken) -> String {
        let info = self.info();
        if token.source == info.primary_source && token.token_type() != ANTLR_TOKEN_EOF {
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
    fn describe(&self, grammar: &AntlrGrammarInfo, node: *const AntlrTreeNode) -> String {
        // SAFETY: `node` is a live rule node and `grammar` is valid.
        let rule_index = unsafe { AntlrTreeNode::rule_index(node) }.expect("rule node") as usize;
        let rule = &unsafe { grammar.rules_slice() }[rule_index];
        let mut description = text(rule.name).to_owned();
        // SAFETY: `node` is a live rule node and `rule` is valid.
        let label_tag = usize::from(unsafe { AntlrTreeNode::label_tag(node) });
        if let Some(&label) = unsafe { rule.alt_labels_slice() }.get(label_tag) {
            write!(description, "#{}", text(label)).expect("write to a string");
        }
        // SAFETY: `node` is a rule node of this live session.
        let body = unsafe { AntlrTreeNode::rule_body(node) };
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
        node: *const AntlrTreeNode,
        label: &AntlrLabelInfo,
        target: *const AntlrTreeNode,
    ) -> String {
        // SAFETY: `target` is a rule node of this live session.
        let target_rule = unsafe { AntlrTreeNode::rule_index(target) }.expect("rule node");
        assert_eq!(
            i32::try_from(target_rule).expect("small rule index"),
            label.target_rule,
            "the target of label {}",
            text(label.name),
        );
        // SAFETY: `target` is a rule node of this live session.
        let parent = unsafe { AntlrTreeNode::rule_body(target) }.parent;
        assert_eq!(parent, node, "the parent of label {}", text(label.name));
        self.describe(grammar, target)
    }

    /// A description of each rule node and its labels, in tree order.
    fn label_dump(&self, grammar_name: &str) -> String {
        let grammar = grammar_info(grammar_name);
        let mut dump = String::new();
        self.dump_node(grammar, self.root(), &mut dump);
        dump
    }

    fn dump_node(&self, grammar: &AntlrGrammarInfo, node: *const AntlrTreeNode, dump: &mut String) {
        // SAFETY: `node` is a live node of this session.
        if !unsafe { AntlrTreeNode::is_rule(node) } {
            // Confirm `node_label_table` returns `None` for leaf nodes.
            assert!(unsafe { grammar.node_label_table(node) }.is_none());
            return;
        }
        writeln!(dump, "{}", self.describe(grammar, node)).expect("write to a string");
        // SAFETY: `grammar` is valid and `node` is a live rule node.
        let table = unsafe { grammar.node_label_table(node) }.expect("rule node has label table");
        // SAFETY: `table` belongs to a validated grammar descriptor.
        for label in unsafe { table.labels_slice() } {
            let value = match label.kind {
                ANTLR_LABEL_TOKEN => {
                    // SAFETY: `label` belongs to `node`'s label table.
                    unsafe { AntlrTreeNode::label_token(node, label).as_ref() }
                        .map_or_else(|| "NULL".to_owned(), |token| self.token_text(token))
                }
                ANTLR_LABEL_RULE => {
                    // SAFETY: `label` belongs to `node`'s label table.
                    let target = unsafe { AntlrTreeNode::label_rule(node, label) };
                    if target.is_null() {
                        "NULL".to_owned()
                    } else {
                        self.rule_value(grammar, node, label, target)
                    }
                }
                ANTLR_LABEL_TOKEN_LIST => {
                    // SAFETY: `label` belongs to `node`'s label table.
                    let list = unsafe { AntlrTreeNode::label_list(node, label) };
                    let values: Vec<String> = (0..list.len)
                        .map(|index| {
                            // SAFETY: `index < list.len` and `label` is a token list.
                            let token =
                                unsafe { &*AntlrTreeNode::label_list_token(node, label, index) };
                            self.token_text(token)
                        })
                        .collect();
                    format!("[{}]", values.join(", "))
                }
                ANTLR_LABEL_RULE_LIST => {
                    // SAFETY: `label` belongs to `node`'s label table.
                    let list = unsafe { AntlrTreeNode::label_list(node, label) };
                    let values: Vec<String> = (0..list.len)
                        .map(|index| {
                            // SAFETY: `index < list.len` and `label` is a rule list.
                            let target =
                                unsafe { AntlrTreeNode::label_list_rule(node, label, index) };
                            self.rule_value(grammar, node, label, target)
                        })
                        .collect();
                    format!("[{}]", values.join(", "))
                }
                kind => panic!("unknown label kind {kind}"),
            };
            writeln!(dump, "  {} = {value}", text(label.name)).expect("write to a string");
        }
        // SAFETY: `node` is a live rule node.
        for &child in unsafe { AntlrTreeNode::rule_children_slice(node) } {
            self.dump_node(grammar, child, dump);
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
    // SAFETY: `grammar` is validated.
    let rules = unsafe { grammar.rules_slice() };
    let rule_names: Vec<&str> = rules.iter().map(|rule| text(rule.name)).collect();
    let mut dump = String::new();
    for rule in rules {
        // SAFETY: `rule` is validated.
        let alt_labels = unsafe { rule.alt_labels_slice() };
        let tables = unsafe { rule.label_tables_slice() };
        assert_eq!(tables.len(), alt_labels.len() + 1);
        for (index, table) in tables.iter().enumerate() {
            let context = alt_labels.get(index).map_or_else(
                || text(rule.name).to_owned(),
                |&label| format!("{}#{}", text(rule.name), text(label)),
            );
            write!(dump, "{context}:").expect("write to a string");
            // SAFETY: `table` is validated.
            for label in unsafe { table.labels_slice() } {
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
    // SAFETY: `grammar` is validated.
    let rules = unsafe { grammar.rules_slice() };
    let body_offset = u32::try_from(offset_of!(AntlrTreeNode, body)).expect("small");
    // SAFETY: `rules` is validated.
    let file_labels = unsafe { rules[0].label_tables_slice()[0].labels_slice() };
    // `item` has labeled alternatives: its context enum overlays the node.
    assert_eq!(text(file_labels[0].name), "items");
    assert_eq!(file_labels[0].target_offset, 0);
    // `expr` has no labeled alternatives: its context is the node body.
    // SAFETY: `rules` is validated.
    let assign_labels = unsafe { rules[1].label_tables_slice()[0].labels_slice() };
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
    // SAFETY: `grammar` is validated and `root` is a live rule node.
    let table = unsafe { grammar.node_label_table(root) }.expect("rule node has label table");
    let items = &unsafe { table.labels_slice() }[0];
    assert_eq!(text(items.name), "items");
    // SAFETY: `items` belongs to `root`'s label table.
    let list = unsafe { AntlrTreeNode::label_list(root, items) };
    assert_eq!(list.len, 4);
    assert_ne!(list.cap, 0);
    assert_eq!(unsafe { list.list_values_slice() }.len(), 4);

    let session = Session::parse("labelkinds", 0, "a = 1; b = 2; c = 3;");
    let root = session.root();
    // SAFETY: `grammar` is validated and `root` is a live rule node.
    let table = unsafe { grammar.node_label_table(root) }.expect("rule node has label table");
    let items = &unsafe { table.labels_slice() }[0];
    // SAFETY: `items` belongs to `root`'s label table.
    let list = unsafe { AntlrTreeNode::label_list(root, items) };
    assert_eq!(list.len, 3);
    assert_eq!(list.cap, 0);
    assert_eq!(unsafe { list.list_values_slice() }.len(), 3);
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
