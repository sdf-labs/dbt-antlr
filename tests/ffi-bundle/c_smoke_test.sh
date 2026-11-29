#!/usr/bin/env bash
# Build the test bundle as a static library. Then compile c/smoke.c against
# include/antlr.h as C and as C++, link it with the library, and run it.
set -euo pipefail

WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
INCLUDE_DIR="$WORKSPACE_ROOT/crates/dbt-antlr-runtime/include"
STATICLIB="$WORKSPACE_ROOT/target/release/libdbt_antlr_ffi_test_bundle.a"
OUT_DIR="$WORKSPACE_ROOT/target/release/c-smoke-test"

if ! BUILD_LOG="$(cargo rustc --release --quiet --color never \
    --manifest-path "$WORKSPACE_ROOT/Cargo.toml" -p dbt-antlr-ffi-test-bundle \
    --lib --crate-type staticlib -- --print native-static-libs 2>&1)"; then
    echo "$BUILD_LOG" >&2
    exit 1
fi

read -r -a NATIVE_LIBS <<<"$(sed -n 's/^note: native-static-libs: //p' <<<"$BUILD_LOG")"
if [[ ${#NATIVE_LIBS[@]} -eq 0 ]]; then
    echo "$BUILD_LOG" >&2
    echo "error: rustc did not print the native-static-libs of the bundle" >&2
    exit 1
fi

mkdir -p "$OUT_DIR"

smoke() {
    local compiler="$1" language="$2" standard="$3"
    local binary="$OUT_DIR/smoke-$standard"
    echo "C ABI smoke test: $compiler -std=$standard"
    "$compiler" "-std=$standard" -Wall -Wextra -Wpedantic -Werror -I "$INCLUDE_DIR" \
        -x "$language" "$SCRIPT_DIR/c/smoke.c" -x none "$STATICLIB" "${NATIVE_LIBS[@]}" \
        -o "$binary"
    "$binary"
}

smoke "${CC:-cc}" c c99
smoke "${CXX:-c++}" c++ c++11
