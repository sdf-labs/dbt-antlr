#!/usr/bin/env bash
# Regenerate tests/gen/ with the Rust codegen (dbt-antlr-codegen).
set -euo pipefail

WORKSPACE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
GEN_BIN="$WORKSPACE_ROOT/target/debug/dbt-antlr-codegen"

cargo build --quiet --manifest-path "$WORKSPACE_ROOT/Cargo.toml" \
    -p dbt-antlr-codegen --bin dbt-antlr-codegen

declare -a GRAMMARS=(
    "VisitorBasic"
    "VisitorCalc"
    "CSV"
    "ReferenceToATN"
    "XMLLexer"
    "SimpleLR"
    "Labels"
#    "FHIRPath"
)

declare -a ADDITIONAL_ARGS=(
    "-visitor"
    "-visitor"
    "-visitor"
    ""
    ""
    ""
    ""
)

for i in "${!GRAMMARS[@]}"; do
    grammar="${GRAMMARS[$i]}"
    arg="${ADDITIONAL_ARGS[$i]}"
    file_name="${grammar}.g4"

    cmd=("$GEN_BIN" -o "$SCRIPT_DIR/tests/gen" "$SCRIPT_DIR/grammars/$file_name")
    if [[ -n "$arg" ]]; then
        cmd+=("$arg")
    fi

    echo "Generating: $grammar"
    "${cmd[@]}"
done

STATIC_TMP="$(mktemp -d)"
trap 'rm -rf "$STATIC_TMP"' EXIT

# `--static-parser-dfa` differential fuzzing witness: FuzzExpr is generated
# both adaptive and with `--static-parser-dfa` (`fuzzexprparser_static.rs`).
echo "Generating: parser/FuzzExpr"
"$GEN_BIN" -no-listener -o "$SCRIPT_DIR/tests/gen" "$SCRIPT_DIR/grammars/parser/FuzzExpr.g4"
echo "Generating: fuzzexprparser_static"
"$GEN_BIN" -no-listener --static-parser-dfa -o "$STATIC_TMP" "$SCRIPT_DIR/grammars/parser/FuzzExpr.g4"
mv "$STATIC_TMP/fuzzexprparser.rs" "$SCRIPT_DIR/tests/gen/fuzzexprparser_static.rs"

# Adaptive GuardExpr parser for the shared-descent protocol unit tests
# (tests/shared_descent.rs).
echo "Generating: parser/GuardExpr"
"$GEN_BIN" -no-listener -o "$SCRIPT_DIR/tests/gen" "$SCRIPT_DIR/grammars/parser/GuardExpr.g4"

# Exhaustive short-sentence differential witnesses (tests/sibling_invocations.rs).
for grammar in "LoopSibling" "PostfixSibling"; do
    lower="$(echo "$grammar" | tr '[:upper:]' '[:lower:]')"
    echo "Generating: parser/$grammar"
    "$GEN_BIN" -no-listener -o "$SCRIPT_DIR/tests/gen" "$SCRIPT_DIR/grammars/parser/$grammar.g4"
    echo "Generating: ${lower}parser_static"
    "$GEN_BIN" -no-listener --static-parser-dfa -o "$STATIC_TMP" "$SCRIPT_DIR/grammars/parser/$grammar.g4"
    mv "$STATIC_TMP/${lower}parser.rs" "$SCRIPT_DIR/tests/gen/${lower}parser_static.rs"
done


# The thread stack check witness for rule functions with arguments
# (tests/deep_recursion.rs).
echo "Generating: parser/DeepArgs"
"$GEN_BIN" -no-listener -o "$SCRIPT_DIR/tests/gen" "$SCRIPT_DIR/grammars/parser/DeepArgs.g4"

# The list label witness: the lists of `+=` labels live in the arena
# (tests/list_labels.rs).
echo "Generating: parser/ListLabels"
"$GEN_BIN" -no-listener -o "$SCRIPT_DIR/tests/gen" "$SCRIPT_DIR/grammars/parser/ListLabels.g4"
