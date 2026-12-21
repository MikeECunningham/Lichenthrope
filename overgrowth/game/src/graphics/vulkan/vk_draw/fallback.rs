// Copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! Persistent descriptor stand-ins. Vulkan requires a valid descriptor
//! even for an unbound GL unit. The resource tables own these names.
use super::super::vk_gl as gpu;
use crate::graphics::drivers::api as gl;
use std::cell::Cell;

#[derive(Default, Clone, Copy)]
pub(super) struct Slots {
    pub flat: u32,
    pub cube: u32,
    pub array: u32,
    pub volume: u32,
    pub cube_array: u32,
    pub depth: u32,
    pub sampler: u32,
    pub compare: u32,
    pub float: u32,
    pub integer: u32,
    pub vertex: u32,
    pub uniform: u32,
}

#[derive(Default, Clone, Copy)]
pub(super) struct Uniform {
    pub name: u32,
    pub offset: u64,
    pub range: u64,
}

thread_local! {
    static SLOTS: Cell<Option<Slots>>= const{Cell::new(None)};
    static UNIFORMS: [Cell<Uniform>;8]=Default::default();
}

fn name(target: u32) -> u32 {
    let id = gpu::vkgl_create_texture(target);
    id
}

fn black(target: u32, layers: i32) -> u32 {
    let id = name(target);
    if matches!(target, gl::TEXTURE_2D | gl::TEXTURE_CUBE_MAP) {
        gpu::vkgl_texture_storage2_d(id, 1, gl::RGBA8, 1, 1);
    } else {
        gpu::vkgl_texture_storage3_d(id, 1, gl::RGBA8, 1, 1, layers);
    }
    if target != gl::TEXTURE_CUBE_MAP_ARRAY {
        let mut color = [0u8, 0, 0, 255];
        for layer in 0..layers {
            unsafe {
                gpu::vkgl_texture_sub_image3_d(
                    id,
                    0,
                    0,
                    0,
                    layer,
                    1,
                    1,
                    1,
                    gl::RGBA,
                    gl::UNSIGNED_BYTE,
                    color.as_mut_ptr(),
                );
            }
        }
    }
    id
}
fn sampler(compare: bool) -> u32 {
    let id = gpu::vkgl_create_sampler();
    for key in [gl::TEXTURE_MIN_FILTER, gl::TEXTURE_MAG_FILTER] {
        gpu::vkgl_sampler_parameteri(id, key, gl::NEAREST as i32);
    }
    if compare {
        gpu::vkgl_sampler_parameteri(
            id,
            gl::TEXTURE_COMPARE_MODE,
            gl::COMPARE_REF_TO_TEXTURE as i32,
        );
    }
    id
}
fn buffer(data: &[u8]) -> u32 {
    let id = gpu::vkgl_create_buffer();
    unsafe {
        gpu::vkgl_named_buffer_storage(id, data.len() as i64, data.as_ptr().cast_mut(), 0);
    }
    id
}
fn create() -> Slots {
    let flat = black(gl::TEXTURE_2D, 1);
    let cube = black(gl::TEXTURE_CUBE_MAP, 6);
    let array = black(gl::TEXTURE_2D_ARRAY, 1);
    let volume = black(gl::TEXTURE_3D, 1);
    let cube_array = black(gl::TEXTURE_CUBE_MAP_ARRAY, 6);
    let depth = name(gl::TEXTURE_2D);
    gpu::vkgl_texture_storage2_d(depth, 1, gl::DEPTH_COMPONENT32F, 1, 1);
    let normal = sampler(false);
    let compare = sampler(true);
    let texels = buffer(&[0; 16]);
    let float = name(gl::TEXTURE_BUFFER);
    gpu::vkgl_texture_buffer(float, gl::RGBA32F, texels);
    let integer = name(gl::TEXTURE_BUFFER);
    gpu::vkgl_texture_buffer(integer, gl::R32UI, texels);
    let vertex = buffer(bytemuck::bytes_of(&[0f32, 0., 0., 1.]));
    let uniform = buffer(&[0; 65536]);
    Slots {
        flat,
        cube,
        array,
        volume,
        cube_array,
        depth,
        sampler: normal,
        compare,
        float,
        integer,
        vertex,
        uniform,
    }
}
pub(super) fn get() -> Slots {
    SLOTS.get().unwrap_or_else(|| {
        let slots = create();
        SLOTS.set(Some(slots));
        slots
    })
}
pub(super) fn reset() {
    SLOTS.set(None);
    UNIFORMS.with(|all| {
        for slot in all {
            slot.set(Uniform::default());
        }
    });
}
pub(super) fn uniform(binding: u32) -> Uniform {
    UNIFORMS.with(|all| all.get(binding as usize).unwrap_or(&all[0]).get())
}
pub(crate) fn vk_draw_set_uniform_buffer(binding: u32, name: u32, offset: u64, range: u64) {
    #[cfg(windows)]
    if crate::globals::direct3d() {
        return super::super::dx::dx_uniform(binding, name, offset as usize, range as usize);
    }
    UNIFORMS.with(|all| {
        if let Some(slot) = all.get(binding as usize) {
            slot.set(Uniform {
                name,
                offset,
                range,
            });
        }
    });
}
