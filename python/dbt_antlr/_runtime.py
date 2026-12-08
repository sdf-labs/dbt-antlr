"""Parse trees and token lists of dbt-antlr grammars, read in place from Rust
arena memory.

A Rust session owns the memory of each parse tree and each token list.
``ParseContext`` and ``LexContext`` create the session when their ``with``
block starts and close it when the block ends. ``Tree``, ``TokenList``, and
``Token`` objects are views of the session memory: they read node and token
fields directly, without copies. After the ``with`` block, all views of the
session raise ``ReferenceError``.

Any thread can read the views of a session, and any thread can end the
``with`` block. Usually, the end of the block frees the session at once. But
a different thread (not the thread that started the block) can read the
session or end the block. Then a read can still be in progress when the
block ends. In that case, the session stays in memory until no view of the
session is left.
"""

from __future__ import annotations

import enum
from _thread import allocate_lock as _allocate_lock
from _thread import get_ident as _get_ident
from operator import index as _index
from dataclasses import dataclass
from typing import (
    Any,
    Dict,
    Generic,
    Iterator,
    List,
    Optional,
    Sequence,
    SupportsIndex,
    Tuple,
    Type,
    TypeVar,
    Union,
    cast,
    overload,
)

# Values of antlr.h. `GrammarBundle` makes sure that its native module agrees.
_ABI_VERSION = 2
_NODE_TAG_ERROR = 0
_NODE_TAG_TERMINAL = 1
_NODE_TAG_FIRST_RULE = 2
_TOKEN_EOF = -1
_TOKEN_TYPE_BITS = 22
_LEXER_DEFAULT_MODE = 0
_STATUS_OK = 0
_STATUS_INVALID_UTF8 = 4
_STATUS_INVALID_MODE = 6
_ERROR_ORIGIN_LEXER = 0
_LABEL_TOKEN = 0
_LABEL_TOKEN_LIST = 1
_LABEL_RULE = 2
_LABEL_RULE_LIST = 3
_LABEL_NO_RULE = -1

_HEADER_CONSTANTS = {
    "ANTLR_ABI_VERSION": _ABI_VERSION,
    "ANTLR_NODE_TAG_ERROR": _NODE_TAG_ERROR,
    "ANTLR_NODE_TAG_TERMINAL": _NODE_TAG_TERMINAL,
    "ANTLR_NODE_TAG_FIRST_RULE": _NODE_TAG_FIRST_RULE,
    "ANTLR_TOKEN_EOF": _TOKEN_EOF,
    "ANTLR_TOKEN_TYPE_BITS": _TOKEN_TYPE_BITS,
    "ANTLR_LEXER_DEFAULT_MODE": _LEXER_DEFAULT_MODE,
    "ANTLR_STATUS_OK": _STATUS_OK,
    "ANTLR_STATUS_INVALID_UTF8": _STATUS_INVALID_UTF8,
    "ANTLR_STATUS_INVALID_MODE": _STATUS_INVALID_MODE,
    "ANTLR_ERROR_ORIGIN_LEXER": _ERROR_ORIGIN_LEXER,
    "ANTLR_LABEL_TOKEN": _LABEL_TOKEN,
    "ANTLR_LABEL_TOKEN_LIST": _LABEL_TOKEN_LIST,
    "ANTLR_LABEL_RULE": _LABEL_RULE,
    "ANTLR_LABEL_RULE_LIST": _LABEL_RULE_LIST,
    "ANTLR_LABEL_NO_RULE": _LABEL_NO_RULE,
}

# The names of the element label kinds in the generated modules.
_LABEL_KIND_NAMES = {
    _LABEL_TOKEN: "token",
    _LABEL_TOKEN_LIST: "token_list",
    _LABEL_RULE: "rule",
    _LABEL_RULE_LIST: "rule_list",
}

# The largest `uint32_t` mode index of `antlr_lex`.
_MAX_MODE = 0xFFFFFFFF

# Orders `_Session.close` with the first read of a session on a thread that
# did not create the session.
_SHARE_LOCK = _allocate_lock()

# The `type_and_channel` bits of the token type of EOF.
_EOF_TYPE_BITS = _TOKEN_EOF & ((1 << _TOKEN_TYPE_BITS) - 1)

_new = object.__new__

Input = Union[str, bytes, bytearray, memoryview]
RuleTypeEntry = Tuple[Type["Tree"], Sequence[Type["Tree"]]]
_NormalizedRuleTypeEntry = Tuple[Type["Tree"], Tuple[Type["Tree"], ...]]
# An element label: the name, the kind, and the target rule of a rule label.
LabelEntry = Tuple[str, str, Optional[str]]
# The labels of one context type: (label info pointer, kind) pairs.
_LabelTable = Tuple[Tuple[Any, int], ...]

_RuleT = TypeVar("_RuleT", bound="Tree")
_RuleT_co = TypeVar("_RuleT_co", bound="Tree", covariant=True)


class NodeKind(enum.Enum):
    """The kind of a parse tree node."""

    ERROR = "error"
    """A leaf with a token that error recovery skipped or conjured."""
    TERMINAL = "terminal"
    """A leaf with a token that a rule matched."""
    RULE = "rule"
    """A node of a parser rule."""


@dataclass(frozen=True)
class SyntaxDiagnostic:
    """A syntax error of a parse or a lex.

    The diagnostic is a plain Python value: it stays valid after the parse
    tree or the token list is closed.
    """

    line: int
    """The line of the error (1-based)."""
    column: int
    """The column of the error in code points (0-based), or -1."""
    message: str
    """The error message, for example ``missing ')' at '}'``."""
    origin: str
    """``"lexer"`` when the lexer found no token, else ``"parser"``."""
    token_type: Optional[int]
    """The type of the offending token, or ``None`` for lexer errors."""
    token_index: Optional[int]
    """The token stream index of the offending token, or ``None``."""
    start_byte: Optional[int]
    """The UTF-8 byte offset where the offending input starts, or ``None``."""
    stop_byte: Optional[int]
    """The byte offset of the last byte of the offending token, or ``None``."""

    def __str__(self) -> str:
        return f"line {self.line}:{self.column} {self.message}"


class ParseError(Exception):
    """A parse that produced no usable tree, or a lex that produced no usable
    token list.

    ``errors`` holds the syntax errors that the parse or the lex reported
    before it stopped.
    """

    def __init__(self, message: str, errors: Tuple[SyntaxDiagnostic, ...] = ()) -> None:
        super().__init__(message)
        self.errors = errors


class ParseSyntaxError(ParseError):
    """A parse or a lex with syntax errors, when it did not use recovery.

    ``errors`` holds all syntax errors of the parse or the lex.
    """

    def __init__(self, errors: Tuple[SyntaxDiagnostic, ...]) -> None:
        first = errors[0]
        more = f" (and {len(errors) - 1} more)" if len(errors) > 1 else ""
        super().__init__(f"{first}{more}", errors)


def _str(ffi: Any, view: Any) -> Optional[str]:
    """The Python string of an ``AntlrStr`` view, or ``None``."""
    if not view.ptr:
        return None
    raw: bytes = ffi.unpack(view.ptr, view.len)
    return raw.decode("utf-8")


def _strs(ffi: Any, views: Any, count: int) -> Tuple[Optional[str], ...]:
    return tuple(_str(ffi, views[index]) for index in range(count))


class GrammarBundle:
    """The grammars of one native extension module.

    A native module is a CFFI extension module (for example ``_native``) that
    links a Rust bundle crate. The crate names its grammars with
    ``dbt_antlr_runtime::ffi::export_grammars!``.
    """

    __slots__ = ("ffi", "lib", "_grammars")

    _loaded: Dict[int, Tuple[Any, GrammarBundle]] = {}

    def __init__(self, ffi: Any, lib: Any) -> None:
        abi_version_fn = getattr(lib, "antlr_abi_version", None)
        if abi_version_fn is None:
            raise ImportError(
                "the native module does not export antlr_abi_version: rebuild it with "
                "dbt_antlr_runtime::ffi::export_grammars!"
            )
        actual_abi = abi_version_fn()
        if actual_abi != _ABI_VERSION:
            raise ImportError(
                f"ABI version mismatch: the native module has ABI version {actual_abi}, "
                f"dbt_antlr expects {_ABI_VERSION}"
            )
        for name, value in _HEADER_CONSTANTS.items():
            if getattr(lib, name) != value:
                raise ImportError(
                    f"the native module does not match dbt_antlr: {name} is "
                    f"{getattr(lib, name)}, not {value}"
                )
        self.ffi = ffi
        self.lib = lib
        self._grammars: Dict[str, Grammar] = {}

    @classmethod
    def load(cls, native: Any) -> GrammarBundle:
        """Returns the bundle of the native module ``native``.

        All calls with the same module return the same bundle.
        """
        key = id(native)
        loaded = cls._loaded.get(key)
        if loaded is None or loaded[0] is not native:
            loaded = (native, cls(native.ffi, native.lib))
            cls._loaded[key] = loaded
        return loaded[1]

    def grammar(
        self,
        name: str,
        *,
        rule_names: Optional[Sequence[str]] = None,
        alt_labels: Optional[Sequence[Sequence[str]]] = None,
        rule_types: Optional[Sequence[RuleTypeEntry]] = None,
        symbolic_names: Optional[Sequence[Optional[str]]] = None,
        labels: Optional[Sequence[Sequence[Sequence[LabelEntry]]]] = None,
    ) -> Grammar:
        """Returns the grammar that the bundle exports as ``name``.

        When provided, ``rule_names``, ``alt_labels``, ``labels``, or
        ``symbolic_names`` are checked against the native grammar, so that a
        stale native or Python module fails at import time. ``labels`` specifies
        the element labels of each rule: one sequence of labels for each labeled
        alternative, then one for the rule context. When ``symbolic_names`` is
        given, the symbolic names of the native grammar must start with these
        names (a parser can add tokens to its lexer).

        When ``rule_types`` is given, the grammar registers the typed ``Tree``
        subclasses for each rule and labeled alternative.

        """
        grammar = self._grammars.get(name)
        if grammar is None:
            encoded = name.encode("utf-8")
            grammar_id = self.lib.antlr_grammar_lookup(encoded, len(encoded))
            if grammar_id < 0:
                raise ImportError(
                    f"the native module exports no grammar {name!r}: export it "
                    f"with dbt_antlr_runtime::ffi::export_grammars!"
                )
            grammar = Grammar(self, name, grammar_id)
            self._grammars[name] = grammar
        if rule_names is not None and tuple(rule_names) != grammar.rule_names:
            raise ImportError(
                f"the rules of grammar {name!r} in the native module do not match "
                f"the generated Python module: regenerate both from the same grammar"
            )
        if alt_labels is not None:
            expected_alts = tuple(tuple(labels) for labels in alt_labels)
            if expected_alts != grammar.alt_labels:
                raise ImportError(
                    f"the alternative labels of grammar {name!r} in the native module do not "
                    f"match the generated Python module: regenerate both from the same grammar"
                )
        if labels is not None:
            expected_labels = tuple(
                tuple(tuple(tuple(label) for label in table) for table in tables)
                for tables in labels
            )
            if expected_labels != grammar._label_entries:
                raise ImportError(
                    f"the element labels of grammar {name!r} in the native module do not "
                    f"match the generated Python module: regenerate both from the same grammar"
                )
        if symbolic_names is not None:
            expected_names = tuple(symbolic_names)
            if grammar.symbolic_names[: len(expected_names)] != expected_names:
                raise ImportError(
                    f"the token names of grammar {name!r} in the native module do not match "
                    f"the generated Python module: regenerate both from the same grammar"
                )
        if rule_types is not None:
            grammar._set_rule_types(rule_types)
        return grammar

    def set_arena_allocation_limit(self, limit_bytes: int) -> None:
        """Limits the arena memory of each parse that starts after this call.

        The limit applies to all grammars of the bundle. A parse that goes
        above the limit raises ``ParseError``. ``0`` removes the limit. A lex
        does not apply the limit.

        Raises ``RuntimeError`` when the bundle was built without the
        ``arena-allocation-limit`` feature of ``dbt-antlr-runtime``.
        """
        if limit_bytes < 0:
            raise ValueError("the limit cannot be negative")
        if not self.lib.antlr_set_arena_allocation_limit(limit_bytes):
            raise RuntimeError(
                "the bundle was built without the arena-allocation-limit feature "
                "of dbt-antlr-runtime"
            )


class Grammar:
    """A grammar of a ``GrammarBundle``."""

    __slots__ = (
        "bundle",
        "name",
        "grammar_id",
        "rule_names",
        "alt_labels",
        "entry_rules",
        "literal_names",
        "symbolic_names",
        "_rule_indexes",
        "_rule_types",
        "_labels",
        "_label_entries",
    )

    def __init__(self, bundle: GrammarBundle, name: str, grammar_id: int) -> None:
        ffi = bundle.ffi
        info = bundle.lib.antlr_grammar_info(grammar_id)
        rules = [info.rules[index] for index in range(info.rule_count)]
        self.bundle = bundle
        self.name = name
        self.grammar_id = grammar_id
        self.rule_names: Tuple[str, ...] = tuple(_str(ffi, rule.name) or "" for rule in rules)
        self.alt_labels: Tuple[Tuple[str, ...], ...] = tuple(
            tuple(
                _str(ffi, rule.alt_labels[index]) or "" for index in range(rule.alt_label_count)
            )
            for rule in rules
        )
        self.entry_rules: Tuple[bool, ...] = tuple(bool(rule.is_entry) for rule in rules)
        self.literal_names = _strs(ffi, info.literal_names, info.literal_name_count)
        self.symbolic_names = _strs(ffi, info.symbolic_names, info.symbolic_name_count)
        self._rule_indexes = {rule: index for index, rule in enumerate(self.rule_names)}
        self._rule_types: Tuple[_NormalizedRuleTypeEntry, ...] = tuple(
            (Tree, ()) for _ in self.rule_names
        )
        # The label tables of each rule, in `label_tag` order.
        tables = [
            [rule.label_tables[index] for index in range(rule.alt_label_count + 1)]
            for rule in rules
        ]
        self._labels: Tuple[Tuple[_LabelTable, ...], ...] = tuple(
            tuple(
                tuple(
                    (table.labels + index, int(table.labels[index].kind))
                    for index in range(table.label_count)
                )
                for table in rule_tables
            )
            for rule_tables in tables
        )
        self._label_entries: Tuple[Tuple[Tuple[LabelEntry, ...], ...], ...] = tuple(
            tuple(
                tuple(
                    self._label_entry(ffi, table.labels[index])
                    for index in range(table.label_count)
                )
                for table in rule_tables
            )
            for rule_tables in tables
        )

    def __repr__(self) -> str:
        return f"<Grammar {self.name!r}>"

    def _label_entry(self, ffi: Any, label: Any) -> LabelEntry:
        kind = _LABEL_KIND_NAMES.get(label.kind, str(label.kind))
        target: int = label.target_rule
        target_name = self.rule_names[target] if 0 <= target < len(self.rule_names) else None
        return (_str(ffi, label.name) or "", kind, target_name)

    def _label(self, node: Any, index: int, kind: int) -> Any:
        """The ``AntlrLabelInfo`` of the label at ``index`` of the context of
        ``node``. The label must have the kind ``kind``."""
        tag: int = node.node_tag
        if tag >= _NODE_TAG_FIRST_RULE:
            tables = self._labels[tag - _NODE_TAG_FIRST_RULE]
            label_tag: int = node.label_tag
            if label_tag < len(tables):
                table = tables[label_tag]
                if 0 <= index < len(table):
                    label, label_kind = table[index]
                    if label_kind == kind:
                        return label
        raise TypeError(
            f"the node has no {_LABEL_KIND_NAMES[kind]} label at index {index}: "
            f"use a label property of its own context class"
        )

    def _set_rule_types(self, rule_types: Sequence[RuleTypeEntry]) -> None:
        if len(rule_types) != len(self.rule_names):
            raise ImportError(
                f"the rule types of grammar {self.name!r} do not match its rule count"
            )
        normalized: List[_NormalizedRuleTypeEntry] = []
        for index, (rule_cls, alt_classes) in enumerate(rule_types):
            alts = tuple(alt_classes)
            if len(alts) != len(self.alt_labels[index]):
                raise ImportError(
                    f"the alternative types of rule {self.rule_names[index]!r} in grammar "
                    f"{self.name!r} do not match the native module"
                )
            normalized.append((rule_cls, alts))
        self._rule_types = tuple(normalized)

    def rule_index(self, rule_name: str) -> int:
        """The index of the rule ``rule_name``."""
        return self._rule_indexes[rule_name]

    def token_name(self, token_type: int) -> Optional[str]:
        """The symbolic name (``ID``) or the literal name (``'+'``) of a
        token type, or ``None``."""
        if token_type == _TOKEN_EOF:
            return "EOF"
        for names in (self.symbolic_names, self.literal_names):
            if 0 <= token_type < len(names) and names[token_type] is not None:
                return names[token_type]
        return None

    def parse(self, rule_index: int, input: Input, *, recovery: bool = False) -> ParseContext[Tree]:
        """Returns a context that parses ``input`` from the rule
        ``rule_index``. See ``ParseContext``."""
        return ParseContext(self, rule_index, input, recovery=recovery)

    def _parse_typed(
        self,
        rule_index: int,
        input: Input,
        _cls: Type[_RuleT],
        *,
        recovery: bool = False,
    ) -> ParseContext[_RuleT]:
        return ParseContext(self, rule_index, input, recovery=recovery)

    def lex(
        self, input: Input, *, mode: int = _LEXER_DEFAULT_MODE, recovery: bool = False
    ) -> LexContext:
        """Returns a context that lexes ``input`` with the lexer of the
        grammar, from the lexer mode ``mode``. See ``LexContext``."""
        return LexContext(self, input, mode=mode, recovery=recovery)


def _check_input(input: Input) -> None:
    if not isinstance(input, (str, bytes, bytearray, memoryview)):
        raise TypeError(f"the input must be str or bytes, not {type(input).__name__}")


def _encode(input: Input) -> Tuple[bytes, Optional[str]]:
    """The UTF-8 bytes of ``input``, and ``input`` as a string when it is
    ASCII (then string offsets are byte offsets)."""
    if isinstance(input, str):
        return input.encode("utf-8"), input if input.isascii() else None
    data = input if isinstance(input, bytes) else bytes(input)
    return data, data.decode("ascii") if data.isascii() else None


def _no_mode_message(grammar: Grammar, mode: int) -> str:
    return f"the lexer of grammar {grammar.name!r} has no mode {mode}"


def _open_session(
    grammar: Grammar, lex: bool, index: int, input: Input, recovery: bool
) -> _Session:
    """Parses ``input`` from the rule ``index``, or lexes it from the mode
    ``index`` when ``lex`` is true. Raises the errors of the session."""
    data, text = _encode(input)
    session = _Session(grammar, lex, index, data, text)
    if session.status != _STATUS_OK:
        status, message, errors = session.status, session.message, session.syntax_errors
        session.close()
        if status == _STATUS_INVALID_UTF8:
            data.decode("utf-8")
        if status == _STATUS_INVALID_MODE:
            raise ValueError(_no_mode_message(grammar, index))
        raise ParseError(message or f"the {'lex' if lex else 'parse'} failed", errors)
    if session.syntax_errors and not recovery:
        errors = session.syntax_errors
        session.close()
        raise ParseSyntaxError(errors)
    return session


class ParseContext(Generic[_RuleT_co]):
    """A parse, as a context manager.

    ``with context as tree`` parses the input and gives the root ``Tree`` (or
    its generated rule subclass). The tree is valid until the ``with`` block
    ends. Any thread can read the tree, and any thread can end the block.

    Without ``recovery``, a parse with syntax errors raises
    ``ParseSyntaxError``. With ``recovery``, the tree contains the
    recovered parse (with error nodes) and ``tree.syntax_errors`` tells the
    errors. A parse that produces no tree raises ``ParseError``. Bytes that
    are not valid UTF-8 raise ``UnicodeDecodeError``.
    """

    __slots__ = ("_grammar", "_rule_index", "_input", "_recovery", "_session")

    def __init__(
        self, grammar: Grammar, rule_index: int, input: Input, *, recovery: bool = False
    ) -> None:
        _check_input(input)
        rule_index = _index(rule_index)
        if not 0 <= rule_index < len(grammar.rule_names):
            raise ValueError(f"grammar {grammar.name!r} has no rule with index {rule_index}")
        if not grammar.entry_rules[rule_index]:
            raise ValueError(
                f"rule {grammar.rule_names[rule_index]!r} has arguments: a parse cannot "
                f"start at it"
            )
        self._grammar = grammar
        self._rule_index = rule_index
        self._input = input
        self._recovery = recovery
        self._session: Optional[_Session] = None

    def __enter__(self) -> _RuleT_co:
        if self._session is not None:
            raise RuntimeError("the parse context is already active")
        session = _open_session(
            self._grammar, False, self._rule_index, self._input, self._recovery
        )
        self._session = session
        return cast(_RuleT_co, _tree(session, session._root, None))

    def __exit__(self, *exc_info: Any) -> None:
        session = self._session
        if session is not None:
            session.close()
            self._session = None


class LexContext:
    """A lex, as a context manager.

    ``with context as tokens`` lexes the input and gives a ``TokenList``. The
    token list is valid until the ``with`` block ends. Any thread can read the
    token list, and any thread can end the block.

    The lexer starts in the lexer mode with the index ``mode``. The default
    mode has the index 0. The modes that the lexer grammar declares with
    ``mode`` have the indexes 1, 2, and so on, in declaration order. The
    generated ``<name>_lexer.py`` module defines a constant for each mode.

    Without ``recovery``, input that the lexer does not recognize raises
    ``ParseSyntaxError``. With ``recovery``, the lexer skips that input, and
    ``tokens.syntax_errors`` tells the errors. A lex that produces no token
    list (for example, because a lexer action panicked) raises
    ``ParseError``. A mode that the lexer does not have raises
    ``ValueError``. Bytes that are not valid UTF-8 raise
    ``UnicodeDecodeError``.
    """

    __slots__ = ("_grammar", "_mode", "_input", "_recovery", "_session")

    def __init__(
        self,
        grammar: Grammar,
        input: Input,
        *,
        mode: int = _LEXER_DEFAULT_MODE,
        recovery: bool = False,
    ) -> None:
        _check_input(input)
        mode = _index(mode)
        if not 0 <= mode <= _MAX_MODE:
            raise ValueError(_no_mode_message(grammar, mode))
        self._grammar = grammar
        self._mode = mode
        self._input = input
        self._recovery = recovery
        self._session: Optional[_Session] = None

    def __enter__(self) -> TokenList:
        if self._session is not None:
            raise RuntimeError("the lex context is already active")
        session = _open_session(self._grammar, True, self._mode, self._input, self._recovery)
        self._session = session
        tokens = _new(TokenList)
        tokens._session = session
        return tokens

    def __exit__(self, *exc_info: Any) -> None:
        session = self._session
        if session is not None:
            session.close()
            self._session = None


def _diagnostic(ffi: Any, error: Any) -> SyntaxDiagnostic:
    lexer = error.origin == _ERROR_ORIGIN_LEXER
    return SyntaxDiagnostic(
        line=error.line,
        column=error.column,
        message=_str(ffi, error.message) or "",
        origin="lexer" if lexer else "parser",
        token_type=None if lexer else error.token_type,
        token_index=error.token_index if error.token_index >= 0 else None,
        start_byte=error.start if error.start >= 0 else None,
        stop_byte=error.stop if error.stop >= 0 else None,
    )


class _Session:
    """A live Rust session (a parse tree or a token list) and the input that
    it borrows."""

    __slots__ = (
        "grammar",
        "status",
        "message",
        "syntax_errors",
        "token_count",
        "_lexed",
        "_rule_types",
        "_ffi",
        "_lib",
        "_ptr",
        "_closed",
        "_shared",
        "_thread_id",
        "_data",
        "_text",
        "_len",
        "_primary",
        "_root",
        "_tokens",
        "_len_out",
        "_line_out",
        "_column_out",
    )

    def __init__(
        self, grammar: Grammar, lex: bool, index: int, data: bytes, text: Optional[str]
    ) -> None:
        ffi = grammar.bundle.ffi
        lib = grammar.bundle.lib
        self.grammar = grammar
        self._lexed = lex
        self._rule_types = grammar._rule_types
        self._ffi = ffi
        self._lib = lib
        self._closed = False
        self._shared = False
        self._thread_id = _get_ident()
        self._data: Optional[bytes] = data
        self._text = text
        self._len = len(data)
        # `from_buffer` pins `data`. The session borrows the bytes until
        # `antlr_session_free`, so the destructor holds the pinned buffer.
        buffer = ffi.from_buffer("char[]", data)
        start = lib.antlr_lex if lex else lib.antlr_parse
        raw = start(grammar.grammar_id, index, buffer, len(data))
        if not raw:
            raise ParseError(f"the native {'lexer' if lex else 'parser'} failed unexpectedly")
        free = lib.antlr_session_free
        self._ptr: Any = ffi.gc(raw, lambda session, _input=buffer: free(session))
        info = lib.antlr_session_info(raw)
        self.status: int = info.status
        self.message = _str(ffi, info.message)
        self._primary = info.primary_source
        self._root = info.root
        self._tokens = info.tokens
        self.token_count: int = info.token_count
        errors = info.syntax_errors
        self.syntax_errors = tuple(
            _diagnostic(ffi, errors[index]) for index in range(info.syntax_error_count)
        )
        # Out parameters of native calls on the thread that created the
        # session. Other threads use their own: see `_size_out`.
        self._len_out = ffi.new("size_t *")
        self._line_out = ffi.new("uint32_t *")
        self._column_out = ffi.new("int32_t *")

    def close(self) -> None:
        """Closes the session. After this call, all views of the session
        raise ``ReferenceError``.

        ``antlr_session_free`` needs exclusive access to the session. When
        the thread that created the session closes it, and no other thread
        read it, no read can be in progress: this call frees the session and
        unpins the input at once. Otherwise, another thread can be in a read
        of the session. Then the ``ffi.gc`` finalizer frees the session when
        no view of the session is left.
        """
        with _SHARE_LOCK:
            if self._closed:
                return
            self._closed = True
            if self._shared or _get_ident() != self._thread_id:
                return
        ptr = self._ptr
        self._ptr = None
        self._ffi.release(ptr)
        self._data = None
        self._text = None

    def _check(self) -> None:
        if self._closed:
            if self._lexed:
                raise ReferenceError(
                    "the token list is closed: use it only in the `with` block of its LexContext"
                )
            raise ReferenceError(
                "the parse tree is closed: use it only in the `with` block of its ParseContext"
            )
        if not self._shared and _get_ident() != self._thread_id:
            self._share()

    def _share(self) -> None:
        """Records the first read of the session on a thread that did not
        create it, so that ``close`` does not free the session during the
        read."""
        with _SHARE_LOCK:
            if not self._closed:
                self._shared = True
                return
        self._check()

    def _state(self) -> Optional[str]:
        """``"closed"`` when the session cannot be read, else ``None``."""
        try:
            self._check()
        except ReferenceError:
            return "closed"
        return None

    def _end(self, stop: int) -> int:
        """The byte offset after the character whose last byte is ``stop``."""
        end = stop + 1
        if self._text is None:
            data = self._data
            assert data is not None
            length = self._len
            while end < length and (data[end] & 0xC0) == 0x80:
                end += 1
        return end

    def _slice(self, begin: int, end: int) -> str:
        text = self._text
        if text is not None:
            return text[begin:end]
        data = self._data
        assert data is not None
        return data[begin:end].decode("utf-8")

    def _span(self, first: Any, last: Any) -> Optional[Tuple[int, int]]:
        begin: int = first.start
        if begin < 0:
            return None
        return begin, max(self._end(last.stop), begin)

    def _token_text(self, token: Any) -> str:
        # The fast path slices the input for the tokens that `CommonToken`
        # slices it for: tokens of the primary source that are not EOF.
        if token.source == self._primary and (
            token.type_and_channel & _EOF_TYPE_BITS
        ) != _EOF_TYPE_BITS:
            begin: int = token.start
            stop: int = token.stop
            if 0 <= begin <= stop < self._len:
                text = self._text
                if text is not None:
                    return text[begin : stop + 1]
                data = self._data
                assert data is not None
                return data[begin : self._end(stop)].decode("utf-8")
        length = self._size_out()
        text_ptr = self._lib.antlr_token_text_fallback(token, length)
        if not text_ptr:
            raise RuntimeError("the native runtime cannot compute the token text")
        raw: bytes = self._ffi.unpack(text_ptr, length[0])
        return raw.decode("utf-8")

    def _size_out(self) -> Any:
        """A ``size_t`` out parameter for a native call on this thread.

        Native calls release the GIL, so the calls of two threads can run at
        the same time. Thus only the thread that created the session uses
        the out parameters of the session.
        """
        if _get_ident() == self._thread_id:
            return self._len_out
        return self._ffi.new("size_t *")


def _tree(session: _Session, ptr: Any, parent: Any) -> Tree:
    tag: int = ptr.node_tag
    if tag >= _NODE_TAG_FIRST_RULE:
        cls, alt_classes = session._rule_types[tag - _NODE_TAG_FIRST_RULE]
        if alt_classes:
            label_tag: int = ptr.label_tag
            if label_tag < len(alt_classes):
                cls = alt_classes[label_tag]
    elif tag == _NODE_TAG_TERMINAL:
        cls = TerminalNode
    else:
        cls = ErrorNode
    tree = _new(cls)
    tree._session = session
    tree._ptr = ptr
    tree._parent = parent
    return tree


def _token(session: _Session, ptr: Any) -> Token:
    token = _new(Token)
    token._session = session
    token._ptr = ptr
    return token


# A generator body starts at the first `next`, which can come after the
# session is closed. Thus the generators check the session before each read.
def _children(session: _Session, node: Any) -> Iterator[Tree]:
    session._check()
    lib = session._lib
    slots = lib.antlr_rule_children(node)
    for index in range(lib.antlr_rule_child_count(node)):
        session._check()
        yield _tree(session, slots[index], node)


def _children_by_rule(session: _Session, node: Any, tag: int) -> Iterator[Tree]:
    session._check()
    lib = session._lib
    slots = lib.antlr_rule_children(node)
    for index in range(lib.antlr_rule_child_count(node)):
        session._check()
        child = slots[index]
        if child.node_tag == tag:
            yield _tree(session, child, node)


def _tokens_by_type(session: _Session, node: Any, token_type: int) -> Iterator[Token]:
    session._check()
    lib = session._lib
    slots = lib.antlr_rule_children(node)
    for index in range(lib.antlr_rule_child_count(node)):
        session._check()
        child = slots[index]
        if child.node_tag == _NODE_TAG_TERMINAL:
            symbol = lib.antlr_leaf_symbol(child)
            if lib.antlr_token_type(symbol) == token_type:
                yield _token(session, symbol)


def _list_tokens(session: _Session, indexes: range) -> Iterator[Token]:
    tokens = session._tokens
    for index in indexes:
        session._check()
        yield _token(session, tokens[index])


class Tree:
    """A node of a parse tree: a rule node, a terminal leaf, or an error leaf.

    A rule node is a sequence of its children: ``len(tree)``, ``tree[i]``,
    and ``iter(tree)`` work on the children. A leaf has no children.

    Two ``Tree`` objects are equal when they view the same node.
    """

    __slots__ = ("_session", "_ptr", "_parent")

    _session: _Session
    _ptr: Any
    _parent: Any

    def __init__(self) -> None:
        raise TypeError("parse trees come from a ParseContext")

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, Tree):
            return NotImplemented
        return other._session is self._session and other._ptr == self._ptr

    def __hash__(self) -> int:
        return hash(self._ptr)

    def __bool__(self) -> bool:
        return True

    def __repr__(self) -> str:
        session = self._session
        cls = type(self)
        state = session._state()
        if state is not None:
            return f"<{cls.__name__} ({state})>"
        node = self._ptr
        tag: int = node.node_tag
        if tag >= _NODE_TAG_FIRST_RULE:
            if cls is Tree:
                return f"<Tree rule {session.grammar.rule_names[tag - _NODE_TAG_FIRST_RULE]}>"
            return f"<{cls.__name__}>"
        text = session._token_text(session._lib.antlr_leaf_symbol(node))
        return f"<{cls.__name__} {text!r}>"

    @property
    def kind(self) -> NodeKind:
        """The kind of the node."""
        self._session._check()
        tag: int = self._ptr.node_tag
        if tag >= _NODE_TAG_FIRST_RULE:
            return NodeKind.RULE
        return NodeKind.TERMINAL if tag == _NODE_TAG_TERMINAL else NodeKind.ERROR

    @property
    def is_rule(self) -> bool:
        """True for a rule node."""
        self._session._check()
        return bool(self._ptr.node_tag >= _NODE_TAG_FIRST_RULE)

    @property
    def is_terminal(self) -> bool:
        """True for a terminal leaf."""
        self._session._check()
        return bool(self._ptr.node_tag == _NODE_TAG_TERMINAL)

    @property
    def is_error(self) -> bool:
        """True for an error leaf."""
        self._session._check()
        return bool(self._ptr.node_tag == _NODE_TAG_ERROR)

    @property
    def rule_index(self) -> Optional[int]:
        """The rule index of a rule node, or ``None`` for a leaf."""
        self._session._check()
        tag: int = self._ptr.node_tag
        return tag - _NODE_TAG_FIRST_RULE if tag >= _NODE_TAG_FIRST_RULE else None

    @property
    def rule_name(self) -> Optional[str]:
        """The rule name of a rule node, or ``None`` for a leaf."""
        session = self._session
        session._check()
        tag: int = self._ptr.node_tag
        if tag < _NODE_TAG_FIRST_RULE:
            return None
        return session.grammar.rule_names[tag - _NODE_TAG_FIRST_RULE]

    @property
    def alt_label(self) -> Optional[str]:
        """The label (``# label``) of the alternative that a rule node
        matched, or ``None``."""
        session = self._session
        session._check()
        node = self._ptr
        tag: int = node.node_tag
        if tag < _NODE_TAG_FIRST_RULE:
            return None
        labels = session.grammar.alt_labels[tag - _NODE_TAG_FIRST_RULE]
        label_tag: int = node.label_tag
        return labels[label_tag] if label_tag < len(labels) else None

    @property
    def invoking_state(self) -> int:
        """The ATN state that invoked the rule of a rule node, or -1."""
        self._session._check()
        state: int = self._ptr.invoking_state
        return state

    @property
    def parent(self) -> Optional[Tree]:
        """The parent rule node, or ``None`` for the root."""
        session = self._session
        session._check()
        node = self._ptr
        if node.node_tag >= _NODE_TAG_FIRST_RULE:
            parent = session._lib.antlr_rule_parent(node)
        else:
            parent = self._parent
        return _tree(session, parent, None) if parent else None

    def __len__(self) -> int:
        session = self._session
        session._check()
        node = self._ptr
        if node.node_tag < _NODE_TAG_FIRST_RULE:
            return 0
        count: int = session._lib.antlr_rule_child_count(node)
        return count

    @overload
    def __getitem__(self, index: SupportsIndex) -> Tree: ...

    @overload
    def __getitem__(self, index: slice) -> Tuple[Tree, ...]: ...

    def __getitem__(
        self, index: Union[SupportsIndex, slice]
    ) -> Union[Tree, Tuple[Tree, ...]]:
        if isinstance(index, slice):
            return self.children[index]
        # Convert the arguments before the check: `__index__` can run any code.
        pos = _index(index)
        session = self._session
        session._check()
        node = self._ptr
        lib = session._lib
        count: int = lib.antlr_rule_child_count(node) if node.node_tag >= _NODE_TAG_FIRST_RULE else 0
        if pos < 0:
            pos += count
        if not 0 <= pos < count:
            raise IndexError("child index out of range")
        return _tree(session, lib.antlr_rule_child(node, pos), node)

    def __iter__(self) -> Iterator[Tree]:
        session = self._session
        session._check()
        node = self._ptr
        if node.node_tag < _NODE_TAG_FIRST_RULE:
            return iter(())
        return _children(session, node)

    @property
    def children(self) -> Tuple[Tree, ...]:
        """The children of a rule node; empty for a leaf."""
        session = self._session
        session._check()
        node = self._ptr
        if node.node_tag < _NODE_TAG_FIRST_RULE:
            return ()
        lib = session._lib
        slots = lib.antlr_rule_children(node)
        count: int = lib.antlr_rule_child_count(node)
        return tuple([_tree(session, slots[index], node) for index in range(count)])

    def child_by_rule(self, rule_index: int, i: int = 0) -> Optional[Tree]:
        """The ``i``-th child rule node of the rule ``rule_index``, or
        ``None``."""
        tag = _index(rule_index) + _NODE_TAG_FIRST_RULE
        i = _index(i)
        session = self._session
        session._check()
        if i < 0:
            return None
        node = self._ptr
        if node.node_tag < _NODE_TAG_FIRST_RULE:
            return None
        lib = session._lib
        slots = lib.antlr_rule_children(node)
        for index in range(lib.antlr_rule_child_count(node)):
            child = slots[index]
            if child.node_tag == tag:
                if i == 0:
                    return _tree(session, child, node)
                i -= 1
        return None

    def children_by_rule(self, rule_index: int) -> Iterator[Tree]:
        """The child rule nodes of the rule ``rule_index``."""
        tag = _index(rule_index) + _NODE_TAG_FIRST_RULE
        session = self._session
        session._check()
        node = self._ptr
        if node.node_tag < _NODE_TAG_FIRST_RULE:
            return iter(())
        return _children_by_rule(session, node, tag)

    def _rule_child(
        self, rule_index: int, _cls: Type[_RuleT], i: int = 0
    ) -> Optional[_RuleT]:
        return cast(Optional[_RuleT], self.child_by_rule(rule_index, i))

    def _rule_children(self, rule_index: int, _cls: Type[_RuleT]) -> Tuple[_RuleT, ...]:
        tag = _index(rule_index) + _NODE_TAG_FIRST_RULE
        session = self._session
        session._check()
        node = self._ptr
        if node.node_tag < _NODE_TAG_FIRST_RULE:
            return ()
        lib = session._lib
        slots = lib.antlr_rule_children(node)
        count: int = lib.antlr_rule_child_count(node)
        return tuple(
            cast(_RuleT, _tree(session, slots[index], node))
            for index in range(count)
            if slots[index].node_tag == tag
        )

    def _label_token(self, index: int) -> Optional[Token]:
        session = self._session
        session._check()
        node = self._ptr
        label = session.grammar._label(node, index, _LABEL_TOKEN)
        token = session._lib.antlr_label_token(node, label)
        return _token(session, token) if token else None

    def _label_token_list(self, index: int) -> Tuple[Token, ...]:
        session = self._session
        session._check()
        node = self._ptr
        label = session.grammar._label(node, index, _LABEL_TOKEN_LIST)
        lib = session._lib
        count: int = lib.antlr_label_list_len(node, label)
        return tuple(
            [_token(session, lib.antlr_label_list_token(node, label, i)) for i in range(count)]
        )

    def _label_rule(self, index: int, _cls: Type[_RuleT]) -> Optional[_RuleT]:
        session = self._session
        session._check()
        node = self._ptr
        label = session.grammar._label(node, index, _LABEL_RULE)
        target = session._lib.antlr_label_rule(node, label)
        return cast(_RuleT, _tree(session, target, None)) if target else None

    def _label_rule_list(self, index: int, _cls: Type[_RuleT]) -> Tuple[_RuleT, ...]:
        session = self._session
        session._check()
        node = self._ptr
        label = session.grammar._label(node, index, _LABEL_RULE_LIST)
        lib = session._lib
        count: int = lib.antlr_label_list_len(node, label)
        return tuple(
            [
                cast(_RuleT, _tree(session, lib.antlr_label_list_rule(node, label, i), None))
                for i in range(count)
            ]
        )

    def token_by_type(self, token_type: int, i: int = 0) -> Optional[Token]:
        """The token of the ``i``-th terminal child with the type
        ``token_type``, or ``None``."""
        token_type = _index(token_type)
        i = _index(i)
        session = self._session
        session._check()
        if i < 0:
            return None
        node = self._ptr
        if node.node_tag < _NODE_TAG_FIRST_RULE:
            return None
        lib = session._lib
        slots = lib.antlr_rule_children(node)
        for index in range(lib.antlr_rule_child_count(node)):
            child = slots[index]
            if child.node_tag == _NODE_TAG_TERMINAL:
                symbol = lib.antlr_leaf_symbol(child)
                if lib.antlr_token_type(symbol) == token_type:
                    if i == 0:
                        return _token(session, symbol)
                    i -= 1
        return None

    def tokens_by_type(self, token_type: int) -> Iterator[Token]:
        """The tokens of the terminal children with the type ``token_type``."""
        token_type = _index(token_type)
        session = self._session
        session._check()
        node = self._ptr
        if node.node_tag < _NODE_TAG_FIRST_RULE:
            return iter(())
        return _tokens_by_type(session, node, token_type)

    def _tokens(self, token_type: int) -> Tuple[Token, ...]:
        token_type = _index(token_type)
        session = self._session
        session._check()
        node = self._ptr
        if node.node_tag < _NODE_TAG_FIRST_RULE:
            return ()
        lib = session._lib
        slots = lib.antlr_rule_children(node)
        result: List[Token] = []
        for index in range(lib.antlr_rule_child_count(node)):
            child = slots[index]
            if child.node_tag == _NODE_TAG_TERMINAL:
                symbol = lib.antlr_leaf_symbol(child)
                if lib.antlr_token_type(symbol) == token_type:
                    result.append(_token(session, symbol))
        return tuple(result)

    @property
    def symbol(self) -> Optional[Token]:
        """The token of a leaf, or ``None`` for a rule node."""
        session = self._session
        session._check()
        node = self._ptr
        if node.node_tag >= _NODE_TAG_FIRST_RULE:
            return None
        return _token(session, session._lib.antlr_leaf_symbol(node))

    @property
    def start_token(self) -> Optional[Token]:
        """The first token of the node, or ``None``."""
        session = self._session
        session._check()
        node = self._ptr
        lib = session._lib
        if node.node_tag < _NODE_TAG_FIRST_RULE:
            return _token(session, lib.antlr_leaf_symbol(node))
        start = lib.antlr_rule_start(node)
        return _token(session, start) if start else None

    @property
    def stop_token(self) -> Optional[Token]:
        """The last token of the node, or ``None``. When a rule matched no
        token, its stop token comes before its start token."""
        session = self._session
        session._check()
        node = self._ptr
        lib = session._lib
        if node.node_tag < _NODE_TAG_FIRST_RULE:
            return _token(session, lib.antlr_leaf_symbol(node))
        stop = lib.antlr_rule_stop(node)
        return _token(session, stop) if stop else None

    @property
    def byte_span(self) -> Optional[Tuple[int, int]]:
        """The UTF-8 byte range ``(begin, end)`` of the input that the node
        covers, with ``end`` exclusive, or ``None`` when the node has no
        input (for example a conjured ``<missing ...>`` token)."""
        session = self._session
        session._check()
        node = self._ptr
        lib = session._lib
        if node.node_tag < _NODE_TAG_FIRST_RULE:
            symbol = lib.antlr_leaf_symbol(node)
            return session._span(symbol, symbol)
        start = lib.antlr_rule_start(node)
        if not start:
            return None
        stop = lib.antlr_rule_stop(node)
        if not stop or stop.token_index < start.token_index:
            begin: int = start.start
            return (begin, begin) if begin >= 0 else None
        return session._span(start, stop)

    @property
    def source_text(self) -> str:
        """The input that the node covers, with hidden tokens such as
        whitespace."""
        span = self.byte_span
        if span is None:
            return ""
        return self._session._slice(*span)

    def get_text(self) -> str:
        """The texts of the leaves of the node, concatenated.

        Hidden tokens (for example whitespace) are not leaves, so the text
        does not contain them. Conjured leaves add their text (for example
        ``<missing ')'>``), and the EOF leaf adds ``<EOF>``.
        """
        session = self._session
        session._check()
        lib = session._lib
        leaf_symbol = lib.antlr_leaf_symbol
        token_text = session._token_text
        node = self._ptr
        if node.node_tag < _NODE_TAG_FIRST_RULE:
            return token_text(leaf_symbol(node))
        parts: List[str] = []
        stack = [node]
        while stack:
            node = stack.pop()
            if node.node_tag < _NODE_TAG_FIRST_RULE:
                parts.append(token_text(leaf_symbol(node)))
                continue
            slots = lib.antlr_rule_children(node)
            last = lib.antlr_rule_child_count(node) - 1
            stack.extend([slots[index] for index in range(last, -1, -1)])
        return "".join(parts)

    @property
    def syntax_errors(self) -> Tuple[SyntaxDiagnostic, ...]:
        """The syntax errors of the parse that produced the tree."""
        session = self._session
        session._check()
        return session.syntax_errors

    def to_string_tree(self) -> str:
        """The subtree in LISP form, for example ``(s (e 1) <EOF>)``."""
        session = self._session
        session._check()
        lib = session._lib
        length = session._size_out()
        text_ptr = lib.antlr_node_to_string_tree(session._ptr, self._ptr, length)
        if not text_ptr:
            raise RuntimeError("the native parser cannot format the tree")
        size: int = length[0]
        try:
            raw: bytes = session._ffi.unpack(text_ptr, size)
            return raw.decode("utf-8")
        finally:
            lib.antlr_string_free(text_ptr, size)


class TerminalNode(Tree):
    """A terminal leaf of a parse tree."""

    __slots__ = ()

    @property
    def symbol(self) -> Token:
        """The token of the terminal leaf."""
        session = self._session
        session._check()
        return _token(session, session._lib.antlr_leaf_symbol(self._ptr))


class ErrorNode(Tree):
    """An error leaf of a parse tree."""

    __slots__ = ()

    @property
    def symbol(self) -> Token:
        """The skipped or conjured token of the error leaf."""
        session = self._session
        session._check()
        return _token(session, session._lib.antlr_leaf_symbol(self._ptr))


class Token:
    """A token of a parse tree or a token list.

    Two ``Token`` objects are equal when they view the same token.
    """

    __slots__ = ("_session", "_ptr")

    _session: _Session
    _ptr: Any

    def __init__(self) -> None:
        raise TypeError("tokens come from a parse tree or a token list")

    def __eq__(self, other: object) -> bool:
        if not isinstance(other, Token):
            return NotImplemented
        return other._session is self._session and other._ptr == self._ptr

    def __hash__(self) -> int:
        return hash(self._ptr)

    def __repr__(self) -> str:
        session = self._session
        state = session._state()
        if state is not None:
            return f"<Token ({state})>"
        token = self._ptr
        token_type: int = session._lib.antlr_token_type(token)
        name = session.grammar.token_name(token_type) or str(token_type)
        return f"<Token {name} {session._token_text(token)!r}>"

    @property
    def type(self) -> int:
        """The token type (``-1`` for EOF)."""
        session = self._session
        session._check()
        token_type: int = session._lib.antlr_token_type(self._ptr)
        return token_type

    @property
    def channel(self) -> int:
        """The channel of the token (0 is the default channel)."""
        session = self._session
        session._check()
        channel: int = session._lib.antlr_token_channel(self._ptr)
        return channel

    @property
    def token_index(self) -> int:
        """The index of the token in the token stream, or -1 for a conjured
        token."""
        self._session._check()
        index: int = self._ptr.token_index
        return index

    @property
    def start_byte(self) -> int:
        """The UTF-8 byte offset of the first byte of the token, or -1 for a
        conjured token."""
        self._session._check()
        start: int = self._ptr.start
        return start

    @property
    def stop_byte(self) -> int:
        """The UTF-8 byte offset of the last byte of the token (inclusive), or
        -1 for a conjured token."""
        self._session._check()
        stop: int = self._ptr.stop
        return stop

    @property
    def byte_span(self) -> Optional[Tuple[int, int]]:
        """The UTF-8 byte range ``(begin, end)`` of the token, with ``end``
        exclusive, or ``None`` for a conjured token."""
        session = self._session
        session._check()
        return session._span(self._ptr, self._ptr)

    @property
    def text(self) -> str:
        """The text of the token: ``<EOF>`` for EOF, the conjured text for a
        conjured token (for example ``<missing ')'>``), and the input slice
        for other tokens."""
        session = self._session
        session._check()
        return session._token_text(self._ptr)

    @property
    def line(self) -> int:
        """The line of the first character of the token (1-based)."""
        return self._location()[0]

    @property
    def column(self) -> int:
        """The column of the first character of the token in code points
        (0-based)."""
        return self._location()[1]

    def _location(self) -> Tuple[int, int]:
        session = self._session
        session._check()
        # See `_Session._size_out`.
        if _get_ident() == session._thread_id:
            line_out, column_out = session._line_out, session._column_out
        else:
            ffi = session._ffi
            line_out, column_out = ffi.new("uint32_t *"), ffi.new("int32_t *")
        if not session._lib.antlr_token_location(self._ptr, line_out, column_out):
            raise RuntimeError("the native runtime cannot compute the token location")
        line: int = line_out[0]
        column: int = column_out[0]
        return line, column


class TokenList(Sequence[Token]):
    """The tokens of a lex, in input order.

    The list holds the tokens of all channels, up to and including the first
    token with the type EOF. ``tokens[i].token_index`` is ``i``. The tokens of
    lexer rules with ``-> skip`` are not in the list.

    The list and its tokens are valid only in the ``with`` block of their
    ``LexContext``.
    """

    __slots__ = ("_session",)

    _session: _Session

    def __init__(self) -> None:
        raise TypeError("token lists come from a LexContext")

    def __repr__(self) -> str:
        session = self._session
        state = session._state()
        if state is not None:
            return f"<TokenList ({state})>"
        return f"<TokenList of {session.token_count} tokens>"

    def __len__(self) -> int:
        session = self._session
        session._check()
        return session.token_count

    @overload
    def __getitem__(self, index: SupportsIndex) -> Token: ...

    @overload
    def __getitem__(self, index: slice) -> Tuple[Token, ...]: ...

    def __getitem__(self, index: Union[SupportsIndex, slice]) -> Union[Token, Tuple[Token, ...]]:
        session = self._session
        count = session.token_count
        # Convert the arguments before the check: `__index__` can run any code.
        if isinstance(index, slice):
            positions = range(*index.indices(count))
            session._check()
            tokens = session._tokens
            return tuple([_token(session, tokens[pos]) for pos in positions])
        pos = _index(index)
        session._check()
        tokens = session._tokens
        if pos < 0:
            pos += count
        if not 0 <= pos < count:
            raise IndexError("token index out of range")
        return _token(session, tokens[pos])

    def __iter__(self) -> Iterator[Token]:
        session = self._session
        session._check()
        return _list_tokens(session, range(session.token_count))

    def __reversed__(self) -> Iterator[Token]:
        session = self._session
        session._check()
        return _list_tokens(session, range(session.token_count - 1, -1, -1))

    @property
    def syntax_errors(self) -> Tuple[SyntaxDiagnostic, ...]:
        """The syntax errors of the lex that produced the token list."""
        session = self._session
        session._check()
        return session.syntax_errors
