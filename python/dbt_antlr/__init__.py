"""Python bindings of dbt-antlr parse trees and token lists.

A grammar bundle is a native extension module that links the Rust parsers
of one or more grammars. The ``<name>_parser.py`` module that
``dbt-antlr-codegen --python`` generates for a grammar defines typed rule and
labeled-alternative ``Tree`` subclasses, one entry function per parser rule,
and a ``lex`` function that gives the tokens of an input::

    import my_bundle.csv_parser as csv_parser

    with csv_parser.csvFile("a,b\\n") as tree:
        for row in tree.row():
            print([field.source_text for field in row.field()])

    with csv_parser.lex("a,b\\n") as tokens:
        print([token.text for token in tokens])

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
