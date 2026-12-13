// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Bo Lin
//! The thread stack check of generated rule functions (`check_thread_stack!`).
//!
//! The check adds a segment to the thread stack when less than
//! `THREAD_STACK_RED_ZONE_BYTES` remain. Where `stacker` cannot measure the
//! thread stack, the check limits the nesting depth of the checked rule calls.

use std::cell::Cell;
use std::mem::ManuallyDrop;
use std::ptr;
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

#[doc(hidden)]
#[inline(always)]
pub fn call_on_grown_thread_stack<R, F: FnOnce() -> R>(f: F) -> Result<R, ANTLRError> {
    union Call<F, R> {
        f: ManuallyDrop<F>,
        result: ManuallyDrop<R>,
    }

    #[cold]
    unsafe fn trampoline<F: FnOnce() -> R, R>(data: *mut ()) {
        // SAFETY: `grow_thread_stack` calls `trampoline` at most once. At that
        // point `data` uniquely points to a `Call` with an initialized `f` field.
        let call = unsafe { &mut *data.cast::<Call<F, R>>() };
        let f = unsafe { ManuallyDrop::take(&mut call.f) };
        call.result = ManuallyDrop::new(f());
    }

    let mut call = Call {
        f: ManuallyDrop::new(f),
    };
    // SAFETY: `call` stays alive until `grow_thread_stack` returns. Its `f`
    // field is initialized, and `grow_thread_stack` calls `trampoline` at most once.
    match unsafe { grow_thread_stack(ptr::from_mut(&mut call).cast(), trampoline::<F, R>) } {
        Ok(()) => {
            // SAFETY: `grow_thread_stack` returned `Ok(())`, so `trampoline`
            // ran to completion and initialized `call.result`.
            Ok(unsafe { ManuallyDrop::into_inner(call.result) })
        }
        Err(err) => {
            // SAFETY: `grow_thread_stack` returned `Err`, so `trampoline` did
            // not run and `call.f` is still initialized.
            unsafe { ManuallyDrop::drop(&mut call.f) };
            Err(err)
        }
    }
}

// This function type-erases the closure with a raw pointer and a function
// pointer. That prevents per-callsite monomorphization of `stacker::grow` and
// `dyn FnMut` vtables.
#[cold]
#[inline(never)]
unsafe fn grow_thread_stack(data: *mut (), f: unsafe fn(*mut ())) -> Result<(), ANTLRError> {
    if SEGMENTS.get() >= THREAD_STACK_MAX_SEGMENTS {
        return Err(ANTLRError::nesting_limit_exceeded());
    }
    stacker::grow(THREAD_STACK_GROWTH_BYTES, || {
        // SAFETY: The caller guarantees that `f(data)` is valid to call at most
        // once during `grow_thread_stack`.
        call_on_new_segment(|| unsafe { f(data) }, stacker::remaining_stack())
    })
}

fn call_on_new_segment(f: impl FnOnce(), remaining: Option<usize>) -> Result<(), ANTLRError> {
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
        call_on_grown_thread_stack, call_on_new_segment, has_room, thread_stack_is_low, SEGMENTS,
        THREAD_STACK_GROWTH_BYTES, THREAD_STACK_MAX_SEGMENTS, THREAD_STACK_MAX_UNMEASURED_DEPTH,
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
        let result = call_on_new_segment(|| calls += 1, Some(0));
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
                    || {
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
            || {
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

    #[test]
    fn call_on_grown_thread_stack_manages_drop_lifecycle() {
        let f_drops = Cell::new(0);
        let r_drops = Cell::new(0);
        {
            let captured = DropCounter(&f_drops);
            let returned = call_on_grown_thread_stack(|| {
                let _moved = captured;
                DropCounter(&r_drops)
            })
            .unwrap();
            assert_eq!(f_drops.get(), 1);
            assert_eq!(r_drops.get(), 0);
            drop(returned);
        }
        assert_eq!(f_drops.get(), 1);
        assert_eq!(r_drops.get(), 1);

        let (): () = call_on_grown_thread_stack(|| ()).unwrap();

        let err_f_drops = Cell::new(0);
        let err_r_drops = Cell::new(0);
        let ran = Cell::new(false);
        let prev = SEGMENTS.replace(THREAD_STACK_MAX_SEGMENTS);
        let captured = DropCounter(&err_f_drops);
        let err = call_on_grown_thread_stack(|| -> DropCounter<'_> {
            ran.set(true);
            let _moved = captured;
            DropCounter(&err_r_drops)
        });
        SEGMENTS.set(prev);
        assert!(is_nesting_limit_exceeded(&err));
        assert!(!ran.get());
        assert_eq!(err_f_drops.get(), 1);
        assert_eq!(err_r_drops.get(), 0);

        #[cfg(panic = "unwind")]
        {
            use std::panic::{self, AssertUnwindSafe};

            let panic_f_drops = Cell::new(0);
            let captured = DropCounter(&panic_f_drops);
            let res = panic::catch_unwind(AssertUnwindSafe(|| {
                call_on_grown_thread_stack(|| -> DropCounter<'_> {
                    let _moved = captured;
                    panic!("boom");
                })
            }));
            assert!(res.is_err());
            assert_eq!(panic_f_drops.get(), 1);
        }
    }
}
