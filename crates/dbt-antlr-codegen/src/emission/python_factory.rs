// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Bo Lin
//! Builds the output models of the modules for the `dbt_antlr` Python
//! package (`--python`): `templates/Parser.py.jinja` (the `<name>_parser.py`
//! typed parse-tree module of a parser) and `templates/Lexer.py.jinja` (the
//! `<name>_lexer.py` token-list module of a lexer).

use std::collections::{BTreeMap, BTreeSet};

use crate::emission::model::{
    DeclModel, ElementLabelKind, ParserFileContext, PythonAltModel, PythonConstantModel,
    PythonFileContext, PythonGetterKind, PythonGetterModel, PythonLabelModel,
    PythonLexerFileContext, PythonRuleModel, StructDeclModel,
};
use crate::error::EmitError;
use crate::grammar::atn::{CompiledLexer, CompiledParser};
use crate::grammar::model::RecognizerModel;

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

/// Appends `_` to names in [`PYTHON_RESERVED`], so `from` becomes `from_`.
fn python_identifier(name: &str) -> String {
    if PYTHON_RESERVED.contains(&name) {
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
    recognizer_stem(parser_name, "Parser")
}

/// The name that the Python module of a lexer looks its grammar up by: the
/// lowercase recognizer name without the `Lexer` suffix (`CSVLexer` becomes
/// `csv`). The Python module is `<name>_lexer.py`.
pub(crate) fn lexer_bundle_name(lexer_name: &str) -> String {
    recognizer_stem(lexer_name, "Lexer")
}

fn recognizer_stem(name: &str, suffix: &str) -> String {
    let stem = name.strip_suffix(suffix).unwrap_or(name);
    if stem.is_empty() {
        name.to_lowercase()
    } else {
        stem.to_lowercase()
    }
}

/// The token constants of a recognizer: the tokens with a positive type, in
/// declaration order.
fn token_constants(recognizer: &RecognizerModel) -> Vec<PythonConstantModel> {
    recognizer
        .vocabulary
        .name_order
        .iter()
        .filter_map(|name| {
            let value = recognizer.vocabulary.by_name.get(name).copied()?;
            (value > 0).then(|| PythonConstantModel {
                python_name: python_identifier(name),
                value,
            })
        })
        .collect()
}

/// Makes sure that `names` (the module-level names of the Python module of
/// `recognizer_name`) are unique.
fn check_unique_names(
    recognizer_name: &str,
    names: impl IntoIterator<Item = String>,
) -> Result<(), EmitError> {
    let mut seen = BTreeSet::new();
    for name in names {
        if !seen.insert(name.clone()) {
            return Err(EmitError::Unsupported(format!(
                "the Python module of {recognizer_name} defines {name} twice"
            )));
        }
    }
    Ok(())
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

/// Converts the element labels of one context struct into typed Python
/// properties. `class_names` are the names of the context classes of the
/// module: a property with one of these names hides the class in the type
/// annotations of its class body.
fn build_labels(
    parser_name: &str,
    ctx: &StructDeclModel,
    getters: &[PythonGetterModel],
    ctx_name_by_rule: &BTreeMap<&str, &str>,
    class_names: &BTreeSet<&str>,
) -> Result<Vec<PythonLabelModel>, EmitError> {
    let mut seen: BTreeSet<String> = getters
        .iter()
        .map(|getter| getter.python_name.clone())
        .collect();
    let mut labels = Vec::with_capacity(ctx.labels.len());
    for (index, label) in ctx.labels.iter().enumerate() {
        let python_name = python_member_identifier(&label.name);
        if !seen.insert(python_name.clone()) {
            return Err(EmitError::Unsupported(format!(
                "context {} in the Python module of {parser_name} defines {python_name} twice",
                ctx.name
            )));
        }
        if class_names.contains(python_name.as_str()) {
            return Err(EmitError::Unsupported(format!(
                "label {} of context {} in the Python module of {parser_name} has the name of \
                 a context class",
                label.name, ctx.name
            )));
        }
        let target_ctx = match &label.target_rule {
            Some(rule) => Some(
                ctx_name_by_rule
                    .get(rule.as_str())
                    .map(|&ctx_name| ctx_name.to_owned())
                    .ok_or_else(|| {
                        EmitError::Unsupported(format!(
                            "label {} of context {} refers to the unknown rule {rule}",
                            label.name, ctx.name
                        ))
                    })?,
            ),
            None => None,
        };
        labels.push(PythonLabelModel {
            name: label.name.clone(),
            python_name,
            index,
            kind: label.kind,
            target_rule: label.target_rule.clone(),
            target_ctx,
        });
    }
    Ok(labels)
}

/// Makes sure that all module-level names of the Python module are unique:
/// `EOF`, token constants, `RULE_<name>` constants, `*Context` classes, and
/// entry functions.
fn check_python_names(
    parser_name: &str,
    rules: &[PythonRuleModel],
    tokens: &[PythonConstantModel],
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
        );
    check_unique_names(parser_name, names)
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

    let ctx_name_by_rule: BTreeMap<&str, &str> = parser
        .funcs
        .iter()
        .map(|func| (func.name.as_str(), func.rule_ctx.name.as_str()))
        .collect();
    let class_names: BTreeSet<&str> = parser
        .funcs
        .iter()
        .flat_map(|func| std::iter::once(&func.rule_ctx).chain(&func.alt_label_ctxs))
        .map(|ctx| ctx.name.as_str())
        .collect();

    let mut has_list_getters = false;
    let mut has_tokens = false;
    let mut has_labels = false;
    let mut inspect_members = |getters: &[PythonGetterModel], labels: &[PythonLabelModel]| {
        for getter in getters {
            if getter.list {
                has_list_getters = true;
            }
            if matches!(getter.kind, PythonGetterKind::Token { .. }) {
                has_tokens = true;
            }
        }
        if !labels.is_empty() {
            has_labels = true;
        }
        if labels.iter().any(|label| {
            matches!(
                label.kind,
                ElementLabelKind::Token | ElementLabelKind::TokenList
            )
        }) {
            has_tokens = true;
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
        let labels = build_labels(
            &parser.name,
            &func.rule_ctx,
            &getters,
            &ctx_name_by_rule,
            &class_names,
        )?;
        inspect_members(&getters, &labels);
        let mut alts = Vec::with_capacity(func.alt_label_ctxs.len());
        for alt_ctx in &func.alt_label_ctxs {
            let alt_getters = build_getters(
                &parser.name,
                alt_ctx,
                &rule_index_by_name,
                &token_type_by_name,
            )?;
            let alt_labels = build_labels(
                &parser.name,
                alt_ctx,
                &alt_getters,
                &ctx_name_by_rule,
                &class_names,
            )?;
            inspect_members(&alt_getters, &alt_labels);
            alts.push(PythonAltModel {
                label: alt_ctx.derived_from_name.clone(),
                ctx_name: alt_ctx.name.clone(),
                getters: alt_getters,
                labels: alt_labels,
            });
        }
        rules.push(PythonRuleModel {
            name: func.name.clone(),
            python_name: python_identifier(&func.name),
            index: func.index,
            entry: func.args.is_empty() && func.modifiers.is_empty(),
            ctx_name: func.rule_ctx.name.clone(),
            getters,
            labels,
            alts,
        });
    }

    let tokens = token_constants(recognizer);

    check_python_names(&parser.name, &rules, &tokens)?;

    Ok(PythonFileContext {
        grammar_file_name: parser_context.file.grammar_file_name.clone(),
        grammar_name: parser_context.file.grammar_name.clone(),
        bundle_name: bundle_name(&parser.name),
        has_list_getters,
        has_tokens,
        has_labels,
        rules,
        tokens,
    })
}

/// Builds the model of `templates/Lexer.py.jinja`.
pub(crate) fn build_python_lexer_file_context(
    compiled: &CompiledLexer,
    grammar_file_name: &str,
) -> Result<PythonLexerFileContext, EmitError> {
    let recognizer = &compiled.semantic.recognizer;
    let constant = |name: &str, value: i32| PythonConstantModel {
        python_name: python_identifier(name),
        value,
    };
    let tokens = token_constants(recognizer);
    let mut channels: Vec<(&String, i32)> = recognizer
        .channel_numbers
        .iter()
        .map(|(name, &number)| (name, number))
        .collect();
    channels.sort_by_key(|&(_, number)| number);
    let channels: Vec<PythonConstantModel> = channels
        .into_iter()
        .map(|(name, number)| constant(name, number))
        .collect();
    let modes = recognizer
        .mode_names
        .iter()
        .enumerate()
        .map(|(index, name)| {
            let index = i32::try_from(index).map_err(|_| {
                EmitError::Unsupported(format!("lexer {} has too many modes", recognizer.name))
            })?;
            Ok(constant(name, index))
        })
        .collect::<Result<Vec<_>, EmitError>>()?;

    let names = std::iter::once("EOF".to_owned())
        .chain(
            tokens
                .iter()
                .chain(&channels)
                .chain(&modes)
                .map(|constant| constant.python_name.clone()),
        )
        .chain(std::iter::once("lex".to_owned()));
    check_unique_names(&recognizer.name, names)?;

    Ok(PythonLexerFileContext {
        grammar_file_name: grammar_file_name.to_owned(),
        lexer_name: recognizer.name.clone(),
        bundle_name: lexer_bundle_name(&recognizer.name),
        tokens,
        channels,
        modes,
        symbolic_names: recognizer.symbolic_names.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::{bundle_name, lexer_bundle_name, python_identifier, python_member_identifier};

    #[test]
    fn bundle_names_drop_the_parser_suffix() {
        assert_eq!(bundle_name("CSVParser"), "csv");
        assert_eq!(bundle_name("ClickHouseParser"), "clickhouse");
        assert_eq!(bundle_name("Expr"), "expr");
        assert_eq!(bundle_name("Parser"), "parser");
    }

    #[test]
    fn lexer_bundle_names_drop_the_lexer_suffix() {
        assert_eq!(lexer_bundle_name("CSVLexer"), "csv");
        assert_eq!(lexer_bundle_name("KeywordsLexer"), "keywords");
        assert_eq!(lexer_bundle_name("Tokens"), "tokens");
        assert_eq!(lexer_bundle_name("Lexer"), "lexer");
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
    }
}
