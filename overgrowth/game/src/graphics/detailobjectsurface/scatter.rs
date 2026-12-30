//! Generate newly visible detail patches in parallel. The camera owns the
//! surface and its two hash tables throughout. Workers only receive immutable
//! geometry and pixels and write to disjoint Rust-owned buffers.
use super::*;
use crate::{
    asset::asset::image_sampler,
    detail::{self, Scatter, Settings, Triangles},
    movement::Vec3,
    view::{flat::Kind, vector},
};

#[repr(C)]
struct Calculated {
    cell: [i32; 3],
    time: f32,
}

#[derive(Default)]
struct Visible {
    patches: Vec<Ptr>,
    missing: Vec<([i32; 3], Ptr)>,
    mask: Vec<u32>,
}

thread_local! {
    static SCRATCH: std::cell::Cell<Visible> = std::cell::Cell::default();
}

/// Vegetation occupies a thin surface in a 3D search box. Keep the occupied
/// coordinates in scatter order. Patch storage and visibility remain live.
#[derive(Default)]
pub(super) struct Window {
    bounds: Option<[i32; 6]>,
    cells: Vec<[i32; 3]>,
}

impl Window {
    pub(super) fn invalidate(&mut self) {
        self.bounds = None;
    }

    fn visit(&mut self, bounds: [i32; 6], mut visit: impl FnMut([i32; 3]) -> bool) {
        if self.bounds == Some(bounds) {
            for &cell in &self.cells {
                visit(cell);
            }
            return;
        }
        self.cells.clear();
        let [x0, x1, y0, y1, z0, z1] = bounds;
        for x in x0..=x1 {
            for y in y0..=y1 {
                for z in z0..=z1 {
                    let cell = [x, y, z];
                    if visit(cell) {
                        self.cells.push(cell);
                    }
                }
            }
        }
        self.bounds = Some(bounds);
    }
}

/// Native arrays are immutable until the batch joins. Empty vectors can
/// have null storage. The three vertex streams are packed by triangle.
unsafe fn values<'a, T>(owner: Ptr) -> &'a [T] {
    unsafe {
        let bytes = view::elements::<1>(owner);
        crate::mesh::input(bytes.first.cast(), bytes.len() as usize / size_of::<T>())
    }
}

pub(super) unsafe fn build(surface: Ptr, transform: Ptr, model: Ptr, missing: &[([i32; 3], Ptr)]) {
    if missing.is_empty() {
        return;
    }
    unsafe {
        let _zone = crate::graphics::frame_timers::zone(c"CalcPatchInstances");
        let [x, y, z] = ffi::mat4_get_translation_part(transform).0;
        let scalar = |offset| surface.add(offset).cast::<f32>().read();
        let settings = Settings {
            cell: [0; 3],
            origin: Vec3(x, y, z),
            center: model
                .add(MODEL_BOUNDING_SPHERE_ORIGIN)
                .cast::<Vec3>()
                .read(),
            density: scalar(DETAIL_OBJECT_SURFACE_DENSITY),
            jitter: scalar(DETAIL_OBJECT_SURFACE_JITTER_DEGREES),
            conform: scalar(DETAIL_OBJECT_SURFACE_NORMAL_CONFORM),
            scale: [
                scalar(DETAIL_OBJECT_SURFACE_MIN_SCALE),
                scalar(DETAIL_OBJECT_SURFACE_MAX_SCALE),
            ],
            embed: [
                scalar(DETAIL_OBJECT_SURFACE_MIN_EMBED),
                scalar(DETAIL_OBJECT_SURFACE_MAX_EMBED),
            ],
            reduced: crate::globals::DETAIL_OBJECTS_REDUCED.get(),
        };
        let area = values(surface.add(DETAIL_OBJECT_SURFACE_TRIANGLE_AREA));
        let sampler = ffi::asset_ref_get_3(surface.add(DETAIL_OBJECT_SURFACE_WEIGHT_MAP));
        let weights = if sampler.is_null() {
            detail::Weights {
                pixels: &[],
                width: 0,
                height: 0,
            }
        } else {
            image_sampler::weights(sampler)
        };
        // Limit the peak staging memory on large zooms. Each ordered batch
        // joins before mutating the calculated-patch table or any output.
        for tiles in missing.chunks(128) {
            let mut jobs: Vec<_> = tiles
                .iter()
                .map(|&(cell, patch)| Scatter {
                    settings: Settings { cell, ..settings },
                    triangles: Triangles {
                        area,
                        indices: values(patch.add(DO_PATCH_TRIS)),
                        positions: values(patch.add(DO_PATCH_VERTS)),
                        normals: values(patch.add(DO_PATCH_NORMALS)),
                        uv: values(patch.add(DO_PATCH_TEX_COORDS)),
                    },
                    result: Default::default(),
                })
                .collect();
            crate::job::chunks(&mut jobs, 1, |chunk| detail::scatter(chunk, weights));
            for (job, &(tile, patch)) in jobs.into_iter().zip(tiles) {
                let out = job.result;
                vector::assign_copy::<16, _>(patch.add(DO_PATCH_DETAIL_INSTANCES), &out.instances);
                vector::assign_copy::<64, _>(
                    patch.add(DO_PATCH_DETAIL_INSTANCE_TRANSFORMS),
                    &out.transforms,
                );
                for (field, axis) in [
                    DO_PATCH_DETAIL_INSTANCE_ORIGINS_X,
                    DO_PATCH_DETAIL_INSTANCE_ORIGINS_Y,
                    DO_PATCH_DETAIL_INSTANCE_ORIGINS_Z,
                ]
                .into_iter()
                .zip(out.origins)
                {
                    vector::assign_copy::<4, _>(patch.add(field), &axis);
                }
                if !out.transforms.is_empty() {
                    detail::lich_detail_sphere(
                        out.transforms.as_ptr(),
                        out.transforms.len(),
                        &mut *patch.add(DO_PATCH_SPHERE_CENTER).cast(),
                        &mut *patch.add(DO_PATCH_SPHERE_RADIUS).cast(),
                    );
                }
                patch.add(DO_PATCH_CALCULATED).cast::<bool>().write(true);
                // CalculatedPatch is three coordinates followed by the
                // original frame timestamp, independent of completion time.
                let mut record = Calculated {
                    cell: tile,
                    time: crate::internal::timer::GAME.time.get(),
                };
                let mut result: [usize; 2] = [0; 2];
                ffi::sherwood_v3_table_insert(
                    result.as_mut_ptr().cast(),
                    surface.add(DETAIL_OBJECT_SURFACE_CALCULATED_PATCHES),
                    (&raw mut record).cast(),
                );
            }
        }
    }
}

pub(super) unsafe fn draw(
    surface: Ptr,
    transform: Ptr,
    model: Ptr,
    eye: Ptr,
    camera: Ptr,
    view: Ptr,
) {
    let mut visible = SCRATCH.take();
    unsafe {
        let bounds = view.add(DETAIL_VIEW_BOUNDS).cast::<[i32; 6]>().read();
        let dirty = crate::globals::DETAIL_OBJECTS_REDUCED_DIRTY.get();
        let table = surface.add(DETAIL_OBJECT_SURFACE_PATCHES);
        (*lifetime::window(surface)).visit(bounds, |cell| {
            let Some(pair) = Kind::patch(table, cell) else {
                return false;
            };
            let patch = pair.add(PAIR_SECOND);
            if dirty || !patch.add(DO_PATCH_CALCULATED).cast::<bool>().read() {
                visible.missing.push((cell, patch));
            }
            visible.patches.push(patch);
            true
        });
        build(surface, transform, model, &visible.missing);
        let instances = surface.add(DETAIL_OBJECT_SURFACE_DRAW_DETAIL_INSTANCES);
        let transforms = surface.add(DETAIL_OBJECT_SURFACE_DRAW_DETAIL_INSTANCE_TRANSFORMS);
        let radius = model.add(MODEL_BOUNDING_SPHERE_RADIUS).cast::<f32>().read();
        let cull = view.add(DETAIL_VIEW_CULL).cast::<f32>().read();
        for &patch in &visible.patches {
            let items = view::elements::<16>(patch.add(DO_PATCH_DETAIL_INSTANCES));
            if items.is_empty() {
                continue;
            }
            let center = patch.add(DO_PATCH_SPHERE_CENTER);
            let size = patch.add(DO_PATCH_SPHERE_RADIUS).cast::<f32>().read();
            let range = ffi::anonymous_namespace_lich_detail_range(&*view.cast(), &*eye.cast(), &*center.cast(), size);
            if range == 0 {
                continue;
            }
            let state = range.min(ffi::camera_check_sphere_in_frustum(
                camera,
                view::Components::<3>::load(center),
                size,
            ));
            if state == 0 {
                continue;
            }
            let matrices = view::elements::<64>(patch.add(DO_PATCH_DETAIL_INSTANCE_TRANSFORMS));
            let mask = if state == 1 {
                let coord = |field| view::elements::<4>(patch.add(field)).first;
                visible.mask.resize(items.len() as usize, 0);
                ffi::camera_check_spheres_in_frustum(
                    camera,
                    items.len() as i32,
                    coord(DO_PATCH_DETAIL_INSTANCE_ORIGINS_X),
                    coord(DO_PATCH_DETAIL_INSTANCE_ORIGINS_Y),
                    coord(DO_PATCH_DETAIL_INSTANCE_ORIGINS_Z),
                    radius,
                    cull,
                    visible.mask.as_mut_ptr().cast(),
                );
                Some(visible.mask.as_slice())
            } else {
                None
            };
            vector::append_visible(instances, transforms, items, matrices, mask);
        }
    }
    visible.patches.clear();
    visible.missing.clear();
    SCRATCH.set(visible);
}

#[test]
fn sparse_window_preserves_order_across_movement_and_reattachment() {
    let mut window = Window::default();
    let bounds = [-2, 2, -1, 1, 0, 8];
    let mut probes = 0;
    let mut expected = Vec::new();
    window.visit(bounds, |cell| {
        probes += 1;
        let inside = cell[1] == cell[0] + cell[2];
        if inside {
            expected.push(cell);
        }
        inside
    });
    assert_eq!(probes, 135);
    let mut hits = Vec::new();
    window.visit(bounds, |cell| {
        hits.push(cell);
        true
    });
    assert_eq!(hits, expected);
    window.invalidate();
    window.visit(bounds, |_| false);
    window.visit(bounds, |_| panic!("empty window"));
    window.visit([1, 1, 2, 2, 3, 3], |_| true);
    assert_eq!(window.cells, [[1, 2, 3]]);
}
