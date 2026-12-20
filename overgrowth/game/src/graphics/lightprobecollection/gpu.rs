//! Adapter from the legacy probe collection to an owned, typed field.
//! The editor still reads two bounds and three dimensions on the parent.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
use super::{
    mesh::{Cube, Field, Probe, V},
    *,
};
use std::{ffi::CStr, sync::Arc};

#[derive(Default)]
pub(super) struct Cache {
    field: Option<Arc<Field>>,
    version: u64,
    enabled: bool,
    show: bool,
    debug_id: Option<i32>,
}
const _: () = assert!(
    size_of::<Cache>()
        <= LIGHT_PROBE_COLLECTION_LIGHT_PROBE_TEXTURE_BUFFER - LIGHT_PROBE_COLLECTION_TET_MESH
);

// Owned in-place, initialized and dropped with the scene. All users run
// on the graphics thread between load and teardown.
pub(super) fn slot(p: Ptr) -> *mut Cache {
    p.wrapping_add(LIGHT_PROBE_COLLECTION_TET_MESH).cast()
}
pub(super) unsafe fn reset(p: Ptr) {
    let cache = unsafe { slot(p).replace(Cache::default()) };
    if let Some(id) = cache.debug_id {
        unsafe {
            ffi::debug_draw_remove(ffi::debug_draw_instance(), id);
        }
    }
}
pub(crate) unsafe fn field<'a>(p: Ptr) -> Option<(u64, &'a Arc<Field>)> {
    unsafe {
        let cache = &*slot(p);
        if !p
            .add(LIGHT_PROBE_COLLECTION_PROBE_LIGHTING_ENABLED)
            .cast::<bool>()
            .read()
        {
            return None;
        }
        Some((cache.version, cache.field.as_ref()?))
    }
}

unsafe fn upload(dst: Ptr, words: &[u32], name: &'static CStr, unit: i32) {
    debug_assert!(!words.is_empty() && words.len() % 4 == 0);
    let bytes = size_of_val(words) as u64;
    let data = words.as_ptr().cast_mut().cast();
    unsafe {
        let mgr = ffi::textures_instance();
        if ffi::texture_ref_valid(dst) {
            ffi::textures_update_buffer_texture(mgr, dst, bytes, data);
        } else {
            ffi::textures_make_buffer_texture(
                dst,
                mgr,
                bytes,
                crate::graphics::drivers::api::RGBA32UI as i32,
                data,
            );
            ffi::textures_set_texture_name(mgr, dst, c_text(name));
        }
        ffi::textures_bind_texture(mgr, dst, unit);
    }
}

unsafe fn inspect(p: Ptr) -> Probe {
    unsafe {
        Probe {
            pos: p.add(LIGHT_PROBE_POS).cast::<V>().read(),
            negative: p.add(LIGHT_PROBE_NEGATIVE).cast::<bool>().read(),
            color: p.add(LIGHT_PROBE_AMBIENT_CUBE_COLOR).cast::<Cube>().read(),
        }
    }
}
unsafe fn debug_edges(geometry: &Field) -> Option<i32> {
    let mut edges = geometry.edges();
    if edges.is_empty() {
        return None;
    }
    // The debug VBO copies the vertex list synchronously.
    let range = edges.as_mut_ptr_range();
    let mut view = [range.start, range.end, range.end];
    let mut color = [1f32, 1., 1., 0.2];
    let mut flags = 0u32;
    let id = unsafe {
        crate::graphics::pxdebugdraw::debug_draw_add_lines_2(
            ffi::debug_draw_instance(),
            (&raw mut view).cast(),
            (&raw mut color).cast(),
            3,
            (&raw mut flags).cast(),
        )
    };
    (id >= 0).then_some(id)
}

pub(crate) unsafe fn ensure(p: Ptr) {
    unsafe {
        let cache = &*slot(p);
        if p.add(LIGHT_PROBE_COLLECTION_TET_MESH_NEEDS_UPDATE)
            .cast::<bool>()
            .read()
            || cache.enabled
                != p.add(LIGHT_PROBE_COLLECTION_PROBE_LIGHTING_ENABLED)
                    .cast::<bool>()
                    .read()
            || cache.show
                != p.add(LIGHT_PROBE_COLLECTION_TET_MESH_VIZ_ENABLED)
                    .cast::<bool>()
                    .read()
        {
            refresh(p);
        }
    }
}
pub(super) unsafe fn refresh(p: Ptr) {
    let _scope = crate::graphics::frame_timers::zone(c"LightProbeCollection::UpdateTextureBuffer");
    unsafe {
        let mesh = p.add(LIGHT_PROBE_COLLECTION_LIGHT_PROBE_TEXTURE_BUFFER);
        let seeds = p.add(LIGHT_PROBE_COLLECTION_GRID_TEXTURE_BUFFER);
        let grid = p.add(LIGHT_PROBE_COLLECTION_GRID_LOOKUP);
        let enabled = p
            .add(LIGHT_PROBE_COLLECTION_PROBE_LIGHTING_ENABLED)
            .cast::<bool>()
            .read();
        let show = p
            .add(LIGHT_PROBE_COLLECTION_TET_MESH_VIZ_ENABLED)
            .cast::<bool>()
            .read();
        let dirty = p
            .add(LIGHT_PROBE_COLLECTION_TET_MESH_NEEDS_UPDATE)
            .cast::<bool>()
            .replace(false);
        let probes = view::elements::<164>(p.add(LIGHT_PROBE_COLLECTION_LIGHT_PROBES));
        let cache = &mut *slot(p);
        let rebuild = dirty || cache.enabled != enabled || cache.show != show;
        cache.enabled = enabled;
        cache.show = show;
        if rebuild {
            let _zone = crate::graphics::frame_timers::zone(c"LightProbeCollection::UpdateTetMesh");
            if let Some(id) = cache.debug_id.take() {
                ffi::debug_draw_remove(ffi::debug_draw_instance(), id);
            }
            cache.field = if (show || enabled) && probes.len() >= 4 {
                Field::build(probes.iter().map(|obj| inspect(obj)).collect()).map(Arc::new)
            } else {
                None
            };
            if let Some(field) = &cache.field {
                if show {
                    cache.debug_id = debug_edges(field)
                }
                crate::logging::Line::new(4, b"__", b"lightprobecollection.rs", line!() as i32)
                    .bytes(
                        format!(
                            "Light probes: {} samples, {} tetrahedra",
                            field.probes.len(),
                            field.len()
                        )
                        .as_bytes(),
                    )
                    .newline();
            }
        } else if let Some(field) = cache.field.as_mut() {
            // Probe lighting bakes change coefficients without moving vertices.
            // A pending render task may still own the previous coefficients.
            for (probe, ptr) in Arc::make_mut(field).probes.iter_mut().zip(probes.iter()) {
                *probe = inspect(ptr)
            }
        }
        thread_local! {static NEXT:std::cell::Cell<u64>=const{std::cell::Cell::new(0)}}
        cache.version = NEXT.get().wrapping_add(1);
        NEXT.set(cache.version);
        if let Some(field) = cache.field.as_deref().filter(|_| enabled) {
            grid.add(GRID_LOOKUP_BOUNDS)
                .cast::<[V; 2]>()
                .write(field.bounds());
            grid.add(GRID_LOOKUP_SUBDIVISIONS)
                .cast::<[i32; 3]>()
                .write(field.dims());
            upload(mesh, &field.packed(), c"Light Probe Tet Mesh", 12);
            if rebuild || !ffi::texture_ref_valid(seeds) {
                upload(seeds, field.seeds(), c"Light Probe Grid", 11);
            }
        } else {
            grid.add(GRID_LOOKUP_BOUNDS)
                .cast::<[V; 2]>()
                .write([[0.; 3]; 2]);
            grid.add(GRID_LOOKUP_SUBDIVISIONS)
                .cast::<[i32; 3]>()
                .write([0; 3]);
            // Shader variants may retain the integer sampler even at zero
            // probes. Give it a single defined texel and skip the large upload.
            if rebuild || !ffi::texture_ref_valid(mesh) {
                upload(mesh, &[0; 4], c"Light Probe Tet Mesh", 12)
            }
            if ffi::texture_ref_valid(seeds) {
                ffi::texture_ref_clear(seeds);
            }
        }
    }
}
