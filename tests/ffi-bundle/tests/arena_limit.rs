//! The arena allocation limit of `antlr_set_arena_allocation_limit`.
//!
//! The limit is global, so this test runs in its own process.

use dbt_antlr_ffi_test_bundle::GRAMMAR_NAMES;
use dbt_antlr_runtime::ffi::{
    ANTLR_STATUS_FATAL, ANTLR_STATUS_OK, ParseEntryFn, antlr_grammar_lookup, antlr_lex,
    antlr_parse, antlr_session_free, antlr_session_info, antlr_set_arena_allocation_limit,
};

/// The status and the message of `entry` (`antlr_parse` or `antlr_lex`) on
/// `input`.
fn run(entry: ParseEntryFn, input: &str) -> (i32, String) {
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
        let status = info.status;
        if status != ANTLR_STATUS_OK {
            assert!(info.root.is_null() && info.tokens.is_null());
        }
        antlr_session_free(session);
        (status, message)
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
    for entry in [antlr_parse as ParseEntryFn, antlr_lex] {
        // SAFETY: See above.
        assert!(unsafe { antlr_set_arena_allocation_limit(1024) });
        let (status, message) = run(entry, &input);
        assert_eq!(status, ANTLR_STATUS_FATAL);
        assert!(message.contains("limit"), "{message}");

        // SAFETY: See above.
        assert!(unsafe { antlr_set_arena_allocation_limit(0) });
        assert_eq!(run(entry, &input).0, ANTLR_STATUS_OK);

        // SAFETY: See above.
        assert!(unsafe { antlr_set_arena_allocation_limit(1024) });
        assert_eq!(run(entry, &input), (ANTLR_STATUS_FATAL, message));
        // SAFETY: See above.
        assert!(unsafe { antlr_set_arena_allocation_limit(0) });
    }
}
