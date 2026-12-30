//! Grammar descriptor types. Generated code constructs these as global statics.

use std::error::Error;
use std::ffi::{c_char, c_void};
use std::fmt;
use std::mem::{align_of, size_of};
use std::ptr;

use crate::errors::ANTLRError;
use crate::parser_rule_context::BaseParserRuleContext;
use crate::rule_context::CustomRuleContext;
use crate::token::CommonToken;
use crate::tree::{NodeKindType, NodeOffset, TreeNode};
use crate::{Arena, ArenaList};

use super::overlay::{AntlrListLabel, AntlrToken, AntlrTreeNode};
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

    /// Converts a raw pointer from a rule label or rule list label to its
    /// [`AntlrTreeNode`]. Returns NULL when `target` is NULL.
    ///
    /// # Safety
    ///
    /// `self.kind` must be `ANTLR_LABEL_RULE` or `ANTLR_LABEL_RULE_LIST`. When
    /// `target` is not NULL, `target` must point `self.target_offset` bytes
    /// into a live rule node.
    #[inline]
    pub unsafe fn resolve_rule_ptr(&self, target: *const c_void) -> *const AntlrTreeNode {
        debug_assert!(self.kind == ANTLR_LABEL_RULE || self.kind == ANTLR_LABEL_RULE_LIST);
        if target.is_null() {
            ptr::null()
        } else {
            // SAFETY: The caller guarantees `target` points `target_offset`
            // bytes into a live rule node.
            unsafe { target.cast::<u8>().sub(self.target_offset as usize).cast() }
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

    /// Returns the labels in this table as a slice.
    ///
    /// # Safety
    ///
    /// If `self.label_count` is not 0, `self.labels` must point to
    /// `self.label_count` initialized [`AntlrLabelInfo`] entries.
    #[inline]
    pub unsafe fn labels_slice(&self) -> &[AntlrLabelInfo] {
        if self.label_count == 0 {
            &[]
        } else {
            // SAFETY: The caller guarantees `label_count` readable entries.
            unsafe { std::slice::from_raw_parts(self.labels, self.label_count as usize) }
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

    /// Returns the alternative label names (`# label`) of this rule as a slice.
    ///
    /// # Safety
    ///
    /// If `self.alt_label_count` is not 0, `self.alt_labels` must point to
    /// `self.alt_label_count` initialized [`AntlrStr`] entries.
    #[inline]
    pub unsafe fn alt_labels_slice(&self) -> &[AntlrStr] {
        if self.alt_label_count == 0 {
            &[]
        } else {
            // SAFETY: The caller guarantees `alt_label_count` readable entries.
            unsafe { std::slice::from_raw_parts(self.alt_labels, self.alt_label_count as usize) }
        }
    }

    /// Returns the element label tables of this rule (`alt_label_count + 1`
    /// entries) as a slice.
    ///
    /// # Safety
    ///
    /// `self.label_tables` must point to `self.alt_label_count + 1` initialized
    /// [`AntlrLabelTable`] entries.
    #[inline]
    pub unsafe fn label_tables_slice(&self) -> &[AntlrLabelTable] {
        let count = (self.alt_label_count as usize) + 1;
        // SAFETY: The caller guarantees `alt_label_count + 1` readable entries.
        unsafe { std::slice::from_raw_parts(self.label_tables, count) }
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

/// A structural error found by [`AntlrGrammarInfo::validate`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GrammarInfoError {
    /// A required pointer is NULL.
    NullPointer {
        /// The field that holds the NULL pointer.
        field: &'static str,
    },
    /// A table pointer does not meet the alignment of its element type.
    UnalignedPointer {
        /// The field that holds the unaligned pointer.
        field: &'static str,
    },
    /// An [`AntlrStr`] has a NULL pointer and a non-zero length.
    NullStringWithLength {
        /// The field that holds the invalid string view.
        field: &'static str,
        /// The non-zero byte length paired with the NULL pointer.
        len: usize,
    },
    /// An [`AntlrStr`] does not contain valid UTF-8.
    InvalidUtf8 {
        /// The field that holds the invalid UTF-8 bytes.
        field: &'static str,
    },
    /// A rule has `alt_label_count > u16::MAX`, which does not fit in
    /// `AntlrTreeNode::label_tag`.
    AltLabelCountOverflow {
        /// The rule index.
        rule_index: u32,
    },
    /// A label has an unknown `kind` value.
    InvalidLabelKind {
        /// The rule index.
        rule_index: u32,
        /// The label table index (`label_tag`).
        table_index: u32,
        /// The label index within the table.
        label_index: u32,
        /// The invalid `AntlrLabelInfo::kind` value.
        kind: u32,
    },
    /// A label `offset` is smaller than `AntlrTreeNode` or unaligned for its
    /// field type.
    InvalidLabelOffset {
        /// The rule index.
        rule_index: u32,
        /// The label table index (`label_tag`).
        table_index: u32,
        /// The label index within the table.
        label_index: u32,
        /// The invalid `AntlrLabelInfo::offset` value.
        offset: u32,
    },
    /// A label has an invalid `target_rule` or `target_offset` for its kind.
    InvalidLabelTarget {
        /// The rule index.
        rule_index: u32,
        /// The label table index (`label_tag`).
        table_index: u32,
        /// The label index within the table.
        label_index: u32,
        /// The `AntlrLabelInfo::target_rule` value.
        target_rule: i32,
        /// The `AntlrLabelInfo::target_offset` value.
        target_offset: u32,
    },
}

impl fmt::Display for GrammarInfoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NullPointer { field } => write!(f, "grammar descriptor field `{field}` is NULL"),
            Self::UnalignedPointer { field } => {
                write!(f, "grammar descriptor field `{field}` is not aligned")
            }
            Self::NullStringWithLength { field, len } => write!(
                f,
                "grammar descriptor string `{field}` is NULL with non-zero length {len}"
            ),
            Self::InvalidUtf8 { field } => {
                write!(f, "grammar descriptor string `{field}` is not valid UTF-8")
            }
            Self::AltLabelCountOverflow { rule_index } => write!(
                f,
                "rule {rule_index} has alt_label_count greater than u16::MAX"
            ),
            Self::InvalidLabelKind {
                rule_index,
                table_index,
                label_index,
                kind,
            } => write!(
                f,
                "rule {rule_index} table {table_index} label {label_index} has invalid kind {kind}"
            ),
            Self::InvalidLabelOffset {
                rule_index,
                table_index,
                label_index,
                offset,
            } => write!(
                f,
                "rule {rule_index} table {table_index} label {label_index} has invalid offset {offset}"
            ),
            Self::InvalidLabelTarget {
                rule_index,
                table_index,
                label_index,
                target_rule,
                target_offset,
            } => write!(
                f,
                "rule {rule_index} table {table_index} label {label_index} has invalid target (rule {target_rule}, offset {target_offset})"
            ),
        }
    }
}

impl Error for GrammarInfoError {}

impl AntlrGrammarInfo {
    /// Returns the parser rules of this grammar as a slice.
    ///
    /// # Safety
    ///
    /// If `self.rule_count` is not 0, `self.rules` must point to
    /// `self.rule_count` initialized [`AntlrRuleInfo`] entries.
    #[inline]
    pub unsafe fn rules_slice(&self) -> &[AntlrRuleInfo] {
        if self.rule_count == 0 {
            &[]
        } else {
            // SAFETY: The caller guarantees `rule_count` readable entries.
            unsafe { std::slice::from_raw_parts(self.rules, self.rule_count as usize) }
        }
    }

    /// Returns the literal token names of this grammar as a slice.
    ///
    /// # Safety
    ///
    /// If `self.literal_name_count` is not 0, `self.literal_names` must point
    /// to `self.literal_name_count` initialized [`AntlrStr`] entries.
    #[inline]
    pub unsafe fn literal_names_slice(&self) -> &[AntlrStr] {
        if self.literal_name_count == 0 {
            &[]
        } else {
            // SAFETY: The caller guarantees `literal_name_count` readable entries.
            unsafe {
                std::slice::from_raw_parts(self.literal_names, self.literal_name_count as usize)
            }
        }
    }

    /// Returns the symbolic token names of this grammar as a slice.
    ///
    /// # Safety
    ///
    /// If `self.symbolic_name_count` is not 0, `self.symbolic_names` must point
    /// to `self.symbolic_name_count` initialized [`AntlrStr`] entries.
    #[inline]
    pub unsafe fn symbolic_names_slice(&self) -> &[AntlrStr] {
        if self.symbolic_name_count == 0 {
            &[]
        } else {
            // SAFETY: The caller guarantees `symbolic_name_count` readable entries.
            unsafe {
                std::slice::from_raw_parts(self.symbolic_names, self.symbolic_name_count as usize)
            }
        }
    }

    /// Returns the element label table of `node`, or `None` when `node` is a
    /// leaf or has an out-of-range rule index or `label_tag`.
    ///
    /// # Safety
    ///
    /// `self` must be a valid grammar descriptor (see [`Self::validate`]), and
    /// `node` must point to a live [`AntlrTreeNode`].
    #[inline]
    pub unsafe fn node_label_table(&self, node: *const AntlrTreeNode) -> Option<&AntlrLabelTable> {
        // SAFETY: The caller guarantees `node` points to a live node.
        let rule_index = unsafe { AntlrTreeNode::rule_index(node) }? as usize;
        // SAFETY: The caller guarantees `self` is a valid grammar descriptor.
        let rule = unsafe { self.rules_slice() }.get(rule_index)?;
        // SAFETY: The caller guarantees `node` points to a live node.
        let label_tag = usize::from(unsafe { AntlrTreeNode::label_tag(node) });
        // SAFETY: The caller guarantees `rule` is a valid rule descriptor.
        unsafe { rule.label_tables_slice() }.get(label_tag)
    }

    /// Validates the static tables, pointers, UTF-8 strings, label table
    /// counts, and label target bounds of this grammar descriptor.
    ///
    /// # Errors
    ///
    /// Returns a [`GrammarInfoError`] when a pointer is NULL or unaligned, a
    /// string is not valid UTF-8, a count overflows, or a label has an invalid
    /// kind, offset, or target rule.
    ///
    /// # Safety
    ///
    /// Every non-null table pointer in `self` must point to readable memory of
    /// its declared entry count, and every non-null [`AntlrStr`] pointer must
    /// point to `len` readable bytes.
    pub unsafe fn validate(&self) -> Result<(), GrammarInfoError> {
        // SAFETY: The caller guarantees non-null pointers are readable for their lengths.
        unsafe {
            validate_str("AntlrGrammarInfo::name", self.name, true)?;
            let literals = validate_slice(
                "AntlrGrammarInfo::literal_names",
                self.literal_names,
                self.literal_name_count as usize,
            )?;
            for &entry in literals {
                validate_str("AntlrGrammarInfo::literal_names[]", entry, false)?;
            }
            let symbolics = validate_slice(
                "AntlrGrammarInfo::symbolic_names",
                self.symbolic_names,
                self.symbolic_name_count as usize,
            )?;
            for &entry in symbolics {
                validate_str("AntlrGrammarInfo::symbolic_names[]", entry, false)?;
            }
            let rules = validate_slice(
                "AntlrGrammarInfo::rules",
                self.rules,
                self.rule_count as usize,
            )?;
            for (rule_idx, rule) in rules.iter().enumerate() {
                validate_rule(rule, rule_idx as u32, self.rule_count)?;
            }
        }
        Ok(())
    }
}

unsafe fn validate_rule(
    rule: &AntlrRuleInfo,
    rule_index: u32,
    rule_count: u32,
) -> Result<(), GrammarInfoError> {
    // SAFETY: The caller of `AntlrGrammarInfo::validate` guarantees readable static tables.
    unsafe {
        validate_str("AntlrRuleInfo::name", rule.name, true)?;
        if rule.alt_label_count > u32::from(u16::MAX) {
            return Err(GrammarInfoError::AltLabelCountOverflow { rule_index });
        }
        let table_count = rule.alt_label_count as usize + 1;
        let alt_labels = validate_slice(
            "AntlrRuleInfo::alt_labels",
            rule.alt_labels,
            rule.alt_label_count as usize,
        )?;
        for &alt_label in alt_labels {
            validate_str("AntlrRuleInfo::alt_labels[]", alt_label, true)?;
        }
        let label_tables = validate_slice(
            "AntlrRuleInfo::label_tables",
            rule.label_tables,
            table_count,
        )?;
        for (table_idx, table) in label_tables.iter().enumerate() {
            let labels = validate_slice(
                "AntlrLabelTable::labels",
                table.labels,
                table.label_count as usize,
            )?;
            for (label_idx, label) in labels.iter().enumerate() {
                validate_label(
                    label,
                    rule_index,
                    table_idx as u32,
                    label_idx as u32,
                    rule_count,
                )?;
            }
        }
    }
    Ok(())
}

unsafe fn validate_label(
    label: &AntlrLabelInfo,
    rule_index: u32,
    table_index: u32,
    label_index: u32,
    rule_count: u32,
) -> Result<(), GrammarInfoError> {
    // SAFETY: The caller of `AntlrGrammarInfo::validate` guarantees readable string bytes.
    unsafe {
        validate_str("AntlrLabelInfo::name", label.name, true)?;
    }
    let required_align = match label.kind {
        ANTLR_LABEL_TOKEN | ANTLR_LABEL_TOKEN_LIST => {
            if label.target_rule != ANTLR_LABEL_NO_RULE || label.target_offset != 0 {
                return Err(GrammarInfoError::InvalidLabelTarget {
                    rule_index,
                    table_index,
                    label_index,
                    target_rule: label.target_rule,
                    target_offset: label.target_offset,
                });
            }
            if label.kind == ANTLR_LABEL_TOKEN {
                align_of::<*const AntlrToken>()
            } else {
                align_of::<AntlrListLabel>()
            }
        }
        ANTLR_LABEL_RULE | ANTLR_LABEL_RULE_LIST => {
            let valid_rule = u32::try_from(label.target_rule)
                .ok()
                .is_some_and(|target| target < rule_count);
            let valid_offset =
                (label.target_offset as usize).is_multiple_of(align_of::<AntlrTreeNode>());
            if !valid_rule || !valid_offset {
                return Err(GrammarInfoError::InvalidLabelTarget {
                    rule_index,
                    table_index,
                    label_index,
                    target_rule: label.target_rule,
                    target_offset: label.target_offset,
                });
            }
            if label.kind == ANTLR_LABEL_RULE {
                align_of::<*const AntlrTreeNode>()
            } else {
                align_of::<AntlrListLabel>()
            }
        }
        kind => {
            return Err(GrammarInfoError::InvalidLabelKind {
                rule_index,
                table_index,
                label_index,
                kind,
            });
        }
    };
    let offset = label.offset as usize;
    if offset < size_of::<AntlrTreeNode>() || !offset.is_multiple_of(required_align) {
        return Err(GrammarInfoError::InvalidLabelOffset {
            rule_index,
            table_index,
            label_index,
            offset: label.offset,
        });
    }
    Ok(())
}

unsafe fn validate_slice<'a, T>(
    field: &'static str,
    ptr: *const T,
    len: usize,
) -> Result<&'a [T], GrammarInfoError> {
    if len == 0 {
        return Ok(&[]);
    }
    if ptr.is_null() {
        return Err(GrammarInfoError::NullPointer { field });
    }
    if !ptr.is_aligned() {
        return Err(GrammarInfoError::UnalignedPointer { field });
    }
    // SAFETY: The caller guarantees `ptr` points to `len` initialized `T` entries.
    Ok(unsafe { std::slice::from_raw_parts(ptr, len) })
}

unsafe fn validate_str(
    field: &'static str,
    view: AntlrStr,
    required: bool,
) -> Result<(), GrammarInfoError> {
    if view.ptr.is_null() {
        if view.len != 0 {
            return Err(GrammarInfoError::NullStringWithLength {
                field,
                len: view.len,
            });
        }
        if required {
            return Err(GrammarInfoError::NullPointer { field });
        }
        return Ok(());
    }
    if view.len == 0 {
        return Ok(());
    }
    // SAFETY: The caller guarantees `view.ptr` points to `view.len` readable bytes.
    let bytes = unsafe { std::slice::from_raw_parts(view.ptr.cast::<u8>(), view.len) };
    std::str::from_utf8(bytes).map_err(|_| GrammarInfoError::InvalidUtf8 { field })?;
    Ok(())
}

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

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_label(kind: u32, target_rule: i32, target_offset: u32) -> AntlrLabelInfo {
        AntlrLabelInfo {
            name: AntlrStr::new("x"),
            kind,
            offset: size_of::<AntlrTreeNode>() as u32,
            target_rule,
            target_offset,
        }
    }

    fn base_grammar() -> AntlrGrammarInfo {
        AntlrGrammarInfo {
            name: AntlrStr::new("G"),
            rules: ptr::null(),
            rule_count: 0,
            literal_names: ptr::null(),
            literal_name_count: 0,
            symbolic_names: ptr::null(),
            symbolic_name_count: 0,
        }
    }

    #[test]
    fn validate_accepts_empty_and_well_formed_descriptors() {
        let empty = base_grammar();
        assert_eq!(unsafe { empty.validate() }, Ok(()));

        let labels = [
            valid_label(ANTLR_LABEL_TOKEN, ANTLR_LABEL_NO_RULE, 0),
            valid_label(ANTLR_LABEL_TOKEN_LIST, ANTLR_LABEL_NO_RULE, 0),
            valid_label(ANTLR_LABEL_RULE, 0, 0),
            valid_label(ANTLR_LABEL_RULE_LIST, 0, 8),
        ];
        let tables = [
            AntlrLabelTable {
                labels: labels.as_ptr(),
                label_count: labels.len() as u32,
            },
            AntlrLabelTable::EMPTY,
        ];
        let alt_labels = [AntlrStr::new("a")];
        let rules = [AntlrRuleInfo {
            name: AntlrStr::new("r"),
            alt_labels: alt_labels.as_ptr(),
            alt_label_count: 1,
            is_entry: true,
            label_tables: tables.as_ptr(),
        }];
        let literals = [AntlrStr::NONE, AntlrStr::new("'+'")];
        let symbolics = [AntlrStr::NONE, AntlrStr::new("PLUS")];
        let info = AntlrGrammarInfo {
            name: AntlrStr::new("Test"),
            rules: rules.as_ptr(),
            rule_count: rules.len() as u32,
            literal_names: literals.as_ptr(),
            literal_name_count: literals.len() as u32,
            symbolic_names: symbolics.as_ptr(),
            symbolic_name_count: symbolics.len() as u32,
        };
        assert_eq!(unsafe { info.validate() }, Ok(()));
    }

    #[test]
    fn validate_rejects_null_unaligned_and_invalid_utf8_fields() {
        let mut info = base_grammar();
        info.name = AntlrStr::NONE;
        assert_eq!(
            unsafe { info.validate() },
            Err(GrammarInfoError::NullPointer {
                field: "AntlrGrammarInfo::name",
            })
        );

        let mut info = base_grammar();
        info.name = AntlrStr {
            ptr: ptr::null(),
            len: 3,
        };
        assert_eq!(
            unsafe { info.validate() },
            Err(GrammarInfoError::NullStringWithLength {
                field: "AntlrGrammarInfo::name",
                len: 3,
            })
        );

        let bad_utf8: [u8; 2] = [0xff, 0xfe];
        let mut info = base_grammar();
        info.name = AntlrStr {
            ptr: bad_utf8.as_ptr().cast(),
            len: bad_utf8.len(),
        };
        assert_eq!(
            unsafe { info.validate() },
            Err(GrammarInfoError::InvalidUtf8 {
                field: "AntlrGrammarInfo::name",
            })
        );

        let mut info = base_grammar();
        info.rule_count = 1;
        assert_eq!(
            unsafe { info.validate() },
            Err(GrammarInfoError::NullPointer {
                field: "AntlrGrammarInfo::rules",
            })
        );

        let mut info = base_grammar();
        info.rule_count = 1;
        info.rules = ptr::without_provenance(1);
        assert_eq!(
            unsafe { info.validate() },
            Err(GrammarInfoError::UnalignedPointer {
                field: "AntlrGrammarInfo::rules",
            })
        );

        let bad_literals = [AntlrStr {
            ptr: bad_utf8.as_ptr().cast(),
            len: bad_utf8.len(),
        }];
        let mut info = base_grammar();
        info.literal_names = bad_literals.as_ptr();
        info.literal_name_count = 1;
        assert_eq!(
            unsafe { info.validate() },
            Err(GrammarInfoError::InvalidUtf8 {
                field: "AntlrGrammarInfo::literal_names[]",
            })
        );
    }

    fn validate_single_rule(rule: &AntlrRuleInfo) -> Result<(), GrammarInfoError> {
        let mut info = base_grammar();
        info.rules = ptr::from_ref(rule);
        info.rule_count = 1;
        unsafe { info.validate() }
    }

    fn validate_single_label(label: &AntlrLabelInfo) -> Result<(), GrammarInfoError> {
        let tables = [AntlrLabelTable {
            labels: ptr::from_ref(label),
            label_count: 1,
        }];
        let rule = AntlrRuleInfo {
            name: AntlrStr::new("r"),
            alt_labels: ptr::null(),
            alt_label_count: 0,
            is_entry: true,
            label_tables: tables.as_ptr(),
        };
        validate_single_rule(&rule)
    }

    #[test]
    fn validate_rejects_bad_rule_and_label_metadata() {
        let overflow_rule = AntlrRuleInfo {
            name: AntlrStr::new("r"),
            alt_labels: ptr::null(),
            alt_label_count: u32::MAX,
            is_entry: true,
            label_tables: ptr::null(),
        };
        assert_eq!(
            validate_single_rule(&overflow_rule),
            Err(GrammarInfoError::AltLabelCountOverflow { rule_index: 0 })
        );

        let u16_overflow_rule = AntlrRuleInfo {
            name: AntlrStr::new("r"),
            alt_labels: ptr::null(),
            alt_label_count: u32::from(u16::MAX) + 1,
            is_entry: true,
            label_tables: ptr::null(),
        };
        assert_eq!(
            validate_single_rule(&u16_overflow_rule),
            Err(GrammarInfoError::AltLabelCountOverflow { rule_index: 0 })
        );

        let null_tables_rule = AntlrRuleInfo {
            name: AntlrStr::new("r"),
            alt_labels: ptr::null(),
            alt_label_count: 0,
            is_entry: true,
            label_tables: ptr::null(),
        };
        assert_eq!(
            validate_single_rule(&null_tables_rule),
            Err(GrammarInfoError::NullPointer {
                field: "AntlrRuleInfo::label_tables",
            })
        );

        let bad_kind = valid_label(99, ANTLR_LABEL_NO_RULE, 0);
        assert_eq!(
            validate_single_label(&bad_kind),
            Err(GrammarInfoError::InvalidLabelKind {
                rule_index: 0,
                table_index: 0,
                label_index: 0,
                kind: 99,
            })
        );

        let mut bad_offset = valid_label(ANTLR_LABEL_TOKEN, ANTLR_LABEL_NO_RULE, 0);
        bad_offset.offset = 8;
        assert_eq!(
            validate_single_label(&bad_offset),
            Err(GrammarInfoError::InvalidLabelOffset {
                rule_index: 0,
                table_index: 0,
                label_index: 0,
                offset: 8,
            })
        );

        bad_offset.offset = size_of::<AntlrTreeNode>() as u32 + 1;
        assert_eq!(
            validate_single_label(&bad_offset),
            Err(GrammarInfoError::InvalidLabelOffset {
                rule_index: 0,
                table_index: 0,
                label_index: 0,
                offset: size_of::<AntlrTreeNode>() as u32 + 1,
            })
        );

        let bad_token_target = valid_label(ANTLR_LABEL_TOKEN, 0, 0);
        assert_eq!(
            validate_single_label(&bad_token_target),
            Err(GrammarInfoError::InvalidLabelTarget {
                rule_index: 0,
                table_index: 0,
                label_index: 0,
                target_rule: 0,
                target_offset: 0,
            })
        );

        let bad_rule_target = valid_label(ANTLR_LABEL_RULE, 1, 0);
        assert_eq!(
            validate_single_label(&bad_rule_target),
            Err(GrammarInfoError::InvalidLabelTarget {
                rule_index: 0,
                table_index: 0,
                label_index: 0,
                target_rule: 1,
                target_offset: 0,
            })
        );

        let bad_rule_offset = valid_label(ANTLR_LABEL_RULE_LIST, 0, 3);
        assert_eq!(
            validate_single_label(&bad_rule_offset),
            Err(GrammarInfoError::InvalidLabelTarget {
                rule_index: 0,
                table_index: 0,
                label_index: 0,
                target_rule: 0,
                target_offset: 3,
            })
        );

        let err = GrammarInfoError::NullPointer { field: "rules" };
        assert!(err.to_string().contains("rules"));
    }
}
