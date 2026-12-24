// SPDX-License-Identifier: Apache-2.0
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
//! A draw owns the pointer array and dispatches material/plant passes in the
//! same order as the original renderer. No pointers escape across frames.
use super::{super::*, DrawList, gather};

struct Pass {
    matrix: Ptr,
    previous: Ptr,
    shadows: Ptr,
    position: Ptr,
    kind: u32,
}

impl Pass {
    /// Engine draw routines only borrow this array for the duration of a call.
    unsafe fn issue(&self, list: &mut DrawList, details: bool, color: bool) {
        unsafe {
            let _static = color.then(|| crate::graphics::frame_timers::gpu_zone(c"Static meshes"));
            let mut materials = crate::objects::envobject::instances::Pass::default();
            materials.uploads = std::mem::take(&mut list.uploads);
            materials.uploads.begin(list.prepass.is_some());
            for batch in list.batches() {
                ffi::env_object_draw_instances(
                    &mut materials,
                    batch,
                    self.matrix,
                    self.previous,
                    self.shadows,
                    self.position,
                    self.kind,
                );
            }
            list.uploads = std::mem::take(&mut materials.uploads);
            ffi::env_object_after_draw_instances();
            drop(_static);
            if details {
                let _detail =
                    color.then(|| crate::graphics::frame_timers::gpu_zone(c"Detail objects"));
                for batch in list.batches() {
                    let owner = *batch.last().unwrap();
                    if ffi::env_object_has_detail_object_surfaces(owner) {
                        ffi::env_object_draw_detail_object_instances(
                            owner,
                            batch.as_ptr().cast_mut().cast(),
                            batch.len() as i32,
                            self.kind,
                        );
                    }
                }
            }
        }
    }

    unsafe fn collision(&self, graphics: Ptr, list: &DrawList) {
        unsafe {
            let mut materials = crate::objects::envobject::instances::Pass::default();
            for batch in list.batches() {
                let owner = *batch.last().unwrap();
                let file = ffi::asset_ref_get(owner.add(ENV_OBJECT_OFR));
                if file.add(OBJECT_FILE_BUSH_COLLISION).cast::<bool>().read() {
                    let plant = ffi::unique_ptr_get(owner.add(ENV_OBJECT_PLANT_COMPONENT));
                    if !plant.is_null() {
                        let hull = ffi::plant_component_get_hull_cache(plant);
                        if !hull.is_null() {
                            draw_hulls(hull, batch);
                            materials.invalidate();
                        }
                    }
                } else {
                    ffi::graphics_set_wireframe(graphics, true);
                    ffi::env_object_draw_instances(
                        &mut materials,
                        batch,
                        self.matrix,
                        self.previous,
                        self.shadows,
                        self.position,
                        K_WIREFRAME,
                    );
                    ffi::graphics_set_wireframe(graphics, false);
                }
            }
            ffi::env_object_after_draw_instances();
        }
    }
}

unsafe fn draw_hulls(hull: Ptr, batch: &[Ptr]) {
    unsafe {
        let vertices = view::elements::<12>(hull.add(HULL_CACHE_VERTS)).read_slice::<[f32; 3]>();
        let indices = view::elements::<4>(hull.add(HULL_CACHE_FACES)).read_slice::<i32>();
        let mut green = [0f32, 1., 0., 1.];
        for &obj in batch {
            let transform = ffi::object_get_transform(obj);
            for tri in indices.chunks_exact(3) {
                let mut points = [[0f32; 3]; 3];
                if tri.iter().any(|&i| i as usize >= vertices.len()) {
                    continue;
                }
                for (&i, point) in tri.iter().zip(&mut points) {
                    *point = ffi::mat4_star_2(
                        transform,
                        vertices[i as usize].as_ptr().cast_mut().cast(),
                    )
                    .0;
                }
                for i in 0..3 {
                    ffi::debug_draw_add_line(
                        ffi::debug_draw_instance(),
                        points[i].as_mut_ptr().cast(),
                        points[(i + 1) % 3].as_mut_ptr().cast(),
                        green.as_mut_ptr().cast(),
                        DELETE_ON_DRAW,
                    );
                }
            }
        }
    }
}

pub(in crate::main::scenegraph) unsafe fn color(
    scene: Ptr,
    camera: Ptr,
    graphics: Ptr,
    matrix: Ptr,
    previous: Ptr,
    shadows: Ptr,
    position: Ptr,
) {
    unsafe {
        let pass = Pass {
            matrix,
            previous,
            shadows,
            position,
            kind: K_FULL_DRAW,
        };
        let planes = crate::graphics::camera::frustum(camera);
        let mut list = if ffi::nav_mesh_renderer_is_collision_mesh_visible(
            scene.add(SCENE_GRAPH_NAV_MESH_RENDERER),
        ) {
            DrawList::default()
        } else {
            gather::visible(
                scene,
                &planes,
                position.cast::<[f32; 3]>().read(),
                K_FULL_DRAW,
            )
        };
        pass.issue(&mut list, true, true);
        if crate::globals::DRAW_COLLISION.get() {
            pass.collision(graphics, &list);
        }
        list.recycle();
    }
}

pub(in crate::main::scenegraph) unsafe fn depth(
    scene: Ptr,
    planes: Ptr,
    count: i32,
    matrix: Ptr,
    kind: u32,
) {
    unsafe {
        let mut center = ffi::camera_get_pos(ffi::active_cameras_get()).0;
        let pass = Pass {
            matrix,
            previous: matrix,
            shadows: NULL,
            position: center.as_mut_ptr().cast(),
            kind,
        };
        let planes = if count > 0 {
            std::slice::from_raw_parts(planes.cast::<[f32; 4]>(), count as usize)
        } else {
            &[]
        };
        let mut list = gather::visible(scene, planes, center, kind);
        pass.issue(
            &mut list,
            kind != K_DRAW_DEPTH_ONLY || ffi::raytrace_grass_in_prepass(),
            false,
        );
        list.recycle();
    }
}
