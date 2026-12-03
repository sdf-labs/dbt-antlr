// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Konstantin Vyatkin
#![allow(clippy::print_stderr, clippy::print_stdout)]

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

/// Vendored case tree (`<Group>/<Name>.txt`) inside the testsuite package.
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

    let descriptors = load_descriptors(&args.corpus, &args)?;
    ensure_descriptors_loaded(&descriptors, &args.corpus)?;
    let mut summary = Summary::default();
    if args.static_lexer_dfa {
        println!("mode: static-lexer-dfa (generating every case with --static-lexer-dfa)");
    }
    if args.static_parser_dfa {
        println!("mode: static-parser-dfa (generating every case with --static-parser-dfa)");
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
        if let Some(reason) =
            skip_reason(&descriptor, args.static_lexer_dfa, args.static_parser_dfa)
        {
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
    let (passed, failures) = run_cases(&args, &context, &runnable);
    summary.passed = passed;
    summary.failed = failures.total();

    println!(
        "summary: {} passed, {} failed, {} skipped, {} run",
        summary.passed, summary.failed, summary.skipped, summary.ran
    );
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
fn run_cases(
    args: &Args,
    context: &SweepContext<'_>,
    runnable: &[Descriptor],
) -> (usize, Failures) {
    let jobs = args.jobs.clamp(1, runnable.len().max(1));
    let next = AtomicUsize::new(0);
    let tally = Mutex::new((0_usize, Failures::default()));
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
                    let failure = run_case(args, context, descriptor);
                    let mut tally = tally.lock().expect("result tally lock");
                    match failure {
                        None => tally.0 += 1,
                        Some(category) => tally.1.add(category),
                    }
                }
            });
        }
    });
    let tally = tally.lock().expect("result tally lock");
    (tally.0, tally.1.clone())
}

/// Runs one descriptor and reports its outcome; `println!`/`eprintln!` are
/// line-atomic, so per-case lines from parallel workers never interleave.
fn run_case(args: &Args, context: &SweepContext<'_>, descriptor: &Descriptor) -> Option<Category> {
    match run_descriptor(args, context, descriptor) {
        Ok(()) => {
            println!("PASS {}", descriptor.id());
            if let Err(error) = remove_descriptor_work_dir(args, descriptor) {
                eprintln!("warning: could not clean {}: {error}", descriptor.id());
            }
            None
        }
        Err(failure) => {
            // The full detail stays in the (preserved) case directory; the
            // console gets the category and the first lines of the detail.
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
            Some(failure.category)
        }
    }
}

/// Failure buckets reported per case, mirroring the pipeline stage that broke.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Category {
    /// `dbt-antlr-codegen` exited non-zero or reported diagnostics.
    ToolFail,
    /// `rustc` rejected the generated recognizer plus harness `main.rs`.
    CompileFail,
    /// The binary ran but stdout differed from the descriptor `[output]`.
    RunDiffOutput,
    /// The binary ran, stdout matched, but stderr differed from `[errors]`.
    RunDiffErrors,
    /// The binary exited non-zero (panic, abort) or hit the run timeout.
    RunCrash,
}

impl Category {
    const fn as_str(self) -> &'static str {
        match self {
            Self::ToolFail => "TOOL-FAIL",
            Self::CompileFail => "COMPILE-FAIL",
            Self::RunDiffOutput => "RUN-DIFF-OUTPUT",
            Self::RunDiffErrors => "RUN-DIFF-ERRORS",
            Self::RunCrash => "RUN-CRASH",
        }
    }

    const ALL: [Self; 5] = [
        Self::ToolFail,
        Self::CompileFail,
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
        fs::write(
            descriptor_work_dir(args, descriptor).join("failure.txt"),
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
/// Both sweep modes use this same build: neither static walker is
/// feature-gated, so generated `--static-lexer-dfa`/`--static-parser-dfa` code
/// compiles against the plain runtime rlib (the lexer side:
/// `static_lexer_dfa`, `LexerATNSimulator::set_static_tables`,
/// `LexerATNSimulatorManager::new_static_lexer`; the parser side:
/// `dfa::static_parser_dfa` and `BaseParser::dfa_predict`). The
/// generation-time builders behind `static-dfa-build` live inside the
/// generator binary, not in the rlib the cases link.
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

#[derive(Debug)]
struct Args {
    workspace_root: PathBuf,
    work_dir: PathBuf,
    /// Vendored case tree (`<Group>/<Name>.txt`) the sweep reads.
    corpus: PathBuf,
    group: Option<String>,
    case_name: Option<String>,
    limit: Option<usize>,
    keep: bool,
    /// Parallel case workers.
    jobs: usize,
    /// Generate every case with `--static-lexer-dfa` (static lexer DFA tables).
    static_lexer_dfa: bool,
    /// Generate every case with `--static-parser-dfa` (static parser SLL DFA
    /// tables).
    static_parser_dfa: bool,
    /// Cross-compile the runtime and each case for `wasm32-wasip1`.
    wasm32_wasip1: bool,
    /// Host command that executes each `.wasm` case in `--wasm32-wasip1` mode.
    wasi_runner: Option<Vec<String>>,
}

impl Args {
    fn parse() -> Result<Self, String> {
        let mut workspace_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .expect("testsuite package should live below the workspace root")
            .to_path_buf();
        let mut work_dir = None;
        let mut corpus = None;
        let mut group = None;
        let mut case_name = None;
        let mut limit = None;
        let mut keep = false;
        let mut jobs = None;
        let mut static_lexer_dfa = false;
        let mut static_parser_dfa = false;
        let mut wasm32_wasip1 = false;
        let mut wasi_runner = None;

        let mut iter = env::args().skip(1);
        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "--workspace-root" => {
                    workspace_root = PathBuf::from(next_arg(&mut iter, &arg)?);
                }
                "--work-dir" => {
                    work_dir = Some(PathBuf::from(next_arg(&mut iter, "--work-dir")?));
                }
                "--corpus" => corpus = Some(PathBuf::from(next_arg(&mut iter, "--corpus")?)),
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
                "--wasm32-wasip1" | "--wasm" => wasm32_wasip1 = true,
                "--wasi-runner" => {
                    wasi_runner = Some(next_arg(&mut iter, "--wasi-runner")?);
                }
                "--help" | "-h" => return Err(usage()),
                other => return Err(format!("unknown argument {other}\n\n{}", usage())),
            }
        }

        let current_dir = env::current_dir().map_err(|error| error.to_string())?;
        let workspace_root = absolutize(&current_dir, workspace_root);
        let corpus = absolutize(
            &current_dir,
            corpus.unwrap_or_else(|| workspace_root.join(VENDORED_CORPUS)),
        );

        // The default work dir is keyed on the generation mode so a
        // static-DFA sweep and an adaptive sweep (or two concurrent runs)
        // never wipe each other's case artifacts; the runtime rlib needs no
        // mode keying because the static walker is feature-ungated (both
        // modes compile cases against the same rlib — see prebuild_runtime).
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
                let mut name = match (static_lexer_dfa, static_parser_dfa) {
                    (true, true) => "dbt-antlr-runtime-testsuite-static-both-dfa",
                    (true, false) => "dbt-antlr-runtime-testsuite-static-lexer-dfa",
                    (false, true) => "dbt-antlr-runtime-testsuite-static-parser-dfa",
                    (false, false) => "dbt-antlr-runtime-testsuite",
                }
                .to_owned();
                if wasm32_wasip1 {
                    name.push_str("-wasm32-wasip1");
                }
                env::temp_dir().join(name)
            }),
        );
        // Every worker drives rustc of its own; past ~8 the extra workers
        // mostly fight each other for cores.
        let jobs = jobs.unwrap_or_else(|| {
            std::thread::available_parallelism().map_or(1, |cores| cores.get().min(8))
        });
        Ok(Self {
            workspace_root,
            work_dir,
            corpus,
            group,
            case_name,
            limit,
            keep,
            jobs,
            static_lexer_dfa,
            static_parser_dfa,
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
        "usage: runtime-testsuite [--corpus PATH] [--case Group/Name] [--group Group] [--limit N] ",
        "[--jobs N] [--keep] [--work-dir PATH] [--static-lexer-dfa] [--static-parser-dfa] ",
        "[--wasm32-wasip1] [--wasi-runner CMD] [--workspace-root PATH]\n\n",
        "Defaults: corpus tests/runtime-testsuite/corpus (vendored post-rendered cases, see ",
        "corpus/README.md); work dir $TMPDIR/dbt-antlr-runtime-testsuite, keyed -static-lexer-dfa ",
        "in --static-lexer-dfa mode; --jobs min(cores, 8)\n\n",
        "--static-lexer-dfa generates every case with --static-lexer-dfa (static lexer DFA ",
        "tables) and runs the same expected outputs, so the whole corpus doubles as a ",
        "static-vs-adaptive lexer differential. Descriptors flagged showDFA are skipped in this ",
        "mode: they print the lazily interned lexer DFA cache, which the static walker does not ",
        "populate — they introspect the adaptive engine, not lexer behavior. --static-parser-dfa ",
        "generates every case with --static-parser-dfa (static parser SLL DFA tables and the D5 ",
        "escape handoff) and runs the same expected outputs, so the corpus doubles as a parser ",
        "differential; showDiagnosticErrors/traceATN descriptors are skipped because they print ",
        "the adaptive ATN simulation the tables bypass.\n\n",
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
    failed: usize,
    skipped: usize,
}

#[derive(Clone, Debug)]
pub(crate) struct Descriptor {
    pub(crate) group: String,
    pub(crate) name: String,
    pub(crate) test_type: String,
    pub(crate) grammar_name: String,
    /// Final grammar text for generation (`[grammar]` section).
    pub(crate) grammar: String,
    pub(crate) start_rule: String,
    pub(crate) input: String,
    pub(crate) output: String,
    pub(crate) errors: String,
    pub(crate) flags: String,
    pub(crate) skip_targets: Vec<String>,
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

    /// The default is `LL` unless a `predictionMode=...` flag says
    /// otherwise.
    fn prediction_mode(&self) -> String {
        self.flag_lines()
            .find_map(|flag| flag.strip_prefix("predictionMode="))
            .unwrap_or("LL")
            .to_owned()
    }
}

/// Loads descriptor files in stable order and applies the CLI group/case
/// filters before parsing.
fn load_descriptors(root: &Path, args: &Args) -> io::Result<Vec<Descriptor>> {
    let mut descriptors = Vec::new();
    let mut group_dirs = sorted_children(root)?;
    group_dirs.retain(|entry| entry.path.is_dir());
    for group_dir in group_dirs {
        let group = group_dir.name;
        if args.group.as_ref().is_some_and(|wanted| wanted != &group) {
            continue;
        }

        let mut files = sorted_children(&group_dir.path)?;
        files.retain(|entry| entry.path.extension() == Some(OsStr::new("txt")));
        for file in files {
            let name = file.name.trim_end_matches(".txt").to_owned();
            if args
                .case_name
                .as_ref()
                .is_some_and(|wanted| wanted != &name)
            {
                continue;
            }
            let text = fs::read_to_string(&file.path)?;
            descriptors.push(parse_descriptor(group.clone(), name, &text)?);
        }
    }
    descriptors.extend(
        custom_descriptors::custom_descriptors()
            .into_iter()
            .filter(|descriptor| {
                args.group
                    .as_ref()
                    .is_none_or(|wanted| wanted == &descriptor.group)
                    && args
                        .case_name
                        .as_ref()
                        .is_none_or(|wanted| wanted == &descriptor.name)
            }),
    );
    Ok(descriptors)
}

fn ensure_descriptors_loaded(descriptors: &[Descriptor], root: &Path) -> io::Result<()> {
    if descriptors.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "no runtime-testsuite descriptors selected under {}; \
                 the checkout may be incomplete or the requested filters matched no cases",
                root.display()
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

/// Parses ANTLR runtime-testsuite descriptor text into the subset this harness
/// needs for execution and output comparison.
///
/// Text before the first `[section]` line is provenance and is ignored.
fn parse_descriptor(group: String, name: String, text: &str) -> io::Result<Descriptor> {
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
        test_type: "Lexer".to_owned(),
        grammar_name: String::new(),
        grammar: String::new(),
        start_rule: String::new(),
        input: String::new(),
        output: String::new(),
        errors: String::new(),
        flags: String::new(),
        skip_targets: Vec::new(),
        slave_grammars: Vec::new(),
    };

    for (section, value) in sections {
        let value = normalize_section_value(&value);
        match section.as_str() {
            "type" => descriptor.test_type = value,
            "grammar" => {
                descriptor.grammar_name = grammar_name(&value)?;
                descriptor.grammar = value;
            }
            "slaveGrammar" => {
                grammar_name(&value)?;
                descriptor.slave_grammars.push(value);
            }
            "input" => descriptor.input = value,
            "output" => descriptor.output = value,
            "errors" => descriptor.errors = value,
            "flags" => descriptor.flags = value,
            "start" => descriptor.start_rule = value,
            "skip" => {
                descriptor.skip_targets = value.split_whitespace().map(str::to_owned).collect();
            }
            "notes" => {}
            other => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("unknown descriptor section {other:?}"),
                ));
            }
        }
    }

    Ok(descriptor)
}

/// Returns a descriptor section name, deliberately excluding token display
/// output such as `[@0,...]`.
fn section_name(line: &str) -> Option<&str> {
    if line.starts_with('[') && line.ends_with(']') && line.len() > 2 {
        let name = &line[1..line.len() - 1];
        match name {
            "notes" | "type" | "grammar" | "slaveGrammar" | "start" | "input" | "output"
            | "errors" | "flags" | "skip" => Some(name),
            _ => None,
        }
    } else {
        None
    }
}

/// Trims sections and handles triple quotes, so expected stdout/stderr bytes
/// compare correctly.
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
    let first_line = grammar.lines().next().unwrap_or_default();
    let Some(start) = first_line.find("grammar ") else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("missing grammar declaration in {first_line:?}"),
        ));
    };
    let Some(stop) = first_line.find(';') else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("missing grammar declaration semicolon in {first_line:?}"),
        ));
    };
    Ok(first_line[start + "grammar ".len()..stop].to_owned())
}

/// Returns the reason to skip a descriptor, or `None` when it runs. A
/// `[skip]` section that lists the Rust target skips the descriptor. In
/// `static_lexer_dfa` mode, `showDFA` lexer descriptors are additionally
/// skipped: their expected output includes a dump of the DFA cache the
/// adaptive lexer simulator interns on demand, and the static walker never
/// interns those states (a fully static lexer elides the ATN entirely). The
/// dump inspects adaptive-engine internals, so the descriptor has no
/// static-mode meaning. Token output of those grammars still gets
/// differential coverage from their non-`showDFA` siblings.
fn skip_reason(
    descriptor: &Descriptor,
    static_lexer_dfa: bool,
    static_parser_dfa: bool,
) -> Option<String> {
    if descriptor
        .skip_targets
        .iter()
        .any(|target| target == "Rust")
    {
        return Some("[skip] section lists the Rust target".to_owned());
    }
    if !(descriptor.is_parser()
        || matches!(descriptor.test_type.as_str(), "Lexer" | "CompositeLexer"))
    {
        return Some(format!(
            "descriptor type {:?} is unknown",
            descriptor.test_type
        ));
    }
    if static_lexer_dfa && descriptor.show_dfa() {
        return Some(
            "showDFA prints the adaptive lexer DFA cache, which the static walker does not populate"
                .to_owned(),
        );
    }
    if static_parser_dfa && (descriptor.show_diagnostic_errors() || descriptor.trace_atn()) {
        return Some(
            "showDiagnosticErrors/traceATN print the adaptive ATN simulation, which the static parser tables bypass"
                .to_owned(),
        );
    }
    None
}

/// Runs one descriptor through the full pipeline: `dbt-antlr` codegen, harness
/// `main.rs`, `rustc` against the prebuilt runtime rlib, execution, and output
/// comparison.
fn run_descriptor(
    args: &Args,
    context: &SweepContext<'_>,
    descriptor: &Descriptor,
) -> Result<(), Failure> {
    let case_dir = descriptor_work_dir(args, descriptor);
    if case_dir.exists() {
        fs::remove_dir_all(&case_dir).map_err(harness_io("case dir reset"))?;
    }
    fs::create_dir_all(&case_dir).map_err(harness_io("case dir create"))?;

    // Case grammars are post-rendered in the vendored corpus, so they reach
    // the generator as-is.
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
    if context.args.static_lexer_dfa {
        command.arg("--static-lexer-dfa");
    }
    if context.args.static_parser_dfa {
        command.arg("--static-parser-dfa");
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
    let lexer_name = if is_parser {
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

/// Writes `[input]` to `input.txt`, runs the case binary with that path as
/// argv[1], and compares stdout and stderr exactly against `[output]` and
/// `[errors]`.
fn execute_case(args: &Args, case_dir: &Path, descriptor: &Descriptor) -> Result<(), Failure> {
    let input_path = case_dir.join("input.txt");
    fs::write(&input_path, &descriptor.input).map_err(harness_io("input write"))?;
    let binary = if args.wasm32_wasip1 {
        case_dir.join("target/debug/Rust.wasm")
    } else {
        case_dir.join(format!("target/debug/Rust{}", env::consts::EXE_SUFFIX))
    };
    let (status, stdout, stderr) = run_binary(args, &binary, &input_path)?;
    let output = String::from_utf8_lossy(&stdout).into_owned();
    let errors = String::from_utf8_lossy(&stderr).into_owned();
    match status {
        None => {
            return Err(Failure::new(
                Category::RunCrash,
                format!(
                    "case binary exceeded the {}s run timeout and was killed\nstdout:\n{output}\nstderr:\n{errors}",
                    RUN_TIMEOUT.as_secs()
                ),
            ));
        }
        Some(status) if !status.success() => {
            return Err(Failure::new(
                Category::RunCrash,
                format!("case binary exited with {status}\nstdout:\n{output}\nstderr:\n{errors}"),
            ));
        }
        _ => {}
    }
    if output != descriptor.output {
        return Err(Failure::new(
            Category::RunDiffOutput,
            format!(
                "stdout mismatch\nexpected stdout:\n{}\nactual stdout:\n{output}",
                descriptor.output
            ),
        ));
    }
    if errors != descriptor.errors {
        return Err(Failure::new(
            Category::RunDiffErrors,
            format!(
                "stderr mismatch\nexpected stderr:\n{}\nactual stderr:\n{errors}",
                descriptor.errors
            ),
        ));
    }
    Ok(())
}

/// The captured result of a case binary run: exit status (`None` on
/// timeout), stdout, and stderr.
type RunOutput = (Option<std::process::ExitStatus>, Vec<u8>, Vec<u8>);

/// Runs the case binary, enforcing a wall-clock timeout so one pathological
/// case cannot stall the sweep. Returns `None` for the status on timeout.
///
/// stdout and stderr stream to files instead of pipes: a child that writes
/// more than the OS pipe buffer while the parent polls `try_wait` would
/// block in `write` forever and deadlock until the timeout (the
/// antlr/antlr4#1863 regression case emits ~100KB of token dump).
fn run_binary(args: &Args, binary: &Path, input: &Path) -> Result<RunOutput, Failure> {
    let case_dir = input.parent().unwrap_or_else(|| Path::new("."));
    let stdout_path = case_dir.join("stdout.txt");
    let stderr_path = case_dir.join("stderr.txt");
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
        .stdout(Stdio::from(capture(&stdout_path)?))
        .stderr(Stdio::from(capture(&stderr_path)?))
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
    Ok((status, drain(&stdout_path), drain(&stderr_path)))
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
        Descriptor, ensure_descriptors_loaded, json_array_strings, json_string_value,
        parse_descriptor, parse_runtime_artifact, render_main_rs, resolve_wasi_runner, skip_reason,
        sorted_children,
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

    #[test]
    fn empty_descriptor_selection_is_rejected() {
        let error = ensure_descriptors_loaded(&[], Path::new("/tmp/descriptors"))
            .expect_err("an empty runtime-suite selection must not pass");
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        assert!(error.to_string().contains("/tmp/descriptors"));
    }

    fn parse(text: &str) -> Descriptor {
        parse_descriptor("Group".to_owned(), "Case".to_owned(), text)
            .expect("test descriptor parses")
    }

    #[test]
    fn skip_section_marks_rust_target() {
        let descriptor = parse(
            "[type]\nLexer\n\n[grammar]\nlexer grammar L;\nA:'a';\n\n[input]\na\n\n[output]\nx\n\n[skip]\nGo\nRust\n",
        );
        assert_eq!(descriptor.skip_targets, ["Go", "Rust"]);
        assert!(skip_reason(&descriptor, false, false).is_some());
        assert!(skip_reason(&descriptor, true, false).is_some());
        assert!(skip_reason(&descriptor, false, true).is_some());
    }

    #[test]
    fn absent_skip_section_keeps_case_runnable() {
        let descriptor = parse(
            "[type]\nLexer\n\n[grammar]\nlexer grammar L;\nA:'a';\n\n[input]\na\n\n[output]\nx\n",
        );
        assert_eq!(descriptor.skip_targets, Vec::<String>::new());
        assert!(skip_reason(&descriptor, false, false).is_none());
        assert!(skip_reason(&descriptor, true, false).is_none());
        assert!(skip_reason(&descriptor, false, true).is_none());
    }

    #[test]
    fn show_dfa_skips_only_in_static_lexer_dfa_mode() {
        let descriptor = parse(
            "[type]\nLexer\n\n[grammar]\nlexer grammar L;\nA:'a';\n\n[input]\na\n\n[output]\nx\n\n[flags]\nshowDFA\n",
        );
        assert!(skip_reason(&descriptor, false, false).is_none());
        assert!(skip_reason(&descriptor, false, true).is_none());
        let reason = skip_reason(&descriptor, true, false).expect("showDFA skips in static mode");
        assert!(reason.contains("showDFA"));
    }

    #[test]
    fn show_diagnostic_errors_skips_only_in_static_parser_dfa_mode() {
        let descriptor = parse(
            "[type]\nParser\n\n[grammar]\ngrammar T;\ns:'a';\n\n[input]\na\n\n[output]\nx\n\n[flags]\nshowDiagnosticErrors\n",
        );
        assert!(skip_reason(&descriptor, false, false).is_none());
        assert!(skip_reason(&descriptor, true, false).is_none());
        let reason = skip_reason(&descriptor, false, true)
            .expect("showDiagnosticErrors skips in static parser mode");
        assert!(reason.contains("showDiagnosticErrors"));
    }

    #[test]
    fn every_case_renders_a_clean_main_rs() {
        let corpus = corpus_cases()
            .into_iter()
            .map(|(group, name, text)| {
                parse_descriptor(group.clone(), name.clone(), &text)
                    .unwrap_or_else(|error| panic!("{group}/{name}: {error}"))
            })
            .collect::<Vec<_>>();
        for descriptor in corpus
            .iter()
            .chain(super::custom_descriptors::custom_descriptors().iter())
        {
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

    /// `(Group, Name, file text)` for every vendored corpus file, in the order
    /// the sweep reads them.
    fn corpus_cases() -> Vec<(String, String, String)> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("corpus");
        let mut cases = Vec::new();
        for group_dir in sorted_children(&root).expect("corpus group directories") {
            if !group_dir.path.is_dir() {
                continue;
            }
            for file in sorted_children(&group_dir.path).expect("corpus case files") {
                if file.path.extension() != Some(OsStr::new("txt")) {
                    continue;
                }
                let name = file.name.trim_end_matches(".txt").to_owned();
                let text = fs::read_to_string(&file.path).expect("corpus file read");
                cases.push((group_dir.name.clone(), name, text));
            }
        }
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
        let cases = corpus_cases();
        for (group, name, text) in &cases {
            let descriptor = parse_descriptor(group.clone(), name.clone(), text)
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
                !descriptor.input.contains("Vendored conformance corpus"),
                "{group}/{name} [input] took the provenance preamble"
            );
            for (index, slave) in descriptor.slave_grammars.iter().enumerate() {
                assert!(
                    super::grammar_name(slave).is_ok(),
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
}
