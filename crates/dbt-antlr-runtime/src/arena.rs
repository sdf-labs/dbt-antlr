#![allow(clippy::mut_from_ref)]
use std::alloc::Layout;
use std::cell::{Cell, RefCell, UnsafeCell};
use std::fmt::{Debug, Formatter};
use std::marker::PhantomData;
use std::mem::MaybeUninit;
use std::ops::Deref;
use std::ptr::{self, NonNull};
use std::slice;

use crate::{
    bump_pool,
    token::{SourceInfo, Token},
    tree::{NodeInner, NodeKindType, TreeNode},
};

const DEFAULT_TOKENS_CAPACITY: usize = 1024;
const DEFAULT_CONTEXTS_CAPACITY: usize = 4096;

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
            tokens: bump_pool::get_spare_or_with_capacity(DEFAULT_TOKENS_CAPACITY),
            contexts: bump_pool::get_spare_or_with_capacity(DEFAULT_CONTEXTS_CAPACITY),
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
    pub(crate) fn alloc_list_store<T: Copy>(&self, len: usize) -> NonNull<T> {
        let layout = Layout::array::<T>(len).expect("slice layout overflow");
        self.contexts.alloc_layout(layout).cast::<T>()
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
        bump_pool::bump_used_bytes(&self.tokens) + bump_pool::bump_used_bytes(&self.contexts)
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
        bump_pool::return_spare(std::mem::take(&mut self.contexts));
        bump_pool::return_spare(std::mem::take(&mut self.tokens));
    }
}

// On 32-bit targets, 4 inline slots make a list of pointers 24 bytes long, so
// `BaseParserRuleContext::base` stays at the 8-byte aligned offset 32.
#[cfg(target_pointer_width = "32")]
pub(crate) const ARENA_LIST_INLINE_CAPACITY: usize = 4;
#[cfg(not(target_pointer_width = "32"))]
pub(crate) const ARENA_LIST_INLINE_CAPACITY: usize = 3;
const ARENA_LIST_INITIAL_SPILL_CAPACITY: usize = 8;

/// The storage of an [`ArenaList`]. `ArenaList::cap` selects the active
/// member.
#[repr(C)]
pub(crate) union ArenaListStorage<T: Copy> {
    inline: [MaybeUninit<T>; ARENA_LIST_INLINE_CAPACITY],
    spilled: NonNull<T>,
}

/// A growable list of `Copy` values, for example the children of a rule
/// context and the values of a list label (`xs+=e`).
///
/// The list keeps up to 3 values (4 on 32-bit targets) inline. If it gets
/// more values, it moves them into a buffer in the [`Arena`] that
/// [`push`](Self::push) receives. If that buffer is full, the list moves the
/// values into a new buffer with double the capacity.
///
/// The arena owns the buffers. Thus the list needs no destructor, and the
/// arena frees the buffers when it drops.
///
/// The list dereferences to a slice.
#[repr(C)]
pub struct ArenaList<'arena, T: Copy> {
    pub(crate) len: u32,
    /// 0 when the values are in `storage.inline`. Otherwise, the capacity of
    /// `storage.spilled`.
    pub(crate) cap: u32,
    pub(crate) storage: ArenaListStorage<T>,
    _arena: PhantomData<&'arena [T]>,
    /// Makes the list `!Freeze`. Without it, rustc can tell LLVM that the
    /// list behind a `&ArenaList` is read-only. Then LLVM can remove the
    /// writes that the parser does through raw pointers (#141).
    _interior: UnsafeCell<()>,
}

impl<'arena, T: Copy> ArenaList<'arena, T> {
    /// An empty list.
    #[inline(always)]
    pub const fn new() -> Self {
        Self {
            len: 0,
            cap: 0,
            storage: ArenaListStorage {
                inline: [MaybeUninit::uninit(); ARENA_LIST_INLINE_CAPACITY],
            },
            _arena: PhantomData,
            _interior: UnsafeCell::new(()),
        }
    }

    /// The number of values.
    #[inline(always)]
    pub fn len(&self) -> usize {
        self.len as usize
    }

    /// True when the list has no values.
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// The values.
    #[inline(always)]
    pub fn as_slice(&self) -> &[T] {
        let ptr = if self.cap == 0 {
            // SAFETY: `cap == 0` selects the inline array, and `MaybeUninit<T>`
            // has the same layout as `T`.
            unsafe { self.storage.inline.as_ptr().cast::<T>() }
        } else {
            // SAFETY: `cap > 0` selects the spilled arena buffer.
            unsafe { self.storage.spilled.as_ptr().cast_const() }
        };
        // SAFETY: The first `self.len` elements in the active buffer are
        // initialized.
        unsafe { slice::from_raw_parts(ptr, self.len as usize) }
    }

    /// Appends `value`. When the list is full, the list allocates a larger
    /// buffer in `arena`.
    #[inline]
    pub fn push(&mut self, value: T, arena: &'arena Arena) {
        let len = self.len as usize;
        if self.cap == 0 {
            if len < ARENA_LIST_INLINE_CAPACITY {
                // SAFETY: `cap == 0` selects the inline array, and `len` is
                // less than `ARENA_LIST_INLINE_CAPACITY`.
                unsafe {
                    self.storage.inline.get_unchecked_mut(len).write(value);
                }
                self.len = (len + 1) as u32;
                return;
            }
            self.spill_and_push(value, arena);
        } else if len < self.cap as usize {
            // SAFETY: `cap > 0` selects the spilled buffer with capacity `cap`,
            // and `len` is less than `cap`.
            unsafe {
                self.storage.spilled.as_ptr().add(len).write(value);
            }
            self.len = (len + 1) as u32;
        } else {
            self.grow_and_push(value, arena);
        }
    }

    /// Removes the last value and returns it. If the list is empty, `pop`
    /// returns `None`.
    #[inline]
    pub fn pop(&mut self) -> Option<T> {
        let last = self.as_slice().last().copied();
        if last.is_some() {
            self.len -= 1;
        }
        last
    }

    /// Keeps the first `len` values and removes the others. If the list has
    /// `len` values or fewer, the list does not change.
    #[inline]
    pub fn truncate(&mut self, len: usize) {
        if len < self.len as usize {
            self.len = len as u32;
        }
    }

    #[cold]
    #[inline(never)]
    fn spill_and_push(&mut self, value: T, arena: &'arena Arena) {
        debug_assert_eq!(self.cap, 0);
        debug_assert_eq!(self.len as usize, ARENA_LIST_INLINE_CAPACITY);
        let dst = arena.alloc_list_store::<T>(ARENA_LIST_INITIAL_SPILL_CAPACITY);
        // SAFETY: `cap == 0` selects the inline array with
        // `ARENA_LIST_INLINE_CAPACITY` initialized elements, and `dst` holds
        // `ARENA_LIST_INITIAL_SPILL_CAPACITY` elements.
        unsafe {
            ptr::copy_nonoverlapping(
                self.storage.inline.as_ptr().cast::<T>(),
                dst.as_ptr(),
                ARENA_LIST_INLINE_CAPACITY,
            );
            dst.as_ptr().add(ARENA_LIST_INLINE_CAPACITY).write(value);
        }
        self.storage.spilled = dst;
        self.cap = ARENA_LIST_INITIAL_SPILL_CAPACITY as u32;
        self.len = (ARENA_LIST_INLINE_CAPACITY + 1) as u32;
    }

    #[cold]
    #[inline(never)]
    fn grow_and_push(&mut self, value: T, arena: &'arena Arena) {
        debug_assert!(self.cap > 0);
        debug_assert_eq!(self.len, self.cap);
        let old_cap = self.cap as usize;
        let new_cap = self
            .cap
            .checked_mul(2)
            .expect("ArenaList capacity overflow");
        let dst = arena.alloc_list_store::<T>(new_cap as usize);
        // SAFETY: `self.storage.spilled` holds `old_cap` initialized elements,
        // and `dst` holds `new_cap` elements.
        unsafe {
            ptr::copy_nonoverlapping(self.storage.spilled.as_ptr(), dst.as_ptr(), old_cap);
            dst.as_ptr().add(old_cap).write(value);
        }
        self.storage.spilled = dst;
        self.cap = new_cap;
        self.len = (old_cap + 1) as u32;
    }
}

impl<T: Copy> Default for ArenaList<'_, T> {
    #[inline(always)]
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Copy> Deref for ArenaList<'_, T> {
    type Target = [T];

    #[inline(always)]
    fn deref(&self) -> &[T] {
        self.as_slice()
    }
}

impl<'a, T: Copy> IntoIterator for &'a ArenaList<'_, T> {
    type Item = &'a T;
    type IntoIter = slice::Iter<'a, T>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.as_slice().iter()
    }
}

impl<T: Copy + Debug> Debug for ArenaList<'_, T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.as_slice()).finish()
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

#[cfg(test)]
mod tests {
    use std::mem::{align_of, size_of};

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
        bump_pool::with_isolated_pool(|pool| {
            let (first_token, first_context) = Arena::with(|a| {
                (
                    a.alloc_string("abc".to_owned()).as_ptr(),
                    a.alloc_payload(1u64) as *mut u64,
                )
            });
            assert_eq!(pool.cached_count(), 2);
            let (second_token, second_context) = Arena::with(|a| {
                (
                    a.alloc_string("def".to_owned()).as_ptr(),
                    a.alloc_payload(2u64) as *mut u64,
                )
            });
            assert_eq!(first_token, second_token);
            assert_eq!(first_context, second_context);
        });
    }

    #[test]
    #[serial_test::serial]
    fn nested_arenas_do_not_share_bumps() {
        bump_pool::with_isolated_pool(|_| {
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
        });
    }

    #[test]
    #[serial_test::serial]
    fn oversized_bump_is_dropped_and_other_bump_is_reused() {
        use crate::bump_pool::MAX_SPARE_BUMP_BYTES;

        bump_pool::with_isolated_pool(|pool| {
            let surviving = Arena::with(|a| {
                let _ = a.alloc_string("x".repeat(MAX_SPARE_BUMP_BYTES + 1));
                assert!(a.tokens.allocated_bytes() > MAX_SPARE_BUMP_BYTES);
                a.alloc_payload(1u64) as *const u64
            });
            assert_eq!(pool.cached_count(), 1);

            Arena::with(|a| {
                assert!(a.tokens.allocated_bytes() <= MAX_SPARE_BUMP_BYTES);
                assert_eq!(a.tokens.alloc(2u64) as *const u64, surviving);

                let _ = a
                    .contexts
                    .alloc_slice_fill_copy(MAX_SPARE_BUMP_BYTES + 1, 0u8);
                assert!(a.contexts.allocated_bytes() > MAX_SPARE_BUMP_BYTES);
            });
            assert_eq!(pool.cached_count(), 1);

            Arena::with(|a| {
                assert_eq!(a.tokens.alloc(3u64) as *const u64, surviving);
                assert!(a.contexts.allocated_bytes() <= MAX_SPARE_BUMP_BYTES);
            });
        });
    }

    #[cfg(feature = "arena-allocation-limit")]
    #[test]
    #[serial_test::serial]
    fn arena_with_limit_enforces_small_limit() {
        bump_pool::with_isolated_pool(|_| {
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

        bump_pool::with_isolated_pool(|_| {
            Arena::with(|a| {
                assert_eq!(a.allocation_limit_bytes(), 1024);
                assert_eq!(a.used_bytes(), 0);
            });
        });
    }

    #[cfg(feature = "arena-allocation-limit")]
    #[test]
    #[serial_test::serial]
    fn limited_arena_reuses_spare_bumps_larger_than_limit() {
        bump_pool::with_isolated_pool(|_| {
            let (first, residual) = Arena::with_limit(0, |a| {
                (a.alloc_payload(1u64) as *mut u64, a.total_allocated_bytes())
            });
            Arena::with_limit(1, |a| {
                assert_eq!(a.total_allocated_bytes(), residual);
                assert_eq!(a.used_bytes(), 0);
                assert_eq!(a.alloc_payload(2u64) as *mut u64, first);
            });
        });
    }

    #[cfg(feature = "arena-allocation-limit")]
    #[test]
    #[serial_test::serial]
    fn limit_counts_bytes_in_use_not_reused_capacity() {
        bump_pool::with_isolated_pool(|_| {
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
        });
    }

    #[cfg(feature = "arena-allocation-limit")]
    #[test]
    #[serial_test::serial]
    fn limit_error_reports_used_bytes_not_reused_capacity() {
        bump_pool::with_isolated_pool(|_| {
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
        });
    }

    #[test]
    fn arena_list_of_pointers_has_the_children_layout() {
        #[cfg(target_pointer_width = "64")]
        {
            assert_eq!(size_of::<ArenaList<'_, &u8>>(), 32);
            assert_eq!(align_of::<ArenaList<'_, &u8>>(), 8);
        }
        #[cfg(target_pointer_width = "32")]
        {
            assert_eq!(size_of::<ArenaList<'_, &u8>>(), 24);
            assert_eq!(align_of::<ArenaList<'_, &u8>>(), 4);
        }
    }

    #[test]
    #[serial_test::serial]
    fn arena_list_inline_spill_grow_pop_and_truncate() {
        bump_pool::with_isolated_pool(|_| {
            Arena::with(|arena| {
                let mut list = ArenaList::<usize>::new();

                assert!(list.is_empty());
                assert_eq!(list.len(), 0);
                assert_eq!(list.cap, 0);
                assert!(list.as_slice().is_empty());
                assert_eq!(list.pop(), None);
                list.truncate(5);
                assert_eq!(list.len(), 0);

                for value in 0..ARENA_LIST_INLINE_CAPACITY {
                    list.push(value, arena);
                    assert_eq!(list.cap, 0);
                    assert_eq!(list.len(), value + 1);
                    assert_eq!(list[value], value);
                }
                assert_eq!(list.get(ARENA_LIST_INLINE_CAPACITY), None);

                list.truncate(10);
                assert_eq!(list.len(), ARENA_LIST_INLINE_CAPACITY);
                assert_eq!(list.pop(), Some(ARENA_LIST_INLINE_CAPACITY - 1));
                list.truncate(1);
                assert_eq!(*list, [0]);
                assert_eq!(list.cap, 0);

                for value in 1..ARENA_LIST_INLINE_CAPACITY {
                    list.push(value, arena);
                }
                assert_eq!(list.cap, 0);

                list.push(ARENA_LIST_INLINE_CAPACITY, arena);
                assert_eq!(list.cap as usize, ARENA_LIST_INITIAL_SPILL_CAPACITY);
                assert_eq!(list.len(), ARENA_LIST_INLINE_CAPACITY + 1);

                for value in (ARENA_LIST_INLINE_CAPACITY + 1)..ARENA_LIST_INITIAL_SPILL_CAPACITY {
                    list.push(value, arena);
                    assert_eq!(list.cap as usize, ARENA_LIST_INITIAL_SPILL_CAPACITY);
                }
                list.push(ARENA_LIST_INITIAL_SPILL_CAPACITY, arena);
                assert_eq!(list.cap as usize, 2 * ARENA_LIST_INITIAL_SPILL_CAPACITY);
                for value in (ARENA_LIST_INITIAL_SPILL_CAPACITY + 1)..35 {
                    list.push(value, arena);
                }
                assert_eq!(list.len(), 35);
                assert_eq!(list.cap, 64);
                assert!(list.iter().copied().eq(0..35));
                assert!((&list).into_iter().copied().eq(0..35));

                list.truncate(100);
                assert_eq!(list.len(), 35);
                list.truncate(5);
                assert_eq!(list.pop(), Some(4));
                list.push(40, arena);
                assert_eq!(*list, [0, 1, 2, 3, 40]);
                assert_eq!(list.cap, 64);
                assert_eq!(format!("{list:?}"), "[0, 1, 2, 3, 40]");
            })
        });
    }

    #[test]
    #[serial_test::serial]
    fn arena_list_of_zero_sized_and_over_aligned_values_spills_and_grows() {
        #[derive(Clone, Copy, Debug, PartialEq)]
        #[repr(align(32))]
        struct Aligned(usize);

        bump_pool::with_isolated_pool(|_| {
            Arena::with(|arena| {
                let mut units = ArenaList::<()>::new();
                let mut aligned = ArenaList::<Aligned>::new();
                assert_eq!(aligned.as_ptr().align_offset(32), 0);
                for value in 0..20 {
                    units.push((), arena);
                    aligned.push(Aligned(value), arena);
                    assert_eq!(aligned.as_ptr().align_offset(32), 0);
                }
                assert_eq!((units.len(), units.cap), (20, 32));
                assert_eq!(units.pop(), Some(()));
                assert_eq!(aligned.cap, 32);
                assert!(aligned.iter().map(|value| value.0).eq(0..20));
            })
        });
    }
}
