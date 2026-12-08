//! A `dbt_antlr_runtime::ffi` bundle with the grammars of the C ABI tests:
//!
//! - `csv`: the combined `CSV` grammar (hidden whitespace, rows with many
//!   children).
//! - `labels`: the combined `Labels` grammar (labeled alternatives, left
//!   recursion, error recovery).
//! - `keywords`: the split `KeywordsLexer`/`KeywordsParser` grammar (rule
//!   names that are Python keywords, a rule with an argument, a token
//!   remapped to `EOF`, and an action that panics). The lexer has a second
//!   mode, tokens on the hidden channel and on a custom channel, an action
//!   that replaces the token text, and an action that panics.
//! - `labelkinds`: the combined `LabelKinds` grammar (element labels of each
//!   kind).
//!
//! `gen_grammars.sh` regenerates `src/generated` and `python/gen`.
//! `c_smoke_test.sh` links `c/smoke.c` with the static library of the bundle
//! and runs the result, to test `include/antlr.h` with a C compiler and a C++
//! compiler.

#[rustfmt::skip]
mod generated {
    // Generated recognizers: lint with the codegen templates, not here.
    #![allow(clippy::all, warnings)]
    pub mod csvlexer;
    pub mod csvparser;
    pub mod csvparser_ffi;
    pub mod keywordslexer;
    pub mod keywordsparser;
    pub mod keywordsparser_ffi;
    pub mod labelslexer;
    pub mod labelsparser;
    pub mod labelsparser_ffi;
    pub mod labelkindslexer;
    pub mod labelkindsparser;
    pub mod labelkindsparser_ffi;
}

/// The names of the grammars of the bundle, in grammar ID order.
pub const GRAMMAR_NAMES: [&str; 4] = ["csv", "labels", "keywords", "labelkinds"];

dbt_antlr_runtime::ffi::export_grammars! {
    "csv" => generated::csvparser_ffi::GRAMMAR,
    "labels" => generated::labelsparser_ffi::GRAMMAR,
    "keywords" => generated::keywordsparser_ffi::GRAMMAR,
    "labelkinds" => generated::labelkindsparser_ffi::GRAMMAR,
}
