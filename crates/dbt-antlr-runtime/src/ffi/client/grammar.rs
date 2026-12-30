//! Validated grammar metadata and `O(1)` lookup tables for the safe FFI client.

use std::fmt;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use rustc_hash::FxHashMap;

use crate::ffi::grammar::{
    AntlrGrammarInfo, AntlrLabelInfo, AntlrRuleInfo, AntlrStr, ANTLR_LABEL_RULE,
    ANTLR_LABEL_RULE_LIST, ANTLR_LABEL_TOKEN, ANTLR_LABEL_TOKEN_LIST,
};
use crate::ffi::overlay::ANTLR_TOKEN_EOF;

use super::bundle::GrammarBundle;

/// The kind of an element label (`x=e` or `xs+=e`) in a rule context.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LabelKind {
    /// A single token label (`x=ID`).
    Token,
    /// A token list label (`xs+=ID`).
    TokenList,
    /// A single rule context label (`x=expr`).
    Rule,
    /// A rule context list label (`xs+=expr`).
    RuleList,
}

impl LabelKind {
    pub(crate) const fn from_raw(kind: u32) -> Option<Self> {
        match kind {
            ANTLR_LABEL_TOKEN => Some(Self::Token),
            ANTLR_LABEL_TOKEN_LIST => Some(Self::TokenList),
            ANTLR_LABEL_RULE => Some(Self::Rule),
            ANTLR_LABEL_RULE_LIST => Some(Self::RuleList),
            _ => None,
        }
    }

    #[allow(dead_code)]
    pub(crate) const fn as_raw(self) -> u32 {
        match self {
            Self::Token => ANTLR_LABEL_TOKEN,
            Self::TokenList => ANTLR_LABEL_TOKEN_LIST,
            Self::Rule => ANTLR_LABEL_RULE,
            Self::RuleList => ANTLR_LABEL_RULE_LIST,
        }
    }
}

impl fmt::Display for LabelKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Token => f.write_str("token"),
            Self::TokenList => f.write_str("token_list"),
            Self::Rule => f.write_str("rule"),
            Self::RuleList => f.write_str("rule_list"),
        }
    }
}

/// Safe metadata for one element label in a [`LabelTableInfo`].
#[derive(Clone)]
pub struct LabelInfo {
    index: usize,
    name: &'static str,
    kind: LabelKind,
    target_rule: Option<u32>,
    pub(crate) raw: AntlrLabelInfo,
}

// SAFETY: `raw` is a value copy of a validated static `AntlrLabelInfo`.
// Its pointer field is never mutated, and the bundle stays loaded while any
// `Grammar` or session holds a reference to this descriptor.
unsafe impl Send for LabelInfo {}
// SAFETY: `LabelInfo` is completely immutable after construction.
unsafe impl Sync for LabelInfo {}

impl LabelInfo {
    /// Returns the index of this label inside its [`LabelTableInfo`].
    #[inline]
    pub fn index(&self) -> usize {
        self.index
    }

    /// Returns the label name from the `.g4` grammar.
    #[inline]
    pub fn name(&self) -> &str {
        self.name
    }

    /// Returns the label kind.
    #[inline]
    pub fn kind(&self) -> LabelKind {
        self.kind
    }

    /// Returns the target rule index for rule labels, or `None` for token labels.
    #[inline]
    pub fn target_rule(&self) -> Option<u32> {
        self.target_rule
    }
}

impl fmt::Debug for LabelInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LabelInfo")
            .field("index", &self.index)
            .field("name", &self.name)
            .field("kind", &self.kind)
            .field("target_rule", &self.target_rule)
            .finish()
    }
}

impl PartialEq for LabelInfo {
    fn eq(&self, other: &Self) -> bool {
        self.index == other.index
            && self.name == other.name
            && self.kind == other.kind
            && self.target_rule == other.target_rule
    }
}

impl Eq for LabelInfo {}

/// The element labels of one context type (a labeled alternative or a rule context).
pub struct LabelTableInfo {
    labels: Box<[LabelInfo]>,
    by_name: FxHashMap<&'static str, usize>,
}

impl LabelTableInfo {
    /// Returns all labels in this table in descriptor order.
    #[inline]
    pub fn labels(&self) -> &[LabelInfo] {
        &self.labels
    }

    /// Returns the number of labels in this table.
    #[inline]
    pub fn len(&self) -> usize {
        self.labels.len()
    }

    /// Returns `true` when this table has no labels.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.labels.is_empty()
    }

    /// Returns the label at `index`, or `None` when out of range.
    #[inline]
    pub fn get(&self, index: usize) -> Option<&LabelInfo> {
        self.labels.get(index)
    }

    /// Returns the label with the given name in `O(1)` time, or `None`.
    #[inline]
    pub fn by_name(&self, name: &str) -> Option<&LabelInfo> {
        let &index = self.by_name.get(name)?;
        self.labels.get(index)
    }
}

impl fmt::Debug for LabelTableInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LabelTableInfo")
            .field("labels", &self.labels)
            .finish()
    }
}

impl PartialEq for LabelTableInfo {
    fn eq(&self, other: &Self) -> bool {
        self.labels == other.labels
    }
}

impl Eq for LabelTableInfo {}

/// Metadata for one parser rule in a [`Grammar`].
pub struct RuleInfo {
    index: u32,
    name: &'static str,
    is_entry: bool,
    alt_labels: Box<[&'static str]>,
    label_tables: Box<[LabelTableInfo]>,
}

impl RuleInfo {
    /// Returns the zero-based rule index.
    #[inline]
    pub fn index(&self) -> u32 {
        self.index
    }

    /// Returns the rule name from the `.g4` grammar.
    #[inline]
    pub fn name(&self) -> &str {
        self.name
    }

    /// Returns `true` when this rule can start a parse (it takes no arguments).
    #[inline]
    pub fn is_entry(&self) -> bool {
        self.is_entry
    }

    /// Returns the `# label` alternative names of this rule in `label_tag` order.
    #[inline]
    pub fn alt_labels(&self) -> &[&str] {
        &self.alt_labels
    }

    /// Returns all label tables of this rule in `label_tag` order.
    ///
    /// The slice always has `alt_labels().len() + 1` entries: one per labeled
    /// alternative, followed by the rule context table.
    #[inline]
    pub fn label_tables(&self) -> &[LabelTableInfo] {
        &self.label_tables
    }

    /// Returns the label table for the labeled alternative `alt_index`, or
    /// `None` when `alt_index` is out of range.
    #[inline]
    pub fn alt_label_table(&self, alt_index: u16) -> Option<&LabelTableInfo> {
        let idx = usize::from(alt_index);
        if idx < self.alt_labels.len() {
            self.label_tables.get(idx)
        } else {
            None
        }
    }

    /// Returns the label table for the rule context itself (the fallback table
    /// at `label_tag == alt_labels().len()`).
    #[inline]
    pub fn rule_label_table(&self) -> &LabelTableInfo {
        &self.label_tables[self.alt_labels.len()]
    }

    /// Returns the label table for `label_tag`, or `None` when out of range.
    #[inline]
    pub(crate) fn label_table_for_tag(&self, label_tag: u16) -> Option<&LabelTableInfo> {
        self.label_tables.get(usize::from(label_tag))
    }
}

impl fmt::Debug for RuleInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RuleInfo")
            .field("index", &self.index)
            .field("name", &self.name)
            .field("is_entry", &self.is_entry)
            .field("alt_labels", &self.alt_labels)
            .field("label_tables", &self.label_tables)
            .finish()
    }
}

impl PartialEq for RuleInfo {
    fn eq(&self, other: &Self) -> bool {
        self.index == other.index
            && self.name == other.name
            && self.is_entry == other.is_entry
            && self.alt_labels == other.alt_labels
            && self.label_tables == other.label_tables
    }
}

impl Eq for RuleInfo {}

pub(crate) struct GrammarInner {
    pub(crate) id: i32,
    pub(crate) name: Box<str>,
    pub(crate) declared_name: &'static str,
    pub(crate) rules: Box<[RuleInfo]>,
    pub(crate) rule_indices: FxHashMap<&'static str, u32>,
    pub(crate) literal_names: Box<[Option<&'static str>]>,
    pub(crate) symbolic_names: Box<[Option<&'static str>]>,
    pub(crate) token_types_by_name: FxHashMap<&'static str, i32>,
}

impl GrammarInner {
    /// Builds validated metadata from a static `AntlrGrammarInfo` descriptor.
    ///
    /// # Safety
    ///
    /// `info` must point to a valid [`AntlrGrammarInfo`] whose
    /// [`AntlrGrammarInfo::validate`] check succeeded, and whose static memory
    /// stays valid for the lifetime of this [`GrammarInner`].
    pub(crate) unsafe fn from_validated_info(
        id: i32,
        export_name: &str,
        info: *const AntlrGrammarInfo,
    ) -> Self {
        // SAFETY: The caller validated `info`, and its static memory outlives
        // `GrammarInner` because `BundleInner` drops its cache before `_keepalive`.
        let info_ref: &'static AntlrGrammarInfo = unsafe { &*info };
        // SAFETY: `AntlrGrammarInfo::validate` checked `info_ref.name` as non-null UTF-8.
        let declared_name = unsafe { read_required_str(info_ref.name) };
        // SAFETY: `AntlrGrammarInfo::validate` checked every table pointer and length.
        let raw_rules = unsafe { info_ref.rules_slice() };
        let mut rules = Vec::with_capacity(raw_rules.len());
        let mut rule_indices = FxHashMap::default();
        rule_indices.reserve(raw_rules.len());

        for (idx, raw_rule) in raw_rules.iter().enumerate() {
            let rule_index = idx as u32;
            // SAFETY: `validate` checked all rule strings and label tables.
            let rule = unsafe { build_rule_info(rule_index, raw_rule) };
            rule_indices.insert(rule.name, rule_index);
            rules.push(rule);
        }

        // SAFETY: `validate` checked `literal_names` and `symbolic_names`.
        let literal_names: Box<[Option<&'static str>]> = unsafe { info_ref.literal_names_slice() }
            .iter()
            .map(|&s| unsafe { read_optional_str(s) })
            .collect();
        let symbolic_names: Box<[Option<&'static str>]> =
            unsafe { info_ref.symbolic_names_slice() }
                .iter()
                .map(|&s| unsafe { read_optional_str(s) })
                .collect();

        let mut token_types_by_name = FxHashMap::default();
        token_types_by_name.reserve(symbolic_names.len() + literal_names.len() + 1);
        token_types_by_name.insert("EOF", ANTLR_TOKEN_EOF);
        for (idx, name) in symbolic_names.iter().enumerate() {
            if let Some(name) = *name {
                if let Ok(token_type) = i32::try_from(idx) {
                    token_types_by_name.entry(name).or_insert(token_type);
                }
            }
        }
        for (idx, name) in literal_names.iter().enumerate() {
            if let Some(name) = *name {
                if let Ok(token_type) = i32::try_from(idx) {
                    token_types_by_name.entry(name).or_insert(token_type);
                }
            }
        }

        Self {
            id,
            name: export_name.into(),
            declared_name,
            rules: rules.into_boxed_slice(),
            rule_indices,
            literal_names,
            symbolic_names,
            token_types_by_name,
        }
    }

    #[inline]
    pub(crate) fn rule(&self, index: u32) -> Option<&RuleInfo> {
        self.rules.get(index as usize)
    }

    #[inline]
    pub(crate) fn rule_index(&self, name: &str) -> Option<u32> {
        self.rule_indices.get(name).copied()
    }

    pub(crate) fn token_name(&self, token_type: i32) -> Option<&str> {
        if token_type == ANTLR_TOKEN_EOF {
            return Some("EOF");
        }
        let idx = usize::try_from(token_type).ok()?;
        if let Some(&Some(name)) = self.symbolic_names.get(idx) {
            return Some(name);
        }
        if let Some(&Some(name)) = self.literal_names.get(idx) {
            return Some(name);
        }
        None
    }
}

unsafe fn build_rule_info(index: u32, raw_rule: &'static AntlrRuleInfo) -> RuleInfo {
    // SAFETY: `AntlrGrammarInfo::validate` checked `raw_rule.name` as valid UTF-8.
    let name = unsafe { read_required_str(raw_rule.name) };
    // SAFETY: `AntlrGrammarInfo::validate` checked `alt_labels` and its strings.
    let alt_labels: Box<[&'static str]> = unsafe { raw_rule.alt_labels_slice() }
        .iter()
        .map(|&s| unsafe { read_required_str(s) })
        .collect();
    // SAFETY: `AntlrGrammarInfo::validate` checked `label_tables` and all labels.
    let label_tables: Box<[LabelTableInfo]> = unsafe { raw_rule.label_tables_slice() }
        .iter()
        .map(|table| {
            let raw_labels = unsafe { table.labels_slice() };
            let mut labels = Vec::with_capacity(raw_labels.len());
            let mut by_name = FxHashMap::default();
            by_name.reserve(raw_labels.len());
            for (label_idx, &raw_label) in raw_labels.iter().enumerate() {
                let label_name = unsafe { read_required_str(raw_label.name) };
                let kind = LabelKind::from_raw(raw_label.kind)
                    .expect("validated label kind must be known");
                let target_rule = u32::try_from(raw_label.target_rule).ok();
                by_name.insert(label_name, label_idx);
                labels.push(LabelInfo {
                    index: label_idx,
                    name: label_name,
                    kind,
                    target_rule,
                    raw: raw_label,
                });
            }
            LabelTableInfo {
                labels: labels.into_boxed_slice(),
                by_name,
            }
        })
        .collect();

    RuleInfo {
        index,
        name,
        is_entry: raw_rule.is_entry,
        alt_labels,
        label_tables,
    }
}

unsafe fn read_required_str(value: AntlrStr) -> &'static str {
    // SAFETY: `AntlrGrammarInfo::validate` checked `value` as non-null valid UTF-8.
    unsafe { value.as_str() }.expect("validated required AntlrStr must be present")
}

unsafe fn read_optional_str(value: AntlrStr) -> Option<&'static str> {
    // SAFETY: `AntlrGrammarInfo::validate` checked `value` as NULL or valid UTF-8.
    unsafe { value.as_str() }
}

/// A validated grammar exported by a [`GrammarBundle`].
///
/// `Clone` increments two `Arc` counts and does not copy metadata. Every
/// `Grammar` keeps its parent [`GrammarBundle`] loaded until it drops.
#[derive(Clone)]
pub struct Grammar {
    // Field order matters: `inner` drops before `bundle`, so no references into
    // static bundle memory can outlive `bundle`'s keepalive.
    pub(crate) inner: Arc<GrammarInner>,
    pub(crate) bundle: GrammarBundle,
}

impl Grammar {
    /// Returns the name under which the bundle exported this grammar.
    #[inline]
    pub fn name(&self) -> &str {
        &self.inner.name
    }

    /// Returns the declared recognizer name from `AntlrGrammarInfo::name` (for
    /// example `"CSV"` or `"KeywordsParser"`).
    #[inline]
    pub fn declared_name(&self) -> &str {
        self.inner.declared_name
    }

    /// Returns the numeric grammar ID in the parent bundle.
    #[inline]
    pub fn id(&self) -> i32 {
        self.inner.id
    }

    /// Returns the parent [`GrammarBundle`].
    #[inline]
    pub fn bundle(&self) -> &GrammarBundle {
        &self.bundle
    }

    /// Returns all parser rules of this grammar in rule-index order.
    #[inline]
    pub fn rules(&self) -> &[RuleInfo] {
        &self.inner.rules
    }

    /// Returns metadata for the rule at `index`, or `None` when out of range.
    #[inline]
    pub fn rule(&self, index: u32) -> Option<&RuleInfo> {
        self.inner.rules.get(index as usize)
    }

    /// Returns the rule index for `name` in `O(1)` time, or `None`.
    #[inline]
    pub fn rule_index(&self, name: &str) -> Option<u32> {
        self.inner.rule_indices.get(name).copied()
    }

    /// Returns metadata for the rule named `name` in `O(1)` time, or `None`.
    #[inline]
    pub fn rule_by_name(&self, name: &str) -> Option<&RuleInfo> {
        self.rule(self.rule_index(name)?)
    }

    /// Returns the literal token names indexed by token type (for example `Some("','")`).
    #[inline]
    pub fn literal_names(&self) -> &[Option<&str>] {
        &self.inner.literal_names
    }

    /// Returns the symbolic token names indexed by token type (for example `Some("ID")`).
    #[inline]
    pub fn symbolic_names(&self) -> &[Option<&str>] {
        &self.inner.symbolic_names
    }

    /// Returns the display name for `token_type`, or `None` when unknown.
    ///
    /// Returns `Some("EOF")` for [`ANTLR_TOKEN_EOF`]. Otherwise returns the
    /// symbolic name when present, else the literal name.
    pub fn token_name(&self, token_type: i32) -> Option<&str> {
        self.inner.token_name(token_type)
    }

    /// Returns the token type for `name` (`"EOF"`, a symbolic name, or a literal
    /// name) in `O(1)` time, or `None`.
    #[inline]
    pub fn token_type_by_name(&self, name: &str) -> Option<i32> {
        self.inner.token_types_by_name.get(name).copied()
    }
}

impl PartialEq for Grammar {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.inner, &other.inner)
    }
}

impl Eq for Grammar {}

impl Hash for Grammar {
    fn hash<H: Hasher>(&self, state: &mut H) {
        Arc::as_ptr(&self.inner).hash(state);
    }
}

impl fmt::Debug for Grammar {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Grammar")
            .field("name", &self.name())
            .field("declared_name", &self.declared_name())
            .field("id", &self.id())
            .field("rule_count", &self.rules().len())
            .finish()
    }
}
