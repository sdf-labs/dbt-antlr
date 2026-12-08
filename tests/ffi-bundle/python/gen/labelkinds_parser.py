# Generated from LabelKinds.g4 by dbt-antlr 0.15
"""Typed parse trees and entry functions for the ``LabelKinds`` grammar.

Each entry function parses an input from one rule and returns a
``dbt_antlr.ParseContext``. Enter the context in a ``with`` statement to get
the typed root rule node. The tree is valid only in the ``with`` block.
"""

from __future__ import annotations

from typing import overload as _overload

from dbt_antlr import GrammarBundle as _GrammarBundle
from dbt_antlr import Input as _Input
from dbt_antlr import ParseContext as _ParseContext
from dbt_antlr import Token as _Token
from dbt_antlr import Tree as _Tree

from . import _native

EOF = -1
T__0 = 1
T__1 = 2
T__2 = 3
T__3 = 4
T__4 = 5
T__5 = 6
T__6 = 7
T__7 = 8
T__8 = 9
T__9 = 10
T__10 = 11
T__11 = 12
T__12 = 13
ID = 14
INT = 15
WS = 16

RULE_file = 0
RULE_item = 1
RULE_expr = 2
RULE_atom = 3
RULE_typeRef = 4
RULE_call = 5


class FileContext(_Tree):
    """Rule context for ``file``."""

    __slots__ = ()

    @_overload
    def item(self) -> tuple[ItemContext, ...]: ...

    @_overload
    def item(self, i: int) -> ItemContext | None: ...

    def item(
        self, i: int | None = None
    ) -> tuple[ItemContext, ...] | ItemContext | None:
        if i is None:
            return self._rule_children(1, ItemContext)
        return self._rule_child(1, ItemContext, i)

    def EOF(self) -> _Token | None:
        return self.token_by_type(-1)


class ItemContext(_Tree):
    """Rule context for ``item``."""

    __slots__ = ()


class AssignContext(ItemContext):
    """Alternative context ``# assign`` of ``item``."""

    __slots__ = ()

    def ID(self) -> _Token | None:
        return self.token_by_type(14)

    def expr(self) -> ExprContext | None:
        return self._rule_child(2, ExprContext)


class DeclareContext(ItemContext):
    """Alternative context ``# declare`` of ``item``."""

    __slots__ = ()

    @_overload
    def ID(self) -> tuple[_Token, ...]: ...

    @_overload
    def ID(self, i: int) -> _Token | None: ...

    def ID(
        self, i: int | None = None
    ) -> tuple[_Token, ...] | _Token | None:
        if i is None:
            return self._tokens(14)
        return self.token_by_type(14, i)

    def typeRef(self) -> TypeRefContext | None:
        return self._rule_child(4, TypeRefContext)


class SignedContext(ItemContext):
    """Alternative context ``# signed`` of ``item``."""

    __slots__ = ()

    def atom(self) -> AtomContext | None:
        return self._rule_child(3, AtomContext)


class NegatedContext(ItemContext):
    """Alternative context ``# negated`` of ``item``."""

    __slots__ = ()


class InvokeContext(ItemContext):
    """Alternative context ``# invoke`` of ``item``."""

    __slots__ = ()

    def call(self) -> CallContext | None:
        return self._rule_child(5, CallContext)


class OptionalContext(ItemContext):
    """Alternative context ``# optional`` of ``item``."""

    __slots__ = ()

    def ID(self) -> _Token | None:
        return self.token_by_type(14)

    def INT(self) -> _Token | None:
        return self.token_by_type(15)


class MarkedContext(ItemContext):
    """Alternative context ``# marked`` of ``item``."""

    __slots__ = ()


class ExprContext(_Tree):
    """Rule context for ``expr``."""

    __slots__ = ()

    def atom(self) -> AtomContext | None:
        return self._rule_child(3, AtomContext)

    @_overload
    def expr(self) -> tuple[ExprContext, ...]: ...

    @_overload
    def expr(self, i: int) -> ExprContext | None: ...

    def expr(
        self, i: int | None = None
    ) -> tuple[ExprContext, ...] | ExprContext | None:
        if i is None:
            return self._rule_children(2, ExprContext)
        return self._rule_child(2, ExprContext, i)


class AtomContext(_Tree):
    """Rule context for ``atom``."""

    __slots__ = ()

    def INT(self) -> _Token | None:
        return self.token_by_type(15)

    def ID(self) -> _Token | None:
        return self.token_by_type(14)

    def expr(self) -> ExprContext | None:
        return self._rule_child(2, ExprContext)


class TypeRefContext(_Tree):
    """Rule context for ``typeRef``."""

    __slots__ = ()

    def ID(self) -> _Token | None:
        return self.token_by_type(14)


class CallContext(_Tree):
    """Rule context for ``call``."""

    __slots__ = ()

    def ID(self) -> _Token | None:
        return self.token_by_type(14)


_grammar = _GrammarBundle.load(_native).grammar(
    "labelkinds",
    rule_names=(
        "file",
        "item",
        "expr",
        "atom",
        "typeRef",
        "call",
    ),
    alt_labels=(
        (),
        (
            "assign",
            "declare",
            "signed",
            "negated",
            "invoke",
            "optional",
            "marked",
        ),
        (),
        (),
        (),
        (),
    ),
    rule_types=(
        (FileContext, ()),
        (
            ItemContext,
            (
                AssignContext,
                DeclareContext,
                SignedContext,
                NegatedContext,
                InvokeContext,
                OptionalContext,
                MarkedContext,
            ),
        ),
        (ExprContext, ()),
        (AtomContext, ()),
        (TypeRefContext, ()),
        (CallContext, ()),
    ),
)


def file(input: _Input, *, recovery: bool = False) -> _ParseContext[FileContext]:
    """Parses ``input`` from the rule ``file``."""
    return _grammar._parse_typed(0, input, FileContext, recovery=recovery)


def item(input: _Input, *, recovery: bool = False) -> _ParseContext[ItemContext]:
    """Parses ``input`` from the rule ``item``."""
    return _grammar._parse_typed(1, input, ItemContext, recovery=recovery)


def expr(input: _Input, *, recovery: bool = False) -> _ParseContext[ExprContext]:
    """Parses ``input`` from the rule ``expr``."""
    return _grammar._parse_typed(2, input, ExprContext, recovery=recovery)


def atom(input: _Input, *, recovery: bool = False) -> _ParseContext[AtomContext]:
    """Parses ``input`` from the rule ``atom``."""
    return _grammar._parse_typed(3, input, AtomContext, recovery=recovery)


def typeRef(input: _Input, *, recovery: bool = False) -> _ParseContext[TypeRefContext]:
    """Parses ``input`` from the rule ``typeRef``."""
    return _grammar._parse_typed(4, input, TypeRefContext, recovery=recovery)
