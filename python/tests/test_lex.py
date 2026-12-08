"""Token lists: the `<name>_lexer` modules, lexer modes, lexer errors, and
lifetimes."""

from __future__ import annotations

from collections.abc import Sequence
from concurrent.futures import ThreadPoolExecutor

import pytest

from dbt_antlr import (
    GrammarBundle,
    LexContext,
    ParseError,
    ParseSyntaxError,
    TokenList,
)

DEFAULT = 0
HIDDEN = 1


def _on_thread(function):
    """Calls ``function`` on a new thread and returns its result."""
    with ThreadPoolExecutor(max_workers=1) as pool:
        return pool.submit(function).result()


def _lexed(module, tokens):
    grammar = module._grammar
    return [(grammar.token_name(token.type), token.text, token.channel) for token in tokens]


def test_lex_gives_the_tokens_of_all_channels_in_order(csv_lexer) -> None:
    context = csv_lexer.lex("a, b\n")
    assert isinstance(context, LexContext)
    with context as tokens:
        assert type(tokens) is TokenList
        assert isinstance(tokens, Sequence)
        assert repr(tokens) == "<TokenList of 6 tokens>"
        assert tokens.syntax_errors == ()
        assert _lexed(csv_lexer, tokens) == [
            ("TEXT", "a", DEFAULT),
            ("','", ",", DEFAULT),
            ("WS", " ", HIDDEN),
            ("TEXT", "b", DEFAULT),
            ("'\\n'", "\n", DEFAULT),
            ("EOF", "<EOF>", DEFAULT),
        ]
        assert [token.token_index for token in tokens] == list(range(6))
        spans = [token.byte_span for token in tokens]
        assert spans == [(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 5)]
        assert tokens[0].type == csv_lexer.TEXT
        assert tokens[-1].type == csv_lexer.EOF
        assert repr(tokens[-1]) == "<Token EOF '<EOF>'>"


def test_token_list_is_a_sequence(labels_lexer) -> None:
    with labels_lexer.lex("1 + a") as tokens:
        assert len(tokens) == 4
        assert tokens[0] == tokens[0]
        assert tokens[0] != tokens[1]
        assert tokens[-1] == tokens[3]
        assert tokens[1:3] == (tokens[1], tokens[2])
        assert tokens[::-2] == (tokens[3], tokens[1])
        assert tokens[5:] == ()
        assert list(reversed(tokens)) == [tokens[3], tokens[2], tokens[1], tokens[0]]
        assert tokens[2] in tokens
        assert tokens.index(tokens[2]) == 2
        assert tokens.count(tokens[2]) == 1
        for index in (4, -5):
            with pytest.raises(IndexError):
                tokens[index]
        with pytest.raises(TypeError):
            tokens["0"]


def test_lex_omits_skipped_tokens(labels_lexer) -> None:
    with labels_lexer.lex("1 +\na") as tokens:
        assert _lexed(labels_lexer, tokens) == [
            ("INT", "1", DEFAULT),
            ("'+'", "+", DEFAULT),
            ("ID", "a", DEFAULT),
            ("EOF", "<EOF>", DEFAULT),
        ]
        assert [token.token_index for token in tokens] == [0, 1, 2, 3]


def test_lex_keeps_hidden_and_custom_channel_tokens(keywords_lexer) -> None:
    with keywords_lexer.lex("class // note\n#pragma x\nid") as tokens:
        assert _lexed(keywords_lexer, tokens) == [
            ("CLASS", "class", DEFAULT),
            ("COMMENT", "// note", HIDDEN),
            ("DIRECTIVE", "#pragma x", keywords_lexer.DIRECTIVES),
            ("ID", "id", DEFAULT),
            ("EOF", "<EOF>", DEFAULT),
        ]
        default_texts = [token.text for token in tokens if token.channel == DEFAULT]
        assert default_texts == ["class", "id", "<EOF>"]


@pytest.mark.parametrize("as_bytes", [False, True])
def test_lex_spans_and_locations_of_multibyte_text(keywords_lexer, as_bytes: bool) -> None:
    text = '"héllo"\nclass "wörld"'
    with keywords_lexer.lex(text.encode() if as_bytes else text) as tokens:
        assert [
            (
                keywords_lexer._grammar.token_name(token.type),
                token.text,
                token.byte_span,
                (token.line, token.column),
            )
            for token in tokens
        ] == [
            ("OPEN", '"', (0, 1), (1, 0)),
            ("TEXT", "héllo", (1, 7), (1, 1)),
            ("CLOSE", '"', (7, 8), (1, 6)),
            ("CLASS", "class", (9, 14), (2, 0)),
            ("OPEN", '"', (15, 16), (2, 6)),
            ("TEXT", "wörld", (16, 22), (2, 7)),
            ("CLOSE", '"', (22, 23), (2, 12)),
            ("EOF", "<EOF>", (23, 23), (2, 13)),
        ]
        assert (tokens[1].start_byte, tokens[1].stop_byte) == (1, 6)


def test_lex_gives_the_runtime_text_of_tokens(keywords_lexer) -> None:
    # `end` has the EOF type, so the token list stops at it.
    with keywords_lexer.lex('"a\\"b" end lambda') as tokens:
        assert _lexed(keywords_lexer, tokens) == [
            ("OPEN", '"', DEFAULT),
            ("TEXT", "a", DEFAULT),
            ("ESCAPE", '"', DEFAULT),
            ("TEXT", "b", DEFAULT),
            ("CLOSE", '"', DEFAULT),
            ("EOF", "<EOF>", DEFAULT),
        ]
        escape, end = tokens[2], tokens[5]
        assert escape.byte_span == (2, 4)
        assert end.byte_span == (7, 10)


def test_lex_of_empty_input_gives_the_eof_token(keywords_lexer) -> None:
    with keywords_lexer.lex("") as tokens:
        (eof,) = tokens
        assert (eof.type, eof.text, eof.token_index) == (keywords_lexer.EOF, "<EOF>", 0)
        assert (eof.start_byte, eof.stop_byte, eof.byte_span) == (0, -1, (0, 0))
        assert (eof.line, eof.column) == (1, 0)


def test_lex_starts_in_the_given_mode(keywords_lexer) -> None:
    with keywords_lexer.lex('a "b c" d') as tokens:
        assert _lexed(keywords_lexer, tokens) == [
            ("ID", "a", DEFAULT),
            ("OPEN", '"', DEFAULT),
            ("TEXT", "b c", DEFAULT),
            ("CLOSE", '"', DEFAULT),
            ("ID", "d", DEFAULT),
            ("EOF", "<EOF>", DEFAULT),
        ]
    with keywords_lexer.lex("class \\n end", mode=keywords_lexer.QUOTED) as tokens:
        assert _lexed(keywords_lexer, tokens) == [
            ("TEXT", "class ", DEFAULT),
            ("ESCAPE", "n", DEFAULT),
            ("TEXT", " end", DEFAULT),
            ("EOF", "<EOF>", DEFAULT),
        ]


@pytest.mark.parametrize("mode", [2, 2**32 - 1, 2**32, -1])
def test_lex_rejects_modes_that_the_lexer_does_not_have(keywords_lexer, mode: int) -> None:
    message = f"the lexer of grammar 'keywords' has no mode {mode}"
    with pytest.raises(ValueError) as error:
        with keywords_lexer.lex("a", mode=mode):
            pytest.fail("the lexer has no such mode")
    assert str(error.value) == message


def test_lex_rejects_modes_that_are_not_integers(keywords_lexer) -> None:
    with pytest.raises(TypeError):
        keywords_lexer.lex("a", mode=1.0)


def test_lexer_errors_raise_without_recovery(keywords_lexer) -> None:
    context = keywords_lexer.lex("class 1 a")
    with pytest.raises(ParseSyntaxError) as error:
        with context:
            pytest.fail("the input has a lexer error")
    assert str(error.value) == "line 1:6 token recognition error at: '1'"
    (diagnostic,) = error.value.errors
    assert diagnostic.origin == "lexer"
    assert (diagnostic.token_type, diagnostic.token_index) == (None, None)
    assert (diagnostic.start_byte, diagnostic.stop_byte) == (6, None)
    assert context._session is None


def test_lexer_errors_with_recovery_skip_the_input(keywords_lexer) -> None:
    with keywords_lexer.lex("class 1 a", recovery=True) as tokens:
        (diagnostic,) = tokens.syntax_errors
        assert diagnostic.message == "token recognition error at: '1'"
        assert _lexed(keywords_lexer, tokens) == [
            ("CLASS", "class", DEFAULT),
            ("ID", "a", DEFAULT),
            ("EOF", "<EOF>", DEFAULT),
        ]
        assert [token.token_index for token in tokens] == [0, 1, 2]


def test_lex_failures_raise_parse_error(keywords_lexer) -> None:
    with pytest.raises(ParseError, match="^the lexer panicked: crash$"):
        with keywords_lexer.lex("class !"):
            pass
    # Parser actions do not run in a lex.
    with keywords_lexer.lex("boom") as tokens:
        assert [token.text for token in tokens] == ["boom", "<EOF>"]


def test_lex_input_errors(keywords_lexer) -> None:
    with pytest.raises(UnicodeDecodeError) as error:
        with keywords_lexer.lex(b"class \xff"):
            pass
    assert error.value.start == 6
    with pytest.raises(TypeError):
        keywords_lexer.lex(42)


def test_lex_does_not_apply_the_arena_allocation_limit(native, csv_lexer) -> None:
    bundle = GrammarBundle.load(native)
    bundle.set_arena_allocation_limit(1024)
    try:
        with csv_lexer.lex("a,b,c\n" * 100) as tokens:
            assert len(tokens) == 601
    finally:
        bundle.set_arena_allocation_limit(0)


def test_lexer_modules_define_token_channel_and_mode_constants(
    csv_lexer, keywords_lexer, keywords_parser
) -> None:
    assert (
        keywords_lexer.DEFAULT_TOKEN_CHANNEL,
        keywords_lexer.HIDDEN,
        keywords_lexer.DIRECTIVES,
    ) == (0, 1, 2)
    assert (keywords_lexer.DEFAULT_MODE, keywords_lexer.QUOTED) == (0, 1)
    assert (csv_lexer.DEFAULT_TOKEN_CHANNEL, csv_lexer.HIDDEN, csv_lexer.DEFAULT_MODE) == (0, 1, 0)
    for name in ("EOF", "CLASS", "ID", "OPEN", "TEXT", "END"):
        assert getattr(keywords_lexer, name) == getattr(keywords_parser, name)


def test_lexer_and_parser_modules_share_the_grammar(
    csv_lexer, csv_parser, keywords_lexer, keywords_parser
) -> None:
    assert csv_lexer._grammar is csv_parser._grammar
    assert keywords_lexer._grammar is keywords_parser._grammar
    assert not hasattr(csv_parser, "lex")


def test_stale_lexer_modules_raise_import_error(native) -> None:
    bundle = GrammarBundle.load(native)
    grammar = bundle.grammar("keywords", symbolic_names=(None, "CLASS", "LAMBDA"))
    assert grammar.symbolic_names[:3] == (None, "CLASS", "LAMBDA")
    for stale in ((None, "LAMBDA"), grammar.symbolic_names + ("EXTRA",)):
        with pytest.raises(ImportError, match="token names"):
            bundle.grammar("keywords", symbolic_names=stale)


def test_grammar_lex(native) -> None:
    grammar = GrammarBundle.load(native).grammar("labels")
    with grammar.lex("a") as tokens:
        assert [token.text for token in tokens] == ["a", "<EOF>"]


def test_leaked_token_lists_raise_reference_error(csv_lexer) -> None:
    with csv_lexer.lex("a,b\n") as tokens:
        first = tokens[0]
        iterator = iter(tokens)
        next(iterator)
        backward = reversed(tokens)
        next(backward)
    for access in (
        lambda: len(tokens),
        lambda: tokens[0],
        lambda: tokens[0:1],
        lambda: iter(tokens),
        lambda: next(iterator),
        lambda: reversed(tokens),
        lambda: next(backward),
        lambda: first in tokens,
        lambda: tokens.syntax_errors,
        lambda: first.text,
        lambda: first.line,
    ):
        with pytest.raises(ReferenceError, match="the token list is closed.*LexContext"):
            access()
    assert repr(tokens) == "<TokenList (closed)>"
    assert repr(first) == "<Token (closed)>"
    assert first == first


def test_token_lists_can_be_read_from_other_threads(keywords_lexer) -> None:
    with keywords_lexer.lex('"a\\"b"\nclass x') as tokens:

        def describe():
            return [(token.text, token.line, token.column) for token in tokens]

        expected = describe()
        assert expected[2] == ('"', 1, 2)
        with ThreadPoolExecutor(max_workers=4) as pool:
            batches = list(pool.map(lambda _: [describe() for _ in range(50)], range(8)))
        assert all(result == expected for batch in batches for result in batch)
        assert _on_thread(lambda: repr(tokens)) == "<TokenList of 8 tokens>"


def test_lex_contexts_can_exit_on_another_thread(csv_lexer) -> None:
    context = csv_lexer.lex("a\n")
    tokens = context.__enter__()
    first = tokens[0]
    _on_thread(lambda: context.__exit__(None, None, None))
    for access in (lambda: len(tokens), lambda: first.text):
        with pytest.raises(ReferenceError, match="the token list is closed"):
            access()
    assert repr(tokens) == "<TokenList (closed)>"


def test_reentrant_lex_context_raises_runtime_error(csv_lexer) -> None:
    context = csv_lexer.lex("a\n")
    with context as first:
        with pytest.raises(RuntimeError, match="already active"):
            with context:
                pass
        first_token = first[0]
    # After exiting, the same LexContext can run a fresh lex.
    with context as second:
        assert second is not first
        assert second[0] != first_token
        assert second[0].text == "a"


def test_unstarted_token_iterators_raise_reference_error(csv_lexer) -> None:
    with csv_lexer.lex("a\n") as tokens:
        iterators = (iter(tokens), reversed(tokens))
    for iterator in iterators:
        with pytest.raises(ReferenceError, match="closed"):
            next(iterator)


def test_index_conversions_that_exit_raise_reference_error(csv_lexer) -> None:
    context = csv_lexer.lex("a,b\n")

    class ExitingIndex:
        def __index__(self) -> int:
            context.__exit__(None, None, None)
            return 1

    for access in (
        lambda tokens: tokens[ExitingIndex()],
        lambda tokens: tokens[ExitingIndex() :],
        lambda tokens: tokens[: ExitingIndex()],
    ):
        tokens = context.__enter__()
        with pytest.raises(ReferenceError, match="closed"):
            access(tokens)


def test_token_lists_come_from_a_lex_context() -> None:
    with pytest.raises(TypeError, match="LexContext"):
        TokenList()
