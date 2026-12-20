//! Script object handles crossing into game code. The array owns its
//! values. An element pointer expires on resize or release.
use crate::Ptr;

pub(crate) unsafe fn at(a: Ptr, index: u32) -> Ptr {
    unsafe { super::at(a.cast(), index) }
}

pub(crate) unsafe fn create(ty: Ptr, n: u32) -> Ptr {
    unsafe { super::create(ty, n).cast() }
}

pub(crate) unsafe fn element_id(a: Ptr) -> i32 {
    unsafe { super::element_id(a.cast()) }
}

pub(crate) unsafe fn empty(ty: Ptr) -> Ptr {
    unsafe { super::empty(ty).cast() }
}

pub(crate) unsafe fn len(a: Ptr) -> u32 {
    unsafe { super::len(a.cast()) }
}

pub(crate) unsafe fn push(a: Ptr, value: Ptr) {
    unsafe { super::push(a.cast(), value) }
}

pub(crate) unsafe fn release(a: Ptr) {
    unsafe { super::release(a.cast()) }
}

pub(crate) unsafe fn resize(a: Ptr, n: u32) {
    unsafe { super::resize(a.cast(), n) }
}

pub(crate) unsafe fn reserve(a: Ptr, n: u32) {
    unsafe { super::buffer::reserve(a.cast(), n) }
}

/// Fill a live AngelScript array<int> from separate Rust-owned storage.
/// The resize may fail with a VM exception. Validate the resulting buffer
/// *after* it returns and never write through a stale element pointer.
pub(crate) unsafe fn replace_ints(a: Ptr, values: &[i32]) {
    const INT32: i32 = 4;
    let Ok(n) = u32::try_from(values.len()) else {
        return;
    };
    unsafe {
        if a.is_null() || element_id(a) != INT32 {
            return;
        }
        resize(a, n);
        if n == 0 {
            return;
        }
        let out = super::primitive_data(a.cast(), n, size_of::<i32>() as u32);
        if !out.is_null() {
            std::ptr::copy_nonoverlapping(values.as_ptr().cast::<u8>(), out, size_of_val(values));
        }
    }
}
