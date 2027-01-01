// Generated from KeywordsParser.g4 by dbt-antlr 0.21
// Typed zero-copy FFI client views for the `KeywordsParser` grammar.

use std::ops::Deref;

use dbt_antlr_runtime::ffi::client::{
    BindError, ExpectedGrammar,
    ExpectedRule as __ExpectedRule, FromRuleTree, Grammar, GrammarBundle,
    NodeConversionError,
    ParseError,
    RuleChildrenIter,
    Token,
    TokensByTypeIter,
    Tree, TypedNode,
    TypedParseSession, TypedRule as __TypedRule,
    check_rule_tree,
};

/// Default export name of this grammar in `export_grammars!`.
#[allow(dead_code, missing_docs)]
pub const BUNDLE_NAME: &str = "keywords";

#[allow(dead_code, missing_docs)]
pub const EOF: i32 = -1;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const CLASS: i32 = 1;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const LAMBDA: i32 = 2;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const BOOM: i32 = 3;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const ID: i32 = 4;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const WS: i32 = 5;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const COMMENT: i32 = 6;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const DIRECTIVE: i32 = 7;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const CRASH: i32 = 8;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const OPEN: i32 = 9;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const CLOSE: i32 = 10;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const ESCAPE: i32 = 11;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const TEXT: i32 = 12;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const END: i32 = 13;

#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const RULE_from: u32 = 0;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const RULE_statement: u32 = 1;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const RULE_class: u32 = 2;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const RULE_lambda: u32 = 3;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const RULE_nested: u32 = 4;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const RULE_boom: u32 = 5;

#[allow(dead_code)]
const EXPECTED: ExpectedGrammar<'static> = ExpectedGrammar {
    rules: &[
        __ExpectedRule {
            name: "from",
            is_entry: true,
            alt_labels: &[],
            label_tables: &[&[]],
        },
        __ExpectedRule {
            name: "statement",
            is_entry: true,
            alt_labels: &[],
            label_tables: &[&[]],
        },
        __ExpectedRule {
            name: "class",
            is_entry: true,
            alt_labels: &[],
            label_tables: &[&[]],
        },
        __ExpectedRule {
            name: "lambda",
            is_entry: true,
            alt_labels: &[],
            label_tables: &[&[]],
        },
        __ExpectedRule {
            name: "nested",
            is_entry: false,
            alt_labels: &[],
            label_tables: &[&[]],
        },
        __ExpectedRule {
            name: "boom",
            is_entry: true,
            alt_labels: &[],
            label_tables: &[&[]],
        },
    ],
    symbolic_names: &[
        None,
        Some("CLASS"),
        Some("LAMBDA"),
        Some("BOOM"),
        Some("ID"),
        Some("WS"),
        Some("COMMENT"),
        Some("DIRECTIVE"),
        Some("CRASH"),
        Some("OPEN"),
        Some("CLOSE"),
        Some("ESCAPE"),
        Some("TEXT"),
        Some("END"),
    ],
    literal_names: &[
        None,
        Some("'class'"),
        Some("'lambda'"),
        Some("'boom'"),
        None,
        None,
        None,
        None,
        Some("'!'"),
        None,
        None,
        None,
        None,
        Some("'end'"),
    ],
};

/// Typed FFI client for the `KeywordsParser` parser.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct KeywordsParserClient {
    grammar: Grammar,
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl KeywordsParserClient {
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

    /// Parses `input` from rule `from` in strict mode.
    pub fn from<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, FromRule>, ParseError> {
        let session = self.grammar.parse(RULE_from, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `from` in recovery mode.
    pub fn from_recovering<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, FromRule>, ParseError> {
        let session = self.grammar.parse_recovering(RULE_from, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `from` in strict mode.
    pub fn from_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, FromRule>, ParseError> {
        let session = self.grammar.parse_bytes(RULE_from, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `from` in recovery mode.
    pub fn from_recovering_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, FromRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_bytes(RULE_from, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `from` in strict mode.
    pub fn from_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, FromRule>, ParseError> {
        let session = self.grammar.parse_owned(RULE_from, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `from` in recovery mode.
    pub fn from_recovering_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, FromRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_owned(RULE_from, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `statement` in strict mode.
    pub fn statement<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, StatementRule>, ParseError> {
        let session = self.grammar.parse(RULE_statement, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `statement` in recovery mode.
    pub fn statement_recovering<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, StatementRule>, ParseError> {
        let session = self.grammar.parse_recovering(RULE_statement, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `statement` in strict mode.
    pub fn statement_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, StatementRule>, ParseError> {
        let session = self.grammar.parse_bytes(RULE_statement, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `statement` in recovery mode.
    pub fn statement_recovering_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, StatementRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_bytes(RULE_statement, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `statement` in strict mode.
    pub fn statement_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, StatementRule>, ParseError> {
        let session = self.grammar.parse_owned(RULE_statement, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `statement` in recovery mode.
    pub fn statement_recovering_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, StatementRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_owned(RULE_statement, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `class` in strict mode.
    pub fn class<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, ClassRule>, ParseError> {
        let session = self.grammar.parse(RULE_class, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `class` in recovery mode.
    pub fn class_recovering<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, ClassRule>, ParseError> {
        let session = self.grammar.parse_recovering(RULE_class, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `class` in strict mode.
    pub fn class_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, ClassRule>, ParseError> {
        let session = self.grammar.parse_bytes(RULE_class, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `class` in recovery mode.
    pub fn class_recovering_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, ClassRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_bytes(RULE_class, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `class` in strict mode.
    pub fn class_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, ClassRule>, ParseError> {
        let session = self.grammar.parse_owned(RULE_class, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `class` in recovery mode.
    pub fn class_recovering_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, ClassRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_owned(RULE_class, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `lambda` in strict mode.
    pub fn lambda<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, LambdaRule>, ParseError> {
        let session = self.grammar.parse(RULE_lambda, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `lambda` in recovery mode.
    pub fn lambda_recovering<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, LambdaRule>, ParseError> {
        let session = self.grammar.parse_recovering(RULE_lambda, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `lambda` in strict mode.
    pub fn lambda_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, LambdaRule>, ParseError> {
        let session = self.grammar.parse_bytes(RULE_lambda, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `lambda` in recovery mode.
    pub fn lambda_recovering_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, LambdaRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_bytes(RULE_lambda, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `lambda` in strict mode.
    pub fn lambda_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, LambdaRule>, ParseError> {
        let session = self.grammar.parse_owned(RULE_lambda, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `lambda` in recovery mode.
    pub fn lambda_recovering_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, LambdaRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_owned(RULE_lambda, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `boom` in strict mode.
    pub fn boom<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, BoomRule>, ParseError> {
        let session = self.grammar.parse(RULE_boom, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses `input` from rule `boom` in recovery mode.
    pub fn boom_recovering<'i>(
        &self,
        input: &'i str,
    ) -> Result<TypedParseSession<'i, BoomRule>, ParseError> {
        let session = self.grammar.parse_recovering(RULE_boom, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `boom` in strict mode.
    pub fn boom_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, BoomRule>, ParseError> {
        let session = self.grammar.parse_bytes(RULE_boom, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses UTF-8 `input` bytes from rule `boom` in recovery mode.
    pub fn boom_recovering_bytes<'i>(
        &self,
        input: &'i [u8],
    ) -> Result<TypedParseSession<'i, BoomRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_bytes(RULE_boom, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `boom` in strict mode.
    pub fn boom_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, BoomRule>, ParseError> {
        let session = self.grammar.parse_owned(RULE_boom, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }

    /// Parses owned UTF-8 `input` bytes from rule `boom` in recovery mode.
    pub fn boom_recovering_owned(
        &self,
        input: impl Into<Box<[u8]>>,
    ) -> Result<TypedParseSession<'static, BoomRule>, ParseError> {
        let session = self
            .grammar
            .parse_recovering_owned(RULE_boom, input)?;
        // SAFETY: `bind_as` validated `self.grammar` against `EXPECTED`.
        Ok(unsafe { TypedParseSession::from_session_unchecked(session) })
    }
}

/// Entry rule marker for `from`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FromRule {}

impl __TypedRule for FromRule {
    type Node<'s> = FromContext<'s>;
    const RULE_INDEX: u32 = RULE_from;
}

/// Entry rule marker for `statement`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatementRule {}

impl __TypedRule for StatementRule {
    type Node<'s> = StatementContext<'s>;
    const RULE_INDEX: u32 = RULE_statement;
}

/// Entry rule marker for `class`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassRule {}

impl __TypedRule for ClassRule {
    type Node<'s> = ClassContext<'s>;
    const RULE_INDEX: u32 = RULE_class;
}

/// Entry rule marker for `lambda`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LambdaRule {}

impl __TypedRule for LambdaRule {
    type Node<'s> = LambdaContext<'s>;
    const RULE_INDEX: u32 = RULE_lambda;
}

/// Entry rule marker for `boom`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoomRule {}

impl __TypedRule for BoomRule {
    type Node<'s> = BoomContext<'s>;
    const RULE_INDEX: u32 = RULE_boom;
}

/// Typed rule context for `from`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FromContext<'s>(Tree<'s>);

impl<'s> Deref for FromContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> FromRuleTree<'s> for FromContext<'s> {
    #[inline]
    unsafe fn from_rule_tree_unchecked(tree: Tree<'s>) -> Self {
        Self(tree)
    }
}

impl<'s> TypedNode<'s> for FromContext<'s> {
    const RULE_INDEX: u32 = RULE_from;

    #[inline]
    fn as_tree(self) -> Tree<'s> {
        self.0
    }
}

impl<'s> TryFrom<Tree<'s>> for FromContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_rule_tree(tree, RULE_from, &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> FromContext<'s> {
    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    #[inline]
    pub fn EOF(&self) -> Option<Token<'s>> {
        self.0.token_by_type(-1, 0)
    }
    #[inline]
    pub fn statement(&self, i: usize) -> Option<StatementContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.child_by_rule_typed::<StatementContext<'s>>(i) }
    }

    #[inline]
    pub fn statement_iter(&self) -> RuleChildrenIter<'s, StatementContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.children_by_rule_typed::<StatementContext<'s>>() }
    }

    pub fn statement_all(&self) -> Vec<StatementContext<'s>> {
        self.statement_iter().collect()
    }
}

/// Typed rule context for `statement`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct StatementContext<'s>(Tree<'s>);

impl<'s> Deref for StatementContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> FromRuleTree<'s> for StatementContext<'s> {
    #[inline]
    unsafe fn from_rule_tree_unchecked(tree: Tree<'s>) -> Self {
        Self(tree)
    }
}

impl<'s> TypedNode<'s> for StatementContext<'s> {
    const RULE_INDEX: u32 = RULE_statement;

    #[inline]
    fn as_tree(self) -> Tree<'s> {
        self.0
    }
}

impl<'s> TryFrom<Tree<'s>> for StatementContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_rule_tree(tree, RULE_statement, &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> StatementContext<'s> {
    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    #[inline]
    pub fn class(&self) -> Option<ClassContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.child_by_rule_typed::<ClassContext<'s>>(0) }
    }
    #[inline]
    pub fn lambda(&self) -> Option<LambdaContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.child_by_rule_typed::<LambdaContext<'s>>(0) }
    }
    #[inline]
    pub fn boom(&self) -> Option<BoomContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.child_by_rule_typed::<BoomContext<'s>>(0) }
    }
}

/// Typed rule context for `class`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ClassContext<'s>(Tree<'s>);

impl<'s> Deref for ClassContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> FromRuleTree<'s> for ClassContext<'s> {
    #[inline]
    unsafe fn from_rule_tree_unchecked(tree: Tree<'s>) -> Self {
        Self(tree)
    }
}

impl<'s> TypedNode<'s> for ClassContext<'s> {
    const RULE_INDEX: u32 = RULE_class;

    #[inline]
    fn as_tree(self) -> Tree<'s> {
        self.0
    }
}

impl<'s> TryFrom<Tree<'s>> for ClassContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_rule_tree(tree, RULE_class, &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> ClassContext<'s> {
    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    #[inline]
    pub fn CLASS(&self) -> Option<Token<'s>> {
        self.0.token_by_type(1, 0)
    }
    #[inline]
    pub fn ID(&self, i: usize) -> Option<Token<'s>> {
        self.0.token_by_type(4, i)
    }

    #[inline]
    pub fn ID_iter(&self) -> TokensByTypeIter<'s> {
        self.0.tokens_by_type(4)
    }

    pub fn ID_all(&self) -> Vec<Token<'s>> {
        self.ID_iter().collect()
    }
}

/// Typed rule context for `lambda`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LambdaContext<'s>(Tree<'s>);

impl<'s> Deref for LambdaContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> FromRuleTree<'s> for LambdaContext<'s> {
    #[inline]
    unsafe fn from_rule_tree_unchecked(tree: Tree<'s>) -> Self {
        Self(tree)
    }
}

impl<'s> TypedNode<'s> for LambdaContext<'s> {
    const RULE_INDEX: u32 = RULE_lambda;

    #[inline]
    fn as_tree(self) -> Tree<'s> {
        self.0
    }
}

impl<'s> TryFrom<Tree<'s>> for LambdaContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_rule_tree(tree, RULE_lambda, &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> LambdaContext<'s> {
    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    #[inline]
    pub fn LAMBDA(&self) -> Option<Token<'s>> {
        self.0.token_by_type(2, 0)
    }
    #[inline]
    pub fn nested(&self) -> Option<NestedContext<'s>> {
        // SAFETY: This context was created from a grammar validated against `EXPECTED`.
        unsafe { self.0.child_by_rule_typed::<NestedContext<'s>>(0) }
    }
}

/// Typed rule context for `nested`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct NestedContext<'s>(Tree<'s>);

impl<'s> Deref for NestedContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> FromRuleTree<'s> for NestedContext<'s> {
    #[inline]
    unsafe fn from_rule_tree_unchecked(tree: Tree<'s>) -> Self {
        Self(tree)
    }
}

impl<'s> TypedNode<'s> for NestedContext<'s> {
    const RULE_INDEX: u32 = RULE_nested;

    #[inline]
    fn as_tree(self) -> Tree<'s> {
        self.0
    }
}

impl<'s> TryFrom<Tree<'s>> for NestedContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_rule_tree(tree, RULE_nested, &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> NestedContext<'s> {
    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    #[inline]
    pub fn ID(&self) -> Option<Token<'s>> {
        self.0.token_by_type(4, 0)
    }
}

/// Typed rule context for `boom`.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct BoomContext<'s>(Tree<'s>);

impl<'s> Deref for BoomContext<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Tree<'s> {
        &self.0
    }
}

impl<'s> FromRuleTree<'s> for BoomContext<'s> {
    #[inline]
    unsafe fn from_rule_tree_unchecked(tree: Tree<'s>) -> Self {
        Self(tree)
    }
}

impl<'s> TypedNode<'s> for BoomContext<'s> {
    const RULE_INDEX: u32 = RULE_boom;

    #[inline]
    fn as_tree(self) -> Tree<'s> {
        self.0
    }
}

impl<'s> TryFrom<Tree<'s>> for BoomContext<'s> {
    type Error = NodeConversionError;

    fn try_from(tree: Tree<'s>) -> Result<Self, NodeConversionError> {
        check_rule_tree(tree, RULE_boom, &EXPECTED).map(Self)
    }
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl<'s> BoomContext<'s> {
    /// Returns the underlying untyped [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    #[inline]
    pub fn BOOM(&self) -> Option<Token<'s>> {
        self.0.token_by_type(3, 0)
    }
}
