//! Expression and parameter storage. Altered from AngelScript 2.32,
//! copyright Andreas Jonsson. See LICENSE.
//!
//! # Safety
//! All objects and arrays have the SDK layout checked in compiler.cpp.
//! The expression's type is live even if the value is undefined.
//! Expression context pointers here never transfer ownership.
use super::{
    Ptr,
    array::{Array, Element, Record},
    as_compiler, as_datatype, as_string,
};
use std::ptr;

pub(super) struct Named;
impl Element for Named {
    const WIDTH: usize = 40;
    unsafe fn create(dst: Ptr) {
        unsafe {
            super::records::named::<40, 0>(dst);
        }
    }
    unsafe fn destroy(dst: Ptr) {
        unsafe {
            as_string::destroy(dst);
        }
    }
    unsafe fn assign(dst: Ptr, src: Ptr) {
        unsafe {
            as_string::assign_copy(dst, src);
            ptr::copy(src.add(24), dst.add(24), 12);
        }
    }
}

pub(super) unsafe fn copy_value(dst: Ptr, src: Ptr) {
    unsafe {
        as_datatype::init_from(dst, src);
        ptr::copy(src.add(24), dst.add(24), 4);
        ptr::copy(src.add(32), dst.add(32), 8);
    }
}
pub(super) unsafe fn assign_value(dst: Ptr, src: Ptr) -> Ptr {
    unsafe {
        as_datatype::as_c_data_type_assign(dst, src);
        ptr::copy(src.add(24), dst.add(24), 4);
        ptr::copy(src.add(32), dst.add(32), 8);
    }
    dst
}

pub(super) struct Deferred;
impl Element for Deferred {
    const WIDTH: usize = 64;
    unsafe fn create(dst: Ptr) {
        unsafe { init_deferred(dst) }
    }
    unsafe fn destroy(dst: Ptr) {
        unsafe { drop_deferred(dst) }
    }
    unsafe fn assign(dst: Ptr, src: Ptr) {
        unsafe {
            ptr::copy(src, dst, 8);
            assign_value(dst.add(8), src.add(8));
            ptr::copy(src.add(48), dst.add(48), 4);
            ptr::copy(src.add(56), dst.add(56), 8);
        }
    }
}
pub(super) unsafe fn init_deferred(dst: Ptr) {
    unsafe {
        dst.write_bytes(0, 64);
        as_datatype::init(dst.add(8));
        as_compiler::initialize_as_c_expr_value_as_c_expr_value(dst.add(8));
    }
}
pub(super) unsafe fn copy_deferred(dst: Ptr, src: Ptr) {
    unsafe {
        ptr::copy(src, dst, 8);
        copy_value(dst.add(8), src.add(8));
        ptr::copy(src.add(48), dst.add(48), 4);
        ptr::copy(src.add(56), dst.add(56), 8);
    }
}
pub(super) unsafe extern "C" fn drop_deferred(dst: Ptr) {
    unsafe { as_datatype::destroy(dst.add(8)) }
}

pub(super) unsafe fn init_function_data(dst: Ptr) {
    unsafe {
        dst.write_bytes(0, crate::sdk::FUNCTION_DATA_BYTES);
    }
}
pub(super) unsafe extern "C" fn drop_function_data(dst: Ptr) {
    unsafe {
        Array::<i32>::destroy(dst.add(232)); // source sections
        Array::<i32>::destroy(dst.add(192)); // line numbers
        Array::<Ptr>::destroy(dst.add(160)); // local variables
        Array::<Record<12>>::destroy(dst.add(112)); // object lifetime spans
        Array::<i32>::destroy(dst.add(72)); // stack offsets
        Array::<Ptr>::destroy(dst.add(40)); // variable types
        Array::<u32>::destroy(dst); // bytecode
    }
}
