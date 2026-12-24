// SPDX-License-Identifier: Apache-2.0
//! Scene reads and GPU submission on the context thread. Packing, field
//! offsets and the pass-local shader cache live in the safe instances module.
use super::{
    instances::{self, Layout, Pass, Surface},
    *,
};
use crate::{
    graphics::{graphics::bind_uniform, transform, vboringcontainer},
    movement::{Quaternion, Vec3},
};

// SAFETY for this module: callers hold a live draw batch, model, object
// file and GL/Vulkan context until submit returns. Scene objects are
// addressed individually, never by treating their storage as a Rust slice.
unsafe fn rotation(object: Ptr, plant: Ptr, radius: f32) -> [f32; 4] {
    unsafe {
        let base = ffi::object_get_rotation(object).cast::<Quaternion>().read();
        let q = if !plant.is_null() && ffi::plant_component_is_active(plant) {
            let mut wind = Quaternion {
                axis: Vec3(0., 0., 0.),
                w: 1.,
            };
            ffi::plant_component_get_quaternion((&raw mut wind).cast(), plant, radius);
            crate::quaternions::lich_q_product(&wind, &base, true)
        } else {
            base
        };
        [q.axis.0, q.axis.1, q.axis.2, q.w]
    }
}

unsafe fn legacy_matrix(object: Ptr, plant: Ptr, radius: f32) -> [f32; 16] {
    unsafe {
        let mut matrix = object.add(OBJECT_TRANSFORM).cast::<[f32; 16]>().read();
        if plant.is_null() || !ffi::plant_component_is_active(plant) {
            return matrix;
        }
        if !ffi::plant_component_is_pivot_calculated(plant) {
            let scene = object.add(OBJECT_SCENEGRAPH).cast::<Ptr>().read();
            ffi::plant_component_set_pivot(
                plant,
                scene.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>().read(),
                object.add(ENV_OBJECT_SPHERE_CENTER),
                radius,
            );
        }
        let pivot = ffi::plant_component_get_pivot(plant).0;
        let base = [matrix[12], matrix[13], matrix[14]];
        for i in 0..3 {
            matrix[12 + i] = base[i] - pivot[i];
        }
        let mut wind = [0.; 16];
        ffi::plant_component_get_transform((&raw mut wind).cast(), plant, radius);
        let mut result = transform::multiply(&wind, &matrix);
        // Preserve the original two additions, including their rounding.
        for i in 0..3 {
            result[12 + i] = base[i] + ((pivot[i] - base[i]) + result[12 + i]);
        }
        result
    }
}

unsafe fn collision_texture(object: Ptr, model: Ptr, textures: Ptr) {
    unsafe {
        let handle = object.add(ENV_OBJECT_NORMAL_OVERRIDE_BUFFER);
        let dirty = object
            .add(ENV_OBJECT_NORMAL_OVERRIDE_BUFFER_DIRTY)
            .cast::<bool>();
        if dirty.read() {
            // Updating can resize the normals. Allocate from the completed
            // list, never from a previous model's face count.
            ffi::update_normal_override(object, model);
            let normals = view::elements::<12>(object.add(ENV_OBJECT_NORMAL_OVERRIDE));
            if normals.is_empty() {
                return;
            }
            let size = normals.len() * 12;
            if !ffi::texture_ref_valid(handle) {
                let temp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::texture_ref_assign(
                    handle,
                    temp.create(|out| {
                        ffi::textures_make_buffer_texture(out, textures, size, 34837);
                    }),
                );
            }
            let _zone = crate::graphics::frame_timers::zone(c"UpdateNormalOverride buffer texture");
            ffi::textures_update_buffer_texture(textures, handle, size, normals.first);
            dirty.write(false);
        }
        ffi::textures_bind_texture_2(textures, handle, 15);
    }
}

pub(super) unsafe fn submit(
    pass: &mut Pass,
    objects: &[Ptr],
    model: Ptr,
    graphics: Ptr,
    textures: Ptr,
    shaders: Ptr,
    shader: i32,
    limit: usize,
    modern: bool,
    tessellate: bool,
    draw_type: u32,
) {
    unsafe {
        let Some(&owner) = objects.last() else { return };
        let attributes = modern
            && crate::globals::ATTRIB_ENVOBJ_INSTANCING_SUPPORT.get()
            && crate::globals::ATTRIB_ENVOBJ_INSTANCING_ENABLED.get();
        let (layout, max_count) = if attributes {
            (Layout::Attributes, limit)
        } else {
            let index = ffi::shaders_get_ubo_bind_index(shaders, shader, c"InstanceInfo");
            if index < 0 {
                return;
            }
            let bytes = ffi::shaders_return_shader_block_size(shaders, index, shader);
            let layout = if modern {
                Layout::Uniform
            } else {
                Layout::Legacy
            };
            (layout, layout.limit(limit, bytes.max(0) as usize))
        };
        if max_count == 0 {
            return;
        }
        let collision = crate::globals::DRAW_COLLISION.get();
        let ofr = ffi::asset_ref_get(owner.add(ENV_OBJECT_OFR));
        let scales = view::elements::<4>(ofr.add(OBJECT_FILE_M_DETAIL_MAP_SCALE));
        let attached = !owner
            .add(ENV_OBJECT_ATTACHED)
            .cast::<Ptr>()
            .read()
            .is_null();
        let density = model.add(MODEL_TEXEL_DENSITY).cast::<f32>().read();
        let count = view::elements::<4>(model.add(MODEL_FACES)).len() as u32;
        use crate::graphics::frame_timers::batches::{self, Pass as Kind};
        let kind = if draw_type != K_FULL_DRAW {
            Kind::Depth
        } else if owner.add(OBJECT_TRANSPARENT).cast::<bool>().read() {
            Kind::Alpha
        } else {
            Kind::Opaque
        };
        for (i, group) in objects
            .chunks(if collision { 1 } else { max_count })
            .enumerate()
        {
            let key = instances::Group {
                start: group.as_ptr().addr(),
                count: group.len(),
                model: model.addr(),
                layout,
            };
            let shared = if collision {
                None
            } else {
                pass.uploads.get(key)
            };
            let binding = if let Some(binding) = shared.filter(|b| b.check.is_none()) {
                batches::reuse_upload(group.len());
                binding
            } else {
                let mut batch = pass.prepare(layout, group.len());
                for (i, &object) in group.iter().enumerate() {
                    let plant = ffi::unique_ptr_get(object.add(ENV_OBJECT_PLANT_COMPONENT));
                    let radius = object.add(ENV_OBJECT_SPHERE_RADIUS).cast::<f32>().read();
                    let scale = view::Components::<3>::load(ffi::object_get_scale(object)).0;
                    let [r, g, b] = ffi::env_object_get_display_tint(object).0;
                    let shake = if attached {
                        -1.
                    } else if plant.is_null() {
                        0.
                    } else {
                        ffi::plant_component_get_plant_shake(plant, radius)
                    };
                    use crate::math::scalar::maximum;
                    let factor = maximum(scale[0], maximum(scale[1], scale[2])) / density * 0.15;
                    let surface = Surface {
                        tint: [r, g, b, shake],
                        detail: instances::detail(
                            factor,
                            scales.iter().map(|p| p.cast::<f32>().read()),
                        ),
                    };
                    if modern {
                        let pos = view::Components::<3>::load(object.add(OBJECT_TRANSLATION)).0;
                        batch.modern(i, pos, scale, rotation(object, plant, radius), surface);
                    } else {
                        let rotation = object.add(OBJECT_ROTATION_MAT).cast::<[f32; 12]>().read();
                        batch.legacy(i, &legacy_matrix(object, plant, radius), &rotation, surface);
                    }
                    if collision {
                        collision_texture(object, model, textures);
                    }
                }
                if let Some(binding) = shared {
                    assert_eq!(
                        Some(blake3::hash(bytemuck::cast_slice(batch.data))),
                        binding.check,
                        "depth and color packed different instances"
                    );
                    batches::reuse_upload(group.len());
                    binding
                } else {
                    let uniform = batch.uniform_bytes();
                    let alignment = if uniform == 0 {
                        16
                    } else {
                        vboringcontainer::alignment()
                    };
                    let block = vboringcontainer::upload(batch.data, alignment);
                    let streams = batch.streams(block.buffer, block.offset);
                    let binding = instances::Binding {
                        buffer: block.buffer,
                        offset: block.offset,
                        uniform,
                        streams,
                        check: None,
                    };
                    if !collision {
                        pass.retain_upload(key, binding);
                    }
                    binding
                }
            };
            begin_env_object_layout(model, binding.streams, shader, graphics);
            if binding.uniform > 0 {
                bind_uniform(0, binding.buffer, binding.offset, binding.uniform);
            }
            let _zone = crate::graphics::frame_timers::zone(c"glDrawElementsInstanced");
            batches::submit(kind, i == 0, group.len(), count);
            ffi::graphics_draw_elements_instanced(
                graphics,
                if tessellate { 14 } else { 4 },
                count,
                5125,
                NULL,
                group.len() as u32,
            );
            ffi::graphics_end_vertex_layout(graphics);
        }
    }
}
