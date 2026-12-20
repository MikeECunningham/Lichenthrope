//! Array references for movement, skeleton and IK scripts. A wrapper borrows
//! one CScriptArray from the script context. Resize/insert may relocate all
//! elements, so resolve the slot on each access like movementobject.cpp.
use super::ffi;
use crate::{Ptr, view};

pub(crate) unsafe fn at(wrapper: Ptr, index: i32) -> Ptr {
    unsafe { ffi::c_script_array_at_2(view::cursor(wrapper), index as u32) }
}

pub(crate) unsafe fn size(wrapper: Ptr) -> i32 {
    unsafe { ffi::c_script_array_get_size(view::cursor(wrapper)) as i32 }
}

pub(crate) unsafe fn resize(wrapper: Ptr, count: i32) {
    unsafe { ffi::c_script_array_resize(view::cursor(wrapper), count as u32) }
}

pub(crate) unsafe fn push_back(wrapper: Ptr, value: Ptr) {
    unsafe { ffi::c_script_array_insert_last(view::cursor(wrapper), value) }
}
