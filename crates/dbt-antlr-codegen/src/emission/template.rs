// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Bo Lin
//! minijinja environment for the emission layer.
//!
//! The template source is embedded into the binary with `include_str!`.
//! When the `DBT_RUST_TEMPLATE` environment variable is set, the file at
//! that path is read instead, so template edits do not need a Rust rebuild
//! during development.
//!
//! The environment provides these filters and functions to the template:
//!
//! - `cap` — uppercases the first character of a value.
//! - `rust_type` / `rust_type_init` — map a grammar attribute type to its
//!   Rust type and to its initial value.
//! - `st_quote` — wraps a value in double quotes.
//! - `st_vocab_entry` — renders a value as `Some(<value>)`, or `None` for a
//!   missing value.
//! - `st_indent` — prefixes every non-empty line of a value with the given
//!   indentation.
//! - `wrap_list` — separates the elements of a list and wraps the line at
//!   72 columns.

use minijinja::{Environment, Error, Value};

/// Environment variable overriding the embedded template with a file path
/// (development loop).
pub const TEMPLATE_PATH_ENV_VAR: &str = "DBT_RUST_TEMPLATE";

/// The template source embedded at compile time.
const EMBEDDED_TEMPLATE: &str = include_str!("../../templates/Rust.stg.jinja");

/// The template of the `<parser>_ffi.rs` grammar description.
const FFI_TEMPLATE: &str = include_str!("../../templates/Ffi.rs.jinja");

/// Major and minor version of `dbt-antlr-codegen` that the header of each
/// generated file reports. The patch version is not included, so a patch
/// release does not change the generated files.
const CODEGEN_VERSION: &str = concat!(
    env!("CARGO_PKG_VERSION_MAJOR"),
    ".",
    env!("CARGO_PKG_VERSION_MINOR")
);

/// The template of the `<name>_parser.py` typed parse-tree module.
const PYTHON_TEMPLATE: &str = include_str!("../../templates/Parser.py.jinja");

/// The template of the `<name>_lexer.py` token-list module.
const PYTHON_LEXER_TEMPLATE: &str = include_str!("../../templates/Lexer.py.jinja");

/// The template of the `<parser>_client.rs` typed Rust FFI client module.
const RUST_PARSER_CLIENT_TEMPLATE: &str = include_str!("../../templates/ParserClient.rs.jinja");

/// The template of the `<lexer>_client.rs` typed Rust FFI lexer client module.
const RUST_LEXER_CLIENT_TEMPLATE: &str = include_str!("../../templates/LexerClient.rs.jinja");

/// Line width that the generated code wraps at.
const LINE_WIDTH: usize = 72;

/// Marks a wrap point (without `anchor`) in rendered output. The template
/// emits it through the `ST_WRAP` global; [`resolve_wraps`] turns it into a
/// line break or drops it once absolute columns are known.
const WRAP_MARK: char = '\u{E000}';

/// Resolves the template source for this render.
fn template_source() -> Result<String, Error> {
    if let Some(path) = std::env::var_os(TEMPLATE_PATH_ENV_VAR) {
        return std::fs::read_to_string(path).map_err(|error| {
            Error::new(
                minijinja::ErrorKind::InvalidOperation,
                format!("cannot read dbt Rust template: {error}"),
            )
        });
    }
    Ok(EMBEDDED_TEMPLATE.to_owned())
}

/// Renders the template with the given model context.
///
/// The template source is re-parsed on every call.
///
/// # Errors
///
/// Returns an error when the template file named by
/// [`TEMPLATE_PATH_ENV_VAR`] cannot be read, or when the template cannot be
/// parsed or rendered.
pub fn render_template(ctx: &Value) -> Result<String, Error> {
    let source = template_source()?;
    let mut env = Environment::new();
    env.set_trim_blocks(true);
    env.set_lstrip_blocks(true);
    env.set_keep_trailing_newline(false);
    env.add_filter("cap", cap_filter);
    env.add_filter("st_quote", st_quote_filter);
    env.add_filter("st_vocab_entry", st_vocab_entry_filter);
    env.add_filter("st_token_ref", st_token_ref_filter);
    env.add_filter("st_case_label", st_case_label_filter);
    env.add_filter("st_indent", st_indent_filter);
    env.add_filter("wrap_list", wrap_list_filter);
    env.add_filter("rust_bytes", rust_bytes_filter);
    env.add_function("rust_type", rust_type_function);
    env.add_function("rust_type_init", rust_type_init_function);
    env.add_global("ST_WRAP", WRAP_MARK.to_string());
    env.add_global("RUNTIME_VERSION_MAJOR", dbt_antlr_runtime::VERSION_MAJOR);
    env.add_global("RUNTIME_VERSION_MINOR", dbt_antlr_runtime::VERSION_MINOR);
    env.add_global("CODEGEN_VERSION", CODEGEN_VERSION);
    let template = env.template_from_str(&source)?;
    Ok(resolve_wraps(&template.render(ctx)?))
}

/// Renders `templates/Ffi.rs.jinja` (`<parser>_ffi.rs`) with `ctx`.
///
/// # Errors
///
/// Returns an error when the template cannot be parsed or rendered.
pub fn render_ffi_template(ctx: &Value) -> Result<String, Error> {
    let mut env = Environment::new();
    env.set_trim_blocks(true);
    env.set_lstrip_blocks(true);
    env.set_keep_trailing_newline(true);
    env.add_filter("rust_str", rust_str_filter);
    env.add_global("CODEGEN_VERSION", CODEGEN_VERSION);
    env.template_from_str(FFI_TEMPLATE)?.render(ctx)
}

/// Renders `templates/ParserClient.rs.jinja` (`<parser>_client.rs`) with `ctx`.
///
/// # Errors
///
/// Returns an error when the template cannot be parsed or rendered.
pub fn render_rust_parser_client_template(ctx: &Value) -> Result<String, Error> {
    render_rust_aux(RUST_PARSER_CLIENT_TEMPLATE, ctx)
}

/// Renders `templates/LexerClient.rs.jinja` (`<lexer>_client.rs`) with `ctx`.
///
/// # Errors
///
/// Returns an error when the template cannot be parsed or rendered.
pub fn render_rust_lexer_client_template(ctx: &Value) -> Result<String, Error> {
    render_rust_aux(RUST_LEXER_CLIENT_TEMPLATE, ctx)
}

fn render_rust_aux(template: &str, ctx: &Value) -> Result<String, Error> {
    let mut env = Environment::new();
    env.set_trim_blocks(true);
    env.set_lstrip_blocks(true);
    env.set_keep_trailing_newline(true);
    env.add_filter("rust_str", rust_str_filter);
    env.add_global("CODEGEN_VERSION", CODEGEN_VERSION);
    env.template_from_str(template)?.render(ctx)
}

/// A Rust string literal with the value of `value`.
fn rust_str_filter(value: &str) -> String {
    format!("{value:?}")
}

/// Renders `templates/Parser.py.jinja` (`<name>_parser.py`) with `ctx`.
///
/// # Errors
///
/// Returns an error when the template cannot be parsed or rendered.
pub fn render_python_template(ctx: &Value) -> Result<String, Error> {
    render_python(PYTHON_TEMPLATE, ctx)
}

/// Renders `templates/Lexer.py.jinja` (`<name>_lexer.py`) with `ctx`.
///
/// # Errors
///
/// Returns an error when the template cannot be parsed or rendered.
pub fn render_python_lexer_template(ctx: &Value) -> Result<String, Error> {
    render_python(PYTHON_LEXER_TEMPLATE, ctx)
}

fn render_python(template: &str, ctx: &Value) -> Result<String, Error> {
    let mut env = Environment::new();
    env.set_trim_blocks(true);
    env.set_lstrip_blocks(true);
    env.set_keep_trailing_newline(true);
    env.add_global("CODEGEN_VERSION", CODEGEN_VERSION);
    env.add_filter("py_str", py_str_filter);
    env.template_from_str(template)?.render(ctx)
}

/// A Python string literal with the value of `value`.
fn py_str_filter(value: &str) -> String {
    let mut literal = String::with_capacity(value.len() + 2);
    literal.push('"');
    for ch in value.chars() {
        match ch {
            '\\' => literal.push_str("\\\\"),
            '"' => literal.push_str("\\\""),
            '\n' => literal.push_str("\\n"),
            '\r' => literal.push_str("\\r"),
            '\t' => literal.push_str("\\t"),
            ch if ch.is_control() => {
                use std::fmt::Write as _;
                let _ = write!(literal, "\\u{:04x}", ch as u32);
            }
            ch => literal.push(ch),
        }
    }
    literal.push('"');
    literal
}

/// Resolves the [`WRAP_MARK`] wrap points: when the line has reached
/// [`LINE_WIDTH`], a mark becomes a newline plus the indentation of the
/// current line; otherwise it is dropped.
fn resolve_wraps(text: &str) -> String {
    if !text.contains(WRAP_MARK) {
        return text.to_owned();
    }
    let mut out = String::with_capacity(text.len());
    let mut line_start = 0;
    let mut column = 0;
    for c in text.chars() {
        match c {
            '\n' => {
                out.push(c);
                line_start = out.len();
                column = 0;
            }
            WRAP_MARK => {
                if column >= LINE_WIDTH {
                    let indent: String = out[line_start..]
                        .chars()
                        .take_while(|c| matches!(c, ' ' | '\t'))
                        .collect();
                    out.push('\n');
                    line_start = out.len();
                    column = indent.chars().count();
                    out.push_str(&indent);
                }
            }
            _ => {
                out.push(c);
                column += 1;
            }
        }
    }
    out
}

/// Uppercases the first character of `value`.
fn cap_filter(value: &Value) -> String {
    let text = value.to_string();
    let mut chars = text.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    first.to_uppercase().chain(chars).collect()
}

/// Wraps `value` in double quotes.
fn st_quote_filter(value: &Value) -> String {
    format!("\"{value}\"")
}

/// Renders `Some(<value>)`, or `None` for a missing value; the value already
/// carries its Rust string-literal quoting.
fn st_vocab_entry_filter(value: &Value) -> String {
    if value.is_none() {
        "None".to_owned()
    } else {
        format!("Some({value})")
    }
}

/// The `<parser.grammarName>_<t.name>` token-constant reference of the
/// parser `bitsetInlineComparison` template; `value` is a `TokenInfo` (or
/// a plain name string).
fn st_token_ref_filter(value: &Value, grammar_name: &str) -> String {
    format!("{grammar_name}_{}", token_info_name(value))
}

/// The `{t | <parser.grammarName>_<t.name> }` map body of the parser
/// `cases` template: the token constant reference with its trailing space.
fn st_case_label_filter(value: &Value, grammar_name: &str) -> String {
    format!("{grammar_name}_{} ", token_info_name(value))
}

fn token_info_name(value: &Value) -> String {
    value
        .get_attr("name")
        .map_or_else(|_| value.to_string(), |name| name.to_string())
}

/// Prefixes every non-empty line of the value with `indent`.
fn st_indent_filter(value: &Value, indent: &str) -> String {
    let text = value.to_string();
    text.split('\n')
        .map(|line| {
            if line.is_empty() {
                line.to_owned()
            } else {
                format!("{indent}{line}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Joins `items` with `separator` and wraps at [`LINE_WIDTH`].
///
/// `items` are the pre-rendered elements, `separator` is written verbatim
/// between elements, `start_col` is the column at which the first element
/// starts, `indent` is the indentation string active at the call site, and
/// `anchor` is the column wrapped lines pad to when it exceeds the indent
/// width. Wraps happen before an element once the current column reaches the
/// line width; the separator stays at the end of the previous line.
fn wrap_list_filter(
    items: Vec<Value>,
    separator: &str,
    start_col: u32,
    indent: &str,
    anchor: u32,
) -> String {
    let mut out = String::new();
    let mut column = start_col as usize;
    let mut at_line_start = start_col == 0;
    for (index, item) in items.into_iter().enumerate() {
        if index > 0 {
            out.push_str(separator);
            match separator.rfind('\n') {
                Some(position) => {
                    column = separator.len() - position - 1;
                    at_line_start = true;
                }
                None => column += separator.len(),
            }
        }
        if column >= LINE_WIDTH && !at_line_start {
            out.push('\n');
            out.push_str(indent);
            column = indent.len();
            let anchor = anchor as usize;
            if anchor > column {
                out.push_str(&" ".repeat(anchor - column));
                column = anchor;
            }
        }
        let text = item.to_string();
        column += text.chars().count();
        at_line_start = false;
        out.push_str(&text);
    }
    out
}

fn rust_bytes_filter(items: Vec<Value>) -> Result<String, Error> {
    if items.is_empty() {
        return Ok("b\"\"".to_owned());
    }
    let mut out = String::with_capacity(items.len() * 4 + 8);
    out.push_str("b\"\\\n    ");
    let mut col = 4usize;
    for item in items {
        let byte = item
            .as_i64()
            .and_then(|value| u8::try_from(value).ok())
            .ok_or_else(|| {
                Error::new(
                    minijinja::ErrorKind::InvalidOperation,
                    "rust_bytes expects a sequence of bytes",
                )
            })?;
        let chunk_len = match byte {
            b'"' | b'\\' | b'\n' | b'\r' | b'\t' | b'\0' => 2,
            0x21..=0x7e => 1,
            _ => 4,
        };
        if col + chunk_len > LINE_WIDTH {
            out.push_str("\\\n    ");
            col = 4;
        }
        match byte {
            b'"' => out.push_str("\\\""),
            b'\\' => out.push_str("\\\\"),
            b'\n' => out.push_str("\\n"),
            b'\r' => out.push_str("\\r"),
            b'\t' => out.push_str("\\t"),
            b'\0' => out.push_str("\\0"),
            0x21..=0x7e => out.push(byte as char),
            _ => {
                use std::fmt::Write as _;
                let _ = write!(out, "\\x{byte:02x}");
            }
        }
        col += chunk_len;
    }
    out.push('"');
    Ok(out)
}

/// The Rust type of a grammar attribute type.
fn rust_type_function(type_name: &str) -> String {
    match type_name {
        "int" => "i32".to_owned(),
        "string" => "String".to_owned(),
        _ => type_name.to_owned(),
    }
}

fn rust_type_init_function(type_name: &str) -> String {
    match type_name {
        "int" | "long" => "0".to_owned(),
        "float" => "0.0f".to_owned(),
        "double" => "0.0".to_owned(),
        "boolean" => "false".to_owned(),
        "byte" | "short" | "char" => "0".to_owned(),
        "String" => "String::new()".to_owned(),
        "Vec<String>" => "Vec::new()".to_owned(),
        _ => "null".to_owned(),
    }
}
