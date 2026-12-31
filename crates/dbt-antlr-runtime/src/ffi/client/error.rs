//! Error and diagnostic types for the safe FFI client API.

use std::error::Error;
use std::fmt;
use std::ops::Range;

pub use crate::ffi::grammar::GrammarInfoError;
pub use crate::ffi::loader::{BoxedLoaderError, LoadError};

/// The recognizer stage that reported a [`SyntaxDiagnostic`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ErrorOrigin {
    /// The lexer found no token at the current input position.
    Lexer,
    /// The parser found an unexpected token.
    Parser,
}

impl fmt::Display for ErrorOrigin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Lexer => f.write_str("lexer"),
            Self::Parser => f.write_str("parser"),
        }
    }
}

/// A syntax error that a parse or a lex reported.
///
/// This type owns its message and can outlive the session that produced it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SyntaxDiagnostic {
    /// The line of the error (1-based).
    pub line: u32,
    /// The column of the error in Unicode code points (0-based), or -1.
    pub column: i32,
    /// The error message, for example `missing ')' at '}'`.
    pub message: String,
    /// The recognizer that reported the error.
    pub origin: ErrorOrigin,
    /// The type of the offending token, or `None` for lexer errors.
    pub token_type: Option<i32>,
    /// The token stream index of the offending token, or `None`.
    pub token_index: Option<usize>,
    /// The UTF-8 byte offset where the offending input starts, or `None`.
    pub start_byte: Option<usize>,
    /// The UTF-8 byte offset of the last byte of the offending token
    /// (inclusive), or `None`.
    pub stop_byte: Option<usize>,
}

impl SyntaxDiagnostic {
    /// Returns the exclusive UTF-8 byte range of the offending token, or `None`
    /// when the diagnostic has no token span.
    pub fn byte_span(&self) -> Option<Range<usize>> {
        let start = self.start_byte?;
        match self.stop_byte {
            Some(stop) => {
                let end = stop.checked_add(1)?.max(start);
                Some(start..end)
            }
            None if self.origin == ErrorOrigin::Parser && start == 0 => Some(0..0),
            None => None,
        }
    }
}

impl fmt::Display for SyntaxDiagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}:{} {}", self.line, self.column, self.message)
    }
}

/// An error that occurs when a client looks up a grammar in a bundle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GrammarError {
    /// The bundle exports no grammar with this name.
    NotFound {
        /// The requested grammar name.
        name: String,
    },
    /// The bundle returned a NULL descriptor for a valid grammar ID.
    NullDescriptor {
        /// The requested grammar name.
        name: String,
        /// The grammar ID that `antlr_grammar_lookup` returned.
        grammar_id: i32,
    },
    /// The static grammar descriptor failed structural validation.
    InvalidDescriptor {
        /// The requested grammar name.
        name: String,
        /// The validation error.
        source: GrammarInfoError,
    },
}

impl fmt::Display for GrammarError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound { name } => write!(
                f,
                "the bundle exports no grammar `{name}`: export it with dbt_antlr_runtime::ffi::export_grammars!"
            ),
            Self::NullDescriptor { name, grammar_id } => write!(
                f,
                "antlr_grammar_info returned NULL for grammar `{name}` (id {grammar_id})"
            ),
            Self::InvalidDescriptor { name, source } => {
                write!(f, "grammar `{name}` has an invalid descriptor: {source}")
            }
        }
    }
}

impl Error for GrammarError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidDescriptor { source, .. } => Some(source),
            Self::NotFound { .. } | Self::NullDescriptor { .. } => None,
        }
    }
}

/// An error that occurs when a parse or a lex fails.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseError {
    /// Strict mode stopped because the input had one or more syntax errors.
    Syntax {
        /// The syntax errors in report order.
        errors: Box<[SyntaxDiagnostic]>,
    },
    /// The rule index is out of range or cannot start a parse.
    InvalidRule {
        /// The grammar name.
        grammar: String,
        /// The requested rule index.
        rule_index: u32,
        /// The detail message from the runtime.
        message: String,
    },
    /// The grammar has no rule with the requested name.
    InvalidRuleName {
        /// The grammar name.
        grammar: String,
        /// The requested rule name.
        rule_name: String,
    },
    /// The lexer of the grammar has no mode with the requested index.
    InvalidMode {
        /// The grammar name.
        grammar: String,
        /// The requested mode index.
        mode: u32,
        /// The detail message from the runtime.
        message: String,
    },
    /// The input bytes are not valid UTF-8.
    InvalidUtf8 {
        /// The detail message.
        message: String,
    },
    /// The input pointer or length is not valid for the runtime.
    InvalidInput {
        /// The detail message.
        message: String,
    },
    /// The bundle rejected the grammar ID.
    InvalidGrammar {
        /// The rejected grammar ID.
        grammar_id: i32,
        /// The detail message.
        message: String,
    },
    /// The recognizer stopped without a usable result.
    ///
    /// Causes include an arena allocation limit, a recursion limit, or a caught
    /// recognizer panic.
    Fatal {
        /// The detail message.
        message: String,
        /// The syntax errors reported before the recognizer stopped.
        errors: Box<[SyntaxDiagnostic]>,
    },
}

impl ParseError {
    /// Returns the syntax diagnostics carried by this error, if any.
    pub fn syntax_errors(&self) -> &[SyntaxDiagnostic] {
        match self {
            Self::Syntax { errors } | Self::Fatal { errors, .. } => errors,
            Self::InvalidRule { .. }
            | Self::InvalidRuleName { .. }
            | Self::InvalidMode { .. }
            | Self::InvalidUtf8 { .. }
            | Self::InvalidInput { .. }
            | Self::InvalidGrammar { .. } => &[],
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax { errors } => match errors.split_first() {
                Some((first, [])) => write!(f, "{first}"),
                Some((first, rest)) => write!(f, "{first} (and {} more)", rest.len()),
                None => f.write_str("syntax error"),
            },
            Self::InvalidRule { message, .. }
            | Self::InvalidMode { message, .. }
            | Self::InvalidUtf8 { message }
            | Self::InvalidInput { message }
            | Self::InvalidGrammar { message, .. }
            | Self::Fatal { message, .. } => f.write_str(message),
            Self::InvalidRuleName { grammar, rule_name } => {
                write!(f, "grammar `{grammar}` has no rule `{rule_name}`")
            }
        }
    }
}

impl Error for ParseError {}
