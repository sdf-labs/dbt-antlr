# Generated from Labels.g4 by dbt-antlr 0.15
"""Typed parse trees and entry functions for the ``Labels`` grammar.

Each entry function parses an input from one rule and returns a
``dbt_antlr.ParseContext``. Enter the context in a ``with`` statement to get
the typed root rule node. The tree is valid only in the ``with`` block.

``lex`` lexes an input and returns a ``dbt_antlr.LexContext``, which gives a
``dbt_antlr.TokenList`` in the same way.
"""

from __future__ import annotations

from typing import overload as _overload

from dbt_antlr import GrammarBundle as _GrammarBundle
from dbt_antlr import Input as _Input
from dbt_antlr import LexContext as _LexContext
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
ID = 9
INT = 10
WS = 11

RULE_s = 0
RULE_e = 1
RULE_blk = 2


class SContext(_Tree):
    """Rule context for ``s``."""

    __slots__ = ()

    def e(self) -> EContext | None:
        return self._rule_child(1, EContext)

    def blk(self) -> BlkContext | None:
        return self._rule_child(2, BlkContext)


class EContext(_Tree):
    """Rule context for ``e``."""

    __slots__ = ()


class AddContext(EContext):
    """Alternative context ``# add`` of ``e``."""

    __slots__ = ()

    @_overload
    def e(self) -> tuple[EContext, ...]: ...

    @_overload
    def e(self, i: int) -> EContext | None: ...

    def e(
        self, i: int | None = None
    ) -> tuple[EContext, ...] | EContext | None:
        if i is None:
            return self._rule_children(1, EContext)
        return self._rule_child(1, EContext, i)


class ParensContext(EContext):
    """Alternative context ``# parens`` of ``e``."""

    __slots__ = ()

    def e(self) -> EContext | None:
        return self._rule_child(1, EContext)


class MultContext(EContext):
    """Alternative context ``# mult`` of ``e``."""

    __slots__ = ()

    @_overload
    def e(self) -> tuple[EContext, ...]: ...

    @_overload
    def e(self, i: int) -> EContext | None: ...

    def e(
        self, i: int | None = None
    ) -> tuple[EContext, ...] | EContext | None:
        if i is None:
            return self._rule_children(1, EContext)
        return self._rule_child(1, EContext, i)


class DecContext(EContext):
    """Alternative context ``# dec`` of ``e``."""

    __slots__ = ()

    def e(self) -> EContext | None:
        return self._rule_child(1, EContext)


class AnIDContext(EContext):
    """Alternative context ``# anID`` of ``e``."""

    __slots__ = ()

    def ID(self) -> _Token | None:
        return self.token_by_type(9)


class AnIntContext(EContext):
    """Alternative context ``# anInt`` of ``e``."""

    __slots__ = ()

    def INT(self) -> _Token | None:
        return self.token_by_type(10)


class IncContext(EContext):
    """Alternative context ``# inc`` of ``e``."""

    __slots__ = ()

    def e(self) -> EContext | None:
        return self._rule_child(1, EContext)


class BlkContext(_Tree):
    """Rule context for ``blk``."""

    __slots__ = ()

    def s(self) -> SContext | None:
        return self._rule_child(0, SContext)


_grammar = _GrammarBundle.load(_native).grammar(
    "labels",
    rule_names=(
        "s",
        "e",
        "blk",
    ),
    alt_labels=(
        (),
        (
            "add",
            "parens",
            "mult",
            "dec",
            "anID",
            "anInt",
            "inc",
        ),
        (),
    ),
    rule_types=(
        (SContext, ()),
        (
            EContext,
            (
                AddContext,
                ParensContext,
                MultContext,
                DecContext,
                AnIDContext,
                AnIntContext,
                IncContext,
            ),
        ),
        (BlkContext, ()),
    ),
)


def s(input: _Input, *, recovery: bool = False) -> _ParseContext[SContext]:
    """Parses ``input`` from the rule ``s``."""
    return _grammar._parse_typed(0, input, SContext, recovery=recovery)


def e(input: _Input, *, recovery: bool = False) -> _ParseContext[EContext]:
    """Parses ``input`` from the rule ``e``."""
    return _grammar._parse_typed(1, input, EContext, recovery=recovery)


def blk(input: _Input, *, recovery: bool = False) -> _ParseContext[BlkContext]:
    """Parses ``input`` from the rule ``blk``."""
    return _grammar._parse_typed(2, input, BlkContext, recovery=recovery)


def lex(input: _Input, *, mode: int = 0, recovery: bool = False) -> _LexContext:
    """Lexes ``input`` from the lexer mode ``mode`` (0 is the default mode)."""
    return _grammar.lex(input, mode=mode, recovery=recovery)
