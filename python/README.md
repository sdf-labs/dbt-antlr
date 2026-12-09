# dbt_antlr

Python bindings of `dbt-antlr` parse trees and token lists. The parsers and
lexers run in Rust. Python reads the parse trees and tokens in place, in the
arena memory of the Rust runtime, through the C ABI of `dbt_antlr_runtime::ffi`
and CFFI.

The package is pure Python (`py.typed`). A grammar bundle (a native extension
module) supplies the parsers.

## Usage

`dbt-antlr-codegen --python` generates a `<name>_parser.py` module for each
parser and a `<name>_lexer.py` module for each lexer, in the same way that
ANTLR generates `CSVParser.py` and `CSVLexer.py`. The parser module defines
typed `Tree` subclasses for every parser rule and labeled alternative
(`# label`), plus one entry function for each parser rule that has no
arguments. An entry function returns a typed `ParseContext[Ctx]`. Use it in a
`with` statement:

```python
from my_bundle import csv_parser

with csv_parser.csvFile("name,age\nada,36\n") as tree:
    for row in tree.row():
        print([field.source_text for field in row.field()])
```

Rules with labeled alternatives (`# add`, `# mult`, ...) generate one subclass
per alternative, so structural pattern matching narrows the node and its
child/token accessors:

```python
from my_bundle import labels_parser

with labels_parser.e("1 + a * 2") as expr:
    match expr:
        case labels_parser.AddContext():
            left, right = expr.e()
```

The tree is valid only in the `with` block. After the block, all `Tree` and
`Token` objects of the parse raise `ReferenceError`. See also
[Threads](#threads).

- Without `recovery`, a parse with syntax errors raises `ParseSyntaxError`.
  `error.errors` holds the `SyntaxDiagnostic` values.
- With `recovery=True`, the tree holds the recovered parse, with `ErrorNode`
  leaves for skipped and conjured (`<missing ...>`) tokens.
  `tree.syntax_errors` holds the diagnostics.
- A parse that produces no tree raises `ParseError`. For example, a parser
  action panicked, the parse went above the arena allocation limit, or the
  input went above the nesting limit of the `deep-recursion` feature (see
  [Building a bundle](#building-a-bundle)).

### Element labels

Each element label of the grammar (`x=e` or `xs+=e`) is a property of the
context class of its rule or labeled alternative:

| Label in the grammar | Type of the property |
|---|---|
| `op='*'`, `name=ID`, `end=EOF`, `sign=('+' \| '-')`, `any=.` | `Token \| None` |
| `names+=ID`, `signs+=('+' \| '-')`, `anys+=.` | `tuple[Token, ...]` |
| `value=expr` | `ExprContext \| None` |
| `items+=item` | `tuple[ItemContext, ...]` |

```python
from my_bundle import labels_parser

with labels_parser.e("1 + a * 2") as expr:
    match expr:
        case labels_parser.AddContext():
            left, right = expr.a, expr.b
```

- The properties read the label fields of the Rust parse tree in place. The
  value of a rule label is a node of the tree, so it is equal to one of the
  children.
- If the parse did not set a label, the property is `None`, or `()` for a
  list label. For example, the parse does not set the label of an optional
  element that is not in the input.
- If the name of a label is a Python keyword, `bool`, `int`, `tuple`, or a
  `Tree` member, the property name has a trailing `_`. For example, `not=ID`
  becomes `not_`, and `parent=ID` becomes `parent_`.
- Rule arguments, return values, and locals are currently unsupported --
  these properties are not accessible from the Python parse tree.

### Token lists

The lexer module defines the token types, the channels, and the modes of the
lexer as constants, plus a `lex` function. `lex` lexes an input and returns a
`LexContext`, which gives a `TokenList`:

```python
from my_bundle import csv_lexer

with csv_lexer.lex("name, age\n") as tokens:
    words = [token.text for token in tokens if token.type == csv_lexer.TEXT]
```

A `TokenList` is a sequence of `Token` objects in input order. It holds the
tokens of all channels, up to and including the first token with the `EOF`
type. The tokens of lexer rules with `-> skip` are not in the list.

- The lexer starts in `DEFAULT_MODE`. To start in a different mode, give its
  constant as `mode`, for example `mode=keywords_lexer.QUOTED`. A mode that
  the lexer does not have raises `ValueError`.
- To select the tokens of a channel, compare `token.channel` with a channel
  constant, for example `csv_lexer.HIDDEN`.
- Without `recovery`, input that the lexer does not recognize raises
  `ParseSyntaxError`. With `recovery=True`, the lexer skips that input, and
  `tokens.syntax_errors` holds the diagnostics.
- The same lifetime rules apply as for a parse tree: the token list and its
  tokens are valid only in the `with` block.

### Threads

The API is thread-safe. Any thread can read a tree or a token list, and any
thread can end its `with` block.

But we recommend that you read a tree or a token list only on the thread
that runs its `with` block. Then the end of the block frees the arena at
once. If a different thread reads the tree, or calls the `__exit__` method of
the context, a read can still be in progress when the block ends. Thus the
arena stays in memory until no `Tree`, `Token`, or `TokenList` object of the
parse is left. For example, the `as` variable of the block, a kept token, or
a traceback can then keep a large arena in memory.

## Building a bundle

Generate each grammar with `dbt-antlr-codegen --python` (which also implies
`--ffi`). Next to the Rust recognizers, the generator writes `<parser>_ffi.rs`,
`<name>_parser.py`, and `<name>_lexer.py` (or writes the Python modules into
`--python-out <dir>`). For a split grammar, generate the lexer grammar with
`--python` too: the lexer module comes from the lexer grammar.

The parser module looks up its grammar by the parser name without the
`Parser` suffix (`csv` for `CSVParser`). The lexer module looks up a grammar
by the lexer name without the `Lexer` suffix (`csv` for `CSVLexer`), and lexes
with the lexer of that grammar. A bundle exports only the grammars of parsers.
Thus, if the two names are different, also export the grammar of a parser
that uses the lexer under the name of the lexer. The lexer module raises
`ImportError` when the token names of the grammar do not match the lexer.

Create a Rust crate with `crate-type = ["staticlib"]` and depend on
`dbt-antlr-runtime` with `features = ["ffi", "deep-recursion"]`.

We recommend the `deep-recursion` feature for all bundles. Without it,
deeply nested input can overflow the thread stack, and the Python process
stops with a segmentation fault. With it, the parser grows the thread stack
up to a nesting limit. Input that goes above the limit raises `ParseError`.
The feature does not support wasm targets.

Declare the generated Rust modules as siblings and export the grammars under
their Python module names:

```rust
mod csv {
    #![allow(clippy::all, warnings)]
    pub mod csvlexer;
    pub mod csvparser;
    pub mod csvparser_ffi;
}

dbt_antlr_runtime::ffi::export_grammars! {
    "csv" => csv::csvparser_ffi::GRAMMAR,
}
```

Then build the static library with Cargo and link it into a CFFI extension
module (API mode, `abi3`):

```python
from dbt_antlr import build

library = build.build_staticlib("my-bundle", manifest_path="Cargo.toml", release=True)
build.compile_bundle("my_bundle._native", library, output_dir="build")
```

Put `_native` and the `<name>_parser.py` and `<name>_lexer.py` modules into the
same Python package.
Building needs `cffi` and `setuptools`. Using a bundle needs only `cffi`.

## Tests

`tests/` builds the bundle of `tests/ffi-bundle` and tests the package
with it. `setup_venv.sh` creates `.venv/` at the repository root with the
package and the `dev` dependency group. From the repository root:

```bash
python/setup_venv.sh
.venv/bin/python -m pytest python/tests
.venv/bin/python -m mypy --config-file python/pyproject.toml python/dbt_antlr
.venv/bin/basedpyright
```

To use the test bundle in an interactive Python session, run
`tests/ffi-bundle/python_repl.sh`. The script builds the bundle into
`target/ffi-bundle-python/` and imports its modules, for example
`csv_parser` and `labels_lexer`.
