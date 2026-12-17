// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Bo Lin
//! Read-only grammar inspection API for downstream tooling.
//!
//! [`inspect_grammar`] compiles one `.g4` grammar (with any `tokenVocab` or
//! imported grammar dependencies) and returns its authored parser EBNF model
//! together with the paired [`ParserModel`](crate::emission::model::ParserModel).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::emission::model::ParserModel;
use crate::emission::{build_parser_model, compile_grammar_with};
use crate::error::{Diagnostic, EmitError};
use crate::grammar::atn::CompiledParser;
use crate::grammar::frontend::{SourceId, SourceSpan as RawSourceSpan};
use crate::grammar::model::{
    Alternative as RawAlternative, Block as RawBlock, Element as RawElement,
    ElementKind as RawElementKind, Label as RawLabel, LabelKind as RawLabelKind,
    LeftRecursiveAlternativeKind as RawLeftRecursiveAlternativeKind, Quantifier as RawQuantifier,
    Rule as RawRule, SetElement as RawSetElement, Terminal as RawTerminal, TokenSymbol, Vocabulary,
};
use crate::grammar::source::SourceSet;
use crate::optimization::OptimizationPlan;

const EOF_TOKEN_TYPE: i32 = -1;

/// Half-open UTF-8 byte range inside one source file in [`InspectedGrammar::sources`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SourceSpan {
    /// Index into [`InspectedGrammar::sources`].
    pub source_index: usize,
    /// Inclusive UTF-8 start byte offset.
    pub start: usize,
    /// Exclusive UTF-8 end byte offset.
    pub end: usize,
}

/// One loaded `.g4` source file referenced by [`SourceSpan`] values.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SourceFileInfo {
    /// Path as passed to the compiler or resolved relative to the root grammar.
    pub logical_path: PathBuf,
    /// Canonical filesystem path.
    pub canonical_path: PathBuf,
    /// Full UTF-8 source text.
    pub text: String,
}

/// One token in a parser vocabulary.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TokenInfo {
    /// ANTLR token type ID (`1..=max_token_type`).
    pub number: i32,
    /// Symbolic token name when defined (for example `SELECT`).
    pub name: Option<String>,
    /// Literal token text when defined (for example `'+'`).
    pub literal: Option<String>,
}

/// Role of an authored alternative inside a left-recursive parser rule.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LeftRecursiveAlternativeKind {
    /// Non-recursive primary alternative.
    Primary,
    /// Prefix alternative that ends with a direct self-call.
    Prefix,
    /// Binary operator alternative that starts and ends with a direct self-call.
    Binary,
    /// Postfix alternative that starts with a direct self-call.
    Suffix,
}

/// EBNF quantifier attached to a parser element.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Quantifier {
    /// Matches exactly once.
    One,
    /// Matches zero or one time (`?` or `??`).
    Optional { greedy: bool },
    /// Matches zero or more times (`*` or `*?`).
    ZeroOrMore { greedy: bool },
    /// Matches one or more times (`+` or `+?`).
    OneOrMore { greedy: bool },
}

/// Binding kind of an ANTLR element label (`x=e` or `xs+=e`).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LabelKind {
    /// Single-element label (`=`).
    Single,
    /// List-accumulating label (`+=`).
    List,
}

/// Element label attached to an EBNF element.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Label {
    /// Label identifier.
    pub name: String,
    /// Single or list label kind.
    pub kind: LabelKind,
    /// Source span of the label.
    pub span: SourceSpan,
}

/// Resolved terminal token reference inside a parser rule.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TerminalRef {
    /// Resolved ANTLR token type ID (`-1` for `EOF`).
    pub token_type: i32,
    /// Symbolic token name when defined.
    pub name: Option<String>,
    /// Literal token text when defined.
    pub literal: Option<String>,
}

/// Resolved parser rule invocation inside an alternative.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuleCallRef {
    /// Target parser rule name.
    pub name: String,
    /// Index of the target rule in [`InspectedParser::rules`].
    pub rule_index: usize,
}

/// One member of a parser token set (`A | B` or `~(A | B)`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SetTokenRef {
    /// Resolved token reference.
    pub token: TerminalRef,
    /// Source span of this set member.
    pub span: SourceSpan,
}

/// Parenthesized inline EBNF block `(alt1 | alt2 | ...)`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Block {
    /// Alternatives inside the block in source order.
    pub alternatives: Vec<Alternative>,
    /// Source span of the block.
    pub span: SourceSpan,
}

/// Semantic kind of one parser EBNF element.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ElementKind {
    /// Single token or literal terminal.
    Terminal(TerminalRef),
    /// Any single token (`.`).
    Wildcard,
    /// End-of-file token (`EOF`).
    Eof,
    /// Call to another parser rule.
    RuleCall(RuleCallRef),
    /// Token set (`(A | B)` reduced to a set, or negated `~(A | B)`).
    Set {
        /// Whether the set is negated (`~`).
        inverted: bool,
        /// Tokens listed in the set.
        tokens: Vec<SetTokenRef>,
    },
    /// Parenthesized inline subrule block.
    Block(Block),
    /// Embedded target action (`{ ... }`).
    Action,
    /// Semantic or precedence predicate (`{ ... }?`).
    Predicate,
    /// Empty alternative placeholder.
    Epsilon,
}

/// One element inside a parser alternative.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Element {
    /// Element kind.
    pub kind: ElementKind,
    /// EBNF quantifier (`One`, `?`, `*`, `+`).
    pub quantifier: Quantifier,
    /// Optional element label (`x=` or `xs+=`).
    pub label: Option<Label>,
    /// Source span of the element.
    pub span: SourceSpan,
}

/// One alternative of a parser rule or inline block.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Alternative {
    /// Optional `#altLabel` name.
    pub label: Option<String>,
    /// Source span of the `#altLabel` name when present.
    pub label_span: Option<SourceSpan>,
    /// Left-recursive role when this alternative belongs to a left-recursive rule.
    pub left_recursive_kind: Option<LeftRecursiveAlternativeKind>,
    /// Elements in left-to-right source order.
    pub elements: Vec<Element>,
    /// Source span of the alternative.
    pub span: SourceSpan,
}

/// One parser rule with its authored EBNF alternatives.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParserRule {
    /// Zero-based rule index matching [`ParserModel::rule_names`] and [`ParserModel::funcs`].
    pub index: usize,
    /// Rule name.
    pub name: String,
    /// Source span of the rule name.
    pub name_span: SourceSpan,
    /// Source span of the full rule definition.
    pub span: SourceSpan,
    /// Whether this rule was rewritten for immediate left recursion.
    pub left_recursive: bool,
    /// Authored outer alternatives in source order (before left-recursion rewriting).
    pub alternatives: Vec<Alternative>,
}

/// Compiled schema and emission model for one parser grammar root.
#[derive(Clone, Debug)]
pub struct InspectedParser {
    /// Recognizer name (for example `SnowflakeParser`).
    pub name: String,
    /// Emitted parser output model matching the generated Rust recognizer.
    pub model: ParserModel,
    /// Token vocabulary in token-number order.
    pub tokens: Vec<TokenInfo>,
    /// Parser rules in `rule_index` order (`0..rules.len()`).
    pub rules: Vec<ParserRule>,
}

/// Result of [`inspect_grammar`].
#[derive(Clone, Debug)]
pub struct InspectedGrammar {
    /// Canonical paths of all grammar and `.tokens` inputs read during compilation.
    pub input_paths: Vec<PathBuf>,
    /// Loaded `.g4` source files indexed by [`SourceSpan::source_index`].
    pub sources: Vec<SourceFileInfo>,
    /// Compiled parser roots in load order.
    pub parsers: Vec<InspectedParser>,
    /// Non-fatal compiler diagnostics (for example warnings).
    pub diagnostics: Vec<Diagnostic>,
}

/// Compiles `grammar_path` and returns a read-only view of its parser EBNF
/// rules, token vocabularies, source files, and [`ParserModel`] outputs.
///
/// Split parser grammars with `options { tokenVocab = ...; }` load their lexer
/// or `.tokens` vocabulary automatically from `grammar_path`'s directory and
/// `library_dirs`.
///
/// # Errors
///
/// Returns [`EmitError::Compile`] when the grammar fails to compile and
/// [`EmitError::Unsupported`] when the parser model cannot be built.
pub fn inspect_grammar(
    grammar_path: &Path,
    library_dirs: &[PathBuf],
) -> Result<InspectedGrammar, EmitError> {
    let compilation =
        compile_grammar_with(grammar_path, library_dirs, &OptimizationPlan::default())?;
    let diagnostics = crate::compile_error::non_fatal_diagnostics(&compilation);
    let input_paths = compilation
        .input_paths()
        .map(Path::to_path_buf)
        .collect::<Vec<_>>();
    let (sources, source_indices) = collect_sources(&compilation.sources);

    let mut parsers = Vec::new();
    for root in &compilation.roots {
        let Some(parser_id) = root.parser else {
            continue;
        };
        let compiled = &compilation.parsers[&parser_id];
        let model = build_parser_model(compiled, &compilation.sources, grammar_path)?;
        parsers.push(build_inspected_parser(compiled, model, &source_indices));
    }

    Ok(InspectedGrammar {
        input_paths,
        sources,
        parsers,
        diagnostics,
    })
}

fn collect_sources(sources: &SourceSet) -> (Vec<SourceFileInfo>, BTreeMap<SourceId, usize>) {
    let mut infos = Vec::new();
    let mut indices = BTreeMap::new();
    for file in sources.iter() {
        let id = file.id();
        let canonical_path = sources
            .canonical_path(id)
            .map_or_else(|| file.logical_path().to_path_buf(), Path::to_path_buf);
        let index = infos.len();
        indices.insert(id, index);
        infos.push(SourceFileInfo {
            logical_path: file.logical_path().to_path_buf(),
            canonical_path,
            text: file.text().to_owned(),
        });
    }
    (infos, indices)
}

struct ParserInspector<'a> {
    vocabulary: &'a Vocabulary,
    tokens_by_number: BTreeMap<i32, &'a TokenSymbol>,
    rule_indices: BTreeMap<&'a str, usize>,
    source_indices: &'a BTreeMap<SourceId, usize>,
}

impl<'a> ParserInspector<'a> {
    fn new(compiled: &'a CompiledParser, source_indices: &'a BTreeMap<SourceId, usize>) -> Self {
        let vocabulary = &compiled.semantic.recognizer.vocabulary;
        let tokens_by_number = vocabulary
            .tokens
            .iter()
            .map(|token| (token.number, token))
            .collect();
        let rule_indices = compiled
            .semantic
            .recognizer
            .rule_names
            .iter()
            .enumerate()
            .map(|(index, name)| (name.as_str(), index))
            .collect();
        Self {
            vocabulary,
            tokens_by_number,
            rule_indices,
            source_indices,
        }
    }

    fn convert_span(&self, span: &RawSourceSpan) -> SourceSpan {
        let source_index = self
            .source_indices
            .get(&span.source)
            .copied()
            .unwrap_or_else(|| span.source.index());
        SourceSpan {
            source_index,
            start: span.bytes.start as usize,
            end: span.bytes.end as usize,
        }
    }

    fn convert_rule(&self, index: usize, rule: &RawRule) -> ParserRule {
        let (raw_alternatives, lr_kinds) = match &rule.left_recursion {
            Some(info) => (
                info.original_alternatives.as_slice(),
                Some(&info.alternative_kinds),
            ),
            None => (rule.block.alternatives.as_slice(), None),
        };
        let alternatives = raw_alternatives
            .iter()
            .map(|alt| {
                let lr_kind = lr_kinds
                    .and_then(|kinds| kinds.get(&alt.id).copied())
                    .map(convert_lr_kind);
                self.convert_alternative(alt, lr_kind)
            })
            .collect();
        ParserRule {
            index,
            name: rule.name.clone(),
            name_span: self.convert_span(&rule.name_span),
            span: self.convert_span(&rule.span),
            left_recursive: rule.left_recursion.is_some(),
            alternatives,
        }
    }

    fn convert_alternative(
        &self,
        alt: &RawAlternative,
        left_recursive_kind: Option<LeftRecursiveAlternativeKind>,
    ) -> Alternative {
        Alternative {
            label: alt.label.as_ref().map(|authored| authored.value.clone()),
            label_span: alt
                .label
                .as_ref()
                .map(|authored| self.convert_span(&authored.span)),
            left_recursive_kind,
            elements: alt
                .elements
                .iter()
                .map(|element| self.convert_element(element))
                .collect(),
            span: self.convert_span(&alt.span),
        }
    }

    fn convert_block(&self, block: &RawBlock) -> Block {
        Block {
            alternatives: block
                .alternatives
                .iter()
                .map(|alt| self.convert_alternative(alt, None))
                .collect(),
            span: self.convert_span(&block.span),
        }
    }

    fn convert_element(&self, element: &RawElement) -> Element {
        let kind = match &element.kind {
            RawElementKind::Terminal(terminal) => self.convert_terminal_element(terminal),
            RawElementKind::RuleCall(call) => {
                let rule_index = self
                    .rule_indices
                    .get(call.name.as_str())
                    .copied()
                    .unwrap_or(0);
                ElementKind::RuleCall(RuleCallRef {
                    name: call.name.clone(),
                    rule_index,
                })
            }
            RawElementKind::Set { inverted, elements } => {
                let tokens = elements
                    .iter()
                    .filter_map(|member| match member {
                        RawSetElement::Terminal { value, span, .. } => {
                            self.resolve_terminal(value).map(|token| SetTokenRef {
                                token,
                                span: self.convert_span(span),
                            })
                        }
                        RawSetElement::Range { .. } => None,
                    })
                    .collect();
                ElementKind::Set {
                    inverted: *inverted,
                    tokens,
                }
            }
            RawElementKind::Block(block) => ElementKind::Block(self.convert_block(block)),
            RawElementKind::Action { .. } => ElementKind::Action,
            RawElementKind::Predicate { .. } => ElementKind::Predicate,
            RawElementKind::Epsilon | RawElementKind::Range(..) => ElementKind::Epsilon,
        };
        Element {
            kind,
            quantifier: convert_quantifier(element.quantifier),
            label: element
                .label
                .as_ref()
                .map(|label| self.convert_label(label)),
            span: self.convert_span(&element.span),
        }
    }

    fn convert_terminal_element(&self, terminal: &RawTerminal) -> ElementKind {
        match terminal {
            RawTerminal::Wildcard => ElementKind::Wildcard,
            RawTerminal::Eof => ElementKind::Eof,
            RawTerminal::Token(_) | RawTerminal::Literal(_) => {
                match self.resolve_terminal(terminal) {
                    Some(token) => ElementKind::Terminal(token),
                    None => ElementKind::Wildcard,
                }
            }
            RawTerminal::LexerCharSet(_) => ElementKind::Wildcard,
        }
    }

    fn resolve_terminal(&self, terminal: &RawTerminal) -> Option<TerminalRef> {
        let token_type = match terminal {
            RawTerminal::Token(name) => self.vocabulary.by_name.get(name).copied()?,
            RawTerminal::Literal(literal) => self.vocabulary.by_literal.get(literal).copied()?,
            RawTerminal::Eof => {
                return Some(TerminalRef {
                    token_type: EOF_TOKEN_TYPE,
                    name: Some("EOF".to_owned()),
                    literal: None,
                });
            }
            RawTerminal::Wildcard | RawTerminal::LexerCharSet(_) => return None,
        };
        let (name, literal) = self.tokens_by_number.get(&token_type).map_or_else(
            || match terminal {
                RawTerminal::Token(name) => (Some(name.clone()), None),
                RawTerminal::Literal(literal) => (None, Some(literal.clone())),
                RawTerminal::Eof | RawTerminal::Wildcard | RawTerminal::LexerCharSet(_) => {
                    (None, None)
                }
            },
            |symbol| (symbol.name.clone(), symbol.literal.clone()),
        );
        Some(TerminalRef {
            token_type,
            name,
            literal,
        })
    }

    fn convert_label(&self, label: &RawLabel) -> Label {
        Label {
            name: label.name.clone(),
            kind: match label.kind {
                RawLabelKind::Single => LabelKind::Single,
                RawLabelKind::List => LabelKind::List,
            },
            span: self.convert_span(&label.span),
        }
    }
}

fn build_inspected_parser(
    compiled: &CompiledParser,
    model: ParserModel,
    source_indices: &BTreeMap<SourceId, usize>,
) -> InspectedParser {
    let inspector = ParserInspector::new(compiled, source_indices);
    let tokens = compiled
        .semantic
        .recognizer
        .vocabulary
        .tokens
        .iter()
        .map(|token| TokenInfo {
            number: token.number,
            name: token.name.clone(),
            literal: token.literal.clone(),
        })
        .collect();
    let rules = compiled
        .semantic
        .unit
        .rules
        .iter()
        .enumerate()
        .map(|(index, rule)| inspector.convert_rule(index, rule))
        .collect();
    InspectedParser {
        name: compiled.semantic.recognizer.name.clone(),
        model,
        tokens,
        rules,
    }
}

const fn convert_quantifier(quantifier: RawQuantifier) -> Quantifier {
    match quantifier {
        RawQuantifier::One => Quantifier::One,
        RawQuantifier::Optional { greedy } => Quantifier::Optional { greedy },
        RawQuantifier::ZeroOrMore { greedy } => Quantifier::ZeroOrMore { greedy },
        RawQuantifier::OneOrMore { greedy } => Quantifier::OneOrMore { greedy },
    }
}

const fn convert_lr_kind(kind: RawLeftRecursiveAlternativeKind) -> LeftRecursiveAlternativeKind {
    match kind {
        RawLeftRecursiveAlternativeKind::Primary => LeftRecursiveAlternativeKind::Primary,
        RawLeftRecursiveAlternativeKind::Prefix => LeftRecursiveAlternativeKind::Prefix,
        RawLeftRecursiveAlternativeKind::Binary => LeftRecursiveAlternativeKind::Binary,
        RawLeftRecursiveAlternativeKind::Suffix => LeftRecursiveAlternativeKind::Suffix,
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "dbt_antlr_codegen_inspect_{tag}_{}_{id}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn inspects_split_grammar_left_recursion_and_negated_sets() {
        let dir = temp_dir("split");
        let lexer_path = dir.join("MiniLexer.g4");
        let parser_path = dir.join("MiniParser.g4");

        fs::write(
            &lexer_path,
            r"
lexer grammar MiniLexer;
SELECT : 'SELECT';
NOT    : 'NOT';
PLUS   : '+';
SEMI   : ';';
ID     : [a-z]+;
WS     : [ \t\r\n]+ -> skip;
",
        )
        .expect("write lexer");

        fs::write(
            &parser_path,
            r"
parser grammar MiniParser;
options { tokenVocab = MiniLexer; }

root : stmt (SEMI+ stmt)* SEMI* EOF ;

stmt
    : SELECT expr
    | ~(SEMI | EOF)+
    ;

expr
    : ID
    | NOT expr
    | expr PLUS expr
    ;
",
        )
        .expect("write parser");

        let inspected = inspect_grammar(&parser_path, &[]).expect("inspect succeeds");
        assert_eq!(inspected.parsers.len(), 1);
        assert!(inspected.input_paths.len() >= 2);
        assert!(inspected.sources.len() >= 2);

        let parser = &inspected.parsers[0];
        assert_eq!(parser.name, "MiniParser");
        assert_eq!(parser.model.name, "MiniParser");
        assert_eq!(parser.rules.len(), 3);
        assert_eq!(parser.rules.len(), parser.model.funcs.len());

        let stmt = &parser.rules[1];
        assert_eq!(stmt.name, "stmt");
        assert!(!stmt.left_recursive);
        assert_eq!(stmt.alternatives.len(), 2);
        let ElementKind::Set { inverted, tokens } = &stmt.alternatives[1].elements[0].kind else {
            panic!("expected negated set element");
        };
        assert!(*inverted);
        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0].token.name.as_deref(), Some("SEMI"));
        assert_eq!(tokens[1].token.token_type, EOF_TOKEN_TYPE);
        assert_eq!(
            stmt.alternatives[1].elements[0].quantifier,
            Quantifier::OneOrMore { greedy: true }
        );

        let expr = &parser.rules[2];
        assert_eq!(expr.name, "expr");
        assert!(expr.left_recursive);
        assert_eq!(expr.alternatives.len(), 3);
        assert_eq!(
            expr.alternatives[0].left_recursive_kind,
            Some(LeftRecursiveAlternativeKind::Primary)
        );
        assert_eq!(
            expr.alternatives[1].left_recursive_kind,
            Some(LeftRecursiveAlternativeKind::Prefix)
        );
        assert_eq!(
            expr.alternatives[2].left_recursive_kind,
            Some(LeftRecursiveAlternativeKind::Binary)
        );

        // Authored binary alternative keeps both leading and trailing recursive calls.
        let binary_elems = &expr.alternatives[2].elements;
        assert_eq!(binary_elems.len(), 3);
        assert!(matches!(
            &binary_elems[0].kind,
            ElementKind::RuleCall(RuleCallRef {
                name,
                rule_index: 2
            }) if name == "expr"
        ));
        assert!(matches!(
            &binary_elems[1].kind,
            ElementKind::Terminal(TerminalRef {
                name: Some(name),
                ..
            }) if name == "PLUS"
        ));
        assert!(matches!(
            &binary_elems[2].kind,
            ElementKind::RuleCall(RuleCallRef {
                name,
                rule_index: 2
            }) if name == "expr"
        ));

        // Source span maps back to the rule name text in MiniParser.g4.
        let name_source = &inspected.sources[expr.name_span.source_index];
        assert_eq!(
            &name_source.text[expr.name_span.start..expr.name_span.end],
            "expr"
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn inspects_combined_grammar_alt_and_element_labels() {
        let dir = temp_dir("combined");
        let grammar_path = dir.join("Calc.g4");
        fs::write(
            &grammar_path,
            r"
grammar Calc;
expr
    : lhs=expr op=('*' | '/') rhs=expr # mulDiv
    | items+=INT (',' items+=INT)*     # list
    ;
INT : [0-9]+;
WS  : [ \t\r\n]+ -> skip;
",
        )
        .expect("write grammar");

        let inspected = inspect_grammar(&grammar_path, &[]).expect("inspect succeeds");
        assert_eq!(inspected.parsers.len(), 1);
        let parser = &inspected.parsers[0];
        assert_eq!(parser.name, "CalcParser");
        let expr = &parser.rules[0];
        assert!(expr.left_recursive);
        assert_eq!(expr.alternatives.len(), 2);
        assert_eq!(expr.alternatives[0].label.as_deref(), Some("mulDiv"));
        assert_eq!(expr.alternatives[1].label.as_deref(), Some("list"));

        let mul_elems = &expr.alternatives[0].elements;
        assert_eq!(
            mul_elems[0].label.as_ref().map(|l| l.name.as_str()),
            Some("lhs")
        );
        assert_eq!(
            mul_elems[0].label.as_ref().map(|l| l.kind),
            Some(LabelKind::Single)
        );
        assert_eq!(
            mul_elems[1].label.as_ref().map(|l| l.name.as_str()),
            Some("op")
        );
        assert_eq!(
            mul_elems[2].label.as_ref().map(|l| l.name.as_str()),
            Some("rhs")
        );
        assert!(matches!(
            &mul_elems[1].kind,
            ElementKind::Set {
                inverted: false,
                tokens
            } if tokens.len() == 2
        ));

        let list_elems = &expr.alternatives[1].elements;
        assert_eq!(
            list_elems[0].label.as_ref().map(|l| l.kind),
            Some(LabelKind::List)
        );
        assert_eq!(parser.model.funcs[0].alt_label_ctxs.len(), 2);

        let _ = fs::remove_dir_all(&dir);
    }
}
