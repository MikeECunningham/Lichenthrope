//! Immediate-mode draw records. Rendering owns a copy of every queued
//! image or text. The atlas owner in text is borrowed, but the texture in
//! an image must be retained until the queue is drained.
use super::*;
use crate::{
    asset::{assetmanager::sync, assetref},
    text,
    view::allocations::new_scalar,
};

const IMAGE_BYTES: usize = 120;
const TEXT_BYTES: usize = 176;
const BASE: usize = 72;

// Both embedded records and heap-owned render queue entries use this
// dispatch. Only the deleting entry may release the backing allocation.
mod renderable {
    use crate::Ptr;
    unsafe extern "C" fn release(_: Ptr) {}
    unsafe extern "C" fn delete(ptr: Ptr) {
        unsafe { crate::view::allocations::delete_scalar::<72>(ptr) }
    }
    crate::class::root_class!("14IMUIRenderable"; release, delete);
    pub(super) const BASE_TABLE: *const () = VIRTUALS;
}
mod image_table {
    use super::{IMAGE_BYTES, destroy_image};
    unsafe extern "C" fn delete(ptr: crate::Ptr) {
        unsafe {
            destroy_image(ptr);
            crate::view::allocations::delete_scalar::<IMAGE_BYTES>(ptr)
        }
    }
    crate::class::derived_class!("9IMUIImage", crate::gui::imui::imui::renderable::renderable::INFO;destroy_image,delete);
}
mod text_table {
    use super::{TEXT_BYTES, destroy_text};
    unsafe extern "C" fn delete(ptr: crate::Ptr) {
        unsafe {
            destroy_text(ptr);
            crate::view::allocations::delete_scalar::<TEXT_BYTES>(ptr)
        }
    }
    crate::class::derived_class!("8IMUIText", crate::gui::imui::imui::renderable::renderable::INFO;destroy_text,delete);
}
pub(crate) unsafe extern "C" fn destroy_image(ptr: Ptr) {
    unsafe {
        assetref::release(ptr.add(IMUI_IMAGE_TEXTURE_REF));
        ptr.cast::<*const ()>().write(renderable::BASE_TABLE);
    }
}
pub(crate) unsafe extern "C" fn destroy_text(ptr: Ptr) {
    unsafe {
        text::destroy(ptr.add(IMUI_TEXT_FONT_NAME));
        text::destroy(ptr.add(IMUI_TEXT_TEXT));
        ptr.cast::<*const ()>().write(renderable::BASE_TABLE);
    }
}
unsafe fn base(dst: Ptr, tag: u32, table: *const ()) {
    unsafe {
        dst.write_bytes(0, BASE);
        dst.cast::<*const ()>().write(table);
        dst.add(IMUI_RENDERABLE_TYPE).cast::<u32>().write(tag);
        dst.add(IMUI_RENDERABLE_COLOR)
            .cast::<[f32; 4]>()
            .write([1.0; 4]);
    }
}
unsafe fn assign_base(dst: Ptr, src: Ptr) {
    // Do not replace a live object's vptr during assignment.
    unsafe { dst.add(8).copy_from_nonoverlapping(src.add(8), BASE - 8) }
}

pub(crate) unsafe extern "C" fn empty_text(dst: Ptr) {
    unsafe {
        base(dst, IMIU_RTEXT, text_table::VIRTUALS);
        dst.add(BASE).write_bytes(0, TEXT_BYTES - BASE);
        text::empty(dst.add(IMUI_TEXT_TEXT));
        text::empty(dst.add(IMUI_TEXT_FONT_NAME));
    }
}
unsafe fn text_fields(dst: Ptr, src: Ptr, init: bool) {
    unsafe {
        for field in [IMUI_TEXT_TEXT, IMUI_TEXT_FONT_NAME] {
            if init {
                text::copy(dst.add(field), src.add(field));
            } else {
                text::assign(dst.add(field), src.add(field));
            }
        }
        dst.add(IMUI_TEXT_OWNER).copy_from_nonoverlapping(
            src.add(IMUI_TEXT_OWNER),
            IMUI_TEXT_FONT_NAME - IMUI_TEXT_OWNER,
        );
        dst.add(IMUI_TEXT_FONT_FLAGS).copy_from_nonoverlapping(
            src.add(IMUI_TEXT_FONT_FLAGS),
            TEXT_BYTES - IMUI_TEXT_FONT_FLAGS,
        );
    }
}
pub(crate) unsafe extern "C" fn copy_text(dst: Ptr, src: Ptr) {
    unsafe {
        dst.copy_from_nonoverlapping(src, BASE);
        text_fields(dst, src, true);
    }
}
pub(crate) unsafe extern "C" fn assign_text(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        unsafe {
            assign_base(dst, src);
            text_fields(dst, src, false);
        }
    }
    dst
}
pub(crate) unsafe extern "C" fn bounds(dst: Ptr, src: Ptr) {
    unsafe { dst.copy_from(src.add(IMUI_TEXT_BOUNDING_BOX), 8) }
}
pub(crate) unsafe extern "C" fn queue_text(src: Ptr) -> Ptr {
    unsafe {
        let dst = new_scalar::<TEXT_BYTES>();
        copy_text(dst, src);
        dst
    }
}

pub(crate) unsafe extern "C" fn empty_image(dst: Ptr) {
    unsafe {
        base(dst, IMIU_RIMAGE, image_table::VIRTUALS);
        sync::texture_asset::init(dst.add(IMUI_IMAGE_TEXTURE_REF));
        dst.add(IMUI_IMAGE_RENDER_SIZE)
            .write_bytes(0, IMAGE_BYTES - IMUI_IMAGE_RENDER_SIZE);
    }
}

pub(crate) unsafe extern "C" fn load_image(dst: Ptr, filename: Ptr) {
    unsafe {
        empty_image(dst);
        ffi::imui_image_load_image(dst, filename);
    }
}

unsafe fn image_fields(dst: Ptr, src: Ptr) {
    unsafe {
        assetref::assign(
            dst.add(IMUI_IMAGE_TEXTURE_REF),
            src.add(IMUI_IMAGE_TEXTURE_REF),
        );
        dst.add(IMUI_IMAGE_RENDER_SIZE).copy_from_nonoverlapping(
            src.add(IMUI_IMAGE_RENDER_SIZE),
            IMAGE_BYTES - IMUI_IMAGE_RENDER_SIZE,
        );
    }
}
pub(crate) unsafe extern "C" fn copy_image(dst: Ptr, src: Ptr) {
    unsafe {
        dst.copy_from_nonoverlapping(src, BASE);
        sync::texture_asset::init(dst.add(IMUI_IMAGE_TEXTURE_REF));
        image_fields(dst, src);
    }
}
pub(crate) unsafe extern "C" fn assign_image(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        unsafe {
            assign_base(dst, src);
            image_fields(dst, src);
        }
    }
    dst
}
pub(crate) unsafe extern "C" fn queue_image(src: Ptr) -> Ptr {
    unsafe {
        let dst = new_scalar::<IMAGE_BYTES>();
        copy_image(dst, src);
        dst
    }
}
