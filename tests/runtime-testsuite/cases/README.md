# Local runtime-testsuite cases

`cargo run -p runtime-testsuite` loads descriptors from `tests/runtime-testsuite/cases/` together with the vendored suite in `tests/runtime-testsuite/corpus/`.
The vendored ANTLR suite stays in `corpus/`.
Project-specific end-to-end tests live in this directory.

## Layout

Each file holds one descriptor at `<Group>/<Name>.txt`.
The case id is `<Group>/<Name>`.
Each case id must be unique across `corpus/`, `cases/`, and `src/custom_descriptors.rs`.

The `--group` and `--case` flags select cases from `corpus/`, `cases/`, and `src/custom_descriptors.rs`.
The `--cases PATH` flag overrides this directory.

## Descriptor format

A descriptor consists of named `[section]` blocks.
The harness ignores lines before the first `[section]` header.
Comments inside a descriptor go in `[notes]` sections.

| Section | Meaning |
|---|---|
| `[type]` | `Lexer`, `CompositeLexer`, `Parser`, or `CompositeParser`. Default is `Lexer`. |
| `[grammar]` | Inline `.g4` grammar text. |
| `[grammarFile]` | Workspace-relative path to a `.g4` file. |
| `[slaveGrammar]` | Delegate `.g4` grammar text. Can repeat for multiple delegates. |
| `[start]` | Entry rule name for `Parser` and `CompositeParser` cases. |
| `[input]` | Input text for one run. Can repeat for multiple runs. |
| `[output]` | Expected full-LL stdout for the previous `[input]`. Default is empty. |
| `[errors]` | Expected full-LL stderr for the previous `[input]`. Default is empty. |
| `[output.static-parser-dfa]` | Expected stdout override for `--static-parser-dfa`. Requires `[notes]`. |
| `[errors.static-parser-dfa]` | Expected stderr override for `--static-parser-dfa`. Requires `[notes]`. |
| `[output.static-dfa-only]` | Explicit expected stdout for `--static-dfa-only`. |
| `[errors.static-dfa-only]` | Explicit expected stderr for `--static-dfa-only`. |
| `[flags]` | One flag per line. |
| `[skip]` | Non-empty reason for a known bug or temporary skip in all modes. |
| `[skip.static-parser-dfa]` | Non-empty reason for a known bug or temporary skip in `--static-parser-dfa` mode. |
| `[skip.static-dfa-only]` | Non-empty reason for a known bug or temporary skip in `--static-dfa-only` mode. |
| `[unsupported]` | Non-empty reason for a permanent incompatibility in all modes. |
| `[unsupported.static-parser-dfa]` | Non-empty reason for a permanent incompatibility in `--static-parser-dfa` mode. |
| `[unsupported.static-dfa-only]` | Non-empty reason for a permanent incompatibility in `--static-dfa-only` mode. |
| `[notes]` | Free-form notes. Required when a descriptor overrides `--static-parser-dfa` baselines. |

Every descriptor must specify `[grammar]` or `[grammarFile]`, not both.
A descriptor cannot specify both `[skip]` and `[unsupported]` (or per-mode equivalents) for the same scope.

## Multiple inputs

Each `[input]` section starts a new run.
The `[output]`, `[errors]`, and per-mode `[output.<mode>]` and `[errors.<mode>]` sections after an `[input]` belong to that run.
The harness generates and compiles the case binary one time, then runs the binary one time for each `[input]`.

If a run fails in a multi-input descriptor, the error report names the case id and the 0-based input index.
If a descriptor has no `[input]` section, the harness runs the binary one time with empty input.

## Flags

The `[flags]` section accepts one flag per line:

- `printTree`: Prints the `string_tree` output of the start rule on stdout. This flag is valid only for `Parser` and `CompositeParser` cases. Witness grammars stay unchanged without wrapper rules or `@after` actions.
- `showDFA`: Prints the adaptive lexer DFA cache after token output. The harness marks cases with this flag as unsupported in `--static-lexer-dfa` and `--static-dfa-only` modes.
- `showDiagnosticErrors`: Attaches `DiagnosticErrorListener` to the parser. The harness marks cases with this flag as unsupported in `--static-parser-dfa` and `--static-dfa-only` modes.
- `traceATN`: Marks cases that inspect adaptive ATN traces. The harness marks cases with this flag as unsupported in `--static-parser-dfa` and `--static-dfa-only` modes.
- `predictionMode=<MODE>`: Sets the parser prediction mode (`LL` or `SLL`). Default is `LL`. The harness marks cases with this flag as unsupported in `--static-dfa-only` mode.

## Execution modes and baselines

The harness supports three sweep modes:

- `--adaptive` (or `--static-lexer-dfa`): Compares against the full-LL `[output]` and `[errors]` baselines.
- `--static-parser-dfa` (or `--static-lexer-dfa --static-parser-dfa` as `static-dfa`): Inherits full-LL `[output]` and `[errors]` when mode sections are absent. An override (`[output.static-parser-dfa]` or `[errors.static-parser-dfa]`) requires a non-empty `[notes]` section that documents the exception.
- `--static-dfa-only`: Generates static lexer and parser tables with no adaptive fallback. This mode never inherits from full LL. Every run requires `[output.static-dfa-only]`, `[errors.static-dfa-only]`, or both, even when the result matches full LL. An omitted `[errors.static-dfa-only]` means empty stderr, and an empty `[output.static-dfa-only]` records empty stdout and stderr. A missing baseline fails the case with `MISSING-BASELINE`.

When no mode flag is passed, the harness runs all three modes (`adaptive`, `static-dfa`, and `static-dfa-only`).

## Blessing baselines

The `--bless` flag runs the selected cases in the chosen mode and updates their baseline sections in place.
In `--static-parser-dfa` mode, `--bless` writes an override only when the result differs from full LL, and removes stale overrides that match full LL.
In `--static-dfa-only` mode, `--bless` writes an explicit baseline for every run.

If a case fails codegen, fails compilation, or crashes, `--bless` leaves the descriptor file unchanged.
Programmatic cases in `src/custom_descriptors.rs` have no `.txt` file, so `--bless` does not rewrite them.

## Shared grammars

Some `.g4` files in `crates/dbt-antlr-runtime/grammars/` are shared with `dbt-antlr-codegen` tests.
The `[grammarFile]` section takes the workspace-relative path of the grammar, for example `crates/dbt-antlr-runtime/grammars/parser/UnsoundSimple.g4`.
The harness reads that file directly, so the descriptor and codegen tests always use the same grammar.

## Whitespace and trailing newlines

Plain unquoted sections trim outer whitespace.
For `[output]` and `[errors]`, the harness appends a trailing `\n` to every non-empty unquoted value.
Single-line values also get a trailing `\n`.

In the upstream ANTLR format, a single-line `[output]` had no trailing newline.
As a result, `println!` output needed `"""...\n"""`.
This harness removes that quirk for `[output]` and `[errors]`.
Vendored files in `corpus/` keep their upstream `"""...\n"""` blocks, and both forms give identical bytes.

Triple quotes (`"""..."""`) keep exact bytes when an `[output]` or `[errors]` value has no trailing newline or keeps outer spaces.
For `[input]`, single-line unquoted values have no trailing newline, and multi-line unquoted values end with `\n`.
Triple quotes (`"""...\n"""`) add a trailing newline to a single-line `[input]`.

## Example

```text
[type]
Parser

[grammarFile]
crates/dbt-antlr-runtime/grammars/parser/UnsoundSimple.g4

[start]
top

[flags]
printTree

[input]
c b p a d e d x

[output]
(top (a c b p (a a d) e d) x)

[input]
c b p a d x

[output]
(top (a c b p a d) x)
```

## Run the suite

Run all cases across all three modes (`adaptive`, `static-dfa`, and `static-dfa-only`):

```sh
cargo run -p runtime-testsuite
```

Limit the sweep to one or more modes with explicit mode flags:

```sh
cargo run -p runtime-testsuite -- --adaptive
cargo run -p runtime-testsuite -- --static-lexer-dfa --static-parser-dfa
cargo run -p runtime-testsuite -- --static-dfa-only
```

By default, the harness prints one progress mark for each case: `.` for a pass, `F` for a failure, and `B` for a blessed baseline.
The lines wrap at 80 columns, and the failure details come after the marks.
To print no progress marks, add `-q` or `--quiet`.
To print one `PASS` line for each case and list the `unsupported` cases, add `-v` or `--verbose`:

```sh
cargo run -p runtime-testsuite -- -q
cargo run -p runtime-testsuite -- -v
```

To update baselines in place, pass `--bless` with one explicit mode:

```sh
cargo run -p runtime-testsuite -- --bless --static-dfa-only
```

To skip the vendored `corpus/` tree, add `--no-corpus`.

To run one group, pass `--group`:

```sh
cargo run -p runtime-testsuite -- --group StaticParser
```

To run one case, pass `--case`:

```sh
cargo run -p runtime-testsuite -- --case StaticParser/UnsoundSimple
```

To keep generated files after a pass, add `--keep`.
