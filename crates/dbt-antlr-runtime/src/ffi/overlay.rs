//! `#[repr(C)]` mirrors of the runtime parse tree layout.
//!
//! The types in this module describe arena memory that `dbt-antlr-runtime`
//! owns. C code reads parse trees through pointers to these types: it never
//! copies them and it never writes through them. The compile-time assertions
//! at the end of this module make sure that the mirrors agree with the
//! runtime structs.
//!
//! A leaf node is only [`ANTLR_NODE_LEAF_SIZE`] bytes long. Do not read an
//! [`AntlrTreeNode`] by value. Examine `node_tag` first, and then read only
//! the fields of the active [`AntlrNodeBody`] member.

use std::ffi::c_void;
use std::mem::{align_of, offset_of, size_of};

use super::grammar::{
    AntlrLabelInfo, ANTLR_LABEL_RULE, ANTLR_LABEL_RULE_LIST, ANTLR_LABEL_TOKEN,
    ANTLR_LABEL_TOKEN_LIST,
};
/// The version of the C ABI. A native client compares this value with the
/// return value of `antlr_abi_version` at load time.
pub const ANTLR_ABI_VERSION: u32 = 2;
/// The `node_tag` of an error leaf.
pub const ANTLR_NODE_TAG_ERROR: u16 = 0;
/// The `node_tag` of a terminal leaf.
pub const ANTLR_NODE_TAG_TERMINAL: u16 = 1;
/// The `node_tag` of the rule with index 0. A rule node with tag `t` has the
/// rule index `t - ANTLR_NODE_TAG_FIRST_RULE`.
pub const ANTLR_NODE_TAG_FIRST_RULE: u16 = 2;
/// The number of bytes that the runtime allocates for a leaf node.
pub const ANTLR_NODE_LEAF_SIZE: usize = 16;
/// The number of child pointers that a rule node holds inline.
pub const ANTLR_CHILDREN_INLINE_SLOTS: usize = 3;
/// The number of low bits of `AntlrToken::type_and_channel` that hold the
/// signed token type. The high bits hold the signed channel.
pub const ANTLR_TOKEN_TYPE_BITS: u32 = 22;
/// The token type of the EOF token.
pub const ANTLR_TOKEN_EOF: i32 = -1;
/// The channel of the tokens that a lexer emits by default.
pub const ANTLR_TOKEN_DEFAULT_CHANNEL: i32 = 0;
/// The channel of the tokens of a `-> channel(HIDDEN)` lexer rule.
pub const ANTLR_TOKEN_HIDDEN_CHANNEL: i32 = 1;
/// The index of the default mode of a lexer, for `antlr_lex`.
pub const ANTLR_LEXER_DEFAULT_MODE: u32 = 0;

/// A token of a parse tree or a token list (the runtime type `CommonToken`).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AntlrToken {
    /// The identity of the source that holds the token text. All tokens that
    /// slice the input have the `primary_source` of their session. Other
    /// tokens (for example conjured `<missing ...>` tokens) have a different
    /// source. Get their text with `antlr_token_text_fallback`.
    pub source: *const c_void,
    /// The low `ANTLR_TOKEN_TYPE_BITS` bits hold the signed token type, and
    /// the high bits hold the signed channel. Use `antlr_token_type` and
    /// `antlr_token_channel` to decode them.
    pub type_and_channel: i32,
    /// The UTF-8 byte offset of the first byte of the token, or -1 for a
    /// conjured token.
    pub start: i32,
    /// The UTF-8 byte offset of the last byte of the token (inclusive), or -1
    /// for a conjured token. For an empty token, `stop` is `start - 1`.
    pub stop: i32,
    /// The index of the token in the token stream, or -1 for a conjured
    /// token.
    pub token_index: i32,
}

impl AntlrToken {
    /// Decodes the signed token type from `type_and_channel`.
    #[inline]
    pub const fn token_type(&self) -> i32 {
        let shift = 32 - ANTLR_TOKEN_TYPE_BITS;
        (self.type_and_channel << shift) >> shift
    }

    /// Decodes the signed channel from `type_and_channel`.
    #[inline]
    pub const fn channel(&self) -> i32 {
        self.type_and_channel >> ANTLR_TOKEN_TYPE_BITS
    }
}

/// The storage of the children of a rule node.
#[repr(C)]
#[derive(Clone, Copy)]
pub union AntlrChildrenStore {
    /// The children, when `AntlrNodeChildren::cap` is 0.
    pub inline_slots: [*const AntlrTreeNode; 3],
    /// An array of `AntlrNodeChildren::cap` child pointers, when
    /// `AntlrNodeChildren::cap` is not 0.
    pub spilled: *const *const AntlrTreeNode,
}

/// The children of a rule node.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AntlrNodeChildren {
    /// The number of children.
    pub len: u32,
    /// 0 when the children are in `storage.inline_slots`. Otherwise, the
    /// capacity of the `storage.spilled` array.
    pub cap: u32,
    /// The child pointers.
    pub storage: AntlrChildrenStore,
}

impl AntlrNodeChildren {
    /// Returns the child pointers of a rule node as a slice.
    ///
    /// # Safety
    ///
    /// `self` must belong to a live rule node. If `self.cap` is 0, `self.len`
    /// must not exceed [`ANTLR_CHILDREN_INLINE_SLOTS`]. If `self.cap` is not 0,
    /// `self.storage.spilled` must point to at least `self.len` readable child
    /// pointers.
    #[inline]
    pub unsafe fn as_slice(&self) -> &[*const AntlrTreeNode] {
        if self.len == 0 {
            return &[];
        }
        let ptr = if self.cap == 0 {
            debug_assert!((self.len as usize) <= ANTLR_CHILDREN_INLINE_SLOTS);
            (&raw const self.storage.inline_slots).cast::<*const AntlrTreeNode>()
        } else {
            debug_assert!(self.len <= self.cap);
            // SAFETY: `cap != 0` selects the spilled array.
            unsafe { self.storage.spilled }
        };
        // SAFETY: The caller guarantees that `ptr` has `len` readable child pointers.
        unsafe { std::slice::from_raw_parts(ptr, self.len as usize) }
    }
}

/// The storage of an `AntlrListLabel`.
#[repr(C)]
#[derive(Clone, Copy)]
pub union AntlrListLabelStore {
    /// The values, when `AntlrListLabel::cap` is 0.
    pub inline_slots: [*const c_void; 3],
    /// An array of `AntlrListLabel::cap` values, when `AntlrListLabel::cap`
    /// is not 0.
    pub spilled: *const *const c_void,
}

/// The values of a list label (`xs+=e`): token pointers for
/// `ANTLR_LABEL_TOKEN_LIST`, rule pointers for `ANTLR_LABEL_RULE_LIST`. Use
/// `antlr_label_list_token` and `antlr_label_list_rule` to read the values.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AntlrListLabel {
    /// The number of values.
    pub len: u32,
    /// 0 when the values are in `storage.inline_slots`. Otherwise, the
    /// capacity of the `storage.spilled` array.
    pub cap: u32,
    /// The values.
    pub storage: AntlrListLabelStore,
}

impl AntlrListLabel {
    /// Returns the raw element pointers of a list label as a slice.
    ///
    /// # Safety
    ///
    /// `self` must belong to a live rule node. If `self.cap` is 0, `self.len`
    /// must not exceed [`ANTLR_CHILDREN_INLINE_SLOTS`]. If `self.cap` is not 0,
    /// `self.storage.spilled` must point to at least `self.len` readable
    /// pointers.
    #[inline]
    pub unsafe fn as_slice(&self) -> &[*const c_void] {
        if self.len == 0 {
            return &[];
        }
        let ptr = if self.cap == 0 {
            debug_assert!((self.len as usize) <= ANTLR_CHILDREN_INLINE_SLOTS);
            (&raw const self.storage.inline_slots).cast::<*const c_void>()
        } else {
            debug_assert!(self.len <= self.cap);
            // SAFETY: `cap != 0` selects the spilled array.
            unsafe { self.storage.spilled }
        };
        // SAFETY: The caller guarantees that `ptr` has `len` readable pointers.
        unsafe { std::slice::from_raw_parts(ptr, self.len as usize) }
    }

    /// Alias for [`Self::as_slice`].
    ///
    /// # Safety
    ///
    /// See [`Self::as_slice`].
    #[inline]
    pub unsafe fn list_values_slice(&self) -> &[*const c_void] {
        // SAFETY: The caller upholds the preconditions of `as_slice`.
        unsafe { self.as_slice() }
    }
}

/// The body of a rule node.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AntlrRuleBody {
    /// The first token of the rule, or NULL.
    pub start: *const AntlrToken,
    /// The last token of the rule, or NULL. When the rule matched no token,
    /// `stop` comes before `start` in the token stream.
    pub stop: *const AntlrToken,
    /// The children of the rule node.
    pub children: AntlrNodeChildren,
    /// The parent rule node, or NULL for the root.
    pub parent: *const AntlrTreeNode,
}

/// The body of an error leaf or a terminal leaf.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AntlrLeafBody {
    /// The token of the leaf. It is never NULL.
    pub symbol: *const AntlrToken,
}

/// The body of a node. `AntlrTreeNode::node_tag` selects the active member.
#[repr(C)]
pub union AntlrNodeBody {
    /// The active member when `node_tag >= ANTLR_NODE_TAG_FIRST_RULE`.
    pub rule: AntlrRuleBody,
    /// The active member when `node_tag < ANTLR_NODE_TAG_FIRST_RULE`.
    pub leaf: AntlrLeafBody,
}

impl std::fmt::Debug for AntlrChildrenStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AntlrChildrenStore").finish_non_exhaustive()
    }
}

impl std::fmt::Debug for AntlrListLabelStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AntlrListLabelStore")
            .finish_non_exhaustive()
    }
}

impl std::fmt::Debug for AntlrNodeBody {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AntlrNodeBody").finish_non_exhaustive()
    }
}

/// A node of a parse tree.
///
/// Leaf nodes are only `ANTLR_NODE_LEAF_SIZE` bytes long. Never copy a node
/// by value: read only the fields of the body member that `node_tag`
/// selects.
#[repr(C)]
#[derive(Debug)]
pub struct AntlrTreeNode {
    /// For a rule with labeled alternatives (`# label`), the index of the
    /// label in `AntlrRuleInfo::alt_labels`. The value
    /// `AntlrRuleInfo::alt_label_count` tells that no label applies. For other
    /// nodes, the value is 0.
    pub label_tag: u16,
    /// `ANTLR_NODE_TAG_ERROR`, `ANTLR_NODE_TAG_TERMINAL`, or
    /// `ANTLR_NODE_TAG_FIRST_RULE` plus the rule index.
    pub node_tag: u16,
    /// The ATN state that invoked the rule, or -1.
    pub invoking_state: i32,
    /// The rule body or the leaf body.
    pub body: AntlrNodeBody,
}

impl AntlrTreeNode {
    /// Reads `label_tag` from the node header.
    ///
    /// # Safety
    ///
    /// `node` must point to a live [`AntlrTreeNode`].
    #[inline]
    pub unsafe fn label_tag(node: *const Self) -> u16 {
        // SAFETY: Every live node (leaf or rule) contains the header fields.
        unsafe { (&raw const (*node).label_tag).read() }
    }

    /// Reads `node_tag` from the node header.
    ///
    /// # Safety
    ///
    /// `node` must point to a live [`AntlrTreeNode`].
    #[inline]
    pub unsafe fn node_tag(node: *const Self) -> u16 {
        // SAFETY: Every live node (leaf or rule) contains the header fields.
        unsafe { (&raw const (*node).node_tag).read() }
    }

    /// Reads `invoking_state` from the node header.
    ///
    /// # Safety
    ///
    /// `node` must point to a live [`AntlrTreeNode`].
    #[inline]
    pub unsafe fn invoking_state(node: *const Self) -> i32 {
        // SAFETY: Every live node (leaf or rule) contains the header fields.
        unsafe { (&raw const (*node).invoking_state).read() }
    }

    /// Returns `true` when `node` is a rule node.
    ///
    /// # Safety
    ///
    /// `node` must point to a live [`AntlrTreeNode`].
    #[inline]
    pub unsafe fn is_rule(node: *const Self) -> bool {
        // SAFETY: The caller guarantees `node` points to a live node.
        unsafe { Self::node_tag(node) >= ANTLR_NODE_TAG_FIRST_RULE }
    }

    /// Returns the rule index of `node`, or `None` when `node` is a leaf.
    ///
    /// # Safety
    ///
    /// `node` must point to a live [`AntlrTreeNode`].
    #[inline]
    pub unsafe fn rule_index(node: *const Self) -> Option<u32> {
        // SAFETY: The caller guarantees `node` points to a live node.
        let tag = unsafe { Self::node_tag(node) };
        tag.checked_sub(ANTLR_NODE_TAG_FIRST_RULE).map(u32::from)
    }

    /// Returns the [`AntlrRuleBody`] of a rule node.
    ///
    /// # Safety
    ///
    /// `node` must point to a live rule node (`Self::is_rule(node)` is `true`)
    /// that stays valid for `'a`.
    #[inline]
    pub unsafe fn rule_body<'a>(node: *const Self) -> &'a AntlrRuleBody {
        // SAFETY: The caller guarantees `node` is a live rule node.
        debug_assert!(unsafe { Self::is_rule(node) });
        // SAFETY: Rule nodes contain an initialized `AntlrRuleBody` at `body.rule`.
        unsafe { &(*node).body.rule }
    }

    /// Returns the child pointers of a rule node as a slice.
    ///
    /// # Safety
    ///
    /// `node` must point to a live rule node (`Self::is_rule(node)` is `true`)
    /// that stays valid for `'a`.
    #[inline]
    pub unsafe fn rule_children_slice<'a>(node: *const Self) -> &'a [*const Self] {
        // SAFETY: The caller guarantees `node` is a live rule node for `'a`.
        unsafe { Self::rule_body(node).children.as_slice() }
    }

    /// Returns the token pointer of a terminal or error leaf node.
    ///
    /// # Safety
    ///
    /// `node` must point to a live leaf node (`Self::is_rule(node)` is `false`).
    #[inline]
    pub unsafe fn leaf_symbol(node: *const Self) -> *const AntlrToken {
        // SAFETY: The caller guarantees `node` is a live leaf node.
        debug_assert!(!unsafe { Self::is_rule(node) });
        // SAFETY: Leaf nodes contain an initialized `AntlrLeafBody` at `body.leaf`.
        unsafe { (&raw const (*node).body.leaf.symbol).read() }
    }

    /// Reads an `ANTLR_LABEL_TOKEN` label field from `node`.
    ///
    /// Returns NULL when the label did not match a token.
    ///
    /// # Safety
    ///
    /// `node` must point to a live rule node with the context type of `label`,
    /// and `label.kind` must be `ANTLR_LABEL_TOKEN`.
    #[inline]
    pub unsafe fn label_token(node: *const Self, label: &AntlrLabelInfo) -> *const AntlrToken {
        debug_assert_eq!(label.kind, ANTLR_LABEL_TOKEN);
        // SAFETY: `label.offset` points to the token-pointer field inside `node`.
        unsafe {
            node.cast::<u8>()
                .add(label.offset as usize)
                .cast::<*const AntlrToken>()
                .read()
        }
    }

    /// Reads an `ANTLR_LABEL_RULE` label field from `node`.
    ///
    /// Returns NULL when the label did not match a rule.
    ///
    /// # Safety
    ///
    /// `node` must point to a live rule node with the context type of `label`,
    /// and `label.kind` must be `ANTLR_LABEL_RULE`.
    #[inline]
    pub unsafe fn label_rule(node: *const Self, label: &AntlrLabelInfo) -> *const Self {
        debug_assert_eq!(label.kind, ANTLR_LABEL_RULE);
        // SAFETY: `label.offset` points to the rule-pointer field inside `node`.
        let target = unsafe {
            node.cast::<u8>()
                .add(label.offset as usize)
                .cast::<*const c_void>()
                .read()
        };
        // SAFETY: The field holds NULL or a pointer `target_offset` bytes into a rule node.
        unsafe { label.resolve_rule_ptr(target) }
    }

    /// Returns the [`AntlrListLabel`] of a list label field in `node`.
    ///
    /// # Safety
    ///
    /// `node` must point to a live rule node with the context type of `label`
    /// that stays valid for `'a`, and `label.kind` must be
    /// `ANTLR_LABEL_TOKEN_LIST` or `ANTLR_LABEL_RULE_LIST`.
    #[inline]
    pub unsafe fn label_list<'a>(node: *const Self, label: &AntlrLabelInfo) -> &'a AntlrListLabel {
        debug_assert!(label.kind == ANTLR_LABEL_TOKEN_LIST || label.kind == ANTLR_LABEL_RULE_LIST);
        // SAFETY: `label.offset` points to the `AntlrListLabel` field inside `node`.
        unsafe {
            &*node
                .cast::<u8>()
                .add(label.offset as usize)
                .cast::<AntlrListLabel>()
        }
    }

    /// Returns the token pointer at `index` of an `ANTLR_LABEL_TOKEN_LIST` label.
    ///
    /// # Panics
    ///
    /// Panics when `index` is not less than the list length.
    ///
    /// # Safety
    ///
    /// `node` must point to a live rule node with the context type of `label`,
    /// and `label.kind` must be `ANTLR_LABEL_TOKEN_LIST`.
    #[inline]
    pub unsafe fn label_list_token(
        node: *const Self,
        label: &AntlrLabelInfo,
        index: u32,
    ) -> *const AntlrToken {
        debug_assert_eq!(label.kind, ANTLR_LABEL_TOKEN_LIST);
        // SAFETY: The caller guarantees `node` matches `label`.
        let list = unsafe { Self::label_list(node, label) };
        // SAFETY: `list` belongs to a live rule node.
        let values = unsafe { list.list_values_slice() };
        values[index as usize].cast::<AntlrToken>()
    }

    /// Returns the rule node pointer at `index` of an `ANTLR_LABEL_RULE_LIST` label.
    ///
    /// # Panics
    ///
    /// Panics when `index` is not less than the list length.
    ///
    /// # Safety
    ///
    /// `node` must point to a live rule node with the context type of `label`,
    /// and `label.kind` must be `ANTLR_LABEL_RULE_LIST`.
    #[inline]
    pub unsafe fn label_list_rule(
        node: *const Self,
        label: &AntlrLabelInfo,
        index: u32,
    ) -> *const Self {
        debug_assert_eq!(label.kind, ANTLR_LABEL_RULE_LIST);
        // SAFETY: The caller guarantees `node` matches `label`.
        let list = unsafe { Self::label_list(node, label) };
        // SAFETY: `list` belongs to a live rule node.
        let values = unsafe { list.list_values_slice() };
        // SAFETY: Each entry points `target_offset` bytes into a live rule node.
        unsafe { label.resolve_rule_ptr(values[index as usize]) }
    }
}

// Compile-time assertions to ensure the overlay layouts match the corresponding
// Rust types they're laying over:
const _: () = {
    use crate::lexer::LEXER_DEFAULT_MODE;
    use crate::rule_context::EmptyNodeKind;
    use crate::token::{
        CommonToken, TOKEN_DEFAULT_CHANNEL, TOKEN_EOF, TOKEN_HIDDEN_CHANNEL, TOKEN_TYPE_BITS,
    };
    use crate::tree::{NodeChildren, ParserRuleContextCommon, TerminalNode, TreeNode};

    type Tok = CommonToken<'static>;
    type Node = TreeNode<'static, 'static, EmptyNodeKind>;
    type Common = ParserRuleContextCommon<'static, 'static, EmptyNodeKind>;
    type Children = NodeChildren<'static, 'static, EmptyNodeKind>;
    type Leaf = TerminalNode<'static, 'static>;
    type TokenList = crate::ArenaList<'static, &'static Tok>;
    type RuleList = crate::ArenaList<'static, &'static Common>;

    assert!(ANTLR_NODE_TAG_ERROR == EmptyNodeKind::Error as u16);
    assert!(ANTLR_NODE_TAG_TERMINAL == EmptyNodeKind::Terminal as u16);
    assert!(ANTLR_NODE_TAG_FIRST_RULE == EmptyNodeKind::EmptyContext as u16);
    assert!(ANTLR_CHILDREN_INLINE_SLOTS == crate::arena::ARENA_LIST_INLINE_CAPACITY);
    assert!(ANTLR_TOKEN_TYPE_BITS == TOKEN_TYPE_BITS);
    assert!(ANTLR_TOKEN_EOF == TOKEN_EOF);
    assert!(ANTLR_TOKEN_DEFAULT_CHANNEL == TOKEN_DEFAULT_CHANNEL);
    assert!(ANTLR_TOKEN_HIDDEN_CHANNEL == TOKEN_HIDDEN_CHANNEL);
    assert!(ANTLR_LEXER_DEFAULT_MODE as usize == LEXER_DEFAULT_MODE);

    assert!(size_of::<AntlrToken>() == size_of::<Tok>());
    assert!(align_of::<AntlrToken>() == align_of::<Tok>());
    assert!(offset_of!(AntlrToken, source) == offset_of!(Tok, source));
    assert!(offset_of!(AntlrToken, type_and_channel) == offset_of!(Tok, type_and_channel));
    assert!(offset_of!(AntlrToken, start) == offset_of!(Tok, start));
    assert!(offset_of!(AntlrToken, stop) == offset_of!(Tok, stop));
    assert!(offset_of!(AntlrToken, token_index) == offset_of!(Tok, token_index));

    assert!(align_of::<AntlrTreeNode>() == align_of::<Node>());
    assert!(offset_of!(AntlrTreeNode, label_tag) == offset_of!(Node, label_tag));
    assert!(offset_of!(AntlrTreeNode, node_tag) == offset_of!(Node, node_tag));
    assert!(offset_of!(AntlrTreeNode, invoking_state) == offset_of!(Node, invoking_state));
    assert!(offset_of!(AntlrTreeNode, body) == offset_of!(Node, body));
    assert!(offset_of!(AntlrTreeNode, body) == size_of::<Node>());

    assert!(size_of::<AntlrRuleBody>() == size_of::<Common>());
    assert!(offset_of!(AntlrRuleBody, start) == offset_of!(Common, start));
    assert!(offset_of!(AntlrRuleBody, stop) == offset_of!(Common, stop));
    assert!(offset_of!(AntlrRuleBody, children) == offset_of!(Common, children));
    assert!(offset_of!(AntlrRuleBody, parent) == offset_of!(Common, parent));

    assert!(size_of::<AntlrNodeChildren>() == size_of::<Children>());
    assert!(offset_of!(AntlrNodeChildren, len) == offset_of!(Children, len));
    assert!(offset_of!(AntlrNodeChildren, cap) == offset_of!(Children, cap));
    assert!(offset_of!(AntlrNodeChildren, storage) == offset_of!(Children, storage));
    assert!(size_of::<AntlrChildrenStore>() == size_of::<[*const AntlrTreeNode; 3]>());

    assert!(size_of::<AntlrLeafBody>() == size_of::<Leaf>());
    assert!(offset_of!(AntlrLeafBody, symbol) == offset_of!(Leaf, symbol));
    assert!(ANTLR_NODE_LEAF_SIZE == size_of::<Node>() + size_of::<Leaf>());

    assert!(size_of::<AntlrListLabel>() == size_of::<TokenList>());
    assert!(align_of::<AntlrListLabel>() == align_of::<TokenList>());
    assert!(offset_of!(AntlrListLabel, len) == offset_of!(TokenList, len));
    assert!(offset_of!(AntlrListLabel, cap) == offset_of!(TokenList, cap));
    assert!(offset_of!(AntlrListLabel, storage) == offset_of!(TokenList, storage));
    assert!(size_of::<AntlrListLabel>() == size_of::<RuleList>());
    assert!(offset_of!(AntlrListLabel, storage) == offset_of!(RuleList, storage));
    assert!(size_of::<AntlrListLabelStore>() == size_of::<[*const c_void; 3]>());
    assert!(size_of::<Option<&Tok>>() == size_of::<*const AntlrToken>());
};

#[cfg(test)]
mod tests {
    use std::ptr;

    use super::*;

    fn pack_type_and_channel(token_type: i32, channel: i32) -> i32 {
        let mask = (1i32 << ANTLR_TOKEN_TYPE_BITS) - 1;
        (channel << ANTLR_TOKEN_TYPE_BITS) | (token_type & mask)
    }

    #[test]
    fn token_type_and_channel_decode_signed_values() {
        let cases = [
            (0, ANTLR_TOKEN_DEFAULT_CHANNEL),
            (1, ANTLR_TOKEN_DEFAULT_CHANNEL),
            (ANTLR_TOKEN_EOF, ANTLR_TOKEN_DEFAULT_CHANNEL),
            (42, ANTLR_TOKEN_HIDDEN_CHANNEL),
            (42, 7),
            (ANTLR_TOKEN_EOF, -1),
            ((1 << (ANTLR_TOKEN_TYPE_BITS - 1)) - 1, 511),
            (-(1 << (ANTLR_TOKEN_TYPE_BITS - 1)) + 1, -512),
        ];
        for (expected_type, expected_channel) in cases {
            let token = AntlrToken {
                source: ptr::null(),
                type_and_channel: pack_type_and_channel(expected_type, expected_channel),
                start: 0,
                stop: 0,
                token_index: 0,
            };
            assert_eq!(token.token_type(), expected_type);
            assert_eq!(token.channel(), expected_channel);
        }
    }

    #[test]
    fn children_and_list_label_slices_handle_empty_inline_and_spilled() {
        let p1: *const AntlrTreeNode = ptr::without_provenance(0x10);
        let p2: *const AntlrTreeNode = ptr::without_provenance(0x20);
        let p3: *const AntlrTreeNode = ptr::without_provenance(0x30);
        let p4: *const AntlrTreeNode = ptr::without_provenance(0x40);

        let empty_spilled = AntlrNodeChildren {
            len: 0,
            cap: 4,
            storage: AntlrChildrenStore {
                spilled: ptr::null(),
            },
        };
        assert!(unsafe { empty_spilled.as_slice() }.is_empty());

        let inline = AntlrNodeChildren {
            len: 2,
            cap: 0,
            storage: AntlrChildrenStore {
                inline_slots: [p1, p2, ptr::null()],
            },
        };
        assert_eq!(unsafe { inline.as_slice() }, &[p1, p2]);

        let spilled_buf = [p1, p2, p3, p4];
        let spilled = AntlrNodeChildren {
            len: 4,
            cap: 4,
            storage: AntlrChildrenStore {
                spilled: spilled_buf.as_ptr(),
            },
        };
        assert_eq!(unsafe { spilled.as_slice() }, &spilled_buf);

        let v1: *const c_void = ptr::without_provenance(0x100);
        let v2: *const c_void = ptr::without_provenance(0x200);
        let v3: *const c_void = ptr::without_provenance(0x300);
        let v4: *const c_void = ptr::without_provenance(0x400);

        let empty_list = AntlrListLabel {
            len: 0,
            cap: 4,
            storage: AntlrListLabelStore {
                spilled: ptr::null(),
            },
        };
        assert!(unsafe { empty_list.list_values_slice() }.is_empty());

        let inline_list = AntlrListLabel {
            len: 2,
            cap: 0,
            storage: AntlrListLabelStore {
                inline_slots: [v1, v2, ptr::null()],
            },
        };
        assert_eq!(unsafe { inline_list.list_values_slice() }, &[v1, v2]);

        let spilled_list_buf = [v1, v2, v3, v4];
        let spilled_list = AntlrListLabel {
            len: 4,
            cap: 4,
            storage: AntlrListLabelStore {
                spilled: spilled_list_buf.as_ptr(),
            },
        };
        assert_eq!(
            unsafe { spilled_list.list_values_slice() },
            &spilled_list_buf
        );
    }

    #[test]
    fn overlay_slices_read_partially_initialized_arena_list() {
        let arena = crate::Arena::new();
        let value = 42u64;
        let mut list = crate::ArenaList::new();
        list.push(&value, &arena);

        let expected: *const c_void = ptr::from_ref(&value).cast();

        // SAFETY: `AntlrListLabel` matches the layout of `ArenaList<&T>`.
        // Inline slots 1..3 remain `MaybeUninit::uninit()`.
        let label_overlay = unsafe { &*ptr::from_ref(&list).cast::<AntlrListLabel>() };
        assert_eq!(label_overlay.len, 1);
        assert_eq!(label_overlay.cap, 0);
        assert_eq!(unsafe { label_overlay.as_slice() }, &[expected]);
        assert_eq!(unsafe { label_overlay.list_values_slice() }, &[expected]);

        // SAFETY: `AntlrNodeChildren` matches the layout of `ArenaList<&T>`.
        let children_overlay = unsafe { &*ptr::from_ref(&list).cast::<AntlrNodeChildren>() };
        assert_eq!(
            unsafe { children_overlay.as_slice() },
            &[expected.cast::<AntlrTreeNode>()]
        );
    }
}
