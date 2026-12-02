#![cfg(feature = "generator")]
// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Bo Lin
//! Integration tests for `--static-lexer-dfa` (lexer scope): CLI plumbing, the
//! table statics of the flag-on output, ATN elision for a fully static
//! lexer, and the escape-reason warnings of the diagnostic channel. The tests
//! of `--static-parser-dfa` and `--static-dfa-only` follow the lexer tests.
//!
//! Byte-identity of the flag-off output is covered by the golden sweep
//! (`dbt_emit_sweep.rs`) and is not repeated here.

mod common;

use common::grammars_dir;
use dbt_antlr_codegen::cli;
use dbt_antlr_codegen::emission::{EmittedOutput, emit_files_with_options};
use dbt_antlr_codegen::{OptimizationOptions, Severity};

fn emit(grammar_file: &str, static_lexer_dfa: bool) -> EmittedOutput {
    let grammar = grammars_dir().join(grammar_file);
    let mut optimization = OptimizationOptions::new();
    optimization.static_lexer_dfa(static_lexer_dfa);
    emit_files_with_options(
        &grammar,
        &[grammars_dir()],
        true,
        false,
        false,
        &optimization,
    )
    .expect("emission succeeds")
}
fn lexer_content<'o>(output: &'o EmittedOutput, name: &str) -> &'o str {
    &output
        .files
        .iter()
        .find(|file| file.name == name)
        .unwrap_or_else(|| panic!("{name} emitted"))
        .content
}

#[test]
fn cli_accepts_the_static_lexer_dfa_flag() {
    let grammar = grammars_dir().join("lexer/Spike.g4");
    let out_dir =
        std::env::temp_dir().join(format!("dbt-static-lexer-dfa-cli-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out_dir);

    let args = vec![
        "-o".to_owned(),
        out_dir.to_string_lossy().into_owned(),
        "--static-lexer-dfa".to_owned(),
        grammar.to_string_lossy().into_owned(),
    ];
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    cli::run(&args, &mut stdout, &mut stderr).expect("CLI run succeeds");

    let written = std::fs::read_to_string(out_dir.join("spike.rs")).expect("lexer written");
    assert!(
        written.contains("_STATIC_LEXER_TABLE_WORDS"),
        "the flag puts the table statics into the emitted lexer"
    );
    let manifest =
        std::fs::read_to_string(out_dir.join("spike.optimizations.txt")).expect("manifest written");
    assert!(
        manifest.contains("\"name\": \"static-lexer-dfa\""),
        "the flag writes the static-lexer-dfa entry into spike.optimizations.txt"
    );

    let warnings = String::from_utf8(stderr).expect("stderr is utf-8");
    assert!(
        warnings.contains("warning[G4S188]"),
        "the escape warning reaches the CLI diagnostic channel: {warnings}"
    );

    std::fs::remove_dir_all(&out_dir).expect("output dir removed");
}

#[test]
fn cli_report_only_runs_static_lexer_dfa_without_writing_files() {
    let grammar = grammars_dir().join("lexer/Spike.g4");
    for flag in ["-n", "--dry-run", "--report-only"] {
        let out_dir = std::env::temp_dir().join(format!(
            "dbt-static-lexer-dfa-dry-run-{}-{}",
            flag.trim_start_matches('-'),
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&out_dir);

        let args = vec![
            "-o".to_owned(),
            out_dir.to_string_lossy().into_owned(),
            flag.to_owned(),
            "--static-lexer-dfa".to_owned(),
            grammar.to_string_lossy().into_owned(),
        ];
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        cli::run(&args, &mut stdout, &mut stderr).expect("CLI dry-run succeeds");

        assert!(stdout.is_empty(), "{flag} prints no written files");
        assert!(!out_dir.exists(), "{flag} writes no output files");
        let warnings = String::from_utf8(stderr).expect("stderr is utf-8");
        assert!(
            warnings.contains("Spike.g4:4:16:"),
            "{flag} prints the span-annotated static lexer DFA warning: {warnings}"
        );
    }
}

#[test]
fn quiet_prints_only_the_errors() {
    let grammar = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/explain/Predicated.g4")
        .to_string_lossy()
        .into_owned();
    let out_dir = std::env::temp_dir().join(format!("dbt-quiet-{}", std::process::id()));
    let out = out_dir.to_string_lossy().into_owned();
    let stderr_of = |flags: &[&str]| {
        let args = [flags, &["--static-dfa-only", "-o", &out, &grammar]]
            .concat()
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>();
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let error = cli::run(&args, &mut stdout, &mut stderr)
            .expect_err("--static-dfa-only rejects the predicated decision");
        assert!(
            format!("{error:?}").contains("failed with 1 error(s)"),
            "{error:?}"
        );
        String::from_utf8(stderr).expect("stderr is utf-8")
    };

    // Without --report-only, the error stops the compilation; with it, the
    // run completes and reports the error.
    for mode in [None, Some("--report-only")] {
        let loud = stderr_of(&mode.into_iter().collect::<Vec<_>>());
        assert_eq!(loud.matches("error[G4S190]").count(), 1, "{mode:?}: {loud}");
        assert_eq!(
            loud.matches("warning[G4S192]").count(),
            1,
            "{mode:?}: {loud}"
        );
        assert!(
            loud.ends_with("summary: Predicated.g4: 1 error (1 G4S190), 1 warning (1 G4S192)\n"),
            "{mode:?}: {loud}"
        );
        for flag in ["-q", "--quiet"] {
            let quiet = stderr_of(&[Some(flag), mode].into_iter().flatten().collect::<Vec<_>>());
            assert_eq!(
                quiet.matches("error[G4S190]").count(),
                1,
                "{mode:?} {flag}: {quiet}"
            );
            assert!(!quiet.contains("warning["), "{mode:?} {flag}: {quiet}");
            assert!(
                quiet.ends_with(
                    "summary: Predicated.g4: 1 error (1 G4S190), 1 warning (1 G4S192); \
                     --quiet hid the warning\n"
                ),
                "{mode:?} {flag}: {quiet}"
            );
        }
    }
    let _ = std::fs::remove_dir_all(&out_dir);
}

#[test]
fn help_text_lists_the_static_lexer_dfa_flag() {
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    cli::run(&["--help".to_owned()], &mut stdout, &mut stderr).expect("--help prints the usage");
    let usage = String::from_utf8(stdout).expect("usage is UTF-8");
    for flag in [
        "--static-lexer-dfa",
        "--static-parser-dfa",
        "--static-dfa-only",
        "--dump-dfas",
        "--profile-decisions",
        "-q, --quiet",
    ] {
        assert!(usage.contains(flag), "usage lists {flag}: {usage}");
    }
}

#[test]
fn xml_lexer_flag_on_keeps_the_atn_next_to_the_tables() {
    // XMLLexer has escape edges (a predicate in COMMENT, a position-dependent
    // action in CLOSE), so the ATN stays for the lazy-simulator hand-off.
    let output = emit("XMLLexer.g4", true);
    let content = lexer_content(&output, "xmllexer.rs");
    assert!(content.contains("_STATIC_LEXER_TABLE_WORDS"));
    assert!(content.contains("new_with_static_lexer_tables"));
    assert!(content.contains("_serializedATN"));
}

#[test]
fn csv_lexer_flag_on_is_fully_static() {
    // CSV has no predicates, position-dependent actions, or recursion: the
    // tables cover every edge and the ATN is elided entirely.
    let output = emit("CSV.g4", true);
    let content = lexer_content(&output, "csvlexer.rs");
    assert!(content.contains("_STATIC_LEXER_TABLE_WORDS"));
    assert!(content.contains("new_static_lexer"));
    assert!(!content.contains("_serializedATN"));
}

#[test]
fn spike_lexer_flag_on_keeps_the_atn_next_to_the_tables() {
    // The escape-edge witness: recursion and a predicate escape, so the
    // tables come with the retained ATN.
    let output = emit("lexer/Spike.g4", true);
    let content = lexer_content(&output, "spike.rs");
    assert!(content.contains("_STATIC_LEXER_TABLE_WORDS"));
    assert!(content.contains("new_with_static_lexer_tables"));
    assert!(content.contains("_serializedATN"));
}

#[test]
fn flag_off_emits_no_tables() {
    for (grammar, name) in [
        ("CSV.g4", "csvlexer.rs"),
        ("XMLLexer.g4", "xmllexer.rs"),
        ("lexer/Spike.g4", "spike.rs"),
    ] {
        let output = emit(grammar, false);
        let content = lexer_content(&output, name);
        assert!(
            !content.contains("_STATIC_LEXER_TABLE"),
            "{name} without the flag has no table statics"
        );
    }
}

#[test]
fn word_streams_are_static_arrays() {
    // The words must stay constant data: a `LazyLock<Vec<_>>` + `vec![...]`
    // lowers to one store per word in a single basic block, which makes LLVM's
    // SLP vectorizer take superlinear time in release builds (about 30 minutes
    // for the Trino parser), and it copies the words onto the heap on first
    // use.
    let plain = emit("CSV.g4", false);
    let static_lexer = emit("CSV.g4", true);
    // Spike has escape edges, so it keeps the ATN next to its tables.
    let escaping_lexer = emit("lexer/Spike.g4", true);
    let cases = [
        (
            lexer_content(&plain, "csvlexer.rs"),
            "static _serializedATN: [i32; ",
        ),
        (
            lexer_content(&static_lexer, "csvlexer.rs"),
            "static _STATIC_LEXER_TABLE_WORDS: [u32; ",
        ),
        (
            lexer_content(&static_lexer, "csvparser.rs"),
            "static _serializedATN: [u32; ",
        ),
        (
            lexer_content(&escaping_lexer, "spike.rs"),
            "static _serializedATN: [i32; ",
        ),
        (
            lexer_content(&escaping_lexer, "spike.rs"),
            "static _STATIC_LEXER_TABLE_WORDS: [u32; ",
        ),
    ];
    for (content, declaration) in cases {
        assert!(
            content.contains(declaration),
            "expected the word stream declaration {declaration:?}"
        );
        assert!(
            !content.contains("LazyLock<Vec<"),
            "word streams must not be heap vectors"
        );
    }
}

#[test]
fn spike_lexer_warnings_name_the_escape_reasons() {
    let output = emit("lexer/Spike.g4", true);
    let escapes: Vec<_> = output
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code() == "G4S188")
        .collect();
    assert_eq!(escapes.len(), 1, "one escaped edge in Spike.g4");
    let escape = escapes[0];
    assert_eq!(escape.severity(), Severity::Warning);
    assert!(
        escape.message().contains("cross a predicate"),
        "predicate escape reason: {}",
        escape.message()
    );
    assert!(
        escape.message().contains("rule 'KWLET'"),
        "predicate escape attributes rule KWLET: {}",
        escape.message()
    );
    assert!(
        escape.path().ends_with("Spike.g4"),
        "warning path is the grammar: {}",
        escape.path().display()
    );
    assert_eq!(escape.line(), Some(4), "points to KWLET predicate line");
    assert_eq!(
        escape.column(),
        Some(16),
        "points to KWLET predicate column"
    );

    let xml_output = emit("XMLLexer.g4", true);
    let xml_escapes: Vec<_> = xml_output
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code() == "G4S188")
        .collect();
    assert_eq!(
        xml_escapes.len(),
        3,
        "separate diagnostic per escaped edge in XMLLexer.g4: {xml_escapes:?}"
    );
    for comment_escape in &xml_escapes[..2] {
        assert_eq!(comment_escape.line(), Some(4));
        assert_eq!(comment_escape.column(), Some(33));
        assert!(comment_escape.message().contains("cross a predicate"));
    }
    assert_eq!(xml_escapes[2].line(), Some(25));
    assert_eq!(xml_escapes[2].column(), Some(40));
    assert!(
        xml_escapes[2]
            .message()
            .contains("run a position-dependent action")
    );

    let context_output = emit("lexer/SharedComments.g4", true);
    let context_escapes: Vec<_> = context_output
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code() == "G4S188")
        .collect();
    assert_eq!(
        context_escapes.len(),
        1,
        "one escaped edge in SharedComments.g4: {context_escapes:?}"
    );
    let context_escape = context_escapes[0];
    assert!(
        context_escape
            .message()
            .contains("reach a recursive rule context"),
        "context escape reason: {}",
        context_escape.message()
    );
    assert!(
        context_escape.message().contains("rule 'C1'"),
        "context escape attributes the recursive rule: {}",
        context_escape.message()
    );
    assert_eq!(
        (context_escape.line(), context_escape.column()),
        (Some(7), Some(11)),
        "points to the C1 recursion site"
    );

    let rec_grammar = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/codegen-direct/fixtures/lexer-recursion/LexerRecursion.g4");
    let mut rec_optimization = OptimizationOptions::new();
    rec_optimization.static_lexer_dfa(true).report_only(true);
    let rec_output =
        emit_files_with_options(&rec_grammar, &[], true, false, false, &rec_optimization)
            .expect("emission succeeds");
    assert!(rec_output.files.is_empty(), "report_only emits no files");
    let rec_escapes: Vec<_> = rec_output
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code() == "G4S188")
        .collect();
    assert_eq!(
        rec_escapes.len(),
        1,
        "one diagnostic per escaped edge in LexerRecursion.g4: {rec_escapes:?}"
    );
    for rec_escape in rec_escapes {
        assert!(
            rec_escape
                .message()
                .contains("reach a recursive rule context"),
            "recursion escape reason: {}",
            rec_escape.message()
        );
        assert_eq!(
            rec_escape.line(),
            Some(5),
            "points to LEVEL_B recursion site"
        );
        assert_eq!(
            rec_escape.column(),
            Some(19),
            "points to LEVEL_A call in LEVEL_B"
        );
    }
}

#[test]
fn flag_off_reports_no_escape_warnings() {
    let output = emit("lexer/Spike.g4", false);
    assert!(
        output
            .diagnostics
            .iter()
            .all(|diagnostic| !diagnostic.code().starts_with("G4S")),
        "no static-DFA diagnostics without the flag: {:?}",
        output.diagnostics
    );
}

#[test]
fn fully_static_csv_reports_no_escape_warnings() {
    let output = emit("CSV.g4", true);
    assert!(
        output
            .diagnostics
            .iter()
            .all(|diagnostic| diagnostic.code() != "G4S188"),
        "a fully static lexer has no escape warning: {:?}",
        output.diagnostics
    );
}

#[test]
fn static_lexer_dfa_emits_optimization_manifest_with_stats_accel_and_continuations() {
    let off = emit("lexer/Spike.g4", false);
    assert!(
        off.optimization_manifest.is_none(),
        "no manifest when --static-lexer-dfa is off"
    );

    let csv_manifest = emit("CSV.g4", true)
        .optimization_manifest
        .expect("CSV manifest emitted");
    assert!(csv_manifest.contains("\"name\": \"static-lexer-dfa\""));
    assert!(csv_manifest.contains("\"safetyClass\": \"tree-and-api-preserving\""));
    assert!(csv_manifest.contains("\"omitAtn\": True"));
    assert!(
        !csv_manifest.contains("\"atnWords\""),
        "the static DFA report carries no ATN word counts"
    );
    assert!(csv_manifest.contains("\"status\": \"compiled\""));
    assert!(csv_manifest.contains("\"kind\": \"exclusion\""));
    assert!(csv_manifest.contains("\"kind\": \"positive\""));

    let spike_manifest = emit("lexer/Spike.g4", true)
        .optimization_manifest
        .expect("Spike manifest emitted");
    assert!(spike_manifest.contains("\"grammar\": \"Spike\""));
    assert!(spike_manifest.contains("\"omitAtn\": False"));
    assert!(spike_manifest.contains("\"status\": \"partial\""));
    assert!(spike_manifest.contains("\"kind\": \"counted-exclusion\""));
    assert!(spike_manifest.contains("\"opener\": \"/*\""));
    assert!(spike_manifest.contains("\"closer\": \"*/\""));
    assert!(spike_manifest.contains("\"reason\": \"predicate\""));
    assert!(spike_manifest.contains("\"symbols\": \"'t'\""));
    assert!(spike_manifest.contains("\"kind\": \"source-set\""));

    let xml_manifest = emit("XMLLexer.g4", true)
        .optimization_manifest
        .expect("XMLLexer manifest emitted");
    assert!(xml_manifest.contains("\"numModes\": 3"));
    assert!(xml_manifest.contains("\"mode\": \"DEFAULT_MODE\""));
    assert!(xml_manifest.contains("\"mode\": \"INSIDE\""));
    assert!(xml_manifest.contains("\"mode\": \"PROC_INSTR\""));
    assert!(xml_manifest.contains("\"reason\": \"custom-action\""));
    assert!(
        xml_manifest.contains(
            "replace the embedded action {...} with a position-independent lexer command"
        )
    );
}

fn emit_with(configure: impl FnOnce(&mut OptimizationOptions)) -> EmittedOutput {
    let grammar = grammars_dir().join("CSV.g4");
    let mut optimization = OptimizationOptions::new();
    configure(&mut optimization);
    emit_files_with_options(
        &grammar,
        &[grammars_dir()],
        true,
        false,
        false,
        &optimization,
    )
    .expect("emission succeeds")
}

#[test]
fn static_parser_dfa_writes_the_manifest_entry() {
    let output = emit_with(|options| {
        options.static_parser_dfa(true);
    });
    let manifest = output
        .optimization_manifest
        .expect("the flag renders the manifest");
    assert!(manifest.contains("\"name\": \"static-parser-dfa\""));
    assert!(manifest.contains("\"safetyClass\": \"tree-and-api-preserving\""));
    assert!(manifest.contains("\"decisions\": 4"));
    assert!(manifest.contains("\"staticDecisions\": 4"), "{manifest}");
    assert!(manifest.contains("\"adaptiveDecisions\": 0"), "{manifest}");
    assert!(manifest.contains("\"escapeStates\": 0"), "{manifest}");
    assert!(manifest.contains("\"minAltStates\": 0"), "{manifest}");
    assert!(manifest.contains("\"minViableAltStates\": 0"), "{manifest}");
    assert!(manifest.contains("\"syntaxErrorStates\": 0"), "{manifest}");
    assert!(manifest.contains("\"staticDfaOnly\": False"), "{manifest}");
    assert!(manifest.contains("\"grammar\": \"CSVParser\""));
    assert!(
        output.reports.is_empty(),
        "the tables flag alone prints nothing"
    );
    assert!(
        !output.files.is_empty(),
        "the tables flag still emits files"
    );
}

#[test]
fn dump_dfas_prints_the_selected_decisions() {
    let output = emit_with(|options| {
        options.dump_dfas("row:1");
    });
    assert!(output.files.is_empty(), "report mode emits no files");
    assert!(
        output.diagnostics.is_empty(),
        "a matched selector reports nothing: {:?}",
        output.diagnostics
    );
    let [dump] = output.reports.as_slice() else {
        panic!("one dump per parser unit: {:?}", output.reports);
    };
    assert!(dump.contains("=== static DFA dump: grammar CSVParser ==="));
    assert!(
        dump.contains("vocabulary: EOF=-1 ','=1 '\\r'=2 '\\n'=3 WS=4 TEXT=5 STRING=6"),
        "{dump}"
    );
    assert!(
        dump.contains("--- decision 1: rule 'row' (LL1) ---"),
        "{dump}"
    );
    assert!(!dump.contains("--- decision 0:"), "{dump}");
    assert!(!dump.contains("--- decision 2:"), "{dump}");
    assert!(
        dump.contains("no table needed: the alternatives have disjoint first tokens"),
        "{dump}"
    );
    assert!(dump.contains("(1 of 4 decisions dumped)"), "{dump}");
}

#[test]
fn dump_dfas_reports_every_unmatched_selector() {
    let output = emit_with(|options| {
        options.dump_dfas("row,zzz,row:99");
    });
    let messages = output
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code() == "G4S191")
        .map(|diagnostic| {
            assert_eq!(diagnostic.severity(), Severity::Error);
            diagnostic.message()
        })
        .collect::<Vec<_>>();
    assert_eq!(
        messages,
        [
            "--dump-dfas: no parser decision of grammar CSVParser matches 'zzz'",
            "--dump-dfas: no parser decision of grammar CSVParser matches 'row:99'",
        ]
    );
}

#[test]
fn cli_report_modes_print_reports_and_write_no_files() {
    let grammar = grammars_dir().join("CSV.g4");
    let out_dir =
        std::env::temp_dir().join(format!("dbt-parser-dfa-report-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out_dir);

    for (flags, header) in [
        (
            vec!["--dump-dfas".to_owned(), "row".to_owned()],
            "=== static DFA dump: grammar CSVParser ===",
        ),
        (
            vec!["--profile-decisions".to_owned()],
            "=== parser decision profile: CSVParser (4 decisions) ===",
        ),
    ] {
        let mut args = vec![
            "-o".to_owned(),
            out_dir.to_string_lossy().into_owned(),
            "-no-listener".to_owned(),
        ];
        args.extend(flags.clone());
        args.push(grammar.to_string_lossy().into_owned());
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        cli::run(&args, &mut stdout, &mut stderr).expect("CLI run succeeds");

        let stdout = String::from_utf8(stdout).expect("stdout is utf-8");
        assert!(stdout.contains(header), "{flags:?}: {stdout}");
        assert!(
            String::from_utf8(stderr)
                .expect("stderr is utf-8")
                .is_empty(),
            "{flags:?} prints no diagnostics"
        );
        assert!(!out_dir.exists(), "{flags:?} writes no output files");
    }
}

#[test]
fn cli_dump_dfas_fails_the_run_on_an_unmatched_selector() {
    let grammar = grammars_dir().join("CSV.g4");
    let args = vec![
        "--dump-dfas=zzz".to_owned(),
        grammar.to_string_lossy().into_owned(),
    ];
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let error =
        cli::run(&args, &mut stdout, &mut stderr).expect_err("an unmatched selector fails the run");

    assert!(
        error.to_string().contains("failed with 1 error(s)"),
        "{error}"
    );
    let stderr = String::from_utf8(stderr).expect("stderr is utf-8");
    assert!(stderr.contains("error[G4S191]"), "{stderr}");
    assert!(
        stderr.contains("no parser decision of grammar CSVParser matches 'zzz'"),
        "{stderr}"
    );
}

#[test]
fn dump_dfas_deduplicates_repeated_selectors() {
    let output = emit_with(|options| {
        options.dump_dfas("zzz,zzz,row:99,:1,row:99");
    });
    let messages = output
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code() == "G4S191")
        .map(|diagnostic| diagnostic.message())
        .collect::<Vec<_>>();
    assert_eq!(
        messages,
        [
            "--dump-dfas: no parser decision of grammar CSVParser matches ':1'",
            "--dump-dfas: no parser decision of grammar CSVParser matches 'zzz'",
            "--dump-dfas: no parser decision of grammar CSVParser matches 'row:99'",
        ]
    );
}

fn emit_grammar(
    grammar_file: &str,
    configure: impl FnOnce(&mut OptimizationOptions),
) -> EmittedOutput {
    let mut optimization = OptimizationOptions::new();
    configure(&mut optimization);
    emit_files_with_options(
        &grammars_dir().join(grammar_file),
        &[grammars_dir()],
        true,
        false,
        false,
        &optimization,
    )
    .expect("emission succeeds")
}

#[test]
fn profile_decisions_prints_the_cost_of_each_decision() {
    let output = emit_grammar("ReferenceToATN.g4", |options| {
        options.profile_decisions(true);
    });
    assert!(output.files.is_empty(), "report mode emits no files");
    let [profile] = output.reports.as_slice() else {
        panic!("one profile per parser unit: {:?}", output.reports);
    };
    let lines: Vec<&str> = profile.lines().collect();
    assert_eq!(
        lines[0],
        "=== parser decision profile: ReferenceToATNParser (2 decisions) ==="
    );
    assert!(lines[1].starts_with("table builds: "), "{profile}");
    assert!(lines[1].contains(" summed over the decisions"), "{profile}");
    assert_eq!(
        &lines[2..4],
        [
            "work: 1 build attempts; 62 configs visited; 5 DFA states built",
            "budgets: 0 decisions spent the visit budget (2000000 configs); 0 decisions spent \
             the state budget (1000 states)",
        ]
    );
    assert!(lines[4].starts_with("slow: "), "{profile}");
    assert!(
        lines[4].ends_with(" decisions took 500 ms or more"),
        "{profile}"
    );
    assert!(profile.contains("\nslowest 2 decisions:\n"), "{profile}");
    let row = |decision: &str| {
        lines
            .iter()
            .map(|line| line.split_whitespace().collect::<Vec<_>>())
            .find(|cells| cells.first() == Some(&decision))
            .unwrap_or_else(|| panic!("no row for decision {decision}:\n{profile}"))
    };
    let hybrid = row("0");
    assert_eq!(hybrid[..4], ["0", "a", "5", "HYBRID"], "{profile}");
    // The attempt codes end with their milliseconds, which vary.
    let untimed: Vec<&str> = hybrid[5..]
        .iter()
        .map(|cell| cell.split('(').next().unwrap_or(cell))
        .collect();
    assert_eq!(untimed, ["62", "5", "D", "a", "100%"], "{profile}");
    let ll1 = row("1");
    assert_eq!(ll1[..4], ["1", "a", "9", "LL1"], "{profile}");
    assert_eq!(ll1[5..], ["0", "0"], "{profile}");
}

#[test]
fn dump_dfas_renders_the_built_table() {
    let output = emit_grammar("ReferenceToATN.g4", |options| {
        options.dump_dfas("all,paths");
    });
    let [dump] = output.reports.as_slice() else {
        panic!("one dump per parser unit: {:?}", output.reports);
    };
    assert!(
        dump.contains("--- decision 0: rule 'a' (HYBRID, k=2, 5 states) ---"),
        "{dump}"
    );
    assert!(
        dump.contains("  table: states=5 cyclic=false maxK=2"),
        "{dump}"
    );
    assert!(
        dump.contains("    s0: (non-accept); error-recovery fallback alt=2"),
        "{dump}"
    );
    assert!(dump.contains("      s0 EOF(-1) -> s1"), "{dump}");
    assert!(dump.contains("      s0 ID(1) -> s2"), "{dump}");
    assert!(dump.contains("      s3 ID..ATN(1..2) -> s2"), "{dump}");
    assert!(dump.contains("    s2: accept alt=1"), "{dump}");
    assert!(dump.contains("    s4: ESCAPE"), "{dump}");
    assert!(dump.contains("; path: ATN EOF"), "{dump}");
}

/// With the adaptive fallback, a partial table is a normal table: the
/// generated parser calls `adaptive_predict` where it escapes, and the pass
/// reports nothing.
#[test]
fn partial_tables_emit_no_g4s190_warnings() {
    let output = emit_grammar("ReferenceToATN.g4", |options| {
        options.static_parser_dfa(true);
    });
    assert!(
        output
            .diagnostics
            .iter()
            .all(|diagnostic| diagnostic.code() != "G4S190"),
        "{:?}",
        output.diagnostics
    );
    let manifest = output.optimization_manifest.expect("manifest written");
    assert!(manifest.contains("\"kind\": \"HYBRID\""), "{manifest}");
    assert!(manifest.contains("\"escapeStates\": 1"), "{manifest}");
}

#[test]
fn fully_static_grammars_emit_no_parser_warnings() {
    let output = emit_grammar("CSV.g4", |options| {
        options.static_parser_dfa(true);
    });
    assert!(
        output
            .diagnostics
            .iter()
            .all(|diagnostic| diagnostic.code() != "G4S190"),
        "{:?}",
        output.diagnostics
    );
}

#[test]
fn precedence_dumps_list_every_class() {
    let output = emit_grammar("SimpleLR.g4", |options| {
        options.dump_dfas("all");
    });
    let [dump] = output.reports.as_slice() else {
        panic!("one dump per parser unit: {:?}", output.reports);
    };
    assert!(
        dump.contains("--- decision 0: rule 'a' (STATIC, k=1, 4 states) ---"),
        "{dump}"
    );
    assert!(dump.contains("precedence classes: [2]"), "{dump}");
    assert!(dump.contains("class 0:"), "{dump}");
    assert!(dump.contains("class 1:"), "{dump}");
    assert!(
        dump.contains("  table: states=3 cyclic=false maxK=1"),
        "{dump}"
    );
    assert!(
        dump.contains("  table: states=1 cyclic=false maxK=0"),
        "{dump}"
    );
}

/// The class of the right operand of `=` follows the tokens that consume the
/// operand inside an enclosing `expr`: the `)` of `CAST ( ... )` and of
/// `( ... )`, and the `=` of the enclosing operator loop. Without them the
/// `'AS' 'INT64'` of `CAST ( x = y AS INT64 )` accepts as a plain alias.
#[test]
fn precedence_class_dump_keeps_the_in_rule_follows() {
    let output = emit_grammar("parser/InlineAlias.g4", |options| {
        options.static_parser_dfa(true).dump_dfas("expr");
    });
    let [dump] = output.reports.as_slice() else {
        panic!("one dump per parser unit: {:?}", output.reports);
    };
    assert!(
        dump.contains("precedence classes: [5, 6, 7]"),
        "the loop has the operand classes: {dump}"
    );
    let (_, rest) = dump
        .split_once("class 2:\n")
        .unwrap_or_else(|| panic!("class 2 of the `=` operand: {dump}"));
    let (class_2, _) = rest
        .split_once("class 3:\n")
        .unwrap_or_else(|| panic!("class 3 after class 2: {rest}"));
    assert!(
        class_2.contains("')'(15) ->"),
        "the class follows the `)` of the enclosing cast: {class_2}"
    );
    assert!(
        class_2.contains("'AND'..'='(11..12) ->"),
        "the class follows the `=` of the enclosing loop: {class_2}"
    );
    assert!(
        class_2.contains("ESCAPE; error-recovery fallback alt=1; viable alts 1, 2"),
        "the alias state escapes instead of accepting: {class_2}"
    );
}

/// The invoking-state numbers of the first guard group in a `--dump-dfas`
/// report. The caller names after each number include source lines and are
/// not part of the assertion.
fn first_guard_danger_states(dump: &str) -> Vec<i32> {
    let line = dump
        .lines()
        .find(|line| line.trim_start().starts_with("group 0: danger=["))
        .unwrap_or_else(|| panic!("a first guard group: {dump}"));
    line.split_once("danger=[")
        .and_then(|(_, rest)| rest.split_once(']'))
        .map(|(numbers, _)| {
            numbers
                .split(',')
                .map(|number| {
                    number
                        .split_whitespace()
                        .next()
                        .expect("a danger state number")
                        .parse()
                        .expect("an integer danger state")
                })
                .collect()
        })
        .expect("a danger set")
}

/// A rooted and an unrooted path that merge at the same `(state, alt)` keep
/// every caller root (issue #81). The exit reading of the `e` loop roots on
/// the `WRAP` stack first; the `CAST` and `CAST2` callers are clean readers of
/// the same state, and each must contribute its own invoking state to the
/// danger set.
#[test]
fn merged_rooted_and_clean_lineages_keep_every_caller_root() {
    let output = emit_grammar("parser/Repro4TwoCastWithWrap.g4", |options| {
        options.static_parser_dfa(true).dump_dfas("e");
    });
    let [dump] = output.reports.as_slice() else {
        panic!("one dump per parser unit: {:?}", output.reports);
    };
    assert_eq!(
        first_guard_danger_states(dump),
        [7, 15, 24],
        "the danger set names the WRAP, CAST, and CAST2 callers: {dump}"
    );
}

#[test]
fn static_parser_dfa_emits_table_prediction_for_hybrid_decisions() {
    let output = emit_grammar("ReferenceToATN.g4", |options| {
        options.static_parser_dfa(true);
    });
    let parser = lexer_content(&output, "referencetoatnparser.rs");
    assert!(
        parser.contains("recog.base.dfa_predict(0)?"),
        "decision 0 has a table, so its block predicts from it"
    );
    assert_eq!(
        parser.matches("adaptive_predict(").count(),
        parser.matches("if _sdp == INVALID_ALT").count(),
        "the hybrid table only defers from inside its DFA blocks"
    );
}

#[test]
fn shared_descent_groups_emit_descent_blocks_and_resume_hooks() {
    let output = emit_grammar("parser/ParenExpr.g4", |options| {
        options.static_parser_dfa(true);
    });
    let parser = lexer_content(&output, "parenexprparser.rs");
    assert_eq!(
        parser
            .matches("dbt_antlr_runtime::shared_descent!(")
            .count(),
        1,
        "the primary block of `e` has one group"
    );
    assert!(parser.contains("recog.base.dfa_predict_virtual(1)?"));
    assert!(parser.contains("prefix: 1,"), "the group skips '('");
    assert!(parser.contains("invoke: e_rec(0),"));
    assert!(parser.contains("fallback: recog.get_interpreter().adaptive_predict(1,"));
    assert_eq!(
        parser.matches("self.base.resume_take(RULE_").count(),
        1,
        "only the shared rule `e` takes a kept subtree"
    );
    assert!(parser.contains("self.base.resume_take(RULE_e)?"));

    // Without the flag, nothing of the protocol is emitted.
    let plain = emit_grammar("parser/ParenExpr.g4", |_| {});
    let plain = lexer_content(&plain, "parenexprparser.rs");
    assert!(!plain.contains("shared_descent!"));
    assert!(!plain.contains("resume_take"));
}

#[test]
fn static_dfa_only_groups_fall_back_to_their_minimum_member() {
    let output = emit_static_only(&grammars_dir().join("parser/ParenExpr.g4"), false)
        .expect("emission succeeds");
    let parser = lexer_content(&output, "parenexprparser.rs");
    assert!(parser.contains("dbt_antlr_runtime::shared_descent!("));
    assert!(
        parser.contains("fallback: 3,"),
        "rowConstructor is the minimum member"
    );
    assert_eq!(parser.matches("adaptive_predict(").count(), 0);
}

#[test]
fn fully_static_parser_never_defers() {
    let output = emit_grammar("parser/StaticDFA.g4", |options| {
        options.static_parser_dfa(true);
    });
    let parser = lexer_content(&output, "staticdfaparser.rs");
    assert!(parser.contains("dfa_predict("), "expected table prediction");
    assert_eq!(
        parser.matches("adaptive_predict(").count(),
        0,
        "every decision of StaticDFA.g4 is fully static"
    );
}

#[test]
fn static_parser_dfa_embeds_the_sdfa_section() {
    // The `SDFA` magic (`0x5344_4641`) as the decimal word the generated
    // `_STATIC_PARSER_TABLE_WORDS` array starts with.
    const SDFA_HEAD: &str = "_STATIC_PARSER_TABLE_WORDS: [u32; ";
    const SDFA_MAGIC_DECIMAL: &str = "1396983361";
    let with_tables = emit_grammar("ReferenceToATN.g4", |options| {
        options.static_parser_dfa(true);
    });
    let parser = lexer_content(&with_tables, "referencetoatnparser.rs");
    let words = parser
        .split_once(SDFA_HEAD)
        .expect("the parser embeds its table words")
        .1;
    let first_word = words
        .split_once("= [")
        .and_then(|(_, rest)| rest.split(',').next())
        .map(str::trim);
    assert_eq!(first_word, Some(SDFA_MAGIC_DECIMAL));
    assert!(
        parser.contains(
            "ATNSimulatorManager::new_with_static_parser_tables(&_ATN, &_STATIC_PARSER_TABLES)"
        ),
        "the simulator manager attaches the tables beside the ATN"
    );
    let atn = parser
        .split_once("static _serializedATN")
        .expect("the parser keeps its ATN")
        .1;
    let atn = &atn[..atn.find("];").expect("the ATN words end")];
    assert!(
        !atn.contains(SDFA_MAGIC_DECIMAL),
        "the packed ATN carries no table section"
    );

    let without_tables = emit_grammar("ReferenceToATN.g4", |_options| {});
    let plain = lexer_content(&without_tables, "referencetoatnparser.rs");
    assert!(
        !plain.contains(SDFA_MAGIC_DECIMAL) && !plain.contains("_STATIC_PARSER_TABLE"),
        "flag-off output carries no table section"
    );
    assert!(
        !plain.contains("dfa_predict"),
        "flag-off output predicts adaptively"
    );
}

fn emit_static_only(
    grammar: &std::path::Path,
    report_only: bool,
) -> Result<EmittedOutput, dbt_antlr_codegen::emission::EmitError> {
    let mut optimization = OptimizationOptions::new();
    optimization.static_dfa_only(true).report_only(report_only);
    emit_files_with_options(
        grammar,
        &[grammars_dir()],
        true,
        false,
        false,
        &optimization,
    )
}

fn compile_error_diagnostics(
    error: dbt_antlr_codegen::emission::EmitError,
) -> Vec<dbt_antlr_codegen::Diagnostic> {
    match error {
        dbt_antlr_codegen::emission::EmitError::Compile(error) => error.diagnostics().to_vec(),
        other => panic!("expected a compile error, got {other:?}"),
    }
}

fn parser_shapes_grammar() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/codegen-direct/fixtures/parser-shapes/ParserShapes.g4")
}

#[test]
fn static_dfa_only_emits_fully_static_recognizers() {
    let output =
        emit_static_only(&grammars_dir().join("CSV.g4"), false).expect("CSV.g4 is fully static");
    let lexer = lexer_content(&output, "csvlexer.rs");
    assert!(
        lexer.contains("new_static_lexer"),
        "the lexer runs on tables"
    );
    assert!(!lexer.contains("_serializedATN"), "the lexer has no ATN");
    let parser = lexer_content(&output, "csvparser.rs");
    assert_eq!(parser.matches("adaptive_predict(").count(), 0);
    let manifest = output.optimization_manifest.expect("manifest written");
    assert!(manifest.contains("\"name\": \"static-lexer-dfa\""));
    assert!(manifest.contains("\"name\": \"static-parser-dfa\""));
    assert!(
        output
            .diagnostics
            .iter()
            .all(|diagnostic| diagnostic.severity() != Severity::Error),
        "{:?}",
        output.diagnostics
    );
}

#[test]
fn static_dfa_only_resolves_hybrid_tables_without_adaptive_predict() {
    let output = emit_static_only(&grammars_dir().join("ReferenceToATN.g4"), false)
        .expect("the hybrid table resolves");
    let parser = lexer_content(&output, "referencetoatnparser.rs");
    assert!(parser.contains("recog.base.dfa_predict(0)?"));
    assert_eq!(
        parser.matches("adaptive_predict(").count(),
        0,
        "no decision falls back to adaptive_predict"
    );
    let warnings = output
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code() == "G4S192")
        .map(|diagnostic| {
            assert_eq!(diagnostic.severity(), Severity::Warning);
            assert_eq!((diagnostic.line(), diagnostic.column()), (Some(3), Some(4)));
            diagnostic.message()
        })
        .collect::<Vec<_>>();
    assert_eq!(
        warnings,
        [
            "decision 0 of rule 'a' applied heuristic resolution of escape states: \
             1 conflict state predicts the minimum alternative (witness: ATN EOF); tie-breaks: \
             1 state chooses alt 1 (repeat (ID | ATN), line 3) over alt 2 (exit the loop) \
             [greedy choice, not verified]"
        ]
    );
    assert!(
        output
            .diagnostics
            .iter()
            .all(|diagnostic| diagnostic.code() != "G4S190"),
        "{:?}",
        output.diagnostics
    );
    let manifest = output.optimization_manifest.expect("manifest written");
    assert!(manifest.contains("\"escapeStates\": 0"), "{manifest}");
    assert!(manifest.contains("\"minAltStates\": 1"), "{manifest}");
    assert!(manifest.contains("\"minViableAltStates\": 0"), "{manifest}");
    assert!(manifest.contains("\"syntaxErrorStates\": 0"), "{manifest}");
    assert!(manifest.contains("\"hijackHazards\": 0"), "{manifest}");
    assert!(manifest.contains("\"adaptiveDecisions\": 0"), "{manifest}");
    assert!(
        manifest.contains("\"staticDecisions\": 2"),
        "the resolved hybrid decision is static: {manifest}"
    );
    assert!(
        manifest.contains("\"hybridDecisions\": 1"),
        "the resolved decision still counts as hybrid: {manifest}"
    );
    assert!(manifest.contains("\"staticDfaOnly\": True"), "{manifest}");
    let inventory = &manifest[manifest
        .find("\"decisionInventory\": [")
        .unwrap_or_else(|| panic!("the manifest lists the decisions: {manifest}"))..];
    assert!(
        inventory.contains("\"fallback\": \"1m\"") && inventory.contains("\"rule\": \"a\""),
        "the inventory shows the resolved decision: {inventory}"
    );
    assert!(
        inventory.contains("ReferenceToATN.g4:3:4\","),
        "the inventory locates the decision in one string: {inventory}"
    );
    assert_eq!(
        manifest.matches("\"minAltStates\": 1,").count(),
        3,
        "the pass, the parser, and the one resolved decision count the state: {manifest}"
    );
}

/// The static-only resolution of the entry-context conflict of
/// `UnsoundSimple.g4` predicts an alternative that the analysis cannot verify,
/// so the mode reports it instead of staying silent. The decision never
/// reaches `adaptive_predict`.
#[test]
fn static_dfa_only_reports_the_entry_context_guess() {
    let output = emit_static_only(&grammars_dir().join("parser/UnsoundSimple.g4"), false)
        .expect("the table resolves");
    let parser = lexer_content(&output, "unsoundsimpleparser.rs");
    assert_eq!(
        parser.matches("adaptive_predict(").count(),
        0,
        "no decision falls back to adaptive_predict"
    );
    let warnings = output
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code() == "G4S192")
        .map(|diagnostic| {
            assert_eq!(diagnostic.severity(), Severity::Warning);
            diagnostic.message()
        })
        .collect::<Vec<_>>();
    assert_eq!(warnings.len(), 1, "{:?}", output.diagnostics);
    assert!(
        warnings[0].starts_with("decision 1 of rule 'a' applied heuristic resolution"),
        "{}",
        warnings[0]
    );
    assert!(
        warnings[0].contains("(witness: 'b' 'p' 'a')"),
        "{}",
        warnings[0]
    );
    assert!(
        output
            .diagnostics
            .iter()
            .all(|diagnostic| diagnostic.code() != "G4S190"),
        "{:?}",
        output.diagnostics
    );
}

#[test]
fn static_dfa_only_dumps_annotate_the_resolved_states() {
    let mut optimization = OptimizationOptions::new();
    optimization.static_dfa_only(true).dump_dfas("a");
    let output = emit_files_with_options(
        &grammars_dir().join("ReferenceToATN.g4"),
        &[grammars_dir()],
        true,
        false,
        false,
        &optimization,
    )
    .expect("the dump renders");
    let [dump] = output.reports.as_slice() else {
        panic!("one dump per parser unit: {:?}", output.reports);
    };
    assert!(
        dump.contains(
            "    s4: accept alt=1 (static-dfa-only: minimum conflicting alternative); \
             error-recovery fallback alt=1; over alt 2"
        ),
        "{dump}"
    );
    assert!(
        dump.contains("alternatives: alt 1 (repeat (ID | ATN), line 3); alt 2 (exit the loop)"),
        "{dump}"
    );

    let mut optimization = OptimizationOptions::new();
    optimization.static_dfa_only(true).dump_dfas("a");
    let output = emit_files_with_options(
        &grammars_dir().join("parser/LowCoverage.g4"),
        &[grammars_dir()],
        true,
        false,
        false,
        &optimization,
    )
    .expect("the dump renders");
    let [dump] = output.reports.as_slice() else {
        panic!("one dump per parser unit: {:?}", output.reports);
    };
    assert!(
        dump.contains("--- decision 0: rule 'a' (HYBRID, k=1, 12 states) ---"),
        "{dump}"
    );
    assert_eq!(
        dump.matches("SYNTAX ERROR (static-dfa-only: predicated lookahead)")
            .count(),
        10,
        "{dump}"
    );
}

#[test]
fn static_dfa_only_guesses_the_minimum_viable_alternative_at_the_frontier() {
    let output = emit_static_only(&grammars_dir().join("parser/ParenExpr.g4"), false)
        .expect("every decision resolves");
    let warnings = output
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code() == "G4S192")
        .map(|diagnostic| diagnostic.message())
        .collect::<Vec<_>>();
    let [warning] = warnings.as_slice() else {
        panic!("one resolved decision: {warnings:?}");
    };
    assert!(
        warning.starts_with("decision 1 of rule 'e' applied heuristic resolution of escape states"),
        "{warning}"
    );
    let clause = " undecided states predict the minimum viable alternative (witness: '('";
    let guesses: usize = warning
        .split_once(clause)
        .and_then(|(before, _)| before.rsplit(' ').next())
        .and_then(|count| count.parse().ok())
        .unwrap_or_else(|| panic!("no guess clause: {warning}"));
    assert!(guesses > 0);
    let manifest = output.optimization_manifest.expect("manifest written");
    assert!(
        manifest.contains(&format!("\"minViableAltStates\": {guesses}")),
        "{manifest}"
    );
    assert!(manifest.contains("\"syntaxErrorStates\": 0"), "{manifest}");

    let mut optimization = OptimizationOptions::new();
    optimization.static_dfa_only(true).dump_dfas("e");
    let output = emit_files_with_options(
        &grammars_dir().join("parser/ParenExpr.g4"),
        &[grammars_dir()],
        true,
        false,
        false,
        &optimization,
    )
    .expect("the dump renders");
    let [dump] = output.reports.as_slice() else {
        panic!("one dump per parser unit: {:?}", output.reports);
    };
    assert_eq!(
        dump.matches("(static-dfa-only: minimum viable alternative)")
            .count(),
        guesses,
        "{dump}"
    );
}

#[test]
fn static_dfa_only_keeps_the_stack_guards() {
    let output = emit_static_only(&grammars_dir().join("parser/InlineAlias.g4"), false)
        .expect("every decision resolves");
    let warnings = output
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code() == "G4S192")
        .map(|diagnostic| diagnostic.message())
        .collect::<Vec<_>>();
    let [warning] = warnings.as_slice() else {
        panic!("one resolved decision: {warnings:?}");
    };
    let clause =
        " guarded states return the skip or the exit where the stack guard defers (witness: ";
    let guarded: usize = warning
        .split_once(clause)
        .and_then(|(before, _)| before.rsplit(' ').next())
        .and_then(|count| count.parse().ok())
        .unwrap_or_else(|| panic!("no guard clause: {warning}"));
    assert!(guarded > 0);
    assert!(
        warning.contains("; danger caller: query:25)"),
        "the warning names the caller of the danger set: {warning}"
    );
    assert!(
        warning.ends_with("; danger caller: query:25) [stack guard, not verified]"),
        "the analysis does not reach each guarded state of the group: {warning}"
    );
    let manifest = output.optimization_manifest.expect("manifest written");
    assert!(
        manifest.contains(&format!("\"guardedStates\": {guarded}")),
        "{manifest}"
    );

    let mut optimization = OptimizationOptions::new();
    optimization.static_dfa_only(true).dump_dfas("expr");
    let output = emit_files_with_options(
        &grammars_dir().join("parser/InlineAlias.g4"),
        &[grammars_dir()],
        true,
        false,
        false,
        &optimization,
    )
    .expect("the dump renders");
    let [dump] = output.reports.as_slice() else {
        panic!("one dump per parser unit: {:?}", output.reports);
    };
    assert_eq!(
        dump.matches("GUARDED alt=1, or alt=2 when the parse stack reaches a guard root")
            .count(),
        guarded,
        "{dump}"
    );
    assert!(
        dump.contains("    group 0: danger=[47 (query:25)]\n")
            && dump.contains("    group 1: danger=[47 (query:25), 56 (expr#cast:30)]\n"),
        "the dump names the caller of each invoking state: {dump}"
    );
}

#[test]
fn static_dfa_only_fails_on_a_lexer_that_needs_the_atn() {
    let error = emit_static_only(&grammars_dir().join("lexer/Spike.g4"), false)
        .expect_err("the predicate edge has no static table");
    let diagnostics = compile_error_diagnostics(error);
    let errors = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code() == "G4S188")
        .collect::<Vec<_>>();
    assert_eq!(errors.len(), 1, "{diagnostics:?}");
    assert_eq!(errors[0].severity(), Severity::Error);
    assert_eq!((errors[0].line(), errors[0].column()), (Some(4), Some(16)));
    assert!(
        errors[0].message().ends_with(
            "due to: cross a predicate; --static-dfa-only requires a fully static lexer"
        ),
        "{}",
        errors[0].message()
    );
}

#[test]
fn static_dfa_only_fails_on_a_parser_decision_without_a_table() {
    let error = emit_static_only(&parser_shapes_grammar(), false)
        .expect_err("the non-greedy decision has no static table");
    let diagnostics = compile_error_diagnostics(error);
    let messages = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.severity() == Severity::Error)
        .map(|diagnostic| (diagnostic.code(), diagnostic.message()))
        .collect::<Vec<_>>();
    assert_eq!(
        messages,
        [(
            "G4S190",
            "parser decision 3 of rule 'nongreedy' is not fully static: the decision is a \
             non-greedy subrule, and the generated parser predicts non-greedy subrules only with \
             adaptive_predict; --static-dfa-only requires a static table for every decision"
        )]
    );
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code() == "G4S192"
                && diagnostic
                    .message()
                    .contains("predicated states report a syntax error")),
        "the predicated loop still reports its resolution: {diagnostics:?}"
    );
}

#[test]
fn static_dfa_only_report_only_keeps_the_errors_as_diagnostics() {
    let output = emit_static_only(&parser_shapes_grammar(), true)
        .expect("report-only renders despite the errors");
    assert!(output.files.is_empty());
    assert!(
        output
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code() == "G4S190"
                && diagnostic.severity() == Severity::Error),
        "{:?}",
        output.diagnostics
    );
}

#[test]
fn cli_static_dfa_only_reports_and_fails() {
    let grammar = grammars_dir().join("lexer/Spike.g4");
    let out_dir =
        std::env::temp_dir().join(format!("dbt-static-dfa-only-cli-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out_dir);
    let args = vec![
        "-o".to_owned(),
        out_dir.to_string_lossy().into_owned(),
        "--static-dfa-only".to_owned(),
        grammar.to_string_lossy().into_owned(),
    ];
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let error = cli::run(&args, &mut stdout, &mut stderr)
        .expect_err("a lexer that needs the ATN fails the run");
    assert!(error.to_string().contains("cannot emit"), "{error}");
    let errors = String::from_utf8(stderr).expect("stderr is utf-8");
    assert!(
        errors.contains("error[G4S188]"),
        "the error names the escaped edge: {errors}"
    );
    assert!(
        !out_dir.join("spike.rs").exists(),
        "a failed static-only run writes no recognizer"
    );

    let grammar = parser_shapes_grammar();
    let args = vec![
        "-n".to_owned(),
        "--static-dfa-only".to_owned(),
        "--dump-dfas=nongreedy".to_owned(),
        grammar.to_string_lossy().into_owned(),
    ];
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let error = cli::run(&args, &mut stdout, &mut stderr)
        .expect_err("the report-only run still fails on the error");
    assert!(
        error.to_string().contains("failed with 1 error(s)"),
        "{error}"
    );
    let stdout = String::from_utf8(stdout).expect("stdout is utf-8");
    assert!(
        stdout.contains("--- decision 3: rule 'nongreedy' (ADAPTIVE) ---"),
        "the dump renders: {stdout}"
    );
    let stderr = String::from_utf8(stderr).expect("stderr is utf-8");
    assert!(stderr.contains("error[G4S190]"), "{stderr}");
    assert!(stderr.contains("warning[G4S192]"), "{stderr}");
    let _ = std::fs::remove_dir_all(&out_dir);
}

#[test]
fn static_dfa_only_reports_stack_hijack_hazards() {
    let output = emit_static_only(&grammars_dir().join("parser/StackHijack.g4"), true)
        .expect("every decision resolves");
    let warnings = output
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code() == "G4S192")
        .map(|diagnostic| diagnostic.message())
        .collect::<Vec<_>>();
    assert_eq!(
        warnings,
        [
            "decision 2 of rule 'select' applied heuristic resolution of escape states: \
             1 guarded state returns the skip or the exit where the stack guard \
             defers (witness: 'SETTINGS' ID '=' INT; danger caller: command:19) [stack-hijack \
             hazard: when called from 'command' (line 19), defers 'SETTINGS' ID '=' INT even \
             when followed by 'UNION']"
        ]
    );
    let manifest = output.optimization_manifest.expect("manifest written");
    assert!(manifest.contains("\"guardedStates\": 1"), "{manifest}");
    assert!(manifest.contains("\"hijackHazards\": 1"), "{manifest}");
}

#[test]
fn static_dfa_only_omits_sync_calls() {
    for (grammar, parser_file) in [
        ("CSV.g4", "csvparser.rs"),
        ("parser/GuardExpr.g4", "guardexprparser.rs"),
        ("parser/ParenExpr.g4", "parenexprparser.rs"),
    ] {
        let path = grammars_dir().join(grammar);
        let static_only = emit_static_only(&path, false).expect("static-only emission succeeds");
        let static_only_src = lexer_content(&static_only, parser_file);
        assert_eq!(
            static_only_src.matches("err_handler.sync(").count(),
            0,
            "{grammar}: --static-dfa-only must omit err_handler.sync calls"
        );

        let mut static_dfa = OptimizationOptions::new();
        static_dfa.static_parser_dfa(true);
        let hybrid =
            emit_files_with_options(&path, &[grammars_dir()], true, false, false, &static_dfa)
                .expect("static-parser-dfa emission succeeds");
        let hybrid_src = lexer_content(&hybrid, parser_file);
        assert!(
            hybrid_src.contains("err_handler.sync("),
            "{grammar}: --static-parser-dfa keeps err_handler.sync calls"
        );
    }
}

#[test]
fn static_dfa_only_emits_deferred_sync_only_on_cold_paths() {
    let path = grammars_dir().join("parser/DeferredSync.g4");
    let static_only = emit_static_only(&path, false).expect("static-only emission succeeds");
    let src = lexer_content(&static_only, "deferredsyncparser.rs");

    assert_eq!(src.matches("err_handler.sync(").count(), 0);
    assert!(src.contains("err_handler.sync_deferred("));
    assert!(src.contains("err_handler.sync_cold("));
    assert!(src.contains("err_handler.sync_block_start_or_no_alt("));
    assert!(src.contains("dfa_predict_sync("));

    let rule_body = |fn_header: &str| {
        let start = src
            .find(fn_header)
            .unwrap_or_else(|| panic!("missing {fn_header}"));
        let rest = &src[start..];
        let end = rest.find("\n//-------------------").unwrap_or(rest.len());
        &rest[..end]
    };

    let trail_star = rule_body("pub fn trailStar(");
    assert_eq!(trail_star.matches("sync_deferred(").count(), 0);
    assert_eq!(trail_star.matches("sync_cold(").count(), 0);
    assert_eq!(trail_star.matches("dfa_predict_sync(").count(), 0);

    let trail_plus = rule_body("pub fn trailPlus(");
    assert_eq!(trail_plus.matches("sync_cold(").count(), 1);
    assert_eq!(trail_plus.matches("sync_deferred(").count(), 0);

    let ll1_star = rule_body("pub fn ll1Star(");
    assert_eq!(ll1_star.matches("sync_deferred(").count(), 1);

    let ll1_plus = rule_body("pub fn ll1Plus(");
    assert_eq!(ll1_plus.matches("sync_cold(").count(), 1);
    assert_eq!(ll1_plus.matches("sync_deferred(").count(), 1);

    let ll1_alt = rule_body("pub fn ll1Alt(");
    assert_eq!(ll1_alt.matches("sync_block_start_or_no_alt(").count(), 1);

    let dfa_star = rule_body("pub fn dfaStar(");
    assert_eq!(dfa_star.matches("dfa_predict_sync(").count(), 2);

    let dfa_plus = rule_body("pub fn dfaPlus(");
    assert_eq!(dfa_plus.matches("sync_cold(").count(), 1);
    assert_eq!(dfa_plus.matches("dfa_predict_sync(").count(), 1);

    let guard_path = grammars_dir().join("parser/GuardExpr.g4");
    let guard_only = emit_static_only(&guard_path, false).expect("GuardExpr static-only succeeds");
    let guard_src = lexer_content(&guard_only, "guardexprparser.rs");
    let expr_start = guard_src.find("fn expr_rec(").expect("expr_rec present");
    let expr_end = guard_src[expr_start..]
        .find("\n//-------------------")
        .map_or(guard_src.len(), |n| expr_start + n);
    let expr_body = &guard_src[expr_start..expr_end];
    assert!(expr_body.contains("dfa_predict(2)"));
    assert!(expr_body.contains("dfa_predict(5)"));
    assert!(expr_body.contains("dfa_predict_sync(4, &mut recog.err_handler)"));
    assert!(!expr_body.contains("dfa_predict_sync(2"));
    assert!(!expr_body.contains("dfa_predict_sync(5"));

    let paren_path = grammars_dir().join("parser/ParenExpr.g4");
    let paren_only = emit_static_only(&paren_path, false).expect("ParenExpr static-only succeeds");
    let paren_src = lexer_content(&paren_only, "parenexprparser.rs");
    assert!(paren_src.contains("dfa_predict_virtual_sync("));

    let mut hybrid_opts = OptimizationOptions::new();
    hybrid_opts.static_parser_dfa(true);
    let hybrid = emit_files_with_options(&path, &[grammars_dir()], true, false, &hybrid_opts)
        .expect("hybrid emission succeeds");
    let hybrid_src = lexer_content(&hybrid, "deferredsyncparser.rs");
    assert!(hybrid_src.contains("err_handler.sync("));
    assert!(!hybrid_src.contains("sync_deferred("));
    assert!(!hybrid_src.contains("sync_cold("));
    assert!(!hybrid_src.contains("sync_block_start_or_no_alt("));
    assert!(!hybrid_src.contains("dfa_predict_sync("));
    assert!(!hybrid_src.contains("dfa_predict_virtual_sync("));
}
