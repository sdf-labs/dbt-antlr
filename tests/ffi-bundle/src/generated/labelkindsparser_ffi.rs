// Generated from LabelKinds.g4 by dbt-antlr 0.16
//! The `LabelKinds` grammar for `dbt_antlr_runtime::ffi::export_grammars!`.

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

use super::labelkindslexer::{self, LabelKindsLexer};
use super::labelkindsparser::{self, LabelKindsParser, LabelKindsParserNode};

/// The `LabelKinds` grammar.
pub static GRAMMAR: Grammar = Grammar::new(
    "LabelKinds",
    &RULES,
    &LITERAL_NAMES,
    &SYMBOLIC_NAMES,
    parse,
    lex,
    string_tree,
);

static RULES: [AntlrRuleInfo; 8] = [
    AntlrRuleInfo::new("file", &[], &LABEL_TABLES_0, true),
    AntlrRuleInfo::new(
        "item",
        &[
            AntlrStr::new("assign"),
            AntlrStr::new("declare"),
            AntlrStr::new("signed"),
            AntlrStr::new("negated"),
            AntlrStr::new("invoke"),
            AntlrStr::new("optional"),
            AntlrStr::new("marked"),
            AntlrStr::new("wildcard"),
        ],
        &LABEL_TABLES_1,
        true,
    ),
    AntlrRuleInfo::new("expr", &[], &LABEL_TABLES_2, true),
    AntlrRuleInfo::new("atom", &[], &LABEL_TABLES_3, true),
    AntlrRuleInfo::new("typeRef", &[], &LABEL_TABLES_4, true),
    AntlrRuleInfo::new("call", &[], &LABEL_TABLES_5, false),
    AntlrRuleInfo::new("property", &[], &LABEL_TABLES_6, true),
    AntlrRuleInfo::new("wildcards", &[], &LABEL_TABLES_7, true),
];

/// The element labels of the contexts of rule `file`.
static LABEL_TABLES_0: [AntlrLabelTable; 1] = [
    AntlrLabelTable::new(&[
        AntlrLabelInfo::rule_list(
            "items",
            offset_of!(labelkindsparser::FileContextExt<'_, '_>, items),
            labelkindsparser::RULE_item,
            |ext: &labelkindsparser::FileContextExt<'_, '_>| &ext.items,
        ),
        AntlrLabelInfo::token(
            "end",
            offset_of!(labelkindsparser::FileContextExt<'_, '_>, end),
            |ext: &labelkindsparser::FileContextExt<'_, '_>| &ext.end,
        ),
    ]),
];

/// The element labels of the contexts of rule `item`.
static LABEL_TABLES_1: [AntlrLabelTable; 9] = [
    AntlrLabelTable::new(&[
        AntlrLabelInfo::token(
            "key",
            offset_of!(labelkindsparser::AssignContextExt<'_, '_>, key),
            |ext: &labelkindsparser::AssignContextExt<'_, '_>| &ext.key,
        ),
        AntlrLabelInfo::rule(
            "value",
            offset_of!(labelkindsparser::AssignContextExt<'_, '_>, value),
            labelkindsparser::RULE_expr,
            |ext: &labelkindsparser::AssignContextExt<'_, '_>| &ext.value,
        ),
    ]),
    AntlrLabelTable::new(&[
        AntlrLabelInfo::token_list(
            "names",
            offset_of!(labelkindsparser::DeclareContextExt<'_, '_>, names),
            |ext: &labelkindsparser::DeclareContextExt<'_, '_>| &ext.names,
        ),
        AntlrLabelInfo::rule(
            "type",
            offset_of!(labelkindsparser::DeclareContextExt<'_, '_>, type_),
            labelkindsparser::RULE_typeRef,
            |ext: &labelkindsparser::DeclareContextExt<'_, '_>| &ext.type_,
        ),
    ]),
    AntlrLabelTable::new(&[
        AntlrLabelInfo::token(
            "sign",
            offset_of!(labelkindsparser::SignedContextExt<'_, '_>, sign),
            |ext: &labelkindsparser::SignedContextExt<'_, '_>| &ext.sign,
        ),
        AntlrLabelInfo::token_list(
            "signs",
            offset_of!(labelkindsparser::SignedContextExt<'_, '_>, signs),
            |ext: &labelkindsparser::SignedContextExt<'_, '_>| &ext.signs,
        ),
        AntlrLabelInfo::rule(
            "start",
            offset_of!(labelkindsparser::SignedContextExt<'_, '_>, start),
            labelkindsparser::RULE_atom,
            |ext: &labelkindsparser::SignedContextExt<'_, '_>| &ext.start,
        ),
    ]),
    AntlrLabelTable::new(&[
        AntlrLabelInfo::token(
            "not",
            offset_of!(labelkindsparser::NegatedContextExt<'_, '_>, not),
            |ext: &labelkindsparser::NegatedContextExt<'_, '_>| &ext.not,
        ),
        AntlrLabelInfo::token_list(
            "rest",
            offset_of!(labelkindsparser::NegatedContextExt<'_, '_>, rest),
            |ext: &labelkindsparser::NegatedContextExt<'_, '_>| &ext.rest,
        ),
    ]),
    AntlrLabelTable::new(&[
        AntlrLabelInfo::rule(
            "callee",
            offset_of!(labelkindsparser::InvokeContextExt<'_, '_>, callee),
            labelkindsparser::RULE_call,
            |ext: &labelkindsparser::InvokeContextExt<'_, '_>| &ext.callee,
        ),
    ]),
    AntlrLabelTable::new(&[
        AntlrLabelInfo::token(
            "first",
            offset_of!(labelkindsparser::OptionalContextExt<'_, '_>, first),
            |ext: &labelkindsparser::OptionalContextExt<'_, '_>| &ext.first,
        ),
        AntlrLabelInfo::token(
            "second",
            offset_of!(labelkindsparser::OptionalContextExt<'_, '_>, second),
            |ext: &labelkindsparser::OptionalContextExt<'_, '_>| &ext.second,
        ),
    ]),
    AntlrLabelTable::new(&[
        AntlrLabelInfo::token_list(
            "marks",
            offset_of!(labelkindsparser::MarkedContextExt<'_, '_>, marks),
            |ext: &labelkindsparser::MarkedContextExt<'_, '_>| &ext.marks,
        ),
    ]),
    AntlrLabelTable::new(&[
        AntlrLabelInfo::rule(
            "wild",
            offset_of!(labelkindsparser::WildcardContextExt<'_, '_>, wild),
            labelkindsparser::RULE_wildcards,
            |ext: &labelkindsparser::WildcardContextExt<'_, '_>| &ext.wild,
        ),
    ]),
    AntlrLabelTable::EMPTY,
];

/// The element labels of the contexts of rule `expr`.
static LABEL_TABLES_2: [AntlrLabelTable; 1] = [
    AntlrLabelTable::new(&[
        AntlrLabelInfo::rule(
            "left",
            offset_of!(labelkindsparser::ExprContextExt<'_, '_>, left),
            labelkindsparser::RULE_expr,
            |ext: &labelkindsparser::ExprContextExt<'_, '_>| &ext.left,
        ),
        AntlrLabelInfo::rule_list(
            "operands",
            offset_of!(labelkindsparser::ExprContextExt<'_, '_>, operands),
            labelkindsparser::RULE_expr,
            |ext: &labelkindsparser::ExprContextExt<'_, '_>| &ext.operands,
        ),
        AntlrLabelInfo::rule(
            "value",
            offset_of!(labelkindsparser::ExprContextExt<'_, '_>, value),
            labelkindsparser::RULE_atom,
            |ext: &labelkindsparser::ExprContextExt<'_, '_>| &ext.value,
        ),
        AntlrLabelInfo::token(
            "op",
            offset_of!(labelkindsparser::ExprContextExt<'_, '_>, op),
            |ext: &labelkindsparser::ExprContextExt<'_, '_>| &ext.op,
        ),
        AntlrLabelInfo::rule(
            "right",
            offset_of!(labelkindsparser::ExprContextExt<'_, '_>, right),
            labelkindsparser::RULE_expr,
            |ext: &labelkindsparser::ExprContextExt<'_, '_>| &ext.right,
        ),
    ]),
];

/// The element labels of the contexts of rule `atom`.
static LABEL_TABLES_3: [AntlrLabelTable; 1] = [
    AntlrLabelTable::new(&[
        AntlrLabelInfo::rule(
            "inner",
            offset_of!(labelkindsparser::AtomContextExt<'_, '_>, inner),
            labelkindsparser::RULE_expr,
            |ext: &labelkindsparser::AtomContextExt<'_, '_>| &ext.inner,
        ),
    ]),
];

/// The element labels of the contexts of rule `typeRef`.
static LABEL_TABLES_4: [AntlrLabelTable; 1] = [
    AntlrLabelTable::EMPTY,
];

/// The element labels of the contexts of rule `call`.
static LABEL_TABLES_5: [AntlrLabelTable; 1] = [
    AntlrLabelTable::new(&[
        AntlrLabelInfo::token(
            "name",
            offset_of!(labelkindsparser::CallContextExt<'_, '_>, name),
            |ext: &labelkindsparser::CallContextExt<'_, '_>| &ext.name,
        ),
    ]),
];

/// The element labels of the contexts of rule `property`.
static LABEL_TABLES_6: [AntlrLabelTable; 1] = [
    AntlrLabelTable::EMPTY,
];

/// The element labels of the contexts of rule `wildcards`.
static LABEL_TABLES_7: [AntlrLabelTable; 1] = [
    AntlrLabelTable::new(&[
        AntlrLabelInfo::token(
            "head",
            offset_of!(labelkindsparser::WildcardsContextExt<'_, '_>, head),
            |ext: &labelkindsparser::WildcardsContextExt<'_, '_>| &ext.head,
        ),
        AntlrLabelInfo::token_list(
            "tail",
            offset_of!(labelkindsparser::WildcardsContextExt<'_, '_>, tail),
            |ext: &labelkindsparser::WildcardsContextExt<'_, '_>| &ext.tail,
        ),
    ]),
];

static LITERAL_NAMES: [AntlrStr; labelkindsparser::_LITERAL_NAMES.len()] =
    dbt_antlr_runtime::ffi::names(&labelkindsparser::_LITERAL_NAMES);

static SYMBOLIC_NAMES: [AntlrStr; labelkindsparser::_SYMBOLIC_NAMES.len()] =
    dbt_antlr_runtime::ffi::names(&labelkindsparser::_SYMBOLIC_NAMES);

fn parse<'a>(
    arena: &'a Arena,
    input: &'a str,
    rule_index: u32,
    errors: &ErrorCollector,
) -> Result<Option<ParseOutput>, ANTLRError> {
    let mut lexer = LabelKindsLexer::<_, CommonTokenFactory>::new(arena, InputStream::new(input));
    lexer.remove_error_listeners();
    lexer.add_error_listener(errors.lexer_listener());
    let mut parser = LabelKindsParser::new(arena, CommonTokenStream::new(lexer));
    parser.remove_error_listeners();
    parser.add_error_listener(errors.parser_listener());
    let root = match rule_index {
        0 => parser.file()?.as_node(),
        1 => parser.item()?.as_node(),
        2 => parser.expr()?.as_node(),
        3 => parser.atom()?.as_node(),
        4 => parser.typeRef()?.as_node(),
        6 => parser.property()?.as_node(),
        7 => parser.wildcards()?.as_node(),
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
    let lexer = LabelKindsLexer::<_, CommonTokenFactory>::new(arena, InputStream::new(input));
    dbt_antlr_runtime::ffi::lex_all(lexer, mode, labelkindslexer::modeNames.len(), errors)
}

/// # Safety
///
/// `node` must be a node of a live parse tree of this grammar.
unsafe fn string_tree(node: *const AntlrTreeNode) -> String {
    // SAFETY: The caller passes a node of a live parse tree of this grammar,
    // and `AntlrTreeNode` mirrors the layout of the tree nodes.
    let node = unsafe { &*node.cast::<LabelKindsParserNode<'_, '_>>() };
    dbt_antlr_runtime::trees::string_tree(node, &labelkindsparser::ruleNames)
}
