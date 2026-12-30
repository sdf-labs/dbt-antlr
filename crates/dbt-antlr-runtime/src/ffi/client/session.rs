//! Safe, `Send + Sync` parse and lex sessions with Miri-sound borrowed and
//! owned input storage.

use std::ffi::{c_char, c_void};
use std::fmt;
use std::ops::Range;
use std::ptr::{self, NonNull};
use std::sync::Arc;

use crate::ffi::loader::BundleApi;
use crate::ffi::overlay::{AntlrToken, AntlrTreeNode, ANTLR_LEXER_DEFAULT_MODE};
use crate::ffi::session::{
    AntlrSession, AntlrSyntaxError, ANTLR_ERROR_ORIGIN_LEXER, ANTLR_STATUS_FATAL,
    ANTLR_STATUS_INVALID_GRAMMAR, ANTLR_STATUS_INVALID_INPUT, ANTLR_STATUS_INVALID_MODE,
    ANTLR_STATUS_INVALID_RULE, ANTLR_STATUS_INVALID_UTF8, ANTLR_STATUS_OK,
};

use super::error::{ErrorOrigin, ParseError, SyntaxDiagnostic};
use super::grammar::{Grammar, GrammarInner};
use super::token::TokenList;
use super::tree::Tree;

enum InputStorage<'i> {
    Borrowed(&'i [u8]),
    // Stored as `NonNull<[u8]>` from `Box::into_raw` so moving a session by
    // value never retags `Unique<[u8]>` and invalidates raw pointers held inside
    // `AntlrSession`.
    Owned(NonNull<[u8]>),
}

// SAFETY: `Borrowed` is `Send + Sync`, and `Owned` uniquely owns an immutable
// heap slice until `Drop`.
unsafe impl Send for InputStorage<'_> {}
// SAFETY: `InputStorage` is immutable after construction.
unsafe impl Sync for InputStorage<'_> {}

impl<'i> InputStorage<'i> {
    fn borrowed(bytes: &'i [u8]) -> Self {
        Self::Borrowed(bytes)
    }

    fn owned(bytes: Box<[u8]>) -> InputStorage<'static> {
        let raw = Box::into_raw(bytes);
        // SAFETY: `Box::into_raw` is always non-null, even for empty slices.
        InputStorage::Owned(unsafe { NonNull::new_unchecked(raw) })
    }

    fn as_ptr_len(&self) -> (*const c_char, usize) {
        match *self {
            Self::Borrowed(bytes) => (bytes.as_ptr().cast::<c_char>(), bytes.len()),
            Self::Owned(ptr) => (ptr.as_ptr().cast::<c_char>(), ptr.len()),
        }
    }

    fn as_bytes(&self) -> &[u8] {
        match *self {
            Self::Borrowed(bytes) => bytes,
            // SAFETY: `ptr` came from `Box::into_raw`, stays allocated until
            // `Drop`, and is never mutated after creation.
            Self::Owned(ptr) => unsafe { ptr.as_ref() },
        }
    }
}

impl Drop for InputStorage<'_> {
    fn drop(&mut self) {
        if let Self::Owned(ptr) = *self {
            // SAFETY: `ptr` came from `Box::into_raw`. When held by
            // `SessionCore`, `SessionCore::drop` has already called
            // `antlr_session_free`.
            unsafe {
                drop(Box::from_raw(ptr.as_ptr()));
            }
        }
    }
}

pub(crate) struct SessionCore<'i> {
    // Field order matters: `SessionCore::drop` calls `antlr_session_free(raw)`
    // first, then `input` drops (freeing owned input bytes), then `grammar`
    // drops. `ParseSession` and `LexSession` keep `Grammar` (and therefore
    // `GrammarBundle`'s `_keepalive`) in a field declared AFTER `SessionCore`.
    // Keeping `GrammarBundle` (which holds a `RwLock`) out of `SessionCore`
    // also keeps `Tree` and `Token` free of interior mutability for
    // `clippy::mutable_key_type`.
    pub(crate) raw: NonNull<AntlrSession>,
    pub(crate) api: BundleApi,
    pub(crate) primary_source: *const c_void,
    pub(crate) root: Option<NonNull<AntlrTreeNode>>,
    tokens: *const *const AntlrToken,
    token_count: usize,
    pub(crate) syntax_errors: Box<[SyntaxDiagnostic]>,
    input: InputStorage<'i>,
    pub(crate) grammar: Arc<GrammarInner>,
}

// SAFETY: After `antlr_parse` or `antlr_lex` returns, `AntlrSession` and all
// arena pointers are read-only and not bound to the creating thread.
// `SessionCore::drop` has exclusive `&mut self` access when calling
// `antlr_session_free`.
unsafe impl Send for SessionCore<'_> {}
// SAFETY: Concurrent shared reads of `AntlrSession`, its parse tree, its
// tokens, `antlr_token_location`, `antlr_token_text_fallback`, and
// `antlr_node_to_string_tree` are thread-safe by C ABI contract.
unsafe impl Sync for SessionCore<'_> {}

impl Drop for SessionCore<'_> {
    fn drop(&mut self) {
        // SAFETY: `self.raw` is a live `AntlrSession`, and `&mut self` guarantees
        // exclusive access with no live views.
        unsafe {
            (self.api.session_free)(self.raw.as_ptr());
        }
    }
}

impl<'i> SessionCore<'i> {
    fn open(
        grammar: &Grammar,
        is_lex: bool,
        index: u32,
        input: InputStorage<'i>,
        known_utf8: bool,
        recovery: bool,
    ) -> Result<Self, ParseError> {
        let api = grammar.bundle.api();
        let (input_ptr, input_len) = input.as_ptr_len();
        // SAFETY: `input_ptr` is readable for `input_len` bytes and stays valid
        // until `SessionCore::drop` finishes `antlr_session_free`.
        let raw_ptr = unsafe {
            if is_lex {
                (api.lex)(grammar.id(), index, input_ptr, input_len)
            } else {
                (api.parse)(grammar.id(), index, input_ptr, input_len)
            }
        };
        let Some(raw) = NonNull::new(raw_ptr) else {
            let recognizer = if is_lex { "lexer" } else { "parser" };
            return Err(ParseError::Fatal {
                message: format!("the native {recognizer} failed unexpectedly"),
                errors: Box::new([]),
            });
        };

        let mut core = Self {
            raw,
            api,
            primary_source: ptr::null(),
            root: None,
            tokens: ptr::null(),
            token_count: 0,
            syntax_errors: Box::new([]),
            input,
            grammar: Arc::clone(&grammar.inner),
        };

        // SAFETY: `core.raw` is a live session from `antlr_parse` or `antlr_lex`.
        let info_ptr = unsafe { (api.session_info)(core.raw.as_ptr()) };
        if info_ptr.is_null() {
            return Err(ParseError::Fatal {
                message: "antlr_session_info returned NULL".to_owned(),
                errors: Box::new([]),
            });
        }
        // SAFETY: `info_ptr` is non-null and valid until `antlr_session_free`.
        let info = unsafe { &*info_ptr };

        core.syntax_errors = collect_syntax_errors(info.syntax_errors, info.syntax_error_count);

        if info.status != ANTLR_STATUS_OK {
            let message = read_optional_message(info.message);
            let errors = std::mem::take(&mut core.syntax_errors);
            return Err(status_to_error(
                info.status,
                grammar,
                is_lex,
                index,
                message,
                errors,
            ));
        }

        if !known_utf8 && std::str::from_utf8(core.input.as_bytes()).is_err() {
            return Err(ParseError::InvalidUtf8 {
                message: "the input is not valid UTF-8".to_owned(),
            });
        }

        if !recovery && !core.syntax_errors.is_empty() {
            let errors = std::mem::take(&mut core.syntax_errors);
            return Err(ParseError::Syntax { errors });
        }

        core.primary_source = info.primary_source;
        if is_lex {
            if info.token_count > 0 && info.tokens.is_null() {
                return Err(ParseError::Fatal {
                    message: "antlr_lex succeeded without a token array".to_owned(),
                    errors: std::mem::take(&mut core.syntax_errors),
                });
            }
            core.tokens = info.tokens;
            core.token_count = info.token_count;
        } else {
            let Some(root) = NonNull::new(info.root.cast_mut()) else {
                return Err(ParseError::Fatal {
                    message: "antlr_parse succeeded without a root node".to_owned(),
                    errors: std::mem::take(&mut core.syntax_errors),
                });
            };
            core.root = Some(root);
        }

        Ok(core)
    }

    #[inline]
    pub(crate) fn api(&self) -> BundleApi {
        self.api
    }

    #[inline]
    pub(crate) fn input_str(&self) -> &str {
        // SAFETY: `SessionCore::open` accepts `&str` directly or validates
        // `std::str::from_utf8` before returning `Ok`.
        unsafe { std::str::from_utf8_unchecked(self.input.as_bytes()) }
    }

    #[inline]
    pub(crate) fn end_offset(&self, stop: i32) -> usize {
        let bytes = self.input.as_bytes();
        let mut end = stop.saturating_add(1).max(0) as usize;
        if end >= bytes.len() {
            return bytes.len();
        }
        while end < bytes.len() && (bytes[end] & 0xC0) == 0x80 {
            end += 1;
        }
        end
    }

    #[inline]
    pub(crate) fn span_between(
        &self,
        first: &AntlrToken,
        last: &AntlrToken,
    ) -> Option<Range<usize>> {
        if first.start < 0 {
            return None;
        }
        let len = self.input.as_bytes().len();
        let begin = (first.start as usize).min(len);
        let end = self.end_offset(last.stop).max(begin).min(len);
        Some(begin..end)
    }

    #[inline]
    pub(crate) fn slice_str(&self, span: Range<usize>) -> &str {
        let input = self.input_str();
        if span.start <= span.end
            && span.end <= input.len()
            && input.is_char_boundary(span.start)
            && input.is_char_boundary(span.end)
        {
            &input[span]
        } else {
            ""
        }
    }

    #[inline]
    pub(crate) fn tokens_slice(&self) -> &[*const AntlrToken] {
        if self.token_count == 0 || self.tokens.is_null() {
            &[]
        } else {
            // SAFETY: `antlr_session_info` guarantees `token_count` readable
            // token pointers until `antlr_session_free`.
            unsafe { std::slice::from_raw_parts(self.tokens, self.token_count) }
        }
    }
}

fn collect_syntax_errors(ptr: *const AntlrSyntaxError, count: usize) -> Box<[SyntaxDiagnostic]> {
    if count == 0 || ptr.is_null() {
        return Box::new([]);
    }
    // SAFETY: `antlr_session_info` guarantees `count` readable `AntlrSyntaxError`
    // entries until `antlr_session_free`.
    let raw_errors = unsafe { std::slice::from_raw_parts(ptr, count) };
    raw_errors
        .iter()
        .map(|err| {
            let is_lexer = err.origin == ANTLR_ERROR_ORIGIN_LEXER;
            SyntaxDiagnostic {
                line: err.line,
                column: err.column,
                message: read_optional_message(err.message).unwrap_or_default(),
                origin: if is_lexer {
                    ErrorOrigin::Lexer
                } else {
                    ErrorOrigin::Parser
                },
                token_type: if is_lexer { None } else { Some(err.token_type) },
                token_index: usize::try_from(err.token_index).ok(),
                start_byte: usize::try_from(err.start).ok(),
                stop_byte: usize::try_from(err.stop).ok(),
            }
        })
        .collect()
}

fn read_optional_message(str_view: crate::ffi::AntlrStr) -> Option<String> {
    if str_view.ptr.is_null() {
        return None;
    }
    if str_view.len == 0 {
        return Some(String::new());
    }
    // SAFETY: `str_view.ptr` points to `str_view.len` readable bytes from
    // `AntlrSessionInfo` that stay valid until `antlr_session_free`.
    let bytes = unsafe { std::slice::from_raw_parts(str_view.ptr.cast::<u8>(), str_view.len) };
    Some(String::from_utf8_lossy(bytes).into_owned())
}

fn status_to_error(
    status: i32,
    grammar: &Grammar,
    is_lex: bool,
    index: u32,
    message: Option<String>,
    errors: Box<[SyntaxDiagnostic]>,
) -> ParseError {
    let default_msg = || {
        let action = if is_lex { "lex" } else { "parse" };
        format!("the {action} failed")
    };
    match status {
        ANTLR_STATUS_INVALID_RULE => ParseError::InvalidRule {
            grammar: grammar.name().to_owned(),
            rule_index: index,
            message: message.unwrap_or_else(|| {
                format!(
                    "rule {index} of grammar {} cannot start a parse",
                    grammar.name()
                )
            }),
        },
        ANTLR_STATUS_INVALID_MODE => ParseError::InvalidMode {
            grammar: grammar.name().to_owned(),
            mode: index,
            message: message.unwrap_or_else(|| {
                format!(
                    "the lexer of grammar {} has no mode {index}",
                    grammar.name()
                )
            }),
        },
        ANTLR_STATUS_INVALID_UTF8 => ParseError::InvalidUtf8 {
            message: message.unwrap_or_else(|| "the input is not valid UTF-8".to_owned()),
        },
        ANTLR_STATUS_INVALID_INPUT => ParseError::InvalidInput {
            message: message.unwrap_or_else(|| "the input is not valid".to_owned()),
        },
        ANTLR_STATUS_INVALID_GRAMMAR => ParseError::InvalidGrammar {
            grammar_id: grammar.id(),
            message: message.unwrap_or_else(|| format!("grammar ID {} is not valid", grammar.id())),
        },
        ANTLR_STATUS_FATAL => ParseError::Fatal {
            message: message.unwrap_or_else(default_msg),
            errors,
        },
        other => ParseError::Fatal {
            message: message.unwrap_or_else(|| format!("{} (status {other})", default_msg())),
            errors,
        },
    }
}

/// An active parse session that owns the native parse tree arena and borrows or
/// owns the input buffer.
///
/// [`Tree`] and [`Token`](super::Token) views borrow `&self` and read directly
/// from arena memory without copying. Dropping this session frees the native
/// arena.
pub struct ParseSession<'i> {
    // Field order matters: `core` drops first (calling `antlr_session_free` and
    // freeing owned input bytes), and `grammar` drops last (keeping the bundle
    // loaded until after `antlr_session_free`).
    core: SessionCore<'i>,
    grammar: Grammar,
}

impl<'i> ParseSession<'i> {
    /// Returns the root [`Tree`] node of the parse tree.
    #[inline]
    pub fn root(&self) -> Tree<'_> {
        let ptr = self
            .core
            .root
            .expect("ParseSession always has a non-null root node");
        Tree::new_unchecked(&self.core, ptr, None)
    }

    /// Returns the [`Grammar`] that produced this parse tree.
    #[inline]
    pub fn grammar(&self) -> &Grammar {
        &self.grammar
    }

    /// Returns the full UTF-8 input text that this session parsed.
    #[inline]
    pub fn input(&self) -> &str {
        self.core.input_str()
    }

    /// Returns the syntax errors reported during the parse, in report order.
    #[inline]
    pub fn syntax_errors(&self) -> &[SyntaxDiagnostic] {
        &self.core.syntax_errors
    }

    /// Returns `true` when the parse reported at least one syntax error.
    #[inline]
    pub fn has_errors(&self) -> bool {
        !self.core.syntax_errors.is_empty()
    }
}

impl fmt::Debug for ParseSession<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ParseSession")
            .field("grammar", &self.grammar().name())
            .field("root", &self.root())
            .field("syntax_error_count", &self.syntax_errors().len())
            .finish()
    }
}

/// An active lex session that owns the native token arena and borrows or owns
/// the input buffer.
///
/// [`TokenList`] and [`Token`](super::Token) views borrow `&self` and read
/// directly from arena memory without copying. Dropping this session frees the
/// native arena.
pub struct LexSession<'i> {
    // Field order matters: `core` drops first (calling `antlr_session_free` and
    // freeing owned input bytes), and `grammar` drops last (keeping the bundle
    // loaded until after `antlr_session_free`).
    core: SessionCore<'i>,
    grammar: Grammar,
}

impl<'i> LexSession<'i> {
    /// Returns the [`TokenList`] view of all lexed tokens in input order.
    #[inline]
    pub fn tokens(&self) -> TokenList<'_> {
        TokenList::new(&self.core)
    }

    /// Returns the [`Grammar`] whose lexer produced these tokens.
    #[inline]
    pub fn grammar(&self) -> &Grammar {
        &self.grammar
    }

    /// Returns the full UTF-8 input text that this session lexed.
    #[inline]
    pub fn input(&self) -> &str {
        self.core.input_str()
    }

    /// Returns the syntax errors reported during lexing, in report order.
    #[inline]
    pub fn syntax_errors(&self) -> &[SyntaxDiagnostic] {
        &self.core.syntax_errors
    }

    /// Returns `true` when lexing reported at least one syntax error.
    #[inline]
    pub fn has_errors(&self) -> bool {
        !self.core.syntax_errors.is_empty()
    }
}

impl fmt::Debug for LexSession<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LexSession")
            .field("grammar", &self.grammar().name())
            .field("token_count", &self.tokens().len())
            .field("syntax_error_count", &self.syntax_errors().len())
            .finish()
    }
}

impl Grammar {
    /// Parses `input` from `rule_index` in strict mode.
    ///
    /// Returns [`ParseError::Syntax`] when the input has syntax errors.
    pub fn parse<'i>(
        &self,
        rule_index: u32,
        input: &'i str,
    ) -> Result<ParseSession<'i>, ParseError> {
        let core = SessionCore::open(
            self,
            false,
            rule_index,
            InputStorage::borrowed(input.as_bytes()),
            true,
            false,
        )?;
        Ok(ParseSession {
            core,
            grammar: self.clone(),
        })
    }

    /// Parses `input` from the rule named `rule_name` in strict mode.
    pub fn parse_by_name<'i>(
        &self,
        rule_name: &str,
        input: &'i str,
    ) -> Result<ParseSession<'i>, ParseError> {
        let rule_index = self
            .rule_index(rule_name)
            .ok_or_else(|| ParseError::InvalidRuleName {
                grammar: self.name().to_owned(),
                rule_name: rule_name.to_owned(),
            })?;
        self.parse(rule_index, input)
    }

    /// Parses UTF-8 byte slice `input` from `rule_index` in strict mode.
    pub fn parse_bytes<'i>(
        &self,
        rule_index: u32,
        input: &'i [u8],
    ) -> Result<ParseSession<'i>, ParseError> {
        let core = SessionCore::open(
            self,
            false,
            rule_index,
            InputStorage::borrowed(input),
            false,
            false,
        )?;
        Ok(ParseSession {
            core,
            grammar: self.clone(),
        })
    }

    /// Parses owned UTF-8 bytes from `rule_index` in strict mode.
    ///
    /// The returned `'static` session owns the input buffer.
    pub fn parse_owned(
        &self,
        rule_index: u32,
        input: impl Into<Box<[u8]>>,
    ) -> Result<ParseSession<'static>, ParseError> {
        let core = SessionCore::open(
            self,
            false,
            rule_index,
            InputStorage::owned(input.into()),
            false,
            false,
        )?;
        Ok(ParseSession {
            core,
            grammar: self.clone(),
        })
    }

    /// Parses `input` from `rule_index` in recovery mode.
    ///
    /// Keeps error nodes and diagnostics in the returned [`ParseSession`].
    pub fn parse_recovering<'i>(
        &self,
        rule_index: u32,
        input: &'i str,
    ) -> Result<ParseSession<'i>, ParseError> {
        let core = SessionCore::open(
            self,
            false,
            rule_index,
            InputStorage::borrowed(input.as_bytes()),
            true,
            true,
        )?;
        Ok(ParseSession {
            core,
            grammar: self.clone(),
        })
    }

    /// Parses `input` from the rule named `rule_name` in recovery mode.
    pub fn parse_recovering_by_name<'i>(
        &self,
        rule_name: &str,
        input: &'i str,
    ) -> Result<ParseSession<'i>, ParseError> {
        let rule_index = self
            .rule_index(rule_name)
            .ok_or_else(|| ParseError::InvalidRuleName {
                grammar: self.name().to_owned(),
                rule_name: rule_name.to_owned(),
            })?;
        self.parse_recovering(rule_index, input)
    }

    /// Parses UTF-8 byte slice `input` from `rule_index` in recovery mode.
    pub fn parse_recovering_bytes<'i>(
        &self,
        rule_index: u32,
        input: &'i [u8],
    ) -> Result<ParseSession<'i>, ParseError> {
        let core = SessionCore::open(
            self,
            false,
            rule_index,
            InputStorage::borrowed(input),
            false,
            true,
        )?;
        Ok(ParseSession {
            core,
            grammar: self.clone(),
        })
    }

    /// Parses owned UTF-8 bytes from `rule_index` in recovery mode.
    ///
    /// The returned `'static` session owns the input buffer.
    pub fn parse_recovering_owned(
        &self,
        rule_index: u32,
        input: impl Into<Box<[u8]>>,
    ) -> Result<ParseSession<'static>, ParseError> {
        let core = SessionCore::open(
            self,
            false,
            rule_index,
            InputStorage::owned(input.into()),
            false,
            true,
        )?;
        Ok(ParseSession {
            core,
            grammar: self.clone(),
        })
    }

    /// Lexes `input` in [`ANTLR_LEXER_DEFAULT_MODE`] in strict mode.
    pub fn lex<'i>(&self, input: &'i str) -> Result<LexSession<'i>, ParseError> {
        self.lex_mode(ANTLR_LEXER_DEFAULT_MODE, input)
    }

    /// Lexes `input` from lexer mode `mode` in strict mode.
    pub fn lex_mode<'i>(&self, mode: u32, input: &'i str) -> Result<LexSession<'i>, ParseError> {
        let core = SessionCore::open(
            self,
            true,
            mode,
            InputStorage::borrowed(input.as_bytes()),
            true,
            false,
        )?;
        Ok(LexSession {
            core,
            grammar: self.clone(),
        })
    }

    /// Lexes UTF-8 byte slice `input` from lexer mode `mode` in strict mode.
    pub fn lex_bytes<'i>(&self, mode: u32, input: &'i [u8]) -> Result<LexSession<'i>, ParseError> {
        let core = SessionCore::open(
            self,
            true,
            mode,
            InputStorage::borrowed(input),
            false,
            false,
        )?;
        Ok(LexSession {
            core,
            grammar: self.clone(),
        })
    }

    /// Lexes owned UTF-8 bytes from lexer mode `mode` in strict mode.
    ///
    /// The returned `'static` session owns the input buffer.
    pub fn lex_owned(
        &self,
        mode: u32,
        input: impl Into<Box<[u8]>>,
    ) -> Result<LexSession<'static>, ParseError> {
        let core = SessionCore::open(
            self,
            true,
            mode,
            InputStorage::owned(input.into()),
            false,
            false,
        )?;
        Ok(LexSession {
            core,
            grammar: self.clone(),
        })
    }

    /// Lexes `input` from lexer mode `mode` in recovery mode.
    pub fn lex_recovering<'i>(
        &self,
        mode: u32,
        input: &'i str,
    ) -> Result<LexSession<'i>, ParseError> {
        let core = SessionCore::open(
            self,
            true,
            mode,
            InputStorage::borrowed(input.as_bytes()),
            true,
            true,
        )?;
        Ok(LexSession {
            core,
            grammar: self.clone(),
        })
    }

    /// Lexes UTF-8 byte slice `input` from lexer mode `mode` in recovery mode.
    pub fn lex_recovering_bytes<'i>(
        &self,
        mode: u32,
        input: &'i [u8],
    ) -> Result<LexSession<'i>, ParseError> {
        let core = SessionCore::open(self, true, mode, InputStorage::borrowed(input), false, true)?;
        Ok(LexSession {
            core,
            grammar: self.clone(),
        })
    }

    /// Lexes owned UTF-8 bytes from lexer mode `mode` in recovery mode.
    ///
    /// The returned `'static` session owns the input buffer.
    pub fn lex_recovering_owned(
        &self,
        mode: u32,
        input: impl Into<Box<[u8]>>,
    ) -> Result<LexSession<'static>, ParseError> {
        let core = SessionCore::open(
            self,
            true,
            mode,
            InputStorage::owned(input.into()),
            false,
            true,
        )?;
        Ok(LexSession {
            core,
            grammar: self.clone(),
        })
    }
}
