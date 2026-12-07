# Generated from CSV.g4 by dbt-antlr 0.15
"""Typed parse trees and entry functions for the ``CSV`` grammar.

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
WS = 4
TEXT = 5
STRING = 6

RULE_csvFile = 0
RULE_hdr = 1
RULE_row = 2
RULE_field = 3


class CsvFileContext(_Tree):
    """Rule context for ``csvFile``."""

    __slots__ = ()

    def hdr(self) -> HdrContext | None:
        return self._rule_child(1, HdrContext)

    @_overload
    def row(self) -> tuple[RowContext, ...]: ...

    @_overload
    def row(self, i: int) -> RowContext | None: ...

    def row(
        self, i: int | None = None
    ) -> tuple[RowContext, ...] | RowContext | None:
        if i is None:
            return self._rule_children(2, RowContext)
        return self._rule_child(2, RowContext, i)


class HdrContext(_Tree):
    """Rule context for ``hdr``."""

    __slots__ = ()

    def row(self) -> RowContext | None:
        return self._rule_child(2, RowContext)


class RowContext(_Tree):
    """Rule context for ``row``."""

    __slots__ = ()

    @_overload
    def field(self) -> tuple[FieldContext, ...]: ...

    @_overload
    def field(self, i: int) -> FieldContext | None: ...

    def field(
        self, i: int | None = None
    ) -> tuple[FieldContext, ...] | FieldContext | None:
        if i is None:
            return self._rule_children(3, FieldContext)
        return self._rule_child(3, FieldContext, i)


class FieldContext(_Tree):
    """Rule context for ``field``."""

    __slots__ = ()

    def TEXT(self) -> _Token | None:
        return self.token_by_type(5)

    def STRING(self) -> _Token | None:
        return self.token_by_type(6)


_grammar = _GrammarBundle.load(_native).grammar(
    "csv",
    rule_names=(
        "csvFile",
        "hdr",
        "row",
        "field",
    ),
    alt_labels=(
        (),
        (),
        (),
        (),
    ),
    rule_types=(
        (CsvFileContext, ()),
        (HdrContext, ()),
        (RowContext, ()),
        (FieldContext, ()),
    ),
)


def csvFile(input: _Input, *, recovery: bool = False) -> _ParseContext[CsvFileContext]:
    """Parses ``input`` from the rule ``csvFile``."""
    return _grammar._parse_typed(0, input, CsvFileContext, recovery=recovery)


def hdr(input: _Input, *, recovery: bool = False) -> _ParseContext[HdrContext]:
    """Parses ``input`` from the rule ``hdr``."""
    return _grammar._parse_typed(1, input, HdrContext, recovery=recovery)


def row(input: _Input, *, recovery: bool = False) -> _ParseContext[RowContext]:
    """Parses ``input`` from the rule ``row``."""
    return _grammar._parse_typed(2, input, RowContext, recovery=recovery)


def field(input: _Input, *, recovery: bool = False) -> _ParseContext[FieldContext]:
    """Parses ``input`` from the rule ``field``."""
    return _grammar._parse_typed(3, input, FieldContext, recovery=recovery)


def lex(input: _Input, *, mode: int = 0, recovery: bool = False) -> _LexContext:
    """Lexes ``input`` from the lexer mode ``mode`` (0 is the default mode)."""
    return _grammar.lex(input, mode=mode, recovery=recovery)
