use std::cell::{Cell, OnceCell};
use std::mem::ManuallyDrop;
use std::ops::Deref;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

pub(crate) const NUM_SHARDS: usize = 16;
pub(crate) const SHARD_CAPACITY: usize = 4;
pub(crate) const MAX_SPARE_BUMP_BYTES: usize = 128 * 1024;

const _: () = assert!(NUM_SHARDS.is_power_of_two());

#[repr(align(128))]
struct CachePadded<T>(T);

struct Shard {
    slots: [Option<bumpalo::Bump>; SHARD_CAPACITY],
    len: usize,
}

impl Shard {
    const fn new() -> Self {
        Self {
            slots: [const { None }; SHARD_CAPACITY],
            len: 0,
        }
    }

    #[inline]
    fn pop(&mut self) -> Option<bumpalo::Bump> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        self.slots[self.len].take()
    }

    #[inline]
    fn push(&mut self, bump: bumpalo::Bump) -> Option<bumpalo::Bump> {
        if self.len == SHARD_CAPACITY {
            return Some(bump);
        }
        self.slots[self.len] = Some(bump);
        self.len += 1;
        None
    }
}

pub(crate) struct BumpPool {
    shards: [CachePadded<Mutex<Shard>>; NUM_SHARDS],
}

impl BumpPool {
    pub(crate) const fn new() -> Self {
        Self {
            shards: [const { CachePadded(Mutex::new(Shard::new())) }; NUM_SHARDS],
        }
    }

    #[inline]
    fn get_spare_from(&self, shard_idx: usize) -> Option<bumpalo::Bump> {
        let mut guard = self.shards[shard_idx].0.try_lock().ok()?;
        guard.pop()
    }

    #[inline]
    fn return_spare_to(&self, shard_idx: usize, mut bump: bumpalo::Bump) {
        if bump.allocated_bytes() == 0 {
            return;
        }
        bump.reset();
        if bump.allocated_bytes() > MAX_SPARE_BUMP_BYTES {
            return;
        }
        let overflow = match self.shards[shard_idx].0.try_lock() {
            Ok(mut guard) => guard.push(bump),
            Err(_) => Some(bump),
        };
        drop(overflow);
    }

    #[inline]
    pub(crate) fn get_spare(&self) -> Option<bumpalo::Bump> {
        self.get_spare_from(home_shard())
    }

    #[inline]
    pub(crate) fn return_spare(&self, bump: bumpalo::Bump) {
        self.return_spare_to(home_shard(), bump);
    }

    #[cfg(test)]
    pub(crate) fn cached_count(&self) -> usize {
        self.shards
            .iter()
            .map(|shard| shard.0.lock().unwrap().len)
            .sum()
    }

    #[cfg(test)]
    pub(crate) fn cached_bytes(&self) -> usize {
        self.shards
            .iter()
            .map(|shard| {
                let guard = shard.0.lock().unwrap();
                guard.slots[..guard.len]
                    .iter()
                    .flatten()
                    .map(bumpalo::Bump::allocated_bytes)
                    .sum::<usize>()
            })
            .sum()
    }
}

static GLOBAL_POOL: BumpPool = BumpPool::new();
static NEXT_SHARD: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    static HOME_SHARD: usize = NEXT_SHARD.fetch_add(1, Ordering::Relaxed) & (NUM_SHARDS - 1);
}

#[inline]
fn home_shard() -> usize {
    HOME_SHARD.try_with(|&idx| idx).unwrap_or(0)
}

#[cfg(not(test))]
#[inline]
fn active_pool<R>(f: impl FnOnce(&BumpPool) -> R) -> R {
    f(&GLOBAL_POOL)
}

#[cfg(test)]
thread_local! {
    static TEST_POOL_OVERRIDE: Cell<Option<*const BumpPool>> = const { Cell::new(None) };
}

#[cfg(test)]
fn active_pool<R>(f: impl FnOnce(&BumpPool) -> R) -> R {
    let override_ptr = TEST_POOL_OVERRIDE.try_with(Cell::get).ok().flatten();
    match override_ptr {
        Some(ptr) => {
            // SAFETY: `with_isolated_pool` keeps the pointed `BumpPool` alive for the
            // duration of the closure and restores the previous slot value on exit.
            f(unsafe { &*ptr })
        }
        None => f(&GLOBAL_POOL),
    }
}

#[cfg(test)]
pub(crate) fn with_isolated_pool<R>(f: impl FnOnce(&BumpPool) -> R) -> R {
    struct Reset(Option<*const BumpPool>);

    impl Drop for Reset {
        fn drop(&mut self) {
            let _ = TEST_POOL_OVERRIDE.try_with(|slot| slot.set(self.0));
        }
    }

    let pool = BumpPool::new();
    let prev = TEST_POOL_OVERRIDE.with(|slot| slot.replace(Some(&pool as *const BumpPool)));
    let _reset = Reset(prev);
    f(&pool)
}

#[inline]
pub(crate) fn get_spare() -> Option<bumpalo::Bump> {
    active_pool(BumpPool::get_spare)
}

#[inline]
pub(crate) fn get_spare_or_with_capacity(default_capacity: usize) -> bumpalo::Bump {
    get_spare().unwrap_or_else(|| bumpalo::Bump::with_capacity(default_capacity))
}

#[inline]
pub(crate) fn return_spare(bump: bumpalo::Bump) {
    active_pool(|pool| pool.return_spare(bump));
}

#[inline]
pub(crate) fn bump_used_bytes(bump: &bumpalo::Bump) -> usize {
    bump.allocated_bytes() - bump.chunk_capacity()
}

pub(crate) struct ScratchSlot(Cell<Option<bumpalo::Bump>>);

impl ScratchSlot {
    #[inline]
    pub(crate) const fn new() -> Self {
        Self(Cell::new(None))
    }

    #[inline]
    pub(crate) fn acquire(&self) -> ScratchGuard<'_> {
        let bump = self
            .0
            .take()
            .unwrap_or_else(|| get_spare().unwrap_or_default());
        ScratchGuard {
            slot: self,
            bump: ManuallyDrop::new(bump),
        }
    }
}

impl Drop for ScratchSlot {
    #[inline]
    fn drop(&mut self) {
        if let Some(bump) = self.0.get_mut().take() {
            return_spare(bump);
        }
    }
}

pub(crate) struct ScratchGuard<'a> {
    slot: &'a ScratchSlot,
    bump: ManuallyDrop<bumpalo::Bump>,
}

impl Deref for ScratchGuard<'_> {
    type Target = bumpalo::Bump;

    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.bump
    }
}

impl Drop for ScratchGuard<'_> {
    #[inline]
    fn drop(&mut self) {
        // SAFETY: `Drop` takes `self.bump` once and does not access it afterward.
        let mut bump = unsafe { ManuallyDrop::take(&mut self.bump) };
        if bump_used_bytes(&bump) > 0 {
            bump.reset();
        }
        if let Some(prev) = self.slot.0.replace(Some(bump)) {
            return_spare(prev);
        }
    }
}

/// A scratch guard that takes the bump from its slot at the first call to
/// [`LazyScratch::get`]. If no code calls `get`, the slot and the pool stay
/// unchanged.
pub(crate) struct LazyScratch<'a> {
    slot: &'a ScratchSlot,
    guard: ManuallyDrop<OnceCell<ScratchGuard<'a>>>,
}

impl<'a> LazyScratch<'a> {
    #[inline]
    pub(crate) const fn new(slot: &'a ScratchSlot) -> Self {
        Self {
            slot,
            guard: ManuallyDrop::new(OnceCell::new()),
        }
    }

    #[inline]
    pub(crate) fn get(&self) -> &bumpalo::Bump {
        self.guard.get_or_init(|| self.slot.acquire())
    }
}

// The release is out of line, so the drop of an unused scratch is one inline
// test. The default drop glue of `OnceCell<ScratchGuard>` is an out-of-line call.
impl Drop for LazyScratch<'_> {
    #[inline]
    fn drop(&mut self) {
        if let Some(guard) = self.guard.take() {
            release_scratch(guard);
        }
    }
}

#[cold]
#[inline(never)]
fn release_scratch(guard: ScratchGuard<'_>) {
    drop(guard);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_bump_is_not_stored() {
        let pool = BumpPool::new();
        pool.return_spare_to(0, bumpalo::Bump::new());
        assert_eq!(pool.cached_count(), 0);
        assert!(pool.get_spare_from(0).is_none());
    }

    #[test]
    fn bump_within_cap_is_reset_and_reused() {
        let pool = BumpPool::new();
        let bump = bumpalo::Bump::with_capacity(4096);
        let first_ptr = bump.alloc(42u64) as *const u64;
        assert!(bump_used_bytes(&bump) > 0);

        pool.return_spare_to(0, bump);
        assert_eq!(pool.cached_count(), 1);

        let reused = pool.get_spare_from(0).expect("spare bump must be cached");
        assert_eq!(bump_used_bytes(&reused), 0);
        let second_ptr = reused.alloc(99u64) as *const u64;
        assert_eq!(first_ptr, second_ptr);
        assert_eq!(pool.cached_count(), 0);
    }

    #[test]
    fn oversized_bump_is_dropped() {
        let pool = BumpPool::new();
        let bump = bumpalo::Bump::new();
        let _ = bump.alloc_slice_fill_copy(MAX_SPARE_BUMP_BYTES + 1, 0u8);
        assert!(bump.allocated_bytes() > MAX_SPARE_BUMP_BYTES);

        pool.return_spare_to(0, bump);
        assert_eq!(pool.cached_count(), 0);
        assert_eq!(pool.cached_bytes(), 0);
    }

    #[test]
    fn shard_capacity_drops_overflow_and_preserves_existing_spares() {
        let pool = BumpPool::new();
        let mut expected_ptrs = Vec::new();

        for i in 0..SHARD_CAPACITY {
            let bump = bumpalo::Bump::with_capacity(1024);
            expected_ptrs.push(bump.alloc(i as u64) as *const u64);
            pool.return_spare_to(0, bump);
        }
        assert_eq!(pool.cached_count(), SHARD_CAPACITY);

        let overflow = bumpalo::Bump::with_capacity(1024);
        let overflow_ptr = overflow.alloc(999u64) as *const u64;
        pool.return_spare_to(0, overflow);
        assert_eq!(pool.cached_count(), SHARD_CAPACITY);

        let mut popped_ptrs = Vec::new();
        while let Some(bump) = pool.get_spare_from(0) {
            popped_ptrs.push(bump.alloc(0u64) as *const u64);
        }
        expected_ptrs.reverse();
        assert_eq!(popped_ptrs, expected_ptrs);
        assert!(!popped_ptrs.contains(&overflow_ptr));
    }

    #[test]
    fn contended_shard_is_non_blocking() {
        let pool = BumpPool::new();
        let existing = bumpalo::Bump::with_capacity(1024);
        pool.return_spare_to(0, existing);
        assert_eq!(pool.cached_count(), 1);

        let guard = pool.shards[0].0.lock().unwrap();
        assert!(pool.get_spare_from(0).is_none());

        let extra = bumpalo::Bump::with_capacity(1024);
        pool.return_spare_to(0, extra);
        drop(guard);

        assert_eq!(pool.cached_count(), 1);
        assert!(pool.get_spare_from(0).is_some());
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn multi_threaded_returns_respect_global_ceiling() {
        use std::sync::{Arc, Barrier};
        use std::thread;

        let pool = Arc::new(BumpPool::new());
        let thread_count = 64;
        let barrier = Arc::new(Barrier::new(thread_count));

        let mut handles = Vec::with_capacity(thread_count);
        for _ in 0..thread_count {
            let pool = Arc::clone(&pool);
            let barrier = Arc::clone(&barrier);
            handles.push(thread::spawn(move || {
                barrier.wait();
                for _ in 0..8 {
                    let bump = bumpalo::Bump::with_capacity(64 * 1024);
                    let _ = bump.alloc(1u64);
                    pool.return_spare(bump);
                }
            }));
        }

        for handle in handles {
            handle.join().unwrap();
        }

        assert!(pool.cached_count() <= NUM_SHARDS * SHARD_CAPACITY);
        assert!(pool.cached_bytes() <= NUM_SHARDS * SHARD_CAPACITY * MAX_SPARE_BUMP_BYTES);
    }

    #[test]
    fn scratch_slot_reuses_and_returns_bump_to_pool() {
        with_isolated_pool(|pool| {
            let slot = ScratchSlot::new();

            let first_ptr = {
                let scratch = slot.acquire();
                scratch.alloc(1u64) as *const u64
            };
            assert_eq!(pool.cached_count(), 0);

            {
                let scratch = slot.acquire();
                assert_eq!(bump_used_bytes(&scratch), 0);
                let second_ptr = scratch.alloc(2u64) as *const u64;
                assert_eq!(first_ptr, second_ptr);
            }

            {
                let scratch = slot.acquire();
                assert_eq!(bump_used_bytes(&scratch), 0);
            }

            drop(slot);
            assert_eq!(pool.cached_count(), 1);

            let reused = get_spare().expect("dropped ScratchSlot must return its bump");
            assert_eq!(reused.alloc(3u64) as *const u64, first_ptr);
        });
    }

    #[test]
    fn scratch_slot_skips_pool_when_unused_and_keeps_oversized() {
        with_isolated_pool(|pool| {
            let unused = ScratchSlot::new();
            {
                let scratch = unused.acquire();
                assert_eq!(scratch.allocated_bytes(), 0);
            }
            drop(unused);
            assert_eq!(pool.cached_count(), 0);

            let slot = ScratchSlot::new();
            {
                let scratch = slot.acquire();
                let _ = scratch.alloc_slice_fill_copy(MAX_SPARE_BUMP_BYTES + 1, 0u8);
                assert!(scratch.allocated_bytes() > MAX_SPARE_BUMP_BYTES);
            }
            {
                let scratch = slot.acquire();
                assert!(scratch.allocated_bytes() > 0);
            }
            drop(slot);
            assert_eq!(pool.cached_count(), 0);
        });
    }

    #[test]
    fn scratch_slot_reentrancy_handles_nested_acquire_safely() {
        with_isolated_pool(|pool| {
            let slot = ScratchSlot::new();
            {
                let outer = slot.acquire();
                let outer_val = outer.alloc(11u64);
                {
                    let inner = slot.acquire();
                    let inner_val = inner.alloc(22u64);
                    assert_ne!(outer_val as *const u64, inner_val as *const u64);
                    assert_eq!(*inner_val, 22);
                }
                assert_eq!(*outer_val, 11);
            }
            assert_eq!(pool.cached_count(), 1);
            drop(slot);
            assert_eq!(pool.cached_count(), 2);
        });
    }

    #[test]
    fn lazy_scratch_leaves_slot_and_pool_unchanged_when_unused() {
        with_isolated_pool(|pool| {
            let spare = bumpalo::Bump::new();
            let _ = spare.alloc(1u64);
            return_spare(spare);
            assert_eq!(pool.cached_count(), 1);

            let empty = ScratchSlot::new();
            drop(LazyScratch::new(&empty));
            assert_eq!(pool.cached_count(), 1);
            assert!(empty.0.take().is_none());

            let filled = ScratchSlot::new();
            let first_ptr = {
                let scratch = filled.acquire();
                scratch.alloc(2u64) as *const u64
            };
            assert_eq!(pool.cached_count(), 0);
            drop(LazyScratch::new(&filled));
            assert_eq!(pool.cached_count(), 0);
            let scratch = filled.acquire();
            assert_eq!(scratch.alloc(3u64) as *const u64, first_ptr);
        });
    }

    #[test]
    fn lazy_scratch_acquires_once_and_returns_bump_to_slot() {
        with_isolated_pool(|pool| {
            let slot = ScratchSlot::new();
            let first_ptr = {
                let scratch = LazyScratch::new(&slot);
                assert!(std::ptr::eq(scratch.get(), scratch.get()));
                scratch.get().alloc(1u64) as *const u64
            };
            assert_eq!(pool.cached_count(), 0);

            let scratch = slot.acquire();
            assert_eq!(bump_used_bytes(&scratch), 0);
            assert_eq!(scratch.alloc(2u64) as *const u64, first_ptr);
        });
    }

    #[test]
    fn lazy_scratch_reentrancy_handles_nested_get_safely() {
        with_isolated_pool(|pool| {
            let slot = ScratchSlot::new();
            {
                let outer = LazyScratch::new(&slot);
                let outer_val = outer.get().alloc(11u64);
                {
                    let inner = LazyScratch::new(&slot);
                    let inner_val = inner.get().alloc(22u64);
                    assert_ne!(outer_val as *const u64, inner_val as *const u64);
                    assert_eq!(*inner_val, 22);
                }
                assert_eq!(*outer_val, 11);
            }
            assert_eq!(pool.cached_count(), 1);
            drop(slot);
            assert_eq!(pool.cached_count(), 2);
        });
    }

    #[test]
    fn global_pool_round_trip() {
        let bump = get_spare_or_with_capacity(2048);
        assert!(bump.allocated_bytes() >= 2048);
        let _ = bump.alloc(7u64);
        return_spare(bump);
    }
}
