# dbt-antlr

A pure-Rust ANTLR v4 toolchain+runtime, with a special emphasis on optimizing
for SQL-like languages.

## Repository layout

- `crates/dbt-antlr-codegen` — the tool: `.g4` loading, semantics, ATN
  construction, and code generation. The emission layer (`src/emission/`) renders
  recognizers for the `dbt-antlr-runtime` runtime from minijinja templates
  (`templates/`); the `dbt-antlr-codegen` binary is the command line
  (`-o`, `-lib`, `-visitor`, `-no-listener`, `--ffi`, `--ffi-client`,
  `--ffi-client-only`, `--python`, ...).
- `crates/dbt-antlr-g4-parser` — the `.g4` grammar front-end.
- `crates/dbt-antlr-runtime` — our ANTLR4 runtime for Rust, plus the optional
  C ABI (`src/ffi/`, `include/antlr.h`, behind `features = ["ffi"]`) over
  parse trees and token lists for shared libraries and foreign-language
  bindings. The `ffi::client` module provides a safe zero-copy Rust client API,
  and `features = ["ffi-dlopen"]` loads grammar bundle `cdylib`s at runtime
  via `GrammarBundle::open` for dynamic or `--ffi-client` typed hosts.
- `python/` — the `dbt_antlr` Python package: zero-copy CFFI bindings and typed
  parse trees over `dbt_antlr_runtime::ffi`.
- `tests/runtime-testsuite` — harness and vendored post-rendered corpus of the
  ANTLR runtime conformance suite.
- `tests/ffi-bundle` — a multi-grammar FFI bundle (`rlib`, `staticlib`, and
  `cdylib`) of test grammars for the Rust/C ABI tests, typed Rust client tests,
  and Python tests.
- `tests/ffi-bundle-v2` — a second `cdylib` bundle with evolved `Labels`
  grammars for simultaneous `dlopen` isolation and schema-drift tests.
- `tests/ffi-host` — a host-only test crate (`features = ["ffi-dlopen"]` and
  `--ffi-client-only`, with no Cargo dependency on any bundle) that loads both
  `cdylib` bundles at runtime.

## History and credits

This project supersedes [dbt-antlr4](https://github.com/sdf-labs/antlr4/). It
originated by taking the Antlr codegen tool ported to Rust by
`antlr-rust-runtime`, and retargetting it for the `dbt-antlr4` runtime.

This repository traces its lineage through three upstream projects, all
BSD-3-Clause licensed:

- **[ANTLR 4](https://github.com/antlr/antlr4)** (The ANTLR Project, Terence
  Parr and contributors) — the original parser generator and the definition of
  the semantics this toolchain reimplements. Our runtime crate is a fork of the
  [dbt-antlr-runtime fork](https://github.com/sdf-labs/antlr4) of ANTLR 4, and our
  conformance tests started from the ANTLR runtime test suite and its `.interp`
  fixtures.
- **[antlr4rust](https://github.com/rrevenantt/antlr4rust)** (Konstantin
  Anisimov, Alex Snaps, and contributors) — the original ANTLR4 runtime for
  Rust, from which the `dbt-antlr-runtime` runtime crate descends (see
  `crates/dbt-antlr-runtime/LICENSE.txt`).
- **[antlr-rust-runtime](https://github.com/ophi-dev/antlr-rust-runtime)**
  (Konstantin Vyatkin / Ophidiarium contributors) — a from-scratch, pure-Rust
  reimplementation of the ANTLR v4 tool and runtime. The tool side of this
  repository (`dbt-antlr`, `dbt-antlr-g4-parser`, the
  conformance-test harness, and — for now — `antlr-rust-runtime`) was
  seeded from v0.34.0 of that project (see `LICENSE`).

We are grateful to the authors of all three projects.
