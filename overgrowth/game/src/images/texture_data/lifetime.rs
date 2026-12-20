// SPDX-License-Identifier: Apache-2.0
//! Bridge for legacy inline storage and callers owning heap textures.
//! Plane data is shared until conversion or eviction, with no foreign allocator.
use super::*;
use crate::view::allocations;
const BYTES: usize = 224;
const _: () = assert!(size_of::<Texture>() <= BYTES && align_of::<Texture>() <= 8);
pub(crate) unsafe extern "C" fn init_texture_data(p: Ptr) {
    unsafe { p.cast::<Texture>().write(Texture::default()) }
}
pub(crate) unsafe extern "C" fn drop_texture_data(p: Ptr) {
    unsafe { p.cast::<Texture>().drop_in_place() }
}

pub(crate) unsafe fn new_texture_data() -> Ptr {
    unsafe {
        let p = allocations::new_scalar::<BYTES>();
        init_texture_data(p);
        p
    }
}
pub(crate) unsafe fn delete_texture_data(p: Ptr) {
    if !p.is_null() {
        unsafe {
            drop_texture_data(p);
            allocations::delete_scalar::<BYTES>(p);
        }
    }
}
