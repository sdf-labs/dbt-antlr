//! Grammar descriptor types. Generated code constructs these as global statics.

use std::ffi::c_char;
use std::ptr;

use crate::errors::ANTLRError;
use crate::parser_rule_context::BaseParserRuleContext;
use crate::rule_context::CustomRuleContext;
use crate::token::CommonToken;
use crate::tree::{NodeKindType, NodeOffset, TreeNode};
use crate::{Arena, ArenaList};

use super::overlay::{AntlrToken, AntlrTreeNode};
use super::session::ErrorCollector;

/// A UTF-8 string that is not NUL-terminated. A NULL `ptr` tells that the
/// string is absent.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AntlrStr {
    /// The first byte, or NULL.
    pub ptr: *const c_char,
    /// The number of bytes.
    pub len: usize,
}

// SAFETY: `AntlrStr` is an immutable view of string data that nothing
// mutates while the view exists.
unsafe impl Send for AntlrStr {}
// SAFETY: See the `Send` implementation.
unsafe impl Sync for AntlrStr {}

impl AntlrStr {
    /// The absent string.
    pub const NONE: Self = Self {
        ptr: ptr::null(),
        len: 0,
    };

    /// A view of `text`.
    pub const fn new(text: &'static str) -> Self {
        Self::borrowed(text)
    }

    /// A view of `text`, or [`AntlrStr::NONE`].
    pub const fn from_option(text: Option<&'static str>) -> Self {
        match text {
            Some(text) => Self::new(text),
            None => Self::NONE,
        }
    }

    /// A view of `text` that is valid while `text` is.
    pub(super) const fn borrowed(text: &str) -> Self {
        Self {
            ptr: text.as_ptr().cast(),
            len: text.len(),
        }
    }

    /// The string that this view refers to.
    ///
    /// # Safety
    ///
    /// The view must refer to UTF-8 data that stays valid for `'a`.
    pub unsafe fn as_str<'a>(self) -> Option<&'a str> {
        if self.ptr.is_null() {
            return None;
        }
        // SAFETY: The caller guarantees that `ptr` refers to `len` bytes of
        // UTF-8 that stay valid for `'a`.
        Some(unsafe {
            std::str::from_utf8_unchecked(std::slice::from_raw_parts(self.ptr.cast(), self.len))
        })
    }
}

/// Converts the `_LITERAL_NAMES` or `_SYMBOLIC_NAMES` table of a generated
/// parser into views.
pub const fn names<const N: usize>(names: &[Option<&'static str>; N]) -> [AntlrStr; N] {
    let mut views = [AntlrStr::NONE; N];
    let mut index = 0;
    while index < N {
        views[index] = AntlrStr::from_option(names[index]);
        index += 1;
    }
    views
}

/// `AntlrLabelInfo::kind`: a token label (`x=ID`). The field holds a token
/// or NULL.
pub const ANTLR_LABEL_TOKEN: u32 = 0;
/// `AntlrLabelInfo::kind`: a token list label (`xs+=ID`). The field holds an
/// `AntlrListLabel` of tokens.
pub const ANTLR_LABEL_TOKEN_LIST: u32 = 1;
/// `AntlrLabelInfo::kind`: a rule label (`x=expr`). The field holds a rule
/// node or NULL.
pub const ANTLR_LABEL_RULE: u32 = 2;
/// `AntlrLabelInfo::kind`: a rule list label (`xs+=expr`). The field holds an
/// `AntlrListLabel` of rule nodes.
pub const ANTLR_LABEL_RULE_LIST: u32 = 3;
/// `AntlrLabelInfo::target_rule` of a token label or a token list label.
pub const ANTLR_LABEL_NO_RULE: i32 = -1;

/// An element label of a rule context: `x=e` or `xs+=e` in the grammar.
///
/// The label is a field in the rule node. Read it with the appropriate
/// `antlr_label_token`, `antlr_label_rule`, `antlr_label_list_len`,
/// `antlr_label_list_token`, or `antlr_label_list_rule` accessor, as specified
/// by `kind`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AntlrLabelInfo {
    /// The label name.
    pub name: AntlrStr,
    /// `ANTLR_LABEL_TOKEN`, `ANTLR_LABEL_TOKEN_LIST`, `ANTLR_LABEL_RULE`, or
    /// `ANTLR_LABEL_RULE_LIST`.
    pub kind: u32,
    /// The number of bytes from the start of the `AntlrTreeNode` to the field.
    pub offset: u32,
    /// The index of the rule that a rule label or a rule list label refers
    /// to, or `ANTLR_LABEL_NO_RULE`.
    pub target_rule: i32,
    /// A rule label field does not always point to the start of the node:
    /// subtract `target_offset` bytes from the field value to get the
    /// `AntlrTreeNode`. The value is 0 for token labels and token list
    /// labels.
    pub target_offset: u32,
}

/// The fields of an [`AntlrLabelInfo`] that do not depend on the kind.
struct LabelSlot {
    name: AntlrStr,
    offset: u32,
}

impl LabelSlot {
    /// The slot of the field at `field_offset` in the extension `Ext` of a
    /// rule context.
    ///
    /// # Panics
    ///
    /// Panics (at compile time in a `static`) when the offset does not fit in
    /// a `u32`.
    const fn new<'input, 'arena, Ext>(name: &'static str, field_offset: usize) -> Self
    where
        'input: 'arena,
        Ext: CustomRuleContext<'input, 'arena, CommonToken<'input>>,
    {
        type Node<'input, 'arena, Ext> = TreeNode<
            'input,
            'arena,
            <Ext as CustomRuleContext<'input, 'arena, CommonToken<'input>>>::NodeKind,
            CommonToken<'input>,
        >;
        type Context<'input, 'arena, Ext> = BaseParserRuleContext<
            'input,
            'arena,
            Ext,
            <Ext as CustomRuleContext<'input, 'arena, CommonToken<'input>>>::NodeKind,
        >;
        let offset = Node::<'input, 'arena, Ext>::BODY_OFFSET
            + Context::<'input, 'arena, Ext>::EXT_OFFSET
            + field_offset;
        assert!(offset <= u32::MAX as usize);
        Self {
            name: AntlrStr::new(name),
            offset: offset as u32,
        }
    }
}

/// Converts a [`NodeOffset::NODE_OFFSET`] to an
/// `AntlrLabelInfo::target_offset`.
const fn target_offset(node_offset: usize) -> u32 {
    assert!(node_offset <= u32::MAX as usize);
    node_offset as u32
}

/// Converts a rule index to an `AntlrLabelInfo::target_rule`.
const fn target_rule(rule_index: usize) -> i32 {
    assert!(rule_index <= i32::MAX as usize);
    rule_index as i32
}

impl AntlrLabelInfo {
    /// Describes the token label `name` of the rule context extension `Ext`.
    /// `field_offset` is the offset of the label field in `Ext` (from
    /// `offset_of!`), and `field` returns this field. The compiler uses
    /// `field` only to check the field type.
    ///
    /// # Panics
    ///
    /// Panics (at compile time in a `static`) when the offset of the field
    /// in the node does not fit in a `u32`.
    pub const fn token<'input, 'arena, Ext>(
        name: &'static str,
        field_offset: usize,
        field: fn(&Ext) -> &Option<&'arena CommonToken<'input>>,
    ) -> Self
    where
        'input: 'arena,
        Ext: CustomRuleContext<'input, 'arena, CommonToken<'input>>,
    {
        let _ = field;
        let slot = LabelSlot::new::<Ext>(name, field_offset);
        Self {
            name: slot.name,
            kind: ANTLR_LABEL_TOKEN,
            offset: slot.offset,
            target_rule: ANTLR_LABEL_NO_RULE,
            target_offset: 0,
        }
    }

    /// Describes the token list label `name`, like [`AntlrLabelInfo::token`].
    pub const fn token_list<'input, 'arena, Ext>(
        name: &'static str,
        field_offset: usize,
        field: fn(&Ext) -> &ArenaList<'arena, &'arena CommonToken<'input>>,
    ) -> Self
    where
        'input: 'arena,
        Ext: CustomRuleContext<'input, 'arena, CommonToken<'input>>,
    {
        let _ = field;
        let slot = LabelSlot::new::<Ext>(name, field_offset);
        Self {
            name: slot.name,
            kind: ANTLR_LABEL_TOKEN_LIST,
            offset: slot.offset,
            target_rule: ANTLR_LABEL_NO_RULE,
            target_offset: 0,
        }
    }

    /// Describes the rule label `name` that refers to the rule with index
    /// `target_rule`, like [`AntlrLabelInfo::token`].
    pub const fn rule<'input, 'arena, Ext, Target>(
        name: &'static str,
        field_offset: usize,
        target_rule: usize,
        field: fn(&Ext) -> &Option<&'arena Target>,
    ) -> Self
    where
        'input: 'arena,
        Ext: CustomRuleContext<'input, 'arena, CommonToken<'input>>,
        Target: NodeOffset<'input, 'arena, Ext::NodeKind>,
    {
        let _ = field;
        let slot = LabelSlot::new::<Ext>(name, field_offset);
        Self {
            name: slot.name,
            kind: ANTLR_LABEL_RULE,
            offset: slot.offset,
            target_rule: self::target_rule(target_rule),
            target_offset: target_offset(Target::NODE_OFFSET),
        }
    }

    /// Describes the rule list label `name`, like [`AntlrLabelInfo::rule`].
    pub const fn rule_list<'input, 'arena, Ext, Target>(
        name: &'static str,
        field_offset: usize,
        target_rule: usize,
        field: fn(&Ext) -> &ArenaList<'arena, &'arena Target>,
    ) -> Self
    where
        'input: 'arena,
        Ext: CustomRuleContext<'input, 'arena, CommonToken<'input>>,
        Target: NodeOffset<'input, 'arena, Ext::NodeKind>,
    {
        let _ = field;
        let slot = LabelSlot::new::<Ext>(name, field_offset);
        Self {
            name: slot.name,
            kind: ANTLR_LABEL_RULE_LIST,
            offset: slot.offset,
            target_rule: self::target_rule(target_rule),
            target_offset: target_offset(Target::NODE_OFFSET),
        }
    }
}

/// The element labels of one rule context type.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AntlrLabelTable {
    /// The labels. Label names are unique within a table.
    pub labels: *const AntlrLabelInfo,
    /// The number of entries in `labels`.
    pub label_count: u32,
}

// SAFETY: `AntlrLabelTable` refers only to immutable static data.
unsafe impl Send for AntlrLabelTable {}
// SAFETY: See the `Send` implementation.
unsafe impl Sync for AntlrLabelTable {}

impl AntlrLabelTable {
    /// A table without labels.
    pub const EMPTY: Self = Self::new(&[]);

    /// Describes the labels of a rule context type.
    ///
    /// # Panics
    ///
    /// Panics (at compile time in a `static`) when `labels` has more than
    /// `u32::MAX` entries.
    pub const fn new(labels: &'static [AntlrLabelInfo]) -> Self {
        assert!(labels.len() <= u32::MAX as usize);
        Self {
            labels: labels.as_ptr(),
            label_count: labels.len() as u32,
        }
    }
}

/// A parser rule.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AntlrRuleInfo {
    /// The rule name.
    pub name: AntlrStr,
    /// The labels of the labeled alternatives (`# label`), in the order of
    /// `AntlrTreeNode::label_tag`.
    pub alt_labels: *const AntlrStr,
    /// The number of entries in `alt_labels`.
    pub alt_label_count: u32,
    /// True when `antlr_parse` can start at this rule. Rules with arguments
    /// cannot start a parse.
    pub is_entry: bool,
    /// The element labels of each context type of the rule, in the order of
    /// `AntlrTreeNode::label_tag`. The table has `alt_label_count + 1`
    /// entries. The last entry is for the nodes without an alternative label.
    /// Use `antlr_node_label_table` to get the entry of a node.
    pub label_tables: *const AntlrLabelTable,
}

// SAFETY: `AntlrRuleInfo` refers only to immutable static data.
unsafe impl Send for AntlrRuleInfo {}
// SAFETY: See the `Send` implementation.
unsafe impl Sync for AntlrRuleInfo {}

impl AntlrRuleInfo {
    /// Describes a rule.
    ///
    /// # Panics
    ///
    /// Panics (at compile time in a `static`) when `alt_labels` has more than
    /// `u32::MAX - 1` entries, or when `label_tables` does not have one entry
    /// more than `alt_labels`.
    pub const fn new(
        name: &'static str,
        alt_labels: &'static [AntlrStr],
        label_tables: &'static [AntlrLabelTable],
        is_entry: bool,
    ) -> Self {
        assert!(alt_labels.len() < u32::MAX as usize);
        assert!(label_tables.len() == alt_labels.len() + 1);
        Self {
            name: AntlrStr::new(name),
            alt_labels: alt_labels.as_ptr(),
            alt_label_count: alt_labels.len() as u32,
            is_entry,
            label_tables: label_tables.as_ptr(),
        }
    }
}

/// A grammar of a bundle.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AntlrGrammarInfo {
    /// The grammar name, for example `CSV`.
    pub name: AntlrStr,
    /// The parser rules, in rule index order.
    pub rules: *const AntlrRuleInfo,
    /// The number of entries in `rules`.
    pub rule_count: u32,
    /// The literal name of each token type (for example `'+'`). Absent
    /// names have a NULL `ptr`.
    pub literal_names: *const AntlrStr,
    /// The number of entries in `literal_names`.
    pub literal_name_count: u32,
    /// The symbolic name of each token type (for example `ID`). Absent names
    /// have a NULL `ptr`.
    pub symbolic_names: *const AntlrStr,
    /// The number of entries in `symbolic_names`.
    pub symbolic_name_count: u32,
}

// SAFETY: `AntlrGrammarInfo` refers only to immutable static data.
unsafe impl Send for AntlrGrammarInfo {}
// SAFETY: See the `Send` implementation.
unsafe impl Sync for AntlrGrammarInfo {}

/// The result of a successful [`ParseFn`] call.
#[derive(Debug)]
pub struct ParseOutput {
    pub(super) root: *const AntlrTreeNode,
}

impl ParseOutput {
    /// Records the root node of a parse.
    pub fn new<'a, N>(root: &'a TreeNode<'a, 'a, N, CommonToken<'a>>) -> Self
    where
        N: NodeKindType<'a, CommonToken<'a>>,
    {
        Self {
            root: ptr::from_ref(root).cast(),
        }
    }
}

/// The result of a successful [`LexFn`] call: the tokens that
/// [`lex_all`](super::lex_all) collected.
#[derive(Debug)]
pub struct LexOutput {
    pub(super) tokens: Vec<*const AntlrToken>,
}

/// Parses `input` from the rule with index `rule_index`.
///
/// The function must attach `errors` to the lexer and to the parser (in place
/// of the default console listeners), and must use the default error
/// strategy. It returns `Ok(None)` when `rule_index` is not an entry rule.
pub type ParseFn = for<'a> fn(
    arena: &'a Arena,
    input: &'a str,
    rule_index: u32,
    errors: &ErrorCollector,
) -> Result<Option<ParseOutput>, ANTLRError>;

/// Lexes `input` from the lexer mode with index `mode`.
///
/// The function must call [`lex_all`](super::lex_all) with a new lexer of
/// the grammar and the number of lexer modes. It returns `Ok(None)` when
/// `mode` is not a mode of the lexer.
pub type LexFn = for<'a> fn(
    arena: &'a Arena,
    input: &'a str,
    mode: u32,
    errors: &ErrorCollector,
) -> Result<Option<LexOutput>, ANTLRError>;

/// Formats a parse tree in LISP form, for example `(s (e 1) <EOF>)`.
///
/// # Safety
///
/// `node` must be a node of a live parse tree of the same grammar.
pub type StringTreeFn = unsafe fn(node: *const AntlrTreeNode) -> String;

/// A grammar that a bundle exports (see [`export_grammars!`]).
///
/// The `<parser>_ffi.rs` file that `dbt-antlr-codegen --ffi` generates
/// defines a `GRAMMAR` static of this type.
///
/// [`export_grammars!`]: super::export_grammars
#[derive(Debug)]
pub struct Grammar {
    pub(super) info: AntlrGrammarInfo,
    pub(super) parse: ParseFn,
    pub(super) lex: LexFn,
    pub(super) string_tree: StringTreeFn,
}

// SAFETY: `Grammar` refers only to immutable static data and to functions.
unsafe impl Sync for Grammar {}

impl Grammar {
    /// Describes a grammar.
    ///
    /// # Panics
    ///
    /// Panics (at compile time in a `static`) when a table has more than
    /// `u32::MAX` entries.
    pub const fn new(
        name: &'static str,
        rules: &'static [AntlrRuleInfo],
        literal_names: &'static [AntlrStr],
        symbolic_names: &'static [AntlrStr],
        parse: ParseFn,
        lex: LexFn,
        string_tree: StringTreeFn,
    ) -> Self {
        assert!(rules.len() <= u32::MAX as usize);
        assert!(literal_names.len() <= u32::MAX as usize);
        assert!(symbolic_names.len() <= u32::MAX as usize);
        Self {
            info: AntlrGrammarInfo {
                name: AntlrStr::new(name),
                rules: rules.as_ptr(),
                rule_count: rules.len() as u32,
                literal_names: literal_names.as_ptr(),
                literal_name_count: literal_names.len() as u32,
                symbolic_names: symbolic_names.as_ptr(),
                symbolic_name_count: symbolic_names.len() as u32,
            },
            parse,
            lex,
            string_tree,
        }
    }

    /// The C description of the grammar.
    pub const fn info(&self) -> &AntlrGrammarInfo {
        &self.info
    }
}
