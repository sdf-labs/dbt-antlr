// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Bo Lin
//! Emission layer generating Rust recognizers for the `dbt-antlr-runtime` runtime.
//!
//! Generated text comes from the minijinja template
//! `templates/Rust.stg.jinja`. The output model ([`model`]) holds the data
//! that the templates read; the factories ([`lexer_factory`],
//! [`parser_factory`]) build that model from the `grammar` analysis layer.
//!
//! Public entry point of the emission layer: generate Rust recognizer
//! sources for the `dbt-antlr-runtime` runtime from `.g4` grammars.

mod action_translator;
mod ffi_factory;
mod lexer_factory;
mod listener_factory;
pub mod model;
mod parser_factory;
mod python_factory;
mod recursion_guard;
mod rust_client_factory;
pub mod template;

use std::path::{Path, PathBuf};

use crate::emission::ffi_factory::build_ffi_file_context;
use crate::emission::lexer_factory::build_lexer_file_context;
use crate::emission::listener_factory::build_tree_walk_file_contexts;
use crate::emission::model::StaticLexerTablesModel;
use crate::emission::parser_factory::build_parser_file_context;
use crate::emission::python_factory::{build_python_file_context, build_python_lexer_file_context};
use crate::emission::rust_client_factory::{
    build_rust_lexer_client_file_context, build_rust_parser_client_file_context,
};
use crate::emission::template::{
    render_ffi_template, render_python_lexer_template, render_python_template,
    render_rust_lexer_client_template, render_rust_parser_client_template, render_template,
};
use crate::error::Diagnostic;
use crate::grammar::compiler::{self, Compilation};
use crate::grammar::loader::LoadOptions;
use crate::optimization::{OptimizationOptions, OptimizationPlan};

/// One generated source file.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EmittedFile {
    /// File name (generator-derived: lowercased recognizer name plus `.rs`).
    pub name: String,
    /// Generated file content
    pub content: String,
}

pub use crate::error::EmitError;

fn compile_grammar(
    grammar_path: &Path,
    library_dirs: &[PathBuf],
) -> Result<Compilation, EmitError> {
    compile_grammar_with(grammar_path, library_dirs, &OptimizationPlan::default())
}

pub(crate) fn compile_grammar_with(
    grammar_path: &Path,
    library_dirs: &[PathBuf],
    plan: &OptimizationPlan,
) -> Result<Compilation, EmitError> {
    let roots = vec![grammar_path.to_path_buf()];
    compiler::compile_with_plan(
        LoadOptions {
            roots: roots.clone(),
            library_directories: library_dirs.to_vec(),
        },
        plan,
    )
    .map_err(|error| crate::compile_error::compilation_error(&error, &roots))
    .map_err(EmitError::from)
}

#[cfg(feature = "inspect")]
pub(crate) fn build_parser_model(
    compiled: &crate::grammar::atn::CompiledParser,
    sources: &crate::grammar::source::SourceSet,
    grammar_path: &Path,
) -> Result<model::ParserModel, EmitError> {
    let grammar_file_name = bare_file_name(grammar_path);
    let grammar_name = grammar_path.file_stem().map_or_else(
        || grammar_file_name.clone(),
        |stem| stem.to_string_lossy().into_owned(),
    );
    let context = build_parser_file_context(
        compiled,
        sources,
        &grammar_name,
        &grammar_file_name,
        false,
        false,
        None,
    )?;
    Ok(context.parser)
}

fn bare_file_name(grammar_path: &Path) -> String {
    grammar_path.file_name().map_or_else(
        || grammar_path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// Emits the lexer source files for the grammars rooted at `grammar_path`.
///
/// A combined grammar yields one file for its implicit lexer (for example
/// `csvlexer.rs`); a standalone lexer grammar yields one file for itself
/// (`xmllexer.rs`). Any additional imported grammar units are compiled but not
/// emitted.
///
/// # Errors
///
/// Returns [`EmitError::Compile`] when the grammar fails to compile and
/// [`EmitError::Template`] when the template cannot be read or rendered.
pub fn emit_lexer_files(
    grammar_path: &Path,
    library_dirs: &[PathBuf],
) -> Result<Vec<EmittedFile>, EmitError> {
    let compilation = compile_grammar(grammar_path, library_dirs)?;
    let grammar_file_name = bare_file_name(grammar_path);

    let mut files = Vec::new();
    for root in &compilation.roots {
        let Some(lexer_id) = root.lexer else {
            continue;
        };
        let compiled = &compilation.lexers[&lexer_id];
        let context = build_lexer_file_context(compiled, &grammar_file_name, None);
        let content = render_template(&minijinja::Value::from_serialize(&context))?;
        let name = format!("{}.rs", compiled.semantic.unit.name.to_lowercase());
        files.push(EmittedFile { name, content });
    }
    Ok(files)
}

/// Emits all recognizer source files for the grammars rooted at `grammar_path`.
///
/// # Errors
///
/// See [`emit_lexer_files`].
pub fn emit_files(
    grammar_path: &Path,
    library_dirs: &[PathBuf],
) -> Result<Vec<EmittedFile>, EmitError> {
    let compilation = compile_grammar(grammar_path, library_dirs)?;
    let rendered =
        render_recognizer_files(&compilation, grammar_path, EmitOptions::new().visitor(true))?;
    Ok(rendered.files)
}

/// Output of [`emit_files_with_options`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EmittedOutput {
    /// Generated recognizer source files. Empty when
    /// [`OptimizationOptions::report_only`] is enabled or a report mode
    /// implies it ([`OptimizationOptions::dump_dfas`],
    /// [`OptimizationOptions::profile_decisions`]).
    pub files: Vec<EmittedFile>,
    /// Diagnostics that did not abort the run: warnings (for example
    /// unreachable-rule warnings) and errors a caller must surface (for
    /// example an unmatched `--dump-dfas` selector).
    pub diagnostics: Vec<Diagnostic>,
    /// Optimization notes for the user (for example `pruned: ...` lines).
    pub optimization_messages: Vec<String>,
    /// Rendered optimization manifest, present when the selected
    /// optimizations emit one. [`Config`](crate::Config) writes it to
    /// `<grammar>.optimizations.txt`, where `<grammar>` is the lowercase file
    /// stem of the grammar.
    pub optimization_manifest: Option<String>,
    /// Rendered stdout reports of the selected passes (`--dump-dfas` and
    /// `--profile-decisions`).
    pub reports: Vec<String>,
    /// Generated Python modules (`<name>_lexer.py` and `<name>_parser.py`)
    /// when [`EmitOptions::python`] is set. The `<parser>_ffi.rs` files that
    /// the modules need are in [`files`](Self::files).
    pub python_files: Vec<EmittedFile>,
    /// Generated typed Rust FFI client modules (`<lexer>_client.rs` and
    /// `<parser>_client.rs`) when [`EmitOptions::ffi_client`] or
    /// [`EmitOptions::ffi_client_only`] is set.
    pub ffi_client_files: Vec<EmittedFile>,
}

/// Additional machinery that [`emit_files_with_options`] generates along side
/// the lexer and parser files.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EmitOptions {
    listener: bool,
    visitor: bool,
    ffi: bool,
    python: bool,
    ffi_client: bool,
    ffi_client_only: bool,
}

impl EmitOptions {
    /// Starts the default selection: the listener files only.
    pub const fn new() -> Self {
        Self {
            listener: true,
            visitor: false,
            ffi: false,
            python: false,
            ffi_client: false,
            ffi_client_only: false,
        }
    }

    /// Selects the listener and base listener files. Default: `true`.
    pub const fn listener(&mut self, generate: bool) -> &mut Self {
        self.listener = generate;
        self
    }

    /// Selects the visitor and base visitor files. Default: `false`.
    pub const fn visitor(&mut self, generate: bool) -> &mut Self {
        self.visitor = generate;
        self
    }

    /// Selects one `<parser>_ffi.rs` file for each parser, for
    /// `dbt_antlr_runtime::ffi` bundles. Default: `false`.
    ///
    /// The files are in [`EmittedOutput::files`].
    pub const fn ffi(&mut self, enabled: bool) -> &mut Self {
        self.ffi = enabled;
        self
    }

    /// Selects one typed `<name>_parser.py` module for each parser and one
    /// `<name>_lexer.py` module for each lexer, for the `dbt_antlr` Python
    /// package. Default: `false`.
    ///
    /// `<name>` is the lowercase parser name without its `Parser` suffix, or
    /// the lowercase lexer name without its `Lexer` suffix. The modules are
    /// in [`EmittedOutput::python_files`]. This option also selects the
    /// `<parser>_ffi.rs` files, because the modules need them.
    pub const fn python(&mut self, enabled: bool) -> &mut Self {
        self.python = enabled;
        self
    }

    /// Selects one typed `<parser>_client.rs` module for each parser and one
    /// `<lexer>_client.rs` module for each lexer, for
    /// `dbt_antlr_runtime::ffi::client`. Default: `false`.
    ///
    /// The modules are in [`EmittedOutput::ffi_client_files`]. This option also
    /// selects `<parser>_ffi.rs` in [`EmittedOutput::files`].
    pub const fn ffi_client(&mut self, enabled: bool) -> &mut Self {
        self.ffi_client = enabled;
        self
    }

    /// Selects only the typed `<parser>_client.rs` and `<lexer>_client.rs`
    /// modules. Does not emit recognizer, listener, visitor, or
    /// `<parser>_ffi.rs` files. Default: `false`.
    ///
    /// The modules are in [`EmittedOutput::ffi_client_files`].
    pub const fn ffi_client_only(&mut self, enabled: bool) -> &mut Self {
        self.ffi_client_only = enabled;
        self
    }
}

impl Default for EmitOptions {
    fn default() -> Self {
        Self::new()
    }
}

/// [`emit_files`] with explicit output and optimization options.
///
/// Generates the files that `options` selects and applies `optimization` to
/// the compilation and emission pipeline. When
/// [`OptimizationOptions::report_only`] is enabled (or a report mode implies
/// it), no files are generated.
///
/// # Errors
///
/// See [`emit_lexer_files`]. Also returns [`EmitError::Unsupported`] when
/// [`EmitOptions::ffi`], [`EmitOptions::ffi_client`], or
/// [`EmitOptions::python`] is set and a parser grammar has no `tokenVocab`
/// option, or when a generated Python or Rust FFI client module would define an
/// identifier twice (including under [`EmitOptions::ffi_client_only`]).
pub fn emit_files_with_options(
    grammar_path: &Path,
    library_dirs: &[PathBuf],
    options: &EmitOptions,
    optimization: &OptimizationOptions,
) -> Result<EmittedOutput, EmitError> {
    let plan = OptimizationPlan::from_options(optimization)?;
    let compilation = compile_grammar_with(grammar_path, library_dirs, &plan)?;
    let mut diagnostics = crate::compile_error::non_fatal_diagnostics(&compilation);
    let optimization_messages =
        plan.diagnostic_messages(compilation.optimization_report(), &compilation.sources);
    let optimization_manifest =
        plan.render_manifest(compilation.optimization_report(), &compilation.sources);
    let reports = plan.rendered_reports(compilation.optimization_report());
    diagnostics.extend(reports.diagnostics.iter().map(|diagnostic| {
        crate::compile_error::public_diagnostic(diagnostic, &compilation.sources)
    }));
    let rendered = if plan.report_only() {
        RenderedFiles::default()
    } else {
        render_recognizer_files(&compilation, grammar_path, options)?
    };
    Ok(EmittedOutput {
        files: rendered.files,
        diagnostics,
        optimization_messages,
        optimization_manifest,
        reports: reports.reports,
        python_files: rendered.python_files,
        ffi_client_files: rendered.ffi_client_files,
    })
}

#[derive(Default)]
struct RenderedFiles {
    files: Vec<EmittedFile>,
    python_files: Vec<EmittedFile>,
    ffi_client_files: Vec<EmittedFile>,
}

fn render_recognizer_files(
    compilation: &Compilation,
    grammar_path: &Path,
    options: &EmitOptions,
) -> Result<RenderedFiles, EmitError> {
    let grammar_file_name = bare_file_name(grammar_path);
    let grammar_name = grammar_path.file_stem().map_or_else(
        || grammar_file_name.clone(),
        |stem| stem.to_string_lossy().into_owned(),
    );

    let emit_rust_client = options.ffi_client || options.ffi_client_only;
    let mut rendered = RenderedFiles::default();
    for root in &compilation.roots {
        let combined_lexer = root
            .lexer
            .map(|lexer_id| compilation.lexers[&lexer_id].semantic.unit.name.as_str());
        if let Some(lexer_id) = root.lexer {
            let compiled = &compilation.lexers[&lexer_id];
            if !options.ffi_client_only {
                let static_tables = compilation
                    .static_lexer_tables(lexer_id)
                    .map(StaticLexerTablesModel::from_pass);
                let context = build_lexer_file_context(compiled, &grammar_file_name, static_tables);
                let content = render_template(&minijinja::Value::from_serialize(&context))?;
                let name = format!("{}.rs", compiled.semantic.unit.name.to_lowercase());
                rendered.files.push(EmittedFile { name, content });
                if options.python {
                    let python = build_python_lexer_file_context(compiled, &grammar_file_name)?;
                    rendered.python_files.push(EmittedFile {
                        name: format!("{}_lexer.py", python.bundle_name),
                        content: render_python_lexer_template(&minijinja::Value::from_serialize(
                            &python,
                        ))?,
                    });
                }
            }
            if emit_rust_client {
                let client = build_rust_lexer_client_file_context(compiled, &grammar_file_name)?;
                rendered.ffi_client_files.push(EmittedFile {
                    name: format!("{}_client.rs", client.lexer_module),
                    content: render_rust_lexer_client_template(&minijinja::Value::from_serialize(
                        &client,
                    ))?,
                });
            }
        }
        if let Some(parser_id) = root.parser {
            let compiled = &compilation.parsers[&parser_id];
            let context = build_parser_file_context(
                compiled,
                &compilation.sources,
                &grammar_name,
                &grammar_file_name,
                !options.ffi_client_only && options.listener,
                !options.ffi_client_only && options.visitor,
                if options.ffi_client_only {
                    None
                } else {
                    compilation.static_parser_tables(parser_id)
                },
            )?;
            if !options.ffi_client_only {
                let content = render_template(&minijinja::Value::from_serialize(&context))?;
                let name = format!("{}.rs", context.parser.name.to_lowercase());
                rendered.files.push(EmittedFile { name, content });
                rendered.files.extend(emit_tree_walk_files(
                    &compiled.semantic.unit,
                    &grammar_name,
                    &grammar_file_name,
                    options.listener,
                    options.visitor,
                )?);
                if options.ffi || options.python || options.ffi_client {
                    let ffi = build_ffi_file_context(compiled, &context, combined_lexer)?;
                    rendered.files.push(EmittedFile {
                        name: format!("{}_ffi.rs", ffi.parser_module),
                        content: render_ffi_template(&minijinja::Value::from_serialize(&ffi))?,
                    });
                }
                if options.python {
                    let python = build_python_file_context(compiled, &context)?;
                    rendered.python_files.push(EmittedFile {
                        name: format!("{}_parser.py", python.bundle_name),
                        content: render_python_template(&minijinja::Value::from_serialize(
                            &python,
                        ))?,
                    });
                }
            }
            if emit_rust_client {
                let client = build_rust_parser_client_file_context(compiled, &context)?;
                rendered.ffi_client_files.push(EmittedFile {
                    name: format!("{}_client.rs", client.parser_module),
                    content: render_rust_parser_client_template(
                        &minijinja::Value::from_serialize(&client),
                    )?,
                });
            }
        }
    }
    Ok(rendered)
}

/// Emits only the listener/visitor source files for the grammars rooted at
/// `grammar_path`.
///
/// This does NOT build the parser output model, so grammars whose parser
/// emission would have failed can still emit these files.
///
/// # Errors
///
/// See [`emit_lexer_files`].
pub fn emit_listener_visitor_files(
    grammar_path: &Path,
    library_dirs: &[PathBuf],
    gen_listener: bool,
    gen_visitor: bool,
) -> Result<Vec<EmittedFile>, EmitError> {
    let compilation = compile_grammar(grammar_path, library_dirs)?;
    let grammar_file_name = bare_file_name(grammar_path);
    let grammar_name = grammar_path.file_stem().map_or_else(
        || grammar_file_name.clone(),
        |stem| stem.to_string_lossy().into_owned(),
    );

    let mut files = Vec::new();
    for root in &compilation.roots {
        if let Some(parser_id) = root.parser {
            let compiled = &compilation.parsers[&parser_id];
            files.extend(emit_tree_walk_files(
                &compiled.semantic.unit,
                &grammar_name,
                &grammar_file_name,
                gen_listener,
                gen_visitor,
            )?);
        }
    }
    Ok(files)
}

/// Renders the listener/visitor files of one parser unit in pipeline order:
/// listener, base listener, visitor, base visitor.
fn emit_tree_walk_files(
    unit: &crate::grammar::model::GrammarUnit,
    grammar_name: &str,
    grammar_file_name: &str,
    gen_listener: bool,
    gen_visitor: bool,
) -> Result<Vec<EmittedFile>, EmitError> {
    let contexts = build_tree_walk_file_contexts(unit, grammar_name, grammar_file_name);
    let base_name = grammar_name.to_lowercase();
    let mut files = Vec::new();
    if gen_listener {
        files.push(render_tree_walk_file(
            &contexts.listener,
            &base_name,
            "listener",
        )?);
        files.push(render_tree_walk_file(
            &contexts.base_listener,
            &base_name,
            "baselistener",
        )?);
    }
    if gen_visitor {
        files.push(render_tree_walk_file(
            &contexts.visitor,
            &base_name,
            "visitor",
        )?);
        files.push(render_tree_walk_file(
            &contexts.base_visitor,
            &base_name,
            "basevisitor",
        )?);
    }
    Ok(files)
}

fn render_tree_walk_file<T: serde::Serialize>(
    context: &T,
    base_name: &str,
    suffix: &str,
) -> Result<EmittedFile, EmitError> {
    let content = render_template(&minijinja::Value::from_serialize(context))?;
    Ok(EmittedFile {
        name: format!("{base_name}{suffix}.rs"),
        content,
    })
}
