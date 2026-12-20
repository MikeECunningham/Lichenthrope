//! Two-word ReferenceCounter<T> from Internal/referencecounter.h, translated
//! from Overgrowth (copyright 2022 Wolfire Games LLC, Apache-2.0).
//!
//! This is an ordinary thread-confined counter, distinct from the SDK's
//! shared_ptr. A null payload still owns a count. SDK maps and vectors may
//! create copies and release them, so both allocations use operator new.
//! Assigning and clearing release the old group before joining the new one.
use super::element::{Unary, delete_bytes, new_bytes};
use crate::{NULL, Ptr};
use std::ptr;

#[repr(C)]
#[derive(Clone, Copy)]
struct Handle {
    count: *mut i32,
    value: Ptr,
}
const _: () = assert!(size_of::<Handle>() == 16);

unsafe fn allocate() -> *mut i32 {
    unsafe {
        let count = new_bytes(size_of::<i32>()).cast::<i32>();
        count.write(1);
        count
    }
}

pub(crate) unsafe extern "C" fn adopt(dst: Ptr, value: Ptr) {
    unsafe {
        dst.cast::<Handle>().write(Handle {
            count: allocate(),
            value,
        });
    }
}

pub(super) unsafe fn construct(dst: Ptr, bytes: usize, init: impl FnOnce(Ptr)) {
    unsafe {
        // Allocate the counter first, as in the upstream member initializer.
        let count = allocate();
        let value = new_bytes(bytes);
        init(value);
        dst.cast::<Handle>().write(Handle { count, value });
    }
}

pub(crate) unsafe extern "C" fn copy(dst: Ptr, src: Ptr) {
    unsafe {
        let handle = src.cast::<Handle>().read();
        dst.cast::<Handle>().write(handle);
        *handle.count += 1;
    }
}

pub(crate) unsafe extern "C" fn count(src: Ptr) -> i32 {
    unsafe {
        let p = (*src.cast::<Handle>()).count;
        if p.is_null() { 0 } else { p.read() }
    }
}

pub(super) unsafe fn release(dst: Ptr, delete_value: Unary) {
    unsafe {
        let handle = dst.cast::<Handle>().read();
        *handle.count -= 1;
        if handle.count.read() == 0 {
            delete_bytes(handle.count.cast(), size_of::<i32>());
            if !handle.value.is_null() {
                delete_value(handle.value);
            }
            dst.cast::<Handle>().write(Handle {
                count: ptr::null_mut(),
                value: NULL,
            });
        }
    }
}

pub(super) unsafe fn set(dst: Ptr, value: Ptr, delete_value: Unary) {
    unsafe {
        release(dst, delete_value);
        adopt(dst, value);
    }
}

pub(super) unsafe fn assign(dst: Ptr, src: Ptr, delete_value: Unary) -> Ptr {
    unsafe {
        if dst != src {
            release(dst, delete_value);
            copy(dst, src);
        }
    }
    dst
}

/// Both soundtrack interfaces put the virtual destructor first. Its deleting
/// entry frees the concrete allocation, which may extend beyond the interface.
pub(crate) unsafe extern "C" fn delete_interface(value: Ptr) {
    unsafe {
        let table = *value.cast::<*const Unary>();
        table.add(1).read()(value);
    }
}
