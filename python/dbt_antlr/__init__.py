"""Python bindings of dbt-antlr parse trees and token lists.

A grammar bundle is a native extension module that links the Rust parsers
of one or more grammars. ``dbt-antlr-codegen --python`` generates two modules
for a grammar. The ``<name>_parser.py`` module defines typed rule and
labeled-alternative ``Tree`` subclasses and one entry function per parser
rule. The ``<name>_lexer.py`` module defines the token type, channel, and mode
constants of the lexer and a ``lex`` function that gives the tokens of an
input::

    from my_bundle import csv_lexer, csv_parser

    with csv_parser.csvFile("a,b\\n") as tree:
        for row in tree.row():
            print([field.source_text for field in row.field()])

    with csv_lexer.lex("a,b\\n") as tokens:
        print([token.text for token in tokens])

The API is thread-safe: any thread can read a parse tree or a token list,
and any thread can end its ``with`` block. But we recommend that you read a
tree or a token list only on the thread that runs its ``with`` block. Then
the end of the block frees the arena of the parse at once. Otherwise, the
arena stays in memory until no object of the parse is left.

``dbt_antlr.build`` builds the native extension module with CFFI.
"""

from ._runtime import (
    ErrorNode,
    Grammar,
    GrammarBundle,
    Input,
    LexContext,
    NodeKind,
    ParseContext,
    ParseError,
    ParseSyntaxError,
    SyntaxDiagnostic,
    TerminalNode,
    Token,
    TokenList,
    Tree,
)

for _public in (
    ErrorNode,
    Grammar,
    GrammarBundle,
    LexContext,
    NodeKind,
    ParseContext,
    ParseError,
    ParseSyntaxError,
    SyntaxDiagnostic,
    TerminalNode,
    Token,
    TokenList,
    Tree,
):
    _public.__module__ = __name__
del _public

__all__ = [
    "ErrorNode",
    "Grammar",
    "GrammarBundle",
    "Input",
    "LexContext",
    "NodeKind",
    "ParseContext",
    "ParseError",
    "ParseSyntaxError",
    "SyntaxDiagnostic",
    "TerminalNode",
    "Token",
    "TokenList",
    "Tree",
]
