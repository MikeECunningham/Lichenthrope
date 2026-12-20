//! Script frames from Testing/sampler.cpp. Copyright 2022 Wolfire Games LLC.
//! SPDX-License-Identifier: Apache-2.0
//!
//! The SDK's native stack walker only exists on Windows. Linux still enters
//! and leaves a script frame on every nested execution, including callbacks.
//! These frames belong to the executing worker and never enter a snapshot.
use crate::{NULL, Ptr, json::jsoncpp::Value};
use std::cell::Cell;

const LIMIT: usize = 32;
struct Stack {
    depth: Cell<usize>,
    scripts: [Cell<Ptr>; LIMIT],
}

thread_local! {
    static STACK: Stack = const {Stack{
        depth: Cell::new(0),
        scripts: [const { Cell::new(NULL) }; LIMIT],
    }};
}

pub(crate) unsafe extern "C" fn sampler_init() {
    STACK.with(|_| ());
}

pub(crate) unsafe extern "C" fn sampler_push_script(ctx: Ptr) {
    STACK.with(|stack| {
        let depth = stack.depth.get();
        if let Some(frame) = stack.scripts.get(depth) {
            frame.set(ctx);
        }
        // Count overflow frames too so a deep recursion cannot pop its caller.
        stack.depth.set(depth.saturating_add(1));
    });
}

pub(crate) unsafe extern "C" fn sampler_pop_script() {
    STACK.with(|stack| {
        if let Some(depth) = stack.depth.get().checked_sub(1) {
            stack.depth.set(depth);
            if let Some(frame) = stack.scripts.get(depth) {
                frame.set(NULL);
            }
        }
    });
}

// Match the Linux tool protocol. There is no Windows worker or sampled native
// call stack, so requests to start it fail and Result contains only running.
pub(crate) unsafe extern "C" fn sampler_start(_seconds: f64, _interval_ms: f64) -> bool {
    false
}

pub(crate) unsafe extern "C" fn sampler_running() -> bool {
    false
}

pub(crate) unsafe extern "C" fn sampler_result(output: Ptr, _top: i32, _focus: Ptr) -> Ptr {
    let mut result = Value::object();
    *result.member(b"running") = Value::boolean(unsafe { sampler_running() });
    unsafe {
        output.cast::<Value>().write(result);
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concurrent_script_entries_and_overflow_preserve_each_caller() {
        let gate = std::sync::Barrier::new(8);
        std::thread::scope(|scope| {
            for id in 1..=8 {
                let gate = &gate;
                scope.spawn(move || {
                    let ctx = std::ptr::without_provenance_mut(id);
                    unsafe {
                        sampler_init();
                        sampler_pop_script();
                        for _ in 0..LIMIT + id {
                            sampler_push_script(ctx);
                        }
                        gate.wait();
                        for _ in 0..id {
                            sampler_pop_script();
                        }
                        STACK.with(|stack| {
                            assert_eq!(stack.depth.get(), LIMIT);
                            assert!(stack.scripts.iter().all(|frame| frame.get() == ctx));
                        });
                        for _ in 0..LIMIT {
                            sampler_pop_script();
                        }
                        STACK.with(|stack| {
                            assert_eq!(stack.depth.get(), 0);
                            assert!(stack.scripts.iter().all(|frame| frame.get().is_null()));
                        });
                    }
                });
            }
        });
    }

    #[test]
    fn linux_status_has_only_the_running_flag() {
        let mut out = std::mem::MaybeUninit::<Value>::uninit();
        unsafe {
            assert!(!sampler_start(0.5, 1.0));
            sampler_result(out.as_mut_ptr().cast(), 10, NULL);
            let result = out.assume_init();
            assert_eq!(result.size(), 1);
            assert_eq!(result.field(b"running").boolean_value(), Some(false));
        }
    }
}
