//! Rust port of scripthelper, AngelScript 2.32 (zlib license).
//! Preserve the original byte-oriented declarations, including section names.
use crate::{NULL, Ptr, c_text, dispatch::script::*, text};
use std::{ffi::CStr, io::Write};

pub(crate) mod config;
pub(crate) mod scripthelper;

// AngelScript may invalidate the previous declaration when asked for a new
// one. Append each returned string before making another engine call.
unsafe fn bytes<'a>(p: Ptr) -> &'a [u8] {
    if p.is_null() {
        &[]
    } else {
        unsafe { CStr::from_ptr(p.cast()).to_bytes() }
    }
}
fn addr<T>(v: &mut T) -> Ptr {
    std::ptr::from_mut(v).cast()
}
