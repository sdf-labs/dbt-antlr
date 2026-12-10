# Generated from LabelKinds.g4 by dbt-antlr 0.17
"""Token types, channels, modes, and token lists of the ``LabelKindsLexer`` lexer.

``lex`` lexes an input and returns a ``dbt_antlr.LexContext``. Enter the
context in a ``with`` statement to get the ``dbt_antlr.TokenList``. The token
list is valid only in the ``with`` block.
"""

from __future__ import annotations

from dbt_antlr import GrammarBundle as _GrammarBundle
from dbt_antlr import Input as _Input
from dbt_antlr import LexContext as _LexContext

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

DEFAULT_TOKEN_CHANNEL = 0
HIDDEN = 1

DEFAULT_MODE = 0

_grammar = _GrammarBundle.load(_native).grammar(
    "labelkinds",
    symbolic_names=(
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
        "ID",
        "INT",
        "WS",
    ),
)


def lex(input: _Input, *, mode: int = DEFAULT_MODE, recovery: bool = False) -> _LexContext:
    """Lexes ``input``, starting in the lexer mode ``mode``."""
    return _grammar.lex(input, mode=mode, recovery=recovery)
