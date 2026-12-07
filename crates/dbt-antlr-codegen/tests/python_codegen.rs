#![cfg(feature = "generator")]
// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Bo Lin
//! Tests for `--python` / `--python-out` (`Config::python`,
//! `Config::python_out_dir`): the typed `<name>_parser.py` module for the
//! `dbt_antlr` Python package and its implied `<parser>_ffi.rs` descriptor.

mod common;

use std::path::{Path, PathBuf};

use common::grammars_dir;
use dbt_antlr_codegen::emission::{EmitError, EmitOptions, EmittedOutput, emit_files_with_options};
use dbt_antlr_codegen::{Config, OptimizationOptions};

fn emit(grammar: &Path, gen_ffi: bool, gen_python: bool) -> Result<EmittedOutput, EmitError> {
    let library = grammar
        .parent()
        .map(Path::to_path_buf)
        .into_iter()
        .collect::<Vec<_>>();
    emit_files_with_options(
        grammar,
        &library,
        EmitOptions::new().ffi(gen_ffi).python(gen_python),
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

/// The body of an emitted module after its version-stamped header line, so
/// that snapshots stay stable across releases.
fn unstamped<'c>(content: &'c str, grammar_file_name: &str) -> &'c str {
    let header = format!(
        "# Generated from {grammar_file_name} by dbt-antlr {}.{}\n",
        env!("CARGO_PKG_VERSION_MAJOR"),
        env!("CARGO_PKG_VERSION_MINOR")
    );
    content
        .strip_prefix(&header)
        .unwrap_or_else(|| panic!("emitted module starts with {header:?}"))
}

/// A scratch directory with `grammar` written to `file_name`.
struct ScratchGrammar {
    dir: PathBuf,
    path: PathBuf,
}

impl ScratchGrammar {
    fn new(test: &str, file_name: &str, grammar: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("dbt-python-codegen-{test}-{}", std::process::id()));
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
fn csv_python_typed_trees() {
    let output = emit(&grammars_dir().join("CSV.g4"), false, true).expect("emission succeeds");
    assert_eq!(output.python_files.len(), 1);
    insta::assert_snapshot!(
        "csv_python",
        unstamped(file(&output.python_files, "csv_parser.py"), "CSV.g4")
    );
}

#[test]
fn labels_python_typed_trees() {
    let output = emit(&grammars_dir().join("Labels.g4"), false, true).expect("emission succeeds");
    assert_eq!(output.python_files.len(), 1);
    assert!(
        output
            .files
            .iter()
            .any(|file| file.name == "labelsparser_ffi.rs"),
        "--python implies --ffi"
    );
    insta::assert_snapshot!(
        "labels_python",
        unstamped(file(&output.python_files, "labels_parser.py"), "Labels.g4")
    );
}

#[test]
fn split_grammar_python_uses_the_token_vocab_lexer() {
    let grammar =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/split-grammar/SplitParser.g4");
    let output = emit(&grammar, false, true).expect("emission succeeds");
    insta::assert_snapshot!(
        "split_python",
        unstamped(
            file(&output.python_files, "split_parser.py"),
            "SplitParser.g4"
        )
    );
}

#[test]
fn python_keywords_reserved_members_and_rules_with_arguments() {
    let scratch = ScratchGrammar::new(
        "keywords",
        "Keywords.g4",
        "grammar Keywords;\n\
         from : class type kind lex EOF ; \n\
         class : True | type ; \n\
         type : with[1] ; \n\
         kind : ID+ ; \n\
         with[int depth] : ID ; \n\
         lex : ID ; \n\
         True : 'true' ; \n\
         ID : [a-z]+ ; \n\
         WS : ' ' -> skip ; \n",
    );
    let output = emit(&scratch.path, false, true).expect("emission succeeds");
    insta::assert_snapshot!(
        "keywords_python",
        unstamped(
            file(&output.python_files, "keywords_parser.py"),
            "Keywords.g4"
        )
    );
}

#[test]
fn ffi_and_python_together_emit_ffi_descriptor_once() {
    let output = emit(&grammars_dir().join("CSV.g4"), true, true).expect("emission succeeds");
    let ffi_count = output
        .files
        .iter()
        .filter(|file| file.name == "csvparser_ffi.rs")
        .count();
    assert_eq!(ffi_count, 1);
    assert_eq!(output.python_files.len(), 1);
}

#[test]
fn duplicate_python_names_are_unsupported() {
    let scratch = ScratchGrammar::new(
        "duplicates",
        "Twice.g4",
        "grammar Twice;\nfrom : from_ ;\nfrom_ : ID ;\nID : [a-z]+ ;\n",
    );
    let error = emit(&scratch.path, false, true).expect_err("emission fails");
    assert!(
        matches!(
            &error,
            EmitError::Unsupported(message)
                if message == "the Python module of TwiceParser defines from_ twice"
        ),
        "{error:?}"
    );
}

#[test]
fn parser_grammar_without_token_vocab_is_rejected() {
    let scratch = ScratchGrammar::new(
        "no-vocab",
        "Bare.g4",
        "parser grammar Bare;\ntokens { A }\nroot : A ;\n",
    );
    let error = emit(&scratch.path, false, true).expect_err("emission fails");
    assert!(
        matches!(&error, EmitError::Unsupported(message) if message.contains("tokenVocab")),
        "{error:?}"
    );
}

#[test]
fn config_writes_python_modules_into_the_python_out_dir() {
    let scratch = ScratchGrammar::new("config", "unused.txt", "");
    let out_dir = scratch.dir.join("rust");
    let python_dir = scratch.dir.join("python");
    let written = Config::new(grammars_dir().join("CSV.g4"))
        .out_dir(&out_dir)
        .python_out_dir(&python_dir)
        .cargo_directives(false)
        .generate()
        .expect("generation succeeds");
    assert!(written.contains(&out_dir.join("csvparser_ffi.rs")));
    assert!(written.contains(&python_dir.join("csv_parser.py")));
    assert!(!out_dir.join("csv_parser.py").exists());
}
