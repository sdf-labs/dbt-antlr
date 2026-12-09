# Generated from LabelKinds.g4 by dbt-antlr 0.15
"""Typed parse trees and entry functions for the ``LabelKinds`` grammar.

Each entry function parses an input from one rule and returns a
``dbt_antlr.ParseContext``. Enter the context in a ``with`` statement to get
the typed root rule node. The tree is valid only in the ``with`` block.
"""

from __future__ import annotations

from builtins import property as _property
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
T__13 = 14
T__14 = 15
ID = 16
INT = 17
WS = 18

RULE_file = 0
RULE_item = 1
RULE_expr = 2
RULE_atom = 3
RULE_typeRef = 4
RULE_call = 5
RULE_property = 6
RULE_wildcards = 7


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

    @_property
    def items(self) -> tuple[ItemContext, ...]:
        """The label ``items``."""
        return self._label_rule_list(0, ItemContext)

    @_property
    def end(self) -> _Token | None:
        """The label ``end``."""
        return self._label_token(1)


class ItemContext(_Tree):
    """Rule context for ``item``."""

    __slots__ = ()


class AssignContext(ItemContext):
    """Alternative context ``# assign`` of ``item``."""

    __slots__ = ()

    def ID(self) -> _Token | None:
        return self.token_by_type(16)

    def expr(self) -> ExprContext | None:
        return self._rule_child(2, ExprContext)

    @_property
    def key(self) -> _Token | None:
        """The label ``key``."""
        return self._label_token(0)

    @_property
    def value(self) -> ExprContext | None:
        """The label ``value``."""
        return self._label_rule(1, ExprContext)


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
            return self._tokens(16)
        return self.token_by_type(16, i)

    def typeRef(self) -> TypeRefContext | None:
        return self._rule_child(4, TypeRefContext)

    @_property
    def names(self) -> tuple[_Token, ...]:
        """The label ``names``."""
        return self._label_token_list(0)

    @_property
    def type(self) -> TypeRefContext | None:
        """The label ``type``."""
        return self._label_rule(1, TypeRefContext)


class SignedContext(ItemContext):
    """Alternative context ``# signed`` of ``item``."""

    __slots__ = ()

    def atom(self) -> AtomContext | None:
        return self._rule_child(3, AtomContext)

    @_property
    def sign(self) -> _Token | None:
        """The label ``sign``."""
        return self._label_token(0)

    @_property
    def signs(self) -> tuple[_Token, ...]:
        """The label ``signs``."""
        return self._label_token_list(1)

    @_property
    def start(self) -> AtomContext | None:
        """The label ``start``."""
        return self._label_rule(2, AtomContext)


class NegatedContext(ItemContext):
    """Alternative context ``# negated`` of ``item``."""

    __slots__ = ()

    @_property
    def not_(self) -> _Token | None:
        """The label ``not``."""
        return self._label_token(0)

    @_property
    def rest(self) -> tuple[_Token, ...]:
        """The label ``rest``."""
        return self._label_token_list(1)


class InvokeContext(ItemContext):
    """Alternative context ``# invoke`` of ``item``."""

    __slots__ = ()

    def call(self) -> CallContext | None:
        return self._rule_child(5, CallContext)

    @_property
    def callee(self) -> CallContext | None:
        """The label ``callee``."""
        return self._label_rule(0, CallContext)


class OptionalContext(ItemContext):
    """Alternative context ``# optional`` of ``item``."""

    __slots__ = ()

    def ID(self) -> _Token | None:
        return self.token_by_type(16)

    def INT(self) -> _Token | None:
        return self.token_by_type(17)

    @_property
    def first(self) -> _Token | None:
        """The label ``first``."""
        return self._label_token(0)

    @_property
    def second(self) -> _Token | None:
        """The label ``second``."""
        return self._label_token(1)


class MarkedContext(ItemContext):
    """Alternative context ``# marked`` of ``item``."""

    __slots__ = ()

    @_property
    def marks(self) -> tuple[_Token, ...]:
        """The label ``marks``."""
        return self._label_token_list(0)


class WildcardContext(ItemContext):
    """Alternative context ``# wildcard`` of ``item``."""

    __slots__ = ()

    def wildcards(self) -> WildcardsContext | None:
        return self._rule_child(7, WildcardsContext)

    @_property
    def wild(self) -> WildcardsContext | None:
        """The label ``wild``."""
        return self._label_rule(0, WildcardsContext)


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

    @_property
    def left(self) -> ExprContext | None:
        """The label ``left``."""
        return self._label_rule(0, ExprContext)

    @_property
    def operands(self) -> tuple[ExprContext, ...]:
        """The label ``operands``."""
        return self._label_rule_list(1, ExprContext)

    @_property
    def value(self) -> AtomContext | None:
        """The label ``value``."""
        return self._label_rule(2, AtomContext)

    @_property
    def op(self) -> _Token | None:
        """The label ``op``."""
        return self._label_token(3)

    @_property
    def right(self) -> ExprContext | None:
        """The label ``right``."""
        return self._label_rule(4, ExprContext)


class AtomContext(_Tree):
    """Rule context for ``atom``."""

    __slots__ = ()

    def INT(self) -> _Token | None:
        return self.token_by_type(17)

    def ID(self) -> _Token | None:
        return self.token_by_type(16)

    def expr(self) -> ExprContext | None:
        return self._rule_child(2, ExprContext)

    @_property
    def inner(self) -> ExprContext | None:
        """The label ``inner``."""
        return self._label_rule(0, ExprContext)


class TypeRefContext(_Tree):
    """Rule context for ``typeRef``."""

    __slots__ = ()

    def ID(self) -> _Token | None:
        return self.token_by_type(16)


class CallContext(_Tree):
    """Rule context for ``call``."""

    __slots__ = ()

    def ID(self) -> _Token | None:
        return self.token_by_type(16)

    def property(self) -> PropertyContext | None:
        return self._rule_child(6, PropertyContext)

    @_property
    def name(self) -> _Token | None:
        """The label ``name``."""
        return self._label_token(0)


class PropertyContext(_Tree):
    """Rule context for ``property``."""

    __slots__ = ()


class WildcardsContext(_Tree):
    """Rule context for ``wildcards``."""

    __slots__ = ()

    @_property
    def head(self) -> _Token | None:
        """The label ``head``."""
        return self._label_token(0)

    @_property
    def tail(self) -> tuple[_Token, ...]:
        """The label ``tail``."""
        return self._label_token_list(1)


_grammar = _GrammarBundle.load(_native).grammar(
    "labelkinds",
    rule_names=(
        "file",
        "item",
        "expr",
        "atom",
        "typeRef",
        "call",
        "property",
        "wildcards",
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
            "wildcard",
        ),
        (),
        (),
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
                WildcardContext,
            ),
        ),
        (ExprContext, ()),
        (AtomContext, ()),
        (TypeRefContext, ()),
        (CallContext, ()),
        (PropertyContext, ()),
        (WildcardsContext, ()),
    ),
    labels=(
        (
            (
                ("items", "rule_list", "item"),
                ("end", "token", None),
            ),
        ),
        (
            (
                ("key", "token", None),
                ("value", "rule", "expr"),
            ),
            (
                ("names", "token_list", None),
                ("type", "rule", "typeRef"),
            ),
            (
                ("sign", "token", None),
                ("signs", "token_list", None),
                ("start", "rule", "atom"),
            ),
            (
                ("not", "token", None),
                ("rest", "token_list", None),
            ),
            (
                ("callee", "rule", "call"),
            ),
            (
                ("first", "token", None),
                ("second", "token", None),
            ),
            (
                ("marks", "token_list", None),
            ),
            (
                ("wild", "rule", "wildcards"),
            ),
            (),
        ),
        (
            (
                ("left", "rule", "expr"),
                ("operands", "rule_list", "expr"),
                ("value", "rule", "atom"),
                ("op", "token", None),
                ("right", "rule", "expr"),
            ),
        ),
        (
            (
                ("inner", "rule", "expr"),
            ),
        ),
        ((),),
        (
            (
                ("name", "token", None),
            ),
        ),
        ((),),
        (
            (
                ("head", "token", None),
                ("tail", "token_list", None),
            ),
        ),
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


def property(input: _Input, *, recovery: bool = False) -> _ParseContext[PropertyContext]:
    """Parses ``input`` from the rule ``property``."""
    return _grammar._parse_typed(6, input, PropertyContext, recovery=recovery)


def wildcards(input: _Input, *, recovery: bool = False) -> _ParseContext[WildcardsContext]:
    """Parses ``input`` from the rule ``wildcards``."""
    return _grammar._parse_typed(7, input, WildcardsContext, recovery=recovery)
