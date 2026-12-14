// SPDX-License-Identifier: BSD-3-Clause

//! Runtime conformance test harness for `dbt-antlr`.
//!
//! Usage:
//! ```text
//!   runtime-testsuite [OPTIONS]
//! ```
//!
//! By default, the harness runs all three sweep modes (adaptive, static-dfa,
//! and static-dfa-only). Pass one or more mode flags to limit the sweep to
//! specific modes.
//!
//! By default, the harness prints one progress mark for each case: `.` for a
//! pass, `F` for a failure, and `B` for a blessed baseline. The lines wrap at
//! 80 columns. The failure details come after the marks.
//!
//! Sweep modes:
//! ```text
//!   --adaptive                Run adaptive lexer and parser (full LL)
//!   --static-lexer-dfa        Generate static lexer DFA tables
//!   --static-parser-dfa       Generate static parser SLL DFA tables
//!   --static-dfa-only         Generate static lexer and parser tables with no fallback
//! ```
//!
//! Selection:
//! ```text
//!   --corpus PATH             Override the vendored corpus directory
//!                             (default: tests/runtime-testsuite/corpus)
//!   --no-corpus               Skip the vendored corpus directory
//!   --cases PATH              Override the local cases directory
//!                             (default: tests/runtime-testsuite/cases)
//!   --group GROUP             Run only cases in GROUP
//!   --case [GROUP/]NAME       Run only one case
//!   --limit N                 Run at most N runnable cases per mode
//! ```
//!
//! Execution and output:
//! ```text
//!   -q, --quiet               Print no progress marks
//!   -v, --verbose             Print one line for each case, and list unsupported cases
//!   --jobs N                  Set worker thread count (default: available CPU cores)
//!   --keep                    Keep generated case directories after a pass
//!   --bless                   Update baseline sections in place (requires one mode)
//!   --work-dir PATH           Override the temporary work directory
//!                             (default: $TMPDIR/dbt-antlr-runtime-testsuite)
//!   --workspace-root PATH     Override the workspace root directory
//!   --wasm32-wasip1, --wasm   Cross-compile cases for wasm32-wasip1
//!   --wasi-runner CMD         Override the WASI runner
//!                             (default: $CARGO_TARGET_WASM32_WASIP1_RUNNER
//!                             or `wasmtime --dir .`)
//!   -h, --help                Print this help message
//! ```
//!
//! Mode details:
//!
//! - `--static-lexer-dfa` with `--static-parser-dfa` selects one hybrid
//!   `static-dfa` sweep mode.
//! - `--static-parser-dfa` inherits full-LL baselines unless a descriptor defines
//!   a documented `[output.static-parser-dfa]` or `[errors.static-parser-dfa]`
//!   override.
//! - `--static-dfa-only` never inherits from full LL. Every run requires an
//!   explicit `[output.static-dfa-only]` or `[errors.static-dfa-only]` section.

#![allow(clippy::print_stderr, clippy::print_stdout)]

use std::collections::HashSet;
use std::env;
use std::ffi::OsStr;
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Output, Stdio};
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
const MAX_COMPILE_BATCH: usize = 24;
const HUGE_GRAMMAR_BYTES: usize = 4_096;

fn main() -> ExitCode {
    let args = match Args::parse() {
        Ok(ParseOutcome::Run(args)) => *args,
        Ok(ParseOutcome::Help) => {
            println!("{}", usage());
            return ExitCode::SUCCESS;
        }
        Err(message) => {
            eprintln!("error: {message}");
            return ExitCode::FAILURE;
        }
    };
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &Args) -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir_all(&args.work_dir)?;
    for &mode in &args.modes {
        let mode_dir = args.work_dir.join(mode.as_str());
        if mode_dir.exists() && !args.keep {
            fs::remove_dir_all(&mode_dir)?;
        }
        fs::create_dir_all(&mode_dir)?;
    }
    let batches_dir = args.work_dir.join("_batches");
    if batches_dir.exists() && !args.keep {
        fs::remove_dir_all(&batches_dir)?;
    }
    fs::create_dir_all(&batches_dir)?;

    let descriptors = load_descriptors(args)?;
    let roots = args.descriptor_roots();
    ensure_descriptors_loaded(&descriptors, &roots)?;
    let mode_list: Vec<&str> = args.modes.iter().map(|mode| mode.as_str()).collect();
    println!("modes: {}", mode_list.join(", "));
    if args.bless {
        println!("mode: bless (updating baselines in place)");
    }
    if let Some(runner) = &args.wasi_runner {
        println!(
            "mode: wasm32-wasip1 (cross-compiling cases for {WASM32_WASIP1_TARGET}, runner: {})",
            runner.join(" ")
        );
    }

    print!("Building shared artifacts... ");
    let _ = io::Write::flush(&mut io::stdout());
    let context = match SweepContext::prepare(args) {
        Ok(context) => {
            println!("Done!");
            context
        }
        Err(error) => {
            println!("Failed!");
            return Err(error.into());
        }
    };

    println!("Running test cases...");
    let mut summary = Summary::new(&args.modes);
    let mut runnable = Vec::new();
    for (mode_index, &mode) in args.modes.iter().enumerate() {
        let mut mode_runnable = 0;
        for descriptor in &descriptors {
            if args.limit.is_some_and(|limit| mode_runnable >= limit) {
                break;
            }
            if let Some(skip) = skip_reason(descriptor, mode) {
                match skip.kind {
                    SkipKind::Skipped => {
                        summary.modes[mode_index].1.skipped += 1;
                        println!("skip [{mode}] {}: {}", descriptor.id(), skip.reason);
                    }
                    SkipKind::Unsupported => {
                        summary.modes[mode_index].1.unsupported += 1;
                        if args.verbosity == Verbosity::Verbose {
                            println!("unsupported [{mode}] {}: {}", descriptor.id(), skip.reason);
                        }
                    }
                }
                continue;
            }
            runnable.push((mode_index, mode, descriptor));
            mode_runnable += 1;
        }
        summary.modes[mode_index].1.ran = mode_runnable;
    }

    let reporter = Reporter::new(args.verbosity);
    let failures = run_cases(args, &context, &reporter, &runnable, &mut summary);
    reporter.finish();
    println!("{}", summary.format_line(args.bless));
    if summary.total_failed() > 0 {
        println!("failures: {failures}");
    }

    if summary.total_failed() == 0 {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "{} runtime-testsuite case(s) failed",
            summary.total_failed()
        ))
        .into())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum RunOutcome {
    Passed,
    Blessed { note: Option<&'static str> },
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum Verbosity {
    Quiet,
    #[default]
    Normal,
    Verbose,
}

const PROGRESS_WIDTH: usize = 80;

/// Serializes the per-case output of the worker threads.
struct Reporter<W: io::Write = io::Stdout> {
    verbosity: Verbosity,
    state: Mutex<ReporterState<W>>,
}

struct ReporterState<W> {
    out: W,
    column: usize,
    deferred: Vec<String>,
}

impl Reporter {
    fn new(verbosity: Verbosity) -> Self {
        Self::with_writer(verbosity, io::stdout())
    }
}

impl<W: io::Write> Reporter<W> {
    fn with_writer(verbosity: Verbosity, out: W) -> Self {
        Self {
            verbosity,
            state: Mutex::new(ReporterState {
                out,
                column: 0,
                deferred: Vec::new(),
            }),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, ReporterState<W>> {
        self.state.lock().expect("reporter lock")
    }

    fn passed(&self, mode: SweepMode, descriptor: &Descriptor) {
        match self.verbosity {
            Verbosity::Quiet => {}
            Verbosity::Normal => self.lock().mark('.'),
            Verbosity::Verbose => self
                .lock()
                .line(&format!("PASS [{mode}] {}", descriptor.id())),
        }
    }

    fn blessed(&self, mode: SweepMode, descriptor: &Descriptor, note: Option<&str>) {
        let mut report = format!("BLESS [{mode}] {}", descriptor.id());
        if let Some(note) = note {
            let _ = write!(report, "\nnote [{mode}] {}: {note}", descriptor.id());
        }
        self.report('B', report);
    }

    fn failed(&self, report: String) {
        self.report('F', report);
    }

    fn report(&self, mark: char, report: String) {
        let mut state = self.lock();
        if self.verbosity == Verbosity::Normal {
            state.mark(mark);
            state.deferred.push(report);
        } else {
            state.line(&report);
        }
    }

    fn warning(&self, message: &str) {
        let mut state = self.lock();
        state.end_line();
        eprintln!("warning: {message}");
    }

    fn finish(&self) {
        let mut state = self.lock();
        state.end_line();
        for report in std::mem::take(&mut state.deferred) {
            state.line(&report);
        }
    }
}

impl<W: io::Write> ReporterState<W> {
    fn mark(&mut self, mark: char) {
        let _ = write!(self.out, "{mark}");
        self.column += 1;
        if self.column >= PROGRESS_WIDTH {
            let _ = writeln!(self.out);
            self.column = 0;
        }
        let _ = self.out.flush();
    }

    fn end_line(&mut self) {
        if self.column > 0 {
            let _ = writeln!(self.out);
            self.column = 0;
        }
        let _ = self.out.flush();
    }

    fn line(&mut self, text: &str) {
        self.end_line();
        let _ = writeln!(self.out, "{text}");
        let _ = self.out.flush();
    }
}

type RunnableCase<'a> = (usize, SweepMode, &'a Descriptor);

fn descriptor_grammar_bytes(descriptor: &Descriptor) -> usize {
    descriptor.grammar.len()
        + descriptor
            .slave_grammars
            .iter()
            .map(String::len)
            .sum::<usize>()
}

fn plan_batches<'a>(runnable: &[RunnableCase<'a>], jobs: usize) -> Vec<Vec<RunnableCase<'a>>> {
    let mut batches: Vec<Vec<RunnableCase<'a>>> = Vec::new();
    let mut by_mode: Vec<Vec<RunnableCase<'a>>> = Vec::new();
    let mut normal_count = 0_usize;

    for &item in runnable {
        let (mode_index, _, descriptor) = item;
        if descriptor_grammar_bytes(descriptor) > HUGE_GRAMMAR_BYTES {
            batches.push(vec![item]);
            continue;
        }
        if by_mode.len() <= mode_index {
            by_mode.resize_with(mode_index + 1, Vec::new);
        }
        by_mode[mode_index].push(item);
        normal_count += 1;
    }

    let target_batch = (normal_count / jobs.saturating_mul(2).max(1)).clamp(1, MAX_COMPILE_BATCH);
    for group in by_mode {
        for chunk in group.chunks(target_batch) {
            batches.push(chunk.to_vec());
        }
    }

    batches.sort_by_cached_key(|batch| {
        std::cmp::Reverse(
            batch
                .iter()
                .map(|(_, _, descriptor)| descriptor_grammar_bytes(descriptor))
                .sum::<usize>(),
        )
    });
    batches
}

/// Runs runnable `(mode, descriptor)` pairs on a worker pool.
///
/// Workers compile normal cases in batches under `_batches/batch_<N>` against
/// the prebuilt runtime rlib, then execute each case as an isolated subprocess.
/// A failed batch compilation falls back to standalone per-case compilation.
fn run_cases(
    args: &Args,
    context: &SweepContext<'_>,
    reporter: &Reporter,
    runnable: &[RunnableCase<'_>],
    summary: &mut Summary,
) -> Failures {
    let batches = plan_batches(runnable, args.jobs);
    let jobs = args.jobs.clamp(1, batches.len().max(1));
    let next = AtomicUsize::new(0);
    let tally = Mutex::new((
        vec![(0_usize, 0_usize, 0_usize); summary.modes.len()],
        Failures::default(),
    ));
    std::thread::scope(|scope| {
        for _ in 0..jobs {
            let next = &next;
            let tally = &tally;
            let batches = &batches;
            scope.spawn(move || {
                loop {
                    let batch_index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(batch) = batches.get(batch_index) else {
                        break;
                    };
                    let batch_results = if batch.len() == 1 {
                        let (mode_index, mode, descriptor) = batch[0];
                        vec![(
                            mode_index,
                            run_case(args, context, reporter, mode, descriptor),
                        )]
                    } else {
                        run_batch(args, context, reporter, batch_index, batch)
                    };
                    let mut tally = tally.lock().expect("result tally lock");
                    for (mode_index, outcome) in batch_results {
                        match outcome {
                            Ok(RunOutcome::Passed) => tally.0[mode_index].0 += 1,
                            Ok(RunOutcome::Blessed { .. }) => tally.0[mode_index].1 += 1,
                            Err(category) => {
                                tally.0[mode_index].2 += 1;
                                tally.1.add(category);
                            }
                        }
                    }
                }
            });
        }
    });
    let tally = tally.lock().expect("result tally lock");
    for (mode_index, &(passed, blessed, failed)) in tally.0.iter().enumerate() {
        let mode_summary = &mut summary.modes[mode_index].1;
        mode_summary.passed = passed;
        mode_summary.blessed = blessed;
        mode_summary.failed = failed;
    }
    tally.1.clone()
}

fn finish_case_result(
    args: &Args,
    reporter: &Reporter,
    mode: SweepMode,
    descriptor: &Descriptor,
    result: Result<RunOutcome, Failure>,
) -> Result<RunOutcome, Category> {
    match result {
        Ok(outcome) => {
            match &outcome {
                RunOutcome::Passed => reporter.passed(mode, descriptor),
                RunOutcome::Blessed { note } => reporter.blessed(mode, descriptor, *note),
            }
            if let Err(error) = maybe_remove_descriptor_work_dir(args, mode, descriptor) {
                reporter.warning(&format!(
                    "could not clean [{mode}] {}: {error}",
                    descriptor.id()
                ));
            }
            Ok(outcome)
        }
        Err(failure) => {
            let detail = failure.detail_lines(20);
            let mut report = format!(
                "{} [{mode}] {}: {}",
                failure.category,
                descriptor.id(),
                failure.headline()
            );
            if !detail.is_empty() {
                report.push('\n');
                report.push_str(&detail);
            }
            reporter.failed(report);
            if let Err(error) = failure.persist(args, mode, descriptor) {
                reporter.warning(&format!(
                    "could not record [{mode}] {}: {error}",
                    descriptor.id()
                ));
            }
            Err(failure.category)
        }
    }
}

fn run_batch(
    args: &Args,
    context: &SweepContext<'_>,
    reporter: &Reporter,
    batch_index: usize,
    batch: &[RunnableCase<'_>],
) -> Vec<(usize, Result<RunOutcome, Category>)> {
    let batch_dir = args
        .work_dir
        .join("_batches")
        .join(format!("batch_{batch_index}"));
    let batch_src = batch_dir.join("src");
    if (batch_dir.exists() && fs::remove_dir_all(&batch_dir).is_err())
        || fs::create_dir_all(&batch_src).is_err()
    {
        return batch
            .iter()
            .map(|&(mode_index, mode, descriptor)| {
                (
                    mode_index,
                    run_case(args, context, reporter, mode, descriptor),
                )
            })
            .collect();
    }

    let mut results = Vec::with_capacity(batch.len());
    let mut survivors: Vec<(usize, usize, SweepMode, &Descriptor, PathBuf)> =
        Vec::with_capacity(batch.len());

    for (slot, &(mode_index, mode, descriptor)) in batch.iter().enumerate() {
        let slot_src = batch_src.join(format!("c{slot}"));
        match prepare_case_sources(args, context, mode, descriptor, &slot_src, false) {
            Ok(case_dir) => survivors.push((slot, mode_index, mode, descriptor, case_dir)),
            Err(failure) => results.push((
                mode_index,
                finish_case_result(args, reporter, mode, descriptor, Err(failure)),
            )),
        }
    }

    if survivors.is_empty() {
        if !args.keep {
            let _ = fs::remove_dir_all(&batch_dir);
        }
        return results;
    }

    if survivors.len() == 1 {
        if !args.keep {
            let _ = fs::remove_dir_all(&batch_dir);
        }
        let (_, mode_index, mode, descriptor, _) = survivors[0];
        results.push((
            mode_index,
            run_case(args, context, reporter, mode, descriptor),
        ));
        return results;
    }

    let slots: Vec<usize> = survivors.iter().map(|&(slot, ..)| slot).collect();
    let main_write = fs::write(batch_src.join("main.rs"), render_batch_main_rs(&slots));
    let compiled = main_write.is_ok() && compile_crate(context, &batch_dir, "Batch").is_ok();
    if !compiled {
        if !args.keep {
            let _ = fs::remove_dir_all(&batch_dir);
        }
        for (_, mode_index, mode, descriptor, _) in survivors {
            results.push((
                mode_index,
                run_case(args, context, reporter, mode, descriptor),
            ));
        }
        return results;
    }

    let binary = crate_binary_path(args, &batch_dir, "Batch");
    let mut had_failure = false;
    for (slot, mode_index, mode, descriptor, case_dir) in survivors {
        let slot_arg = slot.to_string();
        let outcome = execute_case(args, mode, &case_dir, &binary, Some(&slot_arg), descriptor)
            .map_err(|mut failure| {
                let _ = write!(
                    failure.detail,
                    "\nbatch: _batches/batch_{batch_index} (slot c{slot})"
                );
                failure
            });
        let outcome = finish_case_result(args, reporter, mode, descriptor, outcome);
        if outcome.is_err() {
            had_failure = true;
        }
        results.push((mode_index, outcome));
    }

    if !args.keep && !had_failure {
        let _ = fs::remove_dir_all(&batch_dir);
    }
    results
}

fn render_batch_main_rs(slots: &[usize]) -> String {
    let mut out = String::new();
    for &slot in slots {
        let _ = writeln!(out, "mod c{slot};");
    }
    out.push_str(
        "\nfn main() {\n    let mut args = std::env::args().skip(1);\n    let slot = args.next().expect(\"missing batch slot\");\n    let input = args.next().expect(\"missing input path\");\n    match slot.as_str() {\n",
    );
    for &slot in slots {
        let _ = writeln!(out, "        \"{slot}\" => c{slot}::run(&input),");
    }
    out.push_str("        other => panic!(\"unknown batch slot {other}\"),\n    }\n}\n");
    out
}

fn run_case(
    args: &Args,
    context: &SweepContext<'_>,
    reporter: &Reporter,
    mode: SweepMode,
    descriptor: &Descriptor,
) -> Result<RunOutcome, Category> {
    finish_case_result(
        args,
        reporter,
        mode,
        descriptor,
        run_descriptor(args, context, mode, descriptor),
    )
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
    fn persist(&self, args: &Args, mode: SweepMode, descriptor: &Descriptor) -> io::Result<()> {
        let dir = descriptor_work_dir(args, mode, descriptor);
        fs::create_dir_all(&dir)?;
        fs::write(
            dir.join("failure.txt"),
            format!(
                "{} [{mode}] {}\n{}",
                self.category,
                descriptor.id(),
                self.detail
            ),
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
/// prebuilt `dbt-antlr-codegen` executable and the prebuilt `dbt-antlr-runtime`
/// runtime that every case compiles against.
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
            .arg("--release")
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
        .ok_or_else(|| io::Error::other("cargo did not report the dbt-antlr-codegen executable"))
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
        .arg("--release")
        .arg("--config")
        .arg("profile.release.debug-assertions=true")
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
    Adaptive,
    StaticLexerDfa,
    StaticParserDfa,
    StaticDfa,
    StaticDfaOnly,
}

impl SweepMode {
    const DEFAULT_ALL: [Self; 3] = [Self::Adaptive, Self::StaticDfa, Self::StaticDfaOnly];

    const fn as_str(self) -> &'static str {
        match self {
            Self::Adaptive => "adaptive",
            Self::StaticLexerDfa => "static-lexer-dfa",
            Self::StaticParserDfa => "static-parser-dfa",
            Self::StaticDfa => "static-dfa",
            Self::StaticDfaOnly => "static-dfa-only",
        }
    }

    const fn uses_static_lexer(self) -> bool {
        matches!(
            self,
            Self::StaticLexerDfa | Self::StaticDfa | Self::StaticDfaOnly
        )
    }

    const fn uses_static_parser(self) -> bool {
        matches!(
            self,
            Self::StaticParserDfa | Self::StaticDfa | Self::StaticDfaOnly
        )
    }

    const fn is_static_dfa_only(self) -> bool {
        matches!(self, Self::StaticDfaOnly)
    }

    const fn codegen_args(self) -> &'static [&'static str] {
        match self {
            Self::Adaptive => &[],
            Self::StaticLexerDfa => &["--static-lexer-dfa"],
            Self::StaticParserDfa => &["--static-parser-dfa"],
            Self::StaticDfa => &["--static-lexer-dfa", "--static-parser-dfa"],
            Self::StaticDfaOnly => &["--static-dfa-only"],
        }
    }
}

impl std::fmt::Display for SweepMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug)]
enum ParseOutcome {
    Run(Box<Args>),
    Help,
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
    verbosity: Verbosity,
    bless: bool,
    jobs: usize,
    modes: Vec<SweepMode>,
    wasm32_wasip1: bool,
    wasi_runner: Option<Vec<String>>,
}

impl Args {
    fn descriptor_roots(&self) -> Vec<&Path> {
        let mut roots = Vec::with_capacity(2);
        if let Some(corpus) = &self.corpus {
            roots.push(corpus.as_path());
        }
        roots.push(self.cases.as_path());
        roots
    }

    fn parse() -> Result<ParseOutcome, String> {
        Self::parse_from(env::args().skip(1))
    }

    fn parse_from(args: impl IntoIterator<Item = String>) -> Result<ParseOutcome, String> {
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
        let mut quiet = false;
        let mut verbose = false;
        let mut bless = false;
        let mut jobs = None;
        let mut adaptive = false;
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
                "-q" | "--quiet" => quiet = true,
                "-v" | "--verbose" => verbose = true,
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
                "--adaptive" => adaptive = true,
                "--static-lexer-dfa" => static_lexer_dfa = true,
                "--static-parser-dfa" => static_parser_dfa = true,
                "--static-dfa-only" => static_dfa_only = true,
                "--wasm32-wasip1" | "--wasm" => wasm32_wasip1 = true,
                "--wasi-runner" => {
                    wasi_runner = Some(next_arg(&mut iter, "--wasi-runner")?);
                }
                "--help" | "-h" => return Ok(ParseOutcome::Help),
                other => return Err(format!("unknown argument {other}\n\n{}", usage())),
            }
        }

        if no_corpus && corpus.is_some() {
            return Err(format!(
                "--corpus and --no-corpus cannot be used together\n\n{}",
                usage()
            ));
        }

        let mut modes = Vec::new();
        if adaptive {
            modes.push(SweepMode::Adaptive);
        }
        match (static_lexer_dfa, static_parser_dfa) {
            (true, true) => modes.push(SweepMode::StaticDfa),
            (true, false) => modes.push(SweepMode::StaticLexerDfa),
            (false, true) => modes.push(SweepMode::StaticParserDfa),
            (false, false) => {}
        }
        if static_dfa_only {
            modes.push(SweepMode::StaticDfaOnly);
        }
        if modes.is_empty() {
            modes.extend_from_slice(&SweepMode::DEFAULT_ALL);
        }

        if bless && modes.len() != 1 {
            return Err(format!(
                "--bless requires a single sweep mode (pass one of --adaptive, --static-lexer-dfa, --static-parser-dfa, or --static-dfa-only)\n\n{}",
                usage()
            ));
        }

        let verbosity = match (quiet, verbose) {
            (true, true) => {
                return Err(format!(
                    "--quiet and --verbose cannot be used together\n\n{}",
                    usage()
                ));
            }
            (true, false) => Verbosity::Quiet,
            (false, true) => Verbosity::Verbose,
            (false, false) => Verbosity::Normal,
        };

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
                let mut name = "dbt-antlr-runtime-testsuite".to_owned();
                if wasm32_wasip1 {
                    name.push_str("-wasm32-wasip1");
                }
                env::temp_dir().join(name)
            }),
        );
        let jobs = jobs.unwrap_or_else(|| {
            std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get)
        });
        Ok(ParseOutcome::Run(Box::new(Self {
            workspace_root,
            work_dir,
            corpus,
            cases,
            group,
            case_name,
            limit,
            keep,
            verbosity,
            bless,
            jobs,
            modes,
            wasm32_wasip1,
            wasi_runner,
        })))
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
    extract_module_doc(include_str!("main.rs"))
}

fn extract_module_doc(source: &str) -> String {
    let mut lines = Vec::new();
    let mut started = false;
    for line in source.lines() {
        if let Some(rest) = line.strip_prefix("//!") {
            started = true;
            let content = rest.strip_prefix(' ').unwrap_or(rest);
            if !content.trim_start().starts_with("```") {
                lines.push(content);
            }
        } else if started {
            break;
        }
    }
    lines.join("\n")
}

#[derive(Debug, Default)]
struct ModeSummary {
    ran: usize,
    passed: usize,
    blessed: usize,
    failed: usize,
    skipped: usize,
    unsupported: usize,
}

#[derive(Debug)]
struct Summary {
    modes: Vec<(SweepMode, ModeSummary)>,
}

impl Summary {
    fn new(modes: &[SweepMode]) -> Self {
        Self {
            modes: modes
                .iter()
                .map(|&mode| (mode, ModeSummary::default()))
                .collect(),
        }
    }

    fn total_ran(&self) -> usize {
        self.modes.iter().map(|(_, counts)| counts.ran).sum()
    }

    fn total_passed(&self) -> usize {
        self.modes.iter().map(|(_, counts)| counts.passed).sum()
    }

    fn total_blessed(&self) -> usize {
        self.modes.iter().map(|(_, counts)| counts.blessed).sum()
    }

    fn total_failed(&self) -> usize {
        self.modes.iter().map(|(_, counts)| counts.failed).sum()
    }

    fn total_skipped(&self) -> usize {
        self.modes.iter().map(|(_, counts)| counts.skipped).sum()
    }

    fn total_unsupported(&self) -> usize {
        self.modes
            .iter()
            .map(|(_, counts)| counts.unsupported)
            .sum()
    }

    fn format_line(&self, bless: bool) -> String {
        let by_mode: Vec<String> = self
            .modes
            .iter()
            .map(|(mode, counts)| {
                format!("{mode}: {}/{}", counts.passed + counts.blessed, counts.ran)
            })
            .collect();
        let by_mode = by_mode.join(", ");
        if bless {
            format!(
                "summary: {} passed, {} blessed, {} failed, {} skipped, {} unsupported, {} run ({by_mode})",
                self.total_passed(),
                self.total_blessed(),
                self.total_failed(),
                self.total_skipped(),
                self.total_unsupported(),
                self.total_ran(),
            )
        } else {
            format!(
                "summary: {} passed, {} failed, {} skipped, {} unsupported, {} run ({by_mode})",
                self.total_passed(),
                self.total_failed(),
                self.total_skipped(),
                self.total_unsupported(),
                self.total_ran(),
            )
        }
    }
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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum SkipKind {
    Skipped,
    Unsupported,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct SkipReason {
    pub(crate) kind: SkipKind,
    pub(crate) reason: String,
}

impl SkipReason {
    pub(crate) fn skipped(reason: impl Into<String>) -> Self {
        Self {
            kind: SkipKind::Skipped,
            reason: reason.into(),
        }
    }

    pub(crate) fn unsupported(reason: impl Into<String>) -> Self {
        Self {
            kind: SkipKind::Unsupported,
            reason: reason.into(),
        }
    }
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
    pub(crate) skip: Option<SkipReason>,
    pub(crate) skip_static_parser_dfa: Option<SkipReason>,
    pub(crate) skip_static_dfa_only: Option<SkipReason>,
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
            "skip"
            | "skip.static-parser-dfa"
            | "skip.static-dfa-only"
            | "unsupported"
            | "unsupported.static-parser-dfa"
            | "unsupported.static-dfa-only" => {
                apply_skip_section(&mut descriptor, &section, &raw_value)?;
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

fn apply_skip_section(
    descriptor: &mut Descriptor,
    section: &str,
    raw_value: &str,
) -> io::Result<()> {
    let reason = normalize_section_value(raw_value);
    if reason.is_empty() {
        return Err(invalid_data(format!(
            "[{section}] requires a non-empty reason"
        )));
    }
    let (kind, suffix, slot) = match section {
        "skip" => (SkipKind::Skipped, "", &mut descriptor.skip),
        "skip.static-parser-dfa" => (
            SkipKind::Skipped,
            ".static-parser-dfa",
            &mut descriptor.skip_static_parser_dfa,
        ),
        "skip.static-dfa-only" => (
            SkipKind::Skipped,
            ".static-dfa-only",
            &mut descriptor.skip_static_dfa_only,
        ),
        "unsupported" => (SkipKind::Unsupported, "", &mut descriptor.skip),
        "unsupported.static-parser-dfa" => (
            SkipKind::Unsupported,
            ".static-parser-dfa",
            &mut descriptor.skip_static_parser_dfa,
        ),
        "unsupported.static-dfa-only" => (
            SkipKind::Unsupported,
            ".static-dfa-only",
            &mut descriptor.skip_static_dfa_only,
        ),
        _ => unreachable!(),
    };
    if let Some(existing) = slot {
        if existing.kind == kind {
            return Err(invalid_data(format!("duplicate [{section}] section")));
        }
        return Err(invalid_data(format!(
            "descriptor cannot specify both [skip{suffix}] and [unsupported{suffix}]"
        )));
    }
    *slot = Some(SkipReason { kind, reason });
    Ok(())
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
            | "skip.static-dfa-only"
            | "unsupported"
            | "unsupported.static-parser-dfa"
            | "unsupported.static-dfa-only" => Some(name),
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

fn skip_reason(descriptor: &Descriptor, mode: SweepMode) -> Option<SkipReason> {
    if let Some(entry) = &descriptor.skip {
        return Some(entry.clone());
    }
    if !(descriptor.is_parser()
        || matches!(descriptor.test_type.as_str(), "Lexer" | "CompositeLexer"))
    {
        return Some(SkipReason::skipped(format!(
            "descriptor type {:?} is unknown",
            descriptor.test_type
        )));
    }
    if mode.is_static_dfa_only() {
        if let Some(entry) = &descriptor.skip_static_dfa_only {
            return Some(entry.clone());
        }
    } else if mode.uses_static_parser()
        && let Some(entry) = &descriptor.skip_static_parser_dfa
    {
        return Some(entry.clone());
    }
    if mode.uses_static_lexer() && descriptor.show_dfa() {
        return Some(SkipReason::unsupported(
            "showDFA prints the adaptive lexer DFA cache, which the static walker does not populate",
        ));
    }
    if mode.uses_static_parser() && (descriptor.show_diagnostic_errors() || descriptor.trace_atn())
    {
        return Some(SkipReason::unsupported(
            "showDiagnosticErrors/traceATN print the adaptive ATN simulation, which the static parser tables bypass",
        ));
    }
    if mode.is_static_dfa_only() && descriptor.has_explicit_prediction_mode() {
        return Some(SkipReason::unsupported(
            "predictionMode= configures the adaptive parser simulator, which --static-dfa-only does not use",
        ));
    }
    None
}

fn run_descriptor(
    args: &Args,
    context: &SweepContext<'_>,
    mode: SweepMode,
    descriptor: &Descriptor,
) -> Result<RunOutcome, Failure> {
    let case_dir = descriptor_work_dir(args, mode, descriptor);
    let src_dir = case_dir.join("src");
    prepare_case_sources(args, context, mode, descriptor, &src_dir, true)?;
    compile_crate(context, &case_dir, "Rust")?;
    let binary = crate_binary_path(args, &case_dir, "Rust");
    execute_case(args, mode, &case_dir, &binary, None, descriptor)
}

fn prepare_case_sources(
    args: &Args,
    context: &SweepContext<'_>,
    mode: SweepMode,
    descriptor: &Descriptor,
    src_dir: &Path,
    standalone: bool,
) -> Result<PathBuf, Failure> {
    if !args.bless {
        ensure_baselines_present(descriptor, mode)?;
    }
    let case_dir = descriptor_work_dir(args, mode, descriptor);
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

    generate_case(context, mode, &case_dir, src_dir, &grammar_path, descriptor)?;
    write_case_driver(src_dir, descriptor, standalone)?;
    Ok(case_dir)
}

fn descriptor_work_dir(args: &Args, mode: SweepMode, descriptor: &Descriptor) -> PathBuf {
    args.work_dir
        .join(mode.as_str())
        .join(safe_case_dir(&descriptor.id()))
}

fn maybe_remove_descriptor_work_dir(
    args: &Args,
    mode: SweepMode,
    descriptor: &Descriptor,
) -> io::Result<()> {
    if args.keep {
        return Ok(());
    }
    fs::remove_dir_all(descriptor_work_dir(args, mode, descriptor))
}

/// Maps harness-local I/O failures (never a codegen/runtime verdict) to a
/// `COMPILE-FAIL`-adjacent bucket; they surface with their own message.
fn harness_io(stage: &'static str) -> impl Fn(io::Error) -> Failure {
    move |error| Failure::new(Category::CompileFail, format!("harness {stage}: {error}"))
}

fn generate_case(
    context: &SweepContext<'_>,
    mode: SweepMode,
    case_dir: &Path,
    out_dir: &Path,
    grammar_path: &Path,
    descriptor: &Descriptor,
) -> Result<(), Failure> {
    let mut command = Command::new(&context.generator);
    command
        .arg(grammar_path)
        .arg("-o")
        .arg(out_dir)
        .arg("-lib")
        .arg(case_dir);
    if descriptor.is_parser() {
        command.arg("-visitor");
    }
    command.args(mode.codegen_args());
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

/// Writes the per-case driver (`main.rs` when standalone, `mod.rs` inside a
/// compile batch).
fn write_case_driver(
    src_dir: &Path,
    descriptor: &Descriptor,
    standalone: bool,
) -> Result<(), Failure> {
    fs::create_dir_all(src_dir).map_err(harness_io("src dir create"))?;
    let filename = if standalone { "main.rs" } else { "mod.rs" };
    fs::write(
        src_dir.join(filename),
        render_case_driver(descriptor, standalone)?,
    )
    .map_err(harness_io("driver write"))
}

/// Per-case `src/main.rs` driver. The template documents the attributes it
/// consumes.
const MAIN_RS_TEMPLATE: &str = include_str!("../templates/main.rs.jinja");

#[cfg(test)]
fn render_main_rs(descriptor: &Descriptor) -> Result<String, Failure> {
    render_case_driver(descriptor, true)
}

/// Renders the per-case driver through [`MAIN_RS_TEMPLATE`].
///
/// The template is re-parsed on every call. The template is small, so the
/// parse cost is negligible next to the `rustc` invocation that follows.
fn render_case_driver(descriptor: &Descriptor, standalone: bool) -> Result<String, Failure> {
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
            standalone,
        })
        .map_err(|error| {
            Failure::new(
                Category::CompileFail,
                format!("main.rs template render: {error}"),
            )
        })
}

fn crate_binary_path(args: &Args, crate_dir: &Path, crate_name: &str) -> PathBuf {
    if args.wasm32_wasip1 {
        crate_dir.join(format!("target/debug/{crate_name}.wasm"))
    } else {
        crate_dir.join(format!(
            "target/debug/{crate_name}{}",
            env::consts::EXE_SUFFIX
        ))
    }
}

fn compile_crate(
    context: &SweepContext<'_>,
    crate_dir: &Path,
    crate_name: &str,
) -> Result<(), Failure> {
    let mut command = Command::new("rustc");
    command
        .arg("--crate-name")
        .arg(crate_name)
        .arg("--edition=2024")
        .arg("-C")
        .arg("codegen-units=1")
        .arg("--cap-lints=allow")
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
        .current_dir(crate_dir)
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
        SweepMode::Adaptive | SweepMode::StaticLexerDfa => Some((&run.output, &run.errors)),
        SweepMode::StaticParserDfa | SweepMode::StaticDfa => Some((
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
    mode: SweepMode,
    case_dir: &Path,
    binary: &Path,
    slot: Option<&str>,
    descriptor: &Descriptor,
) -> Result<RunOutcome, Failure> {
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
            run_binary(args, binary, slot, &input_path, &stdout_path, &stderr_path)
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
            let needs_note = matches!(mode, SweepMode::StaticParserDfa | SweepMode::StaticDfa)
                && !descriptor.has_notes
                && descriptor
                    .runs
                    .iter()
                    .zip(actual_runs.iter())
                    .any(|(run, (out, err))| out != &run.output || err != &run.errors);
            let note = needs_note.then_some(
                "wrote static-parser-dfa override; add a [notes] section documenting the exception",
            );
            return Ok(RunOutcome::Blessed { note });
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
        SweepMode::Adaptive | SweepMode::StaticLexerDfa => ("output", "errors"),
        SweepMode::StaticParserDfa | SweepMode::StaticDfa => {
            ("output.static-parser-dfa", "errors.static-parser-dfa")
        }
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
        SweepMode::Adaptive | SweepMode::StaticLexerDfa => {
            let already = run.output == actual_out && run.errors == actual_err;
            let want_out = (!actual_out.is_empty()).then_some(actual_out);
            let want_err = (!actual_err.is_empty()).then_some(actual_err);
            (already, want_out, want_err)
        }
        SweepMode::StaticParserDfa | SweepMode::StaticDfa => {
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
                            "flags"
                                | "skip"
                                | "skip.static-parser-dfa"
                                | "skip.static-dfa-only"
                                | "unsupported"
                                | "unsupported.static-parser-dfa"
                                | "unsupported.static-dfa-only"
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
    slot: Option<&str>,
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
            .args(slot.iter())
            .arg(input.file_name().unwrap_or(input.as_os_str()))
            .current_dir(case_dir);
        command
    } else {
        let mut command = Command::new(binary);
        command.args(slot.iter()).arg(input);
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
    let mut poll = Duration::from_micros(500);
    let max_poll = Duration::from_millis(50);
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(poll);
                poll = (poll * 2).min(max_poll);
            }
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
        Args, Category, Descriptor, HUGE_GRAMMAR_BYTES, MAX_COMPILE_BATCH, ModeBaseline,
        ParseOutcome, Reporter, RunCase, SkipKind, SkipReason, Summary, SweepMode, Verbosity,
        bless_descriptor_text, check_run_result, ensure_baselines_present,
        ensure_descriptors_loaded, expected_baseline, extract_module_doc, format_output_lines,
        grammar_name, json_array_strings, json_string_value, load_descriptors_from_roots,
        normalize_output_value, parse_descriptor, parse_runtime_artifact, plan_batches,
        render_batch_main_rs, render_case_driver, render_main_rs, resolve_wasi_runner, skip_reason,
        sorted_children, usage,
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
        assert_eq!(
            descriptor.skip,
            Some(SkipReason::skipped("known runtime difference"))
        );
        for mode in [
            SweepMode::Adaptive,
            SweepMode::StaticLexerDfa,
            SweepMode::StaticParserDfa,
            SweepMode::StaticDfa,
            SweepMode::StaticDfaOnly,
        ] {
            assert_eq!(
                skip_reason(&descriptor, mode),
                Some(SkipReason::skipped("known runtime difference"))
            );
        }
    }

    #[test]
    fn absent_skip_section_keeps_case_runnable() {
        let descriptor = parse(
            "[type]\nLexer\n\n[grammar]\nlexer grammar L;\nA:'a';\n\n[input]\na\n\n[output]\nx\n",
        );
        assert!(descriptor.skip.is_none());
        for mode in [
            SweepMode::Adaptive,
            SweepMode::StaticLexerDfa,
            SweepMode::StaticParserDfa,
            SweepMode::StaticDfa,
            SweepMode::StaticDfaOnly,
        ] {
            assert!(skip_reason(&descriptor, mode).is_none());
        }
    }

    #[test]
    fn show_dfa_skips_in_static_lexer_and_static_dfa_only_modes() {
        let descriptor = parse(
            "[type]\nLexer\n\n[grammar]\nlexer grammar L;\nA:'a';\n\n[input]\na\n\n[output]\nx\n\n[flags]\nshowDFA\n",
        );
        assert!(skip_reason(&descriptor, SweepMode::Adaptive).is_none());
        assert!(skip_reason(&descriptor, SweepMode::StaticParserDfa).is_none());
        for mode in [
            SweepMode::StaticLexerDfa,
            SweepMode::StaticDfa,
            SweepMode::StaticDfaOnly,
        ] {
            let skip = skip_reason(&descriptor, mode).expect("showDFA skips in static lexer");
            assert_eq!(skip.kind, SkipKind::Unsupported);
            assert!(skip.reason.contains("showDFA"));
        }
    }

    #[test]
    fn show_diagnostic_errors_skips_in_static_parser_and_static_dfa_only_modes() {
        let descriptor = parse(
            "[type]\nParser\n\n[grammar]\ngrammar T;\ns:'a';\n\n[input]\na\n\n[output]\nx\n\n[flags]\nshowDiagnosticErrors\n",
        );
        assert!(skip_reason(&descriptor, SweepMode::Adaptive).is_none());
        assert!(skip_reason(&descriptor, SweepMode::StaticLexerDfa).is_none());
        for mode in [
            SweepMode::StaticParserDfa,
            SweepMode::StaticDfa,
            SweepMode::StaticDfaOnly,
        ] {
            let skip = skip_reason(&descriptor, mode)
                .expect("showDiagnosticErrors skips in static parser");
            assert_eq!(skip.kind, SkipKind::Unsupported);
            assert!(skip.reason.contains("showDiagnosticErrors"));
        }
    }

    #[test]
    fn prediction_mode_flag_skips_only_in_static_dfa_only_mode() {
        let descriptor = parse(
            "[type]\nParser\n\n[grammar]\ngrammar T;\ns:'a';\n\n[start]\ns\n\n[input]\na\n\n[flags]\npredictionMode=SLL\n",
        );
        assert!(skip_reason(&descriptor, SweepMode::Adaptive).is_none());
        assert!(skip_reason(&descriptor, SweepMode::StaticLexerDfa).is_none());
        assert!(skip_reason(&descriptor, SweepMode::StaticParserDfa).is_none());
        assert!(skip_reason(&descriptor, SweepMode::StaticDfa).is_none());
        let skip = skip_reason(&descriptor, SweepMode::StaticDfaOnly)
            .expect("predictionMode= skips in static-dfa-only");
        assert_eq!(skip.kind, SkipKind::Unsupported);
        assert!(skip.reason.contains("predictionMode="));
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
            SweepMode::Adaptive,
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
            SweepMode::Adaptive,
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
            SweepMode::Adaptive,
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
            SweepMode::Adaptive,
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
        assert!(skip_reason(&descriptor, SweepMode::Adaptive).is_none());
        assert!(skip_reason(&descriptor, SweepMode::StaticLexerDfa).is_none());
        assert_eq!(
            skip_reason(&descriptor, SweepMode::StaticParserDfa),
            Some(SkipReason::skipped("parser table exception"))
        );
        assert_eq!(
            skip_reason(&descriptor, SweepMode::StaticDfa),
            Some(SkipReason::skipped("parser table exception"))
        );
        assert_eq!(
            skip_reason(&descriptor, SweepMode::StaticDfaOnly),
            Some(SkipReason::skipped("generator rejects G4S190"))
        );

        let unsupported = parse(concat!(
            "[type]\nParser\n\n",
            "[grammar]\ngrammar T;\ns:'a';\n\n",
            "[start]\ns\n\n",
            "[input]\na\n\n",
            "[unsupported.static-parser-dfa]\nnot supported by static parser\n\n",
            "[unsupported.static-dfa-only]\ngenerator rejects G4S190\n",
        ));
        assert!(skip_reason(&unsupported, SweepMode::Adaptive).is_none());
        assert!(skip_reason(&unsupported, SweepMode::StaticLexerDfa).is_none());
        assert_eq!(
            skip_reason(&unsupported, SweepMode::StaticParserDfa),
            Some(SkipReason::unsupported("not supported by static parser"))
        );
        assert_eq!(
            skip_reason(&unsupported, SweepMode::StaticDfa),
            Some(SkipReason::unsupported("not supported by static parser"))
        );
        assert_eq!(
            skip_reason(&unsupported, SweepMode::StaticDfaOnly),
            Some(SkipReason::unsupported("generator rejects G4S190"))
        );

        let all_unsupported = parse(
            "[type]\nLexer\n\n[grammar]\nlexer grammar L;\nA:'a';\n\n[unsupported]\nnot applicable\n",
        );
        for mode in [
            SweepMode::Adaptive,
            SweepMode::StaticLexerDfa,
            SweepMode::StaticParserDfa,
            SweepMode::StaticDfa,
            SweepMode::StaticDfaOnly,
        ] {
            assert_eq!(
                skip_reason(&all_unsupported, mode),
                Some(SkipReason::unsupported("not applicable"))
            );
        }

        let ws = workspace_root();
        for section in ["skip", "unsupported", "unsupported.static-dfa-only"] {
            let empty =
                format!("[type]\nLexer\n\n[grammar]\nlexer grammar L;\nA:'a';\n\n[{section}]\n\n");
            let err = parse_descriptor("G".to_owned(), "C".to_owned(), &empty, &ws)
                .expect_err("empty skip/unsupported section must fail");
            assert_eq!(err.kind(), io::ErrorKind::InvalidData);
            assert!(err.to_string().contains("non-empty reason"));
        }

        let dup_skip = concat!(
            "[type]\nLexer\n\n[grammar]\nlexer grammar L;\nA:'a';\n\n",
            "[skip.static-dfa-only]\nfirst\n\n",
            "[skip.static-dfa-only]\nsecond\n",
        );
        let err = parse_descriptor("G".to_owned(), "C".to_owned(), dup_skip, &ws)
            .expect_err("duplicate [skip.static-dfa-only] must fail");
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        assert!(err.to_string().contains("duplicate [skip.static-dfa-only]"));

        let dup_unsupported = concat!(
            "[type]\nLexer\n\n[grammar]\nlexer grammar L;\nA:'a';\n\n",
            "[unsupported.static-dfa-only]\nfirst\n\n",
            "[unsupported.static-dfa-only]\nsecond\n",
        );
        let err = parse_descriptor("G".to_owned(), "C".to_owned(), dup_unsupported, &ws)
            .expect_err("duplicate [unsupported.static-dfa-only] must fail");
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        assert!(
            err.to_string()
                .contains("duplicate [unsupported.static-dfa-only]")
        );

        let conflict = concat!(
            "[type]\nLexer\n\n[grammar]\nlexer grammar L;\nA:'a';\n\n",
            "[skip.static-dfa-only]\nbug\n\n",
            "[unsupported.static-dfa-only]\nby design\n",
        );
        let err = parse_descriptor("G".to_owned(), "C".to_owned(), conflict, &ws)
            .expect_err("[skip] and [unsupported] for the same mode must conflict");
        assert_eq!(err.kind(), io::ErrorKind::InvalidData);
        assert!(
            err.to_string()
                .contains("both [skip.static-dfa-only] and [unsupported.static-dfa-only]")
        );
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
            expected_baseline(run0, SweepMode::Adaptive),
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

        let with_unsupported = concat!(
            "[type]\nLexer\n\n",
            "[grammar]\nlexer grammar L;\nA:'a';\n\n",
            "[unsupported.static-dfa-only]\ngenerator rejects G4S188\n",
        );
        let parsed =
            parse_descriptor("G".to_owned(), "U".to_owned(), with_unsupported, &ws).unwrap();
        let blessed = bless_descriptor_text(
            with_unsupported,
            SweepMode::Adaptive,
            &parsed.runs,
            &[("[@0,0:-1='<EOF>',<-1>,1:0]\n".to_owned(), String::new())],
        )
        .unwrap()
        .expect("descriptor with [unsupported*] blesses cleanly");
        let output_pos = blessed.find("[output]").expect("[output] inserted");
        let unsupported_pos = blessed
            .find("[unsupported.static-dfa-only]")
            .expect("[unsupported.static-dfa-only] preserved");
        assert!(output_pos < unsupported_pos, "{blessed}");
        let reparsed = parse_descriptor("G".to_owned(), "U".to_owned(), &blessed, &ws).unwrap();
        assert_eq!(
            skip_reason(&reparsed, SweepMode::StaticDfaOnly),
            Some(SkipReason::unsupported("generator rejects G4S188"))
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
            SweepMode::Adaptive,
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
                SweepMode::Adaptive,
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
        assert!(skip_reason(&descriptor, SweepMode::Adaptive).is_none());
        assert!(skip_reason(&descriptor, SweepMode::StaticLexerDfa).is_none());
        assert_eq!(
            skip_reason(&descriptor, SweepMode::StaticParserDfa).map(|skip| skip.kind),
            Some(SkipKind::Unsupported)
        );
        assert_eq!(
            skip_reason(&descriptor, SweepMode::StaticDfa).map(|skip| skip.kind),
            Some(SkipKind::Unsupported)
        );
        assert_eq!(
            skip_reason(&descriptor, SweepMode::StaticDfaOnly).map(|skip| skip.kind),
            Some(SkipKind::Unsupported)
        );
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

        let ParseOutcome::Run(default_args) = Args::parse_from(std::iter::empty::<String>())
            .expect("empty args default to all three sweep modes")
        else {
            panic!("expected Run");
        };
        assert_eq!(default_args.modes, SweepMode::DEFAULT_ALL);
        assert_eq!(default_args.verbosity, Verbosity::Normal);

        let ParseOutcome::Run(adaptive) =
            Args::parse_from(["--adaptive".to_owned(), "-q".to_owned()]).expect("valid flags")
        else {
            panic!("expected Run");
        };
        assert_eq!(adaptive.modes, vec![SweepMode::Adaptive]);
        assert_eq!(adaptive.verbosity, Verbosity::Quiet);

        let ParseOutcome::Run(subset) = Args::parse_from([
            "--adaptive".to_owned(),
            "--static-dfa-only".to_owned(),
            "--verbose".to_owned(),
        ])
        .expect("valid flags") else {
            panic!("expected Run");
        };
        assert_eq!(
            subset.modes,
            vec![SweepMode::Adaptive, SweepMode::StaticDfaOnly]
        );
        assert_eq!(subset.verbosity, Verbosity::Verbose);

        let conflict = Args::parse_from(["--quiet".to_owned(), "--verbose".to_owned()])
            .expect_err("--quiet and --verbose must conflict");
        assert!(conflict.contains("--quiet and --verbose"));

        let ParseOutcome::Run(hybrid) = Args::parse_from([
            "--static-lexer-dfa".to_owned(),
            "--static-parser-dfa".to_owned(),
        ])
        .expect("valid flags") else {
            panic!("expected Run");
        };
        assert_eq!(hybrid.modes, vec![SweepMode::StaticDfa]);
        assert!(hybrid.modes[0].uses_static_lexer());
        assert!(hybrid.modes[0].uses_static_parser());

        let ParseOutcome::Run(sdo) = Args::parse_from([
            "--static-dfa-only".to_owned(),
            "--bless".to_owned(),
            "--no-corpus".to_owned(),
        ])
        .expect("valid flags") else {
            panic!("expected Run");
        };
        assert_eq!(sdo.modes, vec![SweepMode::StaticDfaOnly]);
        assert!(sdo.modes[0].uses_static_lexer());
        assert!(sdo.modes[0].uses_static_parser());
        assert!(sdo.bless);
        assert!(sdo.corpus.is_none());

        let ParseOutcome::Run(sp) =
            Args::parse_from(["--static-parser-dfa".to_owned()]).expect("valid flags")
        else {
            panic!("expected Run");
        };
        assert_eq!(sp.modes, vec![SweepMode::StaticParserDfa]);
        assert!(!sp.modes[0].uses_static_lexer());
        assert!(sp.modes[0].uses_static_parser());

        let multi_bless = Args::parse_from(["--bless".to_owned()])
            .expect_err("--bless without an explicit single mode must fail");
        assert!(multi_bless.contains("single sweep mode"));
        let explicit_multi_bless = Args::parse_from([
            "--bless".to_owned(),
            "--adaptive".to_owned(),
            "--static-dfa-only".to_owned(),
        ])
        .expect_err("--bless with multiple explicit modes must fail");
        assert!(explicit_multi_bless.contains("single sweep mode"));

        assert!(matches!(
            Args::parse_from(["--help".to_owned()]),
            Ok(ParseOutcome::Help)
        ));
        assert!(matches!(
            Args::parse_from(["-h".to_owned()]),
            Ok(ParseOutcome::Help)
        ));
    }

    #[test]
    fn summary_formats_totals_and_by_mode_breakdown() {
        let mut summary = Summary::new(&SweepMode::DEFAULT_ALL);
        summary.modes[0].1.ran = 10;
        summary.modes[0].1.passed = 10;
        summary.modes[0].1.skipped = 1;
        summary.modes[0].1.unsupported = 2;
        summary.modes[1].1.ran = 9;
        summary.modes[1].1.passed = 9;
        summary.modes[1].1.skipped = 2;
        summary.modes[1].1.unsupported = 10;
        summary.modes[2].1.ran = 8;
        summary.modes[2].1.passed = 7;
        summary.modes[2].1.failed = 1;
        summary.modes[2].1.skipped = 3;
        summary.modes[2].1.unsupported = 20;
        assert_eq!(
            summary.format_line(false),
            "summary: 26 passed, 1 failed, 6 skipped, 32 unsupported, 27 run (adaptive: 10/10, static-dfa: 9/9, static-dfa-only: 7/8)"
        );

        let mut bless_summary = Summary::new(&[SweepMode::StaticDfaOnly]);
        bless_summary.modes[0].1.ran = 5;
        bless_summary.modes[0].1.passed = 3;
        bless_summary.modes[0].1.blessed = 2;
        bless_summary.modes[0].1.unsupported = 4;
        assert_eq!(
            bless_summary.format_line(true),
            "summary: 3 passed, 2 blessed, 0 failed, 0 skipped, 4 unsupported, 5 run (static-dfa-only: 5/5)"
        );
    }

    fn report_cases(verbosity: Verbosity, passes: usize) -> String {
        let descriptor = parse(
            "[type]\nLexer\n\n[grammar]\nlexer grammar L;\nA : 'a' ;\n\n[input]\na\n\n[output]\n",
        );
        let reporter = Reporter::with_writer(verbosity, Vec::new());
        for index in 0..passes {
            if index == 1 {
                reporter.failed("RUN-CRASH [adaptive] Group/Case: boom".to_owned());
            }
            reporter.passed(SweepMode::Adaptive, &descriptor);
        }
        reporter.finish();
        let out = reporter.state.into_inner().expect("reporter lock").out;
        String::from_utf8(out).expect("utf-8 output")
    }

    #[test]
    fn reporter_prints_progress_marks_by_verbosity() {
        let marks = format!(".F{}", ".".repeat(78));
        assert_eq!(
            report_cases(Verbosity::Normal, 82),
            format!("{marks}\n...\nRUN-CRASH [adaptive] Group/Case: boom\n")
        );
        assert_eq!(
            report_cases(Verbosity::Normal, 79),
            format!("{marks}\nRUN-CRASH [adaptive] Group/Case: boom\n")
        );
        assert_eq!(
            report_cases(Verbosity::Quiet, 3),
            "RUN-CRASH [adaptive] Group/Case: boom\n"
        );
        assert_eq!(
            report_cases(Verbosity::Verbose, 2),
            "PASS [adaptive] Group/Case\nRUN-CRASH [adaptive] Group/Case: boom\nPASS [adaptive] Group/Case\n"
        );

        let descriptor = parse(
            "[type]\nLexer\n\n[grammar]\nlexer grammar L;\nA : 'a' ;\n\n[input]\na\n\n[output]\n",
        );
        let reporter = Reporter::with_writer(Verbosity::Normal, Vec::new());
        reporter.blessed(SweepMode::StaticDfa, &descriptor, Some("add notes"));
        reporter.blessed(SweepMode::StaticDfa, &descriptor, None);
        reporter.finish();
        let out = reporter.state.into_inner().expect("reporter lock").out;
        assert_eq!(
            String::from_utf8(out).expect("utf-8 output"),
            "BB\nBLESS [static-dfa] Group/Case\nnote [static-dfa] Group/Case: add notes\nBLESS [static-dfa] Group/Case\n"
        );
    }

    #[test]
    fn usage_extracts_module_doc_cleanly() {
        let text = usage();
        assert!(text.starts_with("Runtime conformance test harness"));
        assert!(!text.contains("//!"));
        assert!(!text.contains("```"));
        for flag in [
            "--adaptive",
            "--static-lexer-dfa",
            "--static-parser-dfa",
            "--static-dfa-only",
            "-q, --quiet",
            "-v, --verbose",
            "--bless",
            "--no-corpus",
            "--wasm32-wasip1",
        ] {
            assert!(text.contains(flag), "usage missing {flag}");
        }
        assert_eq!(
            extract_module_doc("// spdx\n\n//! Line one\n//!\n//! Line two\n\n//! Ignored later\n"),
            "Line one\n\nLine two"
        );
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

    #[test]
    fn plan_batches_isolates_huge_grammars_separates_modes_and_sorts_heaviest_first() {
        let small = parse(
            "[type]\nLexer\n\n[grammar]\nlexer grammar S;\nA:'a';\n\n[input]\na\n\n[output]\n",
        );
        let mut huge = small.clone();
        huge.name = "Huge".to_owned();
        huge.grammar = format!(
            "lexer grammar H;\n{}",
            "A:'a';\n".repeat(HUGE_GRAMMAR_BYTES / 6 + 10)
        );
        assert!(huge.grammar.len() > HUGE_GRAMMAR_BYTES);

        let mut runnable = Vec::new();
        for _ in 0..30 {
            runnable.push((0, SweepMode::Adaptive, &small));
        }
        runnable.push((0, SweepMode::Adaptive, &huge));
        for _ in 0..10 {
            runnable.push((1, SweepMode::StaticDfaOnly, &small));
        }

        let batches = plan_batches(&runnable, 1);
        assert_eq!(batches[0].len(), 1, "huge grammar runs standalone first");
        assert_eq!(batches[0][0].2.name, "Huge");
        assert!(
            batches.iter().all(|batch| batch.len() <= MAX_COMPILE_BATCH),
            "no batch exceeds MAX_COMPILE_BATCH"
        );
        for batch in &batches {
            let mode = batch[0].1;
            assert!(
                batch.iter().all(|&(_, candidate, _)| candidate == mode),
                "each batch contains only one sweep mode"
            );
        }
        let total: usize = batches.iter().map(Vec::len).sum();
        assert_eq!(total, runnable.len());

        let small_jobs_batches = plan_batches(&runnable, 64);
        assert!(
            small_jobs_batches.iter().all(|batch| batch.len() == 1),
            "high worker count keeps small runs unbatched for parallelism"
        );
    }

    #[test]
    fn batch_driver_and_dispatcher_render_cleanly() {
        let descriptor = parse(
            "[type]\nParser\n\n[grammar]\ngrammar T;\ns:'a';\n\n[start]\ns\n\n[input]\na\n\n[output]\n",
        );
        let module_src = render_case_driver(&descriptor, false).expect("module renders");
        assert!(!module_src.contains("fn main()"));
        assert!(module_src.contains("pub fn run(input_path: &str)"));

        let standalone_src = render_case_driver(&descriptor, true).expect("standalone renders");
        assert!(standalone_src.contains("fn main()"));
        assert!(standalone_src.contains("pub fn run(input_path: &str)"));

        let dispatch = render_batch_main_rs(&[0, 3]);
        assert!(dispatch.contains("mod c0;"));
        assert!(dispatch.contains("mod c3;"));
        assert!(dispatch.contains("\"0\" => c0::run(&input),"));
        assert!(dispatch.contains("\"3\" => c3::run(&input),"));
    }
}
