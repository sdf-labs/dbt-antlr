// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Bo Lin
//! serde-serializable output model for the emission layer.
//!
//! There is one struct per generated file and per rule function. The fields
//! hold the data that the templates read, and they serialize in camelCase
//! (`lexer.name`, `lexer.escapedName`, `file.grammarFileName`, ...), so
//! template expressions read like attribute references.
//!
//! Where a region of the model is keyed by name (`tokens`, `actionFuncs`,
//! `sempredFuncs`), the structs hold a list of key/value pairs, which is
//! what minijinja iterates naturally. Heterogeneous model children (block
//! ops, choice alternatives, declarations) are internally-tagged enums that
//! the template's `Op`/`Getter` dispatcher macros select on the `kind` tag.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::optimization::StaticLexerTables;

/// Root render context: the formal arguments of the `LexerFile` template.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LexerFileContext {
    pub lexer_file: OutputFileModel,
    pub lexer: LexerModel,
    pub named_actions: NamedActionsModel,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputFileModel {
    /// Grammar file name as shown in the `fileHeader` comment: bare filename
    /// only, so the output is not dependent on the caller's working directory.
    pub grammar_file_name: String,
}

/// Named actions (`@header`, `@members`, ...) spliced into the output.
///
/// Fields are `None` when the grammar does not define the action; the
/// templates treat them as empty.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NamedActionsModel {
    pub header: Option<String>,
    pub init: Option<String>,
    pub fields: Option<String>,
    pub members: Option<String>,
    pub definitions: Option<String>,
    pub extend: Option<String>,
    /// Rule-level `@after` action (parser rule functions only).
    pub after: Option<String>,
}

/// The translated rule-level named actions (`@init`, `@after`) of one rule
/// function, as translated action chunks.
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleNamedActionsModel {
    pub init: Option<Vec<ActionChunkModel>>,
    pub after: Option<Vec<ActionChunkModel>>,
}

/// One token constant (`name -> token type`).
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenConstantModel {
    pub key: String,
    pub value: i32,
}

/// One numbered embedded action or sempred: an `index -> chunks` pair.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexedActionModel {
    pub index: usize,
    pub chunks: Vec<ActionChunkModel>,
}

/// The numbered embedded actions or sempredicates of one rule function.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleActionFunctionModel {
    pub name: String,
    pub escaped_name: String,
    pub ctx_type: String,
    pub rule_index: usize,
    /// Whether the grammar is a lexer grammar (`r.factory.g.lexer`).
    pub is_lexer: bool,
    pub actions: Vec<IndexedActionModel>,
}

/// Root render context: the formal arguments of the `ListenerFile` and
/// `BaseListenerFile` templates.
///
/// The `kind` tag selects the template: `BaseListenerFile` reuses the
/// `ListenerFile` model.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListenerFileContext {
    /// Template selector: `ListenerFile` or `BaseListenerFile`.
    pub kind: &'static str,
    pub file: ListenerFileModel,
    /// The grammar-level `@header` action body (scope-less only).
    pub header: Option<String>,
    pub named_actions: NamedActionsModel,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ListenerFileModel {
    pub grammar_file_name: String,
    pub grammar_name: String,
    /// Recognizer name, for example `CSVParser`.
    pub parser_name: String,
    /// The `listenerNames` set: rule names, or the alt labels for rules with
    /// alt-specific contexts, in a fixed deterministic order.
    pub listener_names: Vec<String>,
    /// The `listenerLabelRuleNames` map: alt label to its defining rule.
    pub listener_label_rule_names: BTreeMap<String, String>,
}

/// Root render context: the formal arguments of the `VisitorFile` and
/// `BaseVisitorFile` templates. The `kind` tag selects the template.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisitorFileContext {
    /// Template selector: `VisitorFile` or `BaseVisitorFile`.
    pub kind: &'static str,
    pub file: VisitorFileModel,
    /// The grammar-level `@header` action body (scope-less only).
    pub header: Option<String>,
    pub named_actions: NamedActionsModel,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VisitorFileModel {
    pub grammar_file_name: String,
    pub grammar_name: String,
    /// Recognizer name, for example `CSVParser`.
    pub parser_name: String,
    /// The `visitorNames` set (same construction as `listenerNames`).
    pub visitor_names: Vec<String>,
    /// The `visitorLabelRuleNames` map: alt label to its defining rule.
    pub visitor_label_rule_names: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SerializedAtnModel {
    pub serialized: Vec<u8>,
}

/// Static lexer DFA table payload of a `--static-lexer-dfa` lexer build.
///
/// `words` are materialized into the `_STATIC_LEXER_TABLE_*` fields; `omit_atn`
/// governs whether to elide the `_serializedATN`/`_ATN` fields entirely.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StaticLexerTablesModel {
    /// Word stream of the `static_dfa_build` format (version 1).
    pub words: Vec<u32>,
    /// Whether the generated lexer needs no ATN at runtime.
    pub omit_atn: bool,
}

impl StaticLexerTablesModel {
    pub(crate) fn from_pass(tables: &StaticLexerTables) -> Self {
        Self {
            words: tables.words.clone(),
            omit_atn: tables.omit_atn,
        }
    }
}

/// Compact binary parser ATN payload and optional static DFA tables.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParserAtnModel {
    /// Compact binary ATN bytes.
    pub serialized: Vec<u8>,
    /// Static parser DFA tables of a `--static-parser-dfa` build, `None` when
    /// the parser has no table.
    pub static_tables: Option<StaticParserTablesModel>,
}

/// Static parser DFA table payload of a `--static-parser-dfa` parser build.
///
/// Materialized through the emission templates as the `_STATIC_PARSER_TABLE_*`
/// statics, which the simulator manager attaches beside the ATN.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StaticParserTablesModel {
    /// The packed image words of the tables.
    pub words: Vec<u32>,
}

/// Root render context: the formal arguments of the `ParserFile` template.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParserFileContext {
    pub file: ParserFileModel,
    pub parser: ParserModel,
    pub named_actions: NamedActionsModel,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParserFileModel {
    pub grammar_file_name: String,
    /// Grammar name (e.g. `CSV`), used for the listener/visitor `use` lines and
    /// the `TreeWalker` name.
    pub grammar_name: String,
    pub gen_listener: bool,
    pub gen_visitor: bool,
}

/// One entry of the `rules` collection (`name` + `index`), rendered as the
/// `RULE_<name>` constants.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleRefModel {
    pub name: String,
    pub index: usize,
}

/// The parser recognizer model.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ParserModel {
    /// Recognizer name, for example `CSVParser`.
    pub name: String,
    pub grammar_name: String,
    pub grammar_file_name: String,
    pub tokens: Vec<TokenConstantModel>,
    pub rules: Vec<RuleRefModel>,
    pub rule_names: Vec<String>,
    pub literal_names: Vec<Option<String>>,
    pub symbolic_names: Vec<Option<String>>,
    pub funcs: Vec<RuleFunctionModel>,
    pub sempred_funcs: Vec<RuleActionFunctionModel>,
    pub atn: ParserAtnModel,
}

/// One parser rule function. When `left_recursive` is set, the template
/// renders the left-recursive variant instead.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleFunctionModel {
    pub name: String,
    pub escaped_name: String,
    pub modifiers: Vec<String>,
    pub ctx_type: String,
    pub index: usize,
    /// Discriminant of the rule context in the `NodeKind` enum.
    pub node_tag: u16,
    /// Rule start state number.
    pub start_state: i32,
    pub has_lookahead_block: bool,
    /// Whether the rule was rewritten for left recursion.
    pub left_recursive: bool,
    /// Whether a shared-descent group shares this rule: its function starts
    /// with the `resume_take` hook.
    pub resume_target: bool,
    /// Whether the rule function starts with `check_thread_stack!`.
    pub recursion_guard: bool,
    pub args: Vec<DeclModel>,
    pub locals: Vec<DeclModel>,
    pub code: Vec<SrcOpModel>,
    pub rule_ctx: StructDeclModel,
    pub alt_label_ctxs: Vec<StructDeclModel>,
    /// Rule-level named actions (`@init`, `@after`).
    pub named_actions: RuleNamedActionsModel,
    pub finally_action: Option<String>,
    pub postamble: Vec<SrcOpModel>,
    pub exceptions: Vec<String>,
}

/// One token of a lookahead set, rendered by the templates as
/// `<parser.grammarName>_<t.name>`.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TokenInfoModel {
    pub ttype: i32,
    pub name: String,
}

/// The `choice` attribute of the choice-block ops: the fields that the
/// templates read to predict and drive a decision.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChoiceModel {
    /// The `ast.atnState.stateNumber` of the block or EBNF root.
    pub state_number: i32,
    pub decision: i32,
    /// The alternative that exits the loop.
    pub exit_alt: i32,
    /// The state number of the block start.
    pub block_start_state_number: i32,
    /// The state number of the loop-back edge.
    pub loop_back_state_number: i32,
    /// Whether the EBNF root is greedy (`choice.ast.greedy`).
    pub greedy: bool,
    /// The lookahead set: one sorted token list per alternative. Empty for
    /// choices that are not LL(1).
    pub alt_look: Vec<Vec<TokenInfoModel>>,
    /// Whether the static table prediction can return no alternative and
    /// has to fall back to `adaptive_predict`.
    pub table_can_defer: bool,
    /// Whether the block syncs on a mismatch at `state_number`: the next
    /// tokens of that state do not include `TOKEN_EPSILON`, so the subrule
    /// cannot end the rule. The sync runs only on cold paths: a failed
    /// prediction, an LL(1) mismatch, or a loop exit on a token outside the
    /// loop follow set.
    pub sync: bool,
}

/// One shared-descent group of a `DescentAltBlock`.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DescentGroupModel {
    /// The virtual altnum for the group.
    pub virtual_alt: i32,
    /// The call-site states of the members' calls of the shared rule.
    pub call_sites: Vec<i32>,
    /// The number of leading tokens before the shared rule.
    pub prefix_len: usize,
    /// The shared rule name
    pub rule_name: String,
    /// The call expression of the shared rule: `_<name>(<neutral_state>)`, or
    /// `<name>_rec(<p>, <neutral_state>)` for a left-recursive rule.
    pub invoke: String,
    /// The tail arms.
    pub tails: Vec<DescentTailModel>,
    /// The member alternative that every other token selects.
    pub default_alt: i32,
    /// The alternative a fallback predicts under `--static-dfa-only`; `None`
    /// falls back to `adaptive_predict`.
    pub static_fallback: Option<i32>,
}

/// One tail arm of a shared-descent group.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DescentTailModel {
    pub alt: i32,
    pub tokens: Vec<TokenInfoModel>,
}

/// One bitset window of an inline test set.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BitsetModel {
    pub shift: i32,
    pub tokens: Vec<TokenInfoModel>,
    pub calculated: i64,
}

/// The `ctx` attribute of action chunks and op labels: only the
/// `escapedName` of the owning context struct is read by the templates
/// (`actionChunk.ctx.escapedName`).
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChunkContextModel {
    pub escaped_name: String,
}

impl ChunkContextModel {
    pub fn new(escaped_name: impl Into<String>) -> Self {
        Self {
            escaped_name: escaped_name.into(),
        }
    }
}

/// One label of a labeled op (`InvokeRule`, `MatchToken`, `MatchSet`,
/// `MatchNotSet`, `Wildcard`). Read by the `LabelsAssign` template
/// (`l.escapedName`, `l.ctx.escapedName`).
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpLabelModel {
    pub name: String,
    pub escaped_name: String,
    /// The context struct the label decl was routed to.
    pub ctx: ChunkContextModel,
}

/// The chunks of a translated embedded action.
///
/// The `kind` tag drives the template's `Chunk` dispatcher. Variant fields
/// serialize to camelCase for the template attribute references.
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind", rename_all_fields = "camelCase")]
pub enum ActionChunkModel {
    ActionText {
        ctx: ChunkContextModel,
        text: String,
    },
    ArgRef {
        ctx: ChunkContextModel,
        name: String,
        escaped_name: String,
    },
    LocalRef {
        ctx: ChunkContextModel,
        name: String,
        escaped_name: String,
    },
    RetValueRef {
        ctx: ChunkContextModel,
        name: String,
        escaped_name: String,
    },
    QRetValueRef {
        ctx: ChunkContextModel,
        /// The rule label of the qualified reference (`a.dict`).
        dict: String,
        name: String,
        escaped_name: String,
    },
    TokenRef {
        ctx: ChunkContextModel,
        name: String,
        escaped_name: String,
    },
    LabelRef {
        ctx: ChunkContextModel,
        name: String,
        escaped_name: String,
    },
    ListLabelRef {
        ctx: ChunkContextModel,
        name: String,
        escaped_name: String,
    },
    #[serde(rename = "TokenPropertyRef_text")]
    TokenPropertyRefText {
        ctx: ChunkContextModel,
        label: String,
    },
    #[serde(rename = "TokenPropertyRef_type")]
    TokenPropertyRefType {
        ctx: ChunkContextModel,
        label: String,
    },
    #[serde(rename = "TokenPropertyRef_line")]
    TokenPropertyRefLine {
        ctx: ChunkContextModel,
        label: String,
    },
    #[serde(rename = "TokenPropertyRef_pos")]
    TokenPropertyRefPos {
        ctx: ChunkContextModel,
        label: String,
    },
    #[serde(rename = "TokenPropertyRef_channel")]
    TokenPropertyRefChannel {
        ctx: ChunkContextModel,
        label: String,
    },
    #[serde(rename = "TokenPropertyRef_index")]
    TokenPropertyRefIndex {
        ctx: ChunkContextModel,
        label: String,
    },
    #[serde(rename = "TokenPropertyRef_int")]
    TokenPropertyRefInt {
        ctx: ChunkContextModel,
        label: String,
    },
    #[serde(rename = "RulePropertyRef_start")]
    RulePropertyRefStart {
        ctx: ChunkContextModel,
        label: String,
    },
    #[serde(rename = "RulePropertyRef_stop")]
    RulePropertyRefStop {
        ctx: ChunkContextModel,
        label: String,
    },
    #[serde(rename = "RulePropertyRef_text")]
    RulePropertyRefText {
        ctx: ChunkContextModel,
        label: String,
    },
    #[serde(rename = "RulePropertyRef_ctx")]
    RulePropertyRefCtx {
        ctx: ChunkContextModel,
        label: String,
    },
    #[serde(rename = "RulePropertyRef_parser")]
    RulePropertyRefParser {
        ctx: ChunkContextModel,
        label: String,
    },
    #[serde(rename = "ThisRulePropertyRef_start")]
    ThisRulePropertyRefStart { ctx: ChunkContextModel },
    #[serde(rename = "ThisRulePropertyRef_stop")]
    ThisRulePropertyRefStop { ctx: ChunkContextModel },
    #[serde(rename = "ThisRulePropertyRef_text")]
    ThisRulePropertyRefText { ctx: ChunkContextModel },
    #[serde(rename = "ThisRulePropertyRef_ctx")]
    ThisRulePropertyRefCtx { ctx: ChunkContextModel },
    #[serde(rename = "ThisRulePropertyRef_parser")]
    ThisRulePropertyRefParser { ctx: ChunkContextModel },
    SetAttr {
        ctx: ChunkContextModel,
        name: String,
        escaped_name: String,
        rhs_chunks: Vec<Self>,
    },
}

/// The ops of rule code blocks, alternatives, and choice preambles.
///
/// The `kind` tag drives the template's `Op` dispatcher. Variant fields
/// serialize to camelCase for the template attribute references
/// (`op.stateNumber`, `op.altLabel`, ...).
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind", rename_all_fields = "camelCase")]
pub enum SrcOpModel {
    CodeBlockForOuterMostAlt {
        /// The number of the outer-most alternative.
        alt_num: usize,
        /// The alt label of the outer-most alternative.
        alt_label: Option<String>,
        locals: Vec<DeclModel>,
        preamble: Vec<Self>,
        ops: Vec<Self>,
    },
    CodeBlockForAlt {
        locals: Vec<DeclModel>,
        preamble: Vec<Self>,
        ops: Vec<Self>,
    },
    LL1AltBlock {
        choice: ChoiceModel,
        preamble: Vec<Self>,
        alts: Vec<Self>,
        error: Box<Self>,
    },
    LL1OptionalBlock {
        choice: ChoiceModel,
        alts: Vec<Self>,
        error: Box<Self>,
        /// The test of the tokens after the skipped block, when the block
        /// syncs (`choice.sync`).
        follow_expr: Option<Box<Self>>,
    },
    LL1OptionalBlockSingleAlt {
        choice: ChoiceModel,
        expr: Box<Self>,
        alts: Vec<Self>,
        preamble: Vec<Self>,
        error: Box<Self>,
        /// The test of the tokens after the skipped block, when the block
        /// syncs (`choice.sync`).
        follow_expr: Option<Box<Self>>,
    },
    LL1StarBlockSingleAlt {
        choice: ChoiceModel,
        loop_expr: Box<Self>,
        alts: Vec<Self>,
        preamble: Vec<Self>,
        iteration: Vec<Self>,
        /// The test of the tokens after the loop, when the loop syncs
        /// (`choice.sync`).
        follow_expr: Option<Box<Self>>,
    },
    LL1PlusBlockSingleAlt {
        choice: ChoiceModel,
        loop_expr: Box<Self>,
        alts: Vec<Self>,
        preamble: Vec<Self>,
        iteration: Vec<Self>,
        /// The test of the tokens after the loop, when the loop syncs
        /// (`choice.sync`).
        follow_expr: Option<Box<Self>>,
        /// The test of the tokens that start the first iteration, when the
        /// block start syncs.
        starter_expr: Option<Box<Self>>,
    },
    AltBlock {
        choice: ChoiceModel,
        preamble: Vec<Self>,
        alts: Vec<Self>,
    },
    OptionalBlock {
        choice: ChoiceModel,
        alts: Vec<Self>,
    },
    StarBlock {
        choice: ChoiceModel,
        alts: Vec<Self>,
        iteration: Vec<Self>,
    },
    PlusBlock {
        choice: ChoiceModel,
        alts: Vec<Self>,
        error: Box<Self>,
        /// The test of the tokens that start the first iteration, when the
        /// block start syncs.
        starter_expr: Option<Box<Self>>,
    },
    /// A `(A | B | C)` block predicted from a static SLL DFA table.
    DFAAltBlock {
        choice: ChoiceModel,
        preamble: Vec<Self>,
        alts: Vec<Self>,
    },
    /// A `(A | B | C)` block predicted from a static SLL DFA table whose states
    /// can accept with the virtual alternative of a shared-descent group.
    DescentAltBlock {
        choice: ChoiceModel,
        preamble: Vec<Self>,
        alts: Vec<Self>,
        groups: Vec<DescentGroupModel>,
    },
    /// An optional `(...)?` block predicted from a static SLL DFA table.
    DFAOptionalBlock {
        choice: ChoiceModel,
        alts: Vec<Self>,
    },
    /// A `(...)*` loop predicted from a static SLL DFA table.
    DFAStarBlock {
        choice: ChoiceModel,
        alts: Vec<Self>,
        iteration: Vec<Self>,
    },
    /// A `(...)+` loop predicted from a static SLL DFA table.
    DFAPlusBlock {
        choice: ChoiceModel,
        alts: Vec<Self>,
        error: Box<Self>,
        /// The test of the tokens that start the first iteration, when the
        /// block start syncs.
        starter_expr: Option<Box<Self>>,
    },
    InvokeRule {
        name: String,
        escaped_name: String,
        state_number: i32,
        ctx_name: String,
        /// The precedence option: `Some` on references to left-recursive
        /// rules (`0` for external references), which renders the `_rec`
        /// suffix and the precedence argument.
        precedence: Option<u32>,
        labels: Vec<OpLabelModel>,
        /// The translated call arguments (`argExprsChunks`).
        arg_exprs_chunks: Vec<ActionChunkModel>,
    },
    MatchToken {
        state_number: i32,
        name: String,
        escaped_name: String,
        labels: Vec<OpLabelModel>,
    },
    /// The `AddToLabelList` op following an invoke/match op with a `+=`
    /// list label: pushes the op's first label value onto the list.
    AddToLabelList {
        label: OpLabelModel,
        /// The escaped name of the list label.
        list_name: String,
    },
    MatchSet {
        state_number: i32,
        var_name: String,
        labels: Vec<OpLabelModel>,
        expr: Box<Self>,
        capture: Box<Self>,
    },
    MatchNotSet {
        state_number: i32,
        var_name: String,
        labels: Vec<OpLabelModel>,
        expr: Box<Self>,
        capture: Box<Self>,
    },
    Wildcard {
        state_number: i32,
        labels: Vec<OpLabelModel>,
    },
    /// `Action`: an embedded action element, translated to chunks by the
    /// action translator (an empty `chunks` list renders as nothing, like
    /// the empty action the left-recursion transform prepends).
    Action {
        chunks: Vec<ActionChunkModel>,
    },
    TestSetInline {
        var_name: String,
        bitsets: Vec<BitsetModel>,
    },
    /// A test of a large token set with a bit table: bit `t + 1` holds the
    /// token type `t` (`token_set_contains` of the runtime).
    TestSetTable {
        var_name: String,
        /// The 64-bit words of the table as hexadecimal literals.
        words: Vec<String>,
    },
    ThrowNoViableAlt {
        state_number: i32,
    },
    SemPred {
        state_number: i32,
        /// The translated predicate expression (`chunks`).
        chunks: Vec<ActionChunkModel>,
        /// The predicate text as a target string literal (with quotes), used
        /// in the failure message.
        predicate: String,
        /// The translated `fail={...}` option (`failChunks`).
        fail_chunks: Option<Vec<ActionChunkModel>>,
        /// The `fail='...'` option as a target string literal (with quotes).
        msg: Option<String>,
    },
    /// The `recRuleSetStopToken` action injected into left-recursive rule
    /// code (and into the postamble of rules with `@after`/`@finally`).
    RecRuleSetStopToken,
    /// The `recRuleSetPrevCtx` action injected as the iteration op of a
    /// left-recursive rule's operator star block.
    RecRuleSetPrevCtx,
    /// The `recRuleAltStartAction` action injected at the start of each
    /// left-recursive operator alternative without an alt label; `label`
    /// is the label the original alternative put on the deleted leading
    /// recursive reference (`e1` in `e1=e '+' e2=e`), when any.
    RecRuleAltStartAction {
        rule_name: String,
        /// Capitalized rule name, without the `Context` suffix.
        ctx_name: String,
        label: Option<String>,
        is_list_label: bool,
    },
    /// The `recRuleLabeledAltStartAction` action injected at the start of
    /// each left-recursive operator alternative with an alt label; `label`
    /// is the label the original alternative put on the deleted leading
    /// recursive reference (`a` in `a=e op='*' b=e`), when any.
    RecRuleLabeledAltStartAction {
        rule_name: String,
        /// The alternative's alt label.
        current_alt_label: String,
        label: Option<String>,
        is_list_label: bool,
    },
    /// The `recRuleReplaceContext` action injected at the start of each
    /// labeled left-recursive primary alternative; `ctx_name` is the
    /// capitalized alt label without the `Context` suffix.
    RecRuleReplaceContext {
        ctx_name: String,
    },
    CaptureNextToken {
        var_name: String,
    },
    CaptureNextTokenType {
        var_name: String,
    },
}

/// The declarations of a context struct. `signature` marks the trait-method (no
/// body) variant of the context getters. Variant fields serialize to camelCase
/// for the template attribute references.
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind", rename_all_fields = "camelCase")]
pub enum DeclModel {
    TokenDecl {
        name: String,
        escaped_name: String,
    },
    TokenTypeDecl {
        name: String,
        escaped_name: String,
    },
    TokenListDecl {
        name: String,
        escaped_name: String,
    },
    RuleContextDecl {
        name: String,
        escaped_name: String,
        ctx_name: String,
    },
    RuleContextListDecl {
        name: String,
        escaped_name: String,
        ctx_name: String,
    },
    AttributeDecl {
        name: String,
        escaped_name: String,
        #[serde(rename = "type")]
        ty: String,
    },
    ContextTokenGetterDecl {
        name: String,
        signature: bool,
    },
    ContextTokenListGetterDecl {
        name: String,
        signature: bool,
    },
    ContextTokenListIndexedGetterDecl {
        name: String,
        signature: bool,
    },
    ContextRuleGetterDecl {
        name: String,
        escaped_name: String,
        ctx_name: String,
        signature: bool,
    },
    ContextRuleListGetterDecl {
        name: String,
        ctx_name: String,
        signature: bool,
    },
    ContextRuleListIndexedGetterDecl {
        name: String,
        escaped_name: String,
        ctx_name: String,
        signature: bool,
    },
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StructDeclModel {
    pub name: String,
    pub escaped_name: String,
    /// Rule name the context struct derives from (`csvFile`).
    pub derived_from_name: String,
    /// Whether the rule has alt-specific contexts (`-> label`).
    pub provide_copy_from: bool,
    pub attrs: Vec<DeclModel>,
    pub getters: Vec<DeclModel>,
    pub signatures: Vec<DeclModel>,
    pub ctor_attrs: Vec<DeclModel>,
    pub token_decls: Vec<DeclModel>,
    pub token_type_decls: Vec<DeclModel>,
    pub token_list_decls: Vec<DeclModel>,
    pub rule_context_decls: Vec<DeclModel>,
    pub rule_context_list_decls: Vec<DeclModel>,
    pub attribute_decls: Vec<DeclModel>,
    /// The element labels of the grammar (`x=e`, `xs+=e`) in `attrs`.
    pub labels: Vec<ElementLabelModel>,
}

/// An element label of the grammar: `x=e` or `xs+=e`.
///
/// A context struct can have more label fields than element labels. For
/// example, `xs+=e` also adds the field `e` for the last value, and `$ID` in
/// an action adds the field `ID`. These fields are not element labels.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ElementLabelModel {
    pub name: String,
    pub escaped_name: String,
    pub kind: ElementLabelKind,
    /// The rule that a rule label or a rule list label refers to.
    pub target_rule: Option<String>,
}

/// The kind of an [`ElementLabelModel`]. The serialized names are the names
/// of the `AntlrLabelInfo` constructors of `dbt_antlr_runtime::ffi`, and the
/// label kind names of the `dbt_antlr` Python package.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ElementLabelKind {
    Token,
    TokenList,
    Rule,
    RuleList,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LexerModel {
    /// Recognizer name, for example `CSVLexer`.
    pub name: String,
    pub grammar_name: String,
    pub grammar_file_name: String,
    /// Token constants with a positive token type, in declaration order.
    pub tokens: Vec<TokenConstantModel>,
    pub rule_names: Vec<String>,
    /// Fully translated Rust string literals (`"'\\r'"`), with the trailing
    /// `None`s trimmed.
    pub literal_names: Vec<Option<String>>,
    pub symbolic_names: Vec<Option<String>>,
    /// User-declared channel names (excludes the two built-in channels).
    pub channel_names: Vec<String>,
    pub modes: Vec<String>,
    pub action_funcs: Vec<RuleActionFunctionModel>,
    pub sempred_funcs: Vec<RuleActionFunctionModel>,
    /// ATN statics; `None` when `static_tables` omit the ATN entirely, which is
    /// the case when every mode fully resolves.
    pub atn: Option<SerializedAtnModel>,
    /// Static lexer DFA tables (`--static-lexer-dfa`); `None` with the flag off.
    pub static_tables: Option<StaticLexerTablesModel>,
}

/// Root render context of `templates/Ffi.rs.jinja` (`<parser>_ffi.rs` for
/// `dbt_antlr_runtime::ffi` bundles).
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FfiFileContext {
    pub grammar_file_name: String,
    /// Grammar name (`CSV`), as [`ParserFileModel::grammar_name`].
    pub grammar_name: String,
    /// Parser recognizer name, for example `CSVParser`.
    pub parser_name: String,
    /// Module of the parser, for example `csvparser`.
    pub parser_module: String,
    /// Lexer recognizer name, for example `CSVLexer`.
    pub lexer_name: String,
    /// Module of the lexer, for example `csvlexer`.
    pub lexer_module: String,
    pub rules: Vec<FfiRuleModel>,
    /// Whether a rule has an element label.
    pub has_element_labels: bool,
}

/// One parser rule of an [`FfiFileContext`].
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FfiRuleModel {
    /// The rule name as the grammar spells it.
    pub name: String,
    /// The Rust name of the rule method of the parser.
    pub rust_name: String,
    pub index: usize,
    /// Whether a parse can start at the rule (no arguments, no modifiers).
    pub entry: bool,
    /// The labels of the labeled alternatives, in `*ContextAll` variant
    /// order.
    pub alt_labels: Vec<String>,
    /// The element labels of each context struct: one table for each entry
    /// of `alt_labels`, then one table for the rule context struct.
    pub label_tables: Vec<FfiLabelTableModel>,
}

/// The element labels of one context struct of an [`FfiRuleModel`].
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FfiLabelTableModel {
    /// The extension struct of the context, for example `AddContextExt`.
    pub ext_name: String,
    pub labels: Vec<ElementLabelModel>,
}

/// Root render context of `templates/Parser.py.jinja` (`<name>_parser.py`
/// for the `dbt_antlr` Python package).
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PythonFileContext {
    pub grammar_file_name: String,
    /// Grammar name (`CSV`), as [`ParserFileModel::grammar_name`].
    pub grammar_name: String,
    /// Name of the grammar in `export_grammars!` (`csv`); the Python module is
    /// `<bundle_name>_parser.py`.
    pub bundle_name: String,
    pub has_list_getters: bool,
    /// Whether a getter or a label returns tokens.
    pub has_tokens: bool,
    /// Whether a context class has a label property.
    pub has_labels: bool,
    pub rules: Vec<PythonRuleModel>,
    pub tokens: Vec<PythonConstantModel>,
}

/// Root render context of `templates/Lexer.py.jinja` (`<name>_lexer.py` for
/// the `dbt_antlr` Python package).
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PythonLexerFileContext {
    pub grammar_file_name: String,
    /// The lexer name (`CSVLexer`, `KeywordsLexer`).
    pub lexer_name: String,
    /// Name of the grammar in `export_grammars!` (`csv`); the Python module is
    /// `<bundle_name>_lexer.py`.
    pub bundle_name: String,
    pub tokens: Vec<PythonConstantModel>,
    /// The channels in channel number order, from `DEFAULT_TOKEN_CHANNEL`.
    pub channels: Vec<PythonConstantModel>,
    /// The modes in mode index order, from `DEFAULT_MODE`.
    pub modes: Vec<PythonConstantModel>,
    /// The symbolic name of each token type, or `None`. The module checks
    /// them against the native grammar at import time.
    pub symbolic_names: Vec<Option<String>>,
}

/// One parser rule of a [`PythonFileContext`].
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PythonRuleModel {
    /// The rule name as the grammar spells it.
    pub name: String,
    /// The Python name of the entry function (`from` becomes `from_`).
    pub python_name: String,
    pub index: usize,
    /// Whether a parse can start at the rule (no arguments, no modifiers).
    pub entry: bool,
    /// The generated Python rule context class name (`CsvFileContext`).
    pub ctx_name: String,
    pub getters: Vec<PythonGetterModel>,
    /// The element labels of the rule context, in the order of its label
    /// table.
    pub labels: Vec<PythonLabelModel>,
    pub alts: Vec<PythonAltModel>,
}

/// One labeled alternative (`# label`) of a [`PythonRuleModel`].
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PythonAltModel {
    pub label: String,
    pub ctx_name: String,
    pub getters: Vec<PythonGetterModel>,
    /// The element labels of the alternative context, in the order of its
    /// label table.
    pub labels: Vec<PythonLabelModel>,
}

/// One element label property (`x=e`, `xs+=e`) on a Python context class.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PythonLabelModel {
    /// The label name as the grammar spells it.
    pub name: String,
    /// The property name (`not` becomes `not_`).
    pub python_name: String,
    /// The position of the label in the label table of its context.
    pub index: usize,
    pub kind: ElementLabelKind,
    /// The rule of a rule label or a rule list label.
    pub target_rule: Option<String>,
    /// The Python class of `target_rule` (`ExprContext`).
    pub target_ctx: Option<String>,
}

/// One typed child or token getter method on a Python context class.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PythonGetterModel {
    pub python_name: String,
    pub list: bool,
    #[serde(flatten)]
    pub kind: PythonGetterKind,
}

/// Target of a [`PythonGetterModel`].
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind", rename_all_fields = "camelCase")]
pub enum PythonGetterKind {
    Rule {
        rule_index: usize,
        target_ctx: String,
    },
    Token {
        token_type: i32,
    },
}

/// One module-level constant (a token type, a channel, or a mode) of a
/// [`PythonFileContext`] or a [`PythonLexerFileContext`].
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PythonConstantModel {
    pub python_name: String,
    pub value: i32,
}

/// Root render context of `templates/ParserClient.rs.jinja`
/// (`<parser>_client.rs` typed FFI client module).
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RustClientFileContext {
    pub grammar_file_name: String,
    /// Grammar name (`CSV`), as [`ParserFileModel::grammar_name`].
    pub grammar_name: String,
    /// The Rust parser recognizer name (`CSVParser`).
    pub parser_name: String,
    /// The generated client struct name (`CSVParserClient`).
    pub client_name: String,
    /// Lowercase file stem (`csvparser`); the module is `<parser_module>_client.rs`.
    pub parser_module: String,
    /// Name of the grammar in `export_grammars!` (`csv`).
    pub bundle_name: String,
    pub has_entry_rules: bool,
    pub has_alts: bool,
    pub has_tokens: bool,
    pub has_rule_list_getters: bool,
    pub has_token_list_getters: bool,
    pub has_labels: bool,
    pub has_token_list_labels: bool,
    pub has_rule_list_labels: bool,
    pub rules: Vec<RustClientRuleModel>,
    pub tokens: Vec<RustClientConstantModel>,
    /// Pre-formatted Rust string literals (`Some("...")` or `None`), matching
    /// `<parser>::_SYMBOLIC_NAMES`.
    pub symbolic_names: Vec<Option<String>>,
    /// Pre-formatted Rust string literals (`Some("...")` or `None`), matching
    /// `<parser>::_LITERAL_NAMES`.
    pub literal_names: Vec<Option<String>>,
}

/// Root render context of `templates/LexerClient.rs.jinja`
/// (`<lexer>_client.rs` typed FFI lexer client module).
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RustClientLexerFileContext {
    pub grammar_file_name: String,
    /// The lexer name (`CSVLexer`, `KeywordsLexer`).
    pub lexer_name: String,
    /// The generated client struct name (`CSVLexerClient`).
    pub client_name: String,
    /// Lowercase file stem (`csvlexer`); the module is `<lexer_module>_client.rs`.
    pub lexer_module: String,
    /// Name of the grammar in `export_grammars!` (`csv`).
    pub bundle_name: String,
    pub tokens: Vec<RustClientConstantModel>,
    /// Channels in channel number order, from `DEFAULT_TOKEN_CHANNEL`.
    pub channels: Vec<RustClientConstantModel>,
    /// Modes in mode index order, from `DEFAULT_MODE`.
    pub modes: Vec<RustClientModeModel>,
    /// Pre-formatted Rust string literals matching `<lexer>::_SYMBOLIC_NAMES`.
    pub symbolic_names: Vec<Option<String>>,
    /// Pre-formatted Rust string literals matching `<lexer>::_LITERAL_NAMES`.
    pub literal_names: Vec<Option<String>>,
}

/// One parser rule of a [`RustClientFileContext`].
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RustClientRuleModel {
    /// The rule name as the grammar spells it.
    pub name: String,
    /// The Rust constant name (`RULE_<name>`).
    pub rule_const_name: String,
    /// The escaped Rust entry method base name (`type` becomes `type_`).
    pub entry_method_name: String,
    /// The entry method stem for `_recovering`/`_bytes`/`_owned` suffixes.
    pub entry_method_stem: String,
    /// The zero-sized `TypedRule` marker struct name (`CsvFileRule`).
    pub rule_marker_name: String,
    pub index: usize,
    /// Whether a parse can start at the rule (no arguments, no modifiers).
    pub entry: bool,
    /// The generated rule context type name (`CsvFileContext`, `EContext`).
    pub ctx_name: String,
    /// The fallback error context type name for rules with `# alt` labels
    /// (`EErrorContext`), empty when `alts` is empty.
    pub error_ctx_name: String,
    pub getters: Vec<RustClientGetterModel>,
    /// The element labels of the rule context, in label-table order.
    pub labels: Vec<RustClientLabelModel>,
    pub alts: Vec<RustClientAltModel>,
}

/// One labeled alternative (`# label`) of a [`RustClientRuleModel`].
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RustClientAltModel {
    pub label: String,
    pub index: usize,
    /// The enum variant name inside the rule context enum (`Add`).
    pub variant_name: String,
    /// The generated alternative context struct name (`AddContext`).
    pub ctx_name: String,
    pub getters: Vec<RustClientGetterModel>,
    /// The element labels of the alternative context, in label-table order.
    pub labels: Vec<RustClientLabelModel>,
}

/// One element label accessor (`x=e`, `xs+=e`) on a typed Rust context.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RustClientLabelModel {
    /// The label name as the grammar spells it.
    pub name: String,
    /// The escaped Rust method name (`type` becomes `type_`).
    pub rust_name: String,
    /// The position of the label in the label table of its context.
    pub index: usize,
    pub kind: ElementLabelKind,
    /// Variant name of `dbt_antlr_runtime::ffi::client::LabelKind`.
    pub kind_variant: &'static str,
    /// The target rule index for rule and rule-list labels.
    pub target_rule_index: Option<usize>,
    /// The Rust context type of `target_rule` (`ExprContext`).
    pub target_ctx: Option<String>,
}

/// One typed child or token getter on a Rust context struct.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RustClientGetterModel {
    /// The escaped Rust method name (`row`, `TEXT`, `type_`).
    pub rust_name: String,
    /// The `_iter` method name when `list` is true (`row_iter`, `ID_iter`).
    pub iter_name: String,
    /// The `_all` method name when `list` is true (`row_all`, `ID_all`).
    pub all_name: String,
    pub list: bool,
    #[serde(flatten)]
    pub kind: RustClientGetterKind,
}

/// Target of a [`RustClientGetterModel`].
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "kind", rename_all_fields = "camelCase")]
pub enum RustClientGetterKind {
    Rule {
        rule_index: usize,
        target_ctx: String,
    },
    Token {
        token_type: i32,
    },
}

/// One `i32` module-level constant (a token type or a channel).
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RustClientConstantModel {
    pub rust_name: String,
    pub value: i32,
}

/// One `u32` module-level lexer mode constant.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RustClientModeModel {
    pub rust_name: String,
    pub value: u32,
}
