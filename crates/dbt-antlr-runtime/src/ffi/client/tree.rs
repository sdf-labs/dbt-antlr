//! Zero-copy parse tree views (`Tree`, `NodeView`, `RuleNode`, `TerminalNode`,
//! `ErrorNode`) and iterators over children, tokens, and element labels.

use std::ffi::c_char;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::iter::FusedIterator;
use std::marker::PhantomData;
use std::ops::{Deref, Range};
use std::ptr::{self, NonNull};

use crate::ffi::abi::StringFreeFn;
use crate::ffi::overlay::{
    AntlrToken, AntlrTreeNode, ANTLR_NODE_TAG_FIRST_RULE, ANTLR_NODE_TAG_TERMINAL,
};

use super::error::SyntaxDiagnostic;
use super::expected::{BindError, ExpectedGrammar};
use super::grammar::{LabelInfo, LabelKind, LabelTableInfo, RuleInfo};
use super::labels::{LabelRules, LabelTokens, LabelValue};
use super::session::SessionCore;
use super::token::Token;
use super::typed::TypedNode;

/// Constructs a view from a rule node whose grammar and rule index have already
/// been checked.
pub trait FromRuleTree<'s>: Copy {
    /// Wraps `tree` directly as `Self`.
    ///
    /// # Safety
    ///
    /// `tree` must be a rule node of the grammar and rule that `Self`
    /// represents.
    unsafe fn from_rule_tree_unchecked(tree: Tree<'s>) -> Self;
}

impl<'s> FromRuleTree<'s> for Tree<'s> {
    #[inline]
    unsafe fn from_rule_tree_unchecked(tree: Tree<'s>) -> Self {
        tree
    }
}

/// The kind of a parse tree node.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NodeKind {
    /// A leaf with a token that error recovery skipped or conjured.
    Error,
    /// A leaf with a token that a rule matched.
    Terminal,
    /// A node of a parser rule.
    Rule,
}

/// A classified view of a [`Tree`] node.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NodeView<'s> {
    /// A parser rule node.
    Rule(RuleNode<'s>),
    /// A matched terminal leaf node.
    Terminal(TerminalNode<'s>),
    /// A skipped or conjured error leaf node.
    Error(ErrorNode<'s>),
}

/// A zero-copy view of a parser rule node.
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct RuleNode<'s>(Tree<'s>);

impl<'s> RuleNode<'s> {
    /// Returns the underlying [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    /// Returns the zero-based rule index of this rule node.
    #[inline]
    pub fn rule_index(&self) -> u32 {
        self.0
            .rule_index()
            .expect("RuleNode always wraps a rule node")
    }

    /// Returns the rule name of this rule node.
    #[inline]
    pub fn rule_name(&self) -> &'s str {
        self.0
            .rule_name()
            .expect("RuleNode always wraps a rule node in its grammar")
    }

    /// Returns the [`RuleInfo`] metadata for this rule node.
    #[inline]
    pub fn rule_info(&self) -> &'s RuleInfo {
        self.0
            .rule_info()
            .expect("RuleNode always wraps a rule node in its grammar")
    }
}

impl<'s> FromRuleTree<'s> for RuleNode<'s> {
    #[inline]
    unsafe fn from_rule_tree_unchecked(tree: Tree<'s>) -> Self {
        Self(tree)
    }
}

impl<'s> Deref for RuleNode<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<'s> From<RuleNode<'s>> for Tree<'s> {
    #[inline]
    fn from(node: RuleNode<'s>) -> Self {
        node.0
    }
}

impl fmt::Debug for RuleNode<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<RuleNode {}>", self.rule_name())
    }
}

/// A zero-copy view of a terminal leaf node.
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct TerminalNode<'s>(Tree<'s>);

impl<'s> TerminalNode<'s> {
    /// Returns the underlying [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    /// Returns the matched [`Token`] of this terminal leaf.
    #[inline]
    pub fn symbol(&self) -> Token<'s> {
        self.0
            .symbol()
            .expect("TerminalNode always wraps a leaf node with a non-null token")
    }
}

impl<'s> Deref for TerminalNode<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<'s> From<TerminalNode<'s>> for Tree<'s> {
    #[inline]
    fn from(node: TerminalNode<'s>) -> Self {
        node.0
    }
}

impl fmt::Debug for TerminalNode<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<TerminalNode {:?}>", self.symbol().text())
    }
}

/// A zero-copy view of an error leaf node.
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct ErrorNode<'s>(Tree<'s>);

impl<'s> ErrorNode<'s> {
    /// Returns the underlying [`Tree`] view.
    #[inline]
    pub fn as_tree(self) -> Tree<'s> {
        self.0
    }

    /// Returns the skipped or conjured [`Token`] of this error leaf.
    #[inline]
    pub fn symbol(&self) -> Token<'s> {
        self.0
            .symbol()
            .expect("ErrorNode always wraps a leaf node with a non-null token")
    }
}

impl<'s> Deref for ErrorNode<'s> {
    type Target = Tree<'s>;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<'s> From<ErrorNode<'s>> for Tree<'s> {
    #[inline]
    fn from(node: ErrorNode<'s>) -> Self {
        node.0
    }
}

impl fmt::Debug for ErrorNode<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<ErrorNode {:?}>", self.symbol().text())
    }
}

/// A zero-copy view of a parse tree node owned by a
/// [`ParseSession`](super::ParseSession).
///
/// Two `Tree` values are equal when they view the same node in the same
/// session.
#[derive(Clone, Copy)]
pub struct Tree<'s> {
    session: &'s SessionCore<'s>,
    ptr: NonNull<AntlrTreeNode>,
    leaf_parent: Option<NonNull<AntlrTreeNode>>,
}

// SAFETY: `SessionCore` is `Send + Sync`, and `ptr` / `leaf_parent` point to
// immutable arena-allocated `AntlrTreeNode` values that outlive `'s`.
unsafe impl Send for Tree<'_> {}
// SAFETY: Concurrent shared reads of the parse tree are read-only and
// thread-safe by C ABI contract.
unsafe impl Sync for Tree<'_> {}

impl<'s> Tree<'s> {
    #[inline]
    pub(crate) fn new_unchecked(
        session: &'s SessionCore<'s>,
        ptr: NonNull<AntlrTreeNode>,
        leaf_parent: Option<NonNull<AntlrTreeNode>>,
    ) -> Self {
        Self {
            session,
            ptr,
            leaf_parent,
        }
    }

    #[inline]
    fn node_tag(&self) -> u16 {
        // SAFETY: `self.ptr` points to a live node owned by `self.session`.
        unsafe { AntlrTreeNode::node_tag(self.ptr.as_ptr()) }
    }

    #[inline]
    fn label_tag(&self) -> u16 {
        // SAFETY: `self.ptr` points to a live node owned by `self.session`.
        unsafe { AntlrTreeNode::label_tag(self.ptr.as_ptr()) }
    }

    #[inline]
    fn raw_children(&self) -> &'s [*const AntlrTreeNode] {
        if !self.is_rule() {
            return &[];
        }
        // SAFETY: `self.ptr` points to a live rule node owned by `self.session`.
        unsafe { AntlrTreeNode::rule_children_slice(self.ptr.as_ptr()) }
    }

    /// Returns the [`NodeKind`] of this node.
    #[inline]
    pub fn kind(&self) -> NodeKind {
        let tag = self.node_tag();
        if tag >= ANTLR_NODE_TAG_FIRST_RULE {
            NodeKind::Rule
        } else if tag == ANTLR_NODE_TAG_TERMINAL {
            NodeKind::Terminal
        } else {
            NodeKind::Error
        }
    }

    /// Returns `true` when this node is a parser rule node.
    #[inline]
    pub fn is_rule(&self) -> bool {
        self.node_tag() >= ANTLR_NODE_TAG_FIRST_RULE
    }

    /// Returns `true` when this node is a terminal leaf.
    #[inline]
    pub fn is_terminal(&self) -> bool {
        self.node_tag() == ANTLR_NODE_TAG_TERMINAL
    }

    /// Returns `true` when this node is an error leaf.
    #[inline]
    pub fn is_error(&self) -> bool {
        self.kind() == NodeKind::Error
    }

    /// Classifies this node into a [`NodeView`].
    #[inline]
    pub fn classify(&self) -> NodeView<'s> {
        match self.kind() {
            NodeKind::Rule => NodeView::Rule(RuleNode(*self)),
            NodeKind::Terminal => NodeView::Terminal(TerminalNode(*self)),
            NodeKind::Error => NodeView::Error(ErrorNode(*self)),
        }
    }

    /// Returns this node as a [`RuleNode`] when it is a rule node.
    #[inline]
    pub fn as_rule(&self) -> Option<RuleNode<'s>> {
        self.is_rule().then_some(RuleNode(*self))
    }

    /// Returns this node as a [`TerminalNode`] when it is a terminal leaf.
    #[inline]
    pub fn as_terminal(&self) -> Option<TerminalNode<'s>> {
        self.is_terminal().then_some(TerminalNode(*self))
    }

    /// Returns this node as an [`ErrorNode`] when it is an error leaf.
    #[inline]
    pub fn as_error(&self) -> Option<ErrorNode<'s>> {
        self.is_error().then_some(ErrorNode(*self))
    }

    /// Returns the zero-based rule index of a rule node, or `None` for a leaf.
    #[inline]
    pub fn rule_index(&self) -> Option<u32> {
        // SAFETY: `self.ptr` points to a live node owned by `self.session`.
        unsafe { AntlrTreeNode::rule_index(self.ptr.as_ptr()) }
    }

    /// Returns the rule name of a rule node, or `None` for a leaf.
    #[inline]
    pub fn rule_name(&self) -> Option<&'s str> {
        self.rule_info().map(RuleInfo::name)
    }

    /// Returns the [`RuleInfo`] metadata of a rule node, or `None` for a leaf.
    #[inline]
    pub fn rule_info(&self) -> Option<&'s RuleInfo> {
        self.session.grammar.rule(self.rule_index()?)
    }

    /// Returns the labeled alternative index (`# label`) of a rule node, or
    /// `None` for a leaf or an unlabeled rule context.
    #[inline]
    pub fn alt_label_index(&self) -> Option<u16> {
        let info = self.rule_info()?;
        let tag = self.label_tag();
        if usize::from(tag) < info.alt_labels().len() {
            Some(tag)
        } else {
            None
        }
    }

    /// Returns the `# label` alternative name of a rule node, or `None` for a
    /// leaf or an unlabeled rule context.
    #[inline]
    pub fn alt_label(&self) -> Option<&'s str> {
        let info = self.rule_info()?;
        let tag = self.label_tag();
        info.alt_labels().get(usize::from(tag)).copied()
    }

    /// Returns the ATN state that invoked a rule node, or `-1`.
    #[inline]
    pub fn invoking_state(&self) -> i32 {
        // SAFETY: `self.ptr` points to a live node owned by `self.session`.
        unsafe { AntlrTreeNode::invoking_state(self.ptr.as_ptr()) }
    }

    /// Returns the parent rule node, or `None` for the root node.
    #[inline]
    pub fn parent(&self) -> Option<Tree<'s>> {
        if self.is_rule() {
            // SAFETY: `self.ptr` points to a live rule node owned by `self.session`.
            let parent = unsafe { AntlrTreeNode::rule_body(self.ptr.as_ptr()).parent };
            let ptr = NonNull::new(parent.cast_mut())?;
            Some(Tree::new_unchecked(self.session, ptr, None))
        } else {
            let ptr = self.leaf_parent?;
            Some(Tree::new_unchecked(self.session, ptr, None))
        }
    }

    /// Returns the number of direct children (`0` for a leaf).
    #[inline]
    pub fn len(&self) -> usize {
        self.raw_children().len()
    }

    /// Returns `true` when this node has no children.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Returns the child at `index`, or `None` when out of range.
    #[inline]
    pub fn child(&self, index: usize) -> Option<Tree<'s>> {
        let &raw = self.raw_children().get(index)?;
        let ptr = NonNull::new(raw.cast_mut())?;
        Some(Tree::new_unchecked(self.session, ptr, Some(self.ptr)))
    }

    /// Returns a zero-copy iterator and random-access view over the children of
    /// this node.
    #[inline]
    pub fn children(&self) -> Children<'s> {
        Children {
            session: self.session,
            parent: self.is_rule().then_some(self.ptr),
            raw: self.raw_children(),
        }
    }

    /// Returns the `i`-th direct child rule node with rule index `rule_index`,
    /// or `None`.
    pub fn child_by_rule(&self, rule_index: u32, i: usize) -> Option<Tree<'s>> {
        self.children_by_rule(rule_index).nth(i)
    }

    /// Returns an iterator over direct child rule nodes with rule index
    /// `rule_index`.
    #[inline]
    pub fn children_by_rule(&self, rule_index: u32) -> RuleChildrenIter<'s> {
        let Some(tag) = rule_index
            .checked_add(u32::from(ANTLR_NODE_TAG_FIRST_RULE))
            .and_then(|v| u16::try_from(v).ok())
        else {
            return RuleChildrenIter::empty(self.session);
        };
        // SAFETY: `T = Tree<'s>` accepts any rule node.
        unsafe { RuleChildrenIter::new_unchecked(self.session, self.raw_children(), tag) }
    }

    /// Returns the `i`-th direct child rule node with rule name `rule_name`,
    /// or `None`.
    pub fn child_by_rule_name(&self, rule_name: &str, i: usize) -> Option<Tree<'s>> {
        let rule_index = self.session.grammar.rule_index(rule_name)?;
        self.child_by_rule(rule_index, i)
    }

    /// Returns an iterator over direct child rule nodes with rule name
    /// `rule_name`.
    pub fn children_by_rule_name(&self, rule_name: &str) -> RuleChildrenIter<'s> {
        let Some(rule_index) = self.session.grammar.rule_index(rule_name) else {
            return RuleChildrenIter::empty(self.session);
        };
        self.children_by_rule(rule_index)
    }

    /// Returns the `i`-th direct terminal child token with type `token_type`,
    /// or `None`.
    pub fn token_by_type(&self, token_type: i32, i: usize) -> Option<Token<'s>> {
        self.tokens_by_type(token_type).nth(i)
    }

    /// Returns an iterator over direct terminal child tokens with type
    /// `token_type`.
    #[inline]
    pub fn tokens_by_type(&self, token_type: i32) -> TokensByTypeIter<'s> {
        TokensByTypeIter {
            session: self.session,
            raw: self.raw_children(),
            token_type,
        }
    }

    /// Returns the token of a terminal or error leaf, or `None` for a rule node.
    #[inline]
    pub fn symbol(&self) -> Option<Token<'s>> {
        if self.is_rule() {
            return None;
        }
        // SAFETY: `self.ptr` points to a live leaf node owned by `self.session`.
        let sym = unsafe { AntlrTreeNode::leaf_symbol(self.ptr.as_ptr()) };
        let ptr = NonNull::new(sym.cast_mut())?;
        Some(Token::new_unchecked(self.session, ptr))
    }

    /// Returns the first token of this node, or `None`.
    #[inline]
    pub fn start_token(&self) -> Option<Token<'s>> {
        if !self.is_rule() {
            return self.symbol();
        }
        // SAFETY: `self.ptr` points to a live rule node owned by `self.session`.
        let start = unsafe { AntlrTreeNode::rule_body(self.ptr.as_ptr()).start };
        let ptr = NonNull::new(start.cast_mut())?;
        Some(Token::new_unchecked(self.session, ptr))
    }

    /// Returns the last token of this node, or `None`.
    ///
    /// When a rule matched no token, its stop token comes before its start token
    /// in the token stream.
    #[inline]
    pub fn stop_token(&self) -> Option<Token<'s>> {
        if !self.is_rule() {
            return self.symbol();
        }
        // SAFETY: `self.ptr` points to a live rule node owned by `self.session`.
        let stop = unsafe { AntlrTreeNode::rule_body(self.ptr.as_ptr()).stop };
        let ptr = NonNull::new(stop.cast_mut())?;
        Some(Token::new_unchecked(self.session, ptr))
    }

    /// Returns the exclusive UTF-8 byte range of the session input covered by
    /// this node, or `None` when the node has no input span (for example a
    /// conjured `<missing ...>` token).
    pub fn byte_span(&self) -> Option<Range<usize>> {
        if !self.is_rule() {
            // SAFETY: `self.ptr` points to a live leaf node owned by `self.session`.
            let sym = unsafe { AntlrTreeNode::leaf_symbol(self.ptr.as_ptr()) };
            if sym.is_null() {
                return None;
            }
            // SAFETY: `sym` points to a live token owned by `self.session`.
            let token = unsafe { &*sym };
            return self.session.span_between(token, token);
        }
        // SAFETY: `self.ptr` points to a live rule node owned by `self.session`.
        let body = unsafe { AntlrTreeNode::rule_body(self.ptr.as_ptr()) };
        if body.start.is_null() {
            return None;
        }
        // SAFETY: `body.start` points to a live token owned by `self.session`.
        let start = unsafe { &*body.start };
        if body.stop.is_null() {
            return empty_rule_span(start, self.session.input_str().len());
        }
        // SAFETY: `body.stop` points to a live token owned by `self.session`.
        let stop = unsafe { &*body.stop };
        if stop.token_index < start.token_index {
            return empty_rule_span(start, self.session.input_str().len());
        }
        self.session.span_between(start, stop)
    }

    /// Returns the borrowed input slice covered by this node (with hidden
    /// tokens such as whitespace). Returns `""` when [`Self::byte_span`] is
    /// `None`.
    #[inline]
    pub fn source_text(&self) -> &'s str {
        let Some(span) = self.byte_span() else {
            return "";
        };
        self.session.slice_str(span)
    }

    /// Returns the concatenated texts of all leaf tokens in this subtree.
    ///
    /// Hidden-channel tokens are not leaves and are omitted. Conjured error
    /// leaves contribute their conjured text, and an EOF leaf contributes
    /// `<EOF>`.
    pub fn get_text(&self) -> String {
        if !self.is_rule() {
            return self
                .symbol()
                .map_or_else(String::new, |t| t.text().to_owned());
        }
        let mut out = String::new();
        let mut stack = vec![self.ptr.as_ptr().cast_const()];
        while let Some(node) = stack.pop() {
            // SAFETY: Every pointer pushed onto `stack` is a live node in
            // `self.session`.
            let is_rule = unsafe { AntlrTreeNode::is_rule(node) };
            if !is_rule {
                // SAFETY: `node` is a live leaf node owned by `self.session`.
                let sym = unsafe { AntlrTreeNode::leaf_symbol(node) };
                if let Some(ptr) = NonNull::new(sym.cast_mut()) {
                    out.push_str(Token::new_unchecked(self.session, ptr).text());
                }
                continue;
            }
            // SAFETY: `node` is a live rule node owned by `self.session`.
            let children = unsafe { AntlrTreeNode::rule_children_slice(node) };
            stack.extend(children.iter().rev().copied());
        }
        out
    }

    /// Formats this subtree in LISP notation, for example `(s (e 1) <EOF>)`.
    pub fn to_string_tree(&self) -> String {
        let mut len = 0usize;
        let api = self.session.api();
        // SAFETY: `self.session.raw` is a live session, `self.ptr` is a live
        // node of that session, and `len` is a valid stack out-parameter.
        let text_ptr = unsafe {
            (api.node_to_string_tree)(self.session.raw.as_ptr(), self.ptr.as_ptr(), &raw mut len)
        };
        if text_ptr.is_null() {
            return String::new();
        }
        let _guard = StringFreeGuard {
            free: api.string_free,
            ptr: text_ptr,
            len,
        };
        if len == 0 {
            return String::new();
        }
        // SAFETY: `antlr_node_to_string_tree` returned `len` readable UTF-8
        // bytes valid until `_guard` calls `antlr_string_free`.
        let bytes = unsafe { std::slice::from_raw_parts(text_ptr.cast::<u8>(), len) };
        String::from_utf8_lossy(bytes).into_owned()
    }

    /// Returns the syntax errors of the parse that produced this tree.
    #[inline]
    pub fn syntax_errors(&self) -> &'s [SyntaxDiagnostic] {
        &self.session.syntax_errors
    }

    /// Returns the element-label table for this node's rule context or labeled
    /// alternative, or `None` for a leaf.
    #[inline]
    pub fn label_table(&self) -> Option<&'s LabelTableInfo> {
        let info = self.rule_info()?;
        info.label_table_for_tag(self.label_tag())
    }

    /// Returns an iterator over all element labels `(info, value)` on this node.
    #[inline]
    pub fn labels(&self) -> LabelsIter<'s> {
        let labels = self.label_table().map_or(&[][..], LabelTableInfo::labels);
        LabelsIter {
            node: *self,
            labels,
        }
    }

    /// Returns the value of the element label named `name` in `O(1)` time, or
    /// `None` when this node has no label with that name.
    pub fn label(&self, name: &str) -> Option<LabelValue<'s>> {
        let info = self.label_table()?.by_name(name)?;
        Some(self.read_label(info))
    }

    /// Reads the single token label at `index` in this node's label table, or
    /// `None` when no `Token` label exists at `index` or its value is absent.
    pub fn label_token(&self, index: usize) -> Option<Token<'s>> {
        let info = self.label_table()?.get(index)?;
        if info.kind() != LabelKind::Token {
            return None;
        }
        self.read_label_token(info)
    }

    /// Reads the token list label at `index` in this node's label table, or an
    /// empty [`LabelTokens`] view when no `TokenList` label exists at `index`.
    pub fn label_token_list(&self, index: usize) -> LabelTokens<'s> {
        let Some(info) = self.label_table().and_then(|t| t.get(index)) else {
            return LabelTokens::empty(self.session);
        };
        if info.kind() != LabelKind::TokenList {
            return LabelTokens::empty(self.session);
        }
        self.read_label_token_list(info)
    }

    /// Reads the single rule label at `index` in this node's label table, or
    /// `None` when no `Rule` label exists at `index` or its value is absent.
    pub fn label_rule(&self, index: usize) -> Option<Tree<'s>> {
        let info = self.label_table()?.get(index)?;
        if info.kind() != LabelKind::Rule {
            return None;
        }
        self.read_label_rule(info)
    }

    /// Reads the rule list label at `index` in this node's label table, or an
    /// empty [`LabelRules`] view when no `RuleList` label exists at `index`.
    pub fn label_rule_list(&self, index: usize) -> LabelRules<'s, Tree<'s>> {
        let Some(info) = self.label_table().and_then(|t| t.get(index)) else {
            return LabelRules::empty(self.session);
        };
        if info.kind() != LabelKind::RuleList {
            return LabelRules::empty(self.session);
        }
        self.read_label_rule_list(info)
    }

    pub(crate) fn read_label(&self, info: &'s LabelInfo) -> LabelValue<'s> {
        match info.kind() {
            LabelKind::Token => LabelValue::Token(self.read_label_token(info)),
            LabelKind::TokenList => LabelValue::TokenList(self.read_label_token_list(info)),
            LabelKind::Rule => LabelValue::Rule(self.read_label_rule(info)),
            LabelKind::RuleList => LabelValue::RuleList(self.read_label_rule_list(info)),
        }
    }

    fn read_label_token(&self, info: &'s LabelInfo) -> Option<Token<'s>> {
        // SAFETY: `info` came from `self.label_table()` and has kind `Token`.
        let tok = unsafe { AntlrTreeNode::label_token(self.ptr.as_ptr(), &info.raw) };
        let ptr = NonNull::new(tok.cast_mut())?;
        Some(Token::new_unchecked(self.session, ptr))
    }

    fn read_label_token_list(&self, info: &'s LabelInfo) -> LabelTokens<'s> {
        // SAFETY: `info` came from `self.label_table()` and has kind `TokenList`.
        let list_ptr = unsafe { AntlrTreeNode::label_list(self.ptr.as_ptr(), &info.raw) };
        // SAFETY: `list_ptr` points to a live `AntlrListLabel` in `self.session`.
        let raw = unsafe { (*list_ptr).as_slice() };
        LabelTokens::new(self.session, raw)
    }

    fn read_label_rule(&self, info: &'s LabelInfo) -> Option<Tree<'s>> {
        // SAFETY: `info` came from `self.label_table()` and has kind `Rule`.
        let node = unsafe { AntlrTreeNode::label_rule(self.ptr.as_ptr(), &info.raw) };
        let ptr = NonNull::new(node.cast_mut())?;
        Some(Tree::new_unchecked(self.session, ptr, None))
    }

    fn read_label_rule_list(&self, info: &'s LabelInfo) -> LabelRules<'s, Tree<'s>> {
        // SAFETY: `info` came from `self.label_table()` and has kind `RuleList`.
        let list_ptr = unsafe { AntlrTreeNode::label_list(self.ptr.as_ptr(), &info.raw) };
        // SAFETY: `list_ptr` points to a live `AntlrListLabel` in `self.session`.
        let raw = unsafe { (*list_ptr).as_slice() };
        // SAFETY: `T = Tree<'s>` accepts any rule node, and `info.raw.target_offset`
        // came from the validated descriptor of this label.
        unsafe { LabelRules::new_unchecked(self.session, raw, info.raw.target_offset) }
    }

    pub(crate) fn validate_expected(
        &self,
        expected: &ExpectedGrammar<'_>,
    ) -> Result<(), BindError> {
        self.session.grammar.validate_expected(expected)
    }

    /// Returns a typed iterator over direct child rule nodes with rule index
    /// `T::RULE_INDEX`.
    ///
    /// # Safety
    ///
    /// The caller must make sure that this node's grammar passed
    /// [`Grammar::validate_expected`](super::Grammar::validate_expected) for
    /// the client of `T`.
    #[inline]
    pub unsafe fn children_by_rule_typed<T: TypedNode<'s>>(&self) -> RuleChildrenIter<'s, T> {
        let Some(tag) = T::RULE_INDEX
            .checked_add(u32::from(ANTLR_NODE_TAG_FIRST_RULE))
            .and_then(|v| u16::try_from(v).ok())
        else {
            return RuleChildrenIter::empty(self.session);
        };
        // SAFETY: The caller verified the grammar for `T`, and `tag` matches `T::RULE_INDEX`.
        unsafe { RuleChildrenIter::new_unchecked(self.session, self.raw_children(), tag) }
    }

    /// Returns the `i`-th direct child rule node with rule index
    /// `T::RULE_INDEX`, or `None`.
    ///
    /// # Safety
    ///
    /// The caller must make sure that this node's grammar passed
    /// [`Grammar::validate_expected`](super::Grammar::validate_expected) for
    /// the client of `T`.
    #[inline]
    pub unsafe fn child_by_rule_typed<T: TypedNode<'s>>(&self, i: usize) -> Option<T> {
        // SAFETY: Forwarded from the caller's contract.
        unsafe { self.children_by_rule_typed::<T>() }.nth(i)
    }

    /// Reads the single rule label at `index` as typed node `T`, or `None`.
    ///
    /// # Safety
    ///
    /// The caller must make sure that this node's grammar passed
    /// [`Grammar::validate_expected`](super::Grammar::validate_expected) for
    /// the client of `T` and that label `index` targets `T::RULE_INDEX`.
    #[inline]
    pub unsafe fn label_rule_typed<T: TypedNode<'s>>(&self, index: usize) -> Option<T> {
        let info = self.label_table()?.get(index)?;
        if info.kind() != LabelKind::Rule {
            return None;
        }
        debug_assert_eq!(info.target_rule(), Some(T::RULE_INDEX));
        let tree = self.read_label_rule(info)?;
        // SAFETY: The caller verified the grammar and label target for `T`.
        Some(unsafe { T::from_rule_tree_unchecked(tree) })
    }

    /// Reads the rule list label at `index` as a typed [`LabelRules`] view.
    ///
    /// # Safety
    ///
    /// The caller must make sure that this node's grammar passed
    /// [`Grammar::validate_expected`](super::Grammar::validate_expected) for
    /// the client of `T` and that label `index` targets `T::RULE_INDEX`.
    #[inline]
    pub unsafe fn label_rule_list_typed<T: TypedNode<'s>>(
        &self,
        index: usize,
    ) -> LabelRules<'s, T> {
        let Some(info) = self.label_table().and_then(|t| t.get(index)) else {
            return LabelRules::empty(self.session);
        };
        if info.kind() != LabelKind::RuleList {
            return LabelRules::empty(self.session);
        }
        debug_assert_eq!(info.target_rule(), Some(T::RULE_INDEX));
        // SAFETY: `info` came from `self.label_table()` and has kind `RuleList`.
        let list_ptr = unsafe { AntlrTreeNode::label_list(self.ptr.as_ptr(), &info.raw) };
        // SAFETY: `list_ptr` points to a live `AntlrListLabel` in `self.session`.
        let raw = unsafe { (*list_ptr).as_slice() };
        // SAFETY: The caller verified the grammar and label target for `T`.
        unsafe { LabelRules::new_unchecked(self.session, raw, info.raw.target_offset) }
    }
}

#[inline]
fn empty_rule_span(start: &AntlrToken, input_len: usize) -> Option<Range<usize>> {
    if start.start < 0 {
        return None;
    }
    let begin = (start.start as usize).min(input_len);
    Some(begin..begin)
}

struct StringFreeGuard {
    free: StringFreeFn,
    ptr: *mut c_char,
    len: usize,
}

impl Drop for StringFreeGuard {
    fn drop(&mut self) {
        // SAFETY: `self.ptr` and `self.len` came from `antlr_node_to_string_tree`.
        unsafe {
            (self.free)(self.ptr, self.len);
        }
    }
}

impl PartialEq for Tree<'_> {
    #[inline]
    fn eq(&self, other: &Self) -> bool {
        ptr::eq(self.session, other.session) && self.ptr == other.ptr
    }
}

impl Eq for Tree<'_> {}

impl Hash for Tree<'_> {
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        ptr::from_ref(self.session).hash(state);
        self.ptr.hash(state);
    }
}

impl<'s> IntoIterator for Tree<'s> {
    type Item = Tree<'s>;
    type IntoIter = Children<'s>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.children()
    }
}

impl<'s> IntoIterator for &Tree<'s> {
    type Item = Tree<'s>;
    type IntoIter = Children<'s>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.children()
    }
}

impl fmt::Debug for Tree<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.classify() {
            NodeView::Rule(rule) => write!(f, "<Tree rule {}>", rule.rule_name()),
            NodeView::Terminal(term) => fmt::Debug::fmt(&term, f),
            NodeView::Error(err) => fmt::Debug::fmt(&err, f),
        }
    }
}

/// A zero-copy random-access view and iterator over the direct children of a
/// [`Tree`] node.
#[derive(Clone, Copy)]
pub struct Children<'s> {
    session: &'s SessionCore<'s>,
    parent: Option<NonNull<AntlrTreeNode>>,
    raw: &'s [*const AntlrTreeNode],
}

// SAFETY: `SessionCore` is `Send + Sync`, and `raw` borrows immutable child
// pointers valid for `'s`.
unsafe impl Send for Children<'_> {}
// SAFETY: Concurrent shared access is read-only.
unsafe impl Sync for Children<'_> {}

impl<'s> Children<'s> {
    /// Returns the number of remaining children.
    #[inline]
    pub fn len(&self) -> usize {
        self.raw.len()
    }

    /// Returns `true` when there are no remaining children.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.raw.is_empty()
    }

    /// Returns the child at `index` in `O(1)` time, or `None` when out of range.
    #[inline]
    pub fn get(&self, index: usize) -> Option<Tree<'s>> {
        let &raw = self.raw.get(index)?;
        let ptr = NonNull::new(raw.cast_mut())?;
        Some(Tree::new_unchecked(self.session, ptr, self.parent))
    }
}

impl<'s> Iterator for Children<'s> {
    type Item = Tree<'s>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        while let Some((&first, rest)) = self.raw.split_first() {
            self.raw = rest;
            if let Some(ptr) = NonNull::new(first.cast_mut()) {
                return Some(Tree::new_unchecked(self.session, ptr, self.parent));
            }
        }
        None
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.raw.len();
        (len, Some(len))
    }

    #[inline]
    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        if n >= self.raw.len() {
            self.raw = &[];
            return None;
        }
        self.raw = &self.raw[n..];
        self.next()
    }
}

impl<'s> DoubleEndedIterator for Children<'s> {
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        while let Some((&last, rest)) = self.raw.split_last() {
            self.raw = rest;
            if let Some(ptr) = NonNull::new(last.cast_mut()) {
                return Some(Tree::new_unchecked(self.session, ptr, self.parent));
            }
        }
        None
    }
}

impl ExactSizeIterator for Children<'_> {
    #[inline]
    fn len(&self) -> usize {
        self.raw.len()
    }
}

impl FusedIterator for Children<'_> {}

impl fmt::Debug for Children<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(*self).finish()
    }
}

/// An iterator over direct child rule nodes with a specific rule index.
pub struct RuleChildrenIter<'s, T = Tree<'s>> {
    session: &'s SessionCore<'s>,
    raw: &'s [*const AntlrTreeNode],
    target_tag: u16,
    _marker: PhantomData<fn() -> T>,
}

// SAFETY: `SessionCore` is `Send + Sync`, and `raw` borrows immutable child
// pointers valid for `'s`.
unsafe impl<T> Send for RuleChildrenIter<'_, T> {}
// SAFETY: Concurrent shared access is read-only.
unsafe impl<T> Sync for RuleChildrenIter<'_, T> {}

impl<T> Clone for RuleChildrenIter<'_, T> {
    #[inline]
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for RuleChildrenIter<'_, T> {}

impl<'s, T> RuleChildrenIter<'s, T> {
    /// Constructs an iterator over children with `node_tag == target_tag`.
    ///
    /// # Safety
    ///
    /// `target_tag` must match the rule node type that `T` represents.
    #[inline]
    pub(crate) unsafe fn new_unchecked(
        session: &'s SessionCore<'s>,
        raw: &'s [*const AntlrTreeNode],
        target_tag: u16,
    ) -> Self {
        Self {
            session,
            raw,
            target_tag,
            _marker: PhantomData,
        }
    }

    #[inline]
    pub(crate) fn empty(session: &'s SessionCore<'s>) -> Self {
        Self {
            session,
            raw: &[],
            target_tag: 0,
            _marker: PhantomData,
        }
    }
}

impl<'s, T: FromRuleTree<'s>> Iterator for RuleChildrenIter<'s, T> {
    type Item = T;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        while let Some((&first, rest)) = self.raw.split_first() {
            self.raw = rest;
            let Some(ptr) = NonNull::new(first.cast_mut()) else {
                continue;
            };
            // SAFETY: `first` is a live child node in `self.session`.
            if unsafe { AntlrTreeNode::node_tag(first) } == self.target_tag {
                let tree = Tree::new_unchecked(self.session, ptr, None);
                // SAFETY: `node_tag == self.target_tag` matches `T`.
                return Some(unsafe { T::from_rule_tree_unchecked(tree) });
            }
        }
        None
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, Some(self.raw.len()))
    }
}

impl<'s, T: FromRuleTree<'s>> DoubleEndedIterator for RuleChildrenIter<'s, T> {
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        while let Some((&last, rest)) = self.raw.split_last() {
            self.raw = rest;
            let Some(ptr) = NonNull::new(last.cast_mut()) else {
                continue;
            };
            // SAFETY: `last` is a live child node in `self.session`.
            if unsafe { AntlrTreeNode::node_tag(last) } == self.target_tag {
                let tree = Tree::new_unchecked(self.session, ptr, None);
                // SAFETY: `node_tag == self.target_tag` matches `T`.
                return Some(unsafe { T::from_rule_tree_unchecked(tree) });
            }
        }
        None
    }
}

impl<'s, T: FromRuleTree<'s>> FusedIterator for RuleChildrenIter<'s, T> {}

impl<T> fmt::Debug for RuleChildrenIter<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RuleChildrenIter")
            .field("remaining_children", &self.raw.len())
            .finish()
    }
}

/// An iterator over direct terminal child tokens with a specific token type.
#[derive(Clone, Copy)]
pub struct TokensByTypeIter<'s> {
    session: &'s SessionCore<'s>,
    raw: &'s [*const AntlrTreeNode],
    token_type: i32,
}

// SAFETY: `SessionCore` is `Send + Sync`, and `raw` borrows immutable child
// pointers valid for `'s`.
unsafe impl Send for TokensByTypeIter<'_> {}
// SAFETY: Concurrent shared access is read-only.
unsafe impl Sync for TokensByTypeIter<'_> {}

impl<'s> Iterator for TokensByTypeIter<'s> {
    type Item = Token<'s>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        while let Some((&first, rest)) = self.raw.split_first() {
            self.raw = rest;
            if first.is_null() {
                continue;
            }
            // SAFETY: `first` is a live child node in `self.session`.
            if unsafe { AntlrTreeNode::node_tag(first) } == ANTLR_NODE_TAG_TERMINAL {
                // SAFETY: `first` is a live terminal leaf node.
                let sym = unsafe { AntlrTreeNode::leaf_symbol(first) };
                if let Some(ptr) = NonNull::new(sym.cast_mut()) {
                    let token = Token::new_unchecked(self.session, ptr);
                    if token.token_type() == self.token_type {
                        return Some(token);
                    }
                }
            }
        }
        None
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, Some(self.raw.len()))
    }
}

impl<'s> DoubleEndedIterator for TokensByTypeIter<'s> {
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        while let Some((&last, rest)) = self.raw.split_last() {
            self.raw = rest;
            if last.is_null() {
                continue;
            }
            // SAFETY: `last` is a live child node in `self.session`.
            if unsafe { AntlrTreeNode::node_tag(last) } == ANTLR_NODE_TAG_TERMINAL {
                // SAFETY: `last` is a live terminal leaf node.
                let sym = unsafe { AntlrTreeNode::leaf_symbol(last) };
                if let Some(ptr) = NonNull::new(sym.cast_mut()) {
                    let token = Token::new_unchecked(self.session, ptr);
                    if token.token_type() == self.token_type {
                        return Some(token);
                    }
                }
            }
        }
        None
    }
}

impl FusedIterator for TokensByTypeIter<'_> {}

impl fmt::Debug for TokensByTypeIter<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TokensByTypeIter")
            .field("token_type", &self.token_type)
            .field("remaining_children", &self.raw.len())
            .finish()
    }
}

/// An iterator over all element labels `(&LabelInfo, LabelValue)` of a [`Tree`]
/// node.
#[derive(Clone, Copy)]
pub struct LabelsIter<'s> {
    node: Tree<'s>,
    labels: &'s [LabelInfo],
}

impl<'s> Iterator for LabelsIter<'s> {
    type Item = (&'s LabelInfo, LabelValue<'s>);

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let (first, rest) = self.labels.split_first()?;
        self.labels = rest;
        Some((first, self.node.read_label(first)))
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.labels.len();
        (len, Some(len))
    }

    #[inline]
    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        if n >= self.labels.len() {
            self.labels = &[];
            return None;
        }
        self.labels = &self.labels[n..];
        self.next()
    }
}

impl<'s> DoubleEndedIterator for LabelsIter<'s> {
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        let (last, rest) = self.labels.split_last()?;
        self.labels = rest;
        Some((last, self.node.read_label(last)))
    }
}

impl ExactSizeIterator for LabelsIter<'_> {
    #[inline]
    fn len(&self) -> usize {
        self.labels.len()
    }
}

impl FusedIterator for LabelsIter<'_> {}

impl fmt::Debug for LabelsIter<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LabelsIter")
            .field("remaining", &self.labels.len())
            .finish()
    }
}
