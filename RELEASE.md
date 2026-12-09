# Releasing dbt-antlr

This workspace ships three crates in lock-step from one shared `workspace.package` version:

| Crate                 | What it is                                                           | Cadence                   |
|-----------------------+----------------------------------------------------------------------+---------------------------|
| `dbt-antlr-runtime`   | Library that generated parsers compile against                       | Frequent                  |
| `dbt-antlr-codegen`   | The generator: `dbt-antlr-codegen` binary + `dbt_antlr_codegen` build-script library | Occasional    |
| `dbt-antlr-g4-parser` | Internal grammar front-end of the generator                          | Rides along with the tool |

`tests/runtime-testsuite` and `tests/ffi-bundle` are `publish = false`.

## Setup (one time)

Add a `CARGO_REGISTRY_TOKEN` repository secret: a crates.io API token with
publish rights to the three crates. For the first publish, create the crates
on crates.io first (publishing `dbt-antlr-runtime 0.1.0` once by hand with
`cargo publish -p dbt-antlr-runtime` is the simplest way — the dependency
graph is acyclic, so no bootstrap hacks are needed; order is runtime, then
g4-parser, then dbt-antlr-codegen).

## How a release works

1. Every push to `main` runs the **Release-plz** workflow, which opens or
   refreshes one release PR per crate with unreleased changes (version bump
   inferred from commit messages; conventional commits recommended, e.g.
   `feat:`, `fix:`).
2. Merging a release PR publishes that crate to crates.io in dependency
   order, tags the release commit (`dbt-antlr-runtime-vX.Y.Z`,
   `dbt-antlr-g4-parser-vX.Y.Z`, or `dbt-antlr-codegen-vX.Y.Z`), and creates the
   GitHub release.
3. The same workflow run updates the version in `python/pyproject.toml` and
   regenerates the checked-in recognizers (the `dbt-antlr-g4-parser`
   front-end, the runtime test goldens, and `tests/ffi-bundle`) on the release
   branch and commits any diff. The version bump changes the `check_version!`
   stamps and the `Generated ... by dbt-antlr <major>.<minor>` header lines in
   freshly generated recognizers, so this step keeps the versions, the stamps,
   and the checked-in files synchronized when the release PR merges.
4. Wait for the checks on the release PR before merging. GitHub does not
   run `pull_request` workflows on PRs opened by `GITHUB_TOKEN`
   (anti-recursion), so the Release-plz workflow dispatches the CI workflow
   onto the release branch after every refresh. Check runs from a
   `workflow_dispatch` run do not join the PR rollup, so the CI workflow's
   `ci-status` job mirrors the aggregated result as a `ci (dispatched)`
   commit status, which does appear in the release PR checks and links to
   the full run.

## Python package (`python/`)

`python/` defines the pure-Python `dbt-antlr` package (`py3-none-any.whl` and
`sdist`). It wraps grammar bundles compiled against `dbt-antlr-runtime` with
`features = ["ffi"]`. Its version in `python/pyproject.toml` stays equal to the
Cargo workspace version, and `GrammarBundle.load` compares `ANTLR_ABI_VERSION`
with the native module at import time.

To build the distribution archives locally, run:

```bash
python -m build python
```

Each release also publishes the package to PyPI. After release-plz publishes
the crates, the Release-plz workflow starts `.github/workflows/pypi.yml` with
the tag of the release. This workflow builds the archives from the tag and
uploads them with trusted publishing (OIDC). Thus the repository has no PyPI
token. The workflow stops if the tag, the Cargo workspace version, and the
version in `python/pyproject.toml` are not equal.

If the PyPI workflow did not start or did not complete for a release, start it
by hand with the tag of that release. PyPI does not accept a second upload of a
version that it already has.

Binary distribution is currently disabled; see below.

## Binary distribution (currently disabled)

cargo-dist binary builds are disabled while the tool side stabilizes: the
generated `.github/workflows/release.yml` was removed, so releases are
crates.io packages, git tags, and GitHub releases only. `dist-workspace.toml`
and `[profile.dist]` stay in the repo as inert config so re-enabling is cheap.

The `dbt-antlr-codegen-v0.1.0` release keeps its prebuilt archives, so
`Config::pinned_release("0.1.0")` keeps working; later versions have no
archives until distribution is re-enabled.

To re-enable:

1. Restore `.github/workflows/release.yml` from git history, or regenerate it
   with `dist generate`. If regenerating, re-apply the tag-trigger scoping to
   `dbt-antlr-codegen-v[0-9]+.[0-9]+.[0-9]+*` so library tags do not trigger
   binary builds.
2. Store a personal access token (repository contents: write) as a
   `RELEASE_PLZ_TOKEN` secret and set
   `GITHUB_TOKEN: ${{ secrets.RELEASE_PLZ_TOKEN }}` in `release-plz.yml`.
   release-plz pushes tags with the workflow's `GITHUB_TOKEN`, and GitHub does
   not let events from `GITHUB_TOKEN` trigger other workflows. Without the
   PAT, every tool release needs a manual tag re-push to start the binary
   build: `git push origin :refs/tags/dbt-antlr-codegen-vX.Y.Z` followed by
   `git push origin dbt-antlr-codegen-vX.Y.Z`.

## Generated-code compatibility

Generated parsers embed `check_version!("<major>", "<minor>")` naming the
runtime version the tool was built against. The gate accepts any runtime with
the same major and a minor >= the generated one, so additive runtime releases
never break previously generated code. Only bump the runtime's minor in a way
generated code depends on (new APIs the templates emit against) together with
a tool release; the template renders the version from the runtime the tool
was built against, so no manual template edits are needed. The checked-in
recognizers carry truthful stamps: the Release-plz workflow regenerates them
on the release branch as part of every version-bump PR, so the bootstrap
fixpoint and the golden tests pass at every commit on `main`.
