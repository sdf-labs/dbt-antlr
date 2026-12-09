#![cfg(feature = "generator")]
// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Bo Lin
//! Tests for `--ffi` (`Config::ffi`): the `<parser>_ffi.rs` grammar
//! description for `dbt_antlr_runtime::ffi` bundles.

mod common;

use std::path::{Path, PathBuf};

use common::grammars_dir;
use dbt_antlr_codegen::emission::{EmitError, EmitOptions, EmittedOutput, emit_files_with_options};
use dbt_antlr_codegen::{Config, OptimizationOptions};

fn emit(grammar: &Path, gen_ffi: bool) -> Result<EmittedOutput, EmitError> {
    let library = grammar
        .parent()
        .map(Path::to_path_buf)
        .into_iter()
        .collect::<Vec<_>>();
    emit_files_with_options(
        grammar,
        &library,
        EmitOptions::new().ffi(gen_ffi),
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

/// The body of an emitted file after its version-stamped header line, so
/// that snapshots stay stable across releases.
fn unstamped<'c>(content: &'c str, grammar_file_name: &str) -> &'c str {
    let header = format!(
        "// Generated from {grammar_file_name} by dbt-antlr {}.{}\n",
        env!("CARGO_PKG_VERSION_MAJOR"),
        env!("CARGO_PKG_VERSION_MINOR")
    );
    content
        .strip_prefix(&header)
        .unwrap_or_else(|| panic!("emitted file starts with {header:?}"))
}

/// A scratch directory with `grammar` written to `file_name`.
struct ScratchGrammar {
    dir: PathBuf,
    path: PathBuf,
}

impl ScratchGrammar {
    fn new(test: &str, file_name: &str, grammar: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("dbt-ffi-codegen-{test}-{}", std::process::id()));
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
fn labels_ffi_descriptor() {
    let output = emit(&grammars_dir().join("Labels.g4"), true).expect("emission succeeds");
    insta::assert_snapshot!(
        "labels_ffi",
        unstamped(file(&output.files, "labelsparser_ffi.rs"), "Labels.g4")
    );
}

#[test]
fn split_grammar_ffi_uses_the_token_vocab_lexer() {
    let grammar =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/split-grammar/SplitParser.g4");
    let output = emit(&grammar, true).expect("emission succeeds");
    insta::assert_snapshot!(
        "split_ffi",
        unstamped(file(&output.files, "splitparser_ffi.rs"), "SplitParser.g4")
    );
}

#[test]
fn rust_keywords_and_rules_with_arguments() {
    let scratch = ScratchGrammar::new(
        "keywords",
        "Keywords.g4",
        "grammar Keywords;\n\
         match : fn type EOF ;\n\
         fn : True | type ;\n\
         type : with[1] ;\n\
         with[int depth] : ID ;\n\
         True : 'true' ;\n\
         ID : [a-z]+ ;\n\
         WS : ' ' -> skip ;\n",
    );
    let output = emit(&scratch.path, true).expect("emission succeeds");
    insta::assert_snapshot!(
        "keywords_ffi",
        unstamped(file(&output.files, "keywordsparser_ffi.rs"), "Keywords.g4")
    );
}

/// The `(constructor, name)` pairs of the `AntlrLabelInfo` entries of an
/// emitted grammar description, in table order.
fn label_entries(ffi: &str) -> Vec<(String, String)> {
    let mut lines = ffi.lines();
    let mut entries = Vec::new();
    while let Some(line) = lines.next() {
        if let Some(rest) = line.trim().strip_prefix("AntlrLabelInfo::") {
            let constructor = rest.trim_end_matches('(').to_owned();
            let name = lines.next().expect("the label name").trim();
            let name = name.trim_end_matches(',').trim_matches('"').to_owned();
            entries.push((constructor, name));
        }
    }
    entries
}

#[test]
fn label_tables_leave_out_the_fields_that_are_not_labels() {
    // Context fields that are not labels: `e` (the last value of `xs` and
    // `$e.text`), `ID` (the last value of `ids`), `s<type>` (the last value of
    // `ops`), `_tset<index>` (the last value of `sets`), and `_wild<state>`
    // (the last value of `anys`).
    let scratch = ScratchGrammar::new(
        "implicit-fields",
        "Implicit.g4",
        "grammar Implicit;\n\
         s : xs+=e ids+=ID ops+='+' sets+=('-' | '*') anys+=. last=e EOF\n\
           | e { let _ = $e.text; }\n\
           ;\n\
         e : INT ;\n\
         INT : [0-9]+ ;\n\
         ID : [a-z]+ ;\n\
         WS : ' ' -> skip ;\n",
    );
    let output = emit(&scratch.path, true).expect("emission succeeds");
    let parser = file(&output.files, "implicitparser.rs");
    for field in ["pub e:", "pub ID:", "pub s1:", "pub _tset", "pub _wild"] {
        assert!(parser.contains(field), "the parser has the field {field}");
    }
    let entries = label_entries(file(&output.files, "implicitparser_ffi.rs"));
    let entries: Vec<(&str, &str)> = entries
        .iter()
        .map(|(constructor, name)| (constructor.as_str(), name.as_str()))
        .collect();
    assert_eq!(
        entries,
        [
            ("rule_list", "xs"),
            ("token_list", "ids"),
            ("token_list", "ops"),
            ("token_list", "sets"),
            ("token_list", "anys"),
            ("rule", "last"),
        ]
    );
}

#[test]
fn ffi_is_off_by_default() {
    let output = emit(&grammars_dir().join("Labels.g4"), false).expect("emission succeeds");
    assert!(
        output
            .files
            .iter()
            .all(|file| !file.name.ends_with("_ffi.rs"))
    );
}

#[test]
fn parser_grammar_without_token_vocab_has_no_ffi_descriptor() {
    let scratch = ScratchGrammar::new(
        "no-vocab",
        "Bare.g4",
        "parser grammar Bare;\ntokens { A }\nroot : A ;\n",
    );
    let error = emit(&scratch.path, true).expect_err("emission fails");
    assert!(
        matches!(&error, EmitError::Unsupported(message) if message.contains("tokenVocab")),
        "{error:?}"
    );
}

#[test]
fn config_ffi_writes_ffi_descriptor_into_out_dir() {
    let scratch = ScratchGrammar::new("config", "unused.txt", "");
    let out_dir = scratch.dir.join("rust");
    let written = Config::new(grammars_dir().join("CSV.g4"))
        .out_dir(&out_dir)
        .ffi(true)
        .cargo_directives(false)
        .generate()
        .expect("generation succeeds");
    assert!(written.contains(&out_dir.join("csvparser_ffi.rs")));
}
