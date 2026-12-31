//! Host-only test crate for `dbt_antlr_runtime::ffi::client` over `dlopen`.
//!
//! This crate has no Cargo dependency on any grammar bundle crate. Its
//! `build.rs` generates only thin typed client views with
//! `Config::ffi_client_only(true)`.
#![warn(missing_docs, clippy::pedantic)]

/// Generated typed lexer client for `CSV`.
pub mod csv_lexer {
    include!(concat!(env!("OUT_DIR"), "/csvlexer_client.rs"));
}

/// Generated typed parser client for `CSV`.
pub mod csv_parser {
    include!(concat!(env!("OUT_DIR"), "/csvparser_client.rs"));
}

/// Generated typed lexer client for `Keywords`.
pub mod keywords_lexer {
    include!(concat!(env!("OUT_DIR"), "/keywordslexer_client.rs"));
}

/// Generated typed parser client for `Keywords`.
pub mod keywords_parser {
    include!(concat!(env!("OUT_DIR"), "/keywordsparser_client.rs"));
}

/// Generated typed lexer client for `LabelKinds`.
pub mod labelkinds_lexer {
    include!(concat!(env!("OUT_DIR"), "/labelkindslexer_client.rs"));
}

/// Generated typed parser client for `LabelKinds`.
pub mod labelkinds_parser {
    include!(concat!(env!("OUT_DIR"), "/labelkindsparser_client.rs"));
}

/// Generated typed lexer client for `Labels`.
pub mod labels_lexer {
    include!(concat!(env!("OUT_DIR"), "/labelslexer_client.rs"));
}

/// Generated typed parser client for `Labels`.
pub mod labels_parser {
    include!(concat!(env!("OUT_DIR"), "/labelsparser_client.rs"));
}
