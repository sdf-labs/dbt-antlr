# dbt_antlr

Python bindings of `dbt-antlr` parse trees and token lists. The parsers and
lexers run in Rust. Python reads the parse trees and tokens in place, in the
arena memory of the Rust runtime, through the C ABI of `dbt_antlr_runtime::ffi`
and CFFI.

The package is pure Python (`py.typed`). A grammar bundle (a native extension
module) supplies the parsers.

## Usage

`dbt-antlr-codegen --python` generates a `<name>_parser.py` module for each
grammar. The module defines typed `Tree` subclasses for every parser rule and
labeled alternative (`# label`), plus one entry function for each parser rule
that has no arguments. An entry function returns a typed `ParseContext[Ctx]`.
Use it in a `with` statement:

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

### Token lists

The `lex` function of the module lexes an input with the lexer of the
grammar. It returns a `LexContext`, which gives a `TokenList`:

```python
from my_bundle import csv_parser

with csv_parser.lex("name, age\n") as tokens:
    words = [token.text for token in tokens if token.type == csv_parser.TEXT]
```

A `TokenList` is a sequence of `Token` objects in input order. It holds the
tokens of all channels, up to and including the first token with the `EOF`
type. The tokens of lexer rules with `-> skip` are not in the list.

- The lexer starts in the default mode. To start in a different mode, give
  its index as `mode`. The default mode has the index 0. The modes that the
  lexer grammar declares have the indexes 1, 2, and so on, in declaration
  order. A mode that the lexer does not have raises `ValueError`.
- Without `recovery`, input that the lexer does not recognize raises
  `ParseSyntaxError`. With `recovery=True`, the lexer skips that input, and
  `tokens.syntax_errors` holds the diagnostics.
- The same lifetime rules apply as for a parse tree: the token list and its
  tokens are valid only in the `with` block.
- A rule named `lex` gets the entry function `lex_`.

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
`--ffi`). Next to the Rust recognizers, the generator writes `<parser>_ffi.rs`
and `<name>_parser.py` (or writes `<name>_parser.py` into `--python-out <dir>`).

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

Put `_native` and the `<name>_parser.py` modules into the same Python package.
Building needs `cffi` and `setuptools`. Using a bundle needs only `cffi`.

## Tests

`tests/` builds the bundle of `tests/ffi-bundle` and tests the package
with it:

```bash
pip install cffi pytest setuptools mypy
python -m pytest python/tests
python -m mypy python/dbt_antlr
```
