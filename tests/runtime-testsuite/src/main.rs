// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Konstantin Vyatkin
#![allow(clippy::print_stderr, clippy::print_stdout)]

use std::collections::HashSet;
use std::env;
use std::ffi::OsStr;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

mod custom_descriptors;

/// Test case tree, organized as (`<Group>/<Name>.txt`).
const CASES_DIR: &str = "tests/runtime-testsuite/cases";
/// Test cases originally seeded from upstream Antlr, kept separate for
/// historical reference.
const VENDORED_CORPUS: &str = "tests/runtime-testsuite/corpus";
const RUNTIME_PACKAGE: &str = "dbt-antlr-runtime";
/// Cargo target name of the runtime lib: hyphens of [`RUNTIME_PACKAGE`] become
/// underscores, and the build messages report targets, not packages.
const RUNTIME_CRATE: &str = "dbt_antlr_runtime";
/// A limit so one pathological case cannot stall the whole sweep.
const RUN_TIMEOUT: Duration = Duration::from_secs(300);
const WASM32_WASIP1_TARGET: &str = "wasm32-wasip1";
const WASM32_WASIP1_RUNNER_ENV: &str = "CARGO_TARGET_WASM32_WASIP1_RUNNER";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse()?;
    if args.work_dir.exists() && !args.keep {
        fs::remove_dir_all(&args.work_dir)?;
    }
    fs::create_dir_all(&args.work_dir)?;

    let descriptors = load_descriptors(&args)?;
    let roots = args.descriptor_roots();
    ensure_descriptors_loaded(&descriptors, &roots)?;
    let mut summary = Summary::default();
    if args.static_dfa_only {
        println!("mode: static-dfa-only (generating every case with --static-dfa-only)");
    } else {
        if args.static_lexer_dfa {
            println!("mode: static-lexer-dfa (generating every case with --static-lexer-dfa)");
        }
        if args.static_parser_dfa {
            println!("mode: static-parser-dfa (generating every case with --static-parser-dfa)");
        }
    }
    if args.bless {
        println!("mode: bless (updating baselines in place)");
    }
    if let Some(runner) = &args.wasi_runner {
        println!(
            "mode: wasm32-wasip1 (cross-compiling cases for {WASM32_WASIP1_TARGET}, runner: {})",
            runner.join(" ")
        );
    }
    // Skips are classified up front (in descriptor order) so workers only see
    // runnable cases; `--limit` counts runnable cases and stops classification
    // there.
    let mut runnable = Vec::new();
    for descriptor in descriptors {
        if let Some(reason) = skip_reason(
            &descriptor,
            args.uses_static_lexer(),
            args.uses_static_parser(),
            args.static_dfa_only,
        ) {
            summary.skipped += 1;
            println!("skip {}: {reason}", descriptor.id());
            continue;
        }
        runnable.push(descriptor);
        if args.limit.is_some_and(|limit| runnable.len() >= limit) {
            break;
        }
    }
    summary.ran = runnable.len();

    let context = SweepContext::prepare(&args)?;
    let (passed, blessed, failures) = run_cases(&args, &context, &runnable);
    summary.passed = passed;
    summary.blessed = blessed;
    summary.failed = failures.total();

    if args.bless {
        println!(
            "summary: {} passed, {} blessed, {} failed, {} skipped, {} run",
            summary.passed, summary.blessed, summary.failed, summary.skipped, summary.ran
        );
    } else {
        println!(
            "summary: {} passed, {} failed, {} skipped, {} run",
            summary.passed, summary.failed, summary.skipped, summary.ran
        );
    }
    if summary.failed > 0 {
        println!("failures: {failures}");
    }

    if summary.failed == 0 {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "{} runtime-testsuite case(s) failed",
            summary.failed
        ))
        .into())
    }
}

/// Runs the runnable descriptors on a worker pool. Cases are fully
/// independent: each generates, compiles (against the read-only prebuilt
/// runtime rlib), and executes in its own case directory.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RunOutcome {
    Passed,
    Blessed,
}

fn run_cases(
    args: &Args,
    context: &SweepContext<'_>,
    runnable: &[Descriptor],
) -> (usize, usize, Failures) {
    let jobs = args.jobs.clamp(1, runnable.len().max(1));
    let next = AtomicUsize::new(0);
    let tally = Mutex::new((0_usize, 0_usize, Failures::default()));
    std::thread::scope(|scope| {
        for _ in 0..jobs {
            let next = &next;
            let tally = &tally;
            scope.spawn(move || {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(descriptor) = runnable.get(index) else {
                        break;
                    };
                    let outcome = run_case(args, context, descriptor);
                    let mut tally = tally.lock().expect("result tally lock");
                    match outcome {
                        Ok(RunOutcome::Passed) => tally.0 += 1,
                        Ok(RunOutcome::Blessed) => tally.1 += 1,
                        Err(category) => tally.2.add(category),
                    }
                }
            });
        }
    });
    let tally = tally.lock().expect("result tally lock");
    (tally.0, tally.1, tally.2.clone())
}

fn run_case(
    args: &Args,
    context: &SweepContext<'_>,
    descriptor: &Descriptor,
) -> Result<RunOutcome, Category> {
    match run_descriptor(args, context, descriptor) {
        Ok(outcome) => {
            match outcome {
                RunOutcome::Passed => println!("PASS {}", descriptor.id()),
                RunOutcome::Blessed => println!("BLESS {}", descriptor.id()),
            }
            if let Err(error) = remove_descriptor_work_dir(args, descriptor) {
                eprintln!("warning: could not clean {}: {error}", descriptor.id());
            }
            Ok(outcome)
        }
        Err(failure) => {
            println!(
                "{} {}: {}",
                failure.category,
                descriptor.id(),
                failure.headline()
            );
            let detail = failure.detail_lines(20);
            if !detail.is_empty() {
                println!("{detail}");
            }
            if let Err(error) = failure.persist(args, descriptor) {
                eprintln!("warning: could not record {}: {error}", descriptor.id());
            }
            Err(failure.category)
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Category {
    ToolFail,
    CompileFail,
    MissingBaseline,
    RunDiffOutput,
    RunDiffErrors,
    RunCrash,
}

impl Category {
    const fn as_str(self) -> &'static str {
        match self {
            Self::ToolFail => "TOOL-FAIL",
            Self::CompileFail => "COMPILE-FAIL",
            Self::MissingBaseline => "MISSING-BASELINE",
            Self::RunDiffOutput => "RUN-DIFF-OUTPUT",
            Self::RunDiffErrors => "RUN-DIFF-ERRORS",
            Self::RunCrash => "RUN-CRASH",
        }
    }

    const ALL: [Self; 6] = [
        Self::ToolFail,
        Self::CompileFail,
        Self::MissingBaseline,
        Self::RunDiffOutput,
        Self::RunDiffErrors,
        Self::RunCrash,
    ];
}

impl std::fmt::Display for Category {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One failed case: the category plus a multi-line human-readable detail.
#[derive(Debug)]
struct Failure {
    category: Category,
    detail: String,
}

impl Failure {
    fn new(category: Category, detail: impl Into<String>) -> Self {
        Self {
            category,
            detail: detail.into(),
        }
    }

    fn headline(&self) -> String {
        self.detail
            .lines()
            .find(|line| !line.trim().is_empty())
            .unwrap_or("(no detail)")
            .trim()
            .chars()
            .take(200)
            .collect()
    }

    fn detail_lines(&self, limit: usize) -> String {
        self.detail
            .lines()
            .take(limit)
            .map(|line| format!("  {line}"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Records the failure detail next to the preserved case artifacts.
    fn persist(&self, args: &Args, descriptor: &Descriptor) -> io::Result<()> {
        let dir = descriptor_work_dir(args, descriptor);
        fs::create_dir_all(&dir)?;
        fs::write(
            dir.join("failure.txt"),
            format!("{} {}\n{}", self.category, descriptor.id(), self.detail),
        )
    }
}

/// Per-category failure counts for the sweep summary.
#[derive(Clone, Debug, Default)]
struct Failures {
    counts: [usize; Category::ALL.len()],
}

impl Failures {
    fn add(&mut self, category: Category) {
        let index = Category::ALL
            .iter()
            .position(|candidate| *candidate == category)
            .expect("every category has a slot");
        self.counts[index] += 1;
    }

    fn total(&self) -> usize {
        self.counts.iter().sum()
    }
}

impl std::fmt::Display for Failures {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut parts = Vec::new();
        for (index, category) in Category::ALL.iter().enumerate() {
            if self.counts[index] > 0 {
                parts.push(format!("{}={}", category.as_str(), self.counts[index]));
            }
        }
        f.write_str(&parts.join(" "))
    }
}

/// Per-sweep artifacts prepared once so per-case work stays minimal: the
/// prebuilt `dbt-antlr` executable and the prebuilt `dbt-antlr-runtime` runtime
/// that every case compiles against.
struct SweepContext<'a> {
    args: &'a Args,
    generator: PathBuf,
    runtime: RuntimeArtifact,
}

impl<'a> SweepContext<'a> {
    fn prepare(args: &'a Args) -> io::Result<Self> {
        if let Some(runner) = &args.wasi_runner {
            verify_wasi_runner(runner)?;
        }
        let generator = prebuild_generator(args)?;
        let runtime = prebuild_runtime(args)?;
        Ok(Self {
            args,
            generator,
            runtime,
        })
    }
}

/// Builds `dbt-antlr-codegen` once and resolves its executable path from
/// cargo's JSON messages, honoring any `CARGO_TARGET_DIR` redirection.
fn prebuild_generator(args: &Args) -> io::Result<PathBuf> {
    let output = run_output(
        Command::new("cargo")
            .arg("build")
            .arg("--manifest-path")
            .arg(args.workspace_root.join("Cargo.toml"))
            .arg("-p")
            .arg("dbt-antlr-codegen")
            .arg("--bin")
            .arg("dbt-antlr-codegen")
            .arg("--message-format=json"),
    )?;
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "dbt-antlr-codegen build failed\nstderr:\n{}",
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout
        .lines()
        .filter(|line| line.contains("\"reason\":\"compiler-artifact\""))
        .filter(|line| json_string_value(line, "name").as_deref() == Some("dbt-antlr-codegen"))
        .filter_map(|line| json_string_value(line, "executable"))
        .map(PathBuf::from)
        .next_back()
        .ok_or_else(|| io::Error::other("cargo did not report the dbt-antlr executable"))
}

/// Builds the `dbt-antlr-runtime` runtime once and locates its rlib from
/// cargo's JSON artifact messages, honoring any `CARGO_TARGET_DIR`
/// redirection.
///
/// This same build can be shared by different sweep modes.
fn prebuild_runtime(args: &Args) -> io::Result<RuntimeArtifact> {
    let mut command = Command::new("cargo");
    command
        .arg("build")
        .arg("--manifest-path")
        .arg(args.workspace_root.join("Cargo.toml"))
        .arg("-p")
        .arg(RUNTIME_PACKAGE)
        .arg("--message-format=json");
    if args.wasm32_wasip1 {
        command.arg("--target").arg(WASM32_WASIP1_TARGET);
    }
    let output = run_output(&mut command)?;
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "{RUNTIME_PACKAGE} build failed\nstderr:\n{}",
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    parse_runtime_artifact(&stdout).ok_or_else(|| {
        io::Error::other(format!(
            "cargo reported no {RUNTIME_CRATE} rlib in its build messages"
        ))
    })
}

/// The runtime rlib the cases link, plus every directory holding an artifact
/// rustc must resolve while linking it.
struct RuntimeArtifact {
    rlib: PathBuf,
    /// Passed to rustc as `-L dependency=`, one entry per directory cargo
    /// reported. Cargo keeps dependency artifacts out of `target/<profile>`:
    /// each unit's rlib lands in its own `build/<crate>/<hash>/out` directory,
    /// so the search path is harvested from the build messages instead of
    /// assumed to be the single `target/<profile>/deps`.
    search_dirs: Vec<PathBuf>,
}

/// Resolves the runtime artifact from one `cargo build --message-format=json`
/// transcript, or `None` when cargo reported no runtime rlib.
fn parse_runtime_artifact(messages: &str) -> Option<RuntimeArtifact> {
    let mut rlib = None;
    let mut search_dirs: Vec<PathBuf> = Vec::new();
    for line in messages.lines() {
        if !line.contains("\"reason\":\"compiler-artifact\"") {
            continue;
        }
        let filenames: Vec<PathBuf> = json_array_strings(line, "filenames")
            .into_iter()
            .map(PathBuf::from)
            .collect();
        if json_string_value(line, "name").as_deref() == Some(RUNTIME_CRATE)
            && let Some(found) = filenames.iter().find(|path| is_rlib(path))
        {
            rlib = Some(found.clone());
        }
        for dir in filenames.iter().filter_map(|path| path.parent()) {
            if !search_dirs.iter().any(|seen| seen.as_path() == dir) {
                search_dirs.push(dir.to_path_buf());
            }
        }
    }
    Some(RuntimeArtifact {
        rlib: rlib?,
        search_dirs,
    })
}

fn is_rlib(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("rlib"))
}

/// Decodes every string element of the JSON array value of `key` from one
/// cargo message line (an artifact's `filenames` lists its rlib first, then
/// the rmeta).
///
/// A raw byte slice between quotes would keep JSON escapes — Windows path
/// separators arrive as `\\` — so the values are properly unescaped here. A
/// hand-rolled decoder is deliberate: the harness stays dependency-light
/// rather than carrying `serde_json` for a few build messages.
fn json_array_strings(line: &str, key: &str) -> Vec<String> {
    let marker = format!("\"{key}\":[");
    let Some(mut rest) = line
        .find(&marker)
        .map(|start| &line[start + marker.len()..])
    else {
        return Vec::new();
    };
    let mut values = Vec::new();
    loop {
        rest = rest.trim_start_matches([' ', ',']);
        if !rest.starts_with('"') {
            return values;
        }
        let body = &rest[1..];
        let Some(end) = string_end(body) else {
            return values;
        };
        let Some(value) = decode_json_string(&body[..=end]) else {
            return values;
        };
        values.push(value);
        rest = &body[end + 1..];
    }
}

/// Byte index of the first unescaped quote in `text`.
fn string_end(text: &str) -> Option<usize> {
    let mut chars = text.char_indices();
    while let Some((index, ch)) = chars.next() {
        match ch {
            '\\' => {
                chars.next();
            }
            '"' => return Some(index),
            _ => {}
        }
    }
    None
}

fn json_string_value(line: &str, key: &str) -> Option<String> {
    let marker = format!("\"{key}\":\"");
    let start = line.find(&marker)? + marker.len();
    decode_json_string(&line[start..])
}

fn decode_json_string(text: &str) -> Option<String> {
    let mut value = String::new();
    let mut chars = text.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => return Some(value),
            '\\' => match chars.next()? {
                'u' => {
                    let code: String = (&mut chars).take(4).collect();
                    value.push(char::from_u32(u32::from_str_radix(&code, 16).ok()?)?);
                }
                'n' => value.push('\n'),
                't' => value.push('\t'),
                'r' => value.push('\r'),
                'b' => value.push('\u{0008}'),
                'f' => value.push('\u{000C}'),
                other => value.push(other),
            },
            other => value.push(other),
        }
    }
    None
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum SweepMode {
    FullLl,
    StaticParserDfa,
    StaticDfaOnly,
}

#[derive(Debug)]
struct Args {
    workspace_root: PathBuf,
    work_dir: PathBuf,
    corpus: Option<PathBuf>,
    cases: PathBuf,
    group: Option<String>,
    case_name: Option<String>,
    limit: Option<usize>,
    keep: bool,
    bless: bool,
    jobs: usize,
    static_lexer_dfa: bool,
    static_parser_dfa: bool,
    static_dfa_only: bool,
    wasm32_wasip1: bool,
    wasi_runner: Option<Vec<String>>,
}

impl Args {
    const fn sweep_mode(&self) -> SweepMode {
        if self.static_dfa_only {
            SweepMode::StaticDfaOnly
        } else if self.static_parser_dfa {
            SweepMode::StaticParserDfa
        } else {
            SweepMode::FullLl
        }
    }

    const fn uses_static_lexer(&self) -> bool {
        self.static_lexer_dfa || self.static_dfa_only
    }

    const fn uses_static_parser(&self) -> bool {
        self.static_parser_dfa || self.static_dfa_only
    }

    fn descriptor_roots(&self) -> Vec<&Path> {
        let mut roots = Vec::with_capacity(2);
        if let Some(corpus) = &self.corpus {
            roots.push(corpus.as_path());
        }
        roots.push(self.cases.as_path());
        roots
    }

    fn parse() -> Result<Self, String> {
        Self::parse_from(env::args().skip(1))
    }

    fn parse_from(args: impl IntoIterator<Item = String>) -> Result<Self, String> {
        let mut workspace_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .expect("testsuite package should live below the workspace root")
            .to_path_buf();
        let mut work_dir = None;
        let mut corpus = None;
        let mut no_corpus = false;
        let mut cases = None;
        let mut group = None;
        let mut case_name = None;
        let mut limit = None;
        let mut keep = false;
        let mut bless = false;
        let mut jobs = None;
        let mut static_lexer_dfa = false;
        let mut static_parser_dfa = false;
        let mut static_dfa_only = false;
        let mut wasm32_wasip1 = false;
        let mut wasi_runner = None;

        let mut iter = args.into_iter();
        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "--workspace-root" => {
                    workspace_root = PathBuf::from(next_arg(&mut iter, &arg)?);
                }
                "--work-dir" => {
                    work_dir = Some(PathBuf::from(next_arg(&mut iter, "--work-dir")?));
                }
                "--corpus" => corpus = Some(PathBuf::from(next_arg(&mut iter, "--corpus")?)),
                "--no-corpus" => no_corpus = true,
                "--cases" => cases = Some(PathBuf::from(next_arg(&mut iter, "--cases")?)),
                "--group" => group = Some(next_arg(&mut iter, "--group")?),
                "--case" => {
                    let value = next_arg(&mut iter, "--case")?;
                    if let Some((case_group, name)) = value.split_once('/') {
                        group = Some(case_group.to_owned());
                        case_name = Some(name.to_owned());
                    } else {
                        case_name = Some(value);
                    }
                }
                "--limit" => {
                    let value = next_arg(&mut iter, "--limit")?;
                    limit = Some(
                        value
                            .parse::<usize>()
                            .map_err(|error| format!("invalid --limit {value:?}: {error}"))?,
                    );
                }
                "--keep" => keep = true,
                "--bless" => bless = true,
                "--jobs" => {
                    let value = next_arg(&mut iter, "--jobs")?;
                    jobs = Some(
                        value
                            .parse::<usize>()
                            .ok()
                            .filter(|jobs| *jobs > 0)
                            .ok_or_else(|| format!("invalid --jobs {value:?}"))?,
                    );
                }
                "--static-lexer-dfa" => static_lexer_dfa = true,
                "--static-parser-dfa" => static_parser_dfa = true,
                "--static-dfa-only" => static_dfa_only = true,
                "--wasm32-wasip1" | "--wasm" => wasm32_wasip1 = true,
                "--wasi-runner" => {
                    wasi_runner = Some(next_arg(&mut iter, "--wasi-runner")?);
                }
                "--help" | "-h" => return Err(usage()),
                other => return Err(format!("unknown argument {other}\n\n{}", usage())),
            }
        }

        if no_corpus && corpus.is_some() {
            return Err(format!(
                "--corpus and --no-corpus cannot be used together\n\n{}",
                usage()
            ));
        }

        let current_dir = env::current_dir().map_err(|error| error.to_string())?;
        let workspace_root = absolutize(&current_dir, workspace_root);
        let corpus = (!no_corpus).then(|| {
            absolutize(
                &current_dir,
                corpus.unwrap_or_else(|| workspace_root.join(VENDORED_CORPUS)),
            )
        });
        let cases = absolutize(
            &current_dir,
            cases.unwrap_or_else(|| workspace_root.join(CASES_DIR)),
        );

        if !wasm32_wasip1 && wasi_runner.is_some() {
            return Err(format!(
                "--wasi-runner requires --wasm32-wasip1\n\n{}",
                usage()
            ));
        }
        let wasi_runner = if wasm32_wasip1 {
            let env_runner = env::var(WASM32_WASIP1_RUNNER_ENV).ok();
            Some(resolve_wasi_runner(
                wasi_runner.as_deref(),
                env_runner.as_deref(),
            )?)
        } else {
            None
        };

        let work_dir = absolutize(
            &current_dir,
            work_dir.unwrap_or_else(|| {
                let mut name = if static_dfa_only {
                    "dbt-antlr-runtime-testsuite-static-dfa-only"
                } else {
                    match (static_lexer_dfa, static_parser_dfa) {
                        (true, true) => "dbt-antlr-runtime-testsuite-static-both-dfa",
                        (true, false) => "dbt-antlr-runtime-testsuite-static-lexer-dfa",
                        (false, true) => "dbt-antlr-runtime-testsuite-static-parser-dfa",
                        (false, false) => "dbt-antlr-runtime-testsuite",
                    }
                }
                .to_owned();
                if wasm32_wasip1 {
                    name.push_str("-wasm32-wasip1");
                }
                env::temp_dir().join(name)
            }),
        );
        let jobs = jobs.unwrap_or_else(|| {
            std::thread::available_parallelism().map_or(1, |cores| cores.get().min(8))
        });
        Ok(Self {
            workspace_root,
            work_dir,
            corpus,
            cases,
            group,
            case_name,
            limit,
            keep,
            bless,
            jobs,
            static_lexer_dfa,
            static_parser_dfa,
            static_dfa_only,
            wasm32_wasip1,
            wasi_runner,
        })
    }
}

fn next_arg(iter: &mut impl Iterator<Item = String>, flag: &str) -> Result<String, String> {
    iter.next()
        .ok_or_else(|| format!("{flag} requires a value\n\n{}", usage()))
}

fn absolutize(base: &Path, path: PathBuf) -> PathBuf {
    if path.is_absolute() {
        path
    } else {
        base.join(path)
    }
}

fn resolve_wasi_runner(
    explicit: Option<&str>,
    env_value: Option<&str>,
) -> Result<Vec<String>, String> {
    let raw = explicit
        .or_else(|| env_value.filter(|value| !value.trim().is_empty()))
        .unwrap_or("wasmtime");
    let mut parts: Vec<String> = raw.split_whitespace().map(str::to_owned).collect();
    if parts.is_empty() {
        return Err(format!("--wasi-runner must not be empty\n\n{}", usage()));
    }
    let is_wasmtime = Path::new(&parts[0])
        .file_stem()
        .and_then(OsStr::to_str)
        .is_some_and(|stem| stem.eq_ignore_ascii_case("wasmtime"));
    let has_dir_flag = parts[1..]
        .iter()
        .any(|arg| arg == "--dir" || arg.starts_with("--dir="));
    if is_wasmtime && !has_dir_flag {
        parts.push("--dir".to_owned());
        parts.push(".".to_owned());
    }
    Ok(parts)
}

fn verify_wasi_runner(runner: &[String]) -> io::Result<()> {
    let program = Path::new(&runner[0]);
    if program_exists(program) {
        return Ok(());
    }
    Err(io::Error::new(
        io::ErrorKind::NotFound,
        format!(
            "WASI runner `{}` not found (install wasmtime, pass --wasi-runner CMD, or set {WASM32_WASIP1_RUNNER_ENV})",
            program.display()
        ),
    ))
}

fn program_exists(program: &Path) -> bool {
    if program.components().count() > 1 {
        return program.is_file();
    }
    let Some(path_var) = env::var_os("PATH") else {
        return false;
    };
    env::split_paths(&path_var).any(|dir| {
        let candidate = dir.join(program);
        candidate.is_file()
            || (!env::consts::EXE_EXTENSION.is_empty()
                && candidate
                    .with_extension(env::consts::EXE_EXTENSION)
                    .is_file())
    })
}

fn usage() -> String {
    concat!(
        "usage: runtime-testsuite [--corpus PATH | --no-corpus] [--cases PATH] ",
        "[--case Group/Name] [--group Group] [--limit N] [--jobs N] [--keep] [--bless] ",
        "[--work-dir PATH] [--static-lexer-dfa] [--static-parser-dfa] [--static-dfa-only] ",
        "[--wasm32-wasip1] [--wasi-runner CMD] [--workspace-root PATH]\n\n",
        "Defaults: corpus tests/runtime-testsuite/corpus (see corpus/README.md), ",
        "cases tests/runtime-testsuite/cases (see cases/README.md); ",
        "work dir $TMPDIR/dbt-antlr-runtime-testsuite, keyed per mode; --jobs min(cores, 8)\n\n",
        "--static-lexer-dfa generates each case with static lexer DFA tables.\n",
        "--static-parser-dfa generates each case with static parser SLL DFA tables and inherits ",
        "full-LL baselines unless a documented [output.static-parser-dfa]/[errors.static-parser-dfa] ",
        "override is present.\n",
        "--static-dfa-only generates each case with --static-dfa-only (static lexer and parser tables, ",
        "no adaptive fallback) and requires explicit [output.static-dfa-only]/[errors.static-dfa-only] ",
        "baselines.\n",
        "--bless runs the selected cases and writes or updates baseline sections in place.\n\n",
        "--wasm32-wasip1 cross-compiles dbt-antlr-runtime and every case binary for wasm32-wasip1 ",
        "and executes each .wasm module through --wasi-runner (default: ",
        "CARGO_TARGET_WASM32_WASIP1_RUNNER, or `wasmtime --dir .`).",
    )
    .to_owned()
}

#[derive(Debug, Default)]
struct Summary {
    ran: usize,
    passed: usize,
    blessed: usize,
    failed: usize,
    skipped: usize,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct ModeBaseline {
    pub(crate) output: Option<String>,
    pub(crate) errors: Option<String>,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct RunCase {
    pub(crate) input: String,
    pub(crate) output: String,
    pub(crate) errors: String,
    pub(crate) static_parser_dfa: ModeBaseline,
    pub(crate) static_dfa_only: ModeBaseline,
}

#[derive(Clone, Debug)]
pub(crate) struct Descriptor {
    pub(crate) group: String,
    pub(crate) name: String,
    pub(crate) source_path: Option<PathBuf>,
    pub(crate) test_type: String,
    pub(crate) grammar_name: String,
    pub(crate) grammar: String,
    pub(crate) start_rule: String,
    pub(crate) runs: Vec<RunCase>,
    pub(crate) flags: String,
    pub(crate) has_notes: bool,
    pub(crate) skip: Option<String>,
    pub(crate) skip_static_parser_dfa: Option<String>,
    pub(crate) skip_static_dfa_only: Option<String>,
    pub(crate) slave_grammars: Vec<String>,
}

impl Descriptor {
    fn id(&self) -> String {
        format!("{}/{}", self.group, self.name)
    }

    fn is_parser(&self) -> bool {
        matches!(self.test_type.as_str(), "Parser" | "CompositeParser")
    }

    fn flag_lines(&self) -> impl Iterator<Item = &str> {
        self.flags
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
    }

    fn show_dfa(&self) -> bool {
        self.flag_lines().any(|flag| flag == "showDFA")
    }

    fn show_diagnostic_errors(&self) -> bool {
        self.flag_lines().any(|flag| flag == "showDiagnosticErrors")
    }

    fn trace_atn(&self) -> bool {
        self.flag_lines().any(|flag| flag == "traceATN")
    }

    fn print_tree(&self) -> bool {
        self.flag_lines().any(|flag| flag == "printTree")
    }

    fn has_explicit_prediction_mode(&self) -> bool {
        self.flag_lines()
            .any(|flag| flag.starts_with("predictionMode="))
    }

    fn prediction_mode(&self) -> String {
        self.flag_lines()
            .find_map(|flag| flag.strip_prefix("predictionMode="))
            .unwrap_or("LL")
            .to_owned()
    }
}

fn load_descriptors(args: &Args) -> io::Result<Vec<Descriptor>> {
    let roots = args.descriptor_roots();
    load_descriptors_from_roots(
        &roots,
        &args.workspace_root,
        args.group.as_deref(),
        args.case_name.as_deref(),
        true,
    )
}

fn load_descriptors_from_roots(
    roots: &[&Path],
    workspace_root: &Path,
    group_filter: Option<&str>,
    case_filter: Option<&str>,
    include_custom: bool,
) -> io::Result<Vec<Descriptor>> {
    let mut descriptors = Vec::new();
    for root in roots {
        load_descriptors_from_dir(
            root,
            workspace_root,
            group_filter,
            case_filter,
            &mut descriptors,
        )?;
    }
    if include_custom {
        descriptors.extend(custom_descriptors::custom_descriptors().into_iter().filter(
            |descriptor| {
                group_filter.is_none_or(|wanted| wanted == descriptor.group)
                    && case_filter.is_none_or(|wanted| wanted == descriptor.name)
            },
        ));
    }
    let mut seen = HashSet::with_capacity(descriptors.len());
    for descriptor in &descriptors {
        let id = descriptor.id();
        if !seen.insert(id.clone()) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("duplicate runtime-testsuite descriptor id {id:?}"),
            ));
        }
    }
    Ok(descriptors)
}

fn load_descriptors_from_dir(
    root: &Path,
    workspace_root: &Path,
    group_filter: Option<&str>,
    case_filter: Option<&str>,
    descriptors: &mut Vec<Descriptor>,
) -> io::Result<()> {
    let mut group_dirs = sorted_children(root)?;
    group_dirs.retain(|entry| entry.path.is_dir());
    for group_dir in group_dirs {
        let group = group_dir.name;
        if group_filter.is_some_and(|wanted| wanted != group) {
            continue;
        }

        let mut files = sorted_children(&group_dir.path)?;
        files.retain(|entry| entry.path.extension() == Some(OsStr::new("txt")));
        for file in files {
            let name = file.name.trim_end_matches(".txt").to_owned();
            if case_filter.is_some_and(|wanted| wanted != name) {
                continue;
            }
            let text = fs::read_to_string(&file.path)?;
            let mut descriptor = parse_descriptor(group.clone(), name, &text, workspace_root)
                .map_err(|error| {
                    io::Error::new(error.kind(), format!("{}: {error}", file.path.display()))
                })?;
            descriptor.source_path = Some(file.path);
            descriptors.push(descriptor);
        }
    }
    Ok(())
}

fn ensure_descriptors_loaded(descriptors: &[Descriptor], roots: &[&Path]) -> io::Result<()> {
    if descriptors.is_empty() {
        let searched = roots
            .iter()
            .map(|root| root.display().to_string())
            .collect::<Vec<_>>()
            .join(" and ");
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "no runtime-testsuite descriptors selected under {searched}; \
                 the checkout may be incomplete or the requested filters matched no cases"
            ),
        ));
    }
    Ok(())
}

#[derive(Debug)]
struct DirEntryInfo {
    name: String,
    path: PathBuf,
}

fn sorted_children(path: &Path) -> io::Result<Vec<DirEntryInfo>> {
    let mut entries = Vec::new();
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        entries.push(DirEntryInfo {
            name,
            path: entry.path(),
        });
    }
    entries.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(entries)
}

fn parse_descriptor(
    group: String,
    name: String,
    text: &str,
    workspace_root: &Path,
) -> io::Result<Descriptor> {
    let mut current_section: Option<String> = None;
    let mut current_value = String::new();
    let mut sections = Vec::new();

    for line in text.lines() {
        if let Some(section) = section_name(line) {
            if let Some(field) = current_section.replace(section.to_owned()) {
                sections.push((field, current_value.clone()));
                current_value.clear();
            }
        } else if current_section.is_some() {
            current_value.push_str(line);
            current_value.push('\n');
        }
    }
    if let Some(field) = current_section {
        sections.push((field, current_value));
    }

    let mut descriptor = Descriptor {
        group,
        name,
        source_path: None,
        test_type: "Lexer".to_owned(),
        grammar_name: String::new(),
        grammar: String::new(),
        start_rule: String::new(),
        runs: Vec::new(),
        flags: String::new(),
        has_notes: false,
        skip: None,
        skip_static_parser_dfa: None,
        skip_static_dfa_only: None,
        slave_grammars: Vec::new(),
    };

    #[derive(Default)]
    struct RunSeen {
        output: bool,
        errors: bool,
        sp_output: bool,
        sp_errors: bool,
        sdo_output: bool,
        sdo_errors: bool,
    }

    let mut has_grammar = false;
    let mut has_grammar_file = false;
    let mut implicit_run = false;
    let mut seen = RunSeen::default();

    for (section, raw_value) in sections {
        match section.as_str() {
            "type" => descriptor.test_type = normalize_section_value(&raw_value),
            "grammar" => {
                if has_grammar {
                    return Err(invalid_data("duplicate [grammar] section"));
                }
                if has_grammar_file {
                    return Err(invalid_data(
                        "descriptor cannot specify both [grammar] and [grammarFile]",
                    ));
                }
                let value = normalize_section_value(&raw_value);
                descriptor.grammar_name = grammar_name(&value)?;
                descriptor.grammar = value;
                has_grammar = true;
            }
            "grammarFile" => {
                if has_grammar_file {
                    return Err(invalid_data("duplicate [grammarFile] section"));
                }
                if has_grammar {
                    return Err(invalid_data(
                        "descriptor cannot specify both [grammar] and [grammarFile]",
                    ));
                }
                let (name, text) = load_grammar_file(&raw_value, workspace_root)?;
                descriptor.grammar_name = name;
                descriptor.grammar = text;
                has_grammar_file = true;
            }
            "slaveGrammar" => {
                let value = normalize_section_value(&raw_value);
                grammar_name(&value)?;
                descriptor.slave_grammars.push(value);
            }
            "input" => {
                if implicit_run {
                    return Err(invalid_data("baseline section appeared before [input]"));
                }
                descriptor.runs.push(RunCase {
                    input: normalize_section_value(&raw_value),
                    ..RunCase::default()
                });
                seen = RunSeen::default();
            }
            "output"
            | "errors"
            | "output.static-parser-dfa"
            | "errors.static-parser-dfa"
            | "output.static-dfa-only"
            | "errors.static-dfa-only" => {
                if descriptor.runs.is_empty() {
                    descriptor.runs.push(RunCase::default());
                    implicit_run = true;
                }
                let seen_flag = match section.as_str() {
                    "output" => &mut seen.output,
                    "errors" => &mut seen.errors,
                    "output.static-parser-dfa" => &mut seen.sp_output,
                    "errors.static-parser-dfa" => &mut seen.sp_errors,
                    "output.static-dfa-only" => &mut seen.sdo_output,
                    "errors.static-dfa-only" => &mut seen.sdo_errors,
                    _ => unreachable!(),
                };
                if *seen_flag {
                    return Err(invalid_data(format!(
                        "duplicate [{section}] section for the same [input]"
                    )));
                }
                *seen_flag = true;
                let value = normalize_output_value(&raw_value);
                let run = descriptor.runs.last_mut().expect("runs is non-empty");
                match section.as_str() {
                    "output" => run.output = value,
                    "errors" => run.errors = value,
                    "output.static-parser-dfa" => run.static_parser_dfa.output = Some(value),
                    "errors.static-parser-dfa" => run.static_parser_dfa.errors = Some(value),
                    "output.static-dfa-only" => run.static_dfa_only.output = Some(value),
                    "errors.static-dfa-only" => run.static_dfa_only.errors = Some(value),
                    _ => unreachable!(),
                }
            }
            "flags" => descriptor.flags = normalize_section_value(&raw_value),
            "start" => descriptor.start_rule = normalize_section_value(&raw_value),
            "skip" | "skip.static-parser-dfa" | "skip.static-dfa-only" => {
                let reason = normalize_section_value(&raw_value);
                if reason.is_empty() {
                    return Err(invalid_data(format!(
                        "[{section}] requires a non-empty reason"
                    )));
                }
                let slot = match section.as_str() {
                    "skip" => &mut descriptor.skip,
                    "skip.static-parser-dfa" => &mut descriptor.skip_static_parser_dfa,
                    "skip.static-dfa-only" => &mut descriptor.skip_static_dfa_only,
                    _ => unreachable!(),
                };
                if slot.is_some() {
                    return Err(invalid_data(format!("duplicate [{section}] section")));
                }
                *slot = Some(reason);
            }
            "notes" => {
                if !raw_value.trim().is_empty() {
                    descriptor.has_notes = true;
                }
            }
            other => {
                return Err(invalid_data(format!(
                    "unknown descriptor section {other:?}"
                )));
            }
        }
    }

    if !has_grammar && !has_grammar_file {
        return Err(invalid_data(
            "descriptor must specify [grammar] or [grammarFile]",
        ));
    }
    if descriptor.runs.is_empty() {
        descriptor.runs.push(RunCase::default());
    }
    if descriptor.print_tree() && !descriptor.is_parser() {
        return Err(invalid_data(
            "printTree flag requires a Parser or CompositeParser descriptor",
        ));
    }
    let has_static_parser_override = descriptor.runs.iter().any(|run| {
        run.static_parser_dfa.output.is_some() || run.static_parser_dfa.errors.is_some()
    });
    if has_static_parser_override && !descriptor.has_notes {
        return Err(invalid_data(
            "static-parser-dfa baseline override requires a non-empty [notes] section",
        ));
    }

    Ok(descriptor)
}

fn load_grammar_file(raw_value: &str, workspace_root: &Path) -> io::Result<(String, String)> {
    let rel_path = normalize_section_value(raw_value);
    if rel_path.is_empty() {
        return Err(invalid_data("[grammarFile] path must not be empty"));
    }
    if rel_path.contains('\n') {
        return Err(invalid_data("[grammarFile] must be a single file path"));
    }
    let rel = Path::new(&rel_path);
    if rel.is_absolute()
        || rel.has_root()
        || rel.components().any(|component| {
            matches!(
                component,
                std::path::Component::Prefix(_)
                    | std::path::Component::RootDir
                    | std::path::Component::ParentDir
            )
        })
    {
        return Err(invalid_data(
            "[grammarFile] path must be workspace-relative",
        ));
    }
    let full_path = workspace_root.join(rel);
    let grammar_text = fs::read_to_string(&full_path).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!(
                "[grammarFile] `{rel_path}` ({}): {error}",
                full_path.display()
            ),
        )
    })?;
    let name = grammar_name(&grammar_text)?;
    Ok((name, grammar_text))
}

fn invalid_data(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

/// Returns a known section name. Excludes token output lines such as `[@0,...]`.
fn section_name(line: &str) -> Option<&str> {
    if line.starts_with('[') && line.ends_with(']') && line.len() > 2 {
        let name = &line[1..line.len() - 1];
        match name {
            "notes"
            | "type"
            | "grammar"
            | "grammarFile"
            | "slaveGrammar"
            | "start"
            | "input"
            | "output"
            | "errors"
            | "output.static-parser-dfa"
            | "errors.static-parser-dfa"
            | "output.static-dfa-only"
            | "errors.static-dfa-only"
            | "flags"
            | "skip"
            | "skip.static-parser-dfa"
            | "skip.static-dfa-only" => Some(name),
            _ => None,
        }
    } else {
        None
    }
}

fn normalize_section_value(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.starts_with("\"\"\"") {
        remove_marker(trimmed, "\"\"\"")
    } else if trimmed.contains('\n') {
        let mut out = trimmed.to_owned();
        out.push('\n');
        out
    } else {
        trimmed.to_owned()
    }
}

/// Normalizes `[output]` and `[errors]` values. Appends a trailing newline to
/// non-empty unquoted values, including single-line values. Triple-quoted
/// blocks stay exact.
fn normalize_output_value(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        String::new()
    } else if trimmed.starts_with("\"\"\"") {
        remove_marker(trimmed, "\"\"\"")
    } else {
        let mut out = trimmed.to_owned();
        out.push('\n');
        out
    }
}

fn remove_marker(value: &str, marker: &str) -> String {
    let mut out = String::new();
    let mut rest = value;
    while let Some(index) = rest.find(marker) {
        out.push_str(&rest[..index]);
        rest = &rest[index + marker.len()..];
    }
    out.push_str(rest);
    out
}

fn grammar_name(grammar: &str) -> io::Result<String> {
    let rest = skip_ws_and_comments(grammar);
    let preview = rest.lines().next().unwrap_or_default();
    let (word, after_word) = take_ident(rest);
    let after_keyword = match word {
        "grammar" => after_word,
        "lexer" | "parser" => {
            let next = skip_ws_and_comments(after_word);
            let (keyword, after_kw) = take_ident(next);
            if keyword != "grammar" {
                return Err(invalid_data(format!(
                    "missing grammar declaration in {preview:?}"
                )));
            }
            after_kw
        }
        _ => {
            return Err(invalid_data(format!(
                "missing grammar declaration in {preview:?}"
            )));
        }
    };
    let after_keyword = skip_ws_and_comments(after_keyword);
    let (name, after_name) = take_ident(after_keyword);
    if name.is_empty() {
        return Err(invalid_data(format!("missing grammar name in {preview:?}")));
    }
    let after_name = skip_ws_and_comments(after_name);
    if !after_name.starts_with(';') {
        return Err(invalid_data(format!(
            "missing grammar declaration semicolon in {preview:?}"
        )));
    }
    Ok(name.to_owned())
}

fn is_lexer_grammar(grammar: &str) -> bool {
    take_ident(skip_ws_and_comments(grammar)).0 == "lexer"
}

fn skip_ws_and_comments(mut text: &str) -> &str {
    loop {
        text = text.trim_start();
        if let Some(rest) = text.strip_prefix("//") {
            text = rest.find('\n').map_or("", |index| &rest[index + 1..]);
        } else if let Some(rest) = text.strip_prefix("/*") {
            text = rest.find("*/").map_or("", |index| &rest[index + 2..]);
        } else {
            return text;
        }
    }
}

fn take_ident(text: &str) -> (&str, &str) {
    let mut chars = text.char_indices();
    match chars.next() {
        Some((_, ch)) if ch.is_ascii_alphabetic() || ch == '_' => {}
        _ => return ("", text),
    }
    let end = chars
        .find(|&(_, ch)| !(ch.is_ascii_alphanumeric() || ch == '_'))
        .map_or(text.len(), |(index, _)| index);
    (&text[..end], &text[end..])
}

fn skip_reason(
    descriptor: &Descriptor,
    static_lexer_dfa: bool,
    static_parser_dfa: bool,
    static_dfa_only: bool,
) -> Option<String> {
    if let Some(reason) = &descriptor.skip {
        return Some(reason.clone());
    }
    if !(descriptor.is_parser()
        || matches!(descriptor.test_type.as_str(), "Lexer" | "CompositeLexer"))
    {
        return Some(format!(
            "descriptor type {:?} is unknown",
            descriptor.test_type
        ));
    }
    if static_dfa_only {
        if let Some(reason) = &descriptor.skip_static_dfa_only {
            return Some(reason.clone());
        }
    } else if static_parser_dfa && let Some(reason) = &descriptor.skip_static_parser_dfa {
        return Some(reason.clone());
    }
    if (static_lexer_dfa || static_dfa_only) && descriptor.show_dfa() {
        return Some(
            "showDFA prints the adaptive lexer DFA cache, which the static walker does not populate"
                .to_owned(),
        );
    }
    if (static_parser_dfa || static_dfa_only)
        && (descriptor.show_diagnostic_errors() || descriptor.trace_atn())
    {
        return Some(
            "showDiagnosticErrors/traceATN print the adaptive ATN simulation, which the static parser tables bypass"
                .to_owned(),
        );
    }
    if static_dfa_only && descriptor.has_explicit_prediction_mode() {
        return Some(
            "predictionMode= configures the adaptive parser simulator, which --static-dfa-only does not use"
                .to_owned(),
        );
    }
    None
}

fn run_descriptor(
    args: &Args,
    context: &SweepContext<'_>,
    descriptor: &Descriptor,
) -> Result<RunOutcome, Failure> {
    let mode = args.sweep_mode();
    if !args.bless {
        ensure_baselines_present(descriptor, mode)?;
    }
    let case_dir = descriptor_work_dir(args, descriptor);
    if case_dir.exists() {
        fs::remove_dir_all(&case_dir).map_err(harness_io("case dir reset"))?;
    }
    fs::create_dir_all(&case_dir).map_err(harness_io("case dir create"))?;

    let grammar_path = case_dir.join(format!("{}.g4", descriptor.grammar_name));
    fs::write(&grammar_path, &descriptor.grammar).map_err(harness_io("grammar write"))?;
    for (index, slave) in descriptor.slave_grammars.iter().enumerate() {
        let slave_name = grammar_name(slave)
            .map_err(|error| Failure::new(Category::ToolFail, format!("slave{index}: {error}")))?;
        let slave_path = case_dir.join(format!("{slave_name}.g4"));
        fs::write(&slave_path, slave).map_err(harness_io("slave grammar write"))?;
    }

    generate_rust(context, &case_dir, &grammar_path, descriptor)?;
    write_main_rs(&case_dir, descriptor)?;
    compile_case(context, &case_dir)?;
    execute_case(args, &case_dir, descriptor)
}

fn descriptor_work_dir(args: &Args, descriptor: &Descriptor) -> PathBuf {
    args.work_dir.join(safe_case_dir(&descriptor.id()))
}

/// Deletes successful descriptor output unless the caller asked to keep cases
/// around for inspection.
fn remove_descriptor_work_dir(args: &Args, descriptor: &Descriptor) -> io::Result<()> {
    if args.keep {
        return Ok(());
    }
    fs::remove_dir_all(descriptor_work_dir(args, descriptor))
}

/// Maps harness-local I/O failures (never a codegen/runtime verdict) to a
/// `COMPILE-FAIL`-adjacent bucket; they surface with their own message.
fn harness_io(stage: &'static str) -> impl Fn(io::Error) -> Failure {
    move |error| Failure::new(Category::CompileFail, format!("harness {stage}: {error}"))
}

/// Runs the prebuilt generator on the root grammar and lets its loader
/// resolve delegate grammars from the case directory. It passes `-visitor` for
/// parser tests, leaves the listener on by default, and writes output into
/// `src/` next to the harness `main.rs`.
fn generate_rust(
    context: &SweepContext<'_>,
    case_dir: &Path,
    grammar_path: &Path,
    descriptor: &Descriptor,
) -> Result<(), Failure> {
    let mut command = Command::new(&context.generator);
    command
        .arg(grammar_path)
        .arg("-o")
        .arg(case_dir.join("src"))
        .arg("-lib")
        .arg(case_dir);
    if descriptor.is_parser() {
        command.arg("-visitor");
    }
    if context.args.static_dfa_only {
        command.arg("--static-dfa-only");
    } else {
        if context.args.static_lexer_dfa {
            command.arg("--static-lexer-dfa");
        }
        if context.args.static_parser_dfa {
            command.arg("--static-parser-dfa");
        }
    }
    let output = command
        .output()
        .map_err(|error| Failure::new(Category::ToolFail, format!("generator spawn: {error}")))?;
    if output.status.success() {
        return Ok(());
    }
    Err(Failure::new(
        Category::ToolFail,
        format!(
            "dbt-antlr exited with {}\nstdout:\n{}\nstderr:\n{}",
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        ),
    ))
}

/// Writes the harness `src/main.rs` for the case (see [`render_main_rs`]).
fn write_main_rs(case_dir: &Path, descriptor: &Descriptor) -> Result<(), Failure> {
    let src_dir = case_dir.join("src");
    fs::create_dir_all(&src_dir).map_err(harness_io("src dir create"))?;
    fs::write(src_dir.join("main.rs"), render_main_rs(descriptor)?)
        .map_err(harness_io("main.rs write"))
}

/// Per-case `src/main.rs` driver. The template documents the attributes it
/// consumes.
const MAIN_RS_TEMPLATE: &str = include_str!("../templates/main.rs.jinja");

/// Renders the per-case `src/main.rs` through [`MAIN_RS_TEMPLATE`].
///
/// The template is re-parsed on every call. The template is small, so the
/// parse cost is negligible next to the `rustc` invocation that follows.
fn render_main_rs(descriptor: &Descriptor) -> Result<String, Failure> {
    let grammar_name = descriptor.grammar_name.as_str();
    let is_parser = descriptor.is_parser();
    let lexer_name = if is_parser || !is_lexer_grammar(&descriptor.grammar) {
        format!("{grammar_name}Lexer")
    } else {
        grammar_name.to_owned()
    };
    let parser_name = is_parser.then(|| format!("{grammar_name}Parser"));
    let lexer_mod = lexer_name.to_lowercase();
    let grammar_mod = grammar_name.to_lowercase();
    let parser_mod = parser_name.as_ref().map(|name| name.to_lowercase());

    let mut env = minijinja::Environment::new();
    env.set_trim_blocks(true);
    env.set_lstrip_blocks(true);
    env.set_keep_trailing_newline(true);
    env.set_undefined_behavior(minijinja::UndefinedBehavior::Strict);
    let template = env.template_from_str(MAIN_RS_TEMPLATE).map_err(|error| {
        Failure::new(
            Category::CompileFail,
            format!("embedded main.rs template: {error}"),
        )
    })?;
    template
        .render(minijinja::context! {
            grammar_name,
            lexer_name,
            lexer_mod,
            grammar_mod,
            parser_name,
            parser_mod,
            start_rule => descriptor.start_rule.as_str(),
            prediction_mode => descriptor.prediction_mode(),
            show_diagnostic_errors => descriptor.show_diagnostic_errors(),
            show_dfa => descriptor.show_dfa(),
            print_tree => descriptor.print_tree(),
        })
        .map_err(|error| {
            Failure::new(
                Category::CompileFail,
                format!("main.rs template render: {error}"),
            )
        })
}

/// Compiles the case crate exactly like the fork's `RustRunner.compile`:
/// `rustc` over `src/main.rs` (the generated modules sit next to it) with the
/// prebuilt runtime rlib and the dependency search path cargo reported.
fn compile_case(context: &SweepContext<'_>, case_dir: &Path) -> Result<(), Failure> {
    let mut command = Command::new("rustc");
    command
        .arg("--crate-name")
        .arg("Rust")
        .arg("--edition=2024")
        .arg("src/main.rs")
        .arg("--out-dir")
        .arg("target/debug");
    if context.args.wasm32_wasip1 {
        command.arg("--target").arg(WASM32_WASIP1_TARGET);
    }
    for dir in &context.runtime.search_dirs {
        command
            .arg("-L")
            .arg(format!("dependency={}", dir.display()));
    }
    let output = command
        .arg("--extern")
        .arg(format!(
            "dbt_antlr_runtime={}",
            context.runtime.rlib.display()
        ))
        .current_dir(case_dir)
        .output()
        .map_err(|error| Failure::new(Category::CompileFail, format!("rustc spawn: {error}")))?;
    if output.status.success() {
        return Ok(());
    }
    Err(Failure::new(
        Category::CompileFail,
        format!(
            "rustc exited with {}\n{}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ),
    ))
}

fn expected_baseline(run: &RunCase, mode: SweepMode) -> Option<(&str, &str)> {
    match mode {
        SweepMode::FullLl => Some((&run.output, &run.errors)),
        SweepMode::StaticParserDfa => Some((
            run.static_parser_dfa
                .output
                .as_deref()
                .unwrap_or(&run.output),
            run.static_parser_dfa
                .errors
                .as_deref()
                .unwrap_or(&run.errors),
        )),
        SweepMode::StaticDfaOnly => {
            if run.static_dfa_only.output.is_none() && run.static_dfa_only.errors.is_none() {
                None
            } else {
                Some((
                    run.static_dfa_only.output.as_deref().unwrap_or(""),
                    run.static_dfa_only.errors.as_deref().unwrap_or(""),
                ))
            }
        }
    }
}

fn ensure_baselines_present(descriptor: &Descriptor, mode: SweepMode) -> Result<(), Failure> {
    let total = descriptor.runs.len();
    for (index, run) in descriptor.runs.iter().enumerate() {
        if expected_baseline(run, mode).is_none() {
            let prefix = if total > 1 {
                format!("input {index}: ")
            } else {
                String::new()
            };
            let input_block = if total > 1 {
                format!("\ninput:\n{}", run.input)
            } else {
                String::new()
            };
            let hint = if descriptor.source_path.is_some() {
                "run with --bless --static-dfa-only"
            } else {
                "update src/custom_descriptors.rs"
            };
            return Err(Failure::new(
                Category::MissingBaseline,
                format!(
                    "{prefix}missing [output.static-dfa-only] or [errors.static-dfa-only] baseline ({hint}){input_block}"
                ),
            ));
        }
    }
    Ok(())
}

fn execute_case(
    args: &Args,
    case_dir: &Path,
    descriptor: &Descriptor,
) -> Result<RunOutcome, Failure> {
    let binary = if args.wasm32_wasip1 {
        case_dir.join("target/debug/Rust.wasm")
    } else {
        case_dir.join(format!("target/debug/Rust{}", env::consts::EXE_SUFFIX))
    };
    let mode = args.sweep_mode();
    let total_runs = descriptor.runs.len();
    let multi = total_runs > 1;
    let mut actual_runs = Vec::with_capacity(total_runs);

    for (index, run) in descriptor.runs.iter().enumerate() {
        let input_path = case_dir.join(if multi {
            format!("input_{index}.txt")
        } else {
            "input.txt".to_owned()
        });
        let stdout_path = case_dir.join(if multi {
            format!("stdout_{index}.txt")
        } else {
            "stdout.txt".to_owned()
        });
        let stderr_path = case_dir.join(if multi {
            format!("stderr_{index}.txt")
        } else {
            "stderr.txt".to_owned()
        });
        let tag_input = |mut failure: Failure| {
            if multi {
                failure.detail = format!("input {index}: {}", failure.detail);
            }
            failure
        };
        fs::write(&input_path, &run.input)
            .map_err(harness_io("input write"))
            .map_err(tag_input)?;
        let (status, stdout, stderr) =
            run_binary(args, &binary, &input_path, &stdout_path, &stderr_path)
                .map_err(tag_input)?;
        let output = String::from_utf8_lossy(&stdout).into_owned();
        let errors = String::from_utf8_lossy(&stderr).into_owned();
        if args.bless && descriptor.source_path.is_some() {
            check_exit_status(index, total_runs, run, status, &output, &errors)?;
            actual_runs.push((output, errors));
        } else {
            check_run_result(index, total_runs, run, mode, status, output, errors)?;
        }
    }

    if args.bless
        && let Some(source_path) = &descriptor.source_path
    {
        let changed = bless_descriptor_file(source_path, mode, &descriptor.runs, &actual_runs)
            .map_err(harness_io("bless write"))?;
        if changed {
            if mode == SweepMode::StaticParserDfa
                && !descriptor.has_notes
                && descriptor
                    .runs
                    .iter()
                    .zip(actual_runs.iter())
                    .any(|(run, (out, err))| out != &run.output || err != &run.errors)
            {
                eprintln!(
                    "note {}: wrote static-parser-dfa override; add a [notes] section documenting the exception",
                    descriptor.id()
                );
            }
            return Ok(RunOutcome::Blessed);
        }
    }

    Ok(RunOutcome::Passed)
}

fn check_exit_status(
    index: usize,
    total_runs: usize,
    run: &RunCase,
    status: Option<std::process::ExitStatus>,
    output: &str,
    errors: &str,
) -> Result<(), Failure> {
    let prefix = if total_runs > 1 {
        format!("input {index}: ")
    } else {
        String::new()
    };
    let input_block = if total_runs > 1 {
        format!("input:\n{}\n", run.input)
    } else {
        String::new()
    };
    match status {
        None => Err(Failure::new(
            Category::RunCrash,
            format!(
                "{prefix}case binary exceeded the {}s run timeout and was killed\n{input_block}stdout:\n{output}\nstderr:\n{errors}",
                RUN_TIMEOUT.as_secs()
            ),
        )),
        Some(status) if !status.success() => Err(Failure::new(
            Category::RunCrash,
            format!(
                "{prefix}case binary exited with {status}\n{input_block}stdout:\n{output}\nstderr:\n{errors}"
            ),
        )),
        _ => Ok(()),
    }
}

fn check_run_result(
    index: usize,
    total_runs: usize,
    run: &RunCase,
    mode: SweepMode,
    status: Option<std::process::ExitStatus>,
    output: String,
    errors: String,
) -> Result<(), Failure> {
    check_exit_status(index, total_runs, run, status, &output, &errors)?;
    let prefix = if total_runs > 1 {
        format!("input {index}: ")
    } else {
        String::new()
    };
    let input_block = if total_runs > 1 {
        format!("input:\n{}\n", run.input)
    } else {
        String::new()
    };
    let Some((expected_output, expected_errors)) = expected_baseline(run, mode) else {
        return Err(Failure::new(
            Category::MissingBaseline,
            format!(
                "{prefix}missing [output.static-dfa-only] or [errors.static-dfa-only] baseline\n{input_block}"
            ),
        ));
    };
    if output != expected_output {
        return Err(Failure::new(
            Category::RunDiffOutput,
            format!(
                "{prefix}stdout mismatch\n{input_block}expected stdout:\n{expected_output}\nactual stdout:\n{output}"
            ),
        ));
    }
    if errors != expected_errors {
        return Err(Failure::new(
            Category::RunDiffErrors,
            format!(
                "{prefix}stderr mismatch\n{input_block}expected stderr:\n{expected_errors}\nactual stderr:\n{errors}"
            ),
        ));
    }
    Ok(())
}

fn bless_descriptor_file(
    path: &Path,
    mode: SweepMode,
    runs: &[RunCase],
    actual: &[(String, String)],
) -> io::Result<bool> {
    let original = fs::read_to_string(path)?;
    let Some(updated) = bless_descriptor_text(&original, mode, runs, actual)? else {
        return Ok(false);
    };
    fs::write(path, updated)?;
    Ok(true)
}

#[derive(Clone, Debug)]
struct RawSection {
    name: String,
    lines: Vec<String>,
    modified: bool,
}

fn is_run_baseline_section(name: &str) -> bool {
    matches!(
        name,
        "output"
            | "errors"
            | "output.static-parser-dfa"
            | "errors.static-parser-dfa"
            | "output.static-dfa-only"
            | "errors.static-dfa-only"
    )
}

fn mode_section_names(mode: SweepMode) -> (&'static str, &'static str) {
    match mode {
        SweepMode::FullLl => ("output", "errors"),
        SweepMode::StaticParserDfa => ("output.static-parser-dfa", "errors.static-parser-dfa"),
        SweepMode::StaticDfaOnly => ("output.static-dfa-only", "errors.static-dfa-only"),
    }
}

fn desired_mode_sections<'a>(
    run: &RunCase,
    mode: SweepMode,
    actual_out: &'a str,
    actual_err: &'a str,
) -> (bool, Option<&'a str>, Option<&'a str>) {
    match mode {
        SweepMode::FullLl => {
            let already = run.output == actual_out && run.errors == actual_err;
            let want_out = (!actual_out.is_empty()).then_some(actual_out);
            let want_err = (!actual_err.is_empty()).then_some(actual_err);
            (already, want_out, want_err)
        }
        SweepMode::StaticParserDfa => {
            let want_out = (actual_out != run.output).then_some(actual_out);
            let want_err = (actual_err != run.errors).then_some(actual_err);
            let already = run.static_parser_dfa.output.as_deref() == want_out
                && run.static_parser_dfa.errors.as_deref() == want_err;
            (already, want_out, want_err)
        }
        SweepMode::StaticDfaOnly => {
            let already = expected_baseline(run, mode) == Some((actual_out, actual_err));
            let (want_out, want_err) = match (!actual_out.is_empty(), !actual_err.is_empty()) {
                (true, true) => (Some(actual_out), Some(actual_err)),
                (true, false) => (Some(actual_out), None),
                (false, true) => (None, Some(actual_err)),
                (false, false) => (Some(""), None),
            };
            (already, want_out, want_err)
        }
    }
}

fn format_output_lines(value: &str) -> io::Result<Vec<String>> {
    if value.is_empty() {
        return Ok(Vec::new());
    }
    if value.contains('\r') {
        return Err(invalid_data(
            "descriptor baseline cannot contain carriage returns (use src/custom_descriptors.rs)",
        ));
    }
    if value.lines().any(|line| section_name(line).is_some()) {
        return Err(invalid_data(
            "descriptor baseline cannot contain a line matching a [section] header",
        ));
    }
    if let Some(body) = value.strip_suffix('\n')
        && !body.is_empty()
        && body.trim() == body
        && !body.starts_with("\"\"\"")
    {
        return Ok(body.split('\n').map(str::to_owned).collect());
    }
    if value.contains("\"\"\"") {
        return Err(invalid_data(
            "triple-quoted descriptor baseline cannot contain `\"\"\"`",
        ));
    }
    Ok(format!("\"\"\"{value}\"\"\"")
        .split('\n')
        .map(str::to_owned)
        .collect())
}

fn bless_descriptor_text(
    original: &str,
    mode: SweepMode,
    runs: &[RunCase],
    actual: &[(String, String)],
) -> io::Result<Option<String>> {
    if runs.len() != actual.len() {
        return Err(invalid_data(
            "mismatched run count while blessing descriptor",
        ));
    }

    let mut preamble: Vec<String> = Vec::new();
    let mut sections: Vec<RawSection> = Vec::new();
    for line in original.lines() {
        if let Some(name) = section_name(line) {
            sections.push(RawSection {
                name: name.to_owned(),
                lines: Vec::new(),
                modified: false,
            });
        } else if let Some(current) = sections.last_mut() {
            current.lines.push(line.to_owned());
        } else {
            preamble.push(line.to_owned());
        }
    }

    let (out_sec, err_sec) = mode_section_names(mode);
    let mut run_owners: Vec<Option<usize>> = Vec::with_capacity(sections.len());
    let mut current_run: Option<usize> = None;
    for section in &sections {
        if section.name == "input" {
            current_run = Some(current_run.map_or(0, |index| index + 1));
            run_owners.push(current_run);
        } else if is_run_baseline_section(&section.name) {
            run_owners.push(Some(current_run.unwrap_or(0)));
        } else {
            run_owners.push(None);
        }
    }

    let mut changed = false;
    for run_index in (0..runs.len()).rev() {
        let (actual_out, actual_err) = &actual[run_index];
        let (already, want_out, want_err) =
            desired_mode_sections(&runs[run_index], mode, actual_out, actual_err);
        if already {
            continue;
        }
        changed = true;

        let mut remove_indices = Vec::new();
        for (idx, owner) in run_owners.iter().enumerate() {
            if *owner == Some(run_index)
                && (sections[idx].name == out_sec || sections[idx].name == err_sec)
            {
                remove_indices.push(idx);
            }
        }
        let first_removed = remove_indices.first().copied();
        for &idx in remove_indices.iter().rev() {
            sections.remove(idx);
            run_owners.remove(idx);
        }

        let insert_at = first_removed
            .or_else(|| {
                run_owners
                    .iter()
                    .rposition(|owner| *owner == Some(run_index))
                    .map(|idx| idx + 1)
            })
            .unwrap_or_else(|| {
                sections
                    .iter()
                    .position(|section| {
                        matches!(
                            section.name.as_str(),
                            "flags" | "skip" | "skip.static-parser-dfa" | "skip.static-dfa-only"
                        )
                    })
                    .unwrap_or(sections.len())
            });

        let mut replacement = Vec::new();
        if let Some(value) = want_out {
            replacement.push(RawSection {
                name: out_sec.to_owned(),
                lines: format_output_lines(value)?,
                modified: true,
            });
        }
        if let Some(value) = want_err {
            replacement.push(RawSection {
                name: err_sec.to_owned(),
                lines: format_output_lines(value)?,
                modified: true,
            });
        }
        let count = replacement.len();
        sections.splice(insert_at..insert_at, replacement);
        run_owners.splice(
            insert_at..insert_at,
            std::iter::repeat_n(Some(run_index), count),
        );
    }

    if !changed {
        return Ok(None);
    }

    let eol = if original.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let mut out = String::new();
    for line in &preamble {
        out.push_str(line);
        out.push_str(eol);
    }
    let last_index = sections.len().saturating_sub(1);
    for (idx, section) in sections.iter().enumerate() {
        out.push('[');
        out.push_str(&section.name);
        out.push(']');
        out.push_str(eol);
        let is_last = idx == last_index;
        if section.modified {
            for line in &section.lines {
                out.push_str(line);
                out.push_str(eol);
            }
            if !is_last {
                out.push_str(eol);
            }
        } else {
            let mut lines = section.lines.as_slice();
            if is_last {
                while lines.last().is_some_and(String::is_empty) {
                    lines = &lines[..lines.len() - 1];
                }
            }
            for line in lines {
                out.push_str(line);
                out.push_str(eol);
            }
            if !is_last && !lines.last().is_some_and(String::is_empty) {
                out.push_str(eol);
            }
        }
    }

    Ok(Some(out))
}

type RunOutput = (Option<std::process::ExitStatus>, Vec<u8>, Vec<u8>);

/// Runs the case binary with a wall-clock timeout. Streams stdout and stderr
/// to files so large outputs do not block on OS pipe buffers.
fn run_binary(
    args: &Args,
    binary: &Path,
    input: &Path,
    stdout_path: &Path,
    stderr_path: &Path,
) -> Result<RunOutput, Failure> {
    let case_dir = input.parent().unwrap_or_else(|| Path::new("."));
    let capture = |path: &Path| {
        fs::File::create(path).map_err(|error| {
            Failure::new(Category::RunCrash, format!("{}: {error}", path.display()))
        })
    };
    let mut command = if let Some(runner) = &args.wasi_runner {
        let mut command = Command::new(&runner[0]);
        command
            .args(&runner[1..])
            .arg(binary)
            .arg(input.file_name().unwrap_or(input.as_os_str()))
            .current_dir(case_dir);
        command
    } else {
        let mut command = Command::new(binary);
        command.arg(input);
        command
    };
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::from(capture(stdout_path)?))
        .stderr(Stdio::from(capture(stderr_path)?))
        .spawn()
        .map_err(|error| {
            Failure::new(
                Category::RunCrash,
                format!(
                    "case binary spawn (`{}`): {error}",
                    Path::new(command.get_program()).display()
                ),
            )
        })?;
    let deadline = Instant::now() + RUN_TIMEOUT;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(50)),
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
            Err(error) => {
                return Err(Failure::new(
                    Category::RunCrash,
                    format!("case binary wait: {error}"),
                ));
            }
        }
    };
    let drain = |path: &Path| fs::read(path).unwrap_or_default();
    Ok((status, drain(stdout_path), drain(stderr_path)))
}

fn run_output(command: &mut Command) -> io::Result<Output> {
    command.output()
}

fn safe_case_dir(id: &str) -> String {
    id.chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                ch
            } else {
                '_'
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;
    use std::fs;
    use std::io;
    use std::path::{Path, PathBuf};

    use super::{
        Args, Category, Descriptor, ModeBaseline, RunCase, SweepMode, bless_descriptor_text,
        check_run_result, ensure_baselines_present, ensure_descriptors_loaded, expected_baseline,
        format_output_lines, grammar_name, json_array_strings, json_string_value,
        load_descriptors_from_roots, normalize_output_value, parse_descriptor,
        parse_runtime_artifact, render_main_rs, resolve_wasi_runner, skip_reason, sorted_children,
    };

    #[test]
    fn json_string_value_unescapes_windows_paths() {
        let line = r#"{"reason":"compiler-artifact","target":{"name":"dbt-antlr-codegen"},"executable":"C:\\target\\debug\\dbt-antlr-codegen.exe"}"#;
        assert_eq!(
            json_string_value(line, "executable").as_deref(),
            Some(r"C:\target\debug\dbt-antlr-codegen.exe")
        );
        assert_eq!(
            json_string_value(line, "name").as_deref(),
            Some("dbt-antlr-codegen")
        );
    }

    #[test]
    fn json_string_value_decodes_escapes_and_rejects_unterminated() {
        assert_eq!(
            json_string_value(r#"{"executable":"a\"b c"}"#, "executable").as_deref(),
            Some("a\"b c")
        );
        assert_eq!(
            json_string_value(r#"{"executable":"broken"#, "executable"),
            None
        );
        assert_eq!(json_string_value("{}", "executable"), None);
    }

    #[test]
    fn json_array_strings_lists_every_artifact_filename() {
        let line = r#"{"reason":"compiler-artifact","target":{"name":"dbt_antlr_runtime"},"filenames":["/target/debug/libdbt_antlr_runtime.rlib","/target/debug/build/tmp/out/libdbt_antlr_runtime-a4d.rlib"]}"#;
        assert_eq!(
            json_array_strings(line, "filenames"),
            [
                "/target/debug/libdbt_antlr_runtime.rlib",
                "/target/debug/build/tmp/out/libdbt_antlr_runtime-a4d.rlib",
            ]
        );
        assert!(json_array_strings("{}", "filenames").is_empty());
        assert!(json_array_strings(r#"{"filenames":[]}"#, "filenames").is_empty());
    }

    #[test]
    fn parse_runtime_artifact_matches_the_crate_target_name() {
        let messages = concat!(
            r#"{"reason":"compiler-artifact","target":{"name":"byteorder"},"filenames":["/w/target/debug/build/byteorder/89e76f12be08f3b0/out/libbyteorder-89e76f12be08f3b0.rlib","/w/target/debug/build/byteorder/89e76f12be08f3b0/out/libbyteorder-89e76f12be08f3b0.rmeta"],"executable":null,"fresh":true}"#,
            "\n",
            r#"{"reason":"compiler-artifact","target":{"name":"dbt_antlr_runtime"},"filenames":["/w/target/debug/libdbt_antlr_runtime.rlib","/w/target/debug/build/dbt-antlr-runtime/1ddbafe6ca9155e4/out/libdbt_antlr_runtime-1ddbafe6ca9155e4.rmeta"],"executable":null,"fresh":true}"#,
            "\n",
            r#"{"reason":"build-finished","success":true}"#,
        );
        let artifact = parse_runtime_artifact(messages).expect("runtime artifact resolves");
        assert_eq!(
            artifact.rlib,
            Path::new("/w/target/debug/libdbt_antlr_runtime.rlib")
        );
        assert_eq!(
            artifact.search_dirs,
            [
                PathBuf::from("/w/target/debug/build/byteorder/89e76f12be08f3b0/out"),
                PathBuf::from("/w/target/debug"),
                PathBuf::from("/w/target/debug/build/dbt-antlr-runtime/1ddbafe6ca9155e4/out"),
            ]
        );
    }

    #[test]
    fn parse_runtime_artifact_rejects_a_missing_runtime() {
        let line = r#"{"reason":"compiler-artifact","target":{"name":"byteorder"},"filenames":["/w/libbyteorder.rlib"]}"#;
        assert!(parse_runtime_artifact(line).is_none());
    }

    #[test]
    fn resolve_wasi_runner_defaults_and_adds_dir_for_wasmtime() {
        assert_eq!(
            resolve_wasi_runner(None, None).expect("default runner"),
            ["wasmtime", "--dir", "."]
        );
        assert_eq!(
            resolve_wasi_runner(None, Some("/usr/local/bin/wasmtime run"))
                .expect("env wasmtime runner"),
            ["/usr/local/bin/wasmtime", "run", "--dir", "."]
        );
        assert_eq!(
            resolve_wasi_runner(Some("wasmtime --dir=/tmp"), None)
                .expect("explicit wasmtime with dir"),
            ["wasmtime", "--dir=/tmp"]
        );
        assert_eq!(
            resolve_wasi_runner(Some("node /tmp/wasi-runner.mjs"), Some("wasmtime"))
                .expect("explicit custom runner wins over env"),
            ["node", "/tmp/wasi-runner.mjs"]
        );
        assert!(resolve_wasi_runner(Some("   "), None).is_err());
    }

    fn workspace_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .expect("testsuite package lives below the workspace root")
            .to_path_buf()
    }

    #[test]
    fn empty_descriptor_selection_is_rejected() {
        let error =
            ensure_descriptors_loaded(&[], &[Path::new("/tmp/corpus"), Path::new("/tmp/cases")])
                .expect_err("an empty runtime-suite selection must not pass");
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        let message = error.to_string();
        assert!(message.contains("/tmp/corpus"));
        assert!(message.contains("/tmp/cases"));
    }

    fn parse(text: &str) -> Descriptor {
        parse_descriptor(
            "Group".to_owned(),
            "Case".to_owned(),
            text,
            &workspace_root(),
        )
        .expect("test descriptor parses")
    }

    #[test]
    fn skip_section_carries_reason_and_applies_to_all_modes() {
        let descriptor = parse(
            "[type]\nLexer\n\n[grammar]\nlexer grammar L;\nA:'a';\n\n[input]\na\n\n[output]\nx\n\n[skip]\nknown runtime difference\n",
        );
        assert_eq!(descriptor.skip.as_deref(), Some("known runtime difference"));
        assert_eq!(
            skip_reason(&descriptor, false, false, false).as_deref(),
            Some("known runtime difference")
        );
        assert_eq!(
            skip_reason(&descriptor, true, false, false).as_deref(),
            Some("known runtime difference")
        );
        assert_eq!(
            skip_reason(&descriptor, false, true, false).as_deref(),
            Some("known runtime difference")
        );
        assert_eq!(
            skip_reason(&descriptor, false, false, true).as_deref(),
            Some("known runtime difference")
        );
    }

    #[test]
    fn absent_skip_section_keeps_case_runnable() {
        let descriptor = parse(
            "[type]\nLexer\n\n[grammar]\nlexer grammar L;\nA:'a';\n\n[input]\na\n\n[output]\nx\n",
        );
        assert!(descriptor.skip.is_none());
        assert!(skip_reason(&descriptor, false, false, false).is_none());
        assert!(skip_reason(&descriptor, true, false, false).is_none());
        assert!(skip_reason(&descriptor, false, true, false).is_none());
        assert!(skip_reason(&descriptor, false, false, true).is_none());
    }

    #[test]
    fn show_dfa_skips_in_static_lexer_and_static_dfa_only_modes() {
        let descriptor = parse(
            "[type]\nLexer\n\n[grammar]\nlexer grammar L;\nA:'a';\n\n[input]\na\n\n[output]\nx\n\n[flags]\nshowDFA\n",
        );
        assert!(skip_reason(&descriptor, false, false, false).is_none());
        assert!(skip_reason(&descriptor, false, true, false).is_none());
        let reason =
            skip_reason(&descriptor, true, false, false).expect("showDFA skips in static lexer");
        assert!(reason.contains("showDFA"));
        let sdo =
            skip_reason(&descriptor, false, false, true).expect("showDFA skips in static-dfa-only");
        assert!(sdo.contains("showDFA"));
    }

    #[test]
    fn show_diagnostic_errors_skips_in_static_parser_and_static_dfa_only_modes() {
        let descriptor = parse(
            "[type]\nParser\n\n[grammar]\ngrammar T;\ns:'a';\n\n[input]\na\n\n[output]\nx\n\n[flags]\nshowDiagnosticErrors\n",
        );
        assert!(skip_reason(&descriptor, false, false, false).is_none());
        assert!(skip_reason(&descriptor, true, false, false).is_none());
        let reason = skip_reason(&descriptor, false, true, false)
            .expect("showDiagnosticErrors skips in static parser mode");
        assert!(reason.contains("showDiagnosticErrors"));
        let sdo = skip_reason(&descriptor, false, false, true)
            .expect("showDiagnosticErrors skips in static-dfa-only");
        assert!(sdo.contains("showDiagnosticErrors"));
    }

    #[test]
    fn prediction_mode_flag_skips_only_in_static_dfa_only_mode() {
        let descriptor = parse(
            "[type]\nParser\n\n[grammar]\ngrammar T;\ns:'a';\n\n[start]\ns\n\n[input]\na\n\n[flags]\npredictionMode=SLL\n",
        );
        assert!(skip_reason(&descriptor, false, false, false).is_none());
        assert!(skip_reason(&descriptor, true, true, false).is_none());
        let reason = skip_reason(&descriptor, false, false, true)
            .expect("predictionMode= skips in static-dfa-only");
        assert!(reason.contains("predictionMode="));
    }

    #[test]
    fn every_case_renders_a_clean_main_rs() {
        let ws = workspace_root();
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let corpus = manifest_dir.join("corpus");
        let cases = manifest_dir.join("cases");
        let descriptors = load_descriptors_from_roots(&[&corpus, &cases], &ws, None, None, true)
            .expect("all descriptors load without duplicate ids");
        assert!(!descriptors.is_empty());
        for descriptor in &descriptors {
            let main_rs = render_main_rs(descriptor)
                .unwrap_or_else(|failure| panic!("{}: {}", descriptor.id(), failure.detail));
            assert!(
                main_rs.contains("fn main() {"),
                "{}: no main function",
                descriptor.id()
            );
            assert!(
                !["{{", "}}", "{%", "%}", "{#", "#}"]
                    .iter()
                    .any(|marker| main_rs.contains(marker)),
                "{}: template marker left in the output",
                descriptor.id()
            );
            assert!(
                main_rs.contains(&descriptor.grammar_name),
                "{}: recognizer name missing",
                descriptor.id()
            );
            if descriptor.is_parser() {
                assert!(
                    main_rs.contains(&format!("let tree = parser.{}();", descriptor.start_rule)),
                    "{}: start rule call missing",
                    descriptor.id()
                );
            }
        }
    }

    #[test]
    fn lexer_main_rs_mirrors_stg_shape_and_show_dfa() {
        let descriptor = parse(
            "[type]\nLexer\n\n[grammar]\nlexer grammar L;\nA:'a';\n\n[input]\na\n\n[output]\nx\n\n[flags]\nshowDFA\n",
        );
        let main_rs = render_main_rs(&descriptor).expect("main.rs render");
        assert!(main_rs.contains("mod l;\nuse l::L;\n"));
        // No parser modules, start-rule call, or tree-shape listener.
        assert!(!main_rs.contains("LParser"));
        assert!(!main_rs.contains("let mut parser"));
        assert!(main_rs.contains("for idx in 0..tokens.size() {"));
        assert!(main_rs.contains("print!(\"{}\", tokens.get_dfa_string());"));
        assert!(!main_rs.contains("TreeShapeListener"));
    }

    #[test]
    fn parser_main_rs_mirrors_stg_attributes() {
        let descriptor = parse(
            "[type]\nParser\n\n[grammar]\ngrammar T;\ns : 'a';\n\n[start]\ns\n\n[input]\na\n\n[output]\nx\n\n[flags]\nshowDiagnosticErrors\npredictionMode=SLL\n",
        );
        assert!(descriptor.show_diagnostic_errors());
        assert_eq!(descriptor.prediction_mode(), "SLL");
        let main_rs = render_main_rs(&descriptor).expect("main.rs render");
        assert!(main_rs.contains("mod tlexer;\nuse tlexer::TLexer;\n"));
        assert!(
            main_rs
                .contains("mod tparser;\nuse tparser::TParser;\nuse tparser::TParserNodeKind;\n")
        );
        assert!(main_rs.contains("mod tlistener;\nuse tlistener::TListener;\n"));
        assert!(main_rs.contains("mod tvisitor;\nuse tvisitor::TVisitor;\n"));
        assert!(
            main_rs.contains(
                "parser.add_error_listener(Box::new(DiagnosticErrorListener::new(true)));"
            )
        );
        assert!(main_rs.contains("set_prediction_mode(PredictionMode::SLL);"));
        assert!(main_rs.contains("let tree = parser.s();"));
        assert!(main_rs.contains("struct TreeShapeListener {"));
    }

    #[test]
    fn parser_main_rs_defaults_to_ll() {
        let descriptor = parse(
            "[type]\nParser\n\n[grammar]\ngrammar T;\ns : 'a';\n\n[start]\ns\n\n[input]\na\n\n[output]\nx\n",
        );
        assert_eq!(descriptor.prediction_mode(), "LL");
        let main_rs = render_main_rs(&descriptor).expect("main.rs render");
        assert!(main_rs.contains("set_prediction_mode(PredictionMode::LL);"));
        assert!(!main_rs.contains("DiagnosticErrorListener::new"));
    }

    fn dir_cases(root: &Path) -> Vec<(String, String, String)> {
        let mut cases = Vec::new();
        for group_dir in sorted_children(root).expect("group directories") {
            if !group_dir.path.is_dir() {
                continue;
            }
            for file in sorted_children(&group_dir.path).expect("case files") {
                if file.path.extension() != Some(OsStr::new("txt")) {
                    continue;
                }
                let name = file.name.trim_end_matches(".txt").to_owned();
                let text = fs::read_to_string(&file.path).expect("descriptor file read");
                cases.push((group_dir.name.clone(), name, text));
            }
        }
        cases
    }

    fn corpus_cases() -> Vec<(String, String, String)> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("corpus");
        let cases = dir_cases(&root);
        assert!(
            !cases.is_empty(),
            "no corpus cases under {}",
            root.display()
        );
        cases
    }

    /// Raw `[grammar]`/`[slaveGrammar]` bodies of one corpus file, in order,
    /// with the blank line that separates sections kept.
    fn stored_grammars(text: &str) -> Vec<String> {
        let mut current: Option<&str> = None;
        let mut bodies: Vec<Vec<&str>> = Vec::new();
        for line in text.split('\n') {
            if let Some(name) = super::section_name(line) {
                current = Some(name);
                if matches!(name, "grammar" | "slaveGrammar") {
                    bodies.push(Vec::new());
                }
            } else if matches!(current, Some("grammar" | "slaveGrammar"))
                && let Some(body) = bodies.last_mut()
            {
                body.push(line);
            }
        }
        bodies.iter().map(|body| body.join("\n")).collect()
    }

    #[test]
    fn vendored_corpus_parses_to_the_stored_grammar_text() {
        let ws = workspace_root();
        let cases = corpus_cases();
        for (group, name, text) in &cases {
            let descriptor = parse_descriptor(group.clone(), name.clone(), text, &ws)
                .unwrap_or_else(|error| panic!("{group}/{name}: {error}"));
            let grammars = stored_grammars(text);
            assert!(
                matches!(
                    descriptor.test_type.as_str(),
                    "Lexer" | "CompositeLexer" | "Parser" | "CompositeParser"
                ),
                "{group}/{name} [type] is {:?}",
                descriptor.test_type
            );
            assert!(
                descriptor
                    .runs
                    .iter()
                    .all(|run| !run.input.contains("Vendored conformance corpus")),
                "{group}/{name} [input] took the provenance preamble"
            );
            for (index, slave) in descriptor.slave_grammars.iter().enumerate() {
                assert!(
                    grammar_name(slave).is_ok(),
                    "{group}/{name} slave {index} has no grammar declaration"
                );
            }
            assert_eq!(
                descriptor.grammar,
                format!("{}\n", grammars[0].trim()),
                "{group}/{name} [grammar]"
            );
            let slaves: Vec<String> = grammars[1..]
                .iter()
                .map(|body| format!("{}\n", body.trim()))
                .collect();
            assert_eq!(
                descriptor.slave_grammars, slaves,
                "{group}/{name} [slaveGrammar]"
            );
        }
    }

    #[test]
    fn multi_input_descriptor_groups_outputs_and_errors_per_run() {
        let descriptor = parse(concat!(
            "[type]\nParser\n\n",
            "[grammar]\ngrammar T;\ns : 'a' | 'b';\n\n",
            "[start]\ns\n\n",
            "[flags]\nprintTree\n\n",
            "[input]\na\n\n",
            "[output]\n(s a)\n\n",
            "[notes]\nEmpty input triggers a syntax error.\n\n",
            "[input]\n\n",
            "[errors]\nline 1:0 mismatched input '<EOF>'\n\n",
            "[input]\nb\n\n",
            "[output]\n(s b)\n\n",
            "[errors]\n\n",
        ));
        assert_eq!(
            descriptor.runs,
            vec![
                RunCase {
                    input: "a".to_owned(),
                    output: "(s a)\n".to_owned(),
                    errors: String::new(),
                    ..RunCase::default()
                },
                RunCase {
                    input: String::new(),
                    output: String::new(),
                    errors: "line 1:0 mismatched input '<EOF>'\n".to_owned(),
                    ..RunCase::default()
                },
                RunCase {
                    input: "b".to_owned(),
                    output: "(s b)\n".to_owned(),
                    errors: String::new(),
                    ..RunCase::default()
                },
            ]
        );
    }

    #[test]
    fn descriptor_without_input_yields_single_empty_input_run() {
        let with_output = parse(concat!(
            "[type]\nLexer\n\n",
            "[grammar]\nlexer grammar L;\nA:'a';\n\n",
            "[output]\n[@0,0:-1='<EOF>',<-1>,1:0]\n",
        ));
        assert_eq!(
            with_output.runs,
            vec![RunCase {
                input: String::new(),
                output: "[@0,0:-1='<EOF>',<-1>,1:0]\n".to_owned(),
                errors: String::new(),
                ..RunCase::default()
            }]
        );

        let bare = parse("[type]\nLexer\n\n[grammar]\nlexer grammar L;\nA:'a';\n");
        assert_eq!(bare.runs, vec![RunCase::default()]);
    }

    #[test]
    fn invalid_run_section_order_and_duplicates_are_rejected() {
        let ws = workspace_root();
        let output_before_input = concat!(
            "[type]\nLexer\n\n",
            "[grammar]\nlexer grammar L;\nA:'a';\n\n",
            "[output]\nx\n\n",
            "[input]\na\n",
        );
        let err = parse_descriptor("G".to_owned(), "C".to_owned(), output_before_input, &ws)
            .expect_err("output before input must fail");
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        assert!(err.to_string().contains("before [input]"));

        let dup_output = concat!(
            "[type]\nLexer\n\n",
            "[grammar]\nlexer grammar L;\nA:'a';\n\n",
            "[input]\na\n\n",
            "[output]\nx\n\n",
            "[output]\ny\n",
        );
        let err = parse_descriptor("G".to_owned(), "C".to_owned(), dup_output, &ws)
            .expect_err("duplicate output must fail");
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        assert!(err.to_string().contains("duplicate [output]"));

        let dup_errors = concat!(
            "[type]\nLexer\n\n",
            "[grammar]\nlexer grammar L;\nA:'a';\n\n",
            "[input]\na\n\n",
            "[errors]\nx\n\n",
            "[errors]\ny\n",
        );
        let err = parse_descriptor("G".to_owned(), "C".to_owned(), dup_errors, &ws)
            .expect_err("duplicate errors must fail");
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        assert!(err.to_string().contains("duplicate [errors]"));
    }

    #[test]
    fn normalize_output_value_appends_newline_unless_empty_or_triple_quoted() {
        assert_eq!(normalize_output_value(""), "");
        assert_eq!(normalize_output_value("  \n\n  "), "");
        assert_eq!(normalize_output_value("(top a)\n"), "(top a)\n");
        assert_eq!(normalize_output_value("a\nb\n"), "a\nb\n");
        assert_eq!(
            normalize_output_value("\"\"\"no-newline\"\"\"\n"),
            "no-newline"
        );
        assert_eq!(
            normalize_output_value("\"\"\"with-newline\n\"\"\"\n"),
            "with-newline\n"
        );
        assert_eq!(
            normalize_output_value("\"\"\"  padded  \n\"\"\"\n"),
            "  padded  \n"
        );

        let descriptor = parse(concat!(
            "[type]\nParser\n\n",
            "[grammar]\ngrammar T;\ns : 'a';\n\n",
            "[start]\ns\n\n",
            "[input]\na\n\n",
            "[output]\n(s a)\n",
        ));
        assert_eq!(descriptor.runs[0].input, "a");
        assert_eq!(descriptor.runs[0].output, "(s a)\n");
    }

    #[test]
    fn print_tree_flag_renders_string_tree_for_parser_and_rejects_lexer() {
        let descriptor = parse(concat!(
            "[type]\nParser\n\n",
            "[grammar]\ngrammar T;\ns : 'a';\n\n",
            "[start]\ns\n\n",
            "[flags]\nprintTree\n\n",
            "[input]\na\n\n",
            "[output]\n(s a)\n",
        ));
        assert!(descriptor.print_tree());
        let main_rs = render_main_rs(&descriptor).expect("main.rs render");
        assert!(main_rs.contains("use dbt_antlr_runtime::recognizer::Recognizer;"));
        assert!(main_rs.contains("println!(\"{}\", string_tree(tree, parser.get_rule_names()))"));

        let without_flag = parse(concat!(
            "[type]\nParser\n\n",
            "[grammar]\ngrammar T;\ns : 'a';\n\n",
            "[start]\ns\n\n",
            "[input]\na\n",
        ));
        assert!(!without_flag.print_tree());
        let main_rs = render_main_rs(&without_flag).expect("main.rs render");
        assert!(!main_rs.contains("string_tree(tree,"));

        let ws = workspace_root();
        let lexer_with_flag = concat!(
            "[type]\nLexer\n\n",
            "[grammar]\nlexer grammar L;\nA : 'a';\n\n",
            "[flags]\nprintTree\n\n",
            "[input]\na\n",
        );
        let err = parse_descriptor("G".to_owned(), "C".to_owned(), lexer_with_flag, &ws)
            .expect_err("printTree on lexer must fail");
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        assert!(err.to_string().contains("printTree"));
    }

    #[test]
    fn grammar_file_loads_shared_grammars_and_validates_conflicts() {
        let ws = workspace_root();

        let unsound = parse(concat!(
            "[type]\nParser\n\n",
            "[grammarFile]\ncrates/dbt-antlr-runtime/grammars/parser/UnsoundSimple.g4\n\n",
            "[start]\ntop\n\n",
            "[flags]\nprintTree\n",
        ));
        assert_eq!(unsound.grammar_name, "UnsoundSimple");
        assert!(unsound.grammar.contains("grammar UnsoundSimple;"));

        let static_dfa = parse(concat!(
            "[type]\nParser\n\n",
            "[grammarFile]\ncrates/dbt-antlr-runtime/grammars/parser/StaticDFA.g4\n\n",
            "[start]\nstart\n",
        ));
        assert_eq!(static_dfa.grammar_name, "StaticDFA");

        let xml_lexer = parse(concat!(
            "[type]\nLexer\n\n",
            "[grammarFile]\ncrates/dbt-antlr-runtime/grammars/XMLLexer.g4\n",
        ));
        assert_eq!(xml_lexer.grammar_name, "XMLLexer");

        let both = concat!(
            "[type]\nParser\n\n",
            "[grammar]\ngrammar T;\ns : 'a';\n\n",
            "[grammarFile]\ncrates/dbt-antlr-runtime/grammars/CSV.g4\n",
        );
        let err = parse_descriptor("G".to_owned(), "C".to_owned(), both, &ws)
            .expect_err("both [grammar] and [grammarFile] must fail");
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);

        let neither = "[type]\nParser\n\n[input]\na\n";
        let err = parse_descriptor("G".to_owned(), "C".to_owned(), neither, &ws)
            .expect_err("missing grammar must fail");
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);

        let missing =
            "[type]\nParser\n\n[grammarFile]\ncrates/dbt-antlr-runtime/grammars/DoesNotExist.g4\n";
        let err = parse_descriptor("G".to_owned(), "C".to_owned(), missing, &ws)
            .expect_err("missing grammarFile must fail");
        assert_eq!(err.kind(), io::ErrorKind::NotFound);

        let empty_path = "[type]\nParser\n\n[grammarFile]\n\n";
        let err = parse_descriptor("G".to_owned(), "C".to_owned(), empty_path, &ws)
            .expect_err("empty grammarFile must fail");
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);

        let abs_path = "[type]\nParser\n\n[grammarFile]\n/tmp/Abs.g4\n";
        let err = parse_descriptor("G".to_owned(), "C".to_owned(), abs_path, &ws)
            .expect_err("absolute grammarFile must fail");
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        assert!(err.to_string().contains("workspace-relative"));

        let parent_path = "[type]\nParser\n\n[grammarFile]\n../outside/Escape.g4\n";
        let err = parse_descriptor("G".to_owned(), "C".to_owned(), parent_path, &ws)
            .expect_err("parent-dir grammarFile must fail");
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        assert!(err.to_string().contains("workspace-relative"));
    }

    #[test]
    fn grammar_name_skips_comments_and_rejects_invalid_headers() {
        assert_eq!(grammar_name("grammar Foo;\ns:'a';").unwrap(), "Foo");
        assert_eq!(grammar_name("lexer grammar Bar;\nA:'a';").unwrap(), "Bar");
        assert_eq!(grammar_name("parser grammar Baz ;\ns:'a';").unwrap(), "Baz");
        assert_eq!(
            grammar_name("// mentions grammar Fake;\n/* block grammar Fake2; */\ngrammar Real;\n")
                .unwrap(),
            "Real"
        );
        assert!(grammar_name("/* unterminated").is_err());
        assert!(grammar_name("grammar ;").is_err());
        assert!(grammar_name("grammar MissingSemi\ns:'a';").is_err());
        assert!(grammar_name("grammar 123;").is_err());
        assert!(grammar_name("lexer_grammar Wrong;").is_err());
    }

    #[test]
    fn load_descriptors_from_roots_merges_trees_applies_filters_and_rejects_duplicates() {
        let base = std::env::temp_dir().join(format!(
            "dbt-antlr-runtime-testsuite-unit-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&base);
        let corpus = base.join("corpus");
        let cases = base.join("cases");
        fs::create_dir_all(corpus.join("GroupA")).unwrap();
        fs::create_dir_all(cases.join("GroupA")).unwrap();
        fs::create_dir_all(cases.join("GroupB")).unwrap();
        fs::write(cases.join("README.md"), "# docs\n").unwrap();

        let desc = "[type]\nLexer\n\n[grammar]\nlexer grammar L;\nA:'a';\n\n[input]\na\n";
        fs::write(corpus.join("GroupA/FromCorpus.txt"), desc).unwrap();
        fs::write(cases.join("GroupA/FromCases.txt"), desc).unwrap();
        fs::write(cases.join("GroupB/Other.txt"), desc).unwrap();

        let ws = workspace_root();
        let all = load_descriptors_from_roots(&[&corpus, &cases], &ws, None, None, false)
            .expect("load both trees");
        let ids: Vec<String> = all.iter().map(Descriptor::id).collect();
        assert_eq!(
            ids,
            vec!["GroupA/FromCorpus", "GroupA/FromCases", "GroupB/Other"]
        );

        let group_a =
            load_descriptors_from_roots(&[&corpus, &cases], &ws, Some("GroupA"), None, false)
                .expect("filter by group");
        let ids: Vec<String> = group_a.iter().map(Descriptor::id).collect();
        assert_eq!(ids, vec!["GroupA/FromCorpus", "GroupA/FromCases"]);

        let single = load_descriptors_from_roots(
            &[&corpus, &cases],
            &ws,
            Some("GroupA"),
            Some("FromCases"),
            false,
        )
        .expect("filter by case");
        assert_eq!(single.len(), 1);
        assert_eq!(single[0].id(), "GroupA/FromCases");

        fs::write(cases.join("GroupA/FromCorpus.txt"), desc).unwrap();
        let dup_err = load_descriptors_from_roots(&[&corpus, &cases], &ws, None, None, false)
            .expect_err("duplicate id across trees must fail");
        assert_eq!(dup_err.kind(), io::ErrorKind::InvalidData);
        assert!(dup_err.to_string().contains("GroupA/FromCorpus"));

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn check_run_result_names_input_index_for_multi_input_failures() {
        let run = RunCase {
            input: "c b p a d x".to_owned(),
            output: "(top a)\n".to_owned(),
            errors: String::new(),
            ..RunCase::default()
        };
        let timeout_err = check_run_result(
            2,
            4,
            &run,
            SweepMode::FullLl,
            None,
            String::new(),
            String::new(),
        )
        .expect_err("timeout fails");
        assert_eq!(timeout_err.category, Category::RunCrash);
        assert!(timeout_err.headline().starts_with("input 2: "));
        assert!(timeout_err.detail.contains("input:\nc b p a d x\n"));

        let ok = Some(std::process::ExitStatus::default());
        let out_err = check_run_result(
            1,
            3,
            &run,
            SweepMode::FullLl,
            ok,
            "(top b)\n".to_owned(),
            String::new(),
        )
        .expect_err("stdout mismatch fails");
        assert_eq!(out_err.category, Category::RunDiffOutput);
        assert_eq!(out_err.headline(), "input 1: stdout mismatch");
        assert!(out_err.detail.contains("input:\nc b p a d x\n"));

        let err_err = check_run_result(
            0,
            3,
            &run,
            SweepMode::FullLl,
            ok,
            "(top a)\n".to_owned(),
            "line 1:0 error\n".to_owned(),
        )
        .expect_err("stderr mismatch fails");
        assert_eq!(err_err.category, Category::RunDiffErrors);
        assert_eq!(err_err.headline(), "input 0: stderr mismatch");

        let single_err = check_run_result(
            0,
            1,
            &run,
            SweepMode::FullLl,
            ok,
            "(top b)\n".to_owned(),
            String::new(),
        )
        .expect_err("single-input stdout mismatch fails");
        assert_eq!(single_err.headline(), "stdout mismatch");
    }

    #[test]
    fn per_mode_skip_sections_and_validation() {
        let descriptor = parse(concat!(
            "[type]\nParser\n\n",
            "[grammar]\ngrammar T;\ns:'a';\n\n",
            "[start]\ns\n\n",
            "[input]\na\n\n",
            "[skip.static-parser-dfa]\nparser table exception\n\n",
            "[skip.static-dfa-only]\ngenerator rejects G4S190\n",
        ));
        assert!(skip_reason(&descriptor, false, false, false).is_none());
        assert_eq!(
            skip_reason(&descriptor, false, true, false).as_deref(),
            Some("parser table exception")
        );
        assert_eq!(
            skip_reason(&descriptor, false, false, true).as_deref(),
            Some("generator rejects G4S190")
        );

        let ws = workspace_root();
        let empty_skip = "[type]\nLexer\n\n[grammar]\nlexer grammar L;\nA:'a';\n\n[skip]\n\n";
        let err = parse_descriptor("G".to_owned(), "C".to_owned(), empty_skip, &ws)
            .expect_err("empty [skip] must fail");
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        assert!(err.to_string().contains("non-empty reason"));

        let dup_skip = concat!(
            "[type]\nLexer\n\n[grammar]\nlexer grammar L;\nA:'a';\n\n",
            "[skip.static-dfa-only]\nfirst\n\n",
            "[skip.static-dfa-only]\nsecond\n",
        );
        let err = parse_descriptor("G".to_owned(), "C".to_owned(), dup_skip, &ws)
            .expect_err("duplicate [skip.static-dfa-only] must fail");
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
    }

    #[test]
    fn mode_baseline_inheritance_and_notes_enforcement() {
        let ws = workspace_root();
        let without_notes = concat!(
            "[type]\nParser\n\n",
            "[grammar]\ngrammar T;\ns:'a';\n\n",
            "[start]\ns\n\n",
            "[input]\na\n\n",
            "[output]\n(s a)\n\n",
            "[errors.static-parser-dfa]\ndiff error\n",
        );
        let err = parse_descriptor("G".to_owned(), "C".to_owned(), without_notes, &ws)
            .expect_err("static-parser-dfa override without [notes] must fail");
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        assert!(err.to_string().contains("[notes]"));

        let descriptor = parse(concat!(
            "[notes]\nDocumented static-parser-dfa recovery exception.\n\n",
            "[type]\nParser\n\n",
            "[grammar]\ngrammar T;\ns:'a' | 'b';\n\n",
            "[start]\ns\n\n",
            "[input]\na\n\n",
            "[output]\n(s a)\n\n",
            "[errors]\nll err\n\n",
            "[errors.static-parser-dfa]\nstatic err\n\n",
            "[output.static-dfa-only]\n(s a)\n\n",
            "[input]\nb\n\n",
            "[output]\n(s b)\n",
        ));

        let run0 = &descriptor.runs[0];
        assert_eq!(
            expected_baseline(run0, SweepMode::FullLl),
            Some(("(s a)\n", "ll err\n"))
        );
        assert_eq!(
            expected_baseline(run0, SweepMode::StaticParserDfa),
            Some(("(s a)\n", "static err\n"))
        );
        assert_eq!(
            expected_baseline(run0, SweepMode::StaticDfaOnly),
            Some(("(s a)\n", ""))
        );

        let run1 = &descriptor.runs[1];
        assert_eq!(
            expected_baseline(run1, SweepMode::StaticParserDfa),
            Some(("(s b)\n", ""))
        );
        assert_eq!(expected_baseline(run1, SweepMode::StaticDfaOnly), None);

        let missing = ensure_baselines_present(&descriptor, SweepMode::StaticDfaOnly)
            .expect_err("run 1 missing static-dfa-only baseline");
        assert_eq!(missing.category, Category::MissingBaseline);
        assert!(missing.headline().starts_with("input 1: "));
    }

    #[test]
    fn bless_descriptor_text_handles_single_multi_empty_and_idempotency() {
        let ws = workspace_root();

        let corpus_like = concat!(
            "# Preamble line\n",
            "[type]\nParser\n\n",
            "[grammar]\ngrammar T;\ns : 'a';\n\n",
            "[start]\ns\n\n",
            "[input]\na\n\n",
            "[output]\n\"\"\"(s a)\n\"\"\"\n\n",
            "[flags]\nprintTree\n",
        );
        let parsed = parse_descriptor("G".to_owned(), "C".to_owned(), corpus_like, &ws).unwrap();
        let blessed = bless_descriptor_text(
            corpus_like,
            SweepMode::StaticDfaOnly,
            &parsed.runs,
            &[("(s a)\n".to_owned(), String::new())],
        )
        .unwrap()
        .expect("bless adds missing static-dfa-only section");
        assert!(blessed.starts_with("# Preamble line\n"));
        assert!(blessed.contains("[output]\n\"\"\"(s a)\n\"\"\"\n\n[output.static-dfa-only]\n(s a)\n\n[flags]\nprintTree\n"));
        let reparsed = parse_descriptor("G".to_owned(), "C".to_owned(), &blessed, &ws).unwrap();
        assert_eq!(
            expected_baseline(&reparsed.runs[0], SweepMode::StaticDfaOnly),
            Some(("(s a)\n", ""))
        );
        assert_eq!(
            bless_descriptor_text(
                &blessed,
                SweepMode::StaticDfaOnly,
                &reparsed.runs,
                &[("(s a)\n".to_owned(), String::new())],
            )
            .unwrap(),
            None
        );

        let multi = concat!(
            "[type]\nParser\n\n",
            "[grammar]\ngrammar T;\ns : 'a' | 'b';\n\n",
            "[start]\ns\n\n",
            "[input]\na\n\n",
            "[output]\n(s a)\n\n",
            "[notes]\nSecond run has empty output and stderr.\n\n",
            "[input]\nb\n\n",
            "[input]\nc\n\n",
            "[output]\n(s c)\n",
        );
        let parsed = parse_descriptor("G".to_owned(), "M".to_owned(), multi, &ws).unwrap();
        let actual = vec![
            ("(s a)\n".to_owned(), String::new()),
            (String::new(), String::new()),
            ("no-nl".to_owned(), "  padded  \n".to_owned()),
        ];
        let blessed = bless_descriptor_text(multi, SweepMode::StaticDfaOnly, &parsed.runs, &actual)
            .unwrap()
            .expect("multi-input bless writes");
        let reparsed = parse_descriptor("G".to_owned(), "M".to_owned(), &blessed, &ws).unwrap();
        assert_eq!(
            expected_baseline(&reparsed.runs[0], SweepMode::StaticDfaOnly),
            Some(("(s a)\n", ""))
        );
        assert_eq!(
            expected_baseline(&reparsed.runs[1], SweepMode::StaticDfaOnly),
            Some(("", ""))
        );
        assert_eq!(
            expected_baseline(&reparsed.runs[2], SweepMode::StaticDfaOnly),
            Some(("no-nl", "  padded  \n"))
        );
        assert!(blessed.contains("[notes]\nSecond run has empty output and stderr.\n"));
        assert_eq!(
            bless_descriptor_text(&blessed, SweepMode::StaticDfaOnly, &reparsed.runs, &actual)
                .unwrap(),
            None
        );

        let updated = bless_descriptor_text(
            &blessed,
            SweepMode::StaticDfaOnly,
            &reparsed.runs,
            &[
                ("(s a)\n".to_owned(), String::new()),
                (String::new(), String::new()),
                ("(s c)\n".to_owned(), String::new()),
            ],
        )
        .unwrap()
        .expect("updating run 2 removes stale errors.static-dfa-only");
        assert!(!updated.contains("[errors.static-dfa-only]"));
        let reparsed2 = parse_descriptor("G".to_owned(), "M".to_owned(), &updated, &ws).unwrap();
        assert_eq!(
            expected_baseline(&reparsed2.runs[2], SweepMode::StaticDfaOnly),
            Some(("(s c)\n", ""))
        );

        let no_input = concat!(
            "[type]\nLexer\n\n",
            "[grammar]\nlexer grammar L;\nA:'a';\n\n",
            "[output]\n\"\"\"[@0,0:-1='<EOF>',<-1>,1:0]\n\"\"\"\n",
        );
        let parsed = parse_descriptor("G".to_owned(), "NI".to_owned(), no_input, &ws).unwrap();
        let blessed = bless_descriptor_text(
            no_input,
            SweepMode::StaticDfaOnly,
            &parsed.runs,
            &[("[@0,0:-1='<EOF>',<-1>,1:0]\n".to_owned(), String::new())],
        )
        .unwrap()
        .expect("no-input descriptor blesses cleanly");
        let reparsed = parse_descriptor("G".to_owned(), "NI".to_owned(), &blessed, &ws).unwrap();
        assert_eq!(
            expected_baseline(&reparsed.runs[0], SweepMode::StaticDfaOnly),
            Some(("[@0,0:-1='<EOF>',<-1>,1:0]\n", ""))
        );
    }

    #[test]
    fn bless_static_parser_dfa_writes_only_differences_and_prunes_stale_overrides() {
        let ws = workspace_root();
        let text = concat!(
            "[notes]\nDocumented exception.\n\n",
            "[type]\nParser\n\n",
            "[grammar]\ngrammar T;\ns:'a';\n\n",
            "[start]\ns\n\n",
            "[input]\na\n\n",
            "[output]\n(s a)\n\n",
            "[errors]\nll err\n",
        );
        let parsed = parse_descriptor("G".to_owned(), "SP".to_owned(), text, &ws).unwrap();
        assert_eq!(
            bless_descriptor_text(
                text,
                SweepMode::StaticParserDfa,
                &parsed.runs,
                &[("(s a)\n".to_owned(), "ll err\n".to_owned())],
            )
            .unwrap(),
            None
        );

        let blessed = bless_descriptor_text(
            text,
            SweepMode::StaticParserDfa,
            &parsed.runs,
            &[("(s a)\n".to_owned(), "static err\n".to_owned())],
        )
        .unwrap()
        .expect("writes only differing errors override");
        assert!(!blessed.contains("[output.static-parser-dfa]"));
        assert!(blessed.contains("[errors.static-parser-dfa]\nstatic err\n"));

        let reparsed = parse_descriptor("G".to_owned(), "SP".to_owned(), &blessed, &ws).unwrap();
        assert_eq!(
            reparsed.runs[0].static_parser_dfa,
            ModeBaseline {
                output: None,
                errors: Some("static err\n".to_owned()),
            }
        );

        let pruned = bless_descriptor_text(
            &blessed,
            SweepMode::StaticParserDfa,
            &reparsed.runs,
            &[("(s a)\n".to_owned(), "ll err\n".to_owned())],
        )
        .unwrap()
        .expect("prunes stale static-parser-dfa override");
        assert!(!pruned.contains("[errors.static-parser-dfa]"));
    }

    #[test]
    fn bless_full_ll_preserves_order_and_clears_removed_sections() {
        let ws = workspace_root();
        let text = concat!(
            "[type]\nParser\n\n",
            "[grammar]\ngrammar T;\ns:'a';\n\n",
            "[start]\ns\n\n",
            "[input]\na\n\n",
            "[output]\nold\n\n",
            "[errors]\nold err\n\n",
            "[output.static-dfa-only]\nsdo\n",
        );
        let parsed = parse_descriptor("G".to_owned(), "FL".to_owned(), text, &ws).unwrap();
        let blessed = bless_descriptor_text(
            text,
            SweepMode::FullLl,
            &parsed.runs,
            &[("new\n".to_owned(), String::new())],
        )
        .unwrap()
        .expect("FullLl bless updates [output] and drops [errors]");
        let out_pos = blessed.find("[output]\n").expect("[output] present");
        let sdo_pos = blessed
            .find("[output.static-dfa-only]\n")
            .expect("[output.static-dfa-only] present");
        assert!(
            out_pos < sdo_pos,
            "[output] stays before [output.static-dfa-only]"
        );
        assert!(!blessed.contains("[errors]"));
        let reparsed = parse_descriptor("G".to_owned(), "FL".to_owned(), &blessed, &ws).unwrap();
        assert_eq!(reparsed.runs[0].output, "new\n");
        assert_eq!(reparsed.runs[0].errors, "");
        assert_eq!(
            bless_descriptor_text(
                &blessed,
                SweepMode::FullLl,
                &reparsed.runs,
                &[("new\n".to_owned(), String::new())],
            )
            .unwrap(),
            None
        );
    }

    #[test]
    fn bless_preserves_crlf_and_rejects_unrepresentable_baselines() {
        let ws = workspace_root();
        let crlf = "[type]\r\nParser\r\n\r\n[grammar]\r\ngrammar T;\r\ns:'a';\r\n\r\n[start]\r\ns\r\n\r\n[input]\r\na\r\n\r\n[output]\r\n(s a)\r\n";
        let parsed = parse_descriptor("G".to_owned(), "CRLF".to_owned(), crlf, &ws).unwrap();
        let blessed = bless_descriptor_text(
            crlf,
            SweepMode::StaticDfaOnly,
            &parsed.runs,
            &[("(s a)\n".to_owned(), String::new())],
        )
        .unwrap()
        .expect("CRLF descriptor blesses");
        assert!(blessed.contains("[output.static-dfa-only]\r\n(s a)\r\n"));
        assert!(!blessed.replace("\r\n", "").contains('\n'));
        let reparsed = parse_descriptor("G".to_owned(), "CRLF".to_owned(), &blessed, &ws).unwrap();
        assert_eq!(
            expected_baseline(&reparsed.runs[0], SweepMode::StaticDfaOnly),
            Some(("(s a)\n", ""))
        );

        assert!(format_output_lines("a\r\nb\n").is_err());
        assert!(format_output_lines("[output]\n").is_err());
        assert!(format_output_lines("\"\"\"quoted").is_err());
        assert!(format_output_lines("a \"\"\" b").is_err());
        assert_eq!(
            format_output_lines("a \"\"\" b\n").unwrap(),
            vec!["a \"\"\" b"]
        );
    }

    #[test]
    fn trace_atn_skips_in_static_parser_and_static_dfa_only_modes() {
        let descriptor = parse(
            "[type]\nParser\n\n[grammar]\ngrammar T;\ns:'a';\n\n[start]\ns\n\n[input]\na\n\n[flags]\ntraceATN\n",
        );
        assert!(skip_reason(&descriptor, false, false, false).is_none());
        assert!(skip_reason(&descriptor, true, false, false).is_none());
        assert!(skip_reason(&descriptor, false, true, false).is_some());
        assert!(skip_reason(&descriptor, false, false, true).is_some());
    }

    #[test]
    fn cli_args_validate_corpus_flags_and_sweep_modes() {
        let conflict = Args::parse_from([
            "--corpus".to_owned(),
            "tests/runtime-testsuite/corpus".to_owned(),
            "--no-corpus".to_owned(),
        ])
        .expect_err("--corpus and --no-corpus must conflict");
        assert!(conflict.contains("--no-corpus"));

        let sdo = Args::parse_from([
            "--static-dfa-only".to_owned(),
            "--bless".to_owned(),
            "--no-corpus".to_owned(),
        ])
        .expect("valid flags");
        assert_eq!(sdo.sweep_mode(), SweepMode::StaticDfaOnly);
        assert!(sdo.uses_static_lexer());
        assert!(sdo.uses_static_parser());
        assert!(sdo.bless);
        assert!(sdo.corpus.is_none());

        let sp = Args::parse_from(["--static-parser-dfa".to_owned()]).expect("valid flags");
        assert_eq!(sp.sweep_mode(), SweepMode::StaticParserDfa);
        assert!(!sp.uses_static_lexer());
        assert!(sp.uses_static_parser());
    }

    #[test]
    fn combined_grammar_lexer_descriptor_uses_lexer_suffix() {
        let descriptor = parse(
            "[type]\nLexer\n\n[grammar]\ngrammar CSV;\nr : A ;\nA : 'a' ;\n\n[input]\na\n\n[output]\n",
        );
        let main_rs = render_main_rs(&descriptor).expect("renders");
        assert!(main_rs.contains("mod csvlexer;"), "{main_rs}");
        assert!(main_rs.contains("use csvlexer::CSVLexer;"), "{main_rs}");
    }
}
