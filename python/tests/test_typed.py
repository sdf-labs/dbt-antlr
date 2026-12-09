"""Typed parse-tree classes, typed child/token accessors, and static typing."""

from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path

import pytest

from dbt_antlr import ErrorNode, Grammar, GrammarBundle, TerminalNode, Token, Tree

REPO = Path(__file__).resolve().parents[2]


def test_typed_csv_contexts_and_accessors(csv_parser) -> None:
    with csv_parser.csvFile('name,age\n"ada",36\n,0\n') as tree:
        assert type(tree) is csv_parser.CsvFileContext
        assert repr(tree) == "<CsvFileContext>"

        hdr = tree.hdr()
        assert type(hdr) is csv_parser.HdrContext
        hdr_row = hdr.row()
        assert type(hdr_row) is csv_parser.RowContext
        assert [f.TEXT().text for f in hdr_row.field()] == ["name", "age"]
        assert hdr_row.field(0).STRING() is None
        assert hdr_row.field(1).TEXT().text == "age"
        assert hdr_row.field(2) is None
        assert hdr_row.field(-1) is None

        rows = tree.row()
        assert len(rows) == 2
        assert tree.row(0) == rows[0]
        assert tree.row(1) == rows[1]
        assert tree.row(2) is None
        assert rows[0].field(0).STRING().text == '"ada"'
        assert rows[0].field(0).TEXT() is None
        assert rows[0].field(1).TEXT().text == "36"
        assert rows[1].field(0).TEXT() is None and rows[1].field(0).STRING() is None


def test_typed_labeled_alternatives_and_pattern_matching(labels_parser) -> None:
    def eval_expr(expr) -> int:
        assert isinstance(expr, labels_parser.EContext)
        match expr:
            case labels_parser.AddContext():
                left, right = expr.e()
                assert expr.e(0) == left and expr.e(1) == right and expr.e(2) is None
                return eval_expr(left) + eval_expr(right)
            case labels_parser.MultContext():
                left, right = expr.e()
                return eval_expr(left) * eval_expr(right)
            case labels_parser.ParensContext():
                inner = expr.e()
                assert inner is not None
                return eval_expr(inner)
            case labels_parser.IncContext():
                return eval_expr(expr.e()) + 1
            case labels_parser.DecContext():
                return eval_expr(expr.e()) - 1
            case labels_parser.AnIntContext():
                tok = expr.INT()
                assert isinstance(tok, Token)
                return int(tok.text)
            case labels_parser.AnIDContext():
                tok = expr.ID()
                assert isinstance(tok, Token)
                return {"a": 10, "b": 4}[tok.text]
            case _:
                raise AssertionError(f"unexpected node: {expr!r}")

    with labels_parser.s("{ (a + 2) * (b++) }") as stmt:
        assert type(stmt) is labels_parser.SContext
        assert stmt.e() is None
        blk = stmt.blk()
        assert type(blk) is labels_parser.BlkContext
        inner = blk.s()
        assert type(inner) is labels_parser.SContext
        assert inner.blk() is None
        assert eval_expr(inner.e()) == (10 + 2) * (4 + 1)

    with labels_parser.e("10--") as dec_expr:
        assert type(dec_expr) is labels_parser.DecContext
        assert eval_expr(dec_expr) == 9


def test_typed_token_lists_and_non_entry_rule_contexts(keywords_parser) -> None:
    with keywords_parser.from_("class alpha beta gamma lambda z") as tree:
        assert type(tree) is keywords_parser.FromContext
        assert isinstance(tree.EOF(), Token)
        stmts = tree.statement()
        assert len(stmts) == 2
        assert tree.statement(0) == stmts[0]

        cls_stmt = stmts[0].class_()
        assert type(cls_stmt) is keywords_parser.ClassContext
        assert cls_stmt.CLASS().text == "class"
        ids = cls_stmt.ID()
        assert [tok.text for tok in ids] == ["alpha", "beta", "gamma"]
        assert cls_stmt.ID(1).text == "beta"
        assert cls_stmt.ID(3) is None
        assert cls_stmt.ID(-1) is None

        lam_stmt = stmts[1].lambda_()
        assert type(lam_stmt) is keywords_parser.LambdaContext
        assert lam_stmt.LAMBDA().text == "lambda"
        nested = lam_stmt.nested()
        assert type(nested) is keywords_parser.NestedContext
        assert nested.ID().text == "z"


def test_untyped_grammar_falls_back_to_base_tree(native) -> None:
    # A standalone Grammar constructed before rule_types registration yields
    # plain Tree rule nodes plus TerminalNode / ErrorNode leaves.
    raw_grammar = Grammar(
        GrammarBundle.load(native), "csv", native.lib.antlr_grammar_lookup(b"csv", 3)
    )
    with raw_grammar.parse(0, "a\nb\n") as tree:
        assert type(tree) is Tree
        assert repr(tree) == "<Tree rule csvFile>"
        leaf = tree[0][0][0][0]
        assert type(leaf) is TerminalNode
        assert repr(leaf) == "<TerminalNode 'a'>"


def test_typed_error_nodes(labels_parser) -> None:
    with labels_parser.s("{ ( a + 1 }", recovery=True) as stmt:
        parens = stmt.blk().s().e()
        assert type(parens) is labels_parser.ParensContext
        missing = parens[-1]
        assert type(missing) is ErrorNode
        assert repr(missing) == "<ErrorNode \"<missing ')'>\">"
        assert missing.symbol.text == "<missing ')'>"


def test_stale_alt_labels_and_rule_types_raise_import_error(native) -> None:
    bundle = GrammarBundle.load(native)
    with pytest.raises(ImportError, match="alternative labels"):
        bundle.grammar("labels", rule_names=("s", "e", "blk"), alt_labels=((), ("wrong",), ()))
    with pytest.raises(ImportError, match="rule count"):
        bundle.grammar("csv", rule_types=((Tree, ()),))
    with pytest.raises(ImportError, match="alternative types"):
        bundle.grammar(
            "labels",
            rule_types=((Tree, ()), (Tree, ()), (Tree, ())),
        )


# A module that uses the generated modules of the test bundle.
_CONSUMER = """from __future__ import annotations

from antlr_test_bundle import (
    csv_parser,
    keywords_lexer,
    keywords_parser,
    labelkinds_parser,
    labels_parser,
)
from dbt_antlr import ErrorNode, LexContext, TerminalNode, Token, TokenList, Tree


def consume_csv(data: str) -> list[str]:
    with csv_parser.csvFile(data) as root:
        hdr: csv_parser.HdrContext | None = root.hdr()
        rows: tuple[csv_parser.RowContext, ...] = root.row()
        first_row: csv_parser.RowContext | None = root.row(0)
        assert hdr is not None and first_row is not None and rows
        fields: tuple[csv_parser.FieldContext, ...] = first_row.field()
        first_field: csv_parser.FieldContext | None = first_row.field(0)
        assert first_field is not None
        tok: Token | None = first_field.TEXT()
        return [f.source_text for f in fields] + ([tok.text] if tok else [])


def consume_labels(data: str) -> str:
    with labels_parser.e(data) as expr:
        base: Tree = expr
        match expr:
            case labels_parser.AddContext():
                operands: tuple[labels_parser.EContext, ...] = expr.e()
                lhs: labels_parser.EContext | None = expr.e(0)
                return f"{len(operands)}:{lhs is not None}:{base.source_text}"
            case labels_parser.AnIntContext():
                num: Token | None = expr.INT()
                return num.text if num is not None else ""
            case _:
                return expr.get_text()


def consume_keywords(data: str) -> list[str]:
    with keywords_parser.class_(data) as cls_ctx:
        ids: tuple[Token, ...] = cls_ctx.ID()
        first: Token | None = cls_ctx.ID(0)
        leaf: Tree = cls_ctx[0]
        if isinstance(leaf, (TerminalNode, ErrorNode)):
            sym: Token = leaf.symbol
            _ = sym.text
        return [t.text for t in ids] + ([first.text] if first else [])


def consume_element_labels(data: str) -> list[str]:
    with labelkinds_parser.file(data) as root:
        items: tuple[labelkinds_parser.ItemContext, ...] = root.items
        end: Token | None = root.end
        out = [end.text] if end is not None else []
        for item in items:
            match item:
                case labelkinds_parser.AssignContext():
                    key: Token | None = item.key
                    value: labelkinds_parser.ExprContext | None = item.value
                    if key is not None and value is not None:
                        operands: tuple[labelkinds_parser.ExprContext, ...] = value.operands
                        left: labelkinds_parser.ExprContext | None = value.left
                        atom: labelkinds_parser.AtomContext | None = value.value
                        out += [key.text, str(len(operands)), str(left), str(atom)]
                case labelkinds_parser.DeclareContext():
                    names: tuple[Token, ...] = item.names
                    type_ref: labelkinds_parser.TypeRefContext | None = item.type
                    out += [name.text for name in names] + [str(type_ref)]
                case labelkinds_parser.NegatedContext():
                    negated: Token | None = item.not_
                    rest: tuple[Token, ...] = item.rest
                    out += [str(negated), str(len(rest))]
                case labelkinds_parser.WildcardContext():
                    wild: labelkinds_parser.WildcardsContext | None = item.wild
                    if wild is not None:
                        head: Token | None = wild.head
                        tail: tuple[Token, ...] = wild.tail
                        out += [str(head), str(len(tail))]
                case _:
                    pass
        return out


def consume_tokens(data: str) -> list[tuple[int, str]]:
    mode: int = keywords_lexer.QUOTED
    context: LexContext = keywords_lexer.lex(data, mode=mode, recovery=True)
    with context as tokens:
        typed: TokenList = tokens
        first: Token = tokens[0]
        rest: tuple[Token, ...] = tokens[1:]
        _ = (typed.syntax_errors, first.channel, rest)
        default: int = keywords_lexer.DEFAULT_TOKEN_CHANNEL
        return [(t.type, t.text) for t in tokens if t.channel == default]
"""

_GENERATED_MODULES = tuple(
    f"{grammar}_{kind}"
    for grammar in ("csv", "labels", "keywords", "labelkinds")
    for kind in ("parser", "lexer")
)


def _write_consumer(bundle_package: Path, tmp_path: Path) -> list[str]:
    """Writes `_CONSUMER` and returns the paths of the generated modules and of the consumer."""
    consumer = tmp_path / "consumer.py"
    consumer.write_text(_CONSUMER, encoding="utf-8")
    return [str(bundle_package / f"{name}.py") for name in _GENERATED_MODULES] + [str(consumer)]


def test_mypy_strict_accepts_generated_typed_modules(bundle_package: Path, tmp_path: Path) -> None:
    pytest.importorskip("mypy")
    files = _write_consumer(bundle_package, tmp_path)
    env_path = f"{bundle_package.parent}:{REPO / 'python'}"
    result = subprocess.run(
        [
            sys.executable,
            "-m",
            "mypy",
            "--strict",
            "--config-file",
            str(REPO / "python" / "pyproject.toml"),
            "--cache-dir",
            str(tmp_path / "mypy-cache"),
            *files,
        ],
        env={"PYTHONPATH": env_path, "MYPYPATH": env_path, "PATH": ""},
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode == 0, f"{result.stdout}\n{result.stderr}"


def test_basedpyright_accepts_generated_typed_modules(bundle_package: Path, tmp_path: Path) -> None:
    # The generated modules use standard mode, and the consumer uses strict
    # mode. Thus, no unknown type gets into the code of a user.
    pytest.importorskip("basedpyright")
    files = _write_consumer(bundle_package, tmp_path)
    config = tmp_path / "pyrightconfig.json"
    config.write_text(
        json.dumps(
            {
                "include": files,
                "extraPaths": [str(bundle_package.parent), str(REPO / "python")],
                "pythonVersion": "3.10",
                "typeCheckingMode": "standard",
                "strict": [files[-1]],
            }
        ),
        encoding="utf-8",
    )
    result = subprocess.run(
        [
            sys.executable,
            "-m",
            "basedpyright",
            "--project",
            str(config),
            "--pythonpath",
            sys.executable,
        ],
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode == 0, f"{result.stdout}\n{result.stderr}"
