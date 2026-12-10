// Generated from Labels.g4 by dbt-antlr 0.17
//! The `Labels` grammar for `dbt_antlr_runtime::ffi::export_grammars!`.

use std::mem::offset_of;

use dbt_antlr_runtime::common_token_stream::CommonTokenStream;
use dbt_antlr_runtime::errors::ANTLRError;
use dbt_antlr_runtime::ffi::{
    AntlrLabelInfo, AntlrLabelTable, AntlrRuleInfo, AntlrStr, AntlrTreeNode, ErrorCollector,
    Grammar, LexOutput, ParseOutput,
};
use dbt_antlr_runtime::parser::Parser as _;
use dbt_antlr_runtime::token_factory::CommonTokenFactory;
use dbt_antlr_runtime::tree::NodeInner as _;
use dbt_antlr_runtime::{Arena, InputStream};

use super::labelslexer::{self, LabelsLexer};
use super::labelsparser::{self, LabelsParser, LabelsParserNode};

/// The `Labels` grammar.
pub static GRAMMAR: Grammar = Grammar::new(
    "Labels",
    &RULES,
    &LITERAL_NAMES,
    &SYMBOLIC_NAMES,
    parse,
    lex,
    string_tree,
);

static RULES: [AntlrRuleInfo; 3] = [
    AntlrRuleInfo::new("s", &[], &LABEL_TABLES_0, true),
    AntlrRuleInfo::new(
        "e",
        &[
            AntlrStr::new("add"),
            AntlrStr::new("parens"),
            AntlrStr::new("mult"),
            AntlrStr::new("dec"),
            AntlrStr::new("anID"),
            AntlrStr::new("anInt"),
            AntlrStr::new("inc"),
        ],
        &LABEL_TABLES_1,
        true,
    ),
    AntlrRuleInfo::new("blk", &[], &LABEL_TABLES_2, true),
];

/// The element labels of the contexts of rule `s`.
static LABEL_TABLES_0: [AntlrLabelTable; 1] = [
    AntlrLabelTable::new(&[
        AntlrLabelInfo::rule(
            "q",
            offset_of!(labelsparser::SContextExt<'_, '_>, q),
            labelsparser::RULE_e,
            |ext: &labelsparser::SContextExt<'_, '_>| &ext.q,
        ),
    ]),
];

/// The element labels of the contexts of rule `e`.
static LABEL_TABLES_1: [AntlrLabelTable; 8] = [
    AntlrLabelTable::new(&[
        AntlrLabelInfo::rule(
            "a",
            offset_of!(labelsparser::AddContextExt<'_, '_>, a),
            labelsparser::RULE_e,
            |ext: &labelsparser::AddContextExt<'_, '_>| &ext.a,
        ),
        AntlrLabelInfo::rule(
            "b",
            offset_of!(labelsparser::AddContextExt<'_, '_>, b),
            labelsparser::RULE_e,
            |ext: &labelsparser::AddContextExt<'_, '_>| &ext.b,
        ),
    ]),
    AntlrLabelTable::new(&[
        AntlrLabelInfo::rule(
            "x",
            offset_of!(labelsparser::ParensContextExt<'_, '_>, x),
            labelsparser::RULE_e,
            |ext: &labelsparser::ParensContextExt<'_, '_>| &ext.x,
        ),
    ]),
    AntlrLabelTable::new(&[
        AntlrLabelInfo::rule(
            "a",
            offset_of!(labelsparser::MultContextExt<'_, '_>, a),
            labelsparser::RULE_e,
            |ext: &labelsparser::MultContextExt<'_, '_>| &ext.a,
        ),
        AntlrLabelInfo::token(
            "op",
            offset_of!(labelsparser::MultContextExt<'_, '_>, op),
            |ext: &labelsparser::MultContextExt<'_, '_>| &ext.op,
        ),
        AntlrLabelInfo::rule(
            "b",
            offset_of!(labelsparser::MultContextExt<'_, '_>, b),
            labelsparser::RULE_e,
            |ext: &labelsparser::MultContextExt<'_, '_>| &ext.b,
        ),
    ]),
    AntlrLabelTable::new(&[
        AntlrLabelInfo::rule(
            "x",
            offset_of!(labelsparser::DecContextExt<'_, '_>, x),
            labelsparser::RULE_e,
            |ext: &labelsparser::DecContextExt<'_, '_>| &ext.x,
        ),
    ]),
    AntlrLabelTable::EMPTY,
    AntlrLabelTable::EMPTY,
    AntlrLabelTable::new(&[
        AntlrLabelInfo::rule(
            "x",
            offset_of!(labelsparser::IncContextExt<'_, '_>, x),
            labelsparser::RULE_e,
            |ext: &labelsparser::IncContextExt<'_, '_>| &ext.x,
        ),
    ]),
    AntlrLabelTable::EMPTY,
];

/// The element labels of the contexts of rule `blk`.
static LABEL_TABLES_2: [AntlrLabelTable; 1] = [
    AntlrLabelTable::EMPTY,
];

static LITERAL_NAMES: [AntlrStr; labelsparser::_LITERAL_NAMES.len()] =
    dbt_antlr_runtime::ffi::names(&labelsparser::_LITERAL_NAMES);

static SYMBOLIC_NAMES: [AntlrStr; labelsparser::_SYMBOLIC_NAMES.len()] =
    dbt_antlr_runtime::ffi::names(&labelsparser::_SYMBOLIC_NAMES);

fn parse<'a>(
    arena: &'a Arena,
    input: &'a str,
    rule_index: u32,
    errors: &ErrorCollector,
) -> Result<Option<ParseOutput>, ANTLRError> {
    let mut lexer = LabelsLexer::<_, CommonTokenFactory>::new(arena, InputStream::new(input));
    lexer.remove_error_listeners();
    lexer.add_error_listener(errors.lexer_listener());
    let mut parser = LabelsParser::new(arena, CommonTokenStream::new(lexer));
    parser.remove_error_listeners();
    parser.add_error_listener(errors.parser_listener());
    let root = match rule_index {
        0 => parser.s()?.as_node(),
        1 => parser.e()?.as_node(),
        2 => parser.blk()?.as_node(),
        _ => return Ok(None),
    };
    Ok(Some(ParseOutput::new(root)))
}

fn lex<'a>(
    arena: &'a Arena,
    input: &'a str,
    mode: u32,
    errors: &ErrorCollector,
) -> Result<Option<LexOutput>, ANTLRError> {
    let lexer = LabelsLexer::<_, CommonTokenFactory>::new(arena, InputStream::new(input));
    dbt_antlr_runtime::ffi::lex_all(lexer, mode, labelslexer::modeNames.len(), errors)
}

/// # Safety
///
/// `node` must be a node of a live parse tree of this grammar.
unsafe fn string_tree(node: *const AntlrTreeNode) -> String {
    // SAFETY: The caller passes a node of a live parse tree of this grammar,
    // and `AntlrTreeNode` mirrors the layout of the tree nodes.
    let node = unsafe { &*node.cast::<LabelsParserNode<'_, '_>>() };
    dbt_antlr_runtime::trees::string_tree(node, &labelsparser::ruleNames)
}
