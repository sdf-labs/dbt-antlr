# Basic sanity checks

## Main Rust code base

If you're touching the main Rust code base (including FFI), do
- `cargo test --workspace`
- `cargo fmt`
- `cargo clippy --workspace`
- Full e2e testsuite: `cargo run -p runtime-testsuite -- -q`

If you're touching feature-gated code, run test/clippy again with
`--all-features`. (And I trust you'll use e.g. `-q` to cut down output noise as
appropriate)

## Python bindings

If you're touching the `python/` subdir, you'll want:

```sh
.venv/bin/python -m pytest -q python/tests
.venv/bin/python -m mypy --config-file python/pyproject.toml python/dbt_antlr
.venv/bin/basedpyright
.venv/bin/ruff format python
.venv/bin/ruff check --fix python
```

This is assuming, of course, you've already setup the `.venv/` Python
environment using `python/setup_venv.sh`.

# Generated fixtures under source control

## Generated source files

If you make changes to the codegen templates (.jinja) or codegen logic, the test
`.g4` grammars, or the `dbt-antlr-g4-parser/grammars` itself, regenerate the
checked-in generated source files with

```sh
tests/ffi-bundle/gen_grammars.sh
crates/dbt-antlr-runtime/gen_test_grammars.sh
crates/dbt-antlr-g4-parser/regen_frontend.sh
```

## `insta` snapshot tests

Some tests utilize `insta` to manage test baselines (.snap). These baselines
must be identical on every machine and platform, so when authoring tests:
- Never snapshot absolute/temp paths — invoke tools with relative paths and a
  set working directory
- Don't normalize snapshots by string-replacing paths (Windows separators + JSON
  escaping break it silently)
- Watch for layout-dependent rendering (miette's fixed-width wrapping makes wrap
  points path-length-dependent)
