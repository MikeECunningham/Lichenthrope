//! Owned values behind Graphics::BeginVertexLayout. The layout owns
//! attribute names and CPU-side location lists. GL object deletion belongs
//! to Graphics and must not be repeated by a value destructor.
//! From Graphics/graphics.h, Copyright 2022 Wolfire Games LLC. Apache-2.0.
use crate::{
    Ptr, text,
    view::{owners, vector::Ops},
};

const ATTRIBUTES: Ops = Ops::owned(
    56,
    init_attribute,
    text::destroy,
    copy_attribute,
    take_attribute,
);
const VAOS: Ops = Ops::owned(40, init_vao, drop_vao, copy_vao, take_vao);
const LOCATIONS: Ops = Ops::plain(4);

pub(crate) unsafe extern "C" fn init_attribute(dst: Ptr) {
    unsafe {
        text::empty(dst);
        dst.add(32).write_bytes(0, 24);
    }
}
unsafe extern "C" fn copy_attribute(dst: Ptr, src: Ptr) {
    unsafe {
        text::copy(dst, src);
        dst.add(32).copy_from_nonoverlapping(src.add(32), 24);
    }
}
unsafe extern "C" fn take_attribute(dst: Ptr, src: Ptr) {
    unsafe {
        text::move_to(dst, src);
        dst.add(32).copy_from_nonoverlapping(src.add(32), 24);
    }
}

pub(crate) unsafe extern "C" fn init_vao(dst: Ptr) {
    unsafe {
        dst.cast::<u32>().write(0);
        owners::vector(dst.add(8));
        dst.add(32).cast::<u32>().write(0);
    }
}

unsafe fn vao_fields(dst: Ptr, src: Ptr) {
    unsafe {
        dst.copy_from_nonoverlapping(src, 4);
        dst.add(32).copy_from_nonoverlapping(src.add(32), 4);
    }
}
unsafe extern "C" fn copy_vao(dst: Ptr, src: Ptr) {
    unsafe {
        vao_fields(dst, src);
        LOCATIONS.init_copy(dst.add(8), src.add(8));
    }
}
unsafe extern "C" fn take_vao(dst: Ptr, src: Ptr) {
    unsafe {
        vao_fields(dst, src);
        owners::take(dst.add(8), src.add(8));
    }
}
pub(crate) unsafe extern "C" fn drop_vao(dst: Ptr) {
    unsafe { owners::free(dst.add(8)) }
}
pub(crate) unsafe extern "C" fn push_vao(entries: Ptr, value: Ptr) {
    unsafe { VAOS.push(entries, value) }
}
pub(crate) unsafe extern "C" fn push_attribute(entries: Ptr, value: Ptr) {
    unsafe { ATTRIBUTES.push(entries, value) }
}
pub(crate) unsafe extern "C" fn destroy(layout: Ptr) {
    unsafe {
        owners::free(layout.add(72)); // program -> VAO index
        VAOS.free(layout.add(48));
        owners::free(layout.add(24)); // divisors
        ATTRIBUTES.free(layout);
    }
}
