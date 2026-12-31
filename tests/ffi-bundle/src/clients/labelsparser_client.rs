// Generated from Labels.g4 by dbt-antlr 0.20
// Typed zero-copy FFI client views for the `Labels` grammar.

use std::ops::Deref;

use dbt_antlr_runtime::ffi::client::{
    BindError, ExpectedGrammar,
    ExpectedLabel,
    ExpectedRule as __ExpectedRule, FromRuleTree, Grammar, GrammarBundle,
    LabelKind,
    NodeConversionError,
    ParseError,
    RuleChildrenIter,
    Token,
    Tree, TypedNode,
    TypedParseSession, TypedRule as __TypedRule,
    check_alt_tree,
    check_rule_tree,
};

/// Default export name of this grammar in `export_grammars!`.
#[allow(dead_code, missing_docs)]
pub const BUNDLE_NAME: &str = "labels";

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
pub const ID: i32 = 9;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const INT: i32 = 10;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const WS: i32 = 11;

#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const RULE_s: u32 = 0;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const RULE_e: u32 = 1;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const RULE_blk: u32 = 2;

#[allow(dead_code)]
const EXPECTED: ExpectedGrammar<'static> = ExpectedGrammar {
    rules: &[
        __ExpectedRule {
            name: "s",
            is_entry: true,
            alt_labels: &[],
            label_tables: &[&[
                ExpectedLabel {
                    name: "q",
                    kind: LabelKind::Rule,
                    target_rule: Some(1),
                },
            ]],
        },
        __ExpectedRule {
            name: "e",
            is_entry: true,
            alt_labels: &["add", "parens", "mult", "dec", "anID", "anInt", "inc"],
            label_tables: &[
                &[
                    ExpectedLabel {
                        name: "a",
                        kind: LabelKind::Rule,
                        target_rule: Some(1),
                    },
                    ExpectedLabel {
                        name: "b",
                        kind: LabelKind::Rule,
                        target_rule: Some(1),
                    },
                ],
                &[
                    ExpectedLabel {
                        name: "x",
                        kind: LabelKind::Rule,
                        target_rule: Some(1),
                    },
                ],
                &[
                    ExpectedLabel {
                        name: "a",
                        kind: LabelKind::Rule,
                        target_rule: Some(1),
                    },
                    ExpectedLabel {
                        name: "op",
                        kind: LabelKind::Token,
                        target_rule: None,
                    },
                    ExpectedLabel {
                        name: "b",
                        kind: LabelKind::Rule,
                        target_rule: Some(1),
                    },
                ],
                &[
                    ExpectedLabel {
                        name: "x",
                        kind: LabelKind::Rule,
                        target_rule: Some(1),
                    },
                ],
                &[],
                &[],
                &[
                    ExpectedLabel {
                        name: "x",
                        kind: LabelKind::Rule,
                        target_rule: Some(1),
                    },
                ],
                &[],
            ],
        },
        __ExpectedRule {
            name: "blk",
            is_entry: true,
            alt_labels: &[],
            label_tables: &[&[]],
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
        Some("ID"),
        Some("INT"),
        Some("WS"),
    ],
    literal_names: &[
        None,
        Some("'{'"),
        Some("'}'"),
        Some("'*'"),
        Some("'+'"),
        Some("'('"),
        Some("')'"),
        Some("'++'"),
        Some("'--'"),
    ],
};

/// Typed FFI client for the `LabelsParser` parser.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LabelsParserClient {
    grammar: Grammar,
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl LabelsParserClient {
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

    /// Parses `input` from rule `s` in strict mode.
    pub fn s<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, SRule>, ParseError> {
        let session = self.grammar.parse(RULE_s, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `s` in recovery mode.
    pub fn s_recovering<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, SRule>, ParseError> {
        let session = self.grammar.parse_recovering(RULE_s, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `s` in strict mode.
    pub fn s_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, SRule>, ParseError> {
        let session = self.grammar.parse_bytes(RULE_s, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `s` in recovery mode.
    pub fn s_recovering_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, SRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_bytes(RULE_s, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `s` in strict mode.
    pub fn s_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, SRule>, ParseError> {
        let session = self.grammar.parse_owned(RULE_s, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `s` in recovery mode.
    pub fn s_recovering_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, SRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_owned(RULE_s, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `e` in strict mode.
    pub fn e<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, ERule>, ParseError> {
        let session = self.grammar.parse(RULE_e, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `e` in recovery mode.
    pub fn e_recovering<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, ERule>, ParseError> {
        let session = self.grammar.parse_recovering(RULE_e, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `e` in strict mode.
    pub fn e_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, ERule>, ParseError> {
        let session = self.grammar.parse_bytes(RULE_e, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `e` in recovery mode.
    pub fn e_recovering_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, ERule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_bytes(RULE_e, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `e` in strict mode.
    pub fn e_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, ERule>, ParseError> {
        let session = self.grammar.parse_owned(RULE_e, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `e` in recovery mode.
    pub fn e_recovering_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, ERule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_owned(RULE_e, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `blk` in strict mode.
    pub fn blk<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, BlkRule>, ParseError> {
        let session = self.grammar.parse(RULE_blk, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `blk` in recovery mode.
    pub fn blk_recovering<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, BlkRule>, ParseError> {
        let session = self.grammar.parse_recovering(RULE_blk, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `blk` in strict mode.
    pub fn blk_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, BlkRule>, ParseError> {
        let session = self.grammar.parse_bytes(RULE_blk, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `blk` in recovery mode.
    pub fn blk_recovering_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, BlkRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_bytes(RULE_blk, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `blk` in strict mode.
    pub fn blk_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, BlkRule>, ParseError> {
        let session = self.grammar.parse_owned(RULE_blk, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `blk` in recovery mode.
    pub fn blk_recovering_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, BlkRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_owned(RULE_blk, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }
}

/// Entry rule marker for `s`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SRule {}

impl __TypedRule for SRule {
    type Node<'s> = SContext<'s>;
    const RULE_INDEX: u32 = RULE_s;
}

/// Entry rule marker for `e`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ERule {}

impl __TypedRule for ERule {
    type Node<'s> = EContext<'s>;
    const RULE_INDEX: u32 = RULE_e;
}

/// Entry rule marker for `blk`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlkRule {}

impl __TypedRule for BlkRule {
    type Node<'s> = BlkContext<'s>;
    const RULE_INDEX: u32 = RULE_blk;
}

/// Typed rule context for `s`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SContext<'s>(Tree<'s>);

impl<'s> Deref for SContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> FromRuleTree<'s> for SContext<'s> {
    #[inline]
    unsafe fn from_rule_tree_unchecked(tree: Tree<'s>) -> Self {
        Self(tree)
    }
}

impl<'s> TypedNode<'s> for SContext<'s> {
    const RULE_INDEX: u32 = RULE_s;

    #[inline]
    fn as_tree(self) -> Tree<'s> {
        self.0
    }
}

impl<'s> TryFrom<Tree<'s>> for SContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_rule_tree(tree, RULE_s, &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> SContext<'s> {
    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    #[inline]
    pub fn e(&self) -> Option<EContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.child_by_rule_typed::<EContext<'s>>(0) }
    }
    #[inline]
    pub fn blk(&self) -> Option<BlkContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.child_by_rule_typed::<BlkContext<'s>>(0) }
    }

    /// Element label `q`.
    #[inline]
    pub fn q(&self) -> Option<EContext<'s>> {
        // SAFETY: `EXPECTED` validated label 0 targets `EContext`.
        unsafe { self.0.label_rule_typed::<EContext<'s>>(0) }
    }
}

/// Typed rule context for `e`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EContext<'s> {
    /// Alternative `# add`.
    Add(AddContext<'s>),
    /// Alternative `# parens`.
    Parens(ParensContext<'s>),
    /// Alternative `# mult`.
    Mult(MultContext<'s>),
    /// Alternative `# dec`.
    Dec(DecContext<'s>),
    /// Alternative `# anID`.
    AnID(AnIDContext<'s>),
    /// Alternative `# anInt`.
    AnInt(AnIntContext<'s>),
    /// Alternative `# inc`.
    Inc(IncContext<'s>),
    /// Error-recovered fallback node.
    Error(EErrorContext<'s>),
}

impl<'s> Deref for EContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        match self {
            Self::Add(ctx) => ctx,
            Self::Parens(ctx) => ctx,
            Self::Mult(ctx) => ctx,
            Self::Dec(ctx) => ctx,
            Self::AnID(ctx) => ctx,
            Self::AnInt(ctx) => ctx,
            Self::Inc(ctx) => ctx,
            Self::Error(ctx) => ctx,
        }
    }
}

impl<'s> FromRuleTree<'s> for EContext<'s> {
    #[inline]
    unsafe fn from_rule_tree_unchecked(tree: Tree<'s>) -> Self {
        match tree.alt_label_index() {
            Some(0) => Self::Add(AddContext(tree)),
            Some(1) => Self::Parens(ParensContext(tree)),
            Some(2) => Self::Mult(MultContext(tree)),
            Some(3) => Self::Dec(DecContext(tree)),
            Some(4) => Self::AnID(AnIDContext(tree)),
            Some(5) => Self::AnInt(AnIntContext(tree)),
            Some(6) => Self::Inc(IncContext(tree)),
            _ => Self::Error(EErrorContext(tree)),
        }
    }
}

impl<'s> TypedNode<'s> for EContext<'s> {
    const RULE_INDEX: u32 = RULE_e;

    #[inline]
    fn as_tree(self) -> Tree<'s> {
        *self
    }
}

impl<'s> TryFrom<Tree<'s>> for EContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        let tree = check_rule_tree(tree, RULE_e, &EXPECTED)?;
        // SAFETY: `check_rule_tree` validated grammar and rule identity.
        Ok(unsafe { Self::from_rule_tree_unchecked(tree) })
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> EContext<'s> {
    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        *self
    }
}

/// Typed alternative context `# add` of rule `e`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AddContext<'s>(Tree<'s>);

impl<'s> Deref for AddContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> From<AddContext<'s>> for EContext<'s> {
    #[inline]
    fn from(ctx: AddContext<'s>) -> Self {
        Self::Add(ctx)
    }
}

impl<'s> TryFrom<Tree<'s>> for AddContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_alt_tree(tree, RULE_e, Some(0), &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> AddContext<'s> {
    /// The zero-based rule index of this context in its grammar.
    pub const RULE_INDEX: u32 = RULE_e;

    /// The zero-based `# alt` label index of this alternative.
    pub const ALT_INDEX: u16 = 0;

    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    #[inline]
    pub fn e(&self, i: usize) -> Option<EContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.child_by_rule_typed::<EContext<'s>>(i) }
    }

    #[inline]
    pub fn e_iter(&self) -> RuleChildrenIter<'s, EContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.children_by_rule_typed::<EContext<'s>>() }
    }

    pub fn e_all(&self) -> Vec<EContext<'s>> {
        self.e_iter().collect()
    }

    /// Element label `a`.
    #[inline]
    pub fn a(&self) -> Option<EContext<'s>> {
        // SAFETY: `EXPECTED` validated label 0 targets `EContext`.
        unsafe { self.0.label_rule_typed::<EContext<'s>>(0) }
    }
    /// Element label `b`.
    #[inline]
    pub fn b(&self) -> Option<EContext<'s>> {
        // SAFETY: `EXPECTED` validated label 1 targets `EContext`.
        unsafe { self.0.label_rule_typed::<EContext<'s>>(1) }
    }
}

/// Typed alternative context `# parens` of rule `e`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ParensContext<'s>(Tree<'s>);

impl<'s> Deref for ParensContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> From<ParensContext<'s>> for EContext<'s> {
    #[inline]
    fn from(ctx: ParensContext<'s>) -> Self {
        Self::Parens(ctx)
    }
}

impl<'s> TryFrom<Tree<'s>> for ParensContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_alt_tree(tree, RULE_e, Some(1), &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> ParensContext<'s> {
    /// The zero-based rule index of this context in its grammar.
    pub const RULE_INDEX: u32 = RULE_e;

    /// The zero-based `# alt` label index of this alternative.
    pub const ALT_INDEX: u16 = 1;

    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    #[inline]
    pub fn e(&self) -> Option<EContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.child_by_rule_typed::<EContext<'s>>(0) }
    }

    /// Element label `x`.
    #[inline]
    pub fn x(&self) -> Option<EContext<'s>> {
        // SAFETY: `EXPECTED` validated label 0 targets `EContext`.
        unsafe { self.0.label_rule_typed::<EContext<'s>>(0) }
    }
}

/// Typed alternative context `# mult` of rule `e`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MultContext<'s>(Tree<'s>);

impl<'s> Deref for MultContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> From<MultContext<'s>> for EContext<'s> {
    #[inline]
    fn from(ctx: MultContext<'s>) -> Self {
        Self::Mult(ctx)
    }
}

impl<'s> TryFrom<Tree<'s>> for MultContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_alt_tree(tree, RULE_e, Some(2), &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> MultContext<'s> {
    /// The zero-based rule index of this context in its grammar.
    pub const RULE_INDEX: u32 = RULE_e;

    /// The zero-based `# alt` label index of this alternative.
    pub const ALT_INDEX: u16 = 2;

    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    #[inline]
    pub fn e(&self, i: usize) -> Option<EContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.child_by_rule_typed::<EContext<'s>>(i) }
    }

    #[inline]
    pub fn e_iter(&self) -> RuleChildrenIter<'s, EContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.children_by_rule_typed::<EContext<'s>>() }
    }

    pub fn e_all(&self) -> Vec<EContext<'s>> {
        self.e_iter().collect()
    }

    /// Element label `a`.
    #[inline]
    pub fn a(&self) -> Option<EContext<'s>> {
        // SAFETY: `EXPECTED` validated label 0 targets `EContext`.
        unsafe { self.0.label_rule_typed::<EContext<'s>>(0) }
    }
    /// Element label `op`.
    #[inline]
    pub fn op(&self) -> Option<Token<'s>> {
        self.0.label_token(1)
    }
    /// Element label `b`.
    #[inline]
    pub fn b(&self) -> Option<EContext<'s>> {
        // SAFETY: `EXPECTED` validated label 2 targets `EContext`.
        unsafe { self.0.label_rule_typed::<EContext<'s>>(2) }
    }
}

/// Typed alternative context `# dec` of rule `e`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DecContext<'s>(Tree<'s>);

impl<'s> Deref for DecContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> From<DecContext<'s>> for EContext<'s> {
    #[inline]
    fn from(ctx: DecContext<'s>) -> Self {
        Self::Dec(ctx)
    }
}

impl<'s> TryFrom<Tree<'s>> for DecContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_alt_tree(tree, RULE_e, Some(3), &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> DecContext<'s> {
    /// The zero-based rule index of this context in its grammar.
    pub const RULE_INDEX: u32 = RULE_e;

    /// The zero-based `# alt` label index of this alternative.
    pub const ALT_INDEX: u16 = 3;

    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    #[inline]
    pub fn e(&self) -> Option<EContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.child_by_rule_typed::<EContext<'s>>(0) }
    }

    /// Element label `x`.
    #[inline]
    pub fn x(&self) -> Option<EContext<'s>> {
        // SAFETY: `EXPECTED` validated label 0 targets `EContext`.
        unsafe { self.0.label_rule_typed::<EContext<'s>>(0) }
    }
}

/// Typed alternative context `# anID` of rule `e`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AnIDContext<'s>(Tree<'s>);

impl<'s> Deref for AnIDContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> From<AnIDContext<'s>> for EContext<'s> {
    #[inline]
    fn from(ctx: AnIDContext<'s>) -> Self {
        Self::AnID(ctx)
    }
}

impl<'s> TryFrom<Tree<'s>> for AnIDContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_alt_tree(tree, RULE_e, Some(4), &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> AnIDContext<'s> {
    /// The zero-based rule index of this context in its grammar.
    pub const RULE_INDEX: u32 = RULE_e;

    /// The zero-based `# alt` label index of this alternative.
    pub const ALT_INDEX: u16 = 4;

    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    #[inline]
    pub fn ID(&self) -> Option<Token<'s>> {
        self.0.token_by_type(9, 0)
    }
}

/// Typed alternative context `# anInt` of rule `e`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AnIntContext<'s>(Tree<'s>);

impl<'s> Deref for AnIntContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> From<AnIntContext<'s>> for EContext<'s> {
    #[inline]
    fn from(ctx: AnIntContext<'s>) -> Self {
        Self::AnInt(ctx)
    }
}

impl<'s> TryFrom<Tree<'s>> for AnIntContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_alt_tree(tree, RULE_e, Some(5), &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> AnIntContext<'s> {
    /// The zero-based rule index of this context in its grammar.
    pub const RULE_INDEX: u32 = RULE_e;

    /// The zero-based `# alt` label index of this alternative.
    pub const ALT_INDEX: u16 = 5;

    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    #[inline]
    pub fn INT(&self) -> Option<Token<'s>> {
        self.0.token_by_type(10, 0)
    }
}

/// Typed alternative context `# inc` of rule `e`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct IncContext<'s>(Tree<'s>);

impl<'s> Deref for IncContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> From<IncContext<'s>> for EContext<'s> {
    #[inline]
    fn from(ctx: IncContext<'s>) -> Self {
        Self::Inc(ctx)
    }
}

impl<'s> TryFrom<Tree<'s>> for IncContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_alt_tree(tree, RULE_e, Some(6), &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> IncContext<'s> {
    /// The zero-based rule index of this context in its grammar.
    pub const RULE_INDEX: u32 = RULE_e;

    /// The zero-based `# alt` label index of this alternative.
    pub const ALT_INDEX: u16 = 6;

    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    #[inline]
    pub fn e(&self) -> Option<EContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.child_by_rule_typed::<EContext<'s>>(0) }
    }

    /// Element label `x`.
    #[inline]
    pub fn x(&self) -> Option<EContext<'s>> {
        // SAFETY: `EXPECTED` validated label 0 targets `EContext`.
        unsafe { self.0.label_rule_typed::<EContext<'s>>(0) }
    }
}

/// Fallback error-recovered context for rule `e`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EErrorContext<'s>(Tree<'s>);

impl<'s> Deref for EErrorContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> From<EErrorContext<'s>> for EContext<'s> {
    #[inline]
    fn from(ctx: EErrorContext<'s>) -> Self {
        Self::Error(ctx)
    }
}

impl<'s> TryFrom<Tree<'s>> for EErrorContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_alt_tree(tree, RULE_e, None, &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> EErrorContext<'s> {
    /// The zero-based rule index of this context in its grammar.
    pub const RULE_INDEX: u32 = RULE_e;

    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }
}

/// Typed rule context for `blk`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BlkContext<'s>(Tree<'s>);

impl<'s> Deref for BlkContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> FromRuleTree<'s> for BlkContext<'s> {
    #[inline]
    unsafe fn from_rule_tree_unchecked(tree: Tree<'s>) -> Self {
        Self(tree)
    }
}

impl<'s> TypedNode<'s> for BlkContext<'s> {
    const RULE_INDEX: u32 = RULE_blk;

    #[inline]
    fn as_tree(self) -> Tree<'s> {
        self.0
    }
}

impl<'s> TryFrom<Tree<'s>> for BlkContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_rule_tree(tree, RULE_blk, &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> BlkContext<'s> {
    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    #[inline]
    pub fn s(&self) -> Option<SContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.child_by_rule_typed::<SContext<'s>>(0) }
    }
}
