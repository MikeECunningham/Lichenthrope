// Copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! GL-style mutable resource names backed by immutable Vulkan allocations.
//! This table is local to the thread that owns the active context. Only
//! device handles and fences outlive a name, never an engine pointer.
use super::{vk_backend as backend, vk_draw, vk_formats as formats, vk_mem_alloc as mem};
use crate::{
    NULL, Ptr,
    graphics::{drivers::api as gl, state::next_render_id},
};
use ash::vk::{self, Handle};
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    rc::Rc,
};

mod buffers;
mod images;
pub(super) mod readback;
mod samplers;
mod staging;
mod transfer;
pub(crate) use buffers::*;
pub(crate) use images::*;
pub(crate) use samplers::*;
pub(crate) use transfer::*;

type Names<T> = RefCell<HashMap<u32, T>>;
thread_local! {
    static TEXTURES: Names<images::Texture> = Default::default();
    static BUFFERS: Names<buffers::Buffer> = Default::default();
    static SAMPLERS: Names<samplers::Sampler> = Default::default();
    static NEXT_WRITABLE: Cell<bool> = const {Cell::new(false)};
    static UPLOADS: Cell<(u64,u64)> = const {Cell::new((0,0))};
}

fn warn(message: &'static str) {
    thread_local! { static SEEN: RefCell<HashSet<&'static str>> = RefCell::default(); }
    if SEEN.with_borrow_mut(|set| set.insert(message)) {
        crate::logging::Line::new(8, b"__", b"vk_gl.rs", line!() as i32)
            .bytes(b"Vulkan resources: ")
            .bytes(message.as_bytes())
            .newline();
    }
}

unsafe extern "C" fn shutdown() {
    drop(TEXTURES.take());
    drop(BUFFERS.take());
    drop(SAMPLERS.take());
    staging::shutdown();
    NEXT_WRITABLE.set(false);
    UPLOADS.set((0, 0));
}

fn hook() {
    backend::hooks::register(
        backend::hooks::Owner::Textures,
        shutdown,
        Some(staging::recycle),
    );
}

fn uploaded(bytes: u64) {
    let (count, total) = UPLOADS.get();
    UPLOADS.set((count + 1, total + bytes));
}

unsafe fn create<T: 'static>(
    store: &'static std::thread::LocalKey<Names<T>>,
    count: i32,
    output: Ptr,
    make: impl Fn() -> T,
) {
    if count <= 0 || output.is_null() || !backend::ready() {
        return;
    }
    hook();
    store.with_borrow_mut(|table| {
        for i in 0..count as usize {
            let id = loop {
                let id = next_render_id();
                if let std::collections::hash_map::Entry::Vacant(v) = table.entry(id) {
                    v.insert(make());
                    break id;
                }
            };
            unsafe { output.cast::<u32>().add(i).write_unaligned(id) };
        }
    });
}

unsafe fn delete<T: 'static>(
    store: &'static std::thread::LocalKey<Names<T>>,
    count: i32,
    input: Ptr,
) {
    if count <= 0 || input.is_null() || !backend::ready() {
        return;
    }
    store.with_borrow_mut(|table| {
        for i in 0..count as usize {
            let name = unsafe { input.cast::<u32>().add(i).read_unaligned() };
            table.remove(&name);
        }
    });
}

pub(crate) fn vkgl_next_texture_writable() {
    NEXT_WRITABLE.set(true);
}

pub(crate) unsafe fn vkgl_get_stats(output: Ptr) -> Ptr {
    let mut seen = HashSet::new();
    let mut bytes = 0;
    TEXTURES.with_borrow(|map| {
        for texture in map.values() {
            if let Some(storage) = &texture.image
                && seen.insert(Rc::as_ptr(storage))
            {
                bytes += storage.bytes;
            }
        }
    });
    let (buffers, buffer_bytes) = buffers::stats();
    let samplers = SAMPLERS.with_borrow(|map| map.len());
    let (uploads, uploaded) = UPLOADS.get();
    let stats = [
        seen.len() as u64,
        bytes,
        buffers,
        buffer_bytes,
        samplers as u64,
        staging::bytes(),
        uploads,
        uploaded,
    ];
    unsafe {
        output.cast::<[u64; 8]>().write_unaligned(stats);
    }
    output
}

fn limit(pname: u32, l: &vk::PhysicalDeviceLimits) -> i32 {
    let value = match pname {
        gl::MAX_UNIFORM_BLOCK_SIZE => l.max_uniform_buffer_range,
        gl::UNIFORM_BUFFER_OFFSET_ALIGNMENT => {
            l.min_uniform_buffer_offset_alignment.min(i32::MAX as u64) as u32
        }
        gl::MAX_TEXTURE_BUFFER_SIZE => l.max_texel_buffer_elements,
        gl::MAX_TEXTURE_SIZE => l.max_image_dimension2_d,
        gl::MAX_3D_TEXTURE_SIZE => l.max_image_dimension3_d,
        gl::MAX_ARRAY_TEXTURE_LAYERS => l.max_image_array_layers,
        gl::MAX_VERTEX_ATTRIBS => l.max_vertex_input_attributes.min(32),
        gl::MAX_COMBINED_TEXTURE_IMAGE_UNITS | gl::MAX_TEXTURE_IMAGE_UNITS => {
            l.max_per_stage_descriptor_sampled_images.min(64)
        }
        gl::MAX_VERTEX_UNIFORM_COMPONENTS => l.max_uniform_buffer_range / 4,
        gl::MAX_VARYING_COMPONENTS => l.max_vertex_output_components,
        gl::MAX_SAMPLES => {
            let counts =
                (l.framebuffer_color_sample_counts & l.framebuffer_depth_sample_counts).as_raw();
            let mut n = 1;
            while n < 64 && counts & (n * 2) != 0 {
                n *= 2;
            }
            n
        }
        _ => {
            warn("unknown GL limit");
            0
        }
    };
    value.min(i32::MAX as u32) as i32
}

pub(crate) unsafe fn vkgl_get_integerv(pname: u32, data: Ptr) {
    if !data.is_null() && backend::ready() {
        unsafe {
            data.cast::<i32>()
                .write_unaligned(backend::with_device(|_, p, _| limit(pname, &p.limits)))
        };
    }
}
pub(crate) unsafe fn vkgl_get_floatv(pname: u32, data: Ptr) {
    if !data.is_null() && backend::ready() {
        let value = backend::with_device(|_, p, _| {
            if pname == gl::MAX_TEXTURE_MAX_ANISOTROPY {
                p.limits.max_sampler_anisotropy
            } else {
                limit(pname, &p.limits) as f32
            }
        });
        unsafe { data.cast::<f32>().write_unaligned(value) };
    }
}

pub(crate) fn vkgl_fence_sync(_: u32, _: u32) -> Ptr {
    if backend::ready() {
        backend::vk_backend_fence_serial() as Ptr
    } else {
        NULL
    }
}
pub(crate) fn vkgl_client_wait_sync(sync: Ptr, flags: u32, timeout: u64) -> u32 {
    let serial = sync as u64;
    if !backend::ready() {
        gl::WAIT_FAILED
    } else if serial <= backend::vk_backend_completed_serial() {
        gl::ALREADY_SIGNALED
    } else if timeout == 0 && flags & gl::SYNC_FLUSH_COMMANDS_BIT == 0 {
        gl::TIMEOUT_EXPIRED
    } else if unsafe { backend::vk_backend_wait_serial(serial, timeout) } {
        gl::CONDITION_SATISFIED
    } else {
        gl::TIMEOUT_EXPIRED
    }
}
pub(crate) fn vkgl_delete_sync(_: Ptr) {}
