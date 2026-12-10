// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Bo Lin
//! The thread stack check of generated rule functions (`check_thread_stack!`).
//!
//! The check adds a segment to the thread stack when less than
//! `THREAD_STACK_RED_ZONE_BYTES` remain. Where `stacker` cannot measure the
//! thread stack, the check limits the nesting depth of the checked rule calls.

use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread::LocalKey;

use crate::errors::ANTLRError;

const THREAD_STACK_RED_ZONE_BYTES: usize = 64 * 1024;
const THREAD_STACK_GROWTH_BYTES: usize = 1024 * 1024;
/// The default maximum number of segments of [`THREAD_STACK_GROWTH_BYTES`] that
/// `check_thread_stack!` adds to the thread stack. A parse that needs more
/// segments fails with [`NestingLimitExceededError`](crate::errors::NestingLimitExceededError).
const THREAD_STACK_MAX_SEGMENTS: usize = 16;
const DEFAULT_THREAD_STACK_MAX_GROWTH_BYTES: usize =
    THREAD_STACK_MAX_SEGMENTS * THREAD_STACK_GROWTH_BYTES;
/// The default maximum nesting depth of checked rule calls on a thread stack
/// that `stacker` cannot measure and cannot grow. A deeper parse fails with
/// [`NestingLimitExceededError`](crate::errors::NestingLimitExceededError). We
/// do not officially support these platforms, so this limit is a best-effort
/// guard against stack overflows.
const THREAD_STACK_MAX_UNMEASURED_DEPTH: usize = 1000;

static MAX_GROWTH_BYTES: AtomicUsize = AtomicUsize::new(DEFAULT_THREAD_STACK_MAX_GROWTH_BYTES);
static MAX_UNMEASURED_DEPTH: AtomicUsize = AtomicUsize::new(THREAD_STACK_MAX_UNMEASURED_DEPTH);

/// Sets the nesting limits of the `deep-recursion` thread stack check for all
/// threads.
///
/// `max_growth_bytes` is the maximum total size in bytes of the segments that
/// `check_thread_stack!` adds to a thread stack (default: 16 MiB). The runtime
/// adds 1 MiB segments, and does not add a segment that takes the total past
/// `max_growth_bytes`. A value of 0 prevents stack growth.
///
/// `max_unmeasured_depth` is the maximum nesting depth of checked calls on
/// targets where `stacker` cannot measure or grow the thread stack (default:
/// 1000).
///
/// The new limits apply to all subsequent thread-stack checks on all threads,
/// even in parses that are already in progress. A parse that needs more than
/// either limit fails with
/// [`NestingLimitExceededError`](crate::errors::NestingLimitExceededError).
pub fn set_nesting_limits(max_growth_bytes: usize, max_unmeasured_depth: usize) {
    MAX_GROWTH_BYTES.store(max_growth_bytes, Ordering::SeqCst);
    MAX_UNMEASURED_DEPTH.store(max_unmeasured_depth, Ordering::SeqCst);
}

/// Returns the current `(max_growth_bytes, max_unmeasured_depth)` nesting
/// limits of the `deep-recursion` thread stack check.
pub fn get_nesting_limits() -> (usize, usize) {
    (
        MAX_GROWTH_BYTES.load(Ordering::SeqCst),
        MAX_UNMEASURED_DEPTH.load(Ordering::SeqCst),
    )
}

#[inline]
fn has_room() -> bool {
    stacker::remaining_stack().is_some_and(|rem| rem >= THREAD_STACK_RED_ZONE_BYTES)
}

#[doc(hidden)]
#[inline]
pub fn thread_stack_is_low() -> bool {
    !has_room() && !should_skip_check()
}

#[cold]
#[inline(never)]
fn should_skip_check() -> bool {
    SKIP_NEXT_CHECK.replace(false)
}

// Type-erase the closure before passing to `stacker::grow` -- prevents
// over-monomorphization of `stacker::grow`
#[doc(hidden)]
#[cold]
#[inline(never)]
pub fn grow_thread_stack(f: &mut dyn FnMut()) -> Result<(), ANTLRError> {
    let max_segments = MAX_GROWTH_BYTES.load(Ordering::SeqCst) / THREAD_STACK_GROWTH_BYTES;
    if stacker::remaining_stack().is_some() && SEGMENTS.get() >= max_segments {
        return Err(ANTLRError::nesting_limit_exceeded());
    }
    let mut result = Ok(());
    stacker::grow(THREAD_STACK_GROWTH_BYTES, || {
        result = call_on_new_segment(f, stacker::remaining_stack(), max_segments);
    });
    result
}

fn call_on_new_segment(
    f: &mut dyn FnMut(),
    remaining: Option<usize>,
    max_segments: usize,
) -> Result<(), ANTLRError> {
    // On some targets, `stacker::grow` can run `f` without a new segment, or
    // the limit of the thread stack stays unknown. If the limit is known, the
    // thread stack is still low, so the rule call fails. If the limit is
    // unknown, `f` runs with `SKIP_NEXT_CHECK` set to prevent calling `f`
    // infinitely, and `MAX_UNMEASURED_DEPTH` limits the depth of these calls.
    match remaining {
        Some(rem) if rem >= THREAD_STACK_RED_ZONE_BYTES => {
            if SEGMENTS.get() >= max_segments {
                return Err(ANTLRError::nesting_limit_exceeded());
            }
            let _segment = NestingLevel::enter(&SEGMENTS);
            f();
        }
        None => {
            if UNMEASURED_DEPTH.get() >= MAX_UNMEASURED_DEPTH.load(Ordering::SeqCst) {
                return Err(ANTLRError::nesting_limit_exceeded());
            }
            let _level = NestingLevel::enter(&UNMEASURED_DEPTH);
            let _skip_check = NextCheck::skip();
            f();
        }
        Some(_) => return Err(ANTLRError::nesting_limit_exceeded()),
    }
    Ok(())
}

struct NestingLevel(&'static LocalKey<Cell<usize>>);

impl NestingLevel {
    fn enter(depth: &'static LocalKey<Cell<usize>>) -> Self {
        depth.set(depth.get() + 1);
        Self(depth)
    }
}

impl Drop for NestingLevel {
    fn drop(&mut self) {
        self.0.set(self.0.get() - 1);
    }
}

struct NextCheck;

impl NextCheck {
    fn skip() -> Self {
        SKIP_NEXT_CHECK.set(true);
        Self
    }
}

impl Drop for NextCheck {
    fn drop(&mut self) {
        SKIP_NEXT_CHECK.set(false)
    }
}

thread_local! {
    // The number of segments that `grow_thread_stack` added to the thread
    // stack.
    static SEGMENTS: Cell<usize> = const { Cell::new(0) };
    // The nesting depth of checked rule calls on a thread stack that `stacker`
    // cannot measure and cannot grow.
    static UNMEASURED_DEPTH: Cell<usize> = const { Cell::new(0) };
    // True from the start of such a rule call to its thread stack check. The
    // check then lets the rule body run without a new segment.
    static SKIP_NEXT_CHECK: Cell<bool> = const { Cell::new(false) };
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::error::Error as _;

    use serial_test::serial;

    use super::{
        call_on_new_segment, get_nesting_limits, has_room, set_nesting_limits, thread_stack_is_low,
        DEFAULT_THREAD_STACK_MAX_GROWTH_BYTES, SEGMENTS, THREAD_STACK_GROWTH_BYTES,
        THREAD_STACK_MAX_SEGMENTS, THREAD_STACK_MAX_UNMEASURED_DEPTH, THREAD_STACK_RED_ZONE_BYTES,
        UNMEASURED_DEPTH,
    };
    use crate::errors::{ANTLRError, NestingLimitExceededError};

    const DEPTH: usize = 500;

    struct DropCounter<'a>(&'a Cell<usize>);

    impl Drop for DropCounter<'_> {
        fn drop(&mut self) {
            self.0.set(self.0.get() + 1);
        }
    }

    enum Leaf {
        Value,
        Error,
        Panic,
    }

    // Each level uses more than 4 KiB of the thread stack, so `DEPTH` levels
    // overflow the 256 KiB thread stack of `on_small_thread_stack` unless
    // `check_thread_stack!` grows it.
    fn recurse(depth: usize, token: DropCounter<'_>, leaf: &Leaf) -> Result<usize, ANTLRError> {
        crate::check_thread_stack!(recurse(depth, token, leaf));
        let pad = std::hint::black_box([depth as u8; 4096]);
        std::hint::black_box((pad[0], &token));
        if depth > 0 {
            return Ok(recurse(depth - 1, token, leaf)? + 1);
        }
        match leaf {
            Leaf::Value => Ok(0),
            Leaf::Error => Err(ANTLRError::custom_error(String::from("leaf"))),
            Leaf::Panic => panic!("leaf"),
        }
    }

    fn on_small_thread_stack<R: Send>(f: impl FnOnce() -> R + Send) -> std::thread::Result<R> {
        std::thread::scope(|scope| {
            std::thread::Builder::new()
                .stack_size(256 * 1024)
                .spawn_scoped(scope, f)
                .unwrap()
                .join()
        })
    }

    struct ResetNestingLimits((usize, usize));

    impl ResetNestingLimits {
        fn save() -> Self {
            Self(get_nesting_limits())
        }
    }

    impl Drop for ResetNestingLimits {
        fn drop(&mut self) {
            set_nesting_limits(self.0 .0, self.0 .1);
        }
    }

    #[test]
    #[serial(nesting_limits)]
    fn check_thread_stack_adds_segments() {
        let result = on_small_thread_stack(|| {
            let drops = Cell::new(0);
            let depth = recurse(DEPTH, DropCounter(&drops), &Leaf::Value).unwrap();
            (depth, drops.get(), SEGMENTS.get())
        });
        assert_eq!(result.unwrap(), (DEPTH, 1, 0));
    }

    #[test]
    #[serial(nesting_limits)]
    fn check_thread_stack_returns_errors() {
        let result = on_small_thread_stack(|| {
            let drops = Cell::new(0);
            let result = recurse(DEPTH, DropCounter(&drops), &Leaf::Error);
            (result.is_err(), drops.get())
        });
        assert_eq!(result.unwrap(), (true, 1));
    }

    #[cfg(panic = "unwind")]
    #[test]
    #[serial(nesting_limits)]
    fn check_thread_stack_propagates_panics() {
        use std::panic::{self, AssertUnwindSafe};

        let result = on_small_thread_stack(|| {
            let drops = Cell::new(0);
            let result = panic::catch_unwind(AssertUnwindSafe(|| {
                recurse(DEPTH, DropCounter(&drops), &Leaf::Panic)
            }));
            (result.is_err(), drops.get())
        });
        assert_eq!(result.unwrap(), (true, 1));
    }

    fn is_nesting_limit_exceeded<T>(result: &Result<T, ANTLRError>) -> bool {
        result
            .as_ref()
            .err()
            .and_then(|err| err.source())
            .is_some_and(|err| err.is::<NestingLimitExceededError>())
    }

    // The levels use more than 4 KiB each, so they need more room than
    // `THREAD_STACK_MAX_SEGMENTS` segments and the thread stack give.
    #[test]
    #[serial(nesting_limits)]
    fn check_thread_stack_fails_past_the_nesting_limit() {
        const PAST_LIMIT: usize =
            (THREAD_STACK_MAX_SEGMENTS + 1) * THREAD_STACK_GROWTH_BYTES / 4096;

        let result = on_small_thread_stack(|| {
            let drops = Cell::new(0);
            let result = recurse(PAST_LIMIT, DropCounter(&drops), &Leaf::Value);
            let retry = recurse(DEPTH, DropCounter(&drops), &Leaf::Value);
            (is_nesting_limit_exceeded(&result), drops.get(), retry.ok())
        });
        assert_eq!(result.unwrap(), (true, 2, Some(DEPTH)));
    }

    // `call_on_new_segment` with a low `remaining` stands for a `stacker::grow`
    // that did not switch to a new segment.
    #[test]
    #[serial(nesting_limits)]
    fn rule_call_fails_when_the_thread_stack_cannot_grow() {
        let mut calls = 0;
        let result = call_on_new_segment(&mut || calls += 1, Some(0), THREAD_STACK_MAX_SEGMENTS);
        assert!(is_nesting_limit_exceeded(&result));
        assert_eq!(calls, 0);
    }

    // Uses 4 KiB frames until less than the red zone of the thread stack
    // remains. The use of `pad` after the calls keeps them from being tail
    // calls, which release builds make on the frame of the caller.
    fn on_low_thread_stack(f: &mut dyn FnMut()) {
        let pad = std::hint::black_box([0_u8; 4096]);
        if has_room() {
            on_low_thread_stack(f);
        } else {
            f();
        }
        std::hint::black_box(&pad);
    }

    // `call_on_new_segment` with no `remaining` stands for a target where
    // `stacker` cannot measure or grow the thread stack.
    #[test]
    #[serial(nesting_limits)]
    fn unmeasured_thread_stack_skips_one_check() {
        let result = on_small_thread_stack(|| {
            let mut states = Vec::new();
            on_low_thread_stack(&mut || {
                let result = call_on_new_segment(
                    &mut || {
                        states.push(thread_stack_is_low());
                        states.push(thread_stack_is_low());
                    },
                    None,
                    THREAD_STACK_MAX_SEGMENTS,
                );
                assert!(result.is_ok());
            });
            states
        });
        assert_eq!(result.unwrap(), [false, true]);
    }

    // Nests `depth + 1` calls of `call_on_new_segment` on an unmeasured thread
    // stack.
    fn nest_unmeasured(depth: usize) -> Result<usize, ANTLRError> {
        let mut result = Ok(0);
        call_on_new_segment(
            &mut || {
                if depth > 0 {
                    result = nest_unmeasured(depth - 1).map(|inner| inner + 1);
                }
            },
            None,
            0,
        )?;
        result
    }

    #[test]
    #[serial(nesting_limits)]
    fn unmeasured_depth_is_limited() {
        let max = THREAD_STACK_MAX_UNMEASURED_DEPTH;
        assert_eq!(nest_unmeasured(max - 1).ok(), Some(max - 1));
        assert!(is_nesting_limit_exceeded(&nest_unmeasured(max)));
        assert_eq!(UNMEASURED_DEPTH.get(), 0);
    }

    #[test]
    #[serial(nesting_limits)]
    fn default_nesting_limits_match_constants() {
        assert_eq!(
            get_nesting_limits(),
            (
                DEFAULT_THREAD_STACK_MAX_GROWTH_BYTES,
                THREAD_STACK_MAX_UNMEASURED_DEPTH,
            )
        );
        assert_eq!(THREAD_STACK_MAX_SEGMENTS, 16);
    }

    #[test]
    #[serial(nesting_limits)]
    fn set_nesting_limits_changes_segment_limit_across_threads() {
        let _guard = ResetNestingLimits::save();

        set_nesting_limits(0, THREAD_STACK_MAX_UNMEASURED_DEPTH);
        assert_eq!(get_nesting_limits(), (0, THREAD_STACK_MAX_UNMEASURED_DEPTH));
        const ONE_SEGMENT_DEPTH: usize = 60;
        let (shallow, one_seg_blocked, deep) = on_small_thread_stack(|| {
            let drops = Cell::new(0);
            let shallow = recurse(1, DropCounter(&drops), &Leaf::Value);
            let one_seg = recurse(ONE_SEGMENT_DEPTH, DropCounter(&drops), &Leaf::Value);
            let deep = recurse(DEPTH, DropCounter(&drops), &Leaf::Value);
            (
                shallow.ok(),
                is_nesting_limit_exceeded(&one_seg),
                is_nesting_limit_exceeded(&deep),
            )
        })
        .unwrap();
        assert_eq!((shallow, one_seg_blocked, deep), (Some(1), true, true));

        set_nesting_limits(
            THREAD_STACK_GROWTH_BYTES - 1,
            THREAD_STACK_MAX_UNMEASURED_DEPTH,
        );
        let sub_segment = on_small_thread_stack(|| {
            let drops = Cell::new(0);
            is_nesting_limit_exceeded(&recurse(DEPTH, DropCounter(&drops), &Leaf::Value))
        })
        .unwrap();
        assert!(sub_segment);

        set_nesting_limits(THREAD_STACK_GROWTH_BYTES, THREAD_STACK_MAX_UNMEASURED_DEPTH);
        let (one_segment, two_segments) = on_small_thread_stack(|| {
            let drops = Cell::new(0);
            let one = recurse(ONE_SEGMENT_DEPTH, DropCounter(&drops), &Leaf::Value);
            let two = recurse(DEPTH, DropCounter(&drops), &Leaf::Value);
            (one.ok(), is_nesting_limit_exceeded(&two))
        })
        .unwrap();
        assert_eq!((one_segment, two_segments), (Some(ONE_SEGMENT_DEPTH), true));

        set_nesting_limits(
            DEFAULT_THREAD_STACK_MAX_GROWTH_BYTES,
            THREAD_STACK_MAX_UNMEASURED_DEPTH,
        );
        let grown = on_small_thread_stack(|| {
            let drops = Cell::new(0);
            recurse(DEPTH, DropCounter(&drops), &Leaf::Value).ok()
        })
        .unwrap();
        assert_eq!(grown, Some(DEPTH));

        let mut calls = 0;
        let zero_segments =
            call_on_new_segment(&mut || calls += 1, Some(THREAD_STACK_RED_ZONE_BYTES), 0);
        assert!(is_nesting_limit_exceeded(&zero_segments));
        assert_eq!(calls, 0);
    }

    #[test]
    #[serial(nesting_limits)]
    fn set_nesting_limits_changes_unmeasured_depth_limit() {
        let _guard = ResetNestingLimits::save();

        set_nesting_limits(0, 5);
        assert_eq!(get_nesting_limits(), (0, 5));
        assert_eq!(nest_unmeasured(4).ok(), Some(4));
        assert!(is_nesting_limit_exceeded(&nest_unmeasured(5)));
        assert_eq!(UNMEASURED_DEPTH.get(), 0);

        set_nesting_limits(DEFAULT_THREAD_STACK_MAX_GROWTH_BYTES, 0);
        assert!(is_nesting_limit_exceeded(&nest_unmeasured(0)));
        assert_eq!(UNMEASURED_DEPTH.get(), 0);
    }
}
