//! Host-only test crate for `dbt_antlr_runtime::ffi::client` over `dlopen`.
//!
//! This crate has no Cargo dependency on any grammar bundle crate. Its
//! `build.rs` generates only thin typed client views with
//! `Config::ffi_client_only(true)`.

pub mod csv_lexer {
    include!(concat!(env!("OUT_DIR"), "/csvlexer_client.rs"));
}

pub mod csv_parser {
    include!(concat!(env!("OUT_DIR"), "/csvparser_client.rs"));
}

pub mod keywords_lexer {
    include!(concat!(env!("OUT_DIR"), "/keywordslexer_client.rs"));
}

pub mod keywords_parser {
    include!(concat!(env!("OUT_DIR"), "/keywordsparser_client.rs"));
}

pub mod labelkinds_lexer {
    include!(concat!(env!("OUT_DIR"), "/labelkindslexer_client.rs"));
}

pub mod labelkinds_parser {
    include!(concat!(env!("OUT_DIR"), "/labelkindsparser_client.rs"));
}

pub mod labels_lexer {
    include!(concat!(env!("OUT_DIR"), "/labelslexer_client.rs"));
}

pub mod labels_parser {
    include!(concat!(env!("OUT_DIR"), "/labelsparser_client.rs"));
}
