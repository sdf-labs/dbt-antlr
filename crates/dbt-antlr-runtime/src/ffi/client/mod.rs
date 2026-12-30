//! Safe, zero-copy Rust client API over the `dbt_antlr_runtime::ffi` C ABI.
//!
//! A [`GrammarBundle`] loads a native grammar bundle from linked symbols, a
//! shared library (`ffi-dlopen`), or a [`BundleApi`](crate::ffi::BundleApi).
//! Each requested [`Grammar`] descriptor is validated once and cached for
//! [`ParseSession`] and [`LexSession`] calls.
//!
//! All [`Tree`], [`Token`], [`TokenList`], and element-label views borrow
//! directly from the active session arena with no copies and no per-node atomic
//! operations.

mod bundle;
mod error;
mod expected;
mod grammar;
mod labels;
mod session;
mod token;
mod tree;
mod typed;

pub use bundle::GrammarBundle;
pub use error::{
    BoxedLoaderError, ErrorOrigin, GrammarError, GrammarInfoError, LoadError, ParseError,
    SyntaxDiagnostic,
};
pub use expected::{BindError, ExpectedGrammar, ExpectedLabel, ExpectedLexer, ExpectedRule};
pub use grammar::{Grammar, LabelInfo, LabelKind, LabelTableInfo, RuleInfo};
pub use labels::{LabelRules, LabelRulesIter, LabelTokens, LabelTokensIter, LabelValue};
pub use session::{LexSession, ParseSession};
pub use token::{Token, TokenList, TokenListIter};
pub use tree::{
    Children, ErrorNode, FromRuleTree, LabelsIter, NodeKind, NodeView, RuleChildrenIter, RuleNode,
    TerminalNode, TokensByTypeIter, Tree,
};
pub use typed::{
    check_alt_tree, check_rule_tree, NodeConversionError, TypedNode, TypedParseSession, TypedRule,
};

#[cfg(test)]
mod tests {
    use std::ffi::{c_char, c_void};
    use std::mem::offset_of;
    use std::ptr;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use std::thread;

    use super::*;
    use crate::ffi::grammar::{
        AntlrGrammarInfo, AntlrLabelInfo, AntlrLabelTable, AntlrRuleInfo, AntlrStr,
        ANTLR_LABEL_NO_RULE, ANTLR_LABEL_RULE, ANTLR_LABEL_RULE_LIST, ANTLR_LABEL_TOKEN,
        ANTLR_LABEL_TOKEN_LIST,
    };
    use crate::ffi::overlay::{
        AntlrChildrenStore, AntlrLeafBody, AntlrListLabel, AntlrListLabelStore, AntlrNodeBody,
        AntlrNodeChildren, AntlrRuleBody, AntlrToken, AntlrTreeNode, ANTLR_ABI_VERSION,
        ANTLR_LEXER_DEFAULT_MODE, ANTLR_NODE_TAG_FIRST_RULE, ANTLR_NODE_TAG_TERMINAL,
        ANTLR_TOKEN_DEFAULT_CHANNEL, ANTLR_TOKEN_EOF, ANTLR_TOKEN_TYPE_BITS,
    };
    use crate::ffi::session::{AntlrSession, AntlrSessionInfo, ANTLR_STATUS_OK};
    use crate::ffi::BundleApi;

    #[repr(C)]
    struct SyntheticRuleNode {
        header: AntlrTreeNode,
        tok_label: *const AntlrToken,
        tok_list: AntlrListLabel,
        rule_label: *const c_void,
        rule_list: AntlrListLabel,
    }

    struct SyntheticSession {
        info: AntlrSessionInfo,
        // Keep backing allocations via raw pointers (`Box::into_raw`) so moving
        // them into `SyntheticSession` never retags as Unique under Tree Borrows.
        input_ptr: *const u8,
        input_len: usize,
        root: *mut SyntheticRuleNode,
        child: *mut SyntheticRuleNode,
        leaf: *mut AntlrTreeNode,
        tok: *mut AntlrToken,
        eof: *mut AntlrToken,
        lex_tokens: *mut [*const AntlrToken],
        primary: *mut u8,
    }

    const fn pack(token_type: i32, channel: i32) -> i32 {
        let mask = (1u32 << ANTLR_TOKEN_TYPE_BITS) - 1;
        (((token_type as u32) & mask) | ((channel as u32) << ANTLR_TOKEN_TYPE_BITS)) as i32
    }

    static RULE_LABELS: [AntlrLabelInfo; 4] = [
        AntlrLabelInfo {
            name: AntlrStr::new("tok"),
            kind: ANTLR_LABEL_TOKEN,
            offset: offset_of!(SyntheticRuleNode, tok_label) as u32,
            target_rule: ANTLR_LABEL_NO_RULE,
            target_offset: 0,
        },
        AntlrLabelInfo {
            name: AntlrStr::new("toks"),
            kind: ANTLR_LABEL_TOKEN_LIST,
            offset: offset_of!(SyntheticRuleNode, tok_list) as u32,
            target_rule: ANTLR_LABEL_NO_RULE,
            target_offset: 0,
        },
        AntlrLabelInfo {
            name: AntlrStr::new("sub"),
            kind: ANTLR_LABEL_RULE,
            offset: offset_of!(SyntheticRuleNode, rule_label) as u32,
            target_rule: 0,
            target_offset: 0,
        },
        AntlrLabelInfo {
            name: AntlrStr::new("subs"),
            kind: ANTLR_LABEL_RULE_LIST,
            offset: offset_of!(SyntheticRuleNode, rule_list) as u32,
            target_rule: 0,
            target_offset: 0,
        },
    ];

    static LABEL_TABLES: [AntlrLabelTable; 1] = [AntlrLabelTable {
        labels: RULE_LABELS.as_ptr(),
        label_count: 4,
    }];

    static RULES: [AntlrRuleInfo; 1] = [AntlrRuleInfo {
        name: AntlrStr::new("root"),
        alt_labels: ptr::null(),
        alt_label_count: 0,
        is_entry: true,
        label_tables: LABEL_TABLES.as_ptr(),
    }];

    static SYMBOLIC_NAMES: [AntlrStr; 2] = [AntlrStr::NONE, AntlrStr::new("WORD")];
    static LITERAL_NAMES: [AntlrStr; 2] = [AntlrStr::NONE, AntlrStr::NONE];

    static GRAMMAR_INFO: AntlrGrammarInfo = AntlrGrammarInfo {
        name: AntlrStr::new("SynthParser"),
        rules: RULES.as_ptr(),
        rule_count: 1,
        literal_names: LITERAL_NAMES.as_ptr(),
        literal_name_count: 2,
        symbolic_names: SYMBOLIC_NAMES.as_ptr(),
        symbolic_name_count: 2,
    };

    unsafe extern "C" fn fake_abi_version() -> u32 {
        ANTLR_ABI_VERSION
    }

    unsafe extern "C" fn fake_grammar_lookup(name: *const c_char, name_len: usize) -> i32 {
        let bytes = unsafe { std::slice::from_raw_parts(name.cast::<u8>(), name_len) };
        if bytes == b"synth" {
            0
        } else {
            -1
        }
    }

    unsafe extern "C" fn fake_grammar_info(id: i32) -> *const AntlrGrammarInfo {
        if id == 0 {
            ptr::from_ref(&GRAMMAR_INFO)
        } else {
            ptr::null()
        }
    }

    unsafe fn build_synthetic(
        input: *const c_char,
        input_len: usize,
        is_lex: bool,
        stop_past_end: bool,
    ) -> *mut AntlrSession {
        let primary = Box::into_raw(Box::new(0u8));
        let primary_ptr: *const c_void = primary.cast();
        let stop = if stop_past_end {
            input_len as i32
        } else if input_len == 0 {
            -1
        } else {
            (input_len - 1) as i32
        };
        let tok = Box::into_raw(Box::new(AntlrToken {
            source: primary_ptr,
            type_and_channel: pack(1, ANTLR_TOKEN_DEFAULT_CHANNEL),
            start: 0,
            stop,
            token_index: 0,
        }));
        let eof = Box::into_raw(Box::new(AntlrToken {
            source: primary_ptr,
            type_and_channel: pack(ANTLR_TOKEN_EOF, ANTLR_TOKEN_DEFAULT_CHANNEL),
            start: input_len as i32,
            stop: input_len as i32 - 1,
            token_index: 1,
        }));
        let tok_ptr: *const AntlrToken = tok.cast_const();
        let eof_ptr: *const AntlrToken = eof.cast_const();

        let leaf = Box::into_raw(Box::new(AntlrTreeNode {
            label_tag: 0,
            node_tag: ANTLR_NODE_TAG_TERMINAL,
            invoking_state: -1,
            body: AntlrNodeBody {
                leaf: AntlrLeafBody { symbol: tok_ptr },
            },
        }));
        let leaf_ptr: *const AntlrTreeNode = leaf.cast_const();

        let child = Box::into_raw(Box::new(SyntheticRuleNode {
            header: AntlrTreeNode {
                label_tag: 0,
                node_tag: ANTLR_NODE_TAG_FIRST_RULE,
                invoking_state: 1,
                body: AntlrNodeBody {
                    rule: AntlrRuleBody {
                        start: tok_ptr,
                        stop: tok_ptr,
                        children: AntlrNodeChildren {
                            len: 1,
                            cap: 0,
                            storage: AntlrChildrenStore {
                                inline_slots: [leaf_ptr, ptr::null(), ptr::null()],
                            },
                        },
                        parent: ptr::null(),
                    },
                },
            },
            tok_label: tok_ptr,
            tok_list: AntlrListLabel {
                len: 1,
                cap: 0,
                storage: AntlrListLabelStore {
                    inline_slots: [tok_ptr.cast(), ptr::null(), ptr::null()],
                },
            },
            rule_label: ptr::null(),
            rule_list: AntlrListLabel {
                len: 0,
                cap: 0,
                storage: AntlrListLabelStore {
                    inline_slots: [ptr::null(); 3],
                },
            },
        }));
        let child_ptr: *const AntlrTreeNode = child.cast::<AntlrTreeNode>().cast_const();

        let root = Box::into_raw(Box::new(SyntheticRuleNode {
            header: AntlrTreeNode {
                label_tag: 0,
                node_tag: ANTLR_NODE_TAG_FIRST_RULE,
                invoking_state: 0,
                body: AntlrNodeBody {
                    rule: AntlrRuleBody {
                        start: tok_ptr,
                        stop: tok_ptr,
                        children: AntlrNodeChildren {
                            len: 1,
                            cap: 0,
                            storage: AntlrChildrenStore {
                                inline_slots: [child_ptr, ptr::null(), ptr::null()],
                            },
                        },
                        parent: ptr::null(),
                    },
                },
            },
            tok_label: tok_ptr,
            tok_list: AntlrListLabel {
                len: 1,
                cap: 0,
                storage: AntlrListLabelStore {
                    inline_slots: [tok_ptr.cast(), ptr::null(), ptr::null()],
                },
            },
            rule_label: child_ptr.cast(),
            rule_list: AntlrListLabel {
                len: 1,
                cap: 0,
                storage: AntlrListLabelStore {
                    inline_slots: [child_ptr.cast(), ptr::null(), ptr::null()],
                },
            },
        }));
        let root_ptr: *const AntlrTreeNode = root.cast::<AntlrTreeNode>().cast_const();
        // Write `parent` through the raw mutable pointer `child` before any
        // shared reference to `child` exists.
        unsafe {
            (&raw mut (*child).header.body.rule.parent).write(root_ptr);
        }

        let lex_tokens = Box::into_raw(Box::new([tok_ptr, eof_ptr]) as Box<[*const AntlrToken]>);
        let info = AntlrSessionInfo {
            status: ANTLR_STATUS_OK,
            root: if is_lex { ptr::null() } else { root_ptr },
            tokens: if is_lex {
                lex_tokens.cast::<*const AntlrToken>().cast_const()
            } else {
                ptr::null()
            },
            token_count: if is_lex { 2 } else { 0 },
            primary_source: primary_ptr,
            syntax_errors: ptr::null(),
            syntax_error_count: 0,
            message: AntlrStr::NONE,
        };
        let session = Box::new(SyntheticSession {
            info,
            input_ptr: input.cast::<u8>(),
            input_len,
            root,
            child,
            leaf,
            tok,
            eof,
            lex_tokens,
            primary,
        });
        Box::into_raw(session).cast::<AntlrSession>()
    }

    unsafe extern "C" fn fake_parse(
        _grammar_id: i32,
        _rule_index: u32,
        input: *const c_char,
        input_len: usize,
    ) -> *mut AntlrSession {
        unsafe { build_synthetic(input, input_len, false, false) }
    }

    unsafe extern "C" fn fake_lex(
        _grammar_id: i32,
        mode: u32,
        input: *const c_char,
        input_len: usize,
    ) -> *mut AntlrSession {
        unsafe { build_synthetic(input, input_len, true, mode == 1) }
    }

    unsafe extern "C" fn fake_session_info(
        session: *const AntlrSession,
    ) -> *const AntlrSessionInfo {
        let s = unsafe { &*session.cast::<SyntheticSession>() };
        ptr::from_ref(&s.info)
    }

    unsafe extern "C" fn fake_session_free(session: *mut AntlrSession) {
        if session.is_null() {
            return;
        }
        let boxed = unsafe { Box::from_raw(session.cast::<SyntheticSession>()) };
        // Read the borrowed input bytes during `antlr_session_free` to prove
        // under Miri Tree Borrows + Strict Provenance that `InputStorage::Owned`
        // is still valid and not invalidated by moving `ParseSession`/`LexSession`.
        if boxed.input_len > 0 {
            let slice = unsafe { std::slice::from_raw_parts(boxed.input_ptr, boxed.input_len) };
            assert!(!slice.is_empty());
        }
        unsafe {
            drop(Box::from_raw(boxed.root));
            drop(Box::from_raw(boxed.child));
            drop(Box::from_raw(boxed.leaf));
            drop(Box::from_raw(boxed.tok));
            drop(Box::from_raw(boxed.eof));
            drop(Box::from_raw(boxed.lex_tokens));
            drop(Box::from_raw(boxed.primary));
        }
    }

    unsafe extern "C" fn fake_node_to_string_tree(
        _session: *const AntlrSession,
        _node: *const AntlrTreeNode,
        out_len: *mut usize,
    ) -> *mut c_char {
        let s = "(root)".to_owned().into_boxed_str();
        let len = s.len();
        let ptr = Box::into_raw(s).cast::<c_char>();
        unsafe { *out_len = len };
        ptr
    }

    unsafe extern "C" fn fake_string_free(text: *mut c_char, len: usize) {
        if !text.is_null() {
            let slice = ptr::slice_from_raw_parts_mut(text.cast::<u8>(), len);
            unsafe { drop(Box::from_raw(slice)) };
        }
    }

    unsafe extern "C" fn fake_token_location(
        _token: *const AntlrToken,
        out_line: *mut u32,
        out_column: *mut i32,
    ) -> bool {
        unsafe {
            *out_line = 1;
            *out_column = 0;
        }
        true
    }

    unsafe extern "C" fn fake_token_text_fallback(
        token: *const AntlrToken,
        out_len: *mut usize,
    ) -> *const c_char {
        static EOF_TEXT: &str = "<EOF>";
        static FALLBACK_TEXT: &str = "<FALLBACK>";
        let text = if unsafe { (*token).token_type() } == ANTLR_TOKEN_EOF {
            EOF_TEXT
        } else {
            FALLBACK_TEXT
        };
        unsafe { *out_len = text.len() };
        text.as_ptr().cast::<c_char>()
    }

    unsafe extern "C" fn fake_set_limit(_limit: usize) -> bool {
        false
    }

    fn synthetic_api() -> BundleApi {
        BundleApi {
            abi_version: fake_abi_version,
            grammar_lookup: fake_grammar_lookup,
            grammar_info: fake_grammar_info,
            parse: fake_parse,
            lex: fake_lex,
            node_to_string_tree: fake_node_to_string_tree,
            session_info: fake_session_info,
            session_free: fake_session_free,
            token_location: fake_token_location,
            token_text_fallback: fake_token_text_fallback,
            string_free: fake_string_free,
            set_arena_allocation_limit: fake_set_limit,
        }
    }

    #[test]
    fn miri_strict_provenance_and_tree_borrows_client_lifecycle() {
        let dropped = Arc::new(AtomicBool::new(false));
        struct Sentinel(Arc<AtomicBool>);
        impl Drop for Sentinel {
            fn drop(&mut self) {
                self.0.store(true, Ordering::SeqCst);
            }
        }

        let bundle = unsafe {
            GrammarBundle::from_api_with_keepalive(synthetic_api(), Sentinel(Arc::clone(&dropped)))
        }
        .unwrap();
        let g = bundle.grammar("synth").unwrap();
        assert_eq!(g.name(), "synth");
        assert_eq!(g.declared_name(), "SynthParser");
        let past_end = g.lex_mode(1, "héllo").unwrap();
        assert_eq!(past_end.tokens().at(0).text(), "<FALLBACK>");
        assert_eq!(past_end.tokens().at(1).text(), "<EOF>");
        drop(past_end);
        assert_eq!(g.token_name(1), Some("WORD"));

        let parse_owned = g.parse_owned(0, "héllo".to_owned().into_bytes()).unwrap();
        let lex_owned = g
            .lex_owned(ANTLR_LEXER_DEFAULT_MODE, "héllo".to_owned().into_bytes())
            .unwrap();

        drop(g);
        drop(bundle);
        assert!(!dropped.load(Ordering::SeqCst));

        // Move both owned sessions across a thread boundary, exercise all tree,
        // token, label, string-tree, and fallback paths, then drop them there.
        thread::spawn(move || {
            let root = parse_owned.root();
            assert_eq!(root.source_text(), "héllo");
            assert_eq!(root.get_text(), "héllo");
            assert_eq!(root.to_string_tree(), "(root)");
            let child = root.child(0).unwrap();
            assert_eq!(child.parent(), Some(root));
            let leaf = child.child(0).unwrap();
            assert_eq!(leaf.parent(), Some(child));
            assert_eq!(leaf.symbol().unwrap().location(), (1, 0));

            assert_eq!(root.label_token(0).unwrap().text(), "héllo");
            assert_eq!(root.label_token_list(1).get(0).unwrap().text(), "héllo");
            assert_eq!(root.label_rule(2), Some(child));
            assert_eq!(root.label_rule_list(3).get(0), Some(child));

            let tokens = lex_owned.tokens();
            assert_eq!(tokens.len(), 2);
            assert_eq!(tokens.at(0).text(), "héllo");
            assert_eq!(tokens.at(1).text(), "<EOF>");
            drop(parse_owned);
            drop(lex_owned);
        })
        .join()
        .unwrap();

        assert!(dropped.load(Ordering::SeqCst));
    }
}
