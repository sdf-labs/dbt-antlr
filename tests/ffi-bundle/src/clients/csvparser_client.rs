// Generated from CSV.g4 by dbt-antlr 0.20
// Typed zero-copy FFI client views for the `CSV` grammar.

use std::ops::Deref;

use dbt_antlr_runtime::ffi::client::{
    BindError, ExpectedGrammar,
    ExpectedRule as __ExpectedRule, FromRuleTree, Grammar, GrammarBundle,
    NodeConversionError,
    ParseError,
    RuleChildrenIter,
    Token,
    Tree, TypedNode,
    TypedParseSession, TypedRule as __TypedRule,
    check_rule_tree,
};

/// Default export name of this grammar in `export_grammars!`.
#[allow(dead_code, missing_docs)]
pub const BUNDLE_NAME: &str = "csv";

#[allow(dead_code, missing_docs)]
pub const EOF: i32 = -1;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const T__0: i32 = 1;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const T__1: i32 = 2;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const T__2: i32 = 3;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const WS: i32 = 4;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const TEXT: i32 = 5;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const STRING: i32 = 6;

#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const RULE_csvFile: u32 = 0;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const RULE_hdr: u32 = 1;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const RULE_row: u32 = 2;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const RULE_field: u32 = 3;

#[allow(dead_code)]
const EXPECTED: ExpectedGrammar<'static> = ExpectedGrammar {
    rules: &[
        __ExpectedRule {
            name: "csvFile",
            is_entry: true,
            alt_labels: &[],
            label_tables: &[&[]],
        },
        __ExpectedRule {
            name: "hdr",
            is_entry: true,
            alt_labels: &[],
            label_tables: &[&[]],
        },
        __ExpectedRule {
            name: "row",
            is_entry: true,
            alt_labels: &[],
            label_tables: &[&[]],
        },
        __ExpectedRule {
            name: "field",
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
        Some("WS"),
        Some("TEXT"),
        Some("STRING"),
    ],
    literal_names: &[
        None,
        Some("','"),
        Some("'\\r'"),
        Some("'\\n'"),
    ],
};

/// Typed FFI client for the `CSVParser` parser.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CSVParserClient {
    grammar: Grammar,
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl CSVParserClient {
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

    /// Parses `input` from rule `csvFile` in strict mode.
    pub fn csvFile<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, CsvFileRule>, ParseError> {
        let session = self.grammar.parse(RULE_csvFile, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `csvFile` in recovery mode.
    pub fn csvFile_recovering<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, CsvFileRule>, ParseError> {
        let session = self.grammar.parse_recovering(RULE_csvFile, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `csvFile` in strict mode.
    pub fn csvFile_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, CsvFileRule>, ParseError> {
        let session = self.grammar.parse_bytes(RULE_csvFile, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `csvFile` in recovery mode.
    pub fn csvFile_recovering_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, CsvFileRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_bytes(RULE_csvFile, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `csvFile` in strict mode.
    pub fn csvFile_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, CsvFileRule>, ParseError> {
        let session = self.grammar.parse_owned(RULE_csvFile, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `csvFile` in recovery mode.
    pub fn csvFile_recovering_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, CsvFileRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_owned(RULE_csvFile, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `hdr` in strict mode.
    pub fn hdr<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, HdrRule>, ParseError> {
        let session = self.grammar.parse(RULE_hdr, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `hdr` in recovery mode.
    pub fn hdr_recovering<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, HdrRule>, ParseError> {
        let session = self.grammar.parse_recovering(RULE_hdr, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `hdr` in strict mode.
    pub fn hdr_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, HdrRule>, ParseError> {
        let session = self.grammar.parse_bytes(RULE_hdr, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `hdr` in recovery mode.
    pub fn hdr_recovering_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, HdrRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_bytes(RULE_hdr, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `hdr` in strict mode.
    pub fn hdr_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, HdrRule>, ParseError> {
        let session = self.grammar.parse_owned(RULE_hdr, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `hdr` in recovery mode.
    pub fn hdr_recovering_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, HdrRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_owned(RULE_hdr, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `row` in strict mode.
    pub fn row<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, RowRule>, ParseError> {
        let session = self.grammar.parse(RULE_row, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `row` in recovery mode.
    pub fn row_recovering<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, RowRule>, ParseError> {
        let session = self.grammar.parse_recovering(RULE_row, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `row` in strict mode.
    pub fn row_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, RowRule>, ParseError> {
        let session = self.grammar.parse_bytes(RULE_row, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `row` in recovery mode.
    pub fn row_recovering_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, RowRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_bytes(RULE_row, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `row` in strict mode.
    pub fn row_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, RowRule>, ParseError> {
        let session = self.grammar.parse_owned(RULE_row, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `row` in recovery mode.
    pub fn row_recovering_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, RowRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_owned(RULE_row, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `field` in strict mode.
    pub fn field<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, FieldRule>, ParseError> {
        let session = self.grammar.parse(RULE_field, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `field` in recovery mode.
    pub fn field_recovering<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, FieldRule>, ParseError> {
        let session = self.grammar.parse_recovering(RULE_field, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `field` in strict mode.
    pub fn field_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, FieldRule>, ParseError> {
        let session = self.grammar.parse_bytes(RULE_field, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `field` in recovery mode.
    pub fn field_recovering_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, FieldRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_bytes(RULE_field, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `field` in strict mode.
    pub fn field_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, FieldRule>, ParseError> {
        let session = self.grammar.parse_owned(RULE_field, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `field` in recovery mode.
    pub fn field_recovering_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, FieldRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_owned(RULE_field, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }
}

/// Entry rule marker for `csvFile`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CsvFileRule {}

impl __TypedRule for CsvFileRule {
    type Node<'s> = CsvFileContext<'s>;
    const RULE_INDEX: u32 = RULE_csvFile;
}

/// Entry rule marker for `hdr`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HdrRule {}

impl __TypedRule for HdrRule {
    type Node<'s> = HdrContext<'s>;
    const RULE_INDEX: u32 = RULE_hdr;
}

/// Entry rule marker for `row`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowRule {}

impl __TypedRule for RowRule {
    type Node<'s> = RowContext<'s>;
    const RULE_INDEX: u32 = RULE_row;
}

/// Entry rule marker for `field`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldRule {}

impl __TypedRule for FieldRule {
    type Node<'s> = FieldContext<'s>;
    const RULE_INDEX: u32 = RULE_field;
}

/// Typed rule context for `csvFile`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CsvFileContext<'s>(Tree<'s>);

impl<'s> Deref for CsvFileContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> FromRuleTree<'s> for CsvFileContext<'s> {
    #[inline]
    unsafe fn from_rule_tree_unchecked(tree: Tree<'s>) -> Self {
        Self(tree)
    }
}

impl<'s> TypedNode<'s> for CsvFileContext<'s> {
    const RULE_INDEX: u32 = RULE_csvFile;

    #[inline]
    fn as_tree(self) -> Tree<'s> {
        self.0
    }
}

impl<'s> TryFrom<Tree<'s>> for CsvFileContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_rule_tree(tree, RULE_csvFile, &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> CsvFileContext<'s> {
    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    #[inline]
    pub fn hdr(&self) -> Option<HdrContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.child_by_rule_typed::<HdrContext<'s>>(0) }
    }
    #[inline]
    pub fn row(&self, i: usize) -> Option<RowContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.child_by_rule_typed::<RowContext<'s>>(i) }
    }

    #[inline]
    pub fn row_iter(&self) -> RuleChildrenIter<'s, RowContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.children_by_rule_typed::<RowContext<'s>>() }
    }

    pub fn row_all(&self) -> Vec<RowContext<'s>> {
        self.row_iter().collect()
    }
}

/// Typed rule context for `hdr`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct HdrContext<'s>(Tree<'s>);

impl<'s> Deref for HdrContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> FromRuleTree<'s> for HdrContext<'s> {
    #[inline]
    unsafe fn from_rule_tree_unchecked(tree: Tree<'s>) -> Self {
        Self(tree)
    }
}

impl<'s> TypedNode<'s> for HdrContext<'s> {
    const RULE_INDEX: u32 = RULE_hdr;

    #[inline]
    fn as_tree(self) -> Tree<'s> {
        self.0
    }
}

impl<'s> TryFrom<Tree<'s>> for HdrContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_rule_tree(tree, RULE_hdr, &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> HdrContext<'s> {
    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    #[inline]
    pub fn row(&self) -> Option<RowContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.child_by_rule_typed::<RowContext<'s>>(0) }
    }
}

/// Typed rule context for `row`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RowContext<'s>(Tree<'s>);

impl<'s> Deref for RowContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> FromRuleTree<'s> for RowContext<'s> {
    #[inline]
    unsafe fn from_rule_tree_unchecked(tree: Tree<'s>) -> Self {
        Self(tree)
    }
}

impl<'s> TypedNode<'s> for RowContext<'s> {
    const RULE_INDEX: u32 = RULE_row;

    #[inline]
    fn as_tree(self) -> Tree<'s> {
        self.0
    }
}

impl<'s> TryFrom<Tree<'s>> for RowContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_rule_tree(tree, RULE_row, &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> RowContext<'s> {
    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    #[inline]
    pub fn field(&self, i: usize) -> Option<FieldContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.child_by_rule_typed::<FieldContext<'s>>(i) }
    }

    #[inline]
    pub fn field_iter(&self) -> RuleChildrenIter<'s, FieldContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.children_by_rule_typed::<FieldContext<'s>>() }
    }

    pub fn field_all(&self) -> Vec<FieldContext<'s>> {
        self.field_iter().collect()
    }
}

/// Typed rule context for `field`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FieldContext<'s>(Tree<'s>);

impl<'s> Deref for FieldContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> FromRuleTree<'s> for FieldContext<'s> {
    #[inline]
    unsafe fn from_rule_tree_unchecked(tree: Tree<'s>) -> Self {
        Self(tree)
    }
}

impl<'s> TypedNode<'s> for FieldContext<'s> {
    const RULE_INDEX: u32 = RULE_field;

    #[inline]
    fn as_tree(self) -> Tree<'s> {
        self.0
    }
}

impl<'s> TryFrom<Tree<'s>> for FieldContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_rule_tree(tree, RULE_field, &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> FieldContext<'s> {
    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    #[inline]
    pub fn TEXT(&self) -> Option<Token<'s>> {
        self.0.token_by_type(5, 0)
    }
    #[inline]
    pub fn STRING(&self) -> Option<Token<'s>> {
        self.0.token_by_type(6, 0)
    }
}
