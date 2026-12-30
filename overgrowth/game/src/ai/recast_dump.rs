//! AI/recast_dump from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/recast_dump.rs"]
mod ffi;
use crate::Ptr;

// All OBJ statements have a known signature. Each formatting call
// includes at most three promoted coordinates or three indices.

// rcContext dispatches protected timer hooks only when timing is enabled.
// The binding verifies the flag offset and member signatures at compile time.
const TIMING_ENABLED: usize = 9;

pub(crate) unsafe fn reset_timers(context: Ptr) {
    unsafe {
        if context.add(TIMING_ENABLED).cast::<bool>().read() {
            crate::dispatch::tools::rc_reset_timers(context);
        }
    }
}

pub(super) use io::INFO as IO_CLASS;
mod io {
    crate::class::abstract_interface!("8duFileIO"; is_writing,is_reading,write,read);
}
