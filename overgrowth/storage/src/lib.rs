// SPDX-License-Identifier: Apache-2.0
//! Shared raw storage for objects that pass between the script VM, physics
//! and engine. New data should use Rust owners. These byte blocks are for
//! pinned records and arrays with separate in-place destruction.
#![deny(unsafe_op_in_unsafe_fn)]

use std::alloc::{Layout, handle_alloc_error};

/// Ordinary machine alignment only. The aligned Bullet allocator has its
/// own sized layout. A zero-length request still owns a unique allocation.
#[must_use]
pub fn try_allocate(bytes: usize) -> *mut u8 {
    if bytes > isize::MAX as usize {
        return std::ptr::null_mut();
    }
    unsafe { libc::malloc(bytes.max(1)).cast() }
}
#[must_use]
pub fn allocate(bytes: usize) -> *mut u8 {
    let p = try_allocate(bytes);
    if p.is_null() {
        handle_alloc_error(
            Layout::array::<u8>(bytes).expect("object length exceeds addressable memory"),
        );
    }
    p
}
#[must_use]
pub fn array(bytes: u64) -> *mut u8 {
    allocate(usize::try_from(bytes).expect("array size"))
}

/// # Safety
/// The pointer must be null or the sole owner of an allocation obtained
/// here. The caller must have dropped all initialized elements.
#[inline]
pub unsafe fn free(pointer: *mut u8) {
    unsafe { libc::free(pointer.cast()) }
}
/// # Safety
/// As for [free]. The size accompanies the pointer at typed call sites.
#[inline]
pub unsafe extern "C" fn release(pointer: *mut u8, _bytes: usize) {
    unsafe { free(pointer) }
}

/// A missing virtual implementation is an internal programming error.
#[cold]
pub extern "C" fn abstract_method() {
    eprintln!("Attempted to invoke an abstract method");
    std::process::abort();
}

// Rust records only have root and single-inheritance descriptors. The
// leading two words keep the offset of a descriptor's class tag stable.
// The optional foreign test driver needs live ABI metaclasses instead.
#[cfg(not(lich_reference_abi))]
pub static ROOT: [usize; 3] = [0, 0, 1];
#[cfg(not(lich_reference_abi))]
pub static DERIVED: [usize; 3] = [0, 0, 2];

#[cfg(lich_reference_abi)]
#[link(name = "stdc++")]
unsafe extern "C" {
    #[link_name = "_ZTVN10__cxxabiv117__class_type_infoE"]
    pub static ROOT: [usize; 3];
    #[link_name = "_ZTVN10__cxxabiv120__si_class_type_infoE"]
    pub static DERIVED: [usize; 3];
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn alignment_and_overflow() {
        for n in [0, 1, 2, 7, 15, 16, 512, 1025] {
            let p = allocate(n);
            assert!(p.addr().is_multiple_of(align_of::<u128>()));
            unsafe { free(p) };
        }
        assert!(try_allocate(usize::MAX).is_null());
        unsafe { free(std::ptr::null_mut()) };
    }
}
