#![cfg(feature = "generator")]
// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Bo Lin
//! Tests for `--ffi-client`, `--ffi-client-out`, and `--ffi-client-only`
//! (`Config::ffi_client`, `Config::ffi_client_out_dir`, `Config::ffi_client_only`).

mod common;

use std::path::{Path, PathBuf};

use common::grammars_dir;
use dbt_antlr_codegen::emission::{EmitError, EmitOptions, EmittedOutput, emit_files_with_options};
use dbt_antlr_codegen::{Config, OptimizationOptions};

fn ffi_bundle_grammars_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/ffi-bundle/grammars")
}

fn emit(
    grammar: &Path,
    ffi_client: bool,
    ffi_client_only: bool,
) -> Result<EmittedOutput, EmitError> {
    let library = grammar
        .parent()
        .map(Path::to_path_buf)
        .into_iter()
        .collect::<Vec<_>>();
    emit_files_with_options(
        grammar,
        &library,
        EmitOptions::new()
            .ffi_client(ffi_client)
            .ffi_client_only(ffi_client_only),
        &OptimizationOptions::default(),
    )
}

fn file<'o>(files: &'o [dbt_antlr_codegen::emission::EmittedFile], name: &str) -> &'o str {
    &files
        .iter()
        .find(|file| file.name == name)
        .unwrap_or_else(|| panic!("{name} was emitted"))
        .content
}

fn unstamped<'c>(content: &'c str, grammar_file_name: &str) -> &'c str {
    let header = format!(
        "// Generated from {grammar_file_name} by dbt-antlr {}.{}\n",
        env!("CARGO_PKG_VERSION_MAJOR"),
        env!("CARGO_PKG_VERSION_MINOR")
    );
    content
        .strip_prefix(&header)
        .unwrap_or_else(|| panic!("emitted module starts with {header:?}"))
}

fn client_file_names(output: &EmittedOutput) -> Vec<&str> {
    output
        .ffi_client_files
        .iter()
        .map(|file| file.name.as_str())
        .collect()
}

struct ScratchGrammar {
    dir: PathBuf,
    path: PathBuf,
}

impl ScratchGrammar {
    fn new(test: &str, file_name: &str, grammar: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "dbt-rust-client-codegen-{test}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch dir");
        let path = dir.join(file_name);
        std::fs::write(&path, grammar).expect("grammar written");
        Self { dir, path }
    }
}

impl Drop for ScratchGrammar {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn csv_rust_client_parser_and_lexer() {
    let output = emit(&grammars_dir().join("CSV.g4"), true, false).expect("emission succeeds");
    assert_eq!(
        client_file_names(&output),
        ["csvlexer_client.rs", "csvparser_client.rs"]
    );
    assert!(
        output
            .files
            .iter()
            .any(|file| file.name == "csvparser_ffi.rs"),
        "--ffi-client implies --ffi"
    );
    insta::assert_snapshot!(
        "csv_parser_client",
        unstamped(
            file(&output.ffi_client_files, "csvparser_client.rs"),
            "CSV.g4"
        )
    );
    insta::assert_snapshot!(
        "csv_lexer_client",
        unstamped(
            file(&output.ffi_client_files, "csvlexer_client.rs"),
            "CSV.g4"
        )
    );
}

#[test]
fn labels_rust_client_enum_and_error_fallback() {
    let output = emit(&grammars_dir().join("Labels.g4"), true, false).expect("emission succeeds");
    assert_eq!(
        client_file_names(&output),
        ["labelslexer_client.rs", "labelsparser_client.rs"]
    );
    assert!(
        output
            .files
            .iter()
            .any(|file| file.name == "labelsparser_ffi.rs")
    );
    insta::assert_snapshot!(
        "labels_parser_client",
        unstamped(
            file(&output.ffi_client_files, "labelsparser_client.rs"),
            "Labels.g4"
        )
    );
}

#[test]
fn keywords_split_grammar_rust_client() {
    let dir = ffi_bundle_grammars_dir();
    let lexer = emit(&dir.join("KeywordsLexer.g4"), true, false).expect("lexer emission succeeds");
    assert_eq!(client_file_names(&lexer), ["keywordslexer_client.rs"]);
    assert!(
        lexer
            .files
            .iter()
            .all(|file| !file.name.ends_with("_ffi.rs"))
    );
    insta::assert_snapshot!(
        "keywords_lexer_client",
        unstamped(
            file(&lexer.ffi_client_files, "keywordslexer_client.rs"),
            "KeywordsLexer.g4"
        )
    );

    let parser =
        emit(&dir.join("KeywordsParser.g4"), true, false).expect("parser emission succeeds");
    assert_eq!(client_file_names(&parser), ["keywordsparser_client.rs"]);
    assert!(
        parser
            .files
            .iter()
            .any(|file| file.name == "keywordsparser_ffi.rs")
    );
    insta::assert_snapshot!(
        "keywords_parser_client",
        unstamped(
            file(&parser.ffi_client_files, "keywordsparser_client.rs"),
            "KeywordsParser.g4"
        )
    );
}

#[test]
fn labelkinds_rust_client_all_label_kinds_and_keyword_escape() {
    let grammar = ffi_bundle_grammars_dir().join("LabelKinds.g4");
    let output = emit(&grammar, true, false).expect("emission succeeds");
    assert_eq!(
        client_file_names(&output),
        ["labelkindslexer_client.rs", "labelkindsparser_client.rs"]
    );
    insta::assert_snapshot!(
        "labelkinds_parser_client",
        unstamped(
            file(&output.ffi_client_files, "labelkindsparser_client.rs"),
            "LabelKinds.g4"
        )
    );
}

#[test]
fn ffi_client_only_skips_recognizers_and_ffi_descriptors() {
    let output = emit(&grammars_dir().join("CSV.g4"), false, true).expect("emission succeeds");
    assert!(output.files.is_empty());
    assert!(output.python_files.is_empty());
    assert_eq!(
        client_file_names(&output),
        ["csvlexer_client.rs", "csvparser_client.rs"]
    );

    let scratch = ScratchGrammar::new(
        "bare-client-only",
        "Bare.g4",
        "parser grammar Bare;\ntokens { A }\nroot : A ;\n",
    );
    let bare = emit(&scratch.path, false, true).expect("client-only does not need _ffi.rs");
    assert!(bare.files.is_empty());
    assert_eq!(client_file_names(&bare), ["bareparser_client.rs"]);
}

#[test]
fn colliding_rust_client_identifiers_are_rejected() {
    let label_clash = ScratchGrammar::new(
        "label-clash",
        "Clash.g4",
        "grammar Clash;\nroot : parent=ID parent_ ;\nparent_ : ID ;\nID : [a-z]+ ;\n",
    );
    let error = emit(&label_clash.path, false, true).expect_err("label/getter clash fails");
    assert!(
        matches!(
            &error,
            EmitError::Unsupported(message)
                if message == "context RootContext in the Rust FFI client of ClashParser defines parent_ twice"
        ),
        "{error:?}"
    );

    let alt_error_clash = ScratchGrammar::new(
        "alt-error-clash",
        "AltError.g4",
        "grammar AltError;\ne : ID # error | INT # num ;\nID : [a-z]+ ;\nINT : [0-9]+ ;\n",
    );
    let error = emit(&alt_error_clash.path, false, true).expect_err("# error variant clash fails");
    assert!(
        matches!(
            &error,
            EmitError::Unsupported(message)
                if message.contains("enum EContext variants") && message.contains("Error")
        ),
        "{error:?}"
    );

    let method_clash = ScratchGrammar::new(
        "method-clash",
        "MethodClash.g4",
        "grammar MethodClash;\nmatch : match_ ;\nmatch_ : ID ;\nID : [a-z]+ ;\n",
    );
    let error = emit(&method_clash.path, false, true).expect_err("client method clash fails");
    assert!(
        matches!(
            &error,
            EmitError::Unsupported(message)
                if message.contains("client methods") && message.contains("match_")
        ),
        "{error:?}"
    );

    let lexer_clash = ScratchGrammar::new(
        "lexer-clash",
        "LexerClash.g4",
        "lexer grammar LexerClash;\nA : 'a' -> pushMode(type) ;\nmode type;\nB : 'b' -> pushMode(type_) ;\nmode type_;\nC : 'c' ;\n",
    );
    let error = emit(&lexer_clash.path, false, true).expect_err("lexer constant clash fails");
    assert!(
        matches!(
            &error,
            EmitError::Unsupported(message)
                if message.contains("module constants") && message.contains("type_")
        ),
        "{error:?}"
    );
}

#[test]
fn config_writes_ffi_client_out_dir_and_client_only() {
    let scratch = ScratchGrammar::new("config", "unused.txt", "");
    let out_dir = scratch.dir.join("rust");
    let client_dir = scratch.dir.join("client");
    let written = Config::new(grammars_dir().join("CSV.g4"))
        .out_dir(&out_dir)
        .ffi_client_out_dir(&client_dir)
        .cargo_directives(false)
        .generate()
        .expect("generation succeeds");
    assert!(written.contains(&out_dir.join("csvparser_ffi.rs")));
    assert!(written.contains(&client_dir.join("csvparser_client.rs")));
    assert!(written.contains(&client_dir.join("csvlexer_client.rs")));
    assert!(!out_dir.join("csvparser_client.rs").exists());

    let only_dir = scratch.dir.join("only");
    let only_written = Config::new(grammars_dir().join("CSV.g4"))
        .out_dir(&only_dir)
        .ffi_client_only(true)
        .cargo_directives(false)
        .generate()
        .expect("client-only generation succeeds");
    assert_eq!(only_written.len(), 2);
    assert!(only_written.contains(&only_dir.join("csvlexer_client.rs")));
    assert!(only_written.contains(&only_dir.join("csvparser_client.rs")));
    assert!(!only_dir.join("csvparser.rs").exists());
    assert!(!only_dir.join("csvparser_ffi.rs").exists());
}

#[test]
fn expected_and_typed_rules_and_trait_member_escapes_avoid_collisions() {
    let scratch = ScratchGrammar::new(
        "expected-typed-rules",
        "Tricky.g4",
        "grammar Tricky;\n\
         expected : typed clone=ID into=ID try_from=ID ;\n\
         typed : ExpectedRule ;\n\
         ExpectedRule : 'x' ;\n\
         ID : [a-z]+ ;\n\
         WS : ' ' -> skip ;\n",
    );
    let output = emit(&scratch.path, false, true).expect("emission succeeds");
    let parser = file(&output.ffi_client_files, "trickyparser_client.rs");
    assert!(parser.contains("ExpectedRule as __ExpectedRule"));
    assert!(parser.contains("TypedRule as __TypedRule"));
    assert!(parser.contains("pub enum ExpectedRule {}"));
    assert!(parser.contains("pub enum TypedRule {}"));
    assert!(parser.contains("impl __TypedRule for ExpectedRule"));
    assert!(parser.contains("impl __TypedRule for TypedRule"));
    assert!(parser.contains("pub const ExpectedRule: i32 = 1;"));
    assert!(parser.contains("pub fn clone_(&self)"));
    assert!(parser.contains("pub fn into_(&self)"));
    assert!(parser.contains("pub fn try_from_(&self)"));
    assert!(!parser.contains("    }}"));
}
