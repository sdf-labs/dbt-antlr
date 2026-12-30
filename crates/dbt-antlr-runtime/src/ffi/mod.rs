//! A C ABI over `dbt-antlr-runtime` parse trees and token lists, for shared
//! libraries, dynamic plugins, and foreign-language bindings.
//!
//! Enable this module with the `ffi` Cargo feature of `dbt-antlr-runtime`.
//!
//! The ABI has three parts:
//!
//! - **Overlay types** ([`AntlrTreeNode`], [`AntlrToken`], ...): `#[repr(C)]`
//!   mirrors of the runtime parse tree layout. C code reads trees and tokens
//!   in the arena directly through pointers, without calls into Rust. The
//!   layout is the same for all grammars.
//! - **Sessions** ([`AntlrSession`]): `antlr_parse` parses an input into an
//!   arena that the session owns, and `antlr_lex` lexes an input into the
//!   arena of the session. Both collect the syntax errors.
//!   `antlr_session_free` frees the arena.
//! - **A grammar registry**: [`export_grammars!`] gives names to the
//!   grammars of a bundle and defines the C entry points. One bundle (for
//!   example one shared or static library) can export many grammars with one
//!   copy of the runtime.
//!
//! `include/antlr.h` declares the complete ABI for C. A test makes sure that
//! the header agrees with this module.
//!
//! # Bundles
//!
//! Generate each grammar with `dbt-antlr-codegen --ffi`. Next to the
//! recognizers, the generator writes `<parser>_ffi.rs`, which defines a
//! [`Grammar`] static named `GRAMMAR`. A bundle crate (`crate-type =
//! ["cdylib"]` or `["staticlib"]`) includes the generated modules and exports
//! the grammars:
//!
//! ```ignore
//! mod csv {
//!     pub mod csvlexer;
//!     pub mod csvlistener;
//!     pub mod csvparser;
//!     pub mod csvparser_ffi;
//! }
//!
//! dbt_antlr_runtime::ffi::export_grammars! {
//!     "csv" => csv::csvparser_ffi::GRAMMAR,
//! }
//! ```
//!
//! C callers look up each grammar by the name that `export_grammars!` gives it
//! (see [`antlr_grammar_lookup`]).
//!
//! We recommend the `deep-recursion` feature for all bundles. Without it,
//! deeply nested input can overflow the thread stack and stop the process.
//! With it, a parse that goes above the nesting limit ends with
//! `ANTLR_STATUS_FATAL`.
//!
//! # Element labels
//!
//! [`AntlrRuleInfo::label_tables`] has one label table for each context type
//! of a rule. Each [`AntlrLabelInfo`] of a table gives the name, the kind, and
//! the position of an element label (`x=e` or `xs+=e`) in the rule node. C
//! code reads the labels in place with the `antlr_label_` accessors of
//! `antlr.h`, without copies and without calls into Rust.
//!
//! The tables contain only the labels of the grammar. A rule node can also
//! hold other values, for example the last value of a list label. The tables
//! do not show these values.
//!
//! # Thread safety
//!
//! All C entry points are safe to call from multiple threads under these
//! rules:
//!
//! - Registry queries (`antlr_abi_version`, `antlr_grammar_lookup`, and
//!   `antlr_grammar_info`) read immutable static data and need no
//!   synchronization.
//! - `antlr_parse` and `antlr_lex` allocate an independent [`AntlrSession`]
//!   on each call. Multiple threads can run `antlr_parse` and `antlr_lex` at
//!   the same time, even on the same grammar or input buffer.
//! - After `antlr_parse` or `antlr_lex` returns, the session, its parse tree,
//!   its tokens, and its diagnostics are read-only (`antlr_token_location`
//!   initializes the line index once through a thread-safe `OnceLock`).
//!   Multiple threads can walk the same live session and call
//!   `antlr_session_info`, `antlr_node_to_string_tree`,
//!   `antlr_token_location`, and `antlr_token_text_fallback` at the same
//!   time. A session is not bound to the thread that created it.
//! - `antlr_session_free` needs exclusive access to the session. No thread
//!   can access the session or any pointer into it during or after
//!   `antlr_session_free`.
//! - `antlr_set_arena_allocation_limit` stores an atomic bundle-wide limit
//!   for `antlr_parse` calls that start after it. `antlr_lex` does not
//!   apply the limit.
//!
//! # Safe Rust client (`ffi::client`)
//!
//! Enable the `ffi-dlopen` Cargo feature on non-Wasm targets to load a bundle
//! `cdylib` at runtime with [`client::GrammarBundle::open`]. You can also link
//! a bundle statically and connect with [`client::GrammarBundle::from_linked`].
//!
//! The [`client`] module supports two host styles:
//!
//! - **Dynamic host**: A dynamic host calls [`client::GrammarBundle::grammar`]
//!   and walks trees through [`client::Tree::classify`],
//!   [`client::Tree::children`], and [`client::Tree::labels`]. One compiled
//!   host can open multiple `cdylib` bundles at the same time without symbol
//!   collisions or grammar codegen.
//! - **Typed host**: A typed host uses thin client modules generated with
//!   `dbt-antlr-codegen --ffi-client-only` (`Config::ffi_client_only(true)`).
//!   It binds a `<Parser>Client` or `<Lexer>Client` to a
//!   [`client::GrammarBundle`] with `bind` or `bind_as`. These methods compare
//!   the loaded grammar schema against the generated expectations and return
//!   [`client::BindError`] on drift.
//!
//! Each [`client::ParseSession`] and [`client::LexSession`] keeps the loaded
//! bundle alive through an `Arc` keepalive until the last session drops.
//!
//! ```no_run
//! # #[cfg(all(feature = "ffi-dlopen", not(target_family = "wasm")))]
//! # fn demo() -> Result<(), Box<dyn std::error::Error>> {
//! use dbt_antlr_runtime::ffi::client::GrammarBundle;
//!
//! // SAFETY: The library is a trusted bundle built with `export_grammars!`.
//! let bundle = unsafe { GrammarBundle::open("libmy_bundle.so") }?;
//! let grammar = bundle.grammar("csv")?;
//! let session = grammar.parse_by_name("csvFile", "a,b\n1,2\n")?;
//! assert_eq!(session.root().rule_name(), Some("csvFile"));
//! # Ok(())
//! # }
//! ```

#[cfg(not(target_pointer_width = "64"))]
compile_error!("the `ffi` feature of `dbt-antlr-runtime` only supports 64-bit targets");

mod abi;
/// cbindgen:ignore
pub mod client;
mod grammar;
mod lex;
/// cbindgen:ignore
mod loader;
mod overlay;
mod registry;
mod session;

pub use abi::{
    antlr_abi_version, antlr_grammar_info, antlr_grammar_lookup, antlr_lex,
    antlr_node_to_string_tree, antlr_parse, antlr_session_free, antlr_session_info,
    antlr_set_arena_allocation_limit, antlr_string_free, antlr_token_location,
    antlr_token_text_fallback, AbiVersionFn, GrammarInfoFn, GrammarLookupFn, LexEntryFn,
    NodeToStringTreeFn, ParseEntryFn, SessionFreeFn, SessionInfoFn, SetArenaAllocationLimitFn,
    StringFreeFn, TokenLocationFn, TokenTextFallbackFn,
};
pub use grammar::{
    names, AntlrGrammarInfo, AntlrLabelInfo, AntlrLabelTable, AntlrRuleInfo, AntlrStr, Grammar,
    GrammarInfoError, LexFn, LexOutput, ParseFn, ParseOutput, StringTreeFn, ANTLR_LABEL_NO_RULE,
    ANTLR_LABEL_RULE, ANTLR_LABEL_RULE_LIST, ANTLR_LABEL_TOKEN, ANTLR_LABEL_TOKEN_LIST,
};
pub use lex::lex_all;
pub use loader::{BoxedLoaderError, BundleApi, LoadError};
pub use overlay::{
    AntlrChildrenStore, AntlrLeafBody, AntlrListLabel, AntlrListLabelStore, AntlrNodeBody,
    AntlrNodeChildren, AntlrRuleBody, AntlrToken, AntlrTreeNode, ANTLR_ABI_VERSION,
    ANTLR_CHILDREN_INLINE_SLOTS, ANTLR_LEXER_DEFAULT_MODE, ANTLR_NODE_LEAF_SIZE,
    ANTLR_NODE_TAG_ERROR, ANTLR_NODE_TAG_FIRST_RULE, ANTLR_NODE_TAG_TERMINAL,
    ANTLR_TOKEN_DEFAULT_CHANNEL, ANTLR_TOKEN_EOF, ANTLR_TOKEN_HIDDEN_CHANNEL,
    ANTLR_TOKEN_TYPE_BITS,
};
pub use session::{
    AntlrSession, AntlrSessionInfo, AntlrSyntaxError, CollectingErrorListener, ErrorCollector,
    ANTLR_ERROR_ORIGIN_LEXER, ANTLR_ERROR_ORIGIN_PARSER, ANTLR_STATUS_FATAL,
    ANTLR_STATUS_INVALID_GRAMMAR, ANTLR_STATUS_INVALID_INPUT, ANTLR_STATUS_INVALID_MODE,
    ANTLR_STATUS_INVALID_RULE, ANTLR_STATUS_INVALID_UTF8, ANTLR_STATUS_OK,
};

#[doc(hidden)]
pub mod __private {
    pub use super::abi::{
        node_to_string_tree, session_free, session_info, set_arena_allocation_limit, string_free,
        token_location, token_text_fallback,
    };
    pub use super::registry::*;
}

#[doc(hidden)]
#[macro_export]
macro_rules! __dbt_antlr_export_grammars {
    ($($name:literal => $grammar:path),* $(,)?) => {
        const _: () = {
            const GRAMMARS: &[$crate::ffi::__private::RegisteredGrammar] = &[
                $($crate::ffi::__private::RegisteredGrammar::new($name, &$grammar),)*
            ];
            const _: () = ::core::assert!(
                $crate::ffi::__private::names_are_unique(GRAMMARS),
                "export_grammars!: two grammars have the same name",
            );

            #[unsafe(no_mangle)]
            extern "C" fn antlr_abi_version() -> u32 {
                $crate::ffi::ANTLR_ABI_VERSION
            }

            #[unsafe(no_mangle)]
            unsafe extern "C" fn antlr_grammar_lookup(
                name: *const ::core::ffi::c_char,
                name_len: usize,
            ) -> i32 {
                // SAFETY: The C caller passes `name_len` readable bytes.
                unsafe { $crate::ffi::__private::grammar_lookup(GRAMMARS, name, name_len) }
            }

            #[unsafe(no_mangle)]
            extern "C" fn antlr_grammar_info(
                grammar_id: i32,
            ) -> *const $crate::ffi::AntlrGrammarInfo {
                $crate::ffi::__private::grammar_info(GRAMMARS, grammar_id)
            }

            #[unsafe(no_mangle)]
            unsafe extern "C" fn antlr_parse(
                grammar_id: i32,
                rule_index: u32,
                input: *const ::core::ffi::c_char,
                input_len: usize,
            ) -> *mut $crate::ffi::AntlrSession {
                // SAFETY: The C caller passes `input_len` readable bytes that
                // outlive the session.
                unsafe {
                    $crate::ffi::__private::parse(GRAMMARS, grammar_id, rule_index, input, input_len)
                }
            }

            #[unsafe(no_mangle)]
            unsafe extern "C" fn antlr_lex(
                grammar_id: i32,
                mode: u32,
                input: *const ::core::ffi::c_char,
                input_len: usize,
            ) -> *mut $crate::ffi::AntlrSession {
                // SAFETY: The C caller passes `input_len` readable bytes that
                // outlive the session.
                unsafe { $crate::ffi::__private::lex(GRAMMARS, grammar_id, mode, input, input_len) }
            }

            #[unsafe(no_mangle)]
            unsafe extern "C" fn antlr_node_to_string_tree(
                session: *const $crate::ffi::AntlrSession,
                node: *const $crate::ffi::AntlrTreeNode,
                out_len: *mut usize,
            ) -> *mut ::core::ffi::c_char {
                // SAFETY: The C caller passes NULL or a live session, NULL or
                // a node of its parse tree, and NULL or a writable length.
                unsafe { $crate::ffi::__private::node_to_string_tree(session, node, out_len) }
            }

            #[unsafe(no_mangle)]
            unsafe extern "C" fn antlr_session_info(
                session: *const $crate::ffi::AntlrSession,
            ) -> *const $crate::ffi::AntlrSessionInfo {
                // SAFETY: The C caller passes NULL or a live session.
                unsafe { $crate::ffi::__private::session_info(session) }
            }

            #[unsafe(no_mangle)]
            unsafe extern "C" fn antlr_session_free(
                session: *mut $crate::ffi::AntlrSession,
            ) {
                // SAFETY: The C caller passes NULL or a live session.
                unsafe { $crate::ffi::__private::session_free(session) }
            }

            #[unsafe(no_mangle)]
            unsafe extern "C" fn antlr_token_location(
                token: *const $crate::ffi::AntlrToken,
                out_line: *mut u32,
                out_column: *mut i32,
            ) -> bool {
                // SAFETY: The C caller passes NULL or a live token and
                // writable output pointers.
                unsafe { $crate::ffi::__private::token_location(token, out_line, out_column) }
            }

            #[unsafe(no_mangle)]
            unsafe extern "C" fn antlr_token_text_fallback(
                token: *const $crate::ffi::AntlrToken,
                out_len: *mut usize,
            ) -> *const ::core::ffi::c_char {
                // SAFETY: The C caller passes NULL or a live token and a
                // writable length.
                unsafe { $crate::ffi::__private::token_text_fallback(token, out_len) }
            }

            #[unsafe(no_mangle)]
            unsafe extern "C" fn antlr_string_free(
                text: *mut ::core::ffi::c_char,
                len: usize,
            ) {
                // SAFETY: The C caller passes NULL or a string from
                // `antlr_node_to_string_tree` with its length.
                unsafe { $crate::ffi::__private::string_free(text, len) }
            }

            #[unsafe(no_mangle)]
            extern "C" fn antlr_set_arena_allocation_limit(limit_bytes: usize) -> bool {
                $crate::ffi::__private::set_arena_allocation_limit(limit_bytes)
            }

            const _: $crate::ffi::AbiVersionFn = antlr_abi_version;
            const _: $crate::ffi::GrammarLookupFn = antlr_grammar_lookup;
            const _: $crate::ffi::GrammarInfoFn = antlr_grammar_info;
            const _: $crate::ffi::ParseEntryFn = antlr_parse;
            const _: $crate::ffi::LexEntryFn = antlr_lex;
            const _: $crate::ffi::NodeToStringTreeFn = antlr_node_to_string_tree;
            const _: $crate::ffi::SessionInfoFn = antlr_session_info;
            const _: $crate::ffi::SessionFreeFn = antlr_session_free;
            const _: $crate::ffi::TokenLocationFn = antlr_token_location;
            const _: $crate::ffi::TokenTextFallbackFn = antlr_token_text_fallback;
            const _: $crate::ffi::StringFreeFn = antlr_string_free;
            const _: $crate::ffi::SetArenaAllocationLimitFn = antlr_set_arena_allocation_limit;
        };
    };
}

/// Exports grammars from a bundle crate under the given names, and defines
/// all `antlr_*` C ABI entry points for the bundle.
///
/// Use this macro once, in the crate that becomes the shared library or the
/// static library. The grammar IDs are the positions in the list, starting at
/// 0. Two grammars cannot have the same name.
///
/// ```ignore
/// dbt_antlr_runtime::ffi::export_grammars! {
///     "csv" => csvparser_ffi::GRAMMAR,
///     "labels" => labelsparser_ffi::GRAMMAR,
/// }
/// ```
#[doc(inline)]
pub use crate::__dbt_antlr_export_grammars as export_grammars;
