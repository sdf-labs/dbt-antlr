// Generated from CSV.g4 by dbt-antlr 0.15
//! The `CSV` grammar for `dbt_antlr_runtime::ffi::export_grammars!`.

use dbt_antlr_runtime::common_token_stream::CommonTokenStream;
use dbt_antlr_runtime::errors::ANTLRError;
use dbt_antlr_runtime::ffi::{
    AntlrLabelTable, AntlrRuleInfo, AntlrStr, AntlrTreeNode, ErrorCollector, Grammar, LexOutput,
    ParseOutput,
};
use dbt_antlr_runtime::parser::Parser as _;
use dbt_antlr_runtime::token_factory::CommonTokenFactory;
use dbt_antlr_runtime::tree::NodeInner as _;
use dbt_antlr_runtime::{Arena, InputStream};

use super::csvlexer::{self, CSVLexer};
use super::csvparser::{self, CSVParser, CSVParserNode};

/// The `CSV` grammar.
pub static GRAMMAR: Grammar = Grammar::new(
    "CSV",
    &RULES,
    &LITERAL_NAMES,
    &SYMBOLIC_NAMES,
    parse,
    lex,
    string_tree,
);

static RULES: [AntlrRuleInfo; 4] = [
    AntlrRuleInfo::new("csvFile", &[], &LABEL_TABLES_0, true),
    AntlrRuleInfo::new("hdr", &[], &LABEL_TABLES_1, true),
    AntlrRuleInfo::new("row", &[], &LABEL_TABLES_2, true),
    AntlrRuleInfo::new("field", &[], &LABEL_TABLES_3, true),
];

/// The element labels of the contexts of rule `csvFile`.
static LABEL_TABLES_0: [AntlrLabelTable; 1] = [
    AntlrLabelTable::EMPTY,
];

/// The element labels of the contexts of rule `hdr`.
static LABEL_TABLES_1: [AntlrLabelTable; 1] = [
    AntlrLabelTable::EMPTY,
];

/// The element labels of the contexts of rule `row`.
static LABEL_TABLES_2: [AntlrLabelTable; 1] = [
    AntlrLabelTable::EMPTY,
];

/// The element labels of the contexts of rule `field`.
static LABEL_TABLES_3: [AntlrLabelTable; 1] = [
    AntlrLabelTable::EMPTY,
];

static LITERAL_NAMES: [AntlrStr; csvparser::_LITERAL_NAMES.len()] =
    dbt_antlr_runtime::ffi::names(&csvparser::_LITERAL_NAMES);

static SYMBOLIC_NAMES: [AntlrStr; csvparser::_SYMBOLIC_NAMES.len()] =
    dbt_antlr_runtime::ffi::names(&csvparser::_SYMBOLIC_NAMES);

fn parse<'a>(
    arena: &'a Arena,
    input: &'a str,
    rule_index: u32,
    errors: &ErrorCollector,
) -> Result<Option<ParseOutput>, ANTLRError> {
    let mut lexer = CSVLexer::<_, CommonTokenFactory>::new(arena, InputStream::new(input));
    lexer.remove_error_listeners();
    lexer.add_error_listener(errors.lexer_listener());
    let mut parser = CSVParser::new(arena, CommonTokenStream::new(lexer));
    parser.remove_error_listeners();
    parser.add_error_listener(errors.parser_listener());
    let root = match rule_index {
        0 => parser.csvFile()?.as_node(),
        1 => parser.hdr()?.as_node(),
        2 => parser.row()?.as_node(),
        3 => parser.field()?.as_node(),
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
    let lexer = CSVLexer::<_, CommonTokenFactory>::new(arena, InputStream::new(input));
    dbt_antlr_runtime::ffi::lex_all(lexer, mode, csvlexer::modeNames.len(), errors)
}

/// # Safety
///
/// `node` must be a node of a live parse tree of this grammar.
unsafe fn string_tree(node: *const AntlrTreeNode) -> String {
    // SAFETY: The caller passes a node of a live parse tree of this grammar,
    // and `AntlrTreeNode` mirrors the layout of the tree nodes.
    let node = unsafe { &*node.cast::<CSVParserNode<'_, '_>>() };
    dbt_antlr_runtime::trees::string_tree(node, &csvparser::ruleNames)
}
