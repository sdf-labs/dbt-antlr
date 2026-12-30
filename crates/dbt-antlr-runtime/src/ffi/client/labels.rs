//! Zero-copy views of element labels (`x=e`, `xs+=e`) on rule nodes.

use std::ffi::c_void;
use std::fmt;
use std::iter::FusedIterator;
use std::marker::PhantomData;
use std::ptr::NonNull;

use crate::ffi::overlay::{AntlrToken, AntlrTreeNode};

use super::session::SessionCore;
use super::token::Token;
use super::tree::{FromRuleTree, Tree};

/// The runtime value of an element label on a rule node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabelValue<'s> {
    /// Value of a single token label (`x=ID`).
    Token(Option<Token<'s>>),
    /// Value of a token list label (`xs+=ID`).
    TokenList(LabelTokens<'s>),
    /// Value of a single rule label (`x=expr`).
    Rule(Option<Tree<'s>>),
    /// Value of a rule list label (`xs+=expr`).
    RuleList(LabelRules<'s, Tree<'s>>),
}

/// A zero-copy view of a token list label (`xs+=ID`) on a rule node.
#[derive(Clone, Copy)]
pub struct LabelTokens<'s> {
    session: &'s SessionCore<'s>,
    raw: &'s [*const c_void],
}

// SAFETY: `SessionCore` is `Send + Sync` and `raw` borrows immutable arena
// pointers valid for `'s`.
unsafe impl Send for LabelTokens<'_> {}
// SAFETY: Concurrent shared access is read-only.
unsafe impl Sync for LabelTokens<'_> {}

impl<'s> LabelTokens<'s> {
    #[inline]
    pub(crate) fn new(session: &'s SessionCore<'s>, raw: &'s [*const c_void]) -> Self {
        Self { session, raw }
    }

    #[inline]
    pub(crate) fn empty(session: &'s SessionCore<'s>) -> Self {
        Self { session, raw: &[] }
    }

    /// Returns the number of tokens in this list label.
    #[inline]
    pub fn len(&self) -> usize {
        self.raw.len()
    }

    /// Returns `true` when this list label has no tokens.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.raw.is_empty()
    }

    /// Returns the token at `index`, or `None` when out of range.
    #[inline]
    pub fn get(&self, index: usize) -> Option<Token<'s>> {
        let &elem = self.raw.get(index)?;
        let ptr = NonNull::new(elem.cast::<AntlrToken>().cast_mut())?;
        Some(Token::new_unchecked(self.session, ptr))
    }

    /// Returns an iterator over all tokens in this list label.
    #[inline]
    pub fn iter(&self) -> LabelTokensIter<'s> {
        LabelTokensIter {
            session: self.session,
            raw: self.raw,
        }
    }
}

impl PartialEq for LabelTokens<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len() && self.iter().eq(other.iter())
    }
}

impl Eq for LabelTokens<'_> {}

impl<'s> IntoIterator for LabelTokens<'s> {
    type Item = Token<'s>;
    type IntoIter = LabelTokensIter<'s>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'s> IntoIterator for &LabelTokens<'s> {
    type Item = Token<'s>;
    type IntoIter = LabelTokensIter<'s>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl fmt::Debug for LabelTokens<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

/// An iterator over the tokens in a [`LabelTokens`] view.
#[derive(Clone, Copy)]
pub struct LabelTokensIter<'s> {
    session: &'s SessionCore<'s>,
    raw: &'s [*const c_void],
}

// SAFETY: `SessionCore` is `Send + Sync` and `raw` borrows immutable arena
// pointers valid for `'s`.
unsafe impl Send for LabelTokensIter<'_> {}
// SAFETY: Concurrent shared access is read-only.
unsafe impl Sync for LabelTokensIter<'_> {}

impl<'s> Iterator for LabelTokensIter<'s> {
    type Item = Token<'s>;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        while let Some((&first, rest)) = self.raw.split_first() {
            self.raw = rest;
            if let Some(ptr) = NonNull::new(first.cast::<AntlrToken>().cast_mut()) {
                return Some(Token::new_unchecked(self.session, ptr));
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

impl<'s> DoubleEndedIterator for LabelTokensIter<'s> {
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        while let Some((&last, rest)) = self.raw.split_last() {
            self.raw = rest;
            if let Some(ptr) = NonNull::new(last.cast::<AntlrToken>().cast_mut()) {
                return Some(Token::new_unchecked(self.session, ptr));
            }
        }
        None
    }
}

impl ExactSizeIterator for LabelTokensIter<'_> {
    #[inline]
    fn len(&self) -> usize {
        self.raw.len()
    }
}

impl FusedIterator for LabelTokensIter<'_> {}

impl fmt::Debug for LabelTokensIter<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LabelTokensIter")
            .field("remaining", &self.raw.len())
            .finish()
    }
}

/// A zero-copy view of a rule list label (`xs+=expr`) on a rule node.
pub struct LabelRules<'s, T = Tree<'s>> {
    session: &'s SessionCore<'s>,
    raw: &'s [*const c_void],
    target_offset: u32,
    _marker: PhantomData<fn() -> T>,
}

// SAFETY: `SessionCore` is `Send + Sync` and `raw` borrows immutable arena
// pointers valid for `'s`.
unsafe impl<T> Send for LabelRules<'_, T> {}
// SAFETY: Concurrent shared access is read-only.
unsafe impl<T> Sync for LabelRules<'_, T> {}

impl<T> Clone for LabelRules<'_, T> {
    #[inline]
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for LabelRules<'_, T> {}

impl<'s, T> LabelRules<'s, T> {
    /// Constructs a rule list label view.
    ///
    /// # Safety
    ///
    /// Every non-null element in `raw` must point to a live rule context value
    /// at byte offset `target_offset` inside a rule node of the rule that `T`
    /// represents.
    #[inline]
    pub(crate) unsafe fn new_unchecked(
        session: &'s SessionCore<'s>,
        raw: &'s [*const c_void],
        target_offset: u32,
    ) -> Self {
        Self {
            session,
            raw,
            target_offset,
            _marker: PhantomData,
        }
    }

    #[inline]
    pub(crate) fn empty(session: &'s SessionCore<'s>) -> Self {
        Self {
            session,
            raw: &[],
            target_offset: 0,
            _marker: PhantomData,
        }
    }

    /// Returns the number of rule nodes in this list label.
    #[inline]
    pub fn len(&self) -> usize {
        self.raw.len()
    }

    /// Returns `true` when this list label has no rule nodes.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.raw.is_empty()
    }
}

impl<'s, T: FromRuleTree<'s>> LabelRules<'s, T> {
    #[inline]
    fn resolve(&self, elem: *const c_void) -> Option<T> {
        if elem.is_null() {
            return None;
        }
        // SAFETY: `elem` points `target_offset` bytes inside a live
        // `AntlrTreeNode` allocation owned by `self.session`.
        let node_ptr = unsafe {
            elem.cast::<u8>()
                .sub(self.target_offset as usize)
                .cast::<AntlrTreeNode>()
        };
        let ptr = NonNull::new(node_ptr.cast_mut())?;
        let tree = Tree::new_unchecked(self.session, ptr, None);
        // SAFETY: The constructor guaranteed that every node in `raw` matches `T`.
        Some(unsafe { T::from_rule_tree_unchecked(tree) })
    }

    /// Returns the rule node at `index`, or `None` when out of range.
    #[inline]
    pub fn get(&self, index: usize) -> Option<T> {
        let &elem = self.raw.get(index)?;
        self.resolve(elem)
    }

    /// Returns an iterator over all rule nodes in this list label.
    #[inline]
    pub fn iter(&self) -> LabelRulesIter<'s, T> {
        LabelRulesIter {
            session: self.session,
            raw: self.raw,
            target_offset: self.target_offset,
            _marker: PhantomData,
        }
    }
}

impl<'s, T: FromRuleTree<'s> + PartialEq> PartialEq for LabelRules<'s, T> {
    fn eq(&self, other: &Self) -> bool {
        self.len() == other.len() && self.iter().eq(other.iter())
    }
}

impl<'s, T: FromRuleTree<'s> + Eq> Eq for LabelRules<'s, T> {}

impl<'s, T: FromRuleTree<'s>> IntoIterator for LabelRules<'s, T> {
    type Item = T;
    type IntoIter = LabelRulesIter<'s, T>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'s, T: FromRuleTree<'s>> IntoIterator for &LabelRules<'s, T> {
    type Item = T;
    type IntoIter = LabelRulesIter<'s, T>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'s, T: FromRuleTree<'s> + fmt::Debug> fmt::Debug for LabelRules<'s, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

/// An iterator over the rule nodes in a [`LabelRules`] view.
pub struct LabelRulesIter<'s, T = Tree<'s>> {
    session: &'s SessionCore<'s>,
    raw: &'s [*const c_void],
    target_offset: u32,
    _marker: PhantomData<fn() -> T>,
}

// SAFETY: `SessionCore` is `Send + Sync` and `raw` borrows immutable arena
// pointers valid for `'s`.
unsafe impl<T> Send for LabelRulesIter<'_, T> {}
// SAFETY: Concurrent shared access is read-only.
unsafe impl<T> Sync for LabelRulesIter<'_, T> {}

impl<T> Clone for LabelRulesIter<'_, T> {
    #[inline]
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> Copy for LabelRulesIter<'_, T> {}

impl<'s, T: FromRuleTree<'s>> LabelRulesIter<'s, T> {
    #[inline]
    fn resolve(&self, elem: *const c_void) -> Option<T> {
        if elem.is_null() {
            return None;
        }
        // SAFETY: `elem` points `target_offset` bytes inside a live
        // `AntlrTreeNode` allocation owned by `self.session`.
        let node_ptr = unsafe {
            elem.cast::<u8>()
                .sub(self.target_offset as usize)
                .cast::<AntlrTreeNode>()
        };
        let ptr = NonNull::new(node_ptr.cast_mut())?;
        let tree = Tree::new_unchecked(self.session, ptr, None);
        // SAFETY: The constructor guaranteed that every node in `raw` matches `T`.
        Some(unsafe { T::from_rule_tree_unchecked(tree) })
    }
}

impl<'s, T: FromRuleTree<'s>> Iterator for LabelRulesIter<'s, T> {
    type Item = T;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        while let Some((&first, rest)) = self.raw.split_first() {
            self.raw = rest;
            if let Some(node) = self.resolve(first) {
                return Some(node);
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

impl<'s, T: FromRuleTree<'s>> DoubleEndedIterator for LabelRulesIter<'s, T> {
    #[inline]
    fn next_back(&mut self) -> Option<Self::Item> {
        while let Some((&last, rest)) = self.raw.split_last() {
            self.raw = rest;
            if let Some(node) = self.resolve(last) {
                return Some(node);
            }
        }
        None
    }
}

impl<'s, T: FromRuleTree<'s>> ExactSizeIterator for LabelRulesIter<'s, T> {
    #[inline]
    fn len(&self) -> usize {
        self.raw.len()
    }
}

impl<'s, T: FromRuleTree<'s>> FusedIterator for LabelRulesIter<'s, T> {}

impl<T> fmt::Debug for LabelRulesIter<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LabelRulesIter")
            .field("remaining", &self.raw.len())
            .finish()
    }
}
