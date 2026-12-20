// SPDX-License-Identifier: Apache-2.0
//! Engine text ownership. The two debug atlases and the 32 script atlases
//! live at stable addresses. A canvas copy owns its bytes and retains the
//! same GPU texture until either side uploads a replacement.
use super::*;
use crate::{
    OnceValue,
    graphics::{textureref as texture, vboringcontainer as ring},
    view::{allocations, records::BYTE},
};

pub(super) unsafe fn new_text_canvas_texture_impl() -> Ptr {
    unsafe {
        let p = allocations::new_scalar::<96>();
        texture::initialize_texture_ref_texture_ref(p.add(TEXT_CANVAS_TEXTURE_IMPL_TEXTURE_REF));
        initialize_text_canvas_texture_impl_text_canvas_texture_impl(p);
        p
    }
}
pub(super) unsafe fn delete_text_canvas_texture_impl(p: Ptr) {
    if p.is_null() {
        return;
    }
    unsafe {
        BYTE.free(p.add(TEXT_CANVAS_TEXTURE_IMPL_TEXT_CANVAS + TEXT_CANVAS_PIXELS));
        texture::destroy_texture_ref_texture_ref(p.add(TEXT_CANVAS_TEXTURE_IMPL_TEXTURE_REF));
        BYTE.free(p.add(TEXT_CANVAS_TEXTURE_IMPL_BGRA_BLOCK));
        allocations::delete_scalar::<96>(p);
    }
}

unsafe extern "C" fn release_renderer(p: Ptr) {
    unsafe {
        ring::destroy_vbo_ring_container_vbo_ring_container(p.add(TEXT_ATLAS_RENDERER_INDEX_VBO));
        ring::destroy_vbo_ring_container_vbo_ring_container(p.add(TEXT_ATLAS_RENDERER_VERT_VBO));
    }
}
pub(crate) unsafe extern "C" fn global_g_text_atlas_renderer() -> Ptr {
    static RENDERER: OnceValue<90272> = OnceValue::new(Some(release_renderer));
    unsafe { RENDERER.get(|p| initialize_text_atlas_renderer_text_atlas_renderer(p)) }
}

unsafe extern "C" fn release_pair(p: Ptr) {
    unsafe {
        destroy_text_atlas_text_atlas(p.add(40));
        destroy_text_atlas_text_atlas(p);
    }
}
pub(crate) unsafe extern "C" fn global_g_text_atlas() -> Ptr {
    static BUILTINS: OnceValue<80> = OnceValue::new(Some(release_pair));
    unsafe {
        BUILTINS.get(|p| {
            initialize_text_atlas_text_atlas(p);
            initialize_text_atlas_text_atlas(p.add(40));
        })
    }
}

const FIRST: usize = AS_TEXT_CONTEXT_ATLASES + CACHED_TEXT_ATLASES_CACHED + CACHED_TEXT_ATLAS_ATLAS;
const COUNT: usize = 32;
unsafe extern "C" fn release_script(p: Ptr) {
    unsafe {
        release_renderer(p.add(AS_TEXT_CONTEXT_TEXT_ATLAS_RENDERER));
        for i in (0..COUNT).rev() {
            destroy_text_atlas_text_atlas(p.add(FIRST + i * 560));
        }
    }
}
pub(crate) unsafe extern "C" fn global_g_as_text_context() -> Ptr {
    static SCRIPT: OnceValue<108224> = OnceValue::new(Some(release_script));
    unsafe {
        SCRIPT.get(|p| {
            for i in 0..COUNT {
                initialize_text_atlas_text_atlas(p.add(FIRST + i * 560));
            }
            initialize_text_atlas_renderer_text_atlas_renderer(
                p.add(AS_TEXT_CONTEXT_TEXT_ATLAS_RENDERER),
            );
        })
    }
}
