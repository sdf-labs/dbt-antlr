# Generated from KeywordsLexer.g4 by dbt-antlr 0.17
"""Token types, channels, modes, and token lists of the ``KeywordsLexer`` lexer.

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

DEFAULT_TOKEN_CHANNEL = 0
HIDDEN = 1
DIRECTIVES = 2

DEFAULT_MODE = 0
QUOTED = 1

_grammar = _GrammarBundle.load(_native).grammar(
    "keywords",
    symbolic_names=(
        None,
        "CLASS",
        "LAMBDA",
        "BOOM",
        "ID",
        "WS",
        "COMMENT",
        "DIRECTIVE",
        "CRASH",
        "OPEN",
        "CLOSE",
        "ESCAPE",
        "TEXT",
        "END",
    ),
)


def lex(input: _Input, *, mode: int = DEFAULT_MODE, recovery: bool = False) -> _LexContext:
    """Lexes ``input``, starting in the lexer mode ``mode``."""
    return _grammar.lex(input, mode=mode, recovery=recovery)
