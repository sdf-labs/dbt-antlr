"""Lifetimes: trees and tokens that outlive their `with` block, and threads."""

from __future__ import annotations

import gc
import threading
import traceback
import weakref
from concurrent.futures import ThreadPoolExecutor

import pytest


def test_leaked_references_raise_reference_error(csv_parser) -> None:
    with csv_parser.csvFile("a,b\nc\n") as tree:
        row = tree[0][0]
        comma = row[1]
        token = comma.symbol
        children = iter(row)
        next(children)
        by_rule = row.children_by_rule(csv_parser.RULE_field)
        next(by_rule)
        by_type = row.tokens_by_type(csv_parser.T__0)
    for access in (
        lambda: tree.children,
        lambda: tree.hdr(),
        lambda: tree.row(),
        lambda: len(row),
        lambda: row[0],
        lambda: row.field(),
        lambda: comma.parent,
        lambda: comma.kind,
        lambda: tree.get_text(),
        lambda: tree.source_text,
        lambda: tree.to_string_tree(),
        lambda: tree.syntax_errors,
        lambda: row.tokens_by_type(csv_parser.T__0),
        lambda: row.children_by_rule(csv_parser.RULE_field),
        lambda: token.text,
        lambda: token.line,
        lambda: token.type,
        lambda: next(children),
        lambda: next(by_rule),
        lambda: next(by_type),
    ):
        with pytest.raises(ReferenceError, match="closed"):
            access()
    assert repr(tree) == "<CsvFileContext (closed)>"
    assert repr(comma) == "<TerminalNode (closed)>"
    assert repr(token) == "<Token (closed)>"
    # Identity does not read the arena, so it keeps working.
    assert comma == comma
    assert hash(comma) == hash(comma)
    assert {tree, row, comma}


def test_tracebacks_format_closed_trees(csv_parser) -> None:
    def fail() -> None:
        with csv_parser.csvFile("a\nb\n") as tree:
            leaf = tree[0][0][0][0]
            raise RuntimeError(f"failed at {leaf!r}")

    with pytest.raises(RuntimeError) as error:
        fail()
    assert str(error.value) == "failed at <TerminalNode 'a'>"
    formatted = "".join(
        traceback.TracebackException.from_exception(error.value, capture_locals=True).format()
    )
    assert "<CsvFileContext (closed)>" in formatted
    assert "<TerminalNode (closed)>" in formatted


def _on_thread(function):
    """Calls ``function`` on a new thread and returns its result."""
    with ThreadPoolExecutor(max_workers=1) as pool:
        return pool.submit(function).result()


def test_trees_can_be_read_from_other_threads(labels_parser) -> None:
    with labels_parser.s("{ ( a + 1 }", recovery=True) as tree:

        def describe():
            missing = tree[1][0][0][-1]
            stop = tree.stop_token
            return (
                repr(tree),
                tree.to_string_tree(),
                tree.get_text(),
                missing.symbol.text,
                (missing.symbol.line, missing.symbol.column),
                (stop.text, stop.line, stop.column),
            )

        expected = describe()
        assert expected[3:] == ("<missing ')'>", (1, 10), ("}", 1, 10))
        # The out parameters of native calls are not shared between threads.
        with ThreadPoolExecutor(max_workers=4) as pool:
            batches = list(pool.map(lambda _: [describe() for _ in range(50)], range(8)))
        assert all(result == expected for batch in batches for result in batch)


def test_contexts_can_exit_on_another_thread(csv_parser) -> None:
    context = csv_parser.csvFile("a\nb\n")
    tree = context.__enter__()
    session = context._session
    native = weakref.ref(session._ptr)
    _on_thread(lambda: context.__exit__(None, None, None))
    assert context._session is None
    with pytest.raises(ReferenceError, match="closed"):
        tree.children
    assert repr(tree) == "<CsvFileContext (closed)>"
    # A read can be in progress on the thread that started the block, so
    # the session stays until no view of the session is left.
    assert native() is not None
    del tree, session
    gc.collect()
    assert native() is None


def test_reads_on_other_threads_defer_the_free(csv_parser) -> None:
    context = csv_parser.csvFile("a\nb\n")
    with context as tree:
        session = context._session
        native = weakref.ref(session._ptr)
        assert _on_thread(tree.get_text) == "a\nb\n"
    with pytest.raises(ReferenceError, match="closed"):
        tree.get_text()
    assert native() is not None
    del tree, session
    gc.collect()
    assert native() is None


def test_exit_frees_the_session_at_once(csv_parser) -> None:
    context = csv_parser.csvFile("a\nb\n")
    with context as tree:
        session = context._session
        native = weakref.ref(session._ptr)
        assert tree.get_text() == "a\nb\n"
    assert native() is None
    assert session._ptr is None and session._data is None


_DEEP_CSV = "".join(f"a{index},b{index}\n" for index in range(2000))


def _read_until_closed(tree, reading: threading.Event) -> None:
    """Reads ``tree`` until it raises ``ReferenceError``. Sets ``reading``
    after the first read."""
    try:
        while True:
            tree.to_string_tree()
            tree.stop_token.line
            reading.set()
    except ReferenceError:
        pass
    finally:
        reading.set()


@pytest.mark.parametrize("exit_on_other_thread", [False, True])
def test_exit_during_reads_on_other_threads(csv_parser, exit_on_other_thread: bool) -> None:
    errors: list[BaseException] = []

    def read(tree, reading: threading.Event) -> None:
        try:
            _read_until_closed(tree, reading)
        except BaseException as error:
            errors.append(error)

    for _ in range(10):
        context = csv_parser.csvFile(_DEEP_CSV)
        tree = context.__enter__()
        events = [threading.Event() for _ in range(2)]
        readers = [threading.Thread(target=read, args=(tree, event)) for event in events]
        try:
            for reader in readers:
                reader.start()
            for event in events:
                assert event.wait(timeout=30)
            if exit_on_other_thread:
                _on_thread(lambda: context.__exit__(None, None, None))
        finally:
            context.__exit__(None, None, None)
            for reader in readers:
                reader.join(timeout=30)
        assert not any(reader.is_alive() for reader in readers)
    assert errors == []


def test_exit_on_other_threads_during_reads_on_the_creating_thread(csv_parser) -> None:
    for _ in range(10):
        context = csv_parser.csvFile(_DEEP_CSV)
        tree = context.__enter__()
        reading = threading.Event()

        def exit_after_the_first_read() -> None:
            reading.wait(timeout=30)
            context.__exit__(None, None, None)

        closer = threading.Thread(target=exit_after_the_first_read)
        closer.start()
        try:
            _read_until_closed(tree, reading)
        finally:
            closer.join(timeout=30)
            context.__exit__(None, None, None)
        assert not closer.is_alive()


class _OpenSessionLib:
    """A proxy of the native ``lib`` of ``session`` that fails each native
    call after ``session`` is closed."""

    def __init__(self, session) -> None:
        self._session = session
        self._lib = session._lib

    def __getattr__(self, name: str):
        function = getattr(self._lib, name)

        def call(*args):
            assert not self._session._closed, f"{name} reads a closed session"
            return function(*args)

        return call


def test_unstarted_iterators_raise_reference_error(csv_parser) -> None:
    with csv_parser.csvFile("a,b\nc\n") as tree:
        tree._session._lib = _OpenSessionLib(tree._session)
        row = tree[0][0]
        iterators = (
            iter(row),
            row.children_by_rule(csv_parser.RULE_field),
            row.tokens_by_type(csv_parser.T__0),
        )
    for iterator in iterators:
        with pytest.raises(ReferenceError, match="closed"):
            next(iterator)


def test_index_conversions_that_exit_raise_reference_error(csv_parser) -> None:
    context = csv_parser.csvFile("a,b\nc\n")

    class ExitingIndex:
        def __index__(self) -> int:
            context.__exit__(None, None, None)
            return 0

    for access in (
        lambda row: row[ExitingIndex()],
        lambda row: row.child_by_rule(csv_parser.RULE_field, ExitingIndex()),
        lambda row: row.token_by_type(csv_parser.T__0, ExitingIndex()),
        lambda row: row.field(ExitingIndex()),
    ):
        row = context.__enter__()[0][0]
        with pytest.raises(ReferenceError, match="closed"):
            access(row)


def test_reentrant_context_raises_runtime_error(csv_parser) -> None:
    context = csv_parser.csvFile("a\nb\n")
    with context as first:
        with pytest.raises(RuntimeError, match="already active"):
            with context:
                pass
        assert first.rule_name == "csvFile"
    # After exiting, the same ParseContext can run a fresh parse.
    with context as second:
        assert second.rule_name == "csvFile"
        assert second != first


def test_unexited_session_is_collected_without_crash(csv_parser) -> None:
    context = csv_parser.csvFile("a,b\nc,d\n")
    tree = context.__enter__()
    assert tree.get_text() == "a,b\nc,d\n"
    del tree, context
    gc.collect()
