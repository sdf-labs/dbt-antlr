// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Bo Lin
//! Command-line interface of the dbt emission layer:
//!
//! ```text
//! dbt-antlr-codegen [OPTIONS] <grammar.g4>
//!   -o <dir>          output directory (default: current dir)
//!   -lib <dir>        grammar/library search dir for imports (repeatable)
//!   -visitor          generate visitor (+base visitor)
//!   -no-listener      do not generate listener (+base listener)
//!   --ffi             also generate <parser>_ffi.rs for a dbt_antlr_runtime::ffi
//!                     grammar bundle
//!   --ffi-client      also generate typed Rust FFI client modules
//!                     (<parser>_client.rs and <lexer>_client.rs; implies --ffi)
//!   --ffi-client-out <dir>  output directory of the Rust FFI client modules
//!                     (implies --ffi-client; default: the -o directory)
//!   --ffi-client-only generate only <parser>_client.rs and <lexer>_client.rs
//!                     (skips recognizers, listeners, visitors, and _ffi.rs)
//!   --python          also generate Python bindings: <parser>_ffi.rs for a
//!                     grammar bundle, and typed <name>_parser.py and
//!                     <name>_lexer.py for dbt_antlr
//!   --python-out <dir>  output directory of the Python modules (implies
//!                     --python; default: the -o directory)
//!   -Dkey=value       ignored with a warning (compat)
//!   -n, --dry-run, --report-only  compile, analyze, and optimize without writing output files
//!   --static-lexer-dfa            precompute static lexer DFA tables (lexer scope only)
//!   --static-parser-dfa           precompute static parser DFA tables (parser scope only)
//!   --static-dfa-only             generate only fully static lexer and parser DFA tables
//!                                 (implies --static-lexer-dfa and --static-parser-dfa)
//!   --dump-dfas <SPEC>            print the static parser DFA tables matching SPEC
//!                                 (implies report-only)
//!   --profile-decisions           print the time and work of each parser decision
//!                                 analysis (implies report-only)
//!   --entry-rule <NAME>           mark NAME as a parser entry rule (repeatable)
//!   --prune-unreachable-rules     delete parser rules unreachable from the entry rules
//!   --inline-trivial-rules        inline trivial pure parser rules into their callers
//!   --optimize-precedence-ladders collapse precedence ladders into left-recursive rules
//!   --explain <INPUT>             explain how the static DFA parser parses INPUT, compared
//!                                 with full LL (repeatable; needs --static-dfa-only or
//!                                 --static-parser-dfa; implies report-only)
//!   --explain-file <PATH>         like --explain, with the input in PATH (- reads stdin;
//!                                 repeatable)
//!   --explain-batch <PATH>        multi-input file split by separator lines
//!                                 (`--- name [start_rule=rule] ---`; - reads stdin; repeatable)
//!   --explain-delimiter <STR>     separator delimiter for --explain-batch (default: ---)
//!   --start-rule <NAME>           the parser rule that --explain starts from
//!                                 (default: the first rule)
//!   --lexer <Lexer.g4>            the lexer grammar that tokenizes the --explain input
//!   --strict                      report implicit token definitions in parser grammars
//!                                 (G4S030) as errors
//!   -q, --quiet                   print only error diagnostics on stderr: no warnings
//!                                 and no transform notes (the summary line stays)
//!   -v, --verbose                 show full --explain details
//!   -h, --help                    print this help with the version and exit
//!   -V, --version                 print the version and exit
//! ```

use std::io::Write;
use std::path::PathBuf;

use miette::{Context as _, IntoDiagnostic as _};

const VERSION_LINE: &str = concat!(
    "dbt-antlr-codegen ",
    env!("DBT_ANTLR_CODEGEN_BUILD_VERSION")
);

const USAGE: &str = "\
usage: dbt-antlr-codegen [OPTIONS] <grammar.g4>
  -o <dir>          output directory (default: current dir)
  -lib <dir>        grammar/library search dir for imports (repeatable)
  -visitor          generate visitor (+base visitor)
  -no-listener      do not generate listener (+base listener)
  --ffi             also generate <parser>_ffi.rs for a dbt_antlr_runtime::ffi
                    grammar bundle
  --ffi-client      also generate typed Rust FFI client modules
                    (<parser>_client.rs and <lexer>_client.rs; implies --ffi)
  --ffi-client-out <dir>  output directory of the Rust FFI client modules
                    (implies --ffi-client; default: the -o directory)
  --ffi-client-only generate only <parser>_client.rs and <lexer>_client.rs
                    (skips recognizers, listeners, visitors, and _ffi.rs)
  --python          also generate Python bindings: <parser>_ffi.rs for a
                    grammar bundle, and typed <name>_parser.py and
                    <name>_lexer.py for dbt_antlr
  --python-out <dir>  output directory of the Python modules (implies
                    --python; default: the -o directory)
  -Dkey=value       ignored with a warning (compat)
  -n, --dry-run, --report-only  compile, analyze, and optimize without writing output files
  --static-lexer-dfa            precompute static lexer DFA tables (lexer scope only)
  --static-parser-dfa           precompute static parser DFA tables (parser scope only)
  --static-dfa-only             generate only fully static lexer and parser DFA tables
                                (implies --static-lexer-dfa and --static-parser-dfa)
  --dump-dfas <SPEC>            print the static parser DFA tables matching SPEC
                                (implies report-only)
  --profile-decisions           print the time and work of each parser decision
                                analysis (implies report-only)
  --entry-rule <NAME>           mark NAME as a parser entry rule (repeatable)
  --prune-unreachable-rules     delete parser rules unreachable from the entry rules
  --inline-trivial-rules        inline trivial pure parser rules into their callers
  --optimize-precedence-ladders collapse precedence ladders into left-recursive rules
  --explain <INPUT>             explain how the static DFA parser parses INPUT, compared
                                with full LL (repeatable; needs --static-dfa-only or
                                --static-parser-dfa; implies report-only)
  --explain-file <PATH>         like --explain, with the input in PATH (- reads stdin;
                                repeatable)
  --explain-batch <PATH>        multi-input file split by separator lines
                                (`--- name [start_rule=rule] ---`; - reads stdin; repeatable)
  --explain-delimiter <STR>     separator delimiter for --explain-batch (default: ---)
  --start-rule <NAME>           the parser rule that --explain starts from
                                (default: the first rule)
  --lexer <Lexer.g4>            the lexer grammar that tokenizes the --explain input
  --strict                      report implicit token definitions in parser grammars
                                (G4S030) as errors
  -q, --quiet                   print only error diagnostics on stderr: no warnings
                                and no transform notes (the summary line stays)
  -v, --verbose                 show full --explain details
  -h, --help                    print this help with the version and exit
  -V, --version                 print the version and exit
";

/// What the command line asks for.
#[derive(Debug)]
enum Command {
    Run(Box<CliArgs>),
    Help,
    Version,
}

/// Parsed command line.
#[derive(Debug)]
struct CliArgs {
    grammar: PathBuf,
    out_dir: PathBuf,
    lib_dirs: Vec<PathBuf>,
    gen_listener: bool,
    gen_visitor: bool,
    ffi: bool,
    ffi_client: bool,
    ffi_client_only: bool,
    ffi_client_out: Option<PathBuf>,
    python: bool,
    python_out: Option<PathBuf>,
    static_lexer_dfa: bool,
    static_parser_dfa: bool,
    static_dfa_only: bool,
    dump_dfas: Option<String>,
    profile_decisions: bool,
    entry_rules: Vec<String>,
    prune_unreachable: bool,
    inline_trivial: bool,
    optimize_ladders: bool,
    report_only: bool,
    explain: Vec<ExplainInput>,
    explain_delimiter: Option<String>,
    start_rule: Option<String>,
    lexer: Option<PathBuf>,
    strict: bool,
    quiet: bool,
    verbose: bool,
}

impl CliArgs {
    const fn has_explain(&self) -> bool {
        !self.explain.is_empty()
    }
}
/// Where the `--explain` input comes from.
#[derive(Debug, Eq, PartialEq)]
enum ExplainInput {
    Text(String),
    File(PathBuf),
    Batch(PathBuf),
}

fn parse_args(args: &[String], stderr: &mut impl Write) -> miette::Result<Command> {
    let mut grammar = None;
    let mut out_dir = PathBuf::from(".");
    let mut lib_dirs = Vec::new();
    let mut gen_listener = true;
    let mut gen_visitor = false;
    let mut ffi = false;
    let mut ffi_client = false;
    let mut ffi_client_only = false;
    let mut ffi_client_out = None;
    let mut python = false;
    let mut python_out = None;
    let mut static_lexer_dfa = false;
    let mut static_parser_dfa = false;
    let mut static_dfa_only = false;
    let mut dump_dfas = None;
    let mut profile_decisions = false;
    let mut entry_rules = Vec::new();
    let mut prune_unreachable = false;
    let mut inline_trivial = false;
    let mut optimize_ladders = false;
    let mut report_only = false;
    let mut explain = Vec::new();
    let mut explain_delimiter = None;
    let mut start_rule = None;
    let mut lexer = None;
    let mut strict = false;
    let mut quiet = false;
    let mut verbose = false;
    let mut ignored = Vec::new();

    let mut index = 0;
    while index < args.len() {
        let arg = &args[index];
        index += 1;
        match arg.as_str() {
            "-o" => {
                out_dir = PathBuf::from(value_after(arg, args, &mut index)?);
            }
            "-lib" => {
                lib_dirs.push(PathBuf::from(value_after(arg, args, &mut index)?));
            }
            "-visitor" => gen_visitor = true,
            "-no-visitor" => gen_visitor = false,
            "-listener" => gen_listener = true,
            "-no-listener" => gen_listener = false,
            "--ffi" => ffi = true,
            "--ffi-client" => ffi_client = true,
            "--ffi-client-only" => ffi_client_only = true,
            "--ffi-client-out" => {
                ffi_client = true;
                ffi_client_out = Some(PathBuf::from(value_after(arg, args, &mut index)?));
            }
            "--python" => python = true,
            "--python-out" => {
                python = true;
                python_out = Some(PathBuf::from(value_after(arg, args, &mut index)?));
            }
            "-n" | "--dry-run" | "--report-only" => report_only = true,
            "--static-lexer-dfa" => static_lexer_dfa = true,
            "--static-parser-dfa" => static_parser_dfa = true,
            "--static-dfa-only" => static_dfa_only = true,
            "--profile-decisions" => profile_decisions = true,
            "--dump-dfas" => {
                dump_dfas = Some(value_after(arg, args, &mut index)?);
            }
            _ if arg.starts_with("--dump-dfas=") => {
                let spec = arg.strip_prefix("--dump-dfas=").unwrap_or_default();
                if spec.is_empty() {
                    miette::bail!("option --dump-dfas expects a value\n{USAGE}");
                }
                dump_dfas = Some(spec.to_owned());
            }
            "--entry-rule" => {
                entry_rules.push(value_after(arg, args, &mut index)?);
            }
            "--prune-unreachable-rules" => prune_unreachable = true,
            "--inline-trivial-rules" => inline_trivial = true,
            "--optimize-precedence-ladders" => optimize_ladders = true,
            "--explain" | "--explain-file" | "--explain-batch" => {
                let value = value_after(arg, args, &mut index)?;
                let input = match arg.as_str() {
                    "--explain" => ExplainInput::Text(value),
                    "--explain-file" => ExplainInput::File(PathBuf::from(value)),
                    _ => ExplainInput::Batch(PathBuf::from(value)),
                };
                explain.push(input);
            }
            "--explain-delimiter" => {
                let value = value_after(arg, args, &mut index)?;
                if explain_delimiter.replace(value).is_some() {
                    miette::bail!("expected at most one --explain-delimiter\n{USAGE}");
                }
            }
            _ if arg.starts_with("--explain-delimiter=") => {
                let value = arg.strip_prefix("--explain-delimiter=").unwrap_or_default();
                if value.is_empty() {
                    miette::bail!("option --explain-delimiter expects a value\n{USAGE}");
                }
                if explain_delimiter.replace(value.to_owned()).is_some() {
                    miette::bail!("expected at most one --explain-delimiter\n{USAGE}");
                }
            }
            "--start-rule" => {
                if start_rule
                    .replace(value_after(arg, args, &mut index)?)
                    .is_some()
                {
                    miette::bail!("expected at most one --start-rule\n{USAGE}");
                }
            }
            "--lexer" => {
                let path = PathBuf::from(value_after(arg, args, &mut index)?);
                if lexer.replace(path).is_some() {
                    miette::bail!("expected at most one --lexer\n{USAGE}");
                }
            }
            "--strict" => strict = true,
            "-q" | "--quiet" => quiet = true,
            "-v" | "--verbose" => verbose = true,
            "-h" | "-help" | "--help" => return Ok(Command::Help),
            "-V" | "--version" => return Ok(Command::Version),
            _ if arg.starts_with("-D") => ignored.push(arg),
            _ if arg.starts_with('-') && arg.len() > 1 => {
                miette::bail!("unknown option {arg}\n{USAGE}");
            }
            _ => {
                if grammar.replace(PathBuf::from(arg)).is_some() {
                    miette::bail!("expected exactly one grammar file\n{USAGE}");
                }
            }
        }
    }

    if !quiet {
        for arg in ignored {
            writeln!(stderr, "warning: ignoring option {arg}").into_diagnostic()?;
        }
    }
    let Some(grammar) = grammar else {
        miette::bail!("missing grammar file\n{USAGE}");
    };
    validate_explain_args(&explain, explain_delimiter.as_deref(), &start_rule, &lexer)?;
    Ok(Command::Run(Box::new(CliArgs {
        grammar,
        out_dir,
        lib_dirs,
        gen_listener,
        gen_visitor,
        ffi,
        ffi_client,
        ffi_client_only,
        ffi_client_out,
        python,
        python_out,
        static_lexer_dfa,
        static_parser_dfa,
        static_dfa_only,
        dump_dfas,
        profile_decisions,
        entry_rules,
        prune_unreachable,
        inline_trivial,
        optimize_ladders,
        report_only,
        explain,
        explain_delimiter,
        start_rule,
        lexer,
        strict,
        quiet,
        verbose,
    })))
}

fn validate_explain_args(
    explain: &[ExplainInput],
    explain_delimiter: Option<&str>,
    start_rule: &Option<String>,
    lexer: &Option<PathBuf>,
) -> miette::Result<()> {
    if explain.is_empty() && (start_rule.is_some() || lexer.is_some()) {
        miette::bail!(
            "--start-rule and --lexer need --explain, --explain-file, or --explain-batch\n{USAGE}"
        );
    }
    let has_batch = explain
        .iter()
        .any(|input| matches!(input, ExplainInput::Batch(_)));
    if let Some(delimiter) = explain_delimiter {
        if !has_batch {
            miette::bail!("--explain-delimiter needs --explain-batch\n{USAGE}");
        }
        if delimiter.is_empty() || delimiter.chars().any(char::is_whitespace) {
            miette::bail!(
                "invalid --explain-delimiter '{delimiter}': delimiter must be non-empty and contain no whitespace\n{USAGE}"
            );
        }
    }
    let stdin_count = explain
        .iter()
        .filter(|input| {
            matches!(
                input,
                ExplainInput::File(path) | ExplainInput::Batch(path) if path.as_os_str() == "-"
            )
        })
        .count();
    if stdin_count > 1 {
        miette::bail!(
            "expected at most one --explain-file or --explain-batch reading from stdin (-)\n{USAGE}"
        );
    }
    Ok(())
}

fn value_after(option: &str, args: &[String], index: &mut usize) -> miette::Result<String> {
    args.get(*index).map_or_else(
        || Err(miette::miette!("option {option} expects a value\n{USAGE}")),
        |value| {
            *index += 1;
            Ok(value.clone())
        },
    )
}

/// Runs the command line against the process arguments and streams.
pub fn run_cli() -> miette::Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let mut stdout = std::io::stdout();
    let mut stderr = std::io::stderr();
    run(&args, &mut stdout, &mut stderr)
}

/// Runs the command line with explicit arguments and output streams.
///
/// Emits every file of [`crate::emission::emit_files_with_options`] (visitor
/// and FFI default off, listener default on) into the output directory and
/// prints each written file name to `stdout`.
pub fn run(
    args: &[String],
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> miette::Result<()> {
    let cli = match parse_args(args, stderr)? {
        Command::Run(cli) => cli,
        Command::Help => return write!(stdout, "{VERSION_LINE}\n\n{USAGE}").into_diagnostic(),
        Command::Version => return writeln!(stdout, "{VERSION_LINE}").into_diagnostic(),
    };
    if cli.has_explain() {
        return run_explain(&cli, stdout, stderr);
    }
    let mut config = crate::Config::new(&cli.grammar);
    config
        .out_dir(&cli.out_dir)
        .listener(cli.gen_listener)
        .visitor(cli.gen_visitor)
        .ffi(cli.ffi)
        .ffi_client(cli.ffi_client)
        .ffi_client_only(cli.ffi_client_only)
        .python(cli.python)
        .cargo_directives(false)
        .static_lexer_dfa(cli.static_lexer_dfa)
        .static_parser_dfa(cli.static_parser_dfa)
        .static_dfa_only(cli.static_dfa_only)
        .profile_decisions(cli.profile_decisions)
        .prune_unreachable_rules(cli.prune_unreachable)
        .inline_trivial_rules(cli.inline_trivial)
        .optimize_precedence_ladders(cli.optimize_ladders)
        .report_only(cli.report_only)
        .strict(cli.strict);
    if let Some(spec) = &cli.dump_dfas {
        config.dump_dfas(spec);
    }
    if let Some(dir) = &cli.python_out {
        config.python_out_dir(dir);
    }
    if let Some(dir) = &cli.ffi_client_out {
        config.ffi_client_out_dir(dir);
    }
    for dir in &cli.lib_dirs {
        config.lib_dir(dir);
    }
    for entry in &cli.entry_rules {
        config.entry_rule(entry);
    }
    let generation = match config.generate_detailed() {
        Ok(generation) => generation,
        Err(error) => return Err(failure(stderr, &cli, error, "emit")),
    };
    write_diagnostics(
        stderr,
        generation.diagnostics(),
        generation.optimization_messages(),
        cli.quiet,
    )?;
    for report in generation.reports() {
        write!(stdout, "{report}").into_diagnostic()?;
    }
    for path in generation.written_files() {
        let name = path.file_name().map_or_else(
            || path.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        );
        writeln!(stdout, "{name}").into_diagnostic()?;
    }
    finish(stderr, &cli, generation.diagnostics())
}

/// Writes the diagnostics and the transform notes of a run to `stderr`.
/// When `quiet` is set, only the errors are written.
fn write_diagnostics(
    stderr: &mut impl Write,
    diagnostics: &[crate::Diagnostic],
    optimization_messages: &[String],
    quiet: bool,
) -> miette::Result<()> {
    for diagnostic in diagnostics {
        if !quiet || diagnostic.severity() == crate::Severity::Error {
            writeln!(stderr, "{diagnostic}").into_diagnostic()?;
        }
    }
    if !quiet {
        for message in optimization_messages {
            writeln!(stderr, "{message}").into_diagnostic()?;
        }
    }
    Ok(())
}

/// The report of a run that `error` stopped. When the grammar failed to
/// compile, the diagnostics go to `stderr` like the diagnostics of a
/// completed run, so that `--quiet` and the summary line apply to them too.
fn failure(
    stderr: &mut impl Write,
    cli: &CliArgs,
    error: crate::EmitError,
    action: &str,
) -> miette::Report {
    let context = format!("cannot {action} {}", cli.grammar.display());
    let diagnostics = match &error {
        crate::EmitError::Compile(compile) => compile.diagnostics(),
        _ => &[],
    };
    if diagnostics
        .iter()
        .any(|diagnostic| diagnostic.severity() == crate::Severity::Error)
    {
        let finished = write_diagnostics(stderr, diagnostics, &[], cli.quiet)
            .and_then(|()| finish(stderr, cli, diagnostics));
        return match finished {
            Err(report) => report.wrap_err(context),
            Ok(()) => miette::miette!("{context}"),
        };
    }
    miette::Report::from_err(error).wrap_err(context)
}

/// Writes the summary line of the diagnostics to `stderr` and fails when a
/// diagnostic is an error. Non-`--explain` runs without diagnostics write no
/// summary.
fn finish(
    stderr: &mut impl Write,
    cli: &CliArgs,
    diagnostics: &[crate::Diagnostic],
) -> miette::Result<()> {
    if diagnostics.is_empty() && !cli.has_explain() {
        return Ok(());
    }
    writeln!(stderr, "{}", summary(&cli.grammar, diagnostics, cli.quiet)).into_diagnostic()?;
    let errors = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.severity() == crate::Severity::Error)
        .count();
    if errors > 0 {
        miette::bail!("failed with {errors} error(s)");
    }
    Ok(())
}

const QUIET_HINT_WARNING_THRESHOLD: usize = 12;

/// The summary line of `diagnostics`, for example
/// `summary: T.g4: 0 errors, 3 warnings (2 G4S192, 1 G4S193)`.
fn summary(grammar: &std::path::Path, diagnostics: &[crate::Diagnostic], quiet: bool) -> String {
    let name = grammar.file_name().map_or_else(
        || grammar.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    );
    let (_, errors) = tally(diagnostics, crate::Severity::Error, "error");
    let (warning_count, warnings) = tally(diagnostics, crate::Severity::Warning, "warning");
    let suffix = if warning_count == 0 {
        ""
    } else if quiet {
        if warning_count == 1 {
            "; --quiet hid the warning"
        } else {
            "; --quiet hid the warnings"
        }
    } else if warning_count > QUIET_HINT_WARNING_THRESHOLD {
        "; pass -q to hide warnings"
    } else {
        ""
    };
    format!("summary: {name}: {errors}, {warnings}{suffix}")
}

/// The number of `severity` diagnostics and its text with the count of each
/// code: `2 warnings (1 G4S192, 1 G4S193)`.
fn tally(
    diagnostics: &[crate::Diagnostic],
    severity: crate::Severity,
    noun: &str,
) -> (usize, String) {
    let mut codes = std::collections::BTreeMap::<&str, usize>::new();
    for diagnostic in diagnostics {
        if diagnostic.severity() == severity {
            *codes.entry(diagnostic.code()).or_default() += 1;
        }
    }
    let total = codes.values().sum::<usize>();
    if codes.is_empty() {
        return (0, format!("0 {noun}s"));
    }
    let plural = if total == 1 { "" } else { "s" };
    let codes = codes
        .iter()
        .map(|(code, count)| format!("{count} {code}"))
        .collect::<Vec<_>>()
        .join(", ");
    (total, format!("{total} {noun}{plural} ({codes})"))
}

/// Runs `--explain` / `--explain-file` / `--explain-batch`.
fn run_explain(
    cli: &CliArgs,
    stdout: &mut impl Write,
    stderr: &mut impl Write,
) -> miette::Result<()> {
    let inline_total = cli
        .explain
        .iter()
        .filter(|input| matches!(input, ExplainInput::Text(_)))
        .count();
    let mut inline_index = 0_usize;
    let delimiter = cli
        .explain_delimiter
        .as_deref()
        .unwrap_or(crate::explain::batch::DEFAULT_DELIMITER);
    let mut cases = Vec::with_capacity(cli.explain.len());
    for source in &cli.explain {
        match source {
            ExplainInput::Text(text) => {
                inline_index += 1;
                let input_name = if inline_total == 1 {
                    "<inline>".to_owned()
                } else {
                    format!("<inline #{inline_index}>")
                };
                cases.push(crate::explain::ExplainCase {
                    input: text.clone(),
                    input_name,
                    start_rule: None,
                });
            }
            ExplainInput::File(path) if path.as_os_str() == "-" => {
                let mut text = String::new();
                std::io::Read::read_to_string(&mut std::io::stdin(), &mut text)
                    .into_diagnostic()
                    .wrap_err("cannot read the --explain-file input from stdin")?;
                cases.push(crate::explain::ExplainCase {
                    input: text,
                    input_name: "<stdin>".to_owned(),
                    start_rule: None,
                });
            }
            ExplainInput::File(path) => {
                let text = std::fs::read_to_string(path)
                    .into_diagnostic()
                    .wrap_err_with(|| format!("cannot read --explain-file {}", path.display()))?;
                cases.push(crate::explain::ExplainCase {
                    input: text,
                    input_name: path.display().to_string(),
                    start_rule: None,
                });
            }
            ExplainInput::Batch(path) if path.as_os_str() == "-" => {
                let mut text = String::new();
                std::io::Read::read_to_string(&mut std::io::stdin(), &mut text)
                    .into_diagnostic()
                    .wrap_err("cannot read the --explain-batch input from stdin")?;
                let parsed = crate::explain::batch::parse_batch(&text, "<stdin>", delimiter)
                    .map_err(|error| miette::miette!("{error}"))?;
                cases.extend(parsed);
            }
            ExplainInput::Batch(path) => {
                let text = std::fs::read_to_string(path)
                    .into_diagnostic()
                    .wrap_err_with(|| format!("cannot read --explain-batch {}", path.display()))?;
                let source_name = path.display().to_string();
                let parsed = crate::explain::batch::parse_batch(&text, &source_name, delimiter)
                    .map_err(|error| miette::miette!("{error}"))?;
                cases.extend(parsed);
            }
        }
    }
    let mut options = crate::OptimizationOptions::new();
    options
        .static_lexer_dfa(cli.static_lexer_dfa)
        .static_parser_dfa(cli.static_parser_dfa)
        .static_dfa_only(cli.static_dfa_only)
        .profile_decisions(cli.profile_decisions)
        .prune_unreachable_rules(cli.prune_unreachable)
        .inline_trivial_rules(cli.inline_trivial)
        .optimize_precedence_ladders(cli.optimize_ladders)
        .strict(cli.strict);
    if let Some(spec) = &cli.dump_dfas {
        options.dump_dfas(spec);
    }
    for entry in &cli.entry_rules {
        options.entry_rule(entry);
    }
    let request = crate::explain::ExplainRequest {
        cases,
        start_rule: cli.start_rule.clone(),
        lexer: cli.lexer.clone(),
        verbose: cli.verbose,
    };
    let output = match crate::explain::explain(&cli.grammar, &cli.lib_dirs, &options, &request) {
        Ok(output) => output,
        Err(error) => return Err(failure(stderr, cli, error, "explain")),
    };
    write_diagnostics(
        stderr,
        &output.diagnostics,
        &output.optimization_messages,
        cli.quiet,
    )?;
    for report in &output.reports {
        write!(stdout, "{report}").into_diagnostic()?;
    }
    finish(stderr, cli, &output.diagnostics)
}

#[cfg(test)]
mod tests {
    use super::{Command, parse_args};

    fn parse_command(args: &[&str]) -> miette::Result<Command> {
        let mut stderr = Vec::new();
        parse_args(
            &args.iter().map(ToString::to_string).collect::<Vec<_>>(),
            &mut stderr,
        )
    }

    fn parse(args: &[&str]) -> miette::Result<super::CliArgs> {
        match parse_command(args)? {
            Command::Run(cli) => Ok(*cli),
            command => panic!("expected a run, got {command:?}"),
        }
    }

    fn run(args: &[&str]) -> String {
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        super::run(
            &args.iter().map(ToString::to_string).collect::<Vec<_>>(),
            &mut stdout,
            &mut stderr,
        )
        .expect("the run succeeds");
        assert!(stderr.is_empty(), "nothing on stderr");
        String::from_utf8(stdout).expect("stdout is UTF-8")
    }

    #[test]
    fn version_flags_print_one_version_line() {
        let expected = format!(
            "dbt-antlr-codegen {}\n",
            env!("DBT_ANTLR_CODEGEN_BUILD_VERSION")
        );
        assert_eq!(run(&["--version"]), expected);
        assert_eq!(run(&["-V", "T.g4"]), expected);
    }

    #[test]
    fn help_starts_with_the_version_line() {
        for flag in ["-h", "-help", "--help"] {
            let help = run(&[flag]);
            let (header, usage) = help.split_once("\n\n").expect("a header line");
            assert_eq!(header, super::VERSION_LINE);
            assert_eq!(usage, super::USAGE);
        }
    }

    #[test]
    fn the_build_version_starts_with_a_release_version() {
        let version = env!("DBT_ANTLR_CODEGEN_BUILD_VERSION");
        let (release, _) = version.split_once('-').unwrap_or((version, ""));
        let parts = release.split('.').collect::<Vec<_>>();
        assert_eq!(parts.len(), 3, "{version}");
        assert!(
            parts
                .iter()
                .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit())),
            "{version}"
        );
    }

    #[test]
    fn an_explain_input_can_look_like_a_flag() {
        let cli =
            parse(&["--static-dfa-only", "--explain", "--version", "T.g4"]).expect("flags parse");
        assert_eq!(
            cli.explain,
            vec![super::ExplainInput::Text("--version".to_owned())]
        );
    }

    #[test]
    fn defaults_match_the_java_tool() {
        let cli = parse(&["T.g4"]).expect("minimal command line parses");
        assert_eq!(cli.grammar, std::path::PathBuf::from("T.g4"));
        assert_eq!(cli.out_dir, std::path::PathBuf::from("."));
        assert!(cli.gen_listener);
        assert!(!cli.gen_visitor);
    }

    #[test]
    fn static_lexer_dfa_flag_parses() {
        let cli = parse(&["--static-lexer-dfa", "T.g4"]).expect("flag parses");
        assert!(cli.static_lexer_dfa);
        let cli = parse(&["T.g4"]).expect("minimal command line parses");
        assert!(!cli.static_lexer_dfa);
    }

    #[test]
    fn static_parser_dfa_and_report_flags_parse() {
        let cli = parse(&["--static-parser-dfa", "T.g4"]).expect("flag parses");
        assert!(cli.static_parser_dfa);
        assert_eq!(cli.dump_dfas, None);
        assert!(!cli.profile_decisions);

        let cli =
            parse(&["--dump-dfas=all", "--profile-decisions", "T.g4"]).expect("report flags parse");
        assert!(cli.profile_decisions);
        assert_eq!(cli.dump_dfas.as_deref(), Some("all"));

        let cli = parse(&["--dump-dfas", "paths,row:2", "T.g4"]).expect("spaced value parses");
        assert_eq!(cli.dump_dfas.as_deref(), Some("paths,row:2"));

        assert!(parse(&["--dump-dfas=", "T.g4"]).is_err());
        assert!(parse(&["T.g4", "--dump-dfas"]).is_err());
    }

    #[test]
    fn static_dfa_only_flag_parses() {
        let cli = parse(&["--static-dfa-only", "T.g4"]).expect("flag parses");
        assert!(cli.static_dfa_only);
        let cli = parse(&["T.g4"]).expect("minimal command line parses");
        assert!(!cli.static_dfa_only);
    }

    #[test]
    fn ffi_flag_parses() {
        let cli = parse(&["T.g4"]).expect("minimal command line parses");
        assert!(!cli.ffi);
        let cli = parse(&["--ffi", "T.g4"]).expect("flag parses");
        assert!(cli.ffi);
    }

    #[test]
    fn python_flags_parse() {
        let cli = parse(&["T.g4"]).expect("minimal command line parses");
        assert!(!cli.python);
        assert_eq!(cli.python_out, None);
        let cli = parse(&["--python", "T.g4"]).expect("flag parses");
        assert!(cli.python);
        assert_eq!(cli.python_out, None);
        let cli = parse(&["--python-out", "py", "T.g4"]).expect("flag parses");
        assert!(cli.python);
        assert_eq!(cli.python_out, Some(std::path::PathBuf::from("py")));
        assert!(parse(&["T.g4", "--python-out"]).is_err());
    }

    #[test]
    fn ffi_client_flags_parse() {
        let cli = parse(&["T.g4"]).expect("minimal command line parses");
        assert!(!cli.ffi_client);
        assert!(!cli.ffi_client_only);
        assert_eq!(cli.ffi_client_out, None);
        let cli = parse(&["--ffi-client", "T.g4"]).expect("flag parses");
        assert!(cli.ffi_client);
        assert!(!cli.ffi_client_only);
        assert_eq!(cli.ffi_client_out, None);
        let cli = parse(&["--ffi-client-out", "rs", "T.g4"]).expect("flag parses");
        assert!(cli.ffi_client);
        assert!(!cli.ffi_client_only);
        assert_eq!(cli.ffi_client_out, Some(std::path::PathBuf::from("rs")));
        let cli = parse(&["--ffi-client-only", "T.g4"]).expect("flag parses");
        assert!(!cli.ffi_client);
        assert!(cli.ffi_client_only);
        assert_eq!(cli.ffi_client_out, None);
        assert!(parse(&["T.g4", "--ffi-client-out"]).is_err());
    }

    #[test]
    fn strict_flag_parses() {
        let cli = parse(&["--strict", "T.g4"]).expect("flag parses");
        assert!(cli.strict);
        let cli = parse(&["T.g4"]).expect("minimal command line parses");
        assert!(!cli.strict);
    }

    #[test]
    fn quiet_flag_and_alias_parse() {
        for flag in ["-q", "--quiet"] {
            let cli = parse(&[flag, "T.g4"]).expect("flag parses");
            assert!(cli.quiet, "{flag} sets quiet");
        }
        let cli = parse(&["T.g4"]).expect("minimal command line parses");
        assert!(!cli.quiet);
    }

    #[test]
    fn verbose_flag_and_alias_parse_and_allow_quiet() {
        for flag in ["-v", "--verbose"] {
            let cli = parse(&[flag, "T.g4"]).expect("flag parses");
            assert!(cli.verbose, "{flag} sets verbose");
        }
        let cli = parse(&["T.g4"]).expect("minimal command line parses");
        assert!(!cli.verbose);
        let cli = parse(&["-q", "-v", "T.g4"]).expect("-q and -v combine");
        assert!(cli.quiet && cli.verbose);
        let cli = parse(&["--quiet", "--verbose", "T.g4"]).expect("--quiet and --verbose combine");
        assert!(cli.quiet && cli.verbose);
    }

    #[test]
    fn quiet_hides_the_ignored_option_warning() {
        let mut stderr = Vec::new();
        let args = ["-Dlanguage=Rust", "T.g4", "-q"].map(str::to_owned);
        parse_args(&args, &mut stderr).expect("-D option parses");
        assert!(stderr.is_empty(), "{}", String::from_utf8_lossy(&stderr));
    }

    #[test]
    fn the_summary_counts_each_code() {
        let diagnostic = |code, severity| {
            crate::Diagnostic::new(
                code,
                severity,
                String::new(),
                std::path::PathBuf::from("dir/T.g4"),
                None,
                None,
            )
        };
        let grammar = std::path::Path::new("dir/T.g4");
        let diagnostics = [
            diagnostic("G4S193", crate::Severity::Warning),
            diagnostic("G4S192", crate::Severity::Warning),
            diagnostic("G4S192", crate::Severity::Warning),
        ];
        assert_eq!(
            super::summary(grammar, &diagnostics, false),
            "summary: T.g4: 0 errors, 3 warnings (2 G4S192, 1 G4S193)"
        );
        assert_eq!(
            super::summary(grammar, &diagnostics, true),
            "summary: T.g4: 0 errors, 3 warnings (2 G4S192, 1 G4S193); --quiet hid the warnings"
        );
        let dozen = (0..12)
            .map(|_| diagnostic("G4S192", crate::Severity::Warning))
            .collect::<Vec<_>>();
        assert_eq!(
            super::summary(grammar, &dozen, false),
            "summary: T.g4: 0 errors, 12 warnings (12 G4S192)"
        );
        let bakers_dozen = (0..13)
            .map(|_| diagnostic("G4S192", crate::Severity::Warning))
            .collect::<Vec<_>>();
        assert_eq!(
            super::summary(grammar, &bakers_dozen, false),
            "summary: T.g4: 0 errors, 13 warnings (13 G4S192); pass -q to hide warnings"
        );
        assert_eq!(
            super::summary(grammar, &bakers_dozen, true),
            "summary: T.g4: 0 errors, 13 warnings (13 G4S192); --quiet hid the warnings"
        );
        let diagnostics = [diagnostic("G4S190", crate::Severity::Error)];
        assert_eq!(
            super::summary(grammar, &diagnostics, true),
            "summary: T.g4: 1 error (1 G4S190), 0 warnings"
        );
    }

    #[test]
    fn report_only_and_aliases_parse() {
        for flag in ["-n", "--dry-run", "--report-only"] {
            let cli = parse(&[flag, "--static-lexer-dfa", "T.g4"]).expect("flag parses");
            assert!(cli.report_only, "{flag} sets report_only");
            assert!(cli.static_lexer_dfa);
        }
    }

    #[test]
    fn repeatable_lib_dirs() {
        let cli =
            parse(&["-lib", "a", "-lib", "b", "-visitor", "T.g4"]).expect("repeated -lib parses");
        assert_eq!(
            cli.lib_dirs,
            vec![std::path::PathBuf::from("a"), std::path::PathBuf::from("b")]
        );
        assert!(cli.gen_visitor);
    }

    #[test]
    fn define_options_are_ignored_with_a_warning() {
        let mut stderr = Vec::new();
        let args = vec!["-Dlanguage=Rust".to_owned(), "T.g4".to_owned()];
        let command = parse_args(&args, &mut stderr).expect("-D option parses");
        assert!(
            matches!(&command, Command::Run(cli) if cli.grammar == std::path::Path::new("T.g4")),
            "{command:?}"
        );
        let warning = String::from_utf8(stderr).expect("warning is utf-8");
        assert!(warning.contains("ignoring option -Dlanguage=Rust"));
    }

    #[test]
    fn explain_flags_parse() {
        let cli = parse(&[
            "--static-dfa-only",
            "--explain",
            "a b",
            "--start-rule",
            "prog",
            "--lexer",
            "L.g4",
            "T.g4",
        ])
        .expect("explain flags parse");
        assert_eq!(
            cli.explain,
            vec![super::ExplainInput::Text("a b".to_owned())]
        );
        assert_eq!(cli.start_rule.as_deref(), Some("prog"));
        assert_eq!(cli.lexer, Some(std::path::PathBuf::from("L.g4")));

        let cli = parse(&["--explain-file", "-", "T.g4"]).expect("explain file parses");
        assert_eq!(
            cli.explain,
            vec![super::ExplainInput::File(std::path::PathBuf::from("-"))]
        );

        let cli = parse(&[
            "--explain",
            "a",
            "--explain-file",
            "f",
            "--explain",
            "b",
            "T.g4",
        ])
        .expect("multiple explain inputs parse in order");
        assert_eq!(
            cli.explain,
            vec![
                super::ExplainInput::Text("a".to_owned()),
                super::ExplainInput::File(std::path::PathBuf::from("f")),
                super::ExplainInput::Text("b".to_owned()),
            ]
        );
        let cli = parse(&[
            "--explain-batch",
            "cases.txt",
            "--explain-delimiter",
            "===",
            "T.g4",
        ])
        .expect("explain batch parses");
        assert_eq!(
            cli.explain,
            vec![super::ExplainInput::Batch(std::path::PathBuf::from(
                "cases.txt"
            ))]
        );
        assert_eq!(cli.explain_delimiter.as_deref(), Some("==="));

        let cli = parse(&[
            "--explain-batch",
            "cases.txt",
            "--explain-delimiter=###",
            "T.g4",
        ])
        .expect("explain batch with = delimiter parses");
        assert_eq!(cli.explain_delimiter.as_deref(), Some("###"));
    }

    #[test]
    fn explain_flags_are_checked() {
        assert!(parse(&["--explain-file", "-", "--explain-file", "-", "T.g4"]).is_err());
        assert!(parse(&["--explain-file", "-", "--explain-batch", "-", "T.g4"]).is_err());
        assert!(parse(&["--explain-batch", "-", "--explain-batch", "-", "T.g4"]).is_err());
        assert!(parse(&["--explain-delimiter", "===", "T.g4"]).is_err());
        assert!(parse(&["--explain", "a", "--explain-delimiter", "===", "T.g4"]).is_err());
        assert!(parse(&["--explain-batch", "f", "--explain-delimiter=", "T.g4"]).is_err());
        assert!(parse(&["--explain-batch", "f", "--explain-delimiter", "a b", "T.g4"]).is_err());
        assert!(
            parse(&[
                "--explain-batch",
                "f",
                "--explain-delimiter",
                "===",
                "--explain-delimiter",
                "###",
                "T.g4",
            ])
            .is_err()
        );
        assert!(
            parse(&[
                "--explain",
                "a",
                "--start-rule",
                "x",
                "--start-rule",
                "y",
                "T.g4"
            ])
            .is_err()
        );
        assert!(
            parse(&[
                "--explain",
                "a",
                "--lexer",
                "A.g4",
                "--lexer",
                "B.g4",
                "T.g4"
            ])
            .is_err()
        );
        assert!(parse(&["--start-rule", "x", "T.g4"]).is_err());
        assert!(parse(&["--lexer", "L.g4", "T.g4"]).is_err());
        assert!(parse(&["T.g4", "--explain"]).is_err());
    }

    #[test]
    fn missing_grammar_is_an_error() {
        assert!(parse(&["-visitor"]).is_err());
    }

    #[test]
    fn missing_option_value_is_an_error() {
        assert!(parse(&["-o"]).is_err());
        assert!(parse(&["T.g4", "-lib"]).is_err());
    }
}
