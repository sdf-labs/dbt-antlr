# dbt-antlr-runtime

[![Crate](https://flat.badgen.net/crates/v/dbt-antlr-runtime)](https://crates.io/crates/dbt-antlr-runtime)
[![docs](https://flat.badgen.net/badge/docs.rs/dbt-antlr-runtime)](https://docs.rs/dbt-antlr-runtime)

The runtime library for the lexers and parsers that
[`dbt-antlr-codegen`](https://crates.io/crates/dbt-antlr-codegen) generates
from ANTLR v4 grammars. It contains the token streams, the ATN simulators,
the arena-allocated parse trees, and the listener and visitor support that the
generated code needs.

## Usage

Generate the recognizers with `dbt-antlr-codegen`, either from a build script
or with the command line tool. See the
[`dbt-antlr-codegen` README](https://crates.io/crates/dbt-antlr-codegen) for
all options.

```toml
[dependencies]
dbt-antlr-runtime = "0.12"

[build-dependencies]
dbt-antlr-codegen = { version = "0.12", default-features = false, features = ["generator"] }
```

```rust,no_run
// build.rs
fn main() {
    dbt_antlr_codegen::Config::new("grammar/MyGrammar.g4")
        .generate()
        .expect("grammar generation failed");
}
```

Or install the command and generate the files once:

```bash
cargo install dbt-antlr-codegen
dbt-antlr-codegen -o src/generated -visitor MyGrammar.g4
```

## Version compatibility

Each generated recognizer contains a `check_version!` stamp that names the
runtime version that `dbt-antlr-codegen` was built against. The stamp accepts a
runtime with the same major version and the same or a later minor version.
If the check fails, the build stops with a compile-time error. Update the
runtime dependency or generate the parser again.

## Features

- `ffi` — a C ABI over parse trees and token lists (`src/ffi/`,
  `include/antlr.h`), for shared libraries and bindings in other languages.
  Generate the grammar descriptions with `dbt-antlr-codegen --ffi`. We
  recommend `deep-recursion` for all `ffi` builds: a stack overflow stops the
  process of the foreign-language host.
- `deep-recursion` — enable parsing of deeply nested input. Automatically grows
  the thread stack at 1 MiB incremental segments to accommodate deeply nested
  grammatical constructs, up to 16 segments (16 MiB) by default, at which point
  parsing fails with a `NestingLimitExceededError`. Use `set_nesting_limits` to
  change the limit at runtime. Without this feature, deeply nested input can
  overflow the thread stack and stop the process. This feature only works on
  platforms supported by [`stacker`](https://crates.io/crates/stacker). Most
  notably, this feature is incompatible with wasm targets.
- `arena-allocation-limit` — runtime configurable limit on the size of the parse
  tree arena.
- `perf-counters` — counters for profiling. Do not use this feature in
  production builds.

## License

BSD 3-clause. See [`LICENSE.txt`](LICENSE.txt).
Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in this project by you shall be licensed as above,
without any additional terms or conditions.
