//! Sessions: the owner of a parse tree or a token list, its arena, and its
//! diagnostics.

use std::any::Any;
use std::cell::RefCell;
use std::ffi::c_void;
use std::panic::{self, AssertUnwindSafe};
use std::ptr;
use std::rc::Rc;

use crate::error_listener::ErrorListener;
use crate::errors::{ANTLRError, ANTLRErrorKind};
use crate::recognizer::Recognizer;
use crate::token::Token;
use crate::Arena;

use super::grammar::{AntlrStr, Grammar, LexOutput, ParseOutput};
use super::overlay::{AntlrToken, AntlrTreeNode};

/// `AntlrSessionInfo::status`: the call produced its result. A parse tree can
/// contain error nodes, and a token list can omit input that the lexer did
/// not recognize: examine `AntlrSessionInfo::syntax_error_count`.
pub const ANTLR_STATUS_OK: i32 = 0;
/// `AntlrSessionInfo::status`: the call stopped without a result, for example
/// because it reached an arena allocation limit or because an action
/// panicked. `AntlrSessionInfo::message` tells the cause.
pub const ANTLR_STATUS_FATAL: i32 = 1;
/// `AntlrSessionInfo::status`: the grammar ID is not valid.
pub const ANTLR_STATUS_INVALID_GRAMMAR: i32 = 2;
/// `AntlrSessionInfo::status`: the rule index is not valid, or the rule
/// cannot start a parse.
pub const ANTLR_STATUS_INVALID_RULE: i32 = 3;
/// `AntlrSessionInfo::status`: the input is not valid UTF-8.
pub const ANTLR_STATUS_INVALID_UTF8: i32 = 4;
/// `AntlrSessionInfo::status`: the input pointer is NULL, or the input is
/// too large for the 32-bit offsets of tokens.
pub const ANTLR_STATUS_INVALID_INPUT: i32 = 5;
/// `AntlrSessionInfo::status`: the lexer of the grammar has no mode with the
/// given index.
pub const ANTLR_STATUS_INVALID_MODE: i32 = 6;

/// `AntlrSyntaxError::origin`: the lexer found no token at the input
/// position.
pub const ANTLR_ERROR_ORIGIN_LEXER: u8 = 0;
/// `AntlrSyntaxError::origin`: the parser found an unexpected token.
pub const ANTLR_ERROR_ORIGIN_PARSER: u8 = 1;

/// A syntax error that the lexer or the parser reported.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AntlrSyntaxError {
    /// The error message, for example `extraneous input 'x' expecting ID`.
    pub message: AntlrStr,
    /// The line of the error (1-based).
    pub line: u32,
    /// The column of the error in Unicode code points (0-based), or -1.
    pub column: i32,
    /// The type of the offending token, or 0 when there is no offending
    /// token (lexer errors).
    pub token_type: i32,
    /// The token stream index of the offending token, or -1.
    pub token_index: i32,
    /// The UTF-8 byte offset where the offending input starts, or -1.
    pub start: i32,
    /// The UTF-8 byte offset of the last byte of the offending token
    /// (inclusive), or -1.
    pub stop: i32,
    /// `ANTLR_ERROR_ORIGIN_LEXER` or `ANTLR_ERROR_ORIGIN_PARSER`.
    pub origin: u8,
}

/// The result of `antlr_parse` or `antlr_lex`, which `antlr_session_info`
/// returns.
///
/// All pointers stay valid until `antlr_session_free`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AntlrSessionInfo {
    /// One of the `ANTLR_STATUS_*` values.
    pub status: i32,
    /// The root node when `antlr_parse` gives `ANTLR_STATUS_OK`, else NULL.
    pub root: *const AntlrTreeNode,
    /// The tokens in input order when `antlr_lex` gives `ANTLR_STATUS_OK`,
    /// else NULL. The tokens of all channels are in the array, but skipped
    /// tokens are not. `tokens[i]->token_index` is `i`. The last token is the
    /// first token with the type `ANTLR_TOKEN_EOF`.
    pub tokens: *const *const AntlrToken,
    /// The number of entries in `tokens`: more than 0 when `antlr_lex` gives
    /// `ANTLR_STATUS_OK`, else 0.
    pub token_count: usize,
    /// The source of the tokens that slice the input (see
    /// `AntlrToken::source`), or NULL.
    pub primary_source: *const c_void,
    /// The syntax errors, in report order.
    pub syntax_errors: *const AntlrSyntaxError,
    /// The number of entries in `syntax_errors`.
    pub syntax_error_count: usize,
    /// A description of the problem when `status` is not
    /// `ANTLR_STATUS_OK`. Absent otherwise.
    pub message: AntlrStr,
}

/// A parse tree or a token list, with its arena and diagnostics.
///
/// `antlr_parse` or `antlr_lex` creates a session, and `antlr_session_free`
/// destroys it. The session borrows the input: the input must stay valid and
/// unchanged until `antlr_session_free`.
///
/// After `antlr_parse` or `antlr_lex` returns, the session, its parse tree,
/// and its tokens are read-only. Multiple threads can read the same live
/// session and call the read-only session, node, and token functions at the
/// same time. A session is not bound to the thread that created it.
/// `antlr_session_free` needs exclusive access: no thread can read from the
/// session during or after `antlr_session_free`.
#[derive(Debug)]
pub struct AntlrSession {
    info: AntlrSessionInfo,
    _syntax_errors: Box<[AntlrSyntaxError]>,
    _tokens: Vec<*const AntlrToken>,
    _strings: Box<[Box<str>]>,
    grammar: Option<&'static Grammar>,
    _arena: Option<Box<Arena>>,
}

/// The output of a generated [`ParseFn`](super::ParseFn) or
/// [`LexFn`](super::LexFn).
enum Output {
    Tree(ParseOutput),
    Tokens(LexOutput),
}

/// The result that a session records.
enum Outcome {
    /// The call produced `output` in `arena`.
    Success {
        grammar: &'static Grammar,
        arena: Box<Arena>,
        primary_source: *const c_void,
        output: Output,
    },
    /// The call failed with `status`, for the cause in `message`.
    Failure { status: i32, message: Box<str> },
}

impl Outcome {
    fn failure(status: i32, message: impl Into<Box<str>>) -> Self {
        Self::Failure {
            status,
            message: message.into(),
        }
    }
}

impl AntlrSession {
    /// The C view of the session.
    pub fn info(&self) -> &AntlrSessionInfo {
        &self.info
    }

    /// The grammar of the parse tree, or `None` when the session has no
    /// parse tree.
    pub(super) fn grammar(&self) -> Option<&'static Grammar> {
        self.grammar
    }

    pub(super) fn failure(status: i32, message: impl Into<Box<str>>) -> Self {
        Self::new(Outcome::failure(status, message), Vec::new())
    }

    fn new(outcome: Outcome, errors: Vec<CollectedError>) -> Self {
        let mut strings = Vec::with_capacity(errors.len() + 1);
        let syntax_errors: Box<[AntlrSyntaxError]> = errors
            .into_iter()
            .map(|error| {
                let message = error.message.into_boxed_str();
                let view = AntlrStr::borrowed(&message);
                strings.push(message);
                AntlrSyntaxError {
                    message: view,
                    ..error.fields
                }
            })
            .collect();
        let mut info = AntlrSessionInfo {
            status: ANTLR_STATUS_OK,
            root: ptr::null(),
            tokens: ptr::null(),
            token_count: 0,
            primary_source: ptr::null(),
            syntax_errors: syntax_errors.as_ptr(),
            syntax_error_count: syntax_errors.len(),
            message: AntlrStr::NONE,
        };
        let mut tokens = Vec::new();
        let mut grammar = None;
        let mut arena = None;
        match outcome {
            Outcome::Success {
                grammar: tree_grammar,
                arena: output_arena,
                primary_source,
                output,
            } => {
                info.primary_source = primary_source;
                arena = Some(output_arena);
                match output {
                    Output::Tree(ParseOutput { root }) => {
                        info.root = root;
                        grammar = Some(tree_grammar);
                    }
                    Output::Tokens(LexOutput { tokens: list }) => {
                        if !list.is_empty() {
                            info.tokens = list.as_ptr();
                            info.token_count = list.len();
                        }
                        tokens = list;
                    }
                }
            }
            Outcome::Failure { status, message } => {
                info.status = status;
                info.message = AntlrStr::borrowed(&message);
                strings.push(message);
            }
        }
        Self {
            info,
            _syntax_errors: syntax_errors,
            _tokens: tokens,
            _strings: strings.into_boxed_slice(),
            grammar,
            _arena: arena,
        }
    }
}

/// The C entry point of a session.
#[derive(Clone, Copy, Debug)]
enum Entry {
    /// `antlr_parse` from the rule with this index.
    Parse(u32),
    /// `antlr_lex` from the lexer mode with this index.
    Lex(u32),
}

impl Entry {
    /// The failure when the generated function rejects the rule index or the
    /// lexer mode.
    fn rejection(self, grammar: &Grammar) -> Outcome {
        // SAFETY: `Grammar::new` stores a view of a `&'static str`.
        let name = unsafe { grammar.info.name.as_str() }.unwrap_or_default();
        match self {
            Self::Parse(rule_index) => Outcome::failure(
                ANTLR_STATUS_INVALID_RULE,
                format!("rule {rule_index} of grammar {name} cannot start a parse"),
            ),
            Self::Lex(mode) => Outcome::failure(
                ANTLR_STATUS_INVALID_MODE,
                format!("the lexer of grammar {name} has no mode {mode}"),
            ),
        }
    }

    /// The recognizer that runs for this entry point.
    fn recognizer(self) -> &'static str {
        match self {
            Self::Parse(_) => "parser",
            Self::Lex(_) => "lexer",
        }
    }
}

/// Parses `input` with `grammar` from the rule with index `rule_index`.
pub(super) fn parse(grammar: &'static Grammar, rule_index: u32, input: &[u8]) -> AntlrSession {
    run(grammar, Entry::Parse(rule_index), input)
}

/// Lexes `input` with the lexer of `grammar`, from the lexer mode with index
/// `mode`.
pub(super) fn lex(grammar: &'static Grammar, mode: u32, input: &[u8]) -> AntlrSession {
    run(grammar, Entry::Lex(mode), input)
}

/// Runs `entry` on `input` in a new arena, and records the result.
fn run(grammar: &'static Grammar, entry: Entry, input: &[u8]) -> AntlrSession {
    let input = match checked_input(input) {
        Ok(input) => input,
        Err(failure) => return AntlrSession::new(failure, Vec::new()),
    };
    let arena = Box::new(Arena::new());
    let errors = ErrorCollector::default();
    let result = panic::catch_unwind(AssertUnwindSafe(|| match entry {
        Entry::Parse(rule_index) => (grammar.parse)(&arena, input, rule_index, &errors)
            .map(|output| output.map(Output::Tree)),
        Entry::Lex(mode) => {
            (grammar.lex)(&arena, input, mode, &errors).map(|output| output.map(Output::Tokens))
        }
    }));
    let collected = errors.take();
    let outcome = match result {
        Ok(Ok(Some(output))) => {
            let primary_source = arena.stream_source_info(input);
            Outcome::Success {
                grammar,
                arena,
                primary_source,
                output,
            }
        }
        Ok(Ok(None)) => entry.rejection(grammar),
        Ok(Err(error)) => Outcome::failure(ANTLR_STATUS_FATAL, error.to_string()),
        Err(payload) => Outcome::failure(
            ANTLR_STATUS_FATAL,
            panic_message(entry.recognizer(), payload.as_ref()),
        ),
    };
    AntlrSession::new(outcome, collected)
}

/// The input as UTF-8, or the failure when the input is not valid.
fn checked_input(input: &[u8]) -> Result<&str, Outcome> {
    let Ok(input) = std::str::from_utf8(input) else {
        return Err(Outcome::failure(
            ANTLR_STATUS_INVALID_UTF8,
            "the input is not valid UTF-8",
        ));
    };
    if i32::try_from(input.len()).is_err() {
        return Err(Outcome::failure(
            ANTLR_STATUS_INVALID_INPUT,
            "the input is too large: token offsets are 32-bit",
        ));
    }
    Ok(input)
}

/// The text of a panic payload from `recognizer` (`lexer` or `parser`).
fn panic_message(recognizer: &str, payload: &(dyn Any + Send)) -> String {
    let detail = payload
        .downcast_ref::<&str>()
        .copied()
        .or_else(|| payload.downcast_ref::<String>().map(String::as_str))
        .unwrap_or("non-string panic payload");
    format!("the {recognizer} panicked: {detail}")
}

#[derive(Debug)]
struct CollectedError {
    message: String,
    fields: AntlrSyntaxError,
}

/// Collects the syntax errors of one session.
///
/// Generated parse functions attach the listeners of a collector to the lexer
/// and to the parser, in place of the default console listeners.
/// [`lex_all`](super::lex_all) attaches the lexer listener.
#[derive(Debug, Default)]
pub struct ErrorCollector {
    errors: Rc<RefCell<Vec<CollectedError>>>,
}

impl ErrorCollector {
    /// A listener for the lexer.
    pub fn lexer_listener(&self) -> Box<CollectingErrorListener> {
        self.listener(ANTLR_ERROR_ORIGIN_LEXER)
    }

    /// A listener for the parser.
    pub fn parser_listener(&self) -> Box<CollectingErrorListener> {
        self.listener(ANTLR_ERROR_ORIGIN_PARSER)
    }

    fn listener(&self, origin: u8) -> Box<CollectingErrorListener> {
        Box::new(CollectingErrorListener {
            errors: Rc::clone(&self.errors),
            origin,
        })
    }

    fn take(&self) -> Vec<CollectedError> {
        self.errors.take()
    }
}

/// An error listener that records syntax errors into an [`ErrorCollector`].
#[derive(Debug)]
pub struct CollectingErrorListener {
    errors: Rc<RefCell<Vec<CollectedError>>>,
    origin: u8,
}

impl<'input, 'arena, R, Tok> ErrorListener<'input, 'arena, R, Tok> for CollectingErrorListener
where
    'input: 'arena,
    R: Recognizer<'input, 'arena, Tok> + ?Sized,
    Tok: Token + 'input,
{
    fn syntax_error(
        &self,
        _recognizer: &R,
        offending_symbol: Option<&dyn Token>,
        line: u32,
        column: i32,
        msg: &str,
        error: Option<&ANTLRError>,
    ) {
        let (token_type, token_index, start, stop) = match offending_symbol {
            Some(token) => (
                token.get_token_type(),
                token.get_token_index() as i32,
                token.get_start_index() as i32,
                token.get_stop_index() as i32,
            ),
            None => match error.map(AsRef::as_ref) {
                Some(ANTLRErrorKind::LexerNoAltError { start_index }) => {
                    (0, -1, *start_index as i32, -1)
                }
                _ => (0, -1, -1, -1),
            },
        };
        self.errors.borrow_mut().push(CollectedError {
            message: msg.to_owned(),
            fields: AntlrSyntaxError {
                message: AntlrStr::NONE,
                line,
                column,
                token_type,
                token_index,
                start,
                stop,
                origin: self.origin,
            },
        });
    }
}
