//! Exercise external owners against the same ReferenceCounter storage.
#![allow(dead_code)]
type Ptr = *mut u8;
const NULL: Ptr = std::ptr::null_mut();
#[path = "../src/view/element.rs"]
mod element;
#[path = "../src/view/counted.rs"]
mod counted;

#[unsafe(no_mangle)]
unsafe extern "C" fn adopt_owner(p: Ptr, value: Ptr) {
    unsafe { counted::adopt(p, value) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn copy_owner(p: Ptr, source: Ptr) {
    unsafe { counted::copy(p, source) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn assign_owner(p: Ptr, source: Ptr) -> Ptr {
    unsafe { counted::assign(p, source, counted::delete_interface) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn set_owner(p: Ptr, value: Ptr) {
    unsafe { counted::set(p, value, counted::delete_interface) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn drop_owner(p: Ptr) {
    unsafe { counted::release(p, counted::delete_interface) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn reference_count(p: Ptr) -> i32 {
    unsafe { counted::count(p) }
}
