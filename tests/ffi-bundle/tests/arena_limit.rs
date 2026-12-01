//! The arena allocation limit of `antlr_set_arena_allocation_limit`.
//!
//! The limit is global, so this test runs in its own process.

use std::ffi::c_char;

use dbt_antlr_ffi_test_bundle::GRAMMAR_NAMES;
use dbt_antlr_runtime::ffi::{
    ANTLR_STATUS_FATAL, ANTLR_STATUS_OK, AntlrSession, antlr_grammar_lookup, antlr_lex,
    antlr_parse, antlr_session_free, antlr_session_info, antlr_set_arena_allocation_limit,
};

/// The type of `antlr_parse` and `antlr_lex`.
type EntryFn = unsafe extern "C" fn(i32, u32, *const c_char, usize) -> *mut AntlrSession;

/// The status, the message, and the token count of `entry` on `input`.
fn run(entry: EntryFn, input: &str) -> (i32, String, usize) {
    let name = GRAMMAR_NAMES[0];
    // SAFETY: `name` and `input` are readable, and `input` outlives the
    // session.
    unsafe {
        let session = entry(
            antlr_grammar_lookup(name.as_ptr().cast(), name.len()),
            0,
            input.as_ptr().cast(),
            input.len(),
        );
        let info = &*antlr_session_info(session);
        let message = info.message.as_str().unwrap_or_default().to_owned();
        let result = (info.status, message, info.token_count);
        if info.status != ANTLR_STATUS_OK {
            assert!(info.root.is_null() && info.tokens.is_null());
        }
        antlr_session_free(session);
        result
    }
}

#[test]
fn arena_allocation_limit() {
    let input = "a,b,c\n".repeat(100);
    // SAFETY: `antlr_set_arena_allocation_limit` has no memory preconditions.
    let supported = unsafe { antlr_set_arena_allocation_limit(1024) };
    assert_eq!(supported, cfg!(feature = "arena-allocation-limit"));
    if !supported {
        return;
    }
    let (status, message, _) = run(antlr_parse, &input);
    assert_eq!(status, ANTLR_STATUS_FATAL);
    assert!(message.contains("limit"), "{message}");

    assert_eq!(
        run(antlr_lex, &input),
        (ANTLR_STATUS_OK, String::new(), 601),
        "antlr_lex does not apply the limit"
    );

    // SAFETY: See above.
    assert!(unsafe { antlr_set_arena_allocation_limit(0) });
    assert_eq!(run(antlr_parse, &input).0, ANTLR_STATUS_OK);

    // SAFETY: See above.
    assert!(unsafe { antlr_set_arena_allocation_limit(1024) });
    assert_eq!(run(antlr_parse, &input), (ANTLR_STATUS_FATAL, message, 0));
    // SAFETY: See above.
    assert!(unsafe { antlr_set_arena_allocation_limit(0) });
}
