//! Ownership of one allocation, using the two GNU unique_ptr layouts in the
//! game. A reset publishes the new pointer before invoking the old deleter.
//! A destructor, unlike reset, leaves the old pointer visible during the call.
//! This order matters when a script's disposal hook calls back into the UI.
use super::element::Unary;
use crate::{NULL, Ptr};

pub(crate) unsafe extern "C" fn empty(dst: Ptr) {
    unsafe { dst.cast::<Ptr>().write(NULL) }
}

pub(crate) unsafe extern "C" fn null(dst: Ptr, _nullptr: Ptr) {
    unsafe { empty(dst) }
}

pub(crate) unsafe extern "C" fn adopt(dst: Ptr, value: Ptr) {
    unsafe { dst.cast::<Ptr>().write(value) }
}

pub(crate) unsafe extern "C" fn release(dst: Ptr) -> Ptr {
    unsafe { dst.cast::<Ptr>().replace(NULL) }
}

pub(super) unsafe fn reset(dst: Ptr, value: Ptr, delete: Unary) {
    unsafe {
        let previous = dst.cast::<Ptr>().replace(value);
        if !previous.is_null() {
            delete(previous);
        }
    }
}

pub(super) unsafe fn destroy(dst: Ptr, delete: Unary) {
    unsafe {
        let previous = dst.cast::<Ptr>().read();
        if !previous.is_null() {
            delete(previous);
        }
        empty(dst);
    }
}

pub(super) unsafe fn assign(dst: Ptr, src: Ptr, delete: Unary) -> Ptr {
    unsafe { reset(dst, release(src), delete) }
    dst
}

#[repr(C)]
struct WithDeleter {
    callback: Ptr,
    value: Ptr,
}

pub(crate) unsafe extern "C" fn custom(dst: Ptr, value: Ptr, deleter: Ptr) {
    unsafe {
        dst.cast::<WithDeleter>().write(WithDeleter {
            callback: deleter.cast::<Ptr>().read(),
            value,
        });
    }
}

pub(crate) unsafe extern "C" fn reset_custom(dst: Ptr, value: Ptr) {
    unsafe {
        let owner = dst.cast::<WithDeleter>();
        let previous = (&raw mut (*owner).value).replace(value);
        if !previous.is_null() {
            let callback = std::mem::transmute::<Ptr, Unary>((*owner).callback);
            callback(previous);
        }
    }
}

pub(crate) unsafe extern "C" fn drop_custom(dst: Ptr) {
    unsafe {
        let owner = dst.cast::<WithDeleter>();
        if !(*owner).value.is_null() {
            let callback = std::mem::transmute::<Ptr, Unary>((*owner).callback);
            callback((*owner).value);
        }
        (*owner).value = NULL;
    }
}

pub(crate) unsafe extern "C" fn drop_file(dst: Ptr) {
    unsafe {
        let owner = dst.cast::<WithDeleter>();
        if !(*owner).value.is_null() {
            // fclose returns a status. Calling it through a void-returning
            // function pointer would be invalid even if the status is ignored.
            let close =
                std::mem::transmute::<Ptr, unsafe extern "C" fn(Ptr) -> i32>((*owner).callback);
            close((*owner).value);
        }
        (*owner).value = NULL;
    }
}
