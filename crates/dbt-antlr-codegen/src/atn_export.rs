// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Bo Lin
//! Compiled ATN data export, available with the `atn-export` feature.
//!
//! This module gives access to the compiled compact ATN byte streams of a
//! grammar without Rust source generation.

use std::path::{Path, PathBuf};

use crate::error::Error;
use crate::grammar::atn::encode_compact_atn;
use crate::grammar::compiler;
use crate::grammar::loader::LoadOptions;

/// Compact ATN byte streams of one compiled grammar unit.
///
/// A lexer grammar unit fills [`Self::lexer_atn_bytes`]. A parser grammar
/// unit fills [`Self::parser_atn_bytes`]. A combined grammar compiles to
/// one lexer unit and one parser unit, so it returns two entries.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrammarAtnData {
    /// Grammar unit name, for example `CSV` or `XMLLexer`.
    pub name: String,
    /// Compact parser ATN byte stream, when this unit has a parser.
    ///
    /// Read these bytes with
    /// `dbt_antlr_runtime::atn::atn_compact_deserializer::CompactATNDeserializer`.
    pub parser_atn_bytes: Option<Vec<u8>>,
    /// Compact lexer ATN byte stream, when this unit has a lexer.
    ///
    /// Read these bytes with
    /// `dbt_antlr_runtime::atn::atn_compact_deserializer::CompactATNDeserializer`.
    pub lexer_atn_bytes: Option<Vec<u8>>,
}

/// Compiles the grammars that `grammar_path` roots and returns the ATN data
/// of every compiled unit.
///
/// `library_directories` supplies the search paths for imported grammars and
/// token vocabularies. The compile pipeline runs with its default options and
/// its default validation. The result contains one entry per compiled unit,
/// including imported units. The order is stable for identical inputs.
///
/// # Errors
///
/// Returns [`ErrorKind::Compilation`](crate::ErrorKind::Compilation) when the
/// grammar fails to compile.
pub fn compile_atn_data(
    grammar_path: &Path,
    library_directories: &[PathBuf],
) -> Result<Vec<GrammarAtnData>, Error> {
    let roots = vec![grammar_path.to_path_buf()];
    let compilation = compiler::compile(LoadOptions {
        roots: roots.clone(),
        library_directories: library_directories.to_vec(),
    })
    .map_err(|error| crate::compile_error::compilation_error(&error, &roots))?;
    let mut units = Vec::with_capacity(compilation.parsers.len() + compilation.lexers.len());
    units.extend(compilation.parsers.values().map(|parser| GrammarAtnData {
        name: parser.semantic.unit.name.clone(),
        parser_atn_bytes: Some(encode_compact_atn(parser.atn)),
        lexer_atn_bytes: None,
    }));
    units.extend(compilation.lexers.values().map(|lexer| GrammarAtnData {
        name: lexer.semantic.unit.name.clone(),
        parser_atn_bytes: None,
        lexer_atn_bytes: Some(encode_compact_atn(lexer.atn)),
    }));
    Ok(units)
}

#[cfg(test)]
mod tests {
    use dbt_antlr_runtime::atn::atn_compact_deserializer::CompactATNDeserializer;

    use super::*;

    #[test]
    fn parser_grammar_exports_compact_bytes() {
        let units = compile_atn_data(&fixture("parser-basic").join("ParserBasic.g4"), &[])
            .expect("parser fixture should compile");
        let [unit] = units.as_slice() else {
            panic!("parser-only fixture should produce one unit");
        };
        assert_eq!(unit.name, "ParserBasic");
        assert!(unit.lexer_atn_bytes.is_none());
        let bytes = unit
            .parser_atn_bytes
            .as_ref()
            .expect("parser unit has compact ATN bytes");
        assert!(bytes.len() > 4);
        assert_eq!(&bytes[0..3], b"ATN");
        assert_eq!(bytes[3], 1);
        assert_eq!(bytes[4], 1, "parser grammar type");
        CompactATNDeserializer::new()
            .deserialize(bytes)
            .expect("compact parser bytes should deserialize");
    }

    #[test]
    fn combined_grammar_exports_parser_and_lexer_bytes() {
        let units = compile_atn_data(&fixture("vscode-sentences").join("sentences.g4"), &[])
            .expect("combined fixture should compile");
        let parser = units
            .iter()
            .find(|unit| unit.parser_atn_bytes.is_some())
            .expect("combined grammar yields a parser unit");
        let lexer = units
            .iter()
            .find(|unit| unit.lexer_atn_bytes.is_some())
            .expect("combined grammar yields a lexer unit");
        assert_eq!(parser.name, "sentencesParser");
        assert_eq!(lexer.name, "sentencesLexer");

        let parser_bytes = parser
            .parser_atn_bytes
            .as_ref()
            .expect("parser unit has compact ATN bytes");
        assert_eq!(&parser_bytes[0..3], b"ATN");
        assert_eq!(parser_bytes[4], 1, "parser grammar type");
        CompactATNDeserializer::new()
            .deserialize(parser_bytes)
            .expect("compact parser bytes should deserialize");

        let lexer_bytes = lexer
            .lexer_atn_bytes
            .as_ref()
            .expect("lexer unit has compact ATN bytes");
        assert_eq!(&lexer_bytes[0..3], b"ATN");
        assert_eq!(lexer_bytes[4], 0, "lexer grammar type");
        CompactATNDeserializer::new()
            .deserialize(lexer_bytes)
            .expect("compact lexer bytes should deserialize");
    }

    fn fixture(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/codegen-direct/fixtures")
            .join(name)
    }
}
