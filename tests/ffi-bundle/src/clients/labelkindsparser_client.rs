// Generated from LabelKinds.g4 by dbt-antlr 0.20
// Typed zero-copy FFI client views for the `LabelKinds` grammar.

use std::ops::Deref;

use dbt_antlr_runtime::ffi::client::{
    BindError, ExpectedGrammar,
    ExpectedLabel,
    ExpectedRule as __ExpectedRule, FromRuleTree, Grammar, GrammarBundle,
    LabelKind,
    LabelRules,
    LabelTokens,
    NodeConversionError,
    ParseError,
    RuleChildrenIter,
    Token,
    TokensByTypeIter,
    Tree, TypedNode,
    TypedParseSession, TypedRule as __TypedRule,
    check_alt_tree,
    check_rule_tree,
};

/// Default export name of this grammar in `export_grammars!`.
#[allow(dead_code, missing_docs)]
pub const BUNDLE_NAME: &str = "labelkinds";

#[allow(dead_code, missing_docs)]
pub const EOF: i32 = -1;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const T__0: i32 = 1;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const T__1: i32 = 2;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const T__2: i32 = 3;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const T__3: i32 = 4;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const T__4: i32 = 5;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const T__5: i32 = 6;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const T__6: i32 = 7;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const T__7: i32 = 8;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const T__8: i32 = 9;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const T__9: i32 = 10;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const T__10: i32 = 11;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const T__11: i32 = 12;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const T__12: i32 = 13;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const T__13: i32 = 14;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const T__14: i32 = 15;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const ID: i32 = 16;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const INT: i32 = 17;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const WS: i32 = 18;

#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const RULE_file: u32 = 0;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const RULE_item: u32 = 1;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const RULE_expr: u32 = 2;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const RULE_atom: u32 = 3;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const RULE_typeRef: u32 = 4;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const RULE_call: u32 = 5;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const RULE_property: u32 = 6;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const RULE_wildcards: u32 = 7;

#[allow(dead_code)]
const EXPECTED: ExpectedGrammar<'static> = ExpectedGrammar {
    rules: &[
        __ExpectedRule {
            name: "file",
            is_entry: true,
            alt_labels: &[],
            label_tables: &[&[
                ExpectedLabel {
                    name: "items",
                    kind: LabelKind::RuleList,
                    target_rule: Some(1),
                },
                ExpectedLabel {
                    name: "end",
                    kind: LabelKind::Token,
                    target_rule: None,
                },
            ]],
        },
        __ExpectedRule {
            name: "item",
            is_entry: true,
            alt_labels: &["assign", "declare", "signed", "negated", "invoke", "optional", "marked", "wildcard"],
            label_tables: &[
                &[
                    ExpectedLabel {
                        name: "key",
                        kind: LabelKind::Token,
                        target_rule: None,
                    },
                    ExpectedLabel {
                        name: "value",
                        kind: LabelKind::Rule,
                        target_rule: Some(2),
                    },
                ],
                &[
                    ExpectedLabel {
                        name: "names",
                        kind: LabelKind::TokenList,
                        target_rule: None,
                    },
                    ExpectedLabel {
                        name: "type",
                        kind: LabelKind::Rule,
                        target_rule: Some(4),
                    },
                ],
                &[
                    ExpectedLabel {
                        name: "sign",
                        kind: LabelKind::Token,
                        target_rule: None,
                    },
                    ExpectedLabel {
                        name: "signs",
                        kind: LabelKind::TokenList,
                        target_rule: None,
                    },
                    ExpectedLabel {
                        name: "start",
                        kind: LabelKind::Rule,
                        target_rule: Some(3),
                    },
                ],
                &[
                    ExpectedLabel {
                        name: "not",
                        kind: LabelKind::Token,
                        target_rule: None,
                    },
                    ExpectedLabel {
                        name: "rest",
                        kind: LabelKind::TokenList,
                        target_rule: None,
                    },
                ],
                &[
                    ExpectedLabel {
                        name: "callee",
                        kind: LabelKind::Rule,
                        target_rule: Some(5),
                    },
                ],
                &[
                    ExpectedLabel {
                        name: "first",
                        kind: LabelKind::Token,
                        target_rule: None,
                    },
                    ExpectedLabel {
                        name: "second",
                        kind: LabelKind::Token,
                        target_rule: None,
                    },
                ],
                &[
                    ExpectedLabel {
                        name: "marks",
                        kind: LabelKind::TokenList,
                        target_rule: None,
                    },
                ],
                &[
                    ExpectedLabel {
                        name: "wild",
                        kind: LabelKind::Rule,
                        target_rule: Some(7),
                    },
                ],
                &[],
            ],
        },
        __ExpectedRule {
            name: "expr",
            is_entry: true,
            alt_labels: &[],
            label_tables: &[&[
                ExpectedLabel {
                    name: "left",
                    kind: LabelKind::Rule,
                    target_rule: Some(2),
                },
                ExpectedLabel {
                    name: "operands",
                    kind: LabelKind::RuleList,
                    target_rule: Some(2),
                },
                ExpectedLabel {
                    name: "value",
                    kind: LabelKind::Rule,
                    target_rule: Some(3),
                },
                ExpectedLabel {
                    name: "op",
                    kind: LabelKind::Token,
                    target_rule: None,
                },
                ExpectedLabel {
                    name: "right",
                    kind: LabelKind::Rule,
                    target_rule: Some(2),
                },
            ]],
        },
        __ExpectedRule {
            name: "atom",
            is_entry: true,
            alt_labels: &[],
            label_tables: &[&[
                ExpectedLabel {
                    name: "inner",
                    kind: LabelKind::Rule,
                    target_rule: Some(2),
                },
            ]],
        },
        __ExpectedRule {
            name: "typeRef",
            is_entry: true,
            alt_labels: &[],
            label_tables: &[&[]],
        },
        __ExpectedRule {
            name: "call",
            is_entry: false,
            alt_labels: &[],
            label_tables: &[&[
                ExpectedLabel {
                    name: "name",
                    kind: LabelKind::Token,
                    target_rule: None,
                },
            ]],
        },
        __ExpectedRule {
            name: "property",
            is_entry: true,
            alt_labels: &[],
            label_tables: &[&[]],
        },
        __ExpectedRule {
            name: "wildcards",
            is_entry: true,
            alt_labels: &[],
            label_tables: &[&[
                ExpectedLabel {
                    name: "head",
                    kind: LabelKind::Token,
                    target_rule: None,
                },
                ExpectedLabel {
                    name: "tail",
                    kind: LabelKind::TokenList,
                    target_rule: None,
                },
            ]],
        },
    ],
    symbolic_names: &[
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        Some("ID"),
        Some("INT"),
        Some("WS"),
    ],
    literal_names: &[
        None,
        Some("';'"),
        Some("'='"),
        Some("','"),
        Some("':'"),
        Some("'+'"),
        Some("'-'"),
        Some("'!'"),
        Some("'call'"),
        Some("'opt'"),
        Some("'?'"),
        Some("'%'"),
        Some("'*'"),
        Some("'('"),
        Some("')'"),
        Some("'@'"),
    ],
};

/// Typed FFI client for the `LabelKindsParser` parser.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LabelKindsParserClient {
    grammar: Grammar,
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl LabelKindsParserClient {
    /// Binds to [`BUNDLE_NAME`] in `bundle` and validates the grammar schema.
    pub fn bind(bundle: &GrammarBundle) -> Result<Self, BindError> {
        Self::bind_as(bundle, BUNDLE_NAME)
    }

    /// Binds to `grammar_name` in `bundle` and validates the grammar schema.
    pub fn bind_as(bundle: &GrammarBundle, grammar_name: &str) -> Result<Self, BindError> {
        let grammar = bundle.grammar(grammar_name)?;
        grammar.validate_expected(&EXPECTED)?;
        Ok(Self { grammar })
    }

    /// Returns the bound [`Grammar`].
    #[inline]
    pub fn grammar(&self) -> &Grammar {
        &self.grammar
    }

    /// Parses `input` from rule `file` in strict mode.
    pub fn file<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, FileRule>, ParseError> {
        let session = self.grammar.parse(RULE_file, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `file` in recovery mode.
    pub fn file_recovering<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, FileRule>, ParseError> {
        let session = self.grammar.parse_recovering(RULE_file, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `file` in strict mode.
    pub fn file_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, FileRule>, ParseError> {
        let session = self.grammar.parse_bytes(RULE_file, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `file` in recovery mode.
    pub fn file_recovering_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, FileRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_bytes(RULE_file, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `file` in strict mode.
    pub fn file_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, FileRule>, ParseError> {
        let session = self.grammar.parse_owned(RULE_file, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `file` in recovery mode.
    pub fn file_recovering_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, FileRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_owned(RULE_file, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `item` in strict mode.
    pub fn item<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, ItemRule>, ParseError> {
        let session = self.grammar.parse(RULE_item, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `item` in recovery mode.
    pub fn item_recovering<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, ItemRule>, ParseError> {
        let session = self.grammar.parse_recovering(RULE_item, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `item` in strict mode.
    pub fn item_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, ItemRule>, ParseError> {
        let session = self.grammar.parse_bytes(RULE_item, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `item` in recovery mode.
    pub fn item_recovering_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, ItemRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_bytes(RULE_item, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `item` in strict mode.
    pub fn item_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, ItemRule>, ParseError> {
        let session = self.grammar.parse_owned(RULE_item, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `item` in recovery mode.
    pub fn item_recovering_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, ItemRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_owned(RULE_item, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `expr` in strict mode.
    pub fn expr<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, ExprRule>, ParseError> {
        let session = self.grammar.parse(RULE_expr, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `expr` in recovery mode.
    pub fn expr_recovering<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, ExprRule>, ParseError> {
        let session = self.grammar.parse_recovering(RULE_expr, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `expr` in strict mode.
    pub fn expr_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, ExprRule>, ParseError> {
        let session = self.grammar.parse_bytes(RULE_expr, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `expr` in recovery mode.
    pub fn expr_recovering_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, ExprRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_bytes(RULE_expr, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `expr` in strict mode.
    pub fn expr_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, ExprRule>, ParseError> {
        let session = self.grammar.parse_owned(RULE_expr, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `expr` in recovery mode.
    pub fn expr_recovering_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, ExprRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_owned(RULE_expr, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `atom` in strict mode.
    pub fn atom<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, AtomRule>, ParseError> {
        let session = self.grammar.parse(RULE_atom, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `atom` in recovery mode.
    pub fn atom_recovering<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, AtomRule>, ParseError> {
        let session = self.grammar.parse_recovering(RULE_atom, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `atom` in strict mode.
    pub fn atom_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, AtomRule>, ParseError> {
        let session = self.grammar.parse_bytes(RULE_atom, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `atom` in recovery mode.
    pub fn atom_recovering_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, AtomRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_bytes(RULE_atom, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `atom` in strict mode.
    pub fn atom_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, AtomRule>, ParseError> {
        let session = self.grammar.parse_owned(RULE_atom, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `atom` in recovery mode.
    pub fn atom_recovering_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, AtomRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_owned(RULE_atom, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `typeRef` in strict mode.
    pub fn typeRef<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, TypeRefRule>, ParseError> {
        let session = self.grammar.parse(RULE_typeRef, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `typeRef` in recovery mode.
    pub fn typeRef_recovering<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, TypeRefRule>, ParseError> {
        let session = self.grammar.parse_recovering(RULE_typeRef, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `typeRef` in strict mode.
    pub fn typeRef_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, TypeRefRule>, ParseError> {
        let session = self.grammar.parse_bytes(RULE_typeRef, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `typeRef` in recovery mode.
    pub fn typeRef_recovering_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, TypeRefRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_bytes(RULE_typeRef, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `typeRef` in strict mode.
    pub fn typeRef_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, TypeRefRule>, ParseError> {
        let session = self.grammar.parse_owned(RULE_typeRef, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `typeRef` in recovery mode.
    pub fn typeRef_recovering_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, TypeRefRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_owned(RULE_typeRef, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `property` in strict mode.
    pub fn property<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, PropertyRule>, ParseError> {
        let session = self.grammar.parse(RULE_property, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `property` in recovery mode.
    pub fn property_recovering<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, PropertyRule>, ParseError> {
        let session = self.grammar.parse_recovering(RULE_property, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `property` in strict mode.
    pub fn property_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, PropertyRule>, ParseError> {
        let session = self.grammar.parse_bytes(RULE_property, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `property` in recovery mode.
    pub fn property_recovering_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, PropertyRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_bytes(RULE_property, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `property` in strict mode.
    pub fn property_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, PropertyRule>, ParseError> {
        let session = self.grammar.parse_owned(RULE_property, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `property` in recovery mode.
    pub fn property_recovering_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, PropertyRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_owned(RULE_property, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `wildcards` in strict mode.
    pub fn wildcards<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, WildcardsRule>, ParseError> {
        let session = self.grammar.parse(RULE_wildcards, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `wildcards` in recovery mode.
    pub fn wildcards_recovering<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, WildcardsRule>, ParseError> {
        let session = self.grammar.parse_recovering(RULE_wildcards, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `wildcards` in strict mode.
    pub fn wildcards_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, WildcardsRule>, ParseError> {
        let session = self.grammar.parse_bytes(RULE_wildcards, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `wildcards` in recovery mode.
    pub fn wildcards_recovering_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, WildcardsRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_bytes(RULE_wildcards, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `wildcards` in strict mode.
    pub fn wildcards_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, WildcardsRule>, ParseError> {
        let session = self.grammar.parse_owned(RULE_wildcards, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `wildcards` in recovery mode.
    pub fn wildcards_recovering_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, WildcardsRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_owned(RULE_wildcards, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }
}

/// Entry rule marker for `file`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileRule {}

impl __TypedRule for FileRule {
    type Node<'s> = FileContext<'s>;
    const RULE_INDEX: u32 = RULE_file;
}

/// Entry rule marker for `item`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemRule {}

impl __TypedRule for ItemRule {
    type Node<'s> = ItemContext<'s>;
    const RULE_INDEX: u32 = RULE_item;
}

/// Entry rule marker for `expr`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExprRule {}

impl __TypedRule for ExprRule {
    type Node<'s> = ExprContext<'s>;
    const RULE_INDEX: u32 = RULE_expr;
}

/// Entry rule marker for `atom`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AtomRule {}

impl __TypedRule for AtomRule {
    type Node<'s> = AtomContext<'s>;
    const RULE_INDEX: u32 = RULE_atom;
}

/// Entry rule marker for `typeRef`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeRefRule {}

impl __TypedRule for TypeRefRule {
    type Node<'s> = TypeRefContext<'s>;
    const RULE_INDEX: u32 = RULE_typeRef;
}

/// Entry rule marker for `property`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropertyRule {}

impl __TypedRule for PropertyRule {
    type Node<'s> = PropertyContext<'s>;
    const RULE_INDEX: u32 = RULE_property;
}

/// Entry rule marker for `wildcards`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WildcardsRule {}

impl __TypedRule for WildcardsRule {
    type Node<'s> = WildcardsContext<'s>;
    const RULE_INDEX: u32 = RULE_wildcards;
}

/// Typed rule context for `file`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FileContext<'s>(Tree<'s>);

impl<'s> Deref for FileContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> FromRuleTree<'s> for FileContext<'s> {
    #[inline]
    unsafe fn from_rule_tree_unchecked(tree: Tree<'s>) -> Self {
        Self(tree)
    }
}

impl<'s> TypedNode<'s> for FileContext<'s> {
    const RULE_INDEX: u32 = RULE_file;

    #[inline]
    fn as_tree(self) -> Tree<'s> {
        self.0
    }
}

impl<'s> TryFrom<Tree<'s>> for FileContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_rule_tree(tree, RULE_file, &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> FileContext<'s> {
    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    #[inline]
    pub fn item(&self, i: usize) -> Option<ItemContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.child_by_rule_typed::<ItemContext<'s>>(i) }
    }

    #[inline]
    pub fn item_iter(&self) -> RuleChildrenIter<'s, ItemContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.children_by_rule_typed::<ItemContext<'s>>() }
    }

    pub fn item_all(&self) -> Vec<ItemContext<'s>> {
        self.item_iter().collect()
    }
    #[inline]
    pub fn EOF(&self) -> Option<Token<'s>> {
        self.0.token_by_type(-1, 0)
    }

    /// Element label `items`.
    #[inline]
    pub fn items(&self) -> LabelRules<'s, ItemContext<'s>> {
        // SAFETY: `EXPECTED` validated label 0 targets `ItemContext`.
        unsafe { self.0.label_rule_list_typed::<ItemContext<'s>>(0) }
    }
    /// Element label `end`.
    #[inline]
    pub fn end(&self) -> Option<Token<'s>> {
        self.0.label_token(1)
    }
}

/// Typed rule context for `item`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ItemContext<'s> {
    /// Alternative `# assign`.
    Assign(AssignContext<'s>),
    /// Alternative `# declare`.
    Declare(DeclareContext<'s>),
    /// Alternative `# signed`.
    Signed(SignedContext<'s>),
    /// Alternative `# negated`.
    Negated(NegatedContext<'s>),
    /// Alternative `# invoke`.
    Invoke(InvokeContext<'s>),
    /// Alternative `# optional`.
    Optional(OptionalContext<'s>),
    /// Alternative `# marked`.
    Marked(MarkedContext<'s>),
    /// Alternative `# wildcard`.
    Wildcard(WildcardContext<'s>),
    /// Error-recovered fallback node.
    Error(ItemErrorContext<'s>),
}

impl<'s> Deref for ItemContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        match self {
            Self::Assign(ctx) => ctx,
            Self::Declare(ctx) => ctx,
            Self::Signed(ctx) => ctx,
            Self::Negated(ctx) => ctx,
            Self::Invoke(ctx) => ctx,
            Self::Optional(ctx) => ctx,
            Self::Marked(ctx) => ctx,
            Self::Wildcard(ctx) => ctx,
            Self::Error(ctx) => ctx,
        }
    }
}

impl<'s> FromRuleTree<'s> for ItemContext<'s> {
    #[inline]
    unsafe fn from_rule_tree_unchecked(tree: Tree<'s>) -> Self {
        match tree.alt_label_index() {
            Some(0) => Self::Assign(AssignContext(tree)),
            Some(1) => Self::Declare(DeclareContext(tree)),
            Some(2) => Self::Signed(SignedContext(tree)),
            Some(3) => Self::Negated(NegatedContext(tree)),
            Some(4) => Self::Invoke(InvokeContext(tree)),
            Some(5) => Self::Optional(OptionalContext(tree)),
            Some(6) => Self::Marked(MarkedContext(tree)),
            Some(7) => Self::Wildcard(WildcardContext(tree)),
            _ => Self::Error(ItemErrorContext(tree)),
        }
    }
}

impl<'s> TypedNode<'s> for ItemContext<'s> {
    const RULE_INDEX: u32 = RULE_item;

    #[inline]
    fn as_tree(self) -> Tree<'s> {
        *self
    }
}

impl<'s> TryFrom<Tree<'s>> for ItemContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        let tree = check_rule_tree(tree, RULE_item, &EXPECTED)?;
        // SAFETY: `check_rule_tree` validated grammar and rule identity.
        Ok(unsafe { Self::from_rule_tree_unchecked(tree) })
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> ItemContext<'s> {
    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        *self
    }
}

/// Typed alternative context `# assign` of rule `item`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AssignContext<'s>(Tree<'s>);

impl<'s> Deref for AssignContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> From<AssignContext<'s>> for ItemContext<'s> {
    #[inline]
    fn from(ctx: AssignContext<'s>) -> Self {
        Self::Assign(ctx)
    }
}

impl<'s> TryFrom<Tree<'s>> for AssignContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_alt_tree(tree, RULE_item, Some(0), &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> AssignContext<'s> {
    /// The zero-based rule index of this context in its grammar.
    pub const RULE_INDEX: u32 = RULE_item;

    /// The zero-based `# alt` label index of this alternative.
    pub const ALT_INDEX: u16 = 0;

    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    #[inline]
    pub fn ID(&self) -> Option<Token<'s>> {
        self.0.token_by_type(16, 0)
    }
    #[inline]
    pub fn expr(&self) -> Option<ExprContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.child_by_rule_typed::<ExprContext<'s>>(0) }
    }

    /// Element label `key`.
    #[inline]
    pub fn key(&self) -> Option<Token<'s>> {
        self.0.label_token(0)
    }
    /// Element label `value`.
    #[inline]
    pub fn value(&self) -> Option<ExprContext<'s>> {
        // SAFETY: `EXPECTED` validated label 1 targets `ExprContext`.
        unsafe { self.0.label_rule_typed::<ExprContext<'s>>(1) }
    }
}

/// Typed alternative context `# declare` of rule `item`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DeclareContext<'s>(Tree<'s>);

impl<'s> Deref for DeclareContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> From<DeclareContext<'s>> for ItemContext<'s> {
    #[inline]
    fn from(ctx: DeclareContext<'s>) -> Self {
        Self::Declare(ctx)
    }
}

impl<'s> TryFrom<Tree<'s>> for DeclareContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_alt_tree(tree, RULE_item, Some(1), &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> DeclareContext<'s> {
    /// The zero-based rule index of this context in its grammar.
    pub const RULE_INDEX: u32 = RULE_item;

    /// The zero-based `# alt` label index of this alternative.
    pub const ALT_INDEX: u16 = 1;

    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    #[inline]
    pub fn ID(&self, i: usize) -> Option<Token<'s>> {
        self.0.token_by_type(16, i)
    }

    #[inline]
    pub fn ID_iter(&self) -> TokensByTypeIter<'s> {
        self.0.tokens_by_type(16)
    }

    pub fn ID_all(&self) -> Vec<Token<'s>> {
        self.ID_iter().collect()
    }
    #[inline]
    pub fn typeRef(&self) -> Option<TypeRefContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.child_by_rule_typed::<TypeRefContext<'s>>(0) }
    }

    /// Element label `names`.
    #[inline]
    pub fn names(&self) -> LabelTokens<'s> {
        self.0.label_token_list(0)
    }
    /// Element label `type`.
    #[inline]
    pub fn type_(&self) -> Option<TypeRefContext<'s>> {
        // SAFETY: `EXPECTED` validated label 1 targets `TypeRefContext`.
        unsafe { self.0.label_rule_typed::<TypeRefContext<'s>>(1) }
    }
}

/// Typed alternative context `# signed` of rule `item`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SignedContext<'s>(Tree<'s>);

impl<'s> Deref for SignedContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> From<SignedContext<'s>> for ItemContext<'s> {
    #[inline]
    fn from(ctx: SignedContext<'s>) -> Self {
        Self::Signed(ctx)
    }
}

impl<'s> TryFrom<Tree<'s>> for SignedContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_alt_tree(tree, RULE_item, Some(2), &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> SignedContext<'s> {
    /// The zero-based rule index of this context in its grammar.
    pub const RULE_INDEX: u32 = RULE_item;

    /// The zero-based `# alt` label index of this alternative.
    pub const ALT_INDEX: u16 = 2;

    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    #[inline]
    pub fn atom(&self) -> Option<AtomContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.child_by_rule_typed::<AtomContext<'s>>(0) }
    }

    /// Element label `sign`.
    #[inline]
    pub fn sign(&self) -> Option<Token<'s>> {
        self.0.label_token(0)
    }
    /// Element label `signs`.
    #[inline]
    pub fn signs(&self) -> LabelTokens<'s> {
        self.0.label_token_list(1)
    }
    /// Element label `start`.
    #[inline]
    pub fn start(&self) -> Option<AtomContext<'s>> {
        // SAFETY: `EXPECTED` validated label 2 targets `AtomContext`.
        unsafe { self.0.label_rule_typed::<AtomContext<'s>>(2) }
    }
}

/// Typed alternative context `# negated` of rule `item`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NegatedContext<'s>(Tree<'s>);

impl<'s> Deref for NegatedContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> From<NegatedContext<'s>> for ItemContext<'s> {
    #[inline]
    fn from(ctx: NegatedContext<'s>) -> Self {
        Self::Negated(ctx)
    }
}

impl<'s> TryFrom<Tree<'s>> for NegatedContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_alt_tree(tree, RULE_item, Some(3), &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> NegatedContext<'s> {
    /// The zero-based rule index of this context in its grammar.
    pub const RULE_INDEX: u32 = RULE_item;

    /// The zero-based `# alt` label index of this alternative.
    pub const ALT_INDEX: u16 = 3;

    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    /// Element label `not`.
    #[inline]
    pub fn not(&self) -> Option<Token<'s>> {
        self.0.label_token(0)
    }
    /// Element label `rest`.
    #[inline]
    pub fn rest(&self) -> LabelTokens<'s> {
        self.0.label_token_list(1)
    }
}

/// Typed alternative context `# invoke` of rule `item`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct InvokeContext<'s>(Tree<'s>);

impl<'s> Deref for InvokeContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> From<InvokeContext<'s>> for ItemContext<'s> {
    #[inline]
    fn from(ctx: InvokeContext<'s>) -> Self {
        Self::Invoke(ctx)
    }
}

impl<'s> TryFrom<Tree<'s>> for InvokeContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_alt_tree(tree, RULE_item, Some(4), &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> InvokeContext<'s> {
    /// The zero-based rule index of this context in its grammar.
    pub const RULE_INDEX: u32 = RULE_item;

    /// The zero-based `# alt` label index of this alternative.
    pub const ALT_INDEX: u16 = 4;

    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    #[inline]
    pub fn call(&self) -> Option<CallContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.child_by_rule_typed::<CallContext<'s>>(0) }
    }

    /// Element label `callee`.
    #[inline]
    pub fn callee(&self) -> Option<CallContext<'s>> {
        // SAFETY: `EXPECTED` validated label 0 targets `CallContext`.
        unsafe { self.0.label_rule_typed::<CallContext<'s>>(0) }
    }
}

/// Typed alternative context `# optional` of rule `item`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct OptionalContext<'s>(Tree<'s>);

impl<'s> Deref for OptionalContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> From<OptionalContext<'s>> for ItemContext<'s> {
    #[inline]
    fn from(ctx: OptionalContext<'s>) -> Self {
        Self::Optional(ctx)
    }
}

impl<'s> TryFrom<Tree<'s>> for OptionalContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_alt_tree(tree, RULE_item, Some(5), &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> OptionalContext<'s> {
    /// The zero-based rule index of this context in its grammar.
    pub const RULE_INDEX: u32 = RULE_item;

    /// The zero-based `# alt` label index of this alternative.
    pub const ALT_INDEX: u16 = 5;

    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    #[inline]
    pub fn ID(&self) -> Option<Token<'s>> {
        self.0.token_by_type(16, 0)
    }
    #[inline]
    pub fn INT(&self) -> Option<Token<'s>> {
        self.0.token_by_type(17, 0)
    }

    /// Element label `first`.
    #[inline]
    pub fn first(&self) -> Option<Token<'s>> {
        self.0.label_token(0)
    }
    /// Element label `second`.
    #[inline]
    pub fn second(&self) -> Option<Token<'s>> {
        self.0.label_token(1)
    }
}

/// Typed alternative context `# marked` of rule `item`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MarkedContext<'s>(Tree<'s>);

impl<'s> Deref for MarkedContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> From<MarkedContext<'s>> for ItemContext<'s> {
    #[inline]
    fn from(ctx: MarkedContext<'s>) -> Self {
        Self::Marked(ctx)
    }
}

impl<'s> TryFrom<Tree<'s>> for MarkedContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_alt_tree(tree, RULE_item, Some(6), &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> MarkedContext<'s> {
    /// The zero-based rule index of this context in its grammar.
    pub const RULE_INDEX: u32 = RULE_item;

    /// The zero-based `# alt` label index of this alternative.
    pub const ALT_INDEX: u16 = 6;

    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    /// Element label `marks`.
    #[inline]
    pub fn marks(&self) -> LabelTokens<'s> {
        self.0.label_token_list(0)
    }
}

/// Typed alternative context `# wildcard` of rule `item`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WildcardContext<'s>(Tree<'s>);

impl<'s> Deref for WildcardContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> From<WildcardContext<'s>> for ItemContext<'s> {
    #[inline]
    fn from(ctx: WildcardContext<'s>) -> Self {
        Self::Wildcard(ctx)
    }
}

impl<'s> TryFrom<Tree<'s>> for WildcardContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_alt_tree(tree, RULE_item, Some(7), &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> WildcardContext<'s> {
    /// The zero-based rule index of this context in its grammar.
    pub const RULE_INDEX: u32 = RULE_item;

    /// The zero-based `# alt` label index of this alternative.
    pub const ALT_INDEX: u16 = 7;

    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    #[inline]
    pub fn wildcards(&self) -> Option<WildcardsContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.child_by_rule_typed::<WildcardsContext<'s>>(0) }
    }

    /// Element label `wild`.
    #[inline]
    pub fn wild(&self) -> Option<WildcardsContext<'s>> {
        // SAFETY: `EXPECTED` validated label 0 targets `WildcardsContext`.
        unsafe { self.0.label_rule_typed::<WildcardsContext<'s>>(0) }
    }
}

/// Fallback error-recovered context for rule `item`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ItemErrorContext<'s>(Tree<'s>);

impl<'s> Deref for ItemErrorContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> From<ItemErrorContext<'s>> for ItemContext<'s> {
    #[inline]
    fn from(ctx: ItemErrorContext<'s>) -> Self {
        Self::Error(ctx)
    }
}

impl<'s> TryFrom<Tree<'s>> for ItemErrorContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_alt_tree(tree, RULE_item, None, &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> ItemErrorContext<'s> {
    /// The zero-based rule index of this context in its grammar.
    pub const RULE_INDEX: u32 = RULE_item;

    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }
}

/// Typed rule context for `expr`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ExprContext<'s>(Tree<'s>);

impl<'s> Deref for ExprContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> FromRuleTree<'s> for ExprContext<'s> {
    #[inline]
    unsafe fn from_rule_tree_unchecked(tree: Tree<'s>) -> Self {
        Self(tree)
    }
}

impl<'s> TypedNode<'s> for ExprContext<'s> {
    const RULE_INDEX: u32 = RULE_expr;

    #[inline]
    fn as_tree(self) -> Tree<'s> {
        self.0
    }
}

impl<'s> TryFrom<Tree<'s>> for ExprContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_rule_tree(tree, RULE_expr, &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> ExprContext<'s> {
    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    #[inline]
    pub fn atom(&self) -> Option<AtomContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.child_by_rule_typed::<AtomContext<'s>>(0) }
    }
    #[inline]
    pub fn expr(&self, i: usize) -> Option<ExprContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.child_by_rule_typed::<ExprContext<'s>>(i) }
    }

    #[inline]
    pub fn expr_iter(&self) -> RuleChildrenIter<'s, ExprContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.children_by_rule_typed::<ExprContext<'s>>() }
    }

    pub fn expr_all(&self) -> Vec<ExprContext<'s>> {
        self.expr_iter().collect()
    }

    /// Element label `left`.
    #[inline]
    pub fn left(&self) -> Option<ExprContext<'s>> {
        // SAFETY: `EXPECTED` validated label 0 targets `ExprContext`.
        unsafe { self.0.label_rule_typed::<ExprContext<'s>>(0) }
    }
    /// Element label `operands`.
    #[inline]
    pub fn operands(&self) -> LabelRules<'s, ExprContext<'s>> {
        // SAFETY: `EXPECTED` validated label 1 targets `ExprContext`.
        unsafe { self.0.label_rule_list_typed::<ExprContext<'s>>(1) }
    }
    /// Element label `value`.
    #[inline]
    pub fn value(&self) -> Option<AtomContext<'s>> {
        // SAFETY: `EXPECTED` validated label 2 targets `AtomContext`.
        unsafe { self.0.label_rule_typed::<AtomContext<'s>>(2) }
    }
    /// Element label `op`.
    #[inline]
    pub fn op(&self) -> Option<Token<'s>> {
        self.0.label_token(3)
    }
    /// Element label `right`.
    #[inline]
    pub fn right(&self) -> Option<ExprContext<'s>> {
        // SAFETY: `EXPECTED` validated label 4 targets `ExprContext`.
        unsafe { self.0.label_rule_typed::<ExprContext<'s>>(4) }
    }
}

/// Typed rule context for `atom`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AtomContext<'s>(Tree<'s>);

impl<'s> Deref for AtomContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> FromRuleTree<'s> for AtomContext<'s> {
    #[inline]
    unsafe fn from_rule_tree_unchecked(tree: Tree<'s>) -> Self {
        Self(tree)
    }
}

impl<'s> TypedNode<'s> for AtomContext<'s> {
    const RULE_INDEX: u32 = RULE_atom;

    #[inline]
    fn as_tree(self) -> Tree<'s> {
        self.0
    }
}

impl<'s> TryFrom<Tree<'s>> for AtomContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_rule_tree(tree, RULE_atom, &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> AtomContext<'s> {
    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    #[inline]
    pub fn INT(&self) -> Option<Token<'s>> {
        self.0.token_by_type(17, 0)
    }
    #[inline]
    pub fn ID(&self) -> Option<Token<'s>> {
        self.0.token_by_type(16, 0)
    }
    #[inline]
    pub fn expr(&self) -> Option<ExprContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.child_by_rule_typed::<ExprContext<'s>>(0) }
    }

    /// Element label `inner`.
    #[inline]
    pub fn inner(&self) -> Option<ExprContext<'s>> {
        // SAFETY: `EXPECTED` validated label 0 targets `ExprContext`.
        unsafe { self.0.label_rule_typed::<ExprContext<'s>>(0) }
    }
}

/// Typed rule context for `typeRef`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TypeRefContext<'s>(Tree<'s>);

impl<'s> Deref for TypeRefContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> FromRuleTree<'s> for TypeRefContext<'s> {
    #[inline]
    unsafe fn from_rule_tree_unchecked(tree: Tree<'s>) -> Self {
        Self(tree)
    }
}

impl<'s> TypedNode<'s> for TypeRefContext<'s> {
    const RULE_INDEX: u32 = RULE_typeRef;

    #[inline]
    fn as_tree(self) -> Tree<'s> {
        self.0
    }
}

impl<'s> TryFrom<Tree<'s>> for TypeRefContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_rule_tree(tree, RULE_typeRef, &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> TypeRefContext<'s> {
    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    #[inline]
    pub fn ID(&self) -> Option<Token<'s>> {
        self.0.token_by_type(16, 0)
    }
}

/// Typed rule context for `call`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CallContext<'s>(Tree<'s>);

impl<'s> Deref for CallContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> FromRuleTree<'s> for CallContext<'s> {
    #[inline]
    unsafe fn from_rule_tree_unchecked(tree: Tree<'s>) -> Self {
        Self(tree)
    }
}

impl<'s> TypedNode<'s> for CallContext<'s> {
    const RULE_INDEX: u32 = RULE_call;

    #[inline]
    fn as_tree(self) -> Tree<'s> {
        self.0
    }
}

impl<'s> TryFrom<Tree<'s>> for CallContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_rule_tree(tree, RULE_call, &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> CallContext<'s> {
    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    #[inline]
    pub fn ID(&self) -> Option<Token<'s>> {
        self.0.token_by_type(16, 0)
    }
    #[inline]
    pub fn property(&self) -> Option<PropertyContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.child_by_rule_typed::<PropertyContext<'s>>(0) }
    }

    /// Element label `name`.
    #[inline]
    pub fn name(&self) -> Option<Token<'s>> {
        self.0.label_token(0)
    }
}

/// Typed rule context for `property`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PropertyContext<'s>(Tree<'s>);

impl<'s> Deref for PropertyContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> FromRuleTree<'s> for PropertyContext<'s> {
    #[inline]
    unsafe fn from_rule_tree_unchecked(tree: Tree<'s>) -> Self {
        Self(tree)
    }
}

impl<'s> TypedNode<'s> for PropertyContext<'s> {
    const RULE_INDEX: u32 = RULE_property;

    #[inline]
    fn as_tree(self) -> Tree<'s> {
        self.0
    }
}

impl<'s> TryFrom<Tree<'s>> for PropertyContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_rule_tree(tree, RULE_property, &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> PropertyContext<'s> {
    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }
}

/// Typed rule context for `wildcards`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WildcardsContext<'s>(Tree<'s>);

impl<'s> Deref for WildcardsContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> FromRuleTree<'s> for WildcardsContext<'s> {
    #[inline]
    unsafe fn from_rule_tree_unchecked(tree: Tree<'s>) -> Self {
        Self(tree)
    }
}

impl<'s> TypedNode<'s> for WildcardsContext<'s> {
    const RULE_INDEX: u32 = RULE_wildcards;

    #[inline]
    fn as_tree(self) -> Tree<'s> {
        self.0
    }
}

impl<'s> TryFrom<Tree<'s>> for WildcardsContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_rule_tree(tree, RULE_wildcards, &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> WildcardsContext<'s> {
    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    /// Element label `head`.
    #[inline]
    pub fn head(&self) -> Option<Token<'s>> {
        self.0.label_token(0)
    }
    /// Element label `tail`.
    #[inline]
    pub fn tail(&self) -> LabelTokens<'s> {
        self.0.label_token_list(1)
    }
}
