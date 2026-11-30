#![allow(clippy::mut_from_ref)]
use std::alloc::Layout;
use std::cell::{Cell, RefCell};
use std::ptr::{self, NonNull};

use crate::{
    token::{SourceInfo, Token},
    tree::{NodeInner, NodeKindType, TreeNode},
};

const DEFAULT_TOKENS_CAPACITY: usize = 1024;
const DEFAULT_CONTEXTS_CAPACITY: usize = 4096;
const MAX_SPARE_BUMP_BYTES: usize = 1024 * 1024;

#[derive(Debug)]
pub struct Arena {
    tokens: bumpalo::Bump,
    contexts: bumpalo::Bump,
    primary_source_info: Cell<*mut SourceInfo<'static>>,
    source_infos: RefCell<Vec<*mut SourceInfo<'static>>>,
    #[cfg(feature = "arena-allocation-limit")]
    limit_bytes: usize,
}

macro_rules! check_allocation_limit {
    ($arena:expr) => {
        #[cfg(feature = "arena-allocation-limit")]
        {
            if $arena.limit_bytes > 0 && $arena.used_bytes() > $arena.limit_bytes {
                return std::ptr::null_mut();
            }
        }
    };
}

#[repr(C)]
pub(crate) struct NodeAllocLayout<Header, Body> {
    pub(crate) header: Header,
    pub(crate) body: Body,
}

impl Arena {
    /// Invoke the callback function with a reference to a local `Arena`.
    ///
    /// The arena drops when the callback returns.
    pub fn with<F, R>(f: F) -> R
    where
        F: for<'a> FnOnce(&'a Arena) -> R,
    {
        let arena = Arena::new();
        f(&arena)
    }

    #[cfg(feature = "arena-allocation-limit")]
    pub fn with_limit<F, R>(limit_bytes: usize, f: F) -> R
    where
        F: for<'a> FnOnce(&'a Arena) -> R,
    {
        let arena = Arena::new_with_limit(limit_bytes);
        f(&arena)
    }

    pub(crate) fn new() -> Self {
        #[cfg(feature = "arena-allocation-limit")]
        let limit_bytes = get_default_arena_alloc_limit();
        #[cfg(not(feature = "arena-allocation-limit"))]
        let limit_bytes = 0;
        Self::new_with_limit(limit_bytes)
    }

    fn new_with_limit(limit_bytes: usize) -> Self {
        #[cfg(not(feature = "arena-allocation-limit"))]
        let _ = limit_bytes;
        Self {
            tokens: take_spare_bump_or_make_new(&SPARE_TOKEN_BUMP, DEFAULT_TOKENS_CAPACITY),
            contexts: take_spare_bump_or_make_new(&SPARE_CONTEXT_BUMP, DEFAULT_CONTEXTS_CAPACITY),
            primary_source_info: Cell::new(ptr::null_mut()),
            source_infos: RefCell::new(Vec::new()),
            #[cfg(feature = "arena-allocation-limit")]
            limit_bytes,
        }
    }

    #[inline(always)]
    pub fn alloc_token<T>(&self, value: T) -> &mut T
    where
        T: Token,
    {
        self.tokens.alloc(value)
    }

    pub fn alloc_string(&self, value: String) -> &str {
        self.tokens.alloc_str(value.as_str())
    }

    pub(crate) fn alloc_source_info<'a, 'input>(
        &'a self,
        value: SourceInfo<'input>,
    ) -> &'a SourceInfo<'input> {
        let ptr = self.tokens.alloc(value);
        let raw = (ptr as *mut SourceInfo<'input>).cast::<SourceInfo<'static>>();
        if self.primary_source_info.get().is_null() {
            self.primary_source_info.set(raw);
        } else {
            self.source_infos.borrow_mut().push(raw);
        }
        ptr
    }

    #[cfg(feature = "ffi")]
    pub(crate) fn stream_source_info(&self, input: &str) -> *const std::ffi::c_void {
        let matches_input = |raw: *mut SourceInfo<'static>| -> bool {
            // SAFETY: Every non-null pointer in `primary_source_info` and
            // `source_infos` points to an initialized `SourceInfo` in `self.tokens`.
            let info = unsafe { &*raw };
            info.fallback.is_none()
                && info.input.as_ptr() == input.as_ptr()
                && info.input.len() == input.len()
        };
        let first = self.primary_source_info.get();
        if !first.is_null() && matches_input(first) {
            return first.cast();
        }
        for &raw in self.source_infos.borrow().iter() {
            if matches_input(raw) {
                return raw.cast();
            }
        }
        ptr::null()
    }

    #[inline]
    pub fn alloc_labeled_node<'input, 'a, N, I, Tok>(
        &self,
        value: I,
    ) -> *mut TreeNode<'input, 'a, N, Tok>
    where
        'input: 'a,
        N: NodeKindType<'a, Tok>,
        I: NodeInner<'input, 'a, N, Tok>,
        Tok: Token + 'input,
    {
        check_allocation_limit!(self);
        self.contexts.alloc(value) as *mut _ as *mut TreeNode<'input, 'a, N, Tok>
    }

    #[inline]
    pub fn alloc_zeroed_node<'input, 'a, N, I, Tok>(
        &'a self,
        body: I,
    ) -> *mut TreeNode<'input, 'a, N, Tok>
    where
        'input: 'a,
        N: NodeKindType<'a, Tok>,
        I: NodeInner<'input, 'a, N, Tok>,
        Tok: Token + 'input,
    {
        check_allocation_limit!(self);
        let zeroed_header = unsafe { std::mem::zeroed::<TreeNode<'input, 'a, N, Tok>>() };
        let ptr = self.contexts.alloc(NodeAllocLayout {
            header: zeroed_header,
            body,
        });
        ptr as *mut _ as *mut TreeNode<'input, 'a, N, Tok>
    }

    #[inline]
    pub fn alloc_node<'input, 'a, N, I, Tok>(
        &'a self,
        header: TreeNode<'input, 'a, N, Tok>,
        body: I,
    ) -> *mut TreeNode<'input, 'a, N, Tok>
    where
        'input: 'a,
        N: NodeKindType<'a, Tok>,
        I: NodeInner<'input, 'a, N, Tok>,
        Tok: Token + 'input,
    {
        check_allocation_limit!(self);
        let ptr = self.contexts.alloc(NodeAllocLayout { header, body });
        ptr as *mut _ as *mut TreeNode<'input, 'a, N, Tok>
    }

    #[inline]
    pub(crate) fn alloc_node_children_store<'input, 'a, N, Tok>(
        &'a self,
        len: usize,
    ) -> NonNull<&'a TreeNode<'input, 'a, N, Tok>>
    where
        'input: 'a,
        N: NodeKindType<'a, Tok>,
        Tok: Token + 'input,
    {
        let layout =
            Layout::array::<&'a TreeNode<'input, 'a, N, Tok>>(len).expect("slice layout overflow");
        self.contexts
            .alloc_layout(layout)
            .cast::<&'a TreeNode<'input, 'a, N, Tok>>()
    }

    pub fn alloc_exception<'a, T>(&'a self, value: T) -> bumpalo::boxed::Box<'a, T> {
        bumpalo::boxed::Box::new_in(value, &self.contexts)
    }

    pub fn alloc_payload<T>(&self, value: T) -> &mut T {
        self.contexts.alloc(value)
    }

    pub fn total_allocated_bytes(&self) -> usize {
        self.tokens.allocated_bytes() + self.contexts.allocated_bytes()
    }

    #[inline]
    pub fn used_bytes(&self) -> usize {
        bump_used_bytes(&self.tokens) + bump_used_bytes(&self.contexts)
    }

    #[cfg(feature = "arena-allocation-limit")]
    pub fn allocation_limit_bytes(&self) -> usize {
        self.limit_bytes
    }
}

impl Drop for Arena {
    fn drop(&mut self) {
        let first = *self.primary_source_info.get_mut();
        if !first.is_null() {
            // SAFETY: `first` lives in `self.tokens` and is dropped once before `self.tokens` resets.
            unsafe {
                ptr::drop_in_place(first);
            }
        }
        for &mut ptr in self.source_infos.get_mut() {
            // SAFETY: `ptr` lives in `self.tokens` and is dropped once before `self.tokens` resets.
            unsafe {
                ptr::drop_in_place(ptr);
            }
        }
        give_back_spare_bump_or_drop(std::mem::take(&mut self.tokens), &SPARE_TOKEN_BUMP);
        give_back_spare_bump_or_drop(std::mem::take(&mut self.contexts), &SPARE_CONTEXT_BUMP);
    }
}

pub(crate) fn is_ref_in_arena<T>(ptr: &T, arena: &bumpalo::Bump) -> bool {
    let p = ptr as *const T as usize;
    ptr_in_arena(p, arena)
}

pub(crate) fn is_slice_in_arena<T>(ptr: &[T], arena: &bumpalo::Bump) -> bool {
    let p = ptr.as_ptr() as usize;
    ptr_in_arena(p, arena)
}

fn ptr_in_arena(ptr: usize, arena: &bumpalo::Bump) -> bool {
    // SAFETY: No allocation runs on `arena` during chunk iteration.
    unsafe {
        arena.iter_allocated_chunks_raw().any(|(start, size)| {
            let start = start as usize;
            let end = start + size;
            ptr >= start && ptr < end
        })
    }
}

#[inline]
fn bump_used_bytes(bump: &bumpalo::Bump) -> usize {
    bump.allocated_bytes() - bump.chunk_capacity()
}

#[cfg(feature = "arena-allocation-limit")]
pub fn set_default_arena_alloc_limit(limit_bytes: usize) {
    ARENA_ALLOC_LIMIT.store(limit_bytes, std::sync::atomic::Ordering::SeqCst);
}

#[cfg(feature = "arena-allocation-limit")]
pub fn get_default_arena_alloc_limit() -> usize {
    ARENA_ALLOC_LIMIT.load(std::sync::atomic::Ordering::SeqCst)
}

#[cfg(feature = "arena-allocation-limit")]
static ARENA_ALLOC_LIMIT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

type SpareBumpSlot = std::thread::LocalKey<Cell<Option<bumpalo::Bump>>>;

fn take_spare_bump_or_make_new(
    slot: &'static SpareBumpSlot,
    default_capacity: usize,
) -> bumpalo::Bump {
    slot.try_with(Cell::take)
        .ok()
        .flatten()
        .unwrap_or_else(|| bumpalo::Bump::with_capacity(default_capacity))
}

fn give_back_spare_bump_or_drop(mut bump: bumpalo::Bump, slot: &'static SpareBumpSlot) {
    bump.reset();
    if bump.allocated_bytes() <= MAX_SPARE_BUMP_BYTES {
        let _ = slot.try_with(|spare| drop(spare.replace(Some(bump))));
    }
}

thread_local! {
    static SPARE_TOKEN_BUMP: Cell<Option<bumpalo::Bump>> = const { Cell::new(None) };
    static SPARE_CONTEXT_BUMP: Cell<Option<bumpalo::Bump>> = const { Cell::new(None) };
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(feature = "arena-allocation-limit")]
    use crate::parser_rule_context::EmptyParserRuleContext;
    #[cfg(feature = "arena-allocation-limit")]
    use crate::rule_context::{EmptyCustomRuleContext, EmptyNodeKind};
    #[cfg(feature = "arena-allocation-limit")]
    use crate::token::{CommonToken, SourceInfo};

    #[test]
    #[serial_test::serial]
    fn arena_reuses_spare_bumps_on_same_thread() {
        let (first_token, first_context) = Arena::with(|a| {
            (
                a.alloc_string("abc".to_owned()).as_ptr(),
                a.alloc_payload(1u64) as *mut u64,
            )
        });
        let (second_token, second_context) = Arena::with(|a| {
            (
                a.alloc_string("def".to_owned()).as_ptr(),
                a.alloc_payload(2u64) as *mut u64,
            )
        });
        assert_eq!(first_token, second_token);
        assert_eq!(first_context, second_context);
    }

    #[test]
    #[serial_test::serial]
    fn nested_arenas_do_not_share_bumps() {
        Arena::with(|outer| {
            let value = outer.alloc_payload(7u64);
            let outer_ptr = value as *mut u64;
            Arena::with(|inner| {
                let inner_value = inner.alloc_payload(9u64);
                assert!(!is_ref_in_arena(inner_value, &outer.contexts));
                assert_ne!(inner_value as *mut u64, outer_ptr);
            });
            let _ = Arena::with(|reused| *reused.alloc_payload(11u64));
            assert_eq!(*value, 7);
        });
    }

    #[test]
    #[serial_test::serial]
    fn oversized_bump_is_dropped_and_other_bump_is_reused() {
        let small_context = Arena::with(|a| {
            let _ = a.alloc_string("x".repeat(MAX_SPARE_BUMP_BYTES + 1));
            assert!(a.tokens.allocated_bytes() > MAX_SPARE_BUMP_BYTES);
            a.alloc_payload(1u64) as *mut u64
        });
        let small_token = Arena::with(|a| {
            assert!(a.tokens.allocated_bytes() <= MAX_SPARE_BUMP_BYTES);
            assert_eq!(a.alloc_payload(2u64) as *mut u64, small_context);

            let tok_ptr = a.alloc_string("abc".to_owned()).as_ptr();
            let _ = a
                .contexts
                .alloc_slice_fill_copy(MAX_SPARE_BUMP_BYTES + 1, 0u8);
            assert!(a.contexts.allocated_bytes() > MAX_SPARE_BUMP_BYTES);
            tok_ptr
        });
        Arena::with(|a| {
            assert_eq!(a.alloc_string("def".to_owned()).as_ptr(), small_token);
            assert!(a.contexts.allocated_bytes() <= MAX_SPARE_BUMP_BYTES);
        });
    }

    #[cfg(feature = "arena-allocation-limit")]
    #[test]
    fn arena_with_limit_enforces_small_limit() {
        Arena::with_limit(512, |a| {
            assert_eq!(a.allocation_limit_bytes(), 512);
            assert_eq!(a.used_bytes(), 0);

            let source = a.alloc_source_info(SourceInfo::new_stream("a"));
            let tok = a.alloc_token(CommonToken::new_slice(source, 1, 0, 0, 0, 0));
            let node = TreeNode::<EmptyNodeKind>::create_token_node(a, tok);
            assert!(!node.is_null());

            let _ = a.alloc_string("x".repeat(4096));
            let over_limit = TreeNode::<EmptyNodeKind>::create_token_node(a, tok);
            assert!(over_limit.is_null());
        });
    }

    #[cfg(feature = "arena-allocation-limit")]
    #[test]
    #[serial_test::serial]
    fn arena_default_limit_starts_within_limit() {
        struct ResetDefaultLimit;
        impl Drop for ResetDefaultLimit {
            fn drop(&mut self) {
                set_default_arena_alloc_limit(0);
            }
        }
        let _guard = ResetDefaultLimit;

        set_default_arena_alloc_limit(1024);

        Arena::with(|a| {
            assert_eq!(a.allocation_limit_bytes(), 1024);
            assert_eq!(a.used_bytes(), 0);
        });
    }

    #[cfg(feature = "arena-allocation-limit")]
    #[test]
    #[serial_test::serial]
    fn limited_arena_reuses_spare_bumps_larger_than_limit() {
        let (first, residual) = Arena::with_limit(0, |a| {
            (a.alloc_payload(1u64) as *mut u64, a.total_allocated_bytes())
        });
        Arena::with_limit(1, |a| {
            assert_eq!(a.total_allocated_bytes(), residual);
            assert_eq!(a.used_bytes(), 0);
            assert_eq!(a.alloc_payload(2u64) as *mut u64, first);
        });
    }

    #[cfg(feature = "arena-allocation-limit")]
    #[test]
    #[serial_test::serial]
    fn limit_counts_bytes_in_use_not_reused_capacity() {
        Arena::with_limit(0, |a| {
            let _ = a.alloc_string("x".repeat(64 * 1024));
        });
        let residual = Arena::with_limit(0, |a| a.total_allocated_bytes());
        Arena::with_limit(residual, |a| {
            assert_eq!(a.total_allocated_bytes(), residual);
            assert_eq!(a.used_bytes(), 0);

            let _ = a.alloc_payload([0u8; 8 * 1024]);
            assert!(a.total_allocated_bytes() > residual);
            assert!(a.used_bytes() < residual);

            let source = a.alloc_source_info(SourceInfo::new_stream("a"));
            let tok = a.alloc_token(CommonToken::new_slice(source, 1, 0, 0, 0, 0));
            assert!(!TreeNode::<EmptyNodeKind>::create_token_node(a, tok).is_null());
        });
    }

    #[cfg(feature = "arena-allocation-limit")]
    #[test]
    #[serial_test::serial]
    fn limit_error_reports_used_bytes_not_reused_capacity() {
        Arena::with_limit(0, |a| {
            let _ = a.alloc_string("x".repeat(64 * 1024));
        });
        Arena::with_limit(512, |a| {
            assert!(a.total_allocated_bytes() >= 64 * 1024);
            let _ = a.alloc_string("x".repeat(1024));
            let err = EmptyParserRuleContext::<CommonToken<'_>>::create(
                a,
                None,
                -1,
                EmptyCustomRuleContext::default(),
            )
            .unwrap_err();
            assert_eq!(
                err.to_string(),
                format!(
                    "Arena allocation exceeded limit of 512B: total allocated size {}B",
                    a.used_bytes()
                )
            );
        });
    }
}
