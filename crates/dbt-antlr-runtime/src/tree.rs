//! General AST
use std::any::TypeId;

use std::cell::UnsafeCell;
use std::fmt::{Debug, Formatter};
use std::iter::FusedIterator;
use std::marker::PhantomData;
use std::slice;

use crate::char_stream::InputData;
use crate::errors::ANTLRError;
use crate::int_stream::EOF;
use crate::interval_set::Interval;
use crate::parser_rule_context::{ChildrenIter, ParserRuleContext, TokensIter};
use crate::rule_context::RuleContext;
use crate::token::{CommonToken, Token};
use crate::{cast_unchecked, token_factory, Arena, ArenaList};

#[allow(missing_docs)]
pub trait Tree<'arena>: Sized {
    fn get_parent(&self) -> Option<&'arena Self>;

    fn has_parent(&self) -> bool;

    fn get_child(&self, _i: usize) -> Option<&'arena Self>;

    fn get_child_count(&self) -> usize;

    fn get_children(&self) -> TreeChildren<'_, 'arena, Self>;
}

/// Tree that knows about underlying text
pub trait ParseTree<'input, 'arena>: Tree<'arena> {
    /// Return an {@link Interval} indicating the index in the
    /// {@link TokenStream} of the first and last token associated with this
    /// subtree. If this node is a leaf, then the interval represents a single
    /// token and has interval i..i for token index i.
    fn get_source_interval(&self) -> Interval;

    /// Return combined text of this AST node.
    /// To create resulting string it does traverse whole subtree,
    /// also it includes only tokens added to the parse tree
    ///
    /// Since tokens on hidden channels (e.g. whitespace or comments) are not
    /// added to the parse trees, they will not appear in the output of this
    /// method.
    fn get_text(&self) -> String;
}

/// Helper trait, implemented for all rule context types that can be wrapped
/// inside [TreeNode].
pub trait NodeInner<'input, 'arena, Node, Tok = CommonToken<'input>>
where
    'input: 'arena,
    Node: NodeKindType<'arena, Tok>,
    Tok: Token + 'input,
{
    /// Extract a reference to self from a reference to [TreeNode].
    ///
    /// Used for safe downcasting.
    fn cast_from<'a>(node: &'a TreeNode<'input, 'arena, Node, Tok>) -> Option<&'a Self>
    where
        Self: Sized;

    /// Extract a reference to self from a reference to [TreeNode] without
    /// runtime tag checks.
    ///
    /// # Safety
    /// Caller must ensure `node` holds an instance of `Self`.
    #[inline(always)]
    unsafe fn cast_from_unchecked<'a>(node: &'a TreeNode<'input, 'arena, Node, Tok>) -> &'a Self
    where
        Self: Sized,
    {
        Self::cast_from(node).unwrap_unchecked()
    }

    /// Extract a mutable reference to self from a mutable reference to
    /// [TreeNode].
    ///
    /// Used for safe downcasting.
    fn cast_from_mut<'a>(node: &'a mut TreeNode<'input, 'arena, Node, Tok>) -> Option<&'a mut Self>
    where
        Self: Sized;

    /// Upcast &self back to a `&'arena Node`.
    fn as_node(&self) -> &TreeNode<'input, 'arena, Node, Tok>;

    fn as_node_mut(&mut self) -> &mut TreeNode<'input, 'arena, Node, Tok>;

    /// Iterate over children as [TreeNode]s
    fn iter_child_nodes(&self) -> TreeChildren<'_, 'arena, TreeNode<'input, 'arena, Node, Tok>>;
}

/// Subtrait that describes the offset of a [`NodeInner`] type within its
/// [`TreeNode`].
///
/// This constant is needed to support exposing rule label fields through the C
/// FFI. Rule label fields hold a pointer to a [`NodeInner`] value, for example
/// `&'arena EContextAll`. In order to obtain a pointer to the containing
/// [`TreeNode`], the C ABI subtracts [`Self::NODE_OFFSET`] from this reference.
///
/// This trait is not part of [`NodeInner`], because [`NodeInner`] has to be
/// dyn-compatible, which precludes it from having an associated constant.
pub trait NodeOffset<'input, 'arena, Node, Tok = CommonToken<'input>>:
    NodeInner<'input, 'arena, Node, Tok>
where
    'input: 'arena,
    Node: NodeKindType<'arena, Tok>,
    Tok: Token + 'input,
{
    /// The number of bytes from the start of the [`TreeNode`] to the value
    /// that [`NodeInner::cast_from`] returns.
    const NODE_OFFSET: usize;
}

pub type CtxPtr<'input, 'arena> = *mut (&'input (), *mut &'arena ());

/// The tag type of a [TreeNode].
///
/// Each implementation is a `#[repr(u16)]` enum defined in the generated
/// parser, and each parser contains exactly one [`NodeKindType`]
/// implementation. As such, a [`NodeKindType`] type uniquely identifies a
/// grammar at compile time.
///
/// Its tag values obey the following convention:
///
/// - `0` is the error leaf tag. This is grammar-independent.
/// - `1` is the terminal leaf tag. This is grammar-independent.
/// - A value of `2` or more is a rule context tag. In a generated parser, the
///   rule index of the context is the tag value minus `2`.
pub trait NodeKindType<'arena, Tok = CommonToken<'arena>>:
    Copy + Debug + PartialEq + Eq + 'static
where
    Tok: Token + 'arena,
{
    type Listener: ParseTreeListener<'arena, Self, Tok> + ?Sized;

    fn set_alt_number<'input: 'arena>(
        node: &mut TreeNode<'input, 'arena, Self, Tok>,
        alt_number: i32,
    );

    fn get_rule_index<'input: 'arena>(node: &TreeNode<'input, 'arena, Self, Tok>) -> usize;

    fn get_alt_number<'input: 'arena>(node: &TreeNode<'input, 'arena, Self, Tok>) -> i32;

    fn terminal() -> Self;

    fn error() -> Self;

    fn is_context(&self) -> bool;

    fn enter_rule<'input: 'arena>(
        node: &TreeNode<'input, 'arena, Self, Tok>,
        listener: &mut Self::Listener,
    ) -> Result<(), ANTLRError>;

    fn exit_rule<'input: 'arena>(
        node: &TreeNode<'input, 'arena, Self, Tok>,
        listener: &mut Self::Listener,
    ) -> Result<(), ANTLRError>;

    #[inline]
    fn is_terminal(&self) -> bool {
        *self == Self::terminal()
    }

    #[inline]
    fn is_error(&self) -> bool {
        *self == Self::error()
    }
}

/// The children of a rule context.
pub(crate) type NodeChildren<'input, 'arena, NodeKind, Tok = CommonToken<'input>> =
    ArenaList<'arena, &'arena TreeNode<'input, 'arena, NodeKind, Tok>>;

#[repr(C, align(8))]
pub(crate) struct ParserRuleContextCommon<'input, 'arena, Node, Tok = CommonToken<'input>>
where
    'input: 'arena,
    Node: NodeKindType<'arena, Tok>,
    Tok: Token + 'input,
{
    pub(crate) start: Option<&'arena Tok>,
    pub(crate) stop: Option<&'arena Tok>,
    pub(crate) children: NodeChildren<'input, 'arena, Node, Tok>,
    pub(crate) parent: Option<&'arena TreeNode<'input, 'arena, Node, Tok>>,
}

impl<'input, 'arena, Node, Tok> NodeInner<'input, 'arena, Node, Tok>
    for ParserRuleContextCommon<'input, 'arena, Node, Tok>
where
    'input: 'arena,
    Node: NodeKindType<'arena, Tok>,
    Tok: Token + 'input,
{
    #[inline]
    fn cast_from<'a>(node: &'a TreeNode<'input, 'arena, Node, Tok>) -> Option<&'a Self> {
        node.as_rule_context_common()
    }

    #[inline(always)]
    unsafe fn cast_from_unchecked<'a>(node: &'a TreeNode<'input, 'arena, Node, Tok>) -> &'a Self {
        node.as_rule_context_common_unchecked()
    }

    #[inline]
    fn cast_from_mut<'a>(
        node: &'a mut TreeNode<'input, 'arena, Node, Tok>,
    ) -> Option<&'a mut Self> {
        node.as_rule_context_common_mut()
    }

    #[inline(always)]
    fn as_node(&self) -> &TreeNode<'input, 'arena, Node, Tok> {
        // SAFETY: All `ParserRuleContextCommon` instances sit at `TreeNode::body`
        // inside a `TreeNode` allocated by `Arena`.
        unsafe { TreeNode::from_ctx_ptr(self as *const Self as CtxPtr<'input, 'arena>) }
    }

    #[inline(always)]
    fn as_node_mut(&mut self) -> &mut TreeNode<'input, 'arena, Node, Tok> {
        // SAFETY: All `ParserRuleContextCommon` instances sit at `TreeNode::body`
        // inside a `TreeNode` allocated by `Arena`.
        unsafe { TreeNode::from_ctx_ptr_mut(self as *mut Self as CtxPtr<'input, 'arena>) }
    }

    #[inline]
    fn iter_child_nodes(&self) -> TreeChildren<'_, 'arena, TreeNode<'input, 'arena, Node, Tok>> {
        TreeChildren::new(self.children.as_slice())
    }
}

const _: () = {
    use std::mem::{align_of, offset_of, size_of};

    use crate::arena::NodeAllocLayout;
    use crate::parser_rule_context::BaseParserRuleContext;
    use crate::rule_context::{
        BaseRuleContext, CustomRuleContext, EmptyContextAll, EmptyCustomRuleContext, EmptyNodeKind,
    };

    #[derive(Debug)]
    #[repr(C, align(8))]
    struct Align8Ext<'input, 'arena>(u64, PhantomData<(&'input (), *mut &'arena ())>);

    impl<'input: 'arena, 'arena> CustomRuleContext<'input, 'arena, CommonToken<'input>>
        for Align8Ext<'input, 'arena>
    {
        type NodeKind = EmptyNodeKind;
        fn get_rule_index(&self) -> usize {
            0
        }
        fn node_tag() -> Self::NodeKind {
            EmptyNodeKind::EmptyContext
        }
        fn make_node(
            _arena: &'arena Arena,
            _ctx: BaseParserRuleContext<'input, 'arena, Self, Self::NodeKind, CommonToken<'input>>,
        ) -> *mut TreeNode<'input, 'arena, Self::NodeKind, CommonToken<'input>> {
            unimplemented!()
        }
        fn cast_from<'a>(
            _node: &'a TreeNode<'input, 'arena, Self::NodeKind, CommonToken<'input>>,
        ) -> Option<
            &'a BaseParserRuleContext<'input, 'arena, Self, Self::NodeKind, CommonToken<'input>>,
        > {
            unimplemented!()
        }
        fn cast_from_mut<'a>(
            _node: &'a mut TreeNode<'input, 'arena, Self::NodeKind, CommonToken<'input>>,
        ) -> Option<
            &'a mut BaseParserRuleContext<
                'input,
                'arena,
                Self,
                Self::NodeKind,
                CommonToken<'input>,
            >,
        > {
            unimplemented!()
        }
    }

    type Common = ParserRuleContextCommon<'static, 'static, EmptyNodeKind>;
    type Base = BaseParserRuleContext<
        'static,
        'static,
        EmptyCustomRuleContext<'static, 'static>,
        EmptyNodeKind,
    >;
    type BaseAlign8 =
        BaseParserRuleContext<'static, 'static, Align8Ext<'static, 'static>, EmptyNodeKind>;
    type Node = TreeNode<'static, 'static, EmptyNodeKind>;
    type Leaf = TerminalNode<'static, 'static>;
    type Children = NodeChildren<'static, 'static, EmptyNodeKind>;

    assert!(size_of::<EmptyNodeKind>() == 2);
    assert!(size_of::<Node>() == 8);
    assert!(align_of::<Node>() == 8);
    assert!(offset_of!(Node, label_tag) == 0);
    assert!(offset_of!(Node, node_tag) == 2);
    assert!(offset_of!(Node, invoking_state) == 4);
    assert!(offset_of!(Node, body) == 8);

    assert!(offset_of!(Children, len) == 0);
    assert!(offset_of!(Children, cap) == 4);
    assert!(offset_of!(Children, storage) == 8);

    assert!(align_of::<Common>() == 8);
    assert!(align_of::<Base>() == 8);
    assert!(align_of::<BaseAlign8>() == 8);
    assert!(align_of::<EmptyContextAll<'static, 'static>>() == 8);

    assert!(offset_of!(NodeAllocLayout<Node, Base>, body) == offset_of!(Node, body));
    assert!(offset_of!(NodeAllocLayout<Node, BaseAlign8>, body) == offset_of!(Node, body));
    assert!(offset_of!(Common, start) == offset_of!(Base, start));
    assert!(offset_of!(Common, stop) == offset_of!(Base, stop));
    assert!(offset_of!(Common, children) == offset_of!(Base, children));
    assert!(offset_of!(Common, parent) == offset_of!(Base, base));
    assert!(
        offset_of!(Common, parent)
            == offset_of!(BaseAlign8, base)
                + offset_of!(
                    BaseRuleContext<'static, 'static, Align8Ext<'static, 'static>, EmptyNodeKind>,
                    parent
                )
    );
    assert!(offset_of!(Common, start) == offset_of!(BaseAlign8, start));
    assert!(offset_of!(Common, stop) == offset_of!(BaseAlign8, stop));
    assert!(offset_of!(Common, children) == offset_of!(BaseAlign8, children));
    assert!(
        size_of::<EmptyContextAll<'static, 'static>>() == size_of::<Node>() + size_of::<Base>()
    );

    assert!(offset_of!(Leaf, symbol) == 0);
    assert!(offset_of!(NodeAllocLayout<Node, Leaf>, body) == offset_of!(Node, body));

    #[cfg(target_pointer_width = "64")]
    {
        assert!(size_of::<Children>() == 32);
        assert!(align_of::<Children>() == 8);
        assert!(size_of::<Common>() == 56);
        assert!(offset_of!(Common, start) == 0);
        assert!(offset_of!(Common, stop) == 8);
        assert!(offset_of!(Common, children) == 16);
        assert!(offset_of!(Common, parent) == 48);
        assert!(size_of::<Base>() == 56);
        assert!(size_of::<NodeAllocLayout<Node, Base>>() == 64);
        assert!(size_of::<EmptyContextAll<'static, 'static>>() == 64);
        assert!(size_of::<Leaf>() == 8);
        assert!(align_of::<Leaf>() == 8);
        assert!(size_of::<NodeAllocLayout<Node, Leaf>>() == 16);
    }

    #[cfg(target_pointer_width = "32")]
    {
        assert!(size_of::<Children>() == 24);
        assert!(align_of::<Children>() == 4);
        assert!(size_of::<Common>() == 40);
        assert!(offset_of!(Common, start) == 0);
        assert!(offset_of!(Common, stop) == 4);
        assert!(offset_of!(Common, children) == 8);
        assert!(offset_of!(Common, parent) == 32);
        assert!(size_of::<Base>() == 40);
        assert!(size_of::<NodeAllocLayout<Node, Base>>() == 48);
        assert!(size_of::<EmptyContextAll<'static, 'static>>() == 48);
        assert!(size_of::<Leaf>() == 4);
        assert!(align_of::<Leaf>() == 4);
        assert!(size_of::<NodeAllocLayout<Node, Leaf>>() == 16);
    }
};

#[derive(Debug)]
#[repr(C, align(8))]
pub struct TreeNode<'input, 'arena, NodeKind, Tok = CommonToken<'input>>
where
    'input: 'arena,
    NodeKind: NodeKindType<'arena, Tok>,
    Tok: Token + 'input,
{
    pub(crate) label_tag: u16,
    pub node_tag: NodeKind,
    pub(crate) invoking_state: i32,
    pub(crate) body: UnsafeCell<()>,

    _mark: PhantomData<(&'input Tok, *mut &'arena ())>,
}

impl<'input, 'arena, NodeKind, Tok> TreeNode<'input, 'arena, NodeKind, Tok>
where
    'input: 'arena,
    NodeKind: NodeKindType<'arena, Tok>,
    Tok: Token + 'input,
{
    /// The number of bytes from the start of the node to its body.
    pub(crate) const BODY_OFFSET: usize = std::mem::offset_of!(Self, body);

    #[inline]
    pub fn create_token_node(arena: &'arena Arena, symbol: &'arena Tok) -> *mut Self {
        let header = TreeNode {
            node_tag: NodeKind::terminal(),
            label_tag: 0,
            invoking_state: -1,
            body: UnsafeCell::new(()),
            _mark: PhantomData,
        };
        let leaf = TerminalNode::new(symbol);
        arena.alloc_node(header, leaf)
    }

    #[inline]
    pub fn create_error_node(arena: &'arena Arena, symbol: &'arena Tok) -> *mut Self {
        let header = TreeNode {
            node_tag: NodeKind::error(),
            label_tag: 0,
            invoking_state: -1,
            body: UnsafeCell::new(()),
            _mark: PhantomData,
        };
        let leaf = ErrorNode::new(symbol);
        arena.alloc_node(header, leaf)
    }

    #[inline]
    pub fn node_tag(&self) -> NodeKind {
        self.node_tag
    }

    /// Return the [ParserRuleContext] object associated with this rule node.
    #[inline]
    pub fn get_rule_context(&self) -> &dyn ParserRuleContext<'input, 'arena> {
        self
    }

    /// Return mutable reference to the [ParserRuleContext] object associated
    /// with this rule node.
    #[inline]
    pub fn get_rule_context_mut(&mut self) -> &mut dyn ParserRuleContext<'input, 'arena> {
        self
    }

    #[inline]
    pub fn ctx_ptr(&self) -> CtxPtr<'input, 'arena> {
        self.body.get() as *mut (&'input (), *mut &'arena ())
    }

    pub(crate) fn get_start_token(&self) -> Option<&'arena Tok> {
        self.as_rule_context_common().and_then(|ctx| ctx.start)
    }

    pub(crate) fn get_stop_token(&self) -> Option<&'arena Tok> {
        self.as_rule_context_common().and_then(|ctx| ctx.stop)
    }

    /// # Safety
    /// Caller must ensure that the provided pointer is a valid pointer to a
    /// properly instantiated [NodeInner] object:
    /// - For leaf nodes, it must be created via [TreeNode::create_token_node]
    ///   or [TreeNode::create_error_node];
    /// - For rule context nodes, it must be created via
    ///   [BaseParserRuleContext::create].
    #[inline]
    pub(crate) unsafe fn from_ctx_ptr(ctx_ptr: CtxPtr<'input, 'arena>) -> &'arena Self {
        &*((ctx_ptr as *const u8).sub(std::mem::offset_of!(Self, body)) as *const Self)
    }

    /// # Safety
    /// Caller must ensure that the provided pointer is a valid pointer to a
    /// properly instantiated [NodeInner] object:
    /// - For leaf nodes, it must be created via [TreeNode::create_token_node]
    ///   or [TreeNode::create_error_node];
    /// - For rule context nodes, it must be created via
    ///   [BaseParserRuleContext::create].
    #[inline]
    pub(crate) unsafe fn from_ctx_ptr_mut(ctx_ptr: CtxPtr<'input, 'arena>) -> &'arena mut Self {
        &mut *((ctx_ptr as *const u8).sub(std::mem::offset_of!(Self, body)) as *mut Self)
    }

    #[inline]
    fn as_rule_context_common(
        &self,
    ) -> Option<&ParserRuleContextCommon<'input, 'arena, NodeKind, Tok>> {
        if self.node_tag.is_context() {
            Some(
                cast_unchecked!(self.ctx_ptr() => ParserRuleContextCommon<'input, 'arena, NodeKind, Tok>),
            )
        } else {
            None
        }
    }

    #[inline]
    fn as_rule_context_common_mut(
        &mut self,
    ) -> Option<&mut ParserRuleContextCommon<'input, 'arena, NodeKind, Tok>> {
        if self.node_tag.is_context() {
            Some(
                cast_unchecked!(self.ctx_ptr() => mut ParserRuleContextCommon<'input, 'arena, NodeKind, Tok>),
            )
        } else {
            None
        }
    }

    #[inline(always)]
    pub(crate) unsafe fn as_rule_context_common_unchecked(
        &self,
    ) -> &ParserRuleContextCommon<'input, 'arena, NodeKind, Tok> {
        debug_assert!(self.node_tag.is_context());
        cast_unchecked!(self.ctx_ptr() => ParserRuleContextCommon<'input, 'arena, NodeKind, Tok>)
    }

    #[inline(always)]
    pub(crate) unsafe fn as_rule_context_common_mut_unchecked(
        &mut self,
    ) -> &mut ParserRuleContextCommon<'input, 'arena, NodeKind, Tok> {
        debug_assert!(self.node_tag.is_context());
        cast_unchecked!(self.ctx_ptr() => mut ParserRuleContextCommon<'input, 'arena, NodeKind, Tok>)
    }

    /// Downcast this node to a specific [ParserRuleContext] type without
    /// checking its node tag.
    ///
    /// # Safety
    /// Caller must ensure this node holds an instance of `T`.
    #[inline(always)]
    pub unsafe fn as_rule_context_unchecked<T>(&self) -> &T
    where
        T: ParserRuleContext<'input, 'arena> + NodeInner<'input, 'arena, NodeKind, Tok>,
    {
        T::cast_from_unchecked(self)
    }

    /// Attempt to downcast this node to specific [ParserRuleContext] type
    pub fn as_rule_context<T>(&self) -> Option<&T>
    where
        T: ParserRuleContext<'input, 'arena> + NodeInner<'input, 'arena, NodeKind, Tok>,
    {
        T::cast_from(self)
    }

    /// Attempt to downcast this node to specific [ParserRuleContext] type
    pub fn as_rule_context_mut<T>(&mut self) -> Option<&mut T>
    where
        T: ParserRuleContext<'input, 'arena> + NodeInner<'input, 'arena, NodeKind, Tok>,
    {
        T::cast_from_mut(self)
    }

    /// Downcast this node to terminal node, if the associated context is a
    /// terminal node
    pub fn as_terminal_node(&self) -> Option<&TerminalNode<'input, 'arena, Tok>> {
        TerminalNode::cast_from(self)
    }

    /// Downcast this node to terminal node, if the associated context is a
    /// terminal node
    pub fn as_terminal_node_mut(&mut self) -> Option<&mut TerminalNode<'input, 'arena, Tok>> {
        TerminalNode::cast_from_mut(self)
    }

    /// Downcast this node to error node, if the associated context is an error
    /// node
    pub fn as_error_node(&self) -> Option<&ErrorNode<'input, 'arena, Tok>> {
        ErrorNode::cast_from(self)
    }

    /// Downcast this node to error node, if the associated context is an error
    /// node
    pub fn as_error_node_mut(&mut self) -> Option<&mut ErrorNode<'input, 'arena, Tok>> {
        ErrorNode::cast_from_mut(self)
    }

    // pub fn add_token_node(&self, token: TerminalNode<'input, Self::TF>) { }
    // pub fn add_error_node(&self, bad_token: ErrorNode<'input, Self::TF>) { }

    pub fn set_exception(&self, _e: ANTLRError, _arena: &'arena Arena) {}

    /// Sets internal parser state
    pub fn set_invoking_state(&mut self, s: i32) {
        self.invoking_state = s;
    }

    pub fn set_alt_number(&mut self, _alt_number: i32) {
        NodeKind::set_alt_number(self, _alt_number);
    }

    pub fn set_start(&mut self, t: Option<&'arena Tok>) {
        let Some(ctx) = self.as_rule_context_common_mut() else {
            return;
        };

        ctx.start = t;
    }

    pub fn set_stop(&mut self, t: Option<&'arena Tok>) {
        let Some(ctx) = self.as_rule_context_common_mut() else {
            return;
        };

        ctx.stop = t;
    }

    pub fn remove_last_child(&mut self) {
        let Some(ctx) = self.as_rule_context_common_mut() else {
            return;
        };
        ctx.children.pop();
    }

    /// Drops every child after the first `len` children.
    pub fn truncate_children(&mut self, len: usize) {
        let Some(ctx) = self.as_rule_context_common_mut() else {
            return;
        };
        ctx.children.truncate(len);
    }

    /// Return the direct children of this node as a slice.
    ///
    /// Leaf nodes return an empty slice.
    #[inline]
    pub fn children_slice(&self) -> &[&'arena Self] {
        self.as_rule_context_common()
            .map_or(&[], |ctx| ctx.children.as_slice())
    }

    pub(crate) fn collect_children_text(mut children: &[&'arena Self]) -> String {
        let mut result = String::new();
        let mut stack: Vec<&[&'arena Self]> = Vec::new();
        loop {
            let Some((&first, rest)) = children.split_first() else {
                let Some(next) = stack.pop() else {
                    break;
                };
                children = next;
                continue;
            };
            if let Some(terminal) = first.as_terminal_node() {
                result.push_str(terminal.symbol.get_text());
                children = rest;
            } else if let Some(error) = first.as_error_node() {
                result.push_str(error.symbol.get_text());
                children = rest;
            } else {
                if !rest.is_empty() {
                    stack.push(rest);
                }
                children = first.children_slice();
            }
        }
        result
    }

    /// Returns the `pos`-th direct child node that matches rule context type `T`.
    #[inline]
    pub fn child_of_type<T>(&self, pos: usize) -> Option<&'arena T>
    where
        T: ParserRuleContext<'input, 'arena> + NodeInner<'input, 'arena, NodeKind, Tok>,
    {
        self.children_of_type::<T>().nth(pos)
    }

    /// Returns an iterator over direct child nodes that match rule context type `T`.
    #[inline]
    pub fn children_of_type<T>(&self) -> ChildrenOfType<'_, 'input, 'arena, NodeKind, Tok, T>
    where
        T: ParserRuleContext<'input, 'arena> + NodeInner<'input, 'arena, NodeKind, Tok>,
    {
        ChildrenOfType::new(self.children_slice())
    }

    /// Returns the `pos`-th direct [`TerminalNode`] child with token type `ttype`.
    #[inline]
    pub fn token_of_type(
        &self,
        ttype: i32,
        pos: usize,
    ) -> Option<&'arena TerminalNode<'input, 'arena, Tok>> {
        self.tokens_of_type(ttype).nth(pos)
    }

    /// Returns an iterator over direct [`TerminalNode`] children with token type `ttype`.
    #[inline]
    pub fn tokens_of_type(&self, ttype: i32) -> TokensOfType<'_, 'input, 'arena, NodeKind, Tok> {
        TokensOfType::new(self.children_slice(), ttype)
    }

    pub fn add_child(&mut self, child: &'arena Self, arena: &'arena Arena) {
        let Some(ctx) = self.as_rule_context_common_mut() else {
            return;
        };
        ctx.children.push(child, arena);
    }

    pub fn set_parent(&mut self, parent: Option<&'arena Self>) {
        let Some(ctx) = self.as_rule_context_common_mut() else {
            return;
        };
        ctx.parent = parent;
    }

    pub fn enter_rule(&self, listener: &mut NodeKind::Listener) -> Result<(), ANTLRError> {
        NodeKind::enter_rule(self, listener)
    }

    pub fn exit_rule(&self, listener: &mut NodeKind::Listener) -> Result<(), ANTLRError> {
        NodeKind::exit_rule(self, listener)
    }
}

impl<'input, 'arena, NodeKind, Tok> Tree<'arena> for TreeNode<'input, 'arena, NodeKind, Tok>
where
    'input: 'arena,
    NodeKind: NodeKindType<'arena, Tok>,
    Tok: Token + 'input,
{
    #[inline]
    fn get_parent(&self) -> Option<&'arena Self> {
        self.as_rule_context_common().and_then(|ctx| ctx.parent)
    }

    fn has_parent(&self) -> bool {
        self.get_parent().is_some()
    }

    fn get_child(&self, i: usize) -> Option<&'arena Self> {
        self.as_rule_context_common()
            .and_then(|ctx| ctx.children.get(i).copied())
    }

    #[inline]
    fn get_child_count(&self) -> usize {
        self.as_rule_context_common()
            .map_or(0, |ctx| ctx.children.len())
    }

    #[inline]
    fn get_children(&self) -> TreeChildren<'_, 'arena, Self> {
        TreeChildren::new(self.children_slice())
    }
}

impl<'input, 'arena, Node, Tok> ParseTree<'input, 'arena> for TreeNode<'input, 'arena, Node, Tok>
where
    'input: 'arena,
    Node: NodeKindType<'arena, Tok>,
    Tok: Token,
{
    fn get_source_interval(&self) -> Interval {
        if let Some(terminal) = self.as_terminal_node() {
            Interval::new(
                terminal.symbol.get_start_index() as i32,
                terminal.symbol.get_stop_index() as i32,
            )
        } else if let Some(error) = self.as_error_node() {
            Interval::new(
                error.symbol.get_start_index() as i32,
                error.symbol.get_stop_index() as i32,
            )
        } else {
            let ctx = self
                .as_rule_context_common()
                .expect("Can only be rule context at this point");
            match (ctx.start, ctx.stop) {
                (Some(start), Some(stop)) => {
                    Interval::new(start.get_start_index() as i32, stop.get_stop_index() as i32)
                }
                _ => Interval::invalid(),
            }
        }
    }

    fn get_text(&self) -> String {
        if let Some(terminal) = self.as_terminal_node() {
            return terminal.get_text();
        } else if let Some(error) = self.as_error_node() {
            return error.get_text();
        }

        Self::collect_children_text(self.children_slice())
    }
}

impl<'input, 'arena, NodeKind, Tok> RuleContext<'arena> for TreeNode<'input, 'arena, NodeKind, Tok>
where
    'input: 'arena,
    NodeKind: NodeKindType<'arena, Tok>,
    Tok: Token,
{
    fn get_rule_index(&self) -> usize {
        NodeKind::get_rule_index(self)
    }

    fn get_alt_number(&self) -> i32 {
        NodeKind::get_alt_number(self)
    }

    #[inline]
    fn get_invoking_state(&self) -> i32 {
        self.invoking_state
    }

    fn get_parent_ctx(&self) -> Option<&'arena dyn RuleContext<'arena>> {
        self.get_parent()
            .map(|p| p as &'arena dyn RuleContext<'arena>)
    }

    fn get_node_text(&self, rule_names: &[&str]) -> String {
        if let Some(terminal) = self.as_terminal_node() {
            return terminal.symbol.get_text().to_display();
        }
        if let Some(error) = self.as_error_node() {
            return error.symbol.get_text().to_display();
        }
        let rule_name = rule_names[self.get_rule_index()];
        let alt_number = self.get_alt_number();
        if alt_number != crate::atn::INVALID_ALT {
            return format!("{}:{}", rule_name, alt_number);
        }
        rule_name.to_owned()
    }
}

impl<'input, 'arena, Node, Tok> ParserRuleContext<'input, 'arena>
    for TreeNode<'input, 'arena, Node, Tok>
where
    'input: 'arena,
    Node: NodeKindType<'arena, Tok>,
    Tok: Token,
{
    fn get_text(&self) -> String {
        ParseTree::get_text(self)
    }

    fn get_child_count(&self) -> usize {
        Tree::get_child_count(self)
    }

    fn start(&self) -> &'arena dyn Token {
        if let Some(terminal) = self.as_terminal_node() {
            return terminal.symbol;
        } else if let Some(error) = self.as_error_node() {
            return error.symbol;
        }
        let ctx = self
            .as_rule_context_common()
            .expect("Can only be rule context at this point");
        ctx.start.map_or_else(
            || token_factory::invalid() as &dyn Token,
            |t| t as &dyn Token,
        )
    }

    fn stop(&self) -> &'arena dyn Token {
        if let Some(terminal) = self.as_terminal_node() {
            return terminal.symbol;
        } else if let Some(error) = self.as_error_node() {
            return error.symbol;
        }
        let ctx = self
            .as_rule_context_common()
            .expect("Can only be rule context at this point");
        ctx.stop.map_or_else(
            || token_factory::invalid() as &dyn Token,
            |t| t as &dyn Token,
        )
    }

    fn get_parent_ctx(&self) -> Option<&'arena dyn ParserRuleContext<'input, 'arena>> {
        self.get_parent()
            .map(|p| p as &'arena dyn ParserRuleContext<'input, 'arena>)
    }

    fn get_child_ctx(&self, i: usize) -> Option<&'arena dyn ParserRuleContext<'input, 'arena>> {
        self.get_child(i)
            .map(|child| child as &'arena dyn ParserRuleContext<'input, 'arena>)
    }

    fn iter_children<'a>(&'a self) -> ChildrenIter<'a, 'input, 'arena>
    where
        'input: 'a,
        'arena: 'a,
    {
        ChildrenIter::new(self)
    }

    fn get_token(&self, ttype: i32, pos: usize) -> Option<&'arena dyn Token> {
        self.token_of_type(ttype, pos)
            .map(|t| t.symbol as &'arena dyn Token)
    }

    fn get_tokens<'a>(&'a self, ttype: i32) -> TokensIter<'a, 'input, 'arena>
    where
        'input: 'a,
        'arena: 'a,
    {
        TokensIter::new(self, ttype)
    }

    #[inline]
    fn as_terminal_token(&self) -> Option<&'arena dyn Token> {
        self.as_terminal_node()
            .map(|t| t.symbol as &'arena dyn Token)
    }
}

#[doc(hidden)]
#[derive(Debug)]
pub struct NoError;

#[doc(hidden)]
#[derive(Debug)]
pub struct IsError;

/// Generic leaf AST node
#[repr(C)]
pub struct LeafNodeInner<'input, 'arena, E, Tok>
where
    'input: 'arena,
    Tok: Token + 'input,
    E: 'static,
{
    /// Token, this leaf consist of
    pub symbol: &'arena Tok,
    iserror: PhantomData<(E, &'input ())>,
}

impl<'input, 'arena, E, Tok> RuleContext<'arena> for LeafNodeInner<'input, 'arena, E, Tok>
where
    'input: 'arena,
    E: 'static,
    Tok: Token + 'input,
{
    fn get_rule_index(&self) -> usize {
        usize::MAX
    }

    fn get_alt_number(&self) -> i32 {
        crate::atn::INVALID_ALT
    }

    fn get_node_text(&self, _rule_names: &[&str]) -> String {
        self.symbol.get_text().to_display()
    }

    fn get_invoking_state(&self) -> i32 {
        -1
    }

    fn get_parent_ctx(&self) -> Option<&'arena dyn RuleContext<'arena>> {
        None
    }
}

impl<'input, 'arena, E, Tok> ParserRuleContext<'input, 'arena>
    for LeafNodeInner<'input, 'arena, E, Tok>
where
    'input: 'arena,
    E: 'static,
    Tok: Token + 'input,
{
    fn get_text(&self) -> String {
        self.symbol.get_text().to_display()
    }

    fn get_child_count(&self) -> usize {
        0
    }

    fn iter_children<'a>(&'a self) -> ChildrenIter<'a, 'input, 'arena>
    where
        'input: 'a,
        'arena: 'a,
    {
        ChildrenIter::new(self)
    }

    fn get_token(&self, _ttype: i32, _pos: usize) -> Option<&'arena dyn Token> {
        None
    }

    fn get_tokens<'a>(&'a self, ttype: i32) -> TokensIter<'a, 'input, 'arena>
    where
        'input: 'a,
        'arena: 'a,
    {
        TokensIter::new(self, ttype)
    }

    #[inline]
    fn as_terminal_token(&self) -> Option<&'arena dyn Token> {
        if TypeId::of::<E>() == TypeId::of::<NoError>() {
            Some(self.symbol)
        } else {
            None
        }
    }

    fn start(&self) -> &'arena dyn Token {
        self.symbol
    }

    fn stop(&self) -> &'arena dyn Token {
        self.symbol
    }
}

impl<'input, 'arena, Node, Tok> NodeInner<'input, 'arena, Node, Tok>
    for LeafNodeInner<'input, 'arena, NoError, Tok>
where
    'input: 'arena,
    Node: NodeKindType<'arena, Tok>,
    Tok: Token + 'input,
{
    fn cast_from<'a>(node: &'a TreeNode<'input, 'arena, Node, Tok>) -> Option<&'a Self>
    where
        Self: Sized,
    {
        if node.node_tag.is_terminal() {
            Some(unsafe { &*(node.ctx_ptr() as *const Self) })
        } else {
            None
        }
    }

    fn cast_from_mut<'a>(node: &'a mut TreeNode<'input, 'arena, Node, Tok>) -> Option<&'a mut Self>
    where
        Self: Sized,
    {
        if node.node_tag.is_terminal() {
            Some(unsafe { &mut *(node.ctx_ptr() as *mut Self) })
        } else {
            None
        }
    }

    fn as_node(&self) -> &TreeNode<'input, 'arena, Node, Tok> {
        // SAFETY: All [NodeInner] instances are allocated by
        // [Arena::alloc_node] with a valid [RuleNodeImpl] header
        unsafe { TreeNode::from_ctx_ptr(self as *const Self as CtxPtr<'input, 'arena>) }
    }

    fn as_node_mut(&mut self) -> &mut TreeNode<'input, 'arena, Node, Tok> {
        // SAFETY: All [NodeInner] instances are allocated by
        // [Arena::alloc_node] with a valid [RuleNodeImpl] header
        unsafe { TreeNode::from_ctx_ptr_mut(self as *mut Self as CtxPtr<'input, 'arena>) }
    }

    #[inline]
    fn iter_child_nodes(&self) -> TreeChildren<'_, 'arena, TreeNode<'input, 'arena, Node, Tok>> {
        TreeChildren::empty()
    }
}

impl<'input, 'arena, Node, Tok> NodeInner<'input, 'arena, Node, Tok>
    for LeafNodeInner<'input, 'arena, IsError, Tok>
where
    'input: 'arena,
    Node: NodeKindType<'arena, Tok>,
    Tok: Token + 'input,
{
    fn cast_from<'a>(node: &'a TreeNode<'input, 'arena, Node, Tok>) -> Option<&'a Self>
    where
        Self: Sized,
    {
        if node.node_tag.is_error() {
            Some(unsafe { &*(node.ctx_ptr() as *const Self) })
        } else {
            None
        }
    }

    fn cast_from_mut<'a>(node: &'a mut TreeNode<'input, 'arena, Node, Tok>) -> Option<&'a mut Self>
    where
        Self: Sized,
    {
        if node.node_tag.is_error() {
            Some(unsafe { &mut *(node.ctx_ptr() as *mut Self) })
        } else {
            None
        }
    }

    fn as_node(&self) -> &TreeNode<'input, 'arena, Node, Tok> {
        // SAFETY: All [NodeInner] instances are allocated by
        // [Arena::alloc_node] with a valid [RuleNodeImpl] header
        unsafe { TreeNode::from_ctx_ptr(self as *const Self as CtxPtr<'input, 'arena>) }
    }

    fn as_node_mut(&mut self) -> &mut TreeNode<'input, 'arena, Node, Tok> {
        // SAFETY: All [NodeInner] instances are allocated by
        // [Arena::alloc_node] with a valid [RuleNodeImpl] header
        unsafe { TreeNode::from_ctx_ptr_mut(self as *mut Self as CtxPtr<'input, 'arena>) }
    }

    #[inline]
    fn iter_child_nodes(&self) -> TreeChildren<'_, 'arena, TreeNode<'input, 'arena, Node, Tok>> {
        TreeChildren::empty()
    }
}

impl<'input, 'arena, E, Tok> Debug for LeafNodeInner<'input, 'arena, E, Tok>
where
    E: 'static,
    Tok: Token + 'input,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        if self.symbol.get_token_type() == EOF {
            f.write_str("<EOF>")
        } else {
            let a = self.symbol.get_text().to_display();
            f.write_str(&a)
        }
    }
}

impl<'input, 'arena, E, Tok> LeafNodeInner<'input, 'arena, E, Tok>
where
    'input: 'arena,
    E: 'static,
    Tok: Token + 'input,
{
    /// Creates new leaf node
    ///
    /// Note: [LeafNodeInner] can not exist as a standalone entity, this
    /// constructor can only be called from [RuleNodeImpl::create_token_node] or
    /// [RuleNodeImpl::create_error_node]
    fn new(symbol: &'arena Tok) -> Self {
        Self {
            symbol,
            iserror: Default::default(),
        }
    }
}

/// non-error AST leaf node
pub type TerminalNode<'input, 'arena, Tok = CommonToken<'input>> =
    LeafNodeInner<'input, 'arena, NoError, Tok>;

/// # Error Leaf
/// Created for each token created or consumed during recovery
pub type ErrorNode<'input, 'arena, Tok = CommonToken<'input>> =
    LeafNodeInner<'input, 'arena, IsError, Tok>;

/// Iterator over direct child references stored in a tree node.
pub struct TreeChildren<'a, 'arena, T> {
    iter: slice::Iter<'a, &'arena T>,
}

impl<'a, 'arena, T> TreeChildren<'a, 'arena, T> {
    #[inline]
    pub(crate) fn new(children: &'a [&'arena T]) -> Self {
        Self {
            iter: children.iter(),
        }
    }

    /// Returns an empty iterator.
    #[inline]
    pub fn empty() -> Self {
        Self { iter: [].iter() }
    }

    /// Returns the remaining children as a slice.
    #[inline]
    pub fn as_slice(&self) -> &'a [&'arena T] {
        self.iter.as_slice()
    }
}

impl<T> Default for TreeChildren<'_, '_, T> {
    #[inline]
    fn default() -> Self {
        Self::empty()
    }
}

impl<T> Clone for TreeChildren<'_, '_, T> {
    #[inline]
    fn clone(&self) -> Self {
        Self {
            iter: self.iter.clone(),
        }
    }
}

impl<T: Debug> Debug for TreeChildren<'_, '_, T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.iter.clone().copied()).finish()
    }
}

impl<'arena, T> Iterator for TreeChildren<'_, 'arena, T> {
    type Item = &'arena T;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next().copied()
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.iter.size_hint()
    }

    #[inline]
    fn count(self) -> usize {
        self.iter.len()
    }

    #[inline]
    fn nth(&mut self, n: usize) -> Option<Self::Item> {
        self.iter.nth(n).copied()
    }

    #[inline]
    fn last(mut self) -> Option<Self::Item> {
        self.next_back()
    }

    #[inline]
    fn fold<B, F>(self, init: B, mut f: F) -> B
    where
        F: FnMut(B, Self::Item) -> B,
    {
        self.iter.fold(init, |acc, &item| f(acc, item))
    }
}

impl<'arena, T> DoubleEndedIterator for TreeChildren<'_, 'arena, T> {
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        self.iter.next_back().copied()
    }

    #[inline]
    fn nth_back(&mut self, n: usize) -> Option<Self::Item> {
        self.iter.nth_back(n).copied()
    }

    #[inline]
    fn rfold<B, F>(self, init: B, mut f: F) -> B
    where
        F: FnMut(B, Self::Item) -> B,
    {
        self.iter.rfold(init, |acc, &item| f(acc, item))
    }
}

impl<T> ExactSizeIterator for TreeChildren<'_, '_, T> {
    #[inline]
    fn len(&self) -> usize {
        self.iter.len()
    }
}

impl<T> FusedIterator for TreeChildren<'_, '_, T> {}

/// Iterator over direct child nodes that match rule context type `T`.
pub struct ChildrenOfType<'a, 'input, 'arena, Node, Tok, T>
where
    'input: 'arena,
    Node: NodeKindType<'arena, Tok>,
    Tok: Token + 'input,
{
    iter: slice::Iter<'a, &'arena TreeNode<'input, 'arena, Node, Tok>>,
    _marker: PhantomData<fn() -> &'arena T>,
}

impl<'a, 'input, 'arena, Node, Tok, T> ChildrenOfType<'a, 'input, 'arena, Node, Tok, T>
where
    'input: 'arena,
    Node: NodeKindType<'arena, Tok>,
    Tok: Token + 'input,
{
    #[inline]
    pub(crate) fn new(children: &'a [&'arena TreeNode<'input, 'arena, Node, Tok>]) -> Self {
        Self {
            iter: children.iter(),
            _marker: PhantomData,
        }
    }
}

impl<'input, 'arena, Node, Tok, T> Clone for ChildrenOfType<'_, 'input, 'arena, Node, Tok, T>
where
    'input: 'arena,
    Node: NodeKindType<'arena, Tok>,
    Tok: Token + 'input,
{
    #[inline]
    fn clone(&self) -> Self {
        Self {
            iter: self.iter.clone(),
            _marker: PhantomData,
        }
    }
}

impl<'input, 'arena, Node, Tok, T> Debug for ChildrenOfType<'_, 'input, 'arena, Node, Tok, T>
where
    'input: 'arena,
    Node: NodeKindType<'arena, Tok>,
    Tok: Token + 'input,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChildrenOfType")
            .field("remaining_children", &self.iter.len())
            .finish()
    }
}

impl<'input, 'arena, Node, Tok, T> Iterator for ChildrenOfType<'_, 'input, 'arena, Node, Tok, T>
where
    'input: 'arena,
    Node: NodeKindType<'arena, Tok>,
    Tok: Token + 'input,
    T: ParserRuleContext<'input, 'arena> + NodeInner<'input, 'arena, Node, Tok>,
{
    type Item = &'arena T;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        for child in self.iter.by_ref() {
            if let Some(ctx) = child.as_rule_context::<T>() {
                return Some(ctx);
            }
        }
        None
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, Some(self.iter.len()))
    }
}

impl<'input, 'arena, Node, Tok, T> DoubleEndedIterator
    for ChildrenOfType<'_, 'input, 'arena, Node, Tok, T>
where
    'input: 'arena,
    Node: NodeKindType<'arena, Tok>,
    Tok: Token + 'input,
    T: ParserRuleContext<'input, 'arena> + NodeInner<'input, 'arena, Node, Tok>,
{
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        while let Some(child) = self.iter.next_back() {
            if let Some(ctx) = child.as_rule_context::<T>() {
                return Some(ctx);
            }
        }
        None
    }
}

impl<'input, 'arena, Node, Tok, T> FusedIterator
    for ChildrenOfType<'_, 'input, 'arena, Node, Tok, T>
where
    'input: 'arena,
    Node: NodeKindType<'arena, Tok>,
    Tok: Token + 'input,
    T: ParserRuleContext<'input, 'arena> + NodeInner<'input, 'arena, Node, Tok>,
{
}

/// Iterator over direct [`TerminalNode`] children that match a token type.
pub struct TokensOfType<'a, 'input, 'arena, Node, Tok>
where
    'input: 'arena,
    Node: NodeKindType<'arena, Tok>,
    Tok: Token + 'input,
{
    iter: slice::Iter<'a, &'arena TreeNode<'input, 'arena, Node, Tok>>,
    ttype: i32,
}

impl<'a, 'input, 'arena, Node, Tok> TokensOfType<'a, 'input, 'arena, Node, Tok>
where
    'input: 'arena,
    Node: NodeKindType<'arena, Tok>,
    Tok: Token + 'input,
{
    #[inline]
    pub(crate) fn new(
        children: &'a [&'arena TreeNode<'input, 'arena, Node, Tok>],
        ttype: i32,
    ) -> Self {
        Self {
            iter: children.iter(),
            ttype,
        }
    }
}

impl<'input, 'arena, Node, Tok> Clone for TokensOfType<'_, 'input, 'arena, Node, Tok>
where
    'input: 'arena,
    Node: NodeKindType<'arena, Tok>,
    Tok: Token + 'input,
{
    #[inline]
    fn clone(&self) -> Self {
        Self {
            iter: self.iter.clone(),
            ttype: self.ttype,
        }
    }
}

impl<'input, 'arena, Node, Tok> Debug for TokensOfType<'_, 'input, 'arena, Node, Tok>
where
    'input: 'arena,
    Node: NodeKindType<'arena, Tok>,
    Tok: Token + 'input,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TokensOfType")
            .field("ttype", &self.ttype)
            .field("remaining_children", &self.iter.len())
            .finish()
    }
}

impl<'input, 'arena, Node, Tok> Iterator for TokensOfType<'_, 'input, 'arena, Node, Tok>
where
    'input: 'arena,
    Node: NodeKindType<'arena, Tok>,
    Tok: Token + 'input,
{
    type Item = &'arena TerminalNode<'input, 'arena, Tok>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        for child in self.iter.by_ref() {
            if let Some(terminal) = child.as_terminal_node() {
                if terminal.symbol.get_token_type() == self.ttype {
                    return Some(terminal);
                }
            }
        }
        None
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, Some(self.iter.len()))
    }
}

impl<'input, 'arena, Node, Tok> DoubleEndedIterator for TokensOfType<'_, 'input, 'arena, Node, Tok>
where
    'input: 'arena,
    Node: NodeKindType<'arena, Tok>,
    Tok: Token + 'input,
{
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        while let Some(child) = self.iter.next_back() {
            if let Some(terminal) = child.as_terminal_node() {
                if terminal.symbol.get_token_type() == self.ttype {
                    return Some(terminal);
                }
            }
        }
        None
    }
}

impl<'input, 'arena, Node, Tok> FusedIterator for TokensOfType<'_, 'input, 'arena, Node, Tok>
where
    'input: 'arena,
    Node: NodeKindType<'arena, Tok>,
    Tok: Token + 'input,
{
}

pub trait ParseTreeVisitor<'input, 'arena, Node, Tok>
where
    'input: 'arena,
    Node: NodeKindType<'arena, Tok>,
    Tok: Token + 'input,
{
    type Return: Default;

    fn visit(
        &mut self,
        node: &TreeNode<'input, 'arena, Node, Tok>,
    ) -> Result<Self::Return, ANTLRError>;

    /// Called on terminal(leaf) node
    fn visit_terminal(
        &mut self,
        _node: &TerminalNode<'input, 'arena, Tok>,
    ) -> Result<Self::Return, ANTLRError> {
        Ok(Self::Return::default())
    }

    /// Called on error node
    fn visit_error_node(
        &mut self,
        _node: &ErrorNode<'input, 'arena, Tok>,
    ) -> Result<Self::Return, ANTLRError> {
        Ok(Self::Return::default())
    }

    fn visit_children(
        &mut self,
        node: &dyn NodeInner<'input, 'arena, Node, Tok>,
    ) -> Result<Self::Return, ANTLRError> {
        let mut result = Self::Return::default();
        for child in node.iter_child_nodes() {
            if !self.should_visit_next_child(child, &result) {
                break;
            }

            let child_result = self.visit(child)?;
            result = self.aggregate_results(result, child_result)?;
        }
        Ok(result)
    }

    fn aggregate_results(
        &self,
        _aggregate: Self::Return,
        next: Self::Return,
    ) -> Result<Self::Return, ANTLRError> {
        Ok(next)
    }

    fn should_visit_next_child(
        &self,
        _node: &TreeNode<'input, 'arena, Node, Tok>,
        _current: &Self::Return,
    ) -> bool {
        true
    }
}

/// Base parse listener interface
pub trait ParseTreeListener<'arena, Node, Tok>
where
    Node: NodeKindType<'arena, Tok>,
    Tok: Token + 'arena,
{
    /// Called when parser creates terminal node
    fn visit_terminal(&mut self, _node: &TerminalNode<'_, 'arena, Tok>) -> Result<(), ANTLRError> {
        Ok(())
    }

    /// Called when parser creates error node
    fn visit_error_node(&mut self, _node: &ErrorNode<'_, 'arena, Tok>) -> Result<(), ANTLRError> {
        Ok(())
    }

    /// Called when parser enters any rule node
    fn enter_every_rule(
        &mut self,
        _ctx: &TreeNode<'_, 'arena, Node, Tok>,
    ) -> Result<(), ANTLRError> {
        Ok(())
    }

    /// Called when parser exits any rule node
    fn exit_every_rule(
        &mut self,
        _ctx: &TreeNode<'_, 'arena, Node, Tok>,
    ) -> Result<(), ANTLRError> {
        Ok(())
    }
}

/// Helper struct to accept parse listener on already generated tree
#[derive(Debug)]
pub struct ParseTreeWalker;

impl ParseTreeWalker {
    /// Walks recursively over tree `t` with `listener`
    pub fn walk<'input, 'arena, Node, Tok>(
        mut listener: Box<Node::Listener>,
        t: &TreeNode<'input, 'arena, Node, Tok>,
    ) -> Result<Box<Node::Listener>, ANTLRError>
    where
        'input: 'arena,
        Node: NodeKindType<'arena, Tok>,
        Tok: Token + 'input,
    {
        if let Some(terminal) = t.as_terminal_node() {
            listener.visit_terminal(terminal)?;
            return Ok(listener);
        }
        if let Some(error) = t.as_error_node() {
            listener.visit_error_node(error)?;
            return Ok(listener);
        }

        Self::enter_rule(&mut *listener, t)?;
        for child in t.get_children() {
            listener = Self::walk(listener, child)?;
        }
        Self::exit_rule(&mut *listener, t)?;

        Ok(listener)
    }

    fn enter_rule<'input, 'arena, Node, Tok>(
        listener: &mut Node::Listener,
        t: &TreeNode<'input, 'arena, Node, Tok>,
    ) -> Result<(), ANTLRError>
    where
        'input: 'arena,
        Node: NodeKindType<'arena, Tok>,
        Tok: Token + 'input,
    {
        listener.enter_every_rule(t)?;
        t.enter_rule(listener)
    }

    fn exit_rule<'input, 'arena, Node, Tok>(
        listener: &mut Node::Listener,
        t: &TreeNode<'input, 'arena, Node, Tok>,
    ) -> Result<(), ANTLRError>
    where
        'input: 'arena,
        Node: NodeKindType<'arena, Tok>,
        Tok: Token + 'input,
    {
        t.exit_rule(listener)?;
        listener.exit_every_rule(t)
    }
}

#[cfg(test)]
mod tests {
    use std::mem::{align_of, offset_of, size_of};
    use std::ptr;

    use super::*;
    use crate::parser_rule_context::BaseParserRuleContext;
    use crate::rule_context::{EmptyCustomRuleContext, EmptyNodeKind};
    use crate::token::CommonToken;

    fn make_token<'arena>(
        arena: &'arena Arena,
        source: &'arena crate::token::SourceInfo<'arena>,
        idx: i32,
    ) -> &'arena CommonToken<'arena> {
        arena.alloc_token(CommonToken::new_slice(source, 1, 0, idx, 0, 0))
    }

    fn make_terminal<'arena>(
        arena: &'arena Arena,
        source: &'arena crate::token::SourceInfo<'arena>,
        idx: i32,
    ) -> &'arena TreeNode<'arena, 'arena, EmptyNodeKind, CommonToken<'arena>> {
        let tok = make_token(arena, source, idx);
        let ptr = TreeNode::<EmptyNodeKind, CommonToken<'arena>>::create_token_node(arena, tok);
        // SAFETY: `create_token_node` allocates a valid `TreeNode` in `arena`.
        unsafe { &*ptr }
    }

    #[test]
    fn layout_matches_base_parser_rule_context() {
        type Common<'i, 'a> = ParserRuleContextCommon<'i, 'a, EmptyNodeKind>;
        type Base<'i, 'a> =
            BaseParserRuleContext<'i, 'a, EmptyCustomRuleContext<'i, 'a>, EmptyNodeKind>;
        type Node<'i, 'a> = TreeNode<'i, 'a, EmptyNodeKind>;

        #[cfg(target_pointer_width = "64")]
        {
            assert_eq!(size_of::<NodeChildren<'_, '_, EmptyNodeKind>>(), 32);
            assert_eq!(align_of::<NodeChildren<'_, '_, EmptyNodeKind>>(), 8);
            assert_eq!(size_of::<Common<'_, '_>>(), 56);
            assert_eq!(size_of::<Base<'_, '_>>(), 56);
            assert_eq!(
                size_of::<crate::arena::NodeAllocLayout<Node<'_, '_>, Base<'_, '_>>>(),
                64
            );
        }

        #[cfg(target_pointer_width = "32")]
        {
            assert_eq!(size_of::<NodeChildren<'_, '_, EmptyNodeKind>>(), 24);
            assert_eq!(align_of::<NodeChildren<'_, '_, EmptyNodeKind>>(), 4);
            assert_eq!(size_of::<Common<'_, '_>>(), 40);
            assert_eq!(size_of::<Base<'_, '_>>(), 40);
            assert_eq!(
                size_of::<crate::arena::NodeAllocLayout<Node<'_, '_>, Base<'_, '_>>>(),
                48
            );
        }

        assert_eq!(
            offset_of!(Common<'_, '_>, start),
            offset_of!(Base<'_, '_>, start)
        );
        assert_eq!(
            offset_of!(Common<'_, '_>, stop),
            offset_of!(Base<'_, '_>, stop)
        );
        assert_eq!(
            offset_of!(Common<'_, '_>, children),
            offset_of!(Base<'_, '_>, children)
        );
        assert_eq!(
            offset_of!(Common<'_, '_>, parent),
            offset_of!(Base<'_, '_>, base)
        );

        #[repr(C, u16)]
        #[allow(dead_code)]
        enum LabeledAll<'i, 'a> {
            Alt1(Base<'i, 'a>),
            Error(Base<'i, 'a>),
        }

        assert_eq!(
            size_of::<LabeledAll<'_, '_>>(),
            size_of::<Node<'_, '_>>() + size_of::<Base<'_, '_>>()
        );
        assert_eq!(align_of::<LabeledAll<'_, '_>>(), 8);
        assert_eq!(offset_of!(Node<'_, '_>, body), 8);

        Arena::with(|arena| {
            let node =
                BaseParserRuleContext::create(arena, None, 42, EmptyCustomRuleContext(PhantomData))
                    .expect("create node");
            assert_eq!(node.node_tag(), EmptyNodeKind::EmptyContext);
            assert_eq!(node.get_invoking_state(), 42);
            let ctx = node
                .as_rule_context::<BaseParserRuleContext<EmptyCustomRuleContext, EmptyNodeKind>>()
                .expect("cast rule context");
            assert_eq!(
                ptr::from_ref(ctx) as usize - ptr::from_ref(node) as usize,
                offset_of!(Node<'_, '_>, body)
            );
            assert!(ctx.start.is_none());
            assert!(ctx.stop.is_none());
        });
    }

    #[test]
    fn leaf_tags_are_fixed_and_rule_tags_follow() {
        use crate::interpreter_rule_context::InterpreterNodeKind;

        fn is_context<N: NodeKindType<'static>>(kind: N) -> bool {
            kind.is_context()
        }

        assert_eq!(EmptyNodeKind::Error as u16, 0);
        assert_eq!(EmptyNodeKind::Terminal as u16, 1);
        assert_eq!(EmptyNodeKind::EmptyContext as u16, 2);
        assert!(!is_context(EmptyNodeKind::Error));
        assert!(!is_context(EmptyNodeKind::Terminal));
        assert!(is_context(EmptyNodeKind::EmptyContext));

        assert_eq!(InterpreterNodeKind::Error as u16, 0);
        assert_eq!(InterpreterNodeKind::Terminal as u16, 1);
        assert_eq!(InterpreterNodeKind::Rule as u16, 2);
        assert!(!is_context(InterpreterNodeKind::Error));
        assert!(!is_context(InterpreterNodeKind::Terminal));
        assert!(is_context(InterpreterNodeKind::Rule));

        // SAFETY: An all-zero `TreeNode` header is valid because tag `0` is `Error`.
        let zeroed = unsafe { std::mem::zeroed::<TreeNode<'_, '_, EmptyNodeKind>>() };
        assert_eq!(zeroed.node_tag(), EmptyNodeKind::Error);
    }

    #[test]
    fn tree_node_and_context_children_api() {
        Arena::with(|arena| {
            let source = arena.alloc_source_info(crate::token::SourceInfo::new_stream("abc"));
            let root =
                BaseParserRuleContext::create(arena, None, -1, EmptyCustomRuleContext(PhantomData))
                    .expect("create root");

            let leaves: Vec<_> = (0..10).map(|i| make_terminal(arena, source, i)).collect();
            for &leaf in &leaves {
                root.add_child(leaf, arena);
            }

            assert_eq!(Tree::get_child_count(root), 10);
            assert_eq!(root.get_children().count(), 10);
            for (i, &leaf) in leaves.iter().enumerate() {
                assert!(ptr::eq(root.get_child(i).unwrap(), leaf));
            }

            let ctx = root
                .as_rule_context::<BaseParserRuleContext<EmptyCustomRuleContext, EmptyNodeKind>>()
                .unwrap();
            assert_eq!(ctx.get_children().count(), 10);
            assert_eq!(ctx.iter_children().count(), 10);
            assert_eq!(root.children_slice().len(), 10);
            assert_eq!(ctx.children_slice().len(), 10);
            assert!(leaves[0].children_slice().is_empty());

            root.remove_last_child();
            assert_eq!(Tree::get_child_count(root), 9);
            root.truncate_children(2);
            assert_eq!(Tree::get_child_count(root), 2);
            assert!(ptr::eq(root.get_child(1).unwrap(), leaves[1]));
            assert!(root.get_child(2).is_none());
        });
    }

    #[test]
    fn zero_alloc_children_and_token_iterators() {
        Arena::with(|arena| {
            let source = arena.alloc_source_info(crate::token::SourceInfo::new_stream("abcdef"));
            let root =
                BaseParserRuleContext::create(arena, None, -1, EmptyCustomRuleContext(PhantomData))
                    .expect("create root");
            let child_rule =
                BaseParserRuleContext::create(arena, None, 1, EmptyCustomRuleContext(PhantomData))
                    .expect("create child rule");

            let tok_a0 = arena.alloc_token(CommonToken::new_slice(source, 10, 0, 0, 0, 0));
            let tok_b0 = arena.alloc_token(CommonToken::new_slice(source, 20, 0, 1, 1, 1));
            let tok_err = arena.alloc_token(CommonToken::new_slice(source, 10, 0, 2, 2, 2));
            let tok_a1 = arena.alloc_token(CommonToken::new_slice(source, 10, 0, 3, 3, 3));

            let leaf_a0 =
                unsafe { &*TreeNode::<EmptyNodeKind, _>::create_token_node(arena, tok_a0) };
            let leaf_b0 =
                unsafe { &*TreeNode::<EmptyNodeKind, _>::create_token_node(arena, tok_b0) };
            let leaf_err =
                unsafe { &*TreeNode::<EmptyNodeKind, _>::create_error_node(arena, tok_err) };
            let leaf_a1 =
                unsafe { &*TreeNode::<EmptyNodeKind, _>::create_token_node(arena, tok_a1) };

            root.add_child(leaf_a0, arena);
            root.add_child(child_rule, arena);
            root.add_child(leaf_b0, arena);
            root.add_child(leaf_err, arena);
            root.add_child(leaf_a1, arena);

            type EmptyCtx<'i, 'a> =
                BaseParserRuleContext<'i, 'a, EmptyCustomRuleContext<'i, 'a>, EmptyNodeKind>;

            let ctx = root.as_rule_context::<EmptyCtx>().unwrap();

            // TreeChildren: ExactSize, DoubleEnded, nth, nth_back, clone, as_slice.
            let mut tc = root.get_children();
            assert_eq!(tc.len(), 5);
            assert_eq!(tc.as_slice().len(), 5);
            assert!(ptr::eq(tc.next().unwrap(), leaf_a0));
            assert!(ptr::eq(tc.next_back().unwrap(), leaf_a1));
            assert_eq!(tc.len(), 3);
            let tc_clone = tc.clone();
            assert_eq!(tc_clone.count(), 3);
            assert!(ptr::eq(tc.nth(1).unwrap(), leaf_b0));
            assert!(ptr::eq(tc.nth_back(0).unwrap(), leaf_err));
            assert!(tc.next().is_none());
            assert!(tc.next().is_none());
            assert!(leaf_a0.get_children().next().is_none());
            assert!(leaf_err.get_children().next().is_none());

            // NodeInner::iter_child_nodes via dyn dispatch.
            let dyn_inner: &dyn NodeInner<'_, '_, EmptyNodeKind, CommonToken<'_>> = ctx;
            assert_eq!(dyn_inner.iter_child_nodes().len(), 5);
            let dyn_term: &dyn NodeInner<'_, '_, EmptyNodeKind, CommonToken<'_>> =
                leaf_a0.as_terminal_node().unwrap();
            assert_eq!(dyn_term.iter_child_nodes().len(), 0);
            let dyn_err: &dyn NodeInner<'_, '_, EmptyNodeKind, CommonToken<'_>> =
                leaf_err.as_error_node().unwrap();
            assert_eq!(dyn_err.iter_child_nodes().len(), 0);

            // NodeOffset: the distance from the node to each view of it.
            let distance = |view: usize| view - ptr::from_ref(root).addr();
            assert_eq!(
                distance(ptr::from_ref(ctx).addr()),
                <EmptyCtx<'_, '_> as NodeOffset<'_, '_, EmptyNodeKind>>::NODE_OFFSET
            );
            let all = crate::rule_context::EmptyContextAll::cast_from(root).unwrap();
            assert_eq!(
                distance(ptr::from_ref(all).addr()),
                <crate::rule_context::EmptyContextAll<'_, '_> as NodeOffset<
                    '_,
                    '_,
                    EmptyNodeKind,
                >>::NODE_OFFSET
            );

            // ChildrenOfType on both TreeNode and BaseParserRuleContext.
            let rules_from_node: Vec<_> = root.children_of_type::<EmptyCtx>().collect();
            assert_eq!(rules_from_node.len(), 1);
            assert!(ptr::eq(
                root.child_of_type::<EmptyCtx>(0).unwrap().as_node(),
                child_rule
            ));
            assert!(root.child_of_type::<EmptyCtx>(1).is_none());
            assert_eq!(ctx.children_of_type::<EmptyCtx>().rev().count(), 1);
            assert_eq!(
                root.children_of_type::<TerminalNode>().count(),
                3,
                "TerminalNode excludes ErrorNode"
            );
            assert_eq!(root.children_of_type::<ErrorNode>().count(), 1);

            // TokensOfType on both TreeNode and BaseParserRuleContext (excludes ErrorNode).
            let a_indices: Vec<isize> = root
                .tokens_of_type(10)
                .map(|t| t.symbol.get_token_index())
                .collect();
            assert_eq!(a_indices, vec![0, 3]);
            let a_rev: Vec<isize> = ctx
                .tokens_of_type(10)
                .rev()
                .map(|t| t.symbol.get_token_index())
                .collect();
            assert_eq!(a_rev, vec![3, 0]);
            assert_eq!(
                root.token_of_type(10, 0).unwrap().symbol.get_token_index(),
                0
            );
            assert_eq!(
                root.token_of_type(10, 1).unwrap().symbol.get_token_index(),
                3
            );
            assert!(root.token_of_type(10, 2).is_none());
            assert_eq!(
                ctx.token_of_type(20, 0).unwrap().symbol.get_token_index(),
                1
            );
            assert!(leaf_a0.tokens_of_type(10).next().is_none());

            // ParserRuleContext::iter_children and get_tokens via &dyn ParserRuleContext
            // on both TreeNode and BaseParserRuleContext (ErrorNode must be skipped).
            for dyn_prc in [
                root as &dyn ParserRuleContext<'_, '_>,
                ctx as &dyn ParserRuleContext<'_, '_>,
            ] {
                let mut iter = dyn_prc.iter_children();
                assert_eq!(iter.len(), 5);
                assert_eq!(iter.clone().rev().count(), 5);
                assert!(iter.nth(2).is_some());
                assert_eq!(iter.len(), 2);
                assert!(iter.nth_back(1).is_some());
                assert_eq!(iter.len(), 0);
                assert!(iter.next().is_none());
                assert!(iter.next().is_none());

                let tok_indices: Vec<isize> = dyn_prc
                    .get_tokens(10)
                    .map(|t| t.get_token_index())
                    .collect();
                assert_eq!(tok_indices, vec![0, 3]);
                let tok_indices_rev: Vec<isize> = dyn_prc
                    .get_tokens(10)
                    .rev()
                    .map(|t| t.get_token_index())
                    .collect();
                assert_eq!(tok_indices_rev, vec![3, 0]);
                assert_eq!(dyn_prc.get_token(10, 0).unwrap().get_token_index(), 0);
                assert_eq!(dyn_prc.get_token(10, 1).unwrap().get_token_index(), 3);
                assert!(dyn_prc.get_token(10, 2).is_none());
            }

            // Leaf nodes have empty ChildrenIter and TokensIter.
            let leaf_prc: &dyn ParserRuleContext<'_, '_> = leaf_a0.as_terminal_node().unwrap();
            assert_eq!(leaf_prc.iter_children().len(), 0);
            assert!(leaf_prc.get_tokens(10).next().is_none());
            assert!(leaf_prc.as_terminal_token().is_some());
            let err_prc: &dyn ParserRuleContext<'_, '_> = leaf_err.as_error_node().unwrap();
            assert_eq!(err_prc.iter_children().len(), 0);
            assert!(err_prc.get_tokens(10).next().is_none());
            assert!(err_prc.as_terminal_token().is_none());
        });
    }

    fn make_text_terminal<'arena>(
        arena: &'arena Arena,
        source: &'arena crate::token::SourceInfo<'arena>,
        start: i32,
        stop: i32,
    ) -> &'arena TreeNode<'arena, 'arena, EmptyNodeKind, CommonToken<'arena>> {
        let tok = arena.alloc_token(CommonToken::new_slice(source, 1, 0, start, stop, 0));
        let ptr = TreeNode::<EmptyNodeKind, CommonToken<'arena>>::create_token_node(arena, tok);
        unsafe { &*ptr }
    }

    fn make_text_error<'arena>(
        arena: &'arena Arena,
        source: &'arena crate::token::SourceInfo<'arena>,
        start: i32,
        stop: i32,
    ) -> &'arena TreeNode<'arena, 'arena, EmptyNodeKind, CommonToken<'arena>> {
        let tok = arena.alloc_token(CommonToken::new_slice(source, 1, 0, start, stop, 0));
        let ptr = TreeNode::<EmptyNodeKind, CommonToken<'arena>>::create_error_node(arena, tok);
        unsafe { &*ptr }
    }

    #[test]
    fn get_text_preserves_order_with_nested_rules_empty_rules_and_errors() {
        type EmptyCtx<'i, 'a> =
            BaseParserRuleContext<'i, 'a, EmptyCustomRuleContext<'i, 'a>, EmptyNodeKind>;

        Arena::with(|arena| {
            let source =
                arena.alloc_source_info(crate::token::SourceInfo::new_stream("alpha:beta!gamma"));
            let root =
                BaseParserRuleContext::create(arena, None, -1, EmptyCustomRuleContext(PhantomData))
                    .expect("create root");
            let r1 =
                BaseParserRuleContext::create(arena, None, 1, EmptyCustomRuleContext(PhantomData))
                    .expect("create r1");
            let empty_rule =
                BaseParserRuleContext::create(arena, None, 2, EmptyCustomRuleContext(PhantomData))
                    .expect("create empty_rule");
            let r2 =
                BaseParserRuleContext::create(arena, None, 3, EmptyCustomRuleContext(PhantomData))
                    .expect("create r2");

            let t_alpha = make_text_terminal(arena, source, 0, 4);
            let t_colon = make_text_terminal(arena, source, 5, 5);
            let t_beta = make_text_terminal(arena, source, 6, 9);
            let e_bang = make_text_error(arena, source, 10, 10);
            let t_gamma = make_text_terminal(arena, source, 11, 15);

            assert_eq!(ParseTree::get_text(t_alpha), "alpha");
            assert_eq!(ParseTree::get_text(e_bang), "!");
            assert_eq!(ParseTree::get_text(&*empty_rule), "");

            r1.add_child(empty_rule, arena);
            r1.add_child(t_colon, arena);
            r1.add_child(t_beta, arena);

            r2.add_child(e_bang, arena);
            r2.add_child(t_gamma, arena);

            root.add_child(t_alpha, arena);
            root.add_child(r1, arena);
            root.add_child(r2, arena);

            assert_eq!(ParseTree::get_text(&*root), "alpha:beta!gamma");
            assert_eq!(ParserRuleContext::get_text(&*root), "alpha:beta!gamma");
            assert_eq!(
                ParserRuleContext::get_text(root.as_rule_context::<EmptyCtx>().unwrap()),
                "alpha:beta!gamma"
            );
        });
    }

    #[test]
    fn get_text_handles_deep_trees_without_stack_overflow() {
        type EmptyCtx<'i, 'a> =
            BaseParserRuleContext<'i, 'a, EmptyCustomRuleContext<'i, 'a>, EmptyNodeKind>;

        const DEPTH: usize = 100_000;

        let run = || {
            crate::bump_pool::with_isolated_pool(|_| {
                Arena::with(|arena| {
                    let source =
                        arena.alloc_source_info(crate::token::SourceInfo::new_stream("0123456789"));
                    let digits: Vec<_> = (0..10)
                        .map(|d| make_text_terminal(arena, source, d, d))
                        .collect();

                    let mut unary_root = BaseParserRuleContext::create(
                        arena,
                        None,
                        -1,
                        EmptyCustomRuleContext(PhantomData),
                    )
                    .expect("create node");
                    unary_root.add_child(digits[7], arena);
                    for _ in 0..DEPTH {
                        let parent = BaseParserRuleContext::create(
                            arena,
                            None,
                            -1,
                            EmptyCustomRuleContext(PhantomData),
                        )
                        .expect("create node");
                        parent.add_child(unary_root, arena);
                        unary_root = parent;
                    }
                    assert_eq!(ParseTree::get_text(&*unary_root), "7");

                    let mut left_root = BaseParserRuleContext::create(
                        arena,
                        None,
                        -1,
                        EmptyCustomRuleContext(PhantomData),
                    )
                    .expect("create node");
                    let mut expected_left = String::with_capacity(DEPTH);
                    for i in 0..DEPTH {
                        let d = i % 10;
                        let parent = BaseParserRuleContext::create(
                            arena,
                            None,
                            -1,
                            EmptyCustomRuleContext(PhantomData),
                        )
                        .expect("create node");
                        parent.add_child(left_root, arena);
                        parent.add_child(digits[d], arena);
                        left_root = parent;
                        expected_left.push((b'0' + d as u8) as char);
                    }
                    assert_eq!(ParseTree::get_text(&*left_root), expected_left);
                    assert_eq!(
                        ParserRuleContext::get_text(
                            left_root.as_rule_context::<EmptyCtx>().unwrap()
                        ),
                        expected_left
                    );

                    let mut right_root = BaseParserRuleContext::create(
                        arena,
                        None,
                        -1,
                        EmptyCustomRuleContext(PhantomData),
                    )
                    .expect("create node");
                    let mut expected_right = String::with_capacity(DEPTH);
                    for i in (0..DEPTH).rev() {
                        let d = i % 10;
                        let parent = BaseParserRuleContext::create(
                            arena,
                            None,
                            -1,
                            EmptyCustomRuleContext(PhantomData),
                        )
                        .expect("create node");
                        parent.add_child(digits[d], arena);
                        parent.add_child(right_root, arena);
                        right_root = parent;
                    }
                    for i in 0..DEPTH {
                        expected_right.push((b'0' + (i % 10) as u8) as char);
                    }
                    assert_eq!(ParseTree::get_text(&*right_root), expected_right);
                });
            });
        };

        #[cfg(target_family = "wasm")]
        run();
        #[cfg(not(target_family = "wasm"))]
        std::thread::Builder::new()
            .stack_size(512 * 1024)
            .spawn(run)
            .expect("spawn thread")
            .join()
            .expect("deep get_text thread should not panic");
    }
}
