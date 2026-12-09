"""Element labels (`x=e`, `xs+=e`) as properties of the typed contexts."""

from __future__ import annotations

from collections.abc import Iterable

import pytest

from dbt_antlr import GrammarBundle, Token

ALL_ALTERNATIVES = (
    "a = 1 * 2 + 3;\n"
    "p, q, r, s, t : u;\n"
    "+ - + - + (4);\n"
    "! x y z w v;\n"
    "call f;\n"
    "opt;\n"
    "opt g 5;\n"
    "? ? ? ?;\n"
    "% a ; 7;\n"
)


def texts(tokens: Iterable[Token]) -> list[str]:
    return [token.text for token in tokens]


def test_rule_and_token_labels(labelkinds_parser) -> None:
    p = labelkinds_parser
    with p.file(ALL_ALTERNATIVES) as file:
        items = file.items
        assert isinstance(items, tuple)
        assert items == file.item()
        assert [type(item) for item in items] == [
            p.AssignContext,
            p.DeclareContext,
            p.SignedContext,
            p.NegatedContext,
            p.InvokeContext,
            p.OptionalContext,
            p.OptionalContext,
            p.MarkedContext,
            p.WildcardContext,
        ]
        assert file.end == file.EOF()
        assign, declare, signed, negated, invoke, empty, optional, marked, wildcard = items

        assert assign.key == assign.ID()
        assert assign.key.text == "a"
        value = assign.value
        assert type(value) is p.ExprContext
        assert value == assign.expr()
        assert value.parent == assign

        assert texts(declare.names) == ["p", "q", "r", "s", "t"]
        assert declare.names == declare.ID()
        assert declare.type == declare.typeRef()

        assert signed.sign.text == "+"
        assert texts(signed.signs) == ["-", "+", "-", "+"]
        assert signed.start == signed.atom()
        assert signed.start.inner.source_text == "4"

        assert negated.not_.text == "x"
        assert texts(negated.rest) == ["y", "z", "w", "v"]

        assert invoke.callee == invoke.call()
        assert invoke.callee.name.text == "f"
        assert invoke.callee.property() is None

        assert empty.first is None and empty.second is None
        assert optional.first.text == "g" and optional.second.text == "5"
        assert texts(marked.marks) == ["?", "?", "?", "?"]

        wild = wildcard.wild
        assert type(wild) is p.WildcardsContext
        assert wild == wildcard.wildcards()
        assert wild.head.text == "a"
        assert texts(wild.tail) == [";", "7"]


def test_labels_of_a_left_recursive_rule(labelkinds_parser) -> None:
    with labelkinds_parser.expr("1 * 2 + 3") as add:
        assert add.left is None and add.op is None and add.value is None
        assert add.operands == add.expr()
        assert [operand.source_text for operand in add.operands] == ["1 * 2", "3"]
        mult = add.operands[0]
        assert mult.left == mult.expr(0) and mult.right == mult.expr(1)
        assert mult.op.text == "*"
        assert mult.operands == ()
        assert mult.left.value == mult.left.atom()


def test_labels_of_labeled_alternatives(labels_parser) -> None:
    with labels_parser.e("1 + a * (2)") as add:
        assert type(add) is labels_parser.AddContext
        assert (add.a, add.b) == add.e()
        mult = add.b
        assert type(mult) is labels_parser.MultContext
        assert mult.op.text == "*"
        assert type(mult.b) is labels_parser.ParensContext
        assert mult.b.x.source_text == "2"

    with labels_parser.s("{ 1 }") as stmt:
        assert stmt.q is None


def test_labels_after_error_recovery(labelkinds_parser) -> None:
    with labelkinds_parser.file("= 1; call ;", recovery=True) as file:
        broken, invoke = file.items
        # No alternative matched: the context has no alternative label and
        # no label properties.
        assert type(broken) is labelkinds_parser.ItemContext
        assert not hasattr(broken, "key")
        name = invoke.callee.name
        assert name.text == "<missing ID>"
        assert name.token_index == -1


def test_labels_raise_reference_error_after_the_with_block(labelkinds_parser) -> None:
    with labelkinds_parser.file("a = 1; x, y, z, w : t;") as file:
        assign, declare = file.items
    for access in (
        lambda: file.items,
        lambda: file.end,
        lambda: assign.key,
        lambda: assign.value,
        lambda: declare.names,
    ):
        with pytest.raises(ReferenceError):
            access()


def test_label_properties_reject_the_nodes_of_other_contexts(labelkinds_parser) -> None:
    p = labelkinds_parser
    with p.file("a = 1;") as file:
        assign = file.items[0]
        # The first label of `file` is a rule list, not a token.
        with pytest.raises(TypeError, match="no token label at index 0"):
            p.AssignContext.key.fget(file)
        # `file` has two labels.
        with pytest.raises(TypeError, match="no token label at index 3"):
            p.ExprContext.op.fget(file)
        # A leaf has no labels.
        with pytest.raises(TypeError, match="no token label"):
            p.AssignContext.key.fget(assign[0])


def test_stale_labels_raise_import_error(native, labels_parser) -> None:
    bundle = GrammarBundle.load(native)
    e_tables = (
        (("a", "rule", "e"), ("b", "rule", "e")),
        (("x", "rule", "e"),),
        (("a", "rule", "e"), ("op", "token", None), ("b", "rule", "e")),
        (("x", "rule", "e"),),
        (),
        (),
        (("x", "rule", "e"),),
        (),
    )
    current = (((("q", "rule", "e"),),), e_tables, ((),))
    assert bundle.grammar("labels", labels=current) is labels_parser._grammar
    for stale in (
        (((("q", "token", None),),), e_tables, ((),)),
        (((("q", "rule", "blk"),),), e_tables, ((),)),
        (((("p", "rule", "e"),),), e_tables, ((),)),
        (((),), e_tables, ((),)),
        (((("q", "rule", "e"),),), e_tables[1:], ((),)),
    ):
        with pytest.raises(ImportError, match="element labels"):
            bundle.grammar("labels", labels=stale)
