// SPDX-License-Identifier: BSD-3-Clause
// Copyright (c) 2026 Bo Lin
//! The stack guard of generated rule functions (`guard_rule_stack!`).

use std::cell::Cell;

use crate::{STACKER_GROWTH_BYTES, STACKER_RED_ZONE_BYTES};

thread_local! {
    // True while a rule call runs on a stack that `stacker::grow` did not
    // make usable. The guards then let the rule bodies run on that stack.
    static GUARD_DISABLED: Cell<bool> = const { Cell::new(false) };
}

#[inline]
fn stack_is_usable() -> bool {
    stacker::remaining_stack().is_some_and(|rem| rem >= STACKER_RED_ZONE_BYTES)
}

#[doc(hidden)]
#[inline]
pub fn rule_stack_is_low() -> bool {
    !stack_is_usable() && !GUARD_DISABLED.get()
}

// All rules share this non-generic function. A generic `stacker::grow` call
// in each rule function adds one `stacker::grow` monomorphization per rule.
#[doc(hidden)]
#[cold]
#[inline(never)]
pub fn grow_rule_stack(f: &mut dyn FnMut()) {
    stacker::grow(STACKER_GROWTH_BYTES, || call_on_new_stack(f));
}

// On some targets, `stacker::grow` runs `f` on the current stack, or the stack
// limit stays unknown. The guard of the rule call in `f` would then call the
// rule again and again, so the guards stop for the duration of `f`.
fn call_on_new_stack(f: &mut dyn FnMut()) {
    if stack_is_usable() {
        f();
    } else {
        let _restore = DisableGuards::new();
        f();
    }
}

struct DisableGuards(bool);

impl DisableGuards {
    fn new() -> Self {
        Self(GUARD_DISABLED.replace(true))
    }
}

impl Drop for DisableGuards {
    fn drop(&mut self) {
        GUARD_DISABLED.set(self.0);
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::{call_on_new_stack, rule_stack_is_low, stack_is_usable};
    use crate::errors::ANTLRError;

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

    // Each level uses more than 4 KiB of stack, so `DEPTH` levels overflow
    // the 256 KiB thread stack of `on_small_stack` unless the guard grows it.
    fn recurse(depth: usize, token: DropCounter<'_>, leaf: &Leaf) -> Result<usize, ANTLRError> {
        crate::guard_rule_stack!(recurse(depth, token, leaf));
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

    fn on_small_stack<R: Send>(f: impl FnOnce() -> R + Send) -> std::thread::Result<R> {
        std::thread::scope(|scope| {
            std::thread::Builder::new()
                .stack_size(256 * 1024)
                .spawn_scoped(scope, f)
                .unwrap()
                .join()
        })
    }

    #[test]
    fn guard_rule_stack_grows_the_stack() {
        let result = on_small_stack(|| {
            let drops = Cell::new(0);
            let depth = recurse(DEPTH, DropCounter(&drops), &Leaf::Value).unwrap();
            (depth, drops.get())
        });
        assert_eq!(result.unwrap(), (DEPTH, 1));
    }

    #[test]
    fn guard_rule_stack_returns_errors() {
        let result = on_small_stack(|| {
            let drops = Cell::new(0);
            let result = recurse(DEPTH, DropCounter(&drops), &Leaf::Error);
            (result.is_err(), drops.get())
        });
        assert_eq!(result.unwrap(), (true, 1));
    }

    #[cfg(panic = "unwind")]
    #[test]
    fn guard_rule_stack_propagates_panics() {
        use std::panic::{self, AssertUnwindSafe};

        let result = on_small_stack(|| {
            let drops = Cell::new(0);
            let result = panic::catch_unwind(AssertUnwindSafe(|| {
                recurse(DEPTH, DropCounter(&drops), &Leaf::Panic)
            }));
            (result.is_err(), drops.get())
        });
        assert_eq!(result.unwrap(), (true, 1));
    }

    // Uses 4 KiB stack frames until less than the red zone remains.
    fn on_low_stack(f: &mut dyn FnMut()) {
        if stack_is_usable() {
            let pad = std::hint::black_box([0_u8; 4096]);
            std::hint::black_box(&pad);
            on_low_stack(f);
        } else {
            f();
        }
    }

    // `call_on_new_stack` on a stack that is still low stands for a
    // `stacker::grow` that did not switch to a new stack.
    #[test]
    fn guards_stop_when_the_new_stack_is_not_usable() {
        let result = on_small_stack(|| {
            let mut states = Vec::new();
            on_low_stack(&mut || {
                states.push(rule_stack_is_low());
                call_on_new_stack(&mut || states.push(rule_stack_is_low()));
                states.push(rule_stack_is_low());
            });
            states
        });
        assert_eq!(result.unwrap(), [true, false, true]);
    }
}
