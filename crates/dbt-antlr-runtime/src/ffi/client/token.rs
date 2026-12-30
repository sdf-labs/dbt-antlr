//! Zero-copy [`Token`] and [`TokenList`] views into a live parse or lex session.

use std::fmt;
use std::hash::{Hash, Hasher};
use std::iter::FusedIterator;
use std::ops::Range;
use std::ptr::{self, NonNull};

use crate::ffi::overlay::{AntlrToken, ANTLR_TOKEN_EOF};

use super::error::SyntaxDiagnostic;
use super::session::SessionCore;

/// A zero-copy view of a single token owned by a [`ParseSession`](super::ParseSession)
/// or [`LexSession`](super::LexSession).
///
/// Two `Token` values are equal when they view the same token in the same
/// session.
#[derive(Clone, Copy)]
pub struct Token<'s> {
    session: &'s SessionCore<'s>,
    ptr: NonNull<AntlrToken>,
}

// SAFETY: `SessionCore` is `Send + Sync` and `ptr` points to an immutable
// arena-allocated `AntlrToken` that outlives `'s`.
unsafe impl Send for Token<'_> {}
// SAFETY: All reads of `AntlrToken` and `antlr_token_*` entry points are
// thread-safe for concurrent shared access.
unsafe impl Sync for Token<'_> {}

impl<'s> Token<'s> {
    #[inline]
    pub(crate) fn new_unchecked(session: &'s SessionCore<'s>, ptr: NonNull<AntlrToken>) -> Self {
        Self { session, ptr }
    }

    #[inline]
    fn raw(self) -> &'s AntlrToken {
        // SAFETY: `self.ptr` points to a live `AntlrToken` owned by `self.session`.
        unsafe { self.ptr.as_ref() }
    }

    /// Returns the token type (`-1` for [`ANTLR_TOKEN_EOF`]).
    #[inline]
    pub fn token_type(&self) -> i32 {
        self.raw().token_type()
    }

    /// Returns the display name for this token type (`"EOF"`, symbolic name, or
    /// literal name), or `None` when unknown.
    #[inline]
    pub fn token_name(&self) -> Option<&'s str> {
        self.session.grammar.token_name(self.token_type())
    }

    /// Returns the token channel (`0` is the default channel, `1` is hidden).
    #[inline]
    pub fn channel(&self) -> i32 {
        self.raw().channel()
    }

    /// Returns the index of this token in the token stream, or `-1` for a
    /// conjured token.
    #[inline]
    pub fn token_index(&self) -> i32 {
        self.raw().token_index
    }

    /// Returns the UTF-8 byte offset of the first byte of this token, or `-1`
    /// for a conjured token.
    #[inline]
    pub fn start_byte(&self) -> i32 {
        self.raw().start
    }

    /// Returns the inclusive UTF-8 byte offset of the last byte of this token,
    /// or `-1` for a conjured token or empty EOF token.
    #[inline]
    pub fn stop_byte(&self) -> i32 {
        self.raw().stop
    }

    /// Returns the exclusive UTF-8 byte range of this token in the session
    /// input, or `None` for a conjured token.
    #[inline]
    pub fn byte_span(&self) -> Option<Range<usize>> {
        let raw = self.raw();
        self.session.span_between(raw, raw)
    }

    /// Returns the text of this token as a borrowed string slice.
    ///
    /// Slices the session input directly for normal tokens of the primary
    /// source. Otherwise borrows the UTF-8 slice from
    /// `antlr_token_text_fallback` (for example `<EOF>`, replaced text, or
    /// `<missing ')'>`).
    pub fn text(&self) -> &'s str {
        let raw = self.raw();
        if raw.source == self.session.primary_source && raw.token_type() != ANTLR_TOKEN_EOF {
            let input = self.session.input_str();
            if raw.start >= 0 && raw.stop >= raw.start && (raw.stop as usize) < input.len() {
                let begin = raw.start as usize;
                let end = self.session.end_offset(raw.stop);
                if begin <= end && end <= input.len() && input.is_char_boundary(begin) {
                    return &input[begin..end];
                }
            }
        }
        let mut len = 0usize;
        // SAFETY: `self.ptr` points to a live token of `self.session`, and
        // `len` is a valid writable out-parameter on the current stack.
        let text_ptr =
            unsafe { (self.session.api().token_text_fallback)(self.ptr.as_ptr(), &raw mut len) };
        if text_ptr.is_null() || len == 0 {
            return "";
        }
        // SAFETY: `antlr_token_text_fallback` returns `len` readable UTF-8
        // bytes that stay valid until `antlr_session_free`.
        let bytes = unsafe { std::slice::from_raw_parts(text_ptr.cast::<u8>(), len) };
        std::str::from_utf8(bytes).unwrap_or("")
    }

    /// Returns the `(line, column)` of the first character of this token.
    ///
    /// `line` is 1-based. `column` is 0-based in Unicode code points, or `-1`
    /// when unavailable.
    pub fn location(&self) -> (u32, i32) {
        let mut line = 0u32;
        let mut column = -1i32;
        // SAFETY: `self.ptr` points to a live token of `self.session`, and
        // `line` and `column` are valid writable out-parameters on this stack.
        let ok = unsafe {
            (self.session.api().token_location)(self.ptr.as_ptr(), &raw mut line, &raw mut column)
        };
        if ok {
            (line, column)
        } else {
            (0, -1)
        }
    }

    /// Returns the 1-based line number of the first character of this token.
    #[inline]
    pub fn line(&self) -> u32 {
        self.location().0
    }

    /// Returns the 0-based Unicode code point column of the first character of
    /// this token, or `-1` when unavailable.
    #[inline]
    pub fn column(&self) -> i32 {
        self.location().1
    }
}

impl PartialEq for Token<'_> {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        ptr::eq(self.session, other.session) && self.ptr == other.ptr
    }
}

impl Eq for Token<'_> {}

impl Hash for Token<'_> {
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        ptr::from_ref(self.session).hash(state);
        self.ptr.hash(state);
    }
}

impl fmt::Debug for Token<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.token_name() {
            Some(name) => write!(f, "<Token {name} {:?}>", self.text()),
            None => write!(f, "<Token {} {:?}>", self.token_type(), self.text()),
        }
    }
}

/// A zero-copy view of all tokens produced by a [`LexSession`](super::LexSession).
#[derive(Clone, Copy)]
pub struct TokenList<'s> {
    session: &'s SessionCore<'s>,
}

// SAFETY: `SessionCore` is `Send + Sync`.
unsafe impl Send for TokenList<'_> {}
// SAFETY: `SessionCore` is `Sync`.
unsafe impl Sync for TokenList<'_> {}

impl<'s> TokenList<'s> {
    #[inline]
    pub(crate) fn new(session: &'s SessionCore<'s>) -> Self {
        Self { session }
    }

    /// Returns the number of tokens in this list.
    #[inline]
    pub fn len(&self) -> usize {
        self.session.tokens_slice().len()
    }

    /// Returns `true` when this list contains no tokens.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Returns the token at `index`, or `None` when `index` is out of range.
    #[inline]
    pub fn get(&self, index: usize) -> Option<Token<'s>> {
        let &raw = self.session.tokens_slice().get(index)?;
        let ptr = NonNull::new(raw.cast_mut())?;
        Some(Token::new_unchecked(self.session, ptr))
    }

    /// Returns the token at `index`.
    ///
    /// # Panics
    ///
    /// Panics if `index >= self.len()`.
    #[inline]
    pub fn at(&self, index: usize) -> Token<'s> {
        let len = self.len();
        self.get(index)
            .unwrap_or_else(|| panic!("token index {index} out of bounds for length {len}"))
    }

    /// Returns an iterator over all tokens in input order.
    #[inline]
    pub fn iter(&self) -> TokenListIter<'s> {
        TokenListIter {
            session: self.session,
            raw: self.session.tokens_slice(),
        }
    }

    /// Returns the syntax errors reported during the lex, in report order.
    #[inline]
    pub fn syntax_errors(&self) -> &'s [SyntaxDiagnostic] {
        &self.session.syntax_errors
    }
}

impl<'s> IntoIterator for TokenList<'s> {
    type Item = Token<'s>;
    type IntoIter = TokenListIter<'s>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'s> IntoIterator for &TokenList<'s> {
    type Item = Token<'s>;
    type IntoIter = TokenListIter<'s>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl fmt::Debug for TokenList<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<TokenList of {} tokens>", self.len())
    }
}

/// An iterator over the tokens in a [`TokenList`].
#[derive(Clone, Copy)]
pub struct TokenListIter<'s> {
    session: &'s SessionCore<'s>,
    raw: &'s [*const AntlrToken],
}

// SAFETY: `SessionCore` is `Send + Sync` and `raw` borrows immutable token
// pointers valid for `'s`.
unsafe impl Send for TokenListIter<'_> {}
// SAFETY: Concurrent shared access is read-only.
unsafe impl Sync for TokenListIter<'_> {}

impl<'s> Iterator for TokenListIter<'s> {
    type Item = Token<'s>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        while let Some((&first, rest)) = self.raw.split_first() {
            self.raw = rest;
            if let Some(ptr) = NonNull::new(first.cast_mut()) {
                return Some(Token::new_unchecked(self.session, ptr));
            }
        }
        None
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.raw.len();
        (len, Some(len))
    }

    #[inline]
    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        if n >= self.raw.len() {
            self.raw = &[];
            return None;
        }
        self.raw = &self.raw[n..];
        self.next()
    }
}

impl<'s> DoubleEndedIterator for TokenListIter<'s> {
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        while let Some((&last, rest)) = self.raw.split_last() {
            self.raw = rest;
            if let Some(ptr) = NonNull::new(last.cast_mut()) {
                return Some(Token::new_unchecked(self.session, ptr));
            }
        }
        None
    }
}

impl ExactSizeIterator for TokenListIter<'_> {
    #[inline]
    fn len(&self) -> usize {
        self.raw.len()
    }
}

impl FusedIterator for TokenListIter<'_> {}

impl fmt::Debug for TokenListIter<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TokenListIter")
            .field("remaining", &self.raw.len())
            .finish()
    }
}
