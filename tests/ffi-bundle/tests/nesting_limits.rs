//! The nesting limits of `antlr_set_nesting_limits`.
//!
//! The limits are global, so this test runs in its own process.

use dbt_antlr_ffi_test_bundle as _;
use dbt_antlr_runtime::ffi::{
    ANTLR_STATUS_FATAL, ANTLR_STATUS_OK, antlr_grammar_lookup, antlr_parse, antlr_session_free,
    antlr_session_info, antlr_set_nesting_limits,
};

const SMALL_STACK_BYTES: usize = 256 * 1024;
const DEFAULT_MAX_GROWTH_BYTES: usize = 16 * 1024 * 1024;
const DEFAULT_MAX_UNMEASURED_DEPTH: usize = 1000;

/// Runs `antlr_parse` on the `labels` grammar (`s` rule) on a small thread
/// stack and returns the status and error message.
fn parse_labels_on_small_stack(input: &str) -> (i32, String) {
    let input = input.to_owned();
    std::thread::Builder::new()
        .stack_size(SMALL_STACK_BYTES)
        .spawn(move || {
            let name = "labels";
            // SAFETY: `name` and `input` are readable, and `input` outlives the
            // session.
            unsafe {
                let grammar_id = antlr_grammar_lookup(name.as_ptr().cast(), name.len());
                let session = antlr_parse(grammar_id, 0, input.as_ptr().cast(), input.len());
                let info = &*antlr_session_info(session);
                let message = info.message.as_str().unwrap_or_default().to_owned();
                let result = (info.status, message);
                if info.status != ANTLR_STATUS_OK {
                    assert!(info.root.is_null() && info.tokens.is_null());
                }
                antlr_session_free(session);
                result
            }
        })
        .unwrap()
        .join()
        .unwrap()
}

#[test]
fn nesting_limits() {
    let input = "{".repeat(2500) + "a" + &"}".repeat(2500);

    // SAFETY: `antlr_set_nesting_limits` has no memory preconditions.
    let supported = unsafe { antlr_set_nesting_limits(0, DEFAULT_MAX_UNMEASURED_DEPTH) };
    assert_eq!(supported, cfg!(feature = "deep-recursion"));
    if !supported {
        return;
    }

    let (status, message) = parse_labels_on_small_stack(&input);
    assert_eq!(status, ANTLR_STATUS_FATAL);
    assert!(message.contains("Nesting limit exceeded"), "{message}");

    // SAFETY: See above.
    assert!(unsafe { antlr_set_nesting_limits(4 * 1024 * 1024, DEFAULT_MAX_UNMEASURED_DEPTH) });
    assert_eq!(parse_labels_on_small_stack(&input).0, ANTLR_STATUS_OK);

    // SAFETY: See above.
    assert!(unsafe { antlr_set_nesting_limits(0, DEFAULT_MAX_UNMEASURED_DEPTH) });
    assert_eq!(
        parse_labels_on_small_stack(&input),
        (ANTLR_STATUS_FATAL, message)
    );

    // SAFETY: See above.
    assert!(unsafe {
        antlr_set_nesting_limits(DEFAULT_MAX_GROWTH_BYTES, DEFAULT_MAX_UNMEASURED_DEPTH)
    });
}
