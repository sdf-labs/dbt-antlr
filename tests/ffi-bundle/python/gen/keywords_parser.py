# Generated from KeywordsParser.g4 by dbt-antlr 0.15
"""Typed parse trees and entry functions for the ``KeywordsParser`` grammar.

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
CLASS = 1
LAMBDA = 2
BOOM = 3
ID = 4
WS = 5
COMMENT = 6
DIRECTIVE = 7
CRASH = 8
OPEN = 9
CLOSE = 10
ESCAPE = 11
TEXT = 12
END = 13

RULE_from = 0
RULE_statement = 1
RULE_class = 2
RULE_lambda = 3
RULE_nested = 4
RULE_boom = 5


class FromContext(_Tree):
    """Rule context for ``from``."""

    __slots__ = ()

    def EOF(self) -> _Token | None:
        return self.token_by_type(-1)

    @_overload
    def statement(self) -> tuple[StatementContext, ...]: ...

    @_overload
    def statement(self, i: int) -> StatementContext | None: ...

    def statement(
        self, i: int | None = None
    ) -> tuple[StatementContext, ...] | StatementContext | None:
        if i is None:
            return self._rule_children(1, StatementContext)
        return self._rule_child(1, StatementContext, i)


class StatementContext(_Tree):
    """Rule context for ``statement``."""

    __slots__ = ()

    def class_(self) -> ClassContext | None:
        return self._rule_child(2, ClassContext)

    def lambda_(self) -> LambdaContext | None:
        return self._rule_child(3, LambdaContext)

    def boom(self) -> BoomContext | None:
        return self._rule_child(5, BoomContext)


class ClassContext(_Tree):
    """Rule context for ``class``."""

    __slots__ = ()

    def CLASS(self) -> _Token | None:
        return self.token_by_type(1)

    @_overload
    def ID(self) -> tuple[_Token, ...]: ...

    @_overload
    def ID(self, i: int) -> _Token | None: ...

    def ID(
        self, i: int | None = None
    ) -> tuple[_Token, ...] | _Token | None:
        if i is None:
            return self._tokens(4)
        return self.token_by_type(4, i)


class LambdaContext(_Tree):
    """Rule context for ``lambda``."""

    __slots__ = ()

    def LAMBDA(self) -> _Token | None:
        return self.token_by_type(2)

    def nested(self) -> NestedContext | None:
        return self._rule_child(4, NestedContext)


class NestedContext(_Tree):
    """Rule context for ``nested``."""

    __slots__ = ()

    def ID(self) -> _Token | None:
        return self.token_by_type(4)


class BoomContext(_Tree):
    """Rule context for ``boom``."""

    __slots__ = ()

    def BOOM(self) -> _Token | None:
        return self.token_by_type(3)


_grammar = _GrammarBundle.load(_native).grammar(
    "keywords",
    rule_names=(
        "from",
        "statement",
        "class",
        "lambda",
        "nested",
        "boom",
    ),
    alt_labels=(
        (),
        (),
        (),
        (),
        (),
        (),
    ),
    rule_types=(
        (FromContext, ()),
        (StatementContext, ()),
        (ClassContext, ()),
        (LambdaContext, ()),
        (NestedContext, ()),
        (BoomContext, ()),
    ),
)


def from_(input: _Input, *, recovery: bool = False) -> _ParseContext[FromContext]:
    """Parses ``input`` from the rule ``from``."""
    return _grammar._parse_typed(0, input, FromContext, recovery=recovery)


def statement(input: _Input, *, recovery: bool = False) -> _ParseContext[StatementContext]:
    """Parses ``input`` from the rule ``statement``."""
    return _grammar._parse_typed(1, input, StatementContext, recovery=recovery)


def class_(input: _Input, *, recovery: bool = False) -> _ParseContext[ClassContext]:
    """Parses ``input`` from the rule ``class``."""
    return _grammar._parse_typed(2, input, ClassContext, recovery=recovery)


def lambda_(input: _Input, *, recovery: bool = False) -> _ParseContext[LambdaContext]:
    """Parses ``input`` from the rule ``lambda``."""
    return _grammar._parse_typed(3, input, LambdaContext, recovery=recovery)


def boom(input: _Input, *, recovery: bool = False) -> _ParseContext[BoomContext]:
    """Parses ``input`` from the rule ``boom``."""
    return _grammar._parse_typed(5, input, BoomContext, recovery=recovery)


def lex(input: _Input, *, mode: int = 0, recovery: bool = False) -> _LexContext:
    """Lexes ``input`` from the lexer mode ``mode`` (0 is the default mode)."""
    return _grammar.lex(input, mode=mode, recovery=recovery)
