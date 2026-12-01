//! The implementations of the grammar-dependent entry points that
//! `export_grammars!` defines.

use std::ffi::c_char;
use std::panic::{self, AssertUnwindSafe};
use std::ptr;

use super::grammar::{AntlrGrammarInfo, Grammar};
use super::session::{
    self, AntlrSession, ANTLR_STATUS_INVALID_GRAMMAR, ANTLR_STATUS_INVALID_INPUT,
};

/// A grammar with a name given by `export_grammars!`.
#[derive(Debug)]
pub struct RegisteredGrammar {
    name: &'static str,
    grammar: &'static Grammar,
}

impl RegisteredGrammar {
    /// Gives `grammar` the name `name`.
    pub const fn new(name: &'static str, grammar: &'static Grammar) -> Self {
        Self { name, grammar }
    }
}

/// Returns true when no two grammars have the same name.
pub const fn names_are_unique(grammars: &[RegisteredGrammar]) -> bool {
    let mut i = 0;
    while i < grammars.len() {
        let mut j = i + 1;
        while j < grammars.len() {
            if str_eq(grammars[i].name, grammars[j].name) {
                return false;
            }
            j += 1;
        }
        i += 1;
    }
    true
}

const fn str_eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

fn grammar(grammars: &[RegisteredGrammar], grammar_id: i32) -> Option<&'static Grammar> {
    let index = usize::try_from(grammar_id).ok()?;
    grammars.get(index).map(|registered| registered.grammar)
}

/// See `antlr_grammar_lookup`.
///
/// # Safety
///
/// `name` must point to `name_len` readable bytes.
pub unsafe fn grammar_lookup(
    grammars: &[RegisteredGrammar],
    name: *const c_char,
    name_len: usize,
) -> i32 {
    if name.is_null() {
        return -1;
    }
    // SAFETY: The caller passes `name_len` readable bytes at `name`.
    let name = unsafe { std::slice::from_raw_parts(name.cast::<u8>(), name_len) };
    grammars
        .iter()
        .position(|registered| registered.name.as_bytes() == name)
        .and_then(|index| i32::try_from(index).ok())
        .unwrap_or(-1)
}

/// See `antlr_grammar_info`.
pub fn grammar_info(grammars: &[RegisteredGrammar], grammar_id: i32) -> *const AntlrGrammarInfo {
    grammar(grammars, grammar_id).map_or(ptr::null(), |grammar| ptr::from_ref(grammar.info()))
}

/// See `antlr_parse`.
///
/// # Safety
///
/// `input` must point to `input_len` readable bytes, which stay valid and
/// unchanged until `antlr_session_free`.
pub unsafe fn parse(
    grammars: &[RegisteredGrammar],
    grammar_id: i32,
    rule_index: u32,
    input: *const c_char,
    input_len: usize,
) -> *mut AntlrSession {
    // SAFETY: The caller passes the same guarantees for `input`.
    unsafe {
        run(grammars, grammar_id, input, input_len, |grammar, input| {
            session::parse(grammar, rule_index, input)
        })
    }
}

/// See `antlr_lex`.
///
/// # Safety
///
/// `input` must point to `input_len` readable bytes, which stay valid and
/// unchanged until `antlr_session_free`.
pub unsafe fn lex(
    grammars: &[RegisteredGrammar],
    grammar_id: i32,
    mode: u32,
    input: *const c_char,
    input_len: usize,
) -> *mut AntlrSession {
    // SAFETY: The caller passes the same guarantees for `input`.
    unsafe {
        run(grammars, grammar_id, input, input_len, |grammar, input| {
            session::lex(grammar, mode, input)
        })
    }
}

/// Finds the grammar and the input of an entry point, and gives them to
/// `start`. Returns the session in a box for `antlr_session_free`, or NULL
/// when a panic occurs outside of the recognizer.
///
/// # Safety
///
/// `input` must point to `input_len` readable bytes, which stay valid and
/// unchanged until `antlr_session_free`.
unsafe fn run(
    grammars: &[RegisteredGrammar],
    grammar_id: i32,
    input: *const c_char,
    input_len: usize,
    start: impl FnOnce(&'static Grammar, &[u8]) -> AntlrSession,
) -> *mut AntlrSession {
    let outcome = panic::catch_unwind(AssertUnwindSafe(|| {
        let Some(grammar) = grammar(grammars, grammar_id) else {
            return AntlrSession::failure(
                ANTLR_STATUS_INVALID_GRAMMAR,
                format!("the bundle has no grammar with ID {grammar_id}"),
            );
        };
        let input = if input_len == 0 {
            &[][..]
        } else if input.is_null() {
            return AntlrSession::failure(ANTLR_STATUS_INVALID_INPUT, "the input pointer is NULL");
        } else {
            // SAFETY: The caller passes `input_len` readable bytes at `input`,
            // which outlive the session.
            unsafe { std::slice::from_raw_parts(input.cast::<u8>(), input_len) }
        };
        start(grammar, input)
    }));
    match outcome {
        Ok(session) => Box::into_raw(Box::new(session)),
        Err(payload) => {
            std::mem::forget(payload);
            ptr::null_mut()
        }
    }
}
