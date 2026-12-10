// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Bo Lin
//! The thread stack check of generated rule functions (`check_thread_stack!`).
//!
//! The check adds a segment to the thread stack when less than
//! `THREAD_STACK_RED_ZONE_BYTES` remain. Where `stacker` cannot measure the
//! thread stack, the check limits the nesting depth of the checked rule calls.

use std::cell::Cell;
use std::thread::LocalKey;

use crate::errors::ANTLRError;

const THREAD_STACK_RED_ZONE_BYTES: usize = 64 * 1024;
const THREAD_STACK_GROWTH_BYTES: usize = 1024 * 1024;
/// The maximum number of segments of [`THREAD_STACK_GROWTH_BYTES`] that
/// `check_thread_stack!` adds to the thread stack. A parse that needs more
/// segments fails with [`NestingLimitExceededError`](crate::errors::NestingLimitExceededError).
const THREAD_STACK_MAX_SEGMENTS: usize = 16;
/// The maximum nesting depth of checked rule calls on a thread stack that
/// `stacker` cannot measure and cannot grow. A deeper parse fails with
/// [`NestingLimitExceededError`](crate::errors::NestingLimitExceededError). We
/// don't officially support these odd platforms, so this is just a best-effort
/// attempt to prevent stack overflows.
const THREAD_STACK_MAX_UNMEASURED_DEPTH: usize = 1000;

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
    if SEGMENTS.get() >= THREAD_STACK_MAX_SEGMENTS {
        return Err(ANTLRError::nesting_limit_exceeded());
    }
    let mut result = Ok(());
    stacker::grow(THREAD_STACK_GROWTH_BYTES, || {
        result = call_on_new_segment(f, stacker::remaining_stack());
    });
    result
}

fn call_on_new_segment(f: &mut dyn FnMut(), remaining: Option<usize>) -> Result<(), ANTLRError> {
    // On some targets, `stacker::grow` may run `f` without a new segment, or
    // the limit of the thread stack stays unknown. If the limit is known, the
    // thread stack is still low, so the rule call fails. If the limit is
    // unknown, `f` runs with `SKIP_NEXT_CHECK` set to prevent calling the rule (i.e.
    // `f()`) infinitely, and `THREAD_STACK_MAX_UNMEASURED_DEPTH` limits the
    // depth of these calls.
    match remaining {
        Some(rem) if rem >= THREAD_STACK_RED_ZONE_BYTES => {
            let _segment = NestingLevel::enter(&SEGMENTS);
            f();
        }
        None => {
            if UNMEASURED_DEPTH.get() >= THREAD_STACK_MAX_UNMEASURED_DEPTH {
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

    use super::{
        call_on_new_segment, has_room, thread_stack_is_low, SEGMENTS, THREAD_STACK_GROWTH_BYTES,
        THREAD_STACK_MAX_SEGMENTS, THREAD_STACK_MAX_UNMEASURED_DEPTH, UNMEASURED_DEPTH,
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

    #[test]
    fn check_thread_stack_adds_segments() {
        let result = on_small_thread_stack(|| {
            let drops = Cell::new(0);
            let depth = recurse(DEPTH, DropCounter(&drops), &Leaf::Value).unwrap();
            (depth, drops.get(), SEGMENTS.get())
        });
        assert_eq!(result.unwrap(), (DEPTH, 1, 0));
    }

    #[test]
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
    fn rule_call_fails_when_the_thread_stack_cannot_grow() {
        let mut calls = 0;
        let result = call_on_new_segment(&mut || calls += 1, Some(0));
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
        )?;
        result
    }

    #[test]
    fn unmeasured_depth_is_limited() {
        let max = THREAD_STACK_MAX_UNMEASURED_DEPTH;
        assert_eq!(nest_unmeasured(max - 1).ok(), Some(max - 1));
        assert!(is_nesting_limit_exceeded(&nest_unmeasured(max)));
        assert_eq!(UNMEASURED_DEPTH.get(), 0);
    }
}
