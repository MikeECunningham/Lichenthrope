//! Host call registration storage for AngelScript 2.32. Altered from
//! as_callfunc.h and angelscript.h, copyright Andreas Jonsson. See LICENSE.
//!
//! # Safety
//! Signatures are asSSystemFunctionInterface and asSFuncPtr respectively,
//! with sizes and offsets checked by the ABI build. Copies of auto handles
//! and cleanup instructions have separate ownership. Receiver, auxiliary
//! pointer and target code are borrowed from the host.
use super::{
    Ptr,
    array::{Array, Record},
};
use std::ptr;

pub(super) unsafe fn init(dst: Ptr) {
    // Null target, ICC_GENERIC_FUNC and two empty arrays.
    unsafe {
        dst.write_bytes(0, 128);
    }
}

pub(super) unsafe fn assign(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        unsafe {
            ptr::copy_nonoverlapping(src, dst, 33);
            Array::<u8>::assign(dst.add(40), src.add(40));
            ptr::copy_nonoverlapping(src.add(72), dst.add(72), 24);
            Array::<Record<16>>::assign(dst.add(96), src.add(96));
        }
    }
    dst
}

pub(super) unsafe fn copy(dst: Ptr, src: Ptr) {
    unsafe {
        init(dst);
        assign(dst, src);
    }
}

pub(super) unsafe extern "C" fn dispose(dst: Ptr) {
    unsafe {
        Array::<Record<16>>::destroy(dst.add(96));
        Array::<u8>::destroy(dst.add(40));
    }
}

// A non-virtual method stores the entry point. A virtual one stores
// one plus the byte offset in the virtual table. No receiver adjustment
// is needed by these SDK classes (single public base).
pub(super) unsafe fn direct_method(dst: Ptr, entry: Ptr) {
    unsafe { method(dst, [entry, std::ptr::null_mut()].as_mut_ptr().cast()) }
}
pub(super) unsafe fn virtual_method(dst: Ptr, slot: usize) {
    let member = super::Member::at(slot);
    unsafe { method(dst, (&raw const member).cast_mut().cast()) }
}

unsafe fn method(dst: Ptr, member: Ptr) {
    unsafe {
        dst.write_bytes(0, 40);
        ptr::copy_nonoverlapping(member, dst, 16);
        dst.add(32).write(3);
    }
}

pub(super) unsafe fn function(dst: Ptr, target: Ptr) {
    unsafe {
        dst.write_bytes(0, 40);
        dst.cast::<Ptr>().write(target);
        dst.add(32).write(2);
    }
}
