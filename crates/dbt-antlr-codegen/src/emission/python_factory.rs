// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Bo Lin
//! Builds the output model of `templates/Parser.py.jinja`: the
//! `<name>_parser.py` typed parse-tree module for the `dbt_antlr` Python
//! package (`--python`).

use std::collections::{BTreeMap, BTreeSet};

use crate::emission::model::{
    DeclModel, ParserFileContext, PythonAltModel, PythonFileContext, PythonGetterKind,
    PythonGetterModel, PythonRuleModel, PythonTokenModel, StructDeclModel,
};
use crate::error::EmitError;
use crate::grammar::atn::CompiledParser;

/// Hard keywords of Python 3 and the three builtin types (`bool`, `int`,
/// `tuple`) that appear in generated type annotations.
const PYTHON_RESERVED: &[&str] = &[
    "False", "None", "True", "and", "as", "assert", "async", "await", "bool", "break", "class",
    "continue", "def", "del", "elif", "else", "except", "finally", "for", "from", "global", "if",
    "import", "in", "int", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return",
    "try", "tuple", "while", "with", "yield",
];

/// Public attributes and methods of `dbt_antlr.Tree`. Context getters escape
/// these names so a generated subclass never overrides a `Tree` member.
const TREE_MEMBER_NAMES: &[&str] = &[
    "alt_label",
    "byte_span",
    "child_by_rule",
    "children",
    "children_by_rule",
    "get_text",
    "invoking_state",
    "is_error",
    "is_rule",
    "is_terminal",
    "kind",
    "parent",
    "rule_index",
    "rule_name",
    "source_text",
    "start_token",
    "stop_token",
    "symbol",
    "syntax_errors",
    "to_string_tree",
    "token_by_type",
    "tokens_by_type",
];

/// Functions of the Python module that are not entry functions. Entry
/// functions escape these names.
const MODULE_FUNCTION_NAMES: &[&str] = &["lex"];

/// Appends `_` to names in [`PYTHON_RESERVED`], so `from` becomes `from_`.
fn python_identifier(name: &str) -> String {
    if PYTHON_RESERVED.contains(&name) {
        format!("{name}_")
    } else {
        name.to_owned()
    }
}

/// Appends `_` to names in [`PYTHON_RESERVED`] or [`MODULE_FUNCTION_NAMES`].
fn python_entry_identifier(name: &str) -> String {
    if PYTHON_RESERVED.contains(&name) || MODULE_FUNCTION_NAMES.contains(&name) {
        format!("{name}_")
    } else {
        name.to_owned()
    }
}

/// Appends `_` to names in [`PYTHON_RESERVED`] or [`TREE_MEMBER_NAMES`].
fn python_member_identifier(name: &str) -> String {
    if PYTHON_RESERVED.contains(&name) || TREE_MEMBER_NAMES.contains(&name) {
        format!("{name}_")
    } else {
        name.to_owned()
    }
}

/// The name that the Python module of a parser looks its grammar up by:
/// the lowercase recognizer name without the `Parser` suffix (`CSVParser`
/// becomes `csv`). The Python module is `<name>_parser.py`.
pub(crate) fn bundle_name(parser_name: &str) -> String {
    let stem = parser_name.strip_suffix("Parser").unwrap_or(parser_name);
    if stem.is_empty() {
        parser_name.to_lowercase()
    } else {
        stem.to_lowercase()
    }
}

/// Converts the ANTLR context getter declarations of one context struct into
/// typed Python getter methods, checking for intra-class name collisions.
fn build_getters(
    parser_name: &str,
    ctx: &StructDeclModel,
    rule_index_by_name: &BTreeMap<&str, usize>,
    token_type_by_name: &BTreeMap<String, i32>,
) -> Result<Vec<PythonGetterModel>, EmitError> {
    let mut getters = Vec::new();
    let mut seen = BTreeSet::new();
    for decl in &ctx.getters {
        let getter = match decl {
            DeclModel::ContextRuleGetterDecl { name, ctx_name, .. } => {
                let Some(&rule_index) = rule_index_by_name.get(name.as_str()) else {
                    continue;
                };
                PythonGetterModel {
                    python_name: python_member_identifier(name),
                    list: false,
                    kind: PythonGetterKind::Rule {
                        rule_index,
                        target_ctx: ctx_name.clone(),
                    },
                }
            }
            DeclModel::ContextRuleListGetterDecl { name, ctx_name, .. } => {
                let Some(&rule_index) = rule_index_by_name.get(name.as_str()) else {
                    continue;
                };
                PythonGetterModel {
                    python_name: python_member_identifier(name),
                    list: true,
                    kind: PythonGetterKind::Rule {
                        rule_index,
                        target_ctx: ctx_name.clone(),
                    },
                }
            }
            DeclModel::ContextTokenGetterDecl { name, .. } => {
                let Some(&token_type) = token_type_by_name.get(name) else {
                    continue;
                };
                PythonGetterModel {
                    python_name: python_member_identifier(name),
                    list: false,
                    kind: PythonGetterKind::Token { token_type },
                }
            }
            DeclModel::ContextTokenListGetterDecl { name, .. } => {
                let Some(&token_type) = token_type_by_name.get(name) else {
                    continue;
                };
                PythonGetterModel {
                    python_name: python_member_identifier(name),
                    list: true,
                    kind: PythonGetterKind::Token { token_type },
                }
            }
            _ => continue,
        };
        if !seen.insert(getter.python_name.clone()) {
            return Err(EmitError::Unsupported(format!(
                "context {} in the Python module of {parser_name} defines {} twice",
                ctx.name, getter.python_name
            )));
        }
        getters.push(getter);
    }
    Ok(getters)
}

/// Makes sure that all module-level names of the Python module are unique:
/// `EOF`, token constants, `RULE_<name>` constants, `*Context` classes,
/// entry functions, and [`MODULE_FUNCTION_NAMES`].
fn check_python_names(
    parser_name: &str,
    rules: &[PythonRuleModel],
    tokens: &[PythonTokenModel],
) -> Result<(), EmitError> {
    let context_names = rules.iter().flat_map(|rule| {
        std::iter::once(rule.ctx_name.clone())
            .chain(rule.alts.iter().map(|alt| alt.ctx_name.clone()))
    });
    let names = std::iter::once("EOF".to_owned())
        .chain(tokens.iter().map(|token| token.python_name.clone()))
        .chain(rules.iter().map(|rule| format!("RULE_{}", rule.name)))
        .chain(context_names)
        .chain(
            rules
                .iter()
                .filter(|rule| rule.entry)
                .map(|rule| rule.python_name.clone()),
        )
        .chain(MODULE_FUNCTION_NAMES.iter().map(|&name| name.to_owned()));
    let mut seen = BTreeSet::new();
    for name in names {
        if !seen.insert(name.clone()) {
            return Err(EmitError::Unsupported(format!(
                "the Python module of {parser_name} defines {name} twice"
            )));
        }
    }
    Ok(())
}

/// Builds the model of `templates/Parser.py.jinja`.
pub(crate) fn build_python_file_context(
    compiled: &CompiledParser,
    parser_context: &ParserFileContext,
) -> Result<PythonFileContext, EmitError> {
    let recognizer = &compiled.semantic.recognizer;
    let parser = &parser_context.parser;
    let rule_index_by_name: BTreeMap<&str, usize> = parser
        .funcs
        .iter()
        .map(|func| (func.name.as_str(), func.index))
        .collect();
    let mut token_type_by_name = recognizer.vocabulary.by_name.clone();
    token_type_by_name.insert("EOF".to_owned(), -1);

    let mut has_list_getters = false;
    let mut has_token_getters = false;
    let mut inspect_getters = |getters: &[PythonGetterModel]| {
        for getter in getters {
            if getter.list {
                has_list_getters = true;
            }
            if matches!(getter.kind, PythonGetterKind::Token { .. }) {
                has_token_getters = true;
            }
        }
    };

    let mut rules = Vec::with_capacity(parser.funcs.len());
    for func in &parser.funcs {
        let getters = build_getters(
            &parser.name,
            &func.rule_ctx,
            &rule_index_by_name,
            &token_type_by_name,
        )?;
        inspect_getters(&getters);
        let mut alts = Vec::with_capacity(func.alt_label_ctxs.len());
        for alt_ctx in &func.alt_label_ctxs {
            let alt_getters = build_getters(
                &parser.name,
                alt_ctx,
                &rule_index_by_name,
                &token_type_by_name,
            )?;
            inspect_getters(&alt_getters);
            alts.push(PythonAltModel {
                label: alt_ctx.derived_from_name.clone(),
                ctx_name: alt_ctx.name.clone(),
                getters: alt_getters,
            });
        }
        rules.push(PythonRuleModel {
            name: func.name.clone(),
            python_name: python_entry_identifier(&func.name),
            index: func.index,
            entry: func.args.is_empty() && func.modifiers.is_empty(),
            ctx_name: func.rule_ctx.name.clone(),
            getters,
            alts,
        });
    }

    let tokens: Vec<PythonTokenModel> = recognizer
        .vocabulary
        .name_order
        .iter()
        .filter_map(|name| {
            let value = recognizer.vocabulary.by_name.get(name).copied()?;
            (value > 0).then(|| PythonTokenModel {
                python_name: python_identifier(name),
                value,
            })
        })
        .collect();

    check_python_names(&parser.name, &rules, &tokens)?;

    Ok(PythonFileContext {
        grammar_file_name: parser_context.file.grammar_file_name.clone(),
        grammar_name: parser_context.file.grammar_name.clone(),
        bundle_name: bundle_name(&parser.name),
        has_list_getters,
        has_token_getters,
        rules,
        tokens,
    })
}

#[cfg(test)]
mod tests {
    use super::{
        bundle_name, python_entry_identifier, python_identifier, python_member_identifier,
    };

    #[test]
    fn bundle_names_drop_the_parser_suffix() {
        assert_eq!(bundle_name("CSVParser"), "csv");
        assert_eq!(bundle_name("ClickHouseParser"), "clickhouse");
        assert_eq!(bundle_name("Expr"), "expr");
        assert_eq!(bundle_name("Parser"), "parser");
    }

    #[test]
    fn python_keywords_and_reserved_members_get_a_trailing_underscore() {
        assert_eq!(python_identifier("from"), "from_");
        assert_eq!(python_identifier("None"), "None_");
        assert_eq!(python_identifier("int"), "int_");
        assert_eq!(python_identifier("match"), "match");
        assert_eq!(python_identifier("csvFile"), "csvFile");
        assert_eq!(python_member_identifier("kind"), "kind_");
        assert_eq!(python_member_identifier("children"), "children_");
        assert_eq!(python_member_identifier("symbol"), "symbol_");
        assert_eq!(python_member_identifier("csvFile"), "csvFile");
        assert_eq!(python_entry_identifier("lex"), "lex_");
        assert_eq!(python_entry_identifier("class"), "class_");
        assert_eq!(python_entry_identifier("csvFile"), "csvFile");
        assert_eq!(python_member_identifier("lex"), "lex");
    }
}
