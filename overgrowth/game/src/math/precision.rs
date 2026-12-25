//! Math shared by physics-facing movement, gameplay and the script VM.
//!
//! Select pinned routines only at operations that can feed a tick. Native
//! UI, rendering, sound and third-party code use ordinary Rust arithmetic
//! without consulting the timeline or a thread-local flag. A script can
//! ask for the same operation inside a simulation or draw callback, so
//! these entry points also respect the presentation scope of each worker.
#![forbid(unsafe_code)]

#[inline]
pub fn pinned() -> bool {
    !crate::job::presenting() && crate::timeline::active()
}

// Script functions are passed to AngelScript by address. Preserve the
// C calling convention there, with no dynamic lookup or exported symbols.
// The simulation rounds once to binary32 after a binary64 evaluation.
macro_rules! single {
    ($entry:ident, $op:ident, $native:ident $(, $arg:ident)?) => {
        #[inline]
        pub extern "C" fn $entry(x: f32 $(, $arg: f32)?) -> f32 {
            if pinned() {
                libm::$op(f64::from(x) $(, f64::from($arg))?) as f32
            } else {
                x.$native($($arg)?)
            }
        }
    }
}
single!(sinf, sin, sin);
single!(cosf, cos, cos);
single!(tanf, tan, tan);
single!(acosf, acos, acos);
single!(asinf, asin, asin);
single!(atanf, atan, atan);
single!(atan2f, atan2, atan2, xcoord);
single!(roundf, round, round);
single!(logf, log, ln);
single!(log10f, log10, log10);
single!(powf, pow, powf, exponent);

#[inline]
pub fn sin_cos(x: f32) -> (f32, f32) {
    if pinned() {
        // Combining native sin and cos must not change either result.
        let x = f64::from(x);
        (libm::sin(x) as f32, libm::cos(x) as f32)
    } else {
        x.sin_cos()
    }
}

macro_rules! double {
    ($op:ident, $native:ident $(, $arg:ident)?) => {
        #[inline]
        pub fn $op(x: f64 $(, $arg: f64)?) -> f64 {
            if pinned() {
                libm::$op(x $(, $arg)?)
            } else {
                x.$native($($arg)?)
            }
        }
    }
}
double!(pow, powf, exponent);
double!(sin, sin);
double!(cos, cos);
double!(atan2, atan2, xcoord);
double!(log, ln);
double!(log1p, ln_1p);
