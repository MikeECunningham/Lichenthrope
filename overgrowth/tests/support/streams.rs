// SPDX-License-Identifier: Apache-2.0
//! The standalone caller owns a real std::ostream. Never use the game's
//! private stream representation to interpret that external object.
use crate::Ptr;
unsafe extern "C" {
    fn fixture_write(out: Ptr, ptr: *const u8, len: usize);
    fn fixture_decimal(out: Ptr, n: i32);
    fn fixture_unsigned(out: Ptr, n: u64);
    fn fixture_endl(out: Ptr);
}

pub unsafe fn write_bytes(out: Ptr, bytes: &[u8]) {
    unsafe { fixture_write(out, bytes.as_ptr(), bytes.len()) }
}
pub unsafe fn write_integer(out: Ptr, n: i32) {
    unsafe { fixture_decimal(out, n) }
}
pub unsafe fn write_unsigned(out: Ptr, n: u64) {
    unsafe { fixture_unsigned(out, n) }
}
pub unsafe fn end_line(out: Ptr) {
    unsafe { fixture_endl(out) }
}
