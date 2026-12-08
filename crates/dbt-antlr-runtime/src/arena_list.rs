//! [`ArenaList`], a growable list of `Copy` values whose storage is in an
//! [`Arena`].

use std::cell::UnsafeCell;
use std::fmt::{Debug, Formatter};
use std::marker::PhantomData;
use std::mem::MaybeUninit;
use std::ops::Deref;
use std::ptr::{self, NonNull};
use std::slice;

use crate::Arena;

// On 32-bit targets, 4 inline slots make a list of pointers 24 bytes long, so
// `BaseParserRuleContext::base` stays at the 8-byte aligned offset 32.
#[cfg(target_pointer_width = "32")]
pub(crate) const INLINE_CAPACITY: usize = 4;
#[cfg(not(target_pointer_width = "32"))]
pub(crate) const INLINE_CAPACITY: usize = 3;
pub(crate) const INITIAL_SPILL_CAPACITY: usize = 8;

/// The storage of an [`ArenaList`]. `ArenaList::cap` selects the active
/// member.
#[repr(C)]
pub(crate) union ListStorage<T: Copy> {
    inline: [MaybeUninit<T>; INLINE_CAPACITY],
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
    pub(crate) storage: ListStorage<T>,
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
            storage: ListStorage {
                inline: [MaybeUninit::uninit(); INLINE_CAPACITY],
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
            if len < INLINE_CAPACITY {
                // SAFETY: `cap == 0` selects the inline array, and `len` is
                // less than `INLINE_CAPACITY`.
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
        debug_assert_eq!(self.len as usize, INLINE_CAPACITY);
        let dst = arena.alloc_list_store::<T>(INITIAL_SPILL_CAPACITY);
        // SAFETY: `cap == 0` selects the inline array with `INLINE_CAPACITY`
        // initialized elements, and `dst` holds `INITIAL_SPILL_CAPACITY`
        // elements.
        unsafe {
            ptr::copy_nonoverlapping(
                self.storage.inline.as_ptr().cast::<T>(),
                dst.as_ptr(),
                INLINE_CAPACITY,
            );
            dst.as_ptr().add(INLINE_CAPACITY).write(value);
        }
        self.storage.spilled = dst;
        self.cap = INITIAL_SPILL_CAPACITY as u32;
        self.len = (INLINE_CAPACITY + 1) as u32;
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

#[cfg(test)]
mod tests {
    use std::mem::{align_of, size_of};

    use super::*;

    #[test]
    fn a_list_of_pointers_has_the_children_layout() {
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
    fn inline_spill_grow_pop_and_truncate() {
        Arena::with(|arena| {
            let mut list = ArenaList::<usize>::new();

            assert!(list.is_empty());
            assert_eq!(list.len(), 0);
            assert_eq!(list.cap, 0);
            assert!(list.as_slice().is_empty());
            assert_eq!(list.pop(), None);
            list.truncate(5);
            assert_eq!(list.len(), 0);

            for value in 0..INLINE_CAPACITY {
                list.push(value, arena);
                assert_eq!(list.cap, 0);
                assert_eq!(list.len(), value + 1);
                assert_eq!(list[value], value);
            }
            assert_eq!(list.get(INLINE_CAPACITY), None);

            list.truncate(10);
            assert_eq!(list.len(), INLINE_CAPACITY);
            assert_eq!(list.pop(), Some(INLINE_CAPACITY - 1));
            list.truncate(1);
            assert_eq!(*list, [0]);
            assert_eq!(list.cap, 0);

            for value in 1..INLINE_CAPACITY {
                list.push(value, arena);
            }
            assert_eq!(list.cap, 0);

            list.push(INLINE_CAPACITY, arena);
            assert_eq!(list.cap as usize, INITIAL_SPILL_CAPACITY);
            assert_eq!(list.len(), INLINE_CAPACITY + 1);

            for value in (INLINE_CAPACITY + 1)..INITIAL_SPILL_CAPACITY {
                list.push(value, arena);
                assert_eq!(list.cap as usize, INITIAL_SPILL_CAPACITY);
            }
            list.push(INITIAL_SPILL_CAPACITY, arena);
            assert_eq!(list.cap as usize, 2 * INITIAL_SPILL_CAPACITY);
            for value in (INITIAL_SPILL_CAPACITY + 1)..35 {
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
        });
    }

    #[test]
    fn zero_sized_and_over_aligned_values_spill_and_grow() {
        #[derive(Clone, Copy, Debug, PartialEq)]
        #[repr(align(32))]
        struct Aligned(usize);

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
        });
    }
}
