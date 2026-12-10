//! The C entry points.
//!
//! All unmangled C entry points are defined through
//! [`export_grammars!`](super::export_grammars), so that Cargo feature
//! unification never exports global C symbols into pure-Rust binaries. The
//! `extern "C"` block below declares all entry points so that `antlr.h` and
//! Rust callers see one complete ABI.

use std::ffi::c_char;
use std::panic::{self, AssertUnwindSafe};
use std::ptr;

use crate::token::{CommonToken, Token};

use super::grammar::AntlrGrammarInfo;
use super::overlay::{AntlrToken, AntlrTreeNode};
use super::session::{AntlrSession, AntlrSessionInfo};

/// The type of [`antlr_abi_version`].
pub type AbiVersionFn = unsafe extern "C" fn() -> u32;
/// The type of [`antlr_grammar_lookup`].
pub type GrammarLookupFn = unsafe extern "C" fn(*const c_char, usize) -> i32;
/// The type of [`antlr_grammar_info`].
pub type GrammarInfoFn = unsafe extern "C" fn(i32) -> *const AntlrGrammarInfo;
/// The type of [`antlr_parse`].
pub type ParseEntryFn = unsafe extern "C" fn(i32, u32, *const c_char, usize) -> *mut AntlrSession;
/// The type of [`antlr_lex`].
pub type LexEntryFn = unsafe extern "C" fn(i32, u32, *const c_char, usize) -> *mut AntlrSession;
/// The type of [`antlr_node_to_string_tree`].
pub type NodeToStringTreeFn =
    unsafe extern "C" fn(*const AntlrSession, *const AntlrTreeNode, *mut usize) -> *mut c_char;
/// The type of [`antlr_session_info`].
pub type SessionInfoFn = unsafe extern "C" fn(*const AntlrSession) -> *const AntlrSessionInfo;
/// The type of [`antlr_session_free`].
pub type SessionFreeFn = unsafe extern "C" fn(*mut AntlrSession);
/// The type of [`antlr_token_location`].
pub type TokenLocationFn = unsafe extern "C" fn(*const AntlrToken, *mut u32, *mut i32) -> bool;
/// The type of [`antlr_token_text_fallback`].
pub type TokenTextFallbackFn = unsafe extern "C" fn(*const AntlrToken, *mut usize) -> *const c_char;
/// The type of [`antlr_string_free`].
pub type StringFreeFn = unsafe extern "C" fn(*mut c_char, usize);
/// The type of [`antlr_set_arena_allocation_limit`].
pub type SetArenaAllocationLimitFn = unsafe extern "C" fn(usize) -> bool;
/// The type of [`antlr_set_nesting_limits`].
pub type SetNestingLimitsFn = unsafe extern "C" fn(usize, usize) -> bool;

// C code uses `AntlrSession` only through pointers, as an opaque type.
#[allow(improper_ctypes)]
unsafe extern "C" {
    /// Returns `ANTLR_ABI_VERSION` from the compiled bundle. A client compares
    /// this value with its own `ANTLR_ABI_VERSION` to detect ABI mismatches.
    pub fn antlr_abi_version() -> u32;

    /// Finds a grammar of the bundle by the name that `export_grammars!`
    /// gives it. `name` points to `name_len` bytes of UTF-8, which need no
    /// NUL terminator.
    ///
    /// Returns the grammar ID, or -1 when the bundle has no such grammar.
    pub fn antlr_grammar_lookup(name: *const c_char, name_len: usize) -> i32;

    /// Describes a grammar of the bundle.
    ///
    /// Returns NULL when `grammar_id` is not valid. The description is
    /// static.
    pub fn antlr_grammar_info(grammar_id: i32) -> *const AntlrGrammarInfo;

    /// Parses `input_len` bytes of UTF-8 at `input` with a grammar of the
    /// bundle, from the rule with index `rule_index`.
    ///
    /// The parse uses the default error strategy: it recovers from syntax
    /// errors and reports them in `AntlrSessionInfo::syntax_errors`. The
    /// session borrows the input: keep the input valid and unchanged until
    /// `antlr_session_free`.
    ///
    /// Returns a session that `antlr_session_free` must free. The status of
    /// the session tells if the parse produced a tree. A NULL `input` is
    /// valid only when `input_len` is 0. Returns NULL only when the parse
    /// failed in an unexpected way.
    pub fn antlr_parse(
        grammar_id: i32,
        rule_index: u32,
        input: *const c_char,
        input_len: usize,
    ) -> *mut AntlrSession;

    /// Lexes `input_len` bytes of UTF-8 at `input` with the lexer of a
    /// grammar of the bundle, from the lexer mode with index `mode`.
    /// `ANTLR_LEXER_DEFAULT_MODE` is the default mode of all lexers.
    ///
    /// The lexer recovers from input that it does not recognize, and reports
    /// the errors in `AntlrSessionInfo::syntax_errors`. The session borrows
    /// the input: keep the input valid and unchanged until
    /// `antlr_session_free`.
    ///
    /// Returns a session that `antlr_session_free` must free. The status of
    /// the session tells if the lexer produced tokens (see
    /// `AntlrSessionInfo::tokens`). A NULL `input` is valid only when
    /// `input_len` is 0. Returns NULL only when the lexer failed in an
    /// unexpected way.
    pub fn antlr_lex(
        grammar_id: i32,
        mode: u32,
        input: *const c_char,
        input_len: usize,
    ) -> *mut AntlrSession;

    /// Formats the subtree at `node` in LISP form, for example
    /// `(s (e 1) <EOF>)`.
    ///
    /// Returns a UTF-8 string of `*out_len` bytes, which
    /// `antlr_string_free` must free. Returns NULL on failure, when a
    /// pointer is NULL, or when `session` has no parse tree.
    ///
    /// `session` must be NULL or a live session from `antlr_parse` or
    /// `antlr_lex`. `node` must be NULL or a node of the parse tree of
    /// `session`. `out_len` must be NULL or valid for writes.
    pub fn antlr_node_to_string_tree(
        session: *const AntlrSession,
        node: *const AntlrTreeNode,
        out_len: *mut usize,
    ) -> *mut c_char;

    /// Returns the result of `session`. The result stays valid until
    /// `antlr_session_free`. Returns NULL when `session` is NULL.
    ///
    /// `session` must be NULL or a live session from `antlr_parse` or
    /// `antlr_lex`.
    pub fn antlr_session_info(session: *const AntlrSession) -> *const AntlrSessionInfo;

    /// Frees a session, its parse tree or its tokens, and its diagnostics.
    /// After this call, all pointers into the session are dangling. A NULL
    /// `session` has no effect.
    ///
    /// `session` must be NULL or a live session from `antlr_parse` or
    /// `antlr_lex`.
    pub fn antlr_session_free(session: *mut AntlrSession);

    /// Computes the line (1-based) and the column (0-based, in Unicode code
    /// points) of the first character of `token`. A conjured token gets the
    /// location of the token that the parser conjured it at.
    ///
    /// Returns false when the location is not available, or when a pointer is
    /// NULL.
    ///
    /// `token` must be NULL or a token of a live session. `out_line` and
    /// `out_column` must be NULL or valid for writes.
    pub fn antlr_token_location(
        token: *const AntlrToken,
        out_line: *mut u32,
        out_column: *mut i32,
    ) -> bool;

    /// Returns the text of `token` as the runtime computes it: `<EOF>` for the
    /// EOF token, the replaced text for tokens with replaced or conjured text
    /// (for example `<missing ')'>`), and the input slice for other tokens.
    ///
    /// The text has `*out_len` bytes of UTF-8 and stays valid until
    /// `antlr_session_free`. Returns NULL on failure, or when a pointer is
    /// NULL.
    ///
    /// `token` must be NULL or a token of a live session. `out_len` must be
    /// NULL or valid for writes.
    pub fn antlr_token_text_fallback(
        token: *const AntlrToken,
        out_len: *mut usize,
    ) -> *const c_char;

    /// Frees a string from `antlr_node_to_string_tree`. A NULL `text` has no
    /// effect.
    ///
    /// `text` must be NULL or a string from `antlr_node_to_string_tree` with
    /// its length `len`.
    pub fn antlr_string_free(text: *mut c_char, len: usize);

    /// Sets the arena allocation limit in bytes for the parses that start
    /// after this call, for all grammars of the bundle. 0 removes the limit.
    /// A parse that goes above the limit ends with `ANTLR_STATUS_FATAL`.
    ///
    /// The runtime compares the arena size with the limit only when it
    /// allocates a parse tree node, not when it allocates a token. Thus
    /// `antlr_lex` does not apply the limit.
    ///
    /// Returns false and has no effect when the bundle was built without the
    /// `arena-allocation-limit` feature of `dbt-antlr-runtime`.
    pub fn antlr_set_arena_allocation_limit(limit_bytes: usize) -> bool;

    /// Sets the nesting limits of the `deep-recursion` thread stack check for
    /// all grammars of the bundle.
    ///
    /// `max_growth_bytes` is the maximum total size in bytes of the segments
    /// that the runtime adds to a thread stack (default: 16 MiB,
    /// `16 * 1024 * 1024`). The runtime adds 1 MiB segments, and does not add a
    /// segment that takes the total past `max_growth_bytes`. A value of 0
    /// prevents stack growth.
    ///
    /// `max_unmeasured_depth` is the maximum nesting depth of checked calls on
    /// targets where the runtime cannot measure or grow the thread stack
    /// (default: 1000).
    ///
    /// The new limits apply to all subsequent thread-stack checks on all
    /// threads, even in parses that are already in progress. A parse that needs
    /// more than either limit ends with `ANTLR_STATUS_FATAL`.
    ///
    /// Returns false and has no effect when the bundle was built without the
    /// `deep-recursion` feature of `dbt-antlr-runtime`.
    pub fn antlr_set_nesting_limits(max_growth_bytes: usize, max_unmeasured_depth: usize) -> bool;
}

const _: AbiVersionFn = antlr_abi_version;
const _: GrammarLookupFn = antlr_grammar_lookup;
const _: GrammarInfoFn = antlr_grammar_info;
const _: ParseEntryFn = antlr_parse;
const _: LexEntryFn = antlr_lex;
const _: NodeToStringTreeFn = antlr_node_to_string_tree;
const _: SessionInfoFn = antlr_session_info;
const _: SessionFreeFn = antlr_session_free;
const _: TokenLocationFn = antlr_token_location;
const _: TokenTextFallbackFn = antlr_token_text_fallback;
const _: StringFreeFn = antlr_string_free;
const _: SetArenaAllocationLimitFn = antlr_set_arena_allocation_limit;
const _: SetNestingLimitsFn = antlr_set_nesting_limits;

/// See [`antlr_session_info`].
///
/// # Safety
///
/// `session` must be NULL or a live session from `antlr_parse` or
/// `antlr_lex`.
pub unsafe fn session_info(session: *const AntlrSession) -> *const AntlrSessionInfo {
    // SAFETY: The caller passes NULL or a live session.
    unsafe { session.as_ref() }.map_or(ptr::null(), |session| ptr::from_ref(session.info()))
}

/// See [`antlr_session_free`].
///
/// # Safety
///
/// `session` must be NULL or a live session from `antlr_parse` or
/// `antlr_lex`.
pub unsafe fn session_free(session: *mut AntlrSession) {
    if session.is_null() {
        return;
    }
    // SAFETY: The caller passes a live session, which `antlr_parse` or
    // `antlr_lex` allocated with `Box::into_raw`.
    let session = unsafe { Box::from_raw(session) };
    // A panic must not unwind into C. Forget the payload, because its drop
    // can also panic.
    if let Err(payload) = panic::catch_unwind(AssertUnwindSafe(move || drop(session))) {
        std::mem::forget(payload);
    }
}

/// See [`antlr_node_to_string_tree`].
///
/// # Safety
///
/// `session` must be NULL or a live session from `antlr_parse` or
/// `antlr_lex`. `node` must be NULL or a node of the parse tree of
/// `session`. `out_len` must be NULL or valid for writes.
pub unsafe fn node_to_string_tree(
    session: *const AntlrSession,
    node: *const AntlrTreeNode,
    out_len: *mut usize,
) -> *mut c_char {
    // SAFETY: The caller passes NULL or a live session.
    let Some(session) = (unsafe { session.as_ref() }) else {
        return ptr::null_mut();
    };
    let Some(grammar) = session.grammar() else {
        return ptr::null_mut();
    };
    if session.info().root.is_null() {
        return ptr::null_mut();
    }
    if node.is_null() || out_len.is_null() {
        return ptr::null_mut();
    }
    // SAFETY: The caller passes a node of the parse tree of `session`, and
    // `grammar` is the grammar of that tree.
    match panic::catch_unwind(AssertUnwindSafe(|| unsafe { (grammar.string_tree)(node) })) {
        // SAFETY: The caller passes a pointer that is valid for writes.
        Ok(text) => unsafe { into_c_string(text, out_len) },
        Err(payload) => {
            std::mem::forget(payload);
            ptr::null_mut()
        }
    }
}

/// See [`antlr_token_location`].
///
/// # Safety
///
/// `token` must be NULL or a token of a live session. `out_line` and
/// `out_column` must be NULL or valid for writes.
pub unsafe fn token_location(
    token: *const AntlrToken,
    out_line: *mut u32,
    out_column: *mut i32,
) -> bool {
    if token.is_null() || out_line.is_null() || out_column.is_null() {
        return false;
    }
    // SAFETY: The caller passes a token of a live session.
    let token = unsafe { common_token(token) };
    let Ok((line, column)) = panic::catch_unwind(AssertUnwindSafe(|| {
        (token.get_line(), token.get_char_position_in_line())
    })) else {
        return false;
    };
    // SAFETY: The caller passes pointers that are valid for writes.
    unsafe {
        out_line.write(line);
        out_column.write(column);
    }
    true
}

/// See [`antlr_token_text_fallback`].
///
/// # Safety
///
/// `token` must be NULL or a token of a live session. `out_len` must be NULL
/// or valid for writes.
pub unsafe fn token_text_fallback(token: *const AntlrToken, out_len: *mut usize) -> *const c_char {
    if token.is_null() || out_len.is_null() {
        return ptr::null();
    }
    // SAFETY: The caller passes a token of a live session.
    let token = unsafe { common_token(token) };
    let (text, len) = match panic::catch_unwind(AssertUnwindSafe(|| token.get_text())) {
        Ok(text) => (text.as_ptr().cast(), text.len()),
        Err(payload) => {
            std::mem::forget(payload);
            (ptr::null(), 0)
        }
    };
    // SAFETY: The caller passes a pointer that is valid for writes.
    unsafe { out_len.write(len) };
    text
}

/// See [`antlr_string_free`].
///
/// # Safety
///
/// `text` must be NULL or a string from `antlr_node_to_string_tree` with its
/// length `len`.
pub unsafe fn string_free(text: *mut c_char, len: usize) {
    if text.is_null() {
        return;
    }
    // SAFETY: The string came from `Box::<[u8]>::into_raw` with this length.
    drop(unsafe { Box::from_raw(ptr::slice_from_raw_parts_mut(text.cast::<u8>(), len)) });
}

/// See [`antlr_set_arena_allocation_limit`].
pub fn set_arena_allocation_limit(limit_bytes: usize) -> bool {
    #[cfg(feature = "arena-allocation-limit")]
    {
        crate::set_default_arena_alloc_limit(limit_bytes);
        true
    }
    #[cfg(not(feature = "arena-allocation-limit"))]
    {
        let _ = limit_bytes;
        false
    }
}

/// See [`antlr_set_nesting_limits`].
pub fn set_nesting_limits(max_growth_bytes: usize, max_unmeasured_depth: usize) -> bool {
    #[cfg(feature = "deep-recursion")]
    {
        crate::set_nesting_limits(max_growth_bytes, max_unmeasured_depth);
        true
    }
    #[cfg(not(feature = "deep-recursion"))]
    {
        let _ = (max_growth_bytes, max_unmeasured_depth);
        false
    }
}

/// The token behind an overlay pointer.
///
/// # Safety
///
/// `token` must be a token of a live session.
unsafe fn common_token<'a>(token: *const AntlrToken) -> &'a CommonToken<'a> {
    // SAFETY: `AntlrToken` mirrors the layout of `CommonToken`, and the caller
    // passes a token of a live session.
    unsafe { &*token.cast::<CommonToken<'a>>() }
}

/// Converts a string into a buffer for `antlr_string_free`.
///
/// # Safety
///
/// `out_len` must be valid for writes.
unsafe fn into_c_string(text: String, out_len: *mut usize) -> *mut c_char {
    let bytes = text.into_bytes().into_boxed_slice();
    // SAFETY: The caller passes a pointer that is valid for writes.
    unsafe { out_len.write(bytes.len()) };
    Box::into_raw(bytes).cast::<c_char>()
}
