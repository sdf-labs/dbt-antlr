# dbt-antlr-codegen

Rust library and `dbt-antlr-codegen` command for compiling ANTLR v4 grammars
into Rust source compatible with `dbt-antlr-runtime`.

Use it from a build script:

```toml
[dependencies]
dbt-antlr-runtime = "0.1"

[build-dependencies]
dbt-antlr-codegen = { version = "0.1", default-features = false, features = ["generator"] }
```

```rust,no_run
fn main() {
    dbt_antlr_codegen::Config::new("grammar/MyParser.g4")
        .generate()
        .expect("grammar generation failed");
}
```

`Config` writes the generated files to `OUT_DIR` by default and prints
`cargo:rerun-if-changed` directives covering the grammars and their import
search directories. `Config::generate` also prints each grammar warning as a
`cargo:warning` directive, so that cargo shows it in the build output. For
example, a parser grammar that refers to a token that its `tokenVocab` lexer
does not define gets a `G4S030` warning. Call `.strict(true)` (`--strict` on
the command line) to make this warning an error, or `.quiet(true)` (`-q` or
`--quiet` on the command line) to print only the errors. When a run has
diagnostics, the command line ends them with a summary line that counts them
by code, for example
`summary: Trino.g4: 0 errors, 3 warnings (2 G4S192, 1 G4S193)`. With
`--quiet`, the summary line stays and says that warnings were hidden. Wrap
the generated files with `include!` inside a module carrying
`#![allow(clippy::all, warnings)]`.
`default-features = false` skips the `fancy` diagnostics rendering used by
the command-line tool and noticeably shrinks the build-dependency tree.

## FFI bundles, Rust clients, and Python bindings

- `--ffi` (`Config::ffi`) generates `<parser>_ffi.rs` in the output directory
  for each parser. The generated module defines a
  `dbt_antlr_runtime::ffi::Grammar` static (`GRAMMAR`) so a `staticlib` or
  `cdylib` bundle crate can export one or more grammars through the C ABI of
  `dbt_antlr_runtime::ffi` (`features = ["ffi"]`). C callers can parse an
  input (`antlr_parse`), or lex it with the lexer of the grammar
  (`antlr_lex`). The grammar description also has a label table for each
  rule context. C callers read the element labels (`x=e`, `xs+=e`) of a
  rule node in place through these tables.
- `--ffi-client` (`Config::ffi_client`) implies `--ffi` and generates thin
  typed Rust client modules (`<parser>_client.rs` and `<lexer>_client.rs`)
  for `dbt_antlr_runtime::ffi::client`. Each `<Parser>Client` binds to a
  `GrammarBundle` with `bind` or `bind_as` and exposes zero-copy typed views
  over `Tree<'s>`. Bind-time checks compare rule names, entry flags, `# alt`
  labels, element labels, and token tables. Each `<Lexer>Client` validates the
  lexer token tables across the full lexer vocabulary and exposes typed token,
  channel, and mode constants with `lex` methods.
  An optional `--ffi-client-out <dir>` (`Config::ffi_client_out_dir`) writes
  the client modules to `<dir>` instead of the output directory.
- `--ffi-client-only` (`Config::ffi_client_only`) emits only the
  `<parser>_client.rs` and `<lexer>_client.rs` modules. It does not emit
  recognizers, listeners, visitors, or `<parser>_ffi.rs`. Use this option in
  a host crate that loads a grammar bundle `cdylib` at runtime through
  `dbt-antlr-runtime = { features = ["ffi-dlopen"] }`:

  ```rust,no_run
  // build.rs
  fn main() {
      dbt_antlr_codegen::Config::new("grammar/MyParser.g4")
          .ffi_client_only(true)
          .generate()
          .expect("client generation failed");
  }
  ```

  Include the generated file from `OUT_DIR` in a module:

  ```rust,ignore
  pub mod my_parser {
      include!(concat!(env!("OUT_DIR"), "/myparser_client.rs"));
  }
  ```
- `--python` (`Config::python`) implies `--ffi` and also generates modules for
  the `dbt_antlr` Python package. For each parser, a typed `<name>_parser.py`
  module defines rule and labeled-alternative `Tree` subclasses, typed
  child/token accessors, typed element label properties (`x=e`, `xs+=e`), and
  one parse entry function per rule. For each lexer, a `<name>_lexer.py` module
  defines the token type, channel, and mode constants, along with a `lex`
  function over `antlr_lex`.
  An optional `--python-out <dir>` (`Config::python_out_dir`) places the Python
  modules in `<dir>` instead of the output directory.

## Pinned-binary mode

If compiling the generator itself is too expensive for your build pipeline,
skip the `generator` feature and download a pinned release binary instead:

```toml
[build-dependencies]
dbt-antlr-codegen = { version = "0.1", default-features = false, features = ["download"] }
```

```rust,no_run
fn main() {
    dbt_antlr_codegen::Config::new("grammar/MyParser.g4")
        .pinned_release("0.1.0")
        .generate()
        .expect("grammar generation failed");
}
```

This downloads the `dbt-antlr-codegen` binary for the build host from the
GitHub release `dbt-antlr-codegen-v0.1.0`, verifies its SHA-256 checksum
(optionally pinned further with `pinned_release_sha256`), caches it under
`OUT_DIR`, and invokes it. Requires `curl` on `PATH`.

Prebuilt binaries are currently published for `0.1.0` only; later releases
ship crates.io-only until binary distribution is re-enabled (see `RELEASE.md`).

Or install the command:

```bash
cargo install dbt-antlr-codegen
```
