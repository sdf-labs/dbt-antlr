// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Bo Lin
//! Builds the output models for the typed Rust FFI client modules
//! (`--ffi-client`): `templates/ParserClient.rs.jinja` (`<parser>_client.rs`)
//! and `templates/LexerClient.rs.jinja` (`<lexer>_client.rs`).

use std::collections::{BTreeMap, BTreeSet};

use crate::emission::lexer_factory::{translate_literal_names, translate_symbolic_names};
use crate::emission::model::{
    DeclModel, ElementLabelKind, ParserFileContext, RustClientAltModel, RustClientConstantModel,
    RustClientFileContext, RustClientGetterKind, RustClientGetterModel, RustClientLabelModel,
    RustClientLexerFileContext, RustClientModeModel, RustClientRuleModel, StructDeclModel,
};
use crate::emission::python_factory::{bundle_name, lexer_bundle_name};
use crate::error::EmitError;
use crate::grammar::atn::{CompiledLexer, CompiledParser};
use crate::grammar::model::RecognizerModel;

/// Strict and reserved Rust keywords (through edition 2024).
const RUST_KEYWORDS: &[&str] = &[
    "Self", "abstract", "as", "async", "await", "become", "box", "break", "const", "continue",
    "crate", "do", "dyn", "else", "enum", "extern", "false", "final", "fn", "for", "gen", "if",
    "impl", "in", "let", "loop", "macro", "match", "mod", "move", "mut", "override", "priv", "pub",
    "ref", "return", "self", "static", "struct", "super", "trait", "true", "try", "type", "typeof",
    "unsafe", "unsized", "use", "virtual", "where", "while", "yield",
];

/// Public methods of `dbt_antlr_runtime::ffi::client::Tree` and `TypedNode`.
/// Context getters and label accessors escape these names with `_` so they
/// never shadow a `Tree` method via `Deref`.
const TREE_MEMBER_NAMES: &[&str] = &[
    "alt_label",
    "alt_label_index",
    "as_error",
    "as_rule",
    "as_terminal",
    "as_tree",
    "byte_span",
    "child",
    "child_by_rule",
    "child_by_rule_name",
    "child_by_rule_typed",
    "children",
    "children_by_rule",
    "children_by_rule_name",
    "children_by_rule_typed",
    "classify",
    "clone",
    "get_text",
    "into",
    "invoking_state",
    "is_empty",
    "is_error",
    "is_rule",
    "is_terminal",
    "kind",
    "label",
    "label_rule",
    "label_rule_list",
    "label_rule_list_typed",
    "label_rule_typed",
    "label_table",
    "label_token",
    "label_token_list",
    "labels",
    "len",
    "parent",
    "rule_index",
    "rule_info",
    "rule_name",
    "source_text",
    "start_token",
    "stop_token",
    "symbol",
    "syntax_errors",
    "to_string_tree",
    "token_by_type",
    "tokens_by_type",
    "try_from",
];

/// Reserved methods on `<ParserName>Client`.
const CLIENT_MEMBER_NAMES: &[&str] = &["bind", "bind_as", "grammar"];

/// Appends `_` to names in [`RUST_KEYWORDS`], so `type` becomes `type_`.
fn rust_identifier(name: &str) -> String {
    if RUST_KEYWORDS.contains(&name) {
        format!("{name}_")
    } else {
        name.to_owned()
    }
}

/// Appends `_` to names in [`RUST_KEYWORDS`] or [`TREE_MEMBER_NAMES`].
fn rust_member_identifier(name: &str) -> String {
    if RUST_KEYWORDS.contains(&name) || TREE_MEMBER_NAMES.contains(&name) {
        format!("{name}_")
    } else {
        name.to_owned()
    }
}

/// Appends `_` to names in [`RUST_KEYWORDS`] or [`CLIENT_MEMBER_NAMES`].
fn rust_client_method_identifier(name: &str) -> String {
    if RUST_KEYWORDS.contains(&name) || CLIENT_MEMBER_NAMES.contains(&name) {
        format!("{name}_")
    } else {
        name.to_owned()
    }
}

fn label_kind_variant(kind: ElementLabelKind) -> &'static str {
    match kind {
        ElementLabelKind::Token => "Token",
        ElementLabelKind::TokenList => "TokenList",
        ElementLabelKind::Rule => "Rule",
        ElementLabelKind::RuleList => "RuleList",
    }
}

/// The token constants of a recognizer: positive token types in declaration order.
fn token_constants(recognizer: &RecognizerModel) -> Vec<RustClientConstantModel> {
    recognizer
        .vocabulary
        .name_order
        .iter()
        .filter_map(|name| {
            let value = recognizer.vocabulary.by_name.get(name).copied()?;
            (value > 0).then(|| RustClientConstantModel {
                rust_name: rust_identifier(name),
                value,
            })
        })
        .collect()
}

fn check_unique_names(
    recognizer_name: &str,
    scope: &str,
    names: impl IntoIterator<Item = String>,
) -> Result<(), EmitError> {
    let mut seen = BTreeSet::new();
    for name in names {
        if !seen.insert(name.clone()) {
            return Err(EmitError::Unsupported(format!(
                "the Rust FFI client {scope} of {recognizer_name} defines {name} twice"
            )));
        }
    }
    Ok(())
}

/// Converts the ANTLR context getter declarations of one context struct into
/// typed Rust getters. Rejects intra-context method collisions.
fn build_getters(
    parser_name: &str,
    ctx: &StructDeclModel,
    rule_index_by_name: &BTreeMap<&str, usize>,
    token_type_by_name: &BTreeMap<String, i32>,
) -> Result<Vec<RustClientGetterModel>, EmitError> {
    let mut getters = Vec::new();
    let mut seen = BTreeSet::new();
    for decl in &ctx.getters {
        let (raw_name, list, kind) = match decl {
            DeclModel::ContextRuleGetterDecl { name, ctx_name, .. } => {
                let Some(&rule_index) = rule_index_by_name.get(name.as_str()) else {
                    continue;
                };
                (
                    name.as_str(),
                    false,
                    RustClientGetterKind::Rule {
                        rule_index,
                        target_ctx: ctx_name.clone(),
                    },
                )
            }
            DeclModel::ContextRuleListGetterDecl { name, ctx_name, .. } => {
                let Some(&rule_index) = rule_index_by_name.get(name.as_str()) else {
                    continue;
                };
                (
                    name.as_str(),
                    true,
                    RustClientGetterKind::Rule {
                        rule_index,
                        target_ctx: ctx_name.clone(),
                    },
                )
            }
            DeclModel::ContextTokenGetterDecl { name, .. } => {
                let Some(&token_type) = token_type_by_name.get(name) else {
                    continue;
                };
                (
                    name.as_str(),
                    false,
                    RustClientGetterKind::Token { token_type },
                )
            }
            DeclModel::ContextTokenListGetterDecl { name, .. } => {
                let Some(&token_type) = token_type_by_name.get(name) else {
                    continue;
                };
                (
                    name.as_str(),
                    true,
                    RustClientGetterKind::Token { token_type },
                )
            }
            _ => continue,
        };

        let rust_name = rust_member_identifier(raw_name);
        let iter_name = if list {
            rust_member_identifier(&format!("{raw_name}_iter"))
        } else {
            String::new()
        };
        let all_name = if list {
            rust_member_identifier(&format!("{raw_name}_all"))
        } else {
            String::new()
        };

        if !seen.insert(rust_name.clone()) {
            return Err(EmitError::Unsupported(format!(
                "context {} in the Rust FFI client of {parser_name} defines {rust_name} twice",
                ctx.name
            )));
        }
        if list {
            if !seen.insert(iter_name.clone()) {
                return Err(EmitError::Unsupported(format!(
                    "context {} in the Rust FFI client of {parser_name} defines {iter_name} twice",
                    ctx.name
                )));
            }
            if !seen.insert(all_name.clone()) {
                return Err(EmitError::Unsupported(format!(
                    "context {} in the Rust FFI client of {parser_name} defines {all_name} twice",
                    ctx.name
                )));
            }
        }

        getters.push(RustClientGetterModel {
            rust_name,
            iter_name,
            all_name,
            list,
            kind,
        });
    }
    Ok(getters)
}

/// Converts the element labels of one context struct into typed Rust label
/// methods. Rejects collisions against getters and other labels.
fn build_labels(
    parser_name: &str,
    ctx: &StructDeclModel,
    getters: &[RustClientGetterModel],
    rule_index_by_name: &BTreeMap<&str, usize>,
    ctx_name_by_rule: &BTreeMap<&str, &str>,
) -> Result<Vec<RustClientLabelModel>, EmitError> {
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for getter in getters {
        seen.insert(getter.rust_name.clone());
        if getter.list {
            seen.insert(getter.iter_name.clone());
            seen.insert(getter.all_name.clone());
        }
    }

    let mut labels = Vec::with_capacity(ctx.labels.len());
    for (index, label) in ctx.labels.iter().enumerate() {
        let rust_name = rust_member_identifier(&label.name);
        if !seen.insert(rust_name.clone()) {
            return Err(EmitError::Unsupported(format!(
                "context {} in the Rust FFI client of {parser_name} defines {rust_name} twice",
                ctx.name
            )));
        }
        let (target_rule_index, target_ctx) = match &label.target_rule {
            Some(rule) => {
                let &rule_idx = rule_index_by_name.get(rule.as_str()).ok_or_else(|| {
                    EmitError::Unsupported(format!(
                        "label {} of context {} refers to the unknown rule {rule}",
                        label.name, ctx.name
                    ))
                })?;
                let &target = ctx_name_by_rule.get(rule.as_str()).ok_or_else(|| {
                    EmitError::Unsupported(format!(
                        "label {} of context {} refers to the unknown rule {rule}",
                        label.name, ctx.name
                    ))
                })?;
                (Some(rule_idx), Some(target.to_owned()))
            }
            None => (None, None),
        };

        labels.push(RustClientLabelModel {
            name: label.name.clone(),
            rust_name,
            index,
            kind: label.kind,
            kind_variant: label_kind_variant(label.kind),
            target_rule_index,
            target_ctx,
        });
    }
    Ok(labels)
}

fn check_parser_module_names(
    parser_name: &str,
    client_name: &str,
    rules: &[RustClientRuleModel],
    tokens: &[RustClientConstantModel],
) -> Result<(), EmitError> {
    let value_names = std::iter::once("BUNDLE_NAME".to_owned())
        .chain(std::iter::once("EOF".to_owned()))
        .chain(std::iter::once("EXPECTED".to_owned()))
        .chain(tokens.iter().map(|token| token.rust_name.clone()))
        .chain(rules.iter().map(|rule| rule.rule_const_name.clone()));
    check_unique_names(parser_name, "module constants", value_names)?;

    let type_names = std::iter::once(client_name.to_owned())
        .chain(
            rules
                .iter()
                .filter(|rule| rule.entry)
                .map(|rule| rule.rule_marker_name.clone()),
        )
        .chain(rules.iter().flat_map(|rule| {
            let error_ctx = (!rule.error_ctx_name.is_empty()).then(|| rule.error_ctx_name.clone());
            std::iter::once(rule.ctx_name.clone())
                .chain(error_ctx)
                .chain(rule.alts.iter().map(|alt| alt.ctx_name.clone()))
        }));
    check_unique_names(parser_name, "module types", type_names)?;

    let client_methods = CLIENT_MEMBER_NAMES
        .iter()
        .map(|&name| name.to_owned())
        .chain(rules.iter().filter(|rule| rule.entry).flat_map(|rule| {
            [
                rule.entry_method_name.clone(),
                format!("{}_recovering", rule.entry_method_stem),
                format!("{}_bytes", rule.entry_method_stem),
                format!("{}_recovering_bytes", rule.entry_method_stem),
                format!("{}_owned", rule.entry_method_stem),
                format!("{}_recovering_owned", rule.entry_method_stem),
            ]
        }));
    check_unique_names(parser_name, "client methods", client_methods)?;

    for rule in rules {
        if !rule.alts.is_empty() {
            let variants = rule
                .alts
                .iter()
                .map(|alt| alt.variant_name.clone())
                .chain(std::iter::once("Error".to_owned()));
            check_unique_names(
                parser_name,
                &format!("enum {} variants", rule.ctx_name),
                variants,
            )?;
        }
    }

    Ok(())
}

/// Builds the model of `templates/ParserClient.rs.jinja`.
pub(crate) fn build_rust_parser_client_file_context(
    compiled: &CompiledParser,
    parser_context: &ParserFileContext,
) -> Result<RustClientFileContext, EmitError> {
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

    let mut has_entry_rules = false;
    let mut has_alts = false;
    let mut has_tokens = false;
    let mut has_rule_list_getters = false;
    let mut has_token_list_getters = false;
    let mut has_labels = false;
    let mut has_token_list_labels = false;
    let mut has_rule_list_labels = false;

    let mut inspect_members = |getters: &[RustClientGetterModel],
                               labels: &[RustClientLabelModel]| {
        for getter in getters {
            match getter.kind {
                RustClientGetterKind::Rule { .. } => {
                    if getter.list {
                        has_rule_list_getters = true;
                    }
                }
                RustClientGetterKind::Token { .. } => {
                    has_tokens = true;
                    if getter.list {
                        has_token_list_getters = true;
                    }
                }
            }
        }
        if !labels.is_empty() {
            has_labels = true;
        }
        for label in labels {
            match label.kind {
                ElementLabelKind::Token => {
                    has_tokens = true;
                }
                ElementLabelKind::TokenList => {
                    has_token_list_labels = true;
                }
                ElementLabelKind::Rule => {}
                ElementLabelKind::RuleList => {
                    has_rule_list_labels = true;
                }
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
        let labels = build_labels(
            &parser.name,
            &func.rule_ctx,
            &getters,
            &rule_index_by_name,
            &ctx_name_by_rule,
        )?;
        inspect_members(&getters, &labels);

        let mut alts = Vec::with_capacity(func.alt_label_ctxs.len());
        for (alt_index, alt_ctx) in func.alt_label_ctxs.iter().enumerate() {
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
                &rule_index_by_name,
                &ctx_name_by_rule,
            )?;
            inspect_members(&alt_getters, &alt_labels);
            let variant_stem = alt_ctx
                .name
                .strip_suffix("Context")
                .unwrap_or(&alt_ctx.name);
            alts.push(RustClientAltModel {
                label: alt_ctx.derived_from_name.clone(),
                index: alt_index,
                variant_name: rust_identifier(variant_stem),
                ctx_name: alt_ctx.name.clone(),
                getters: alt_getters,
                labels: alt_labels,
            });
        }

        let entry = func.args.is_empty() && func.modifiers.is_empty();
        if entry {
            has_entry_rules = true;
        }
        if !alts.is_empty() {
            has_alts = true;
        }

        let ctx_stem = func
            .rule_ctx
            .name
            .strip_suffix("Context")
            .unwrap_or(&func.rule_ctx.name);
        let error_ctx_name = if alts.is_empty() {
            String::new()
        } else {
            format!("{ctx_stem}ErrorContext")
        };

        rules.push(RustClientRuleModel {
            name: func.name.clone(),
            rule_const_name: format!("RULE_{}", func.name),
            entry_method_name: rust_client_method_identifier(&func.name),
            entry_method_stem: func.name.clone(),
            rule_marker_name: format!("{ctx_stem}Rule"),
            index: func.index,
            entry,
            ctx_name: func.rule_ctx.name.clone(),
            error_ctx_name,
            getters,
            labels,
            alts,
        });
    }

    let tokens = token_constants(recognizer);
    let client_name = format!("{}Client", parser.name);
    check_parser_module_names(&parser.name, &client_name, &rules, &tokens)?;

    Ok(RustClientFileContext {
        grammar_file_name: parser_context.file.grammar_file_name.clone(),
        grammar_name: parser_context.file.grammar_name.clone(),
        parser_name: parser.name.clone(),
        client_name,
        parser_module: parser.name.to_lowercase(),
        bundle_name: bundle_name(&parser.name),
        has_entry_rules,
        has_alts,
        has_tokens,
        has_rule_list_getters,
        has_token_list_getters,
        has_labels,
        has_token_list_labels,
        has_rule_list_labels,
        rules,
        tokens,
        symbolic_names: translate_symbolic_names(&recognizer.symbolic_names),
        literal_names: translate_literal_names(&recognizer.literal_names),
    })
}

/// Builds the model of `templates/LexerClient.rs.jinja`.
pub(crate) fn build_rust_lexer_client_file_context(
    compiled: &CompiledLexer,
    grammar_file_name: &str,
) -> Result<RustClientLexerFileContext, EmitError> {
    let recognizer = &compiled.semantic.recognizer;
    let tokens = token_constants(recognizer);

    let mut channels: Vec<(&String, i32)> = recognizer
        .channel_numbers
        .iter()
        .map(|(name, &number)| (name, number))
        .collect();
    channels.sort_by_key(|&(_, number)| number);
    let channels: Vec<RustClientConstantModel> = channels
        .into_iter()
        .map(|(name, value)| RustClientConstantModel {
            rust_name: rust_identifier(name),
            value,
        })
        .collect();

    let modes = recognizer
        .mode_names
        .iter()
        .enumerate()
        .map(|(index, name)| {
            let value = u32::try_from(index).map_err(|_| {
                EmitError::Unsupported(format!("lexer {} has too many modes", recognizer.name))
            })?;
            Ok(RustClientModeModel {
                rust_name: rust_identifier(name),
                value,
            })
        })
        .collect::<Result<Vec<_>, EmitError>>()?;

    let value_names = std::iter::once("BUNDLE_NAME".to_owned())
        .chain(std::iter::once("EOF".to_owned()))
        .chain(std::iter::once("EXPECTED".to_owned()))
        .chain(tokens.iter().map(|c| c.rust_name.clone()))
        .chain(channels.iter().map(|c| c.rust_name.clone()))
        .chain(modes.iter().map(|m| m.rust_name.clone()));
    check_unique_names(&recognizer.name, "module constants", value_names)?;

    let client_name = format!("{}Client", recognizer.name);
    Ok(RustClientLexerFileContext {
        grammar_file_name: grammar_file_name.to_owned(),
        lexer_name: recognizer.name.clone(),
        client_name,
        lexer_module: recognizer.name.to_lowercase(),
        bundle_name: lexer_bundle_name(&recognizer.name),
        tokens,
        channels,
        modes,
        symbolic_names: translate_symbolic_names(&recognizer.symbolic_names),
        literal_names: translate_literal_names(&recognizer.literal_names),
    })
}

#[cfg(test)]
mod tests {
    use super::{rust_client_method_identifier, rust_identifier, rust_member_identifier};

    #[test]
    fn rust_keywords_and_reserved_members_get_a_trailing_underscore() {
        assert_eq!(rust_identifier("type"), "type_");
        assert_eq!(rust_identifier("match"), "match_");
        assert_eq!(rust_identifier("from"), "from");
        assert_eq!(rust_identifier("csvFile"), "csvFile");
        assert_eq!(rust_member_identifier("kind"), "kind_");
        assert_eq!(rust_member_identifier("children"), "children_");
        assert_eq!(rust_member_identifier("as_tree"), "as_tree_");
        assert_eq!(rust_member_identifier("clone"), "clone_");
        assert_eq!(rust_member_identifier("into"), "into_");
        assert_eq!(rust_member_identifier("try_from"), "try_from_");
        assert_eq!(rust_member_identifier("type"), "type_");
        assert_eq!(rust_member_identifier("csvFile"), "csvFile");
        assert_eq!(rust_client_method_identifier("bind"), "bind_");
        assert_eq!(rust_client_method_identifier("grammar"), "grammar_");
        assert_eq!(rust_client_method_identifier("match"), "match_");
        assert_eq!(rust_client_method_identifier("from"), "from");
    }
}
