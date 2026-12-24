// SPDX-License-Identifier: Apache-2.0
//! Foliage and surface decals are regenerated from a map, not retained
//! across scenes. Each spatial patch owns its own detail-instance arrays.
use super::*;
use crate::{
    asset::{assetmanager::sync, assetref},
    graphics::{drawbatch, vbocontainer::destroy_vbo_container_vbo_container as drop_vbo},
    view::{
        allocations,
        flat::Kind,
        nodes::{Array, Field},
    },
};

// Only these two functions allocate or release a detail surface. Keep its
// Rust-owned window after the translated fields, aligned like the allocation.
const WINDOW: usize = 1424;
const BYTES: usize = WINDOW + size_of::<scatter::Window>();
const _: () = assert!(WINDOW.is_multiple_of(align_of::<scatter::Window>()));

pub(super) fn window(p: Ptr) -> *mut scatter::Window {
    p.wrapping_add(WINDOW).cast()
}

pub(crate) unsafe fn new_detail_object_surface() -> Ptr {
    unsafe {
        let p = allocations::new_scalar::<BYTES>();
        window(p).write(scatter::Window::default());
        initialize_batch_model_batch_model(p.add(DETAIL_OBJECT_SURFACE_BM));
        sync::object_file::init(p.add(DETAIL_OBJECT_SURFACE_OFR));
        Kind::Patch.new_cache(p.add(DETAIL_OBJECT_SURFACE_PATCHES));
        drawbatch::initialize_draw_batch_draw_batch(p.add(DETAIL_OBJECT_SURFACE_BATCH));
        sync::texture_asset::init(p.add(DETAIL_OBJECT_SURFACE_BASE_COLOR_REF));
        sync::texture_asset::init(p.add(DETAIL_OBJECT_SURFACE_BASE_NORMAL_REF));
        sync::image_sampler::init(p.add(DETAIL_OBJECT_SURFACE_WEIGHT_MAP));
        Kind::Timed.new_cache(p.add(DETAIL_OBJECT_SURFACE_CALCULATED_PATCHES));
        p
    }
}

pub(crate) unsafe fn delete_detail_object_surface(p: Ptr) {
    if p.is_null() {
        return;
    }
    unsafe {
        window(p).drop_in_place();
        Kind::Timed.release_cache(p.add(DETAIL_OBJECT_SURFACE_CALCULATED_PATCHES));
        assetref::release(p.add(DETAIL_OBJECT_SURFACE_WEIGHT_MAP));
        assetref::release(p.add(DETAIL_OBJECT_SURFACE_BASE_NORMAL_REF));
        assetref::release(p.add(DETAIL_OBJECT_SURFACE_BASE_COLOR_REF));
        drawbatch::release_batch(p.add(DETAIL_OBJECT_SURFACE_BATCH));
        Kind::Patch.release_cache(p.add(DETAIL_OBJECT_SURFACE_PATCHES));
        Array::<4>::release(p.add(DETAIL_OBJECT_SURFACE_TRIANGLE_AREA));
        assetref::release(p.add(DETAIL_OBJECT_SURFACE_OFR));
        let bm = p.add(DETAIL_OBJECT_SURFACE_BM);
        drop_vbo(bm.add(BATCH_MODEL_VBOC_EL));
        drop_vbo(bm.add(BATCH_MODEL_VBOC));
        Array::<64>::release(p.add(DETAIL_OBJECT_SURFACE_DRAW_DETAIL_INSTANCE_TRANSFORMS));
        Array::<16>::release(p.add(DETAIL_OBJECT_SURFACE_DRAW_DETAIL_INSTANCES));
        allocations::delete_scalar::<BYTES>(p);
    }
}
