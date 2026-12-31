// Generated from LabelKinds.g4 by dbt-antlr 0.20
// Typed FFI lexer constants and client for `LabelKindsLexer`.

use dbt_antlr_runtime::ffi::client::{
    BindError, ExpectedLexer, Grammar, GrammarBundle, LexSession, ParseError,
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
pub const DEFAULT_TOKEN_CHANNEL: i32 = 0;
#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const HIDDEN: i32 = 1;

#[allow(dead_code, missing_docs, non_upper_case_globals)]
pub const DEFAULT_MODE: u32 = 0;

#[allow(dead_code)]
const EXPECTED: ExpectedLexer<'static> = ExpectedLexer {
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

/// Typed FFI client for the `LabelKindsLexer` lexer.
#[allow(dead_code, missing_docs, non_camel_case_types)]
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LabelKindsLexerClient {
    grammar: Grammar,
}

#[allow(clippy::all, clippy::pedantic, dead_code, missing_docs, non_snake_case)]
impl LabelKindsLexerClient {
    /// Binds to [`BUNDLE_NAME`] in `bundle` and validates the lexer token tables.
    pub fn bind(bundle: &GrammarBundle) -> Result<Self, BindError> {
        Self::bind_as(bundle, BUNDLE_NAME)
    }

    /// Binds to `grammar_name` in `bundle` and validates the lexer token tables.
    pub fn bind_as(bundle: &GrammarBundle, grammar_name: &str) -> Result<Self, BindError> {
        let grammar = bundle.grammar(grammar_name)?;
        grammar.validate_expected_lexer(&EXPECTED)?;
        Ok(Self { grammar })
    }

    /// Returns the bound [`Grammar`].
    #[inline]
    pub fn grammar(&self) -> &Grammar {
        &self.grammar
    }

    /// Lexes `input` from [`DEFAULT_MODE`] in strict mode.
    pub fn lex<'i>(&self, input: &'i str) -> Result<LexSession<'i>, ParseError> {
        self.grammar.lex(input)
    }

    /// Lexes `input` from lexer mode `mode` in strict mode.
    pub fn lex_mode<'i>(&self, mode: u32, input: &'i str) -> Result<LexSession<'i>, ParseError> {
        self.grammar.lex_mode(mode, input)
    }

    /// Lexes `input` from lexer mode `mode` in recovery mode.
    pub fn lex_recovering<'i>(
        &self,
        mode: u32,
        input: &'i str,
    ) -> Result<LexSession<'i>, ParseError> {
        self.grammar.lex_recovering(mode, input)
    }

    /// Lexes UTF-8 `input` bytes from lexer mode `mode` in strict mode.
    pub fn lex_bytes<'i>(&self, mode: u32, input: &'i [u8]) -> Result<LexSession<'i>, ParseError> {
        self.grammar.lex_bytes(mode, input)
    }

    /// Lexes UTF-8 `input` bytes from lexer mode `mode` in recovery mode.
    pub fn lex_recovering_bytes<'i>(
        &self,
        mode: u32,
        input: &'i [u8],
    ) -> Result<LexSession<'i>, ParseError> {
        self.grammar.lex_recovering_bytes(mode, input)
    }

    /// Lexes owned UTF-8 `input` bytes from lexer mode `mode` in strict mode.
    pub fn lex_owned(
        &self,
        mode: u32,
        input: impl Into<Box<[u8]>>,
    ) -> Result<LexSession<'static>, ParseError> {
        self.grammar.lex_owned(mode, input)
    }

    /// Lexes owned UTF-8 `input` bytes from lexer mode `mode` in recovery mode.
    pub fn lex_recovering_owned(
        &self,
        mode: u32,
        input: impl Into<Box<[u8]>>,
    ) -> Result<LexSession<'static>, ParseError> {
        self.grammar.lex_recovering_owned(mode, input)
    }
}
