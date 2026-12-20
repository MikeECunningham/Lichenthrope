//! Graphics/Vulkan/vk_draw from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/vk_draw.rs"]
mod ffi;
use super::{vk_backend as backend, vk_programs::Info};
mod descriptors;
mod submit;
pub(crate) use submit::{Draw, State, vk_draw_draw};

use super::vk_gl as gpu;
mod fallback;
pub(crate) use fallback::vk_draw_set_uniform_buffer;
#[inline]
fn buffer_handle(id: u32) -> ash::vk::Buffer {
    gpu::lookup(id).map(|(b, _)| b).unwrap_or_default()
}
mod pass;
pub(crate) use pass::{
    Attachment, Target, attached, end as end_pass, vk_draw_blit, vk_draw_clear, vk_draw_present,
    vk_draw_read_pixels, vk_draw_set_draw_count, vk_draw_set_target,
};

mod input;
use crate::{Ptr, Storage, c_text, copy_bytes};
pub(crate) use input::{VertexInput, vk_draw_clear_vertex_input, vk_draw_set_vertex_input};
pub(crate) use pipeline::Attribute;

const GRAPHICS_CONFIG: usize = 100;
const STATS_DRAWS: usize = 0;
const STATS_PIPELINES: usize = 8;
const STATS_PASSES: usize = 16;
const STATS_SKIPPED: usize = 24;
const ERROR: u32 = 16u32;
const VK_BLEND_FACTOR_ZERO: u32 = 0u32;
const VK_BLEND_FACTOR_ONE: u32 = 1u32;
const VK_BLEND_FACTOR_SRC_COLOR: u32 = 2u32;
const VK_BLEND_FACTOR_ONE_MINUS_SRC_COLOR: u32 = 3u32;
const VK_BLEND_FACTOR_DST_COLOR: u32 = 4u32;
const VK_BLEND_FACTOR_ONE_MINUS_DST_COLOR: u32 = 5u32;
const VK_BLEND_FACTOR_SRC_ALPHA: u32 = 6u32;
const VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA: u32 = 7u32;
const VK_BLEND_FACTOR_DST_ALPHA: u32 = 8u32;
const VK_BLEND_FACTOR_ONE_MINUS_DST_ALPHA: u32 = 9u32;
const VK_BLEND_FACTOR_CONSTANT_COLOR: u32 = 10u32;
const VK_BLEND_FACTOR_ONE_MINUS_CONSTANT_COLOR: u32 = 11u32;
const VK_BLEND_FACTOR_CONSTANT_ALPHA: u32 = 12u32;
const VK_BLEND_FACTOR_ONE_MINUS_CONSTANT_ALPHA: u32 = 13u32;
const VK_BLEND_FACTOR_SRC_ALPHA_SATURATE: u32 = 14u32;
const VK_COMPARE_OP_NEVER: u32 = 0u32;
const VK_COMPARE_OP_LESS: u32 = 1u32;
const VK_COMPARE_OP_EQUAL: u32 = 2u32;
const VK_COMPARE_OP_LESS_OR_EQUAL: u32 = 3u32;
const VK_COMPARE_OP_GREATER: u32 = 4u32;
const VK_COMPARE_OP_NOT_EQUAL: u32 = 5u32;
const VK_COMPARE_OP_GREATER_OR_EQUAL: u32 = 6u32;
const VK_COMPARE_OP_ALWAYS: u32 = 7u32;
const VK_PRIMITIVE_TOPOLOGY_POINT_LIST: u32 = 0u32;
const VK_PRIMITIVE_TOPOLOGY_LINE_LIST: u32 = 1u32;
const VK_PRIMITIVE_TOPOLOGY_LINE_STRIP: u32 = 2u32;
const VK_PRIMITIVE_TOPOLOGY_TRIANGLE_STRIP: u32 = 4u32;
const VK_PRIMITIVE_TOPOLOGY_TRIANGLE_FAN: u32 = 5u32;
const VK_PRIMITIVE_TOPOLOGY_PATCH_LIST: u32 = 10u32;
const VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST: u32 = 3u32;
const INFO: u32 = 4u32;
const SDL_THREAD_PRIORITY_LOW: u32 = 0u32;
const K_UNIT_BUFFER: u32 = 4u32;
const K_UNIT2_D: u32 = 0u32;
const K_UNIT_CUBE: u32 = 1u32;
const K_UNIT2_D_ARRAY: u32 = 2u32;
const K_UNIT3_D: u32 = 3u32;
const K_UNIT_CUBE_ARRAY: u32 = 6u32;
const K_UNIT2_D_MULTISAMPLE: u32 = 5u32;
const VK_POLYGON_MODE_LINE: u32 = 1u32;

// VkDraw::(anonymous namespace)::LogOnce
fn warning(message: &str) {
    thread_local! {
        static SEEN: std::cell::RefCell<std::collections::BTreeSet<String>>= const{std::cell::RefCell::new(std::collections::BTreeSet::new())};
    }
    if SEEN.with_borrow_mut(|seen| !seen.contains(message) && seen.insert(message.to_owned())) {
        crate::logging::Line::new(ERROR, b"__", b"vk_draw.rs", line!() as i32)
            .bytes(b"Vulkan draws: ")
            .bytes(message.as_bytes())
            .newline();
    }
}
pub(crate) unsafe fn vk_draw_anonymous_namespace_log_once(what: Ptr) {
    warning(&String::from_utf8_lossy(unsafe {
        crate::text::bytes(what)
    }))
}

// VkDraw::(anonymous namespace)::BlendFactor
pub(crate) unsafe extern "C" fn vk_draw_anonymous_namespace_blend_factor(f: u32) -> u32 {
    {
        {
            match f {
                key if key == (0i32 as u32) => VK_BLEND_FACTOR_ZERO,
                key if key == (1i32 as u32) => VK_BLEND_FACTOR_ONE,
                key if key == (768i32 as u32) => VK_BLEND_FACTOR_SRC_COLOR,
                key if key == (769i32 as u32) => VK_BLEND_FACTOR_ONE_MINUS_SRC_COLOR,
                key if key == (774i32 as u32) => VK_BLEND_FACTOR_DST_COLOR,
                key if key == (775i32 as u32) => VK_BLEND_FACTOR_ONE_MINUS_DST_COLOR,
                key if key == (770i32 as u32) => VK_BLEND_FACTOR_SRC_ALPHA,
                key if key == (771i32 as u32) => VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA,
                key if key == (772i32 as u32) => VK_BLEND_FACTOR_DST_ALPHA,
                key if key == (773i32 as u32) => VK_BLEND_FACTOR_ONE_MINUS_DST_ALPHA,
                key if key == (32769i32 as u32) => VK_BLEND_FACTOR_CONSTANT_COLOR,
                key if key == (32770i32 as u32) => VK_BLEND_FACTOR_ONE_MINUS_CONSTANT_COLOR,
                key if key == (32771i32 as u32) => VK_BLEND_FACTOR_CONSTANT_ALPHA,
                key if key == (32772i32 as u32) => VK_BLEND_FACTOR_ONE_MINUS_CONSTANT_ALPHA,
                key if key == (776i32 as u32) => VK_BLEND_FACTOR_SRC_ALPHA_SATURATE,
                _ => VK_BLEND_FACTOR_ONE,
            }
        }
    }
}

// VkDraw::(anonymous namespace)::CompareOp
pub(crate) unsafe extern "C" fn vk_draw_anonymous_namespace_compare_op(f: u32) -> u32 {
    {
        {
            match f {
                key if key == (512i32 as u32) => VK_COMPARE_OP_NEVER,
                key if key == (513i32 as u32) => VK_COMPARE_OP_LESS,
                key if key == (514i32 as u32) => VK_COMPARE_OP_EQUAL,
                key if key == (515i32 as u32) => VK_COMPARE_OP_LESS_OR_EQUAL,
                key if key == (516i32 as u32) => VK_COMPARE_OP_GREATER,
                key if key == (517i32 as u32) => VK_COMPARE_OP_NOT_EQUAL,
                key if key == (518i32 as u32) => VK_COMPARE_OP_GREATER_OR_EQUAL,
                _ => VK_COMPARE_OP_ALWAYS,
            }
        }
    }
}

// VkDraw::(anonymous namespace)::Topology
pub(crate) unsafe extern "C" fn vk_draw_anonymous_namespace_topology(mode: u32) -> u32 {
    unsafe {
        {
            match mode {
                key if key == (0i32 as u32) => VK_PRIMITIVE_TOPOLOGY_POINT_LIST,
                key if key == (1i32 as u32) => VK_PRIMITIVE_TOPOLOGY_LINE_LIST,
                key if key == (3i32 as u32) => VK_PRIMITIVE_TOPOLOGY_LINE_STRIP,
                key if key == (2i32 as u32) => {
                    {
                        let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::vk_draw_anonymous_namespace_log_once(tmp.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                c_text(c"GL_LINE_LOOP drawn as a strip (its closing line missing)"),
                            );
                        }));
                    }
                    VK_PRIMITIVE_TOPOLOGY_LINE_STRIP
                }
                key if key == (5i32 as u32) => VK_PRIMITIVE_TOPOLOGY_TRIANGLE_STRIP,
                key if key == (6i32 as u32) => VK_PRIMITIVE_TOPOLOGY_TRIANGLE_FAN,
                key if key == (14i32 as u32) => VK_PRIMITIVE_TOPOLOGY_PATCH_LIST,
                _ => VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST,
            }
        }
    }
}

// VkDraw::(anonymous namespace)::ShaderCacheDir
unsafe fn vk_draw_anonymous_namespace_shader_cache_dir(output: Ptr) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::std_add(
                output,
                tmp.create(|dst| {
                    ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                }),
                c_text(c"Data/VulkanShaders/"),
            );
            output
        }
    }
}

/// Resolve the two pipeline lists once for this rendering device. The SDK
/// intentionally keeps them for the full process, including scene changes.
unsafe fn pipeline_library() -> &'static library::Library {
    static LIBRARY: std::sync::OnceLock<library::Library> = std::sync::OnceLock::new();
    LIBRARY.get_or_init(|| unsafe {
        let archive = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let shipped = archive.create(|dst| {
            ffi::vk_compile_shipped_dir(dst);
        });
        let cache = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let local = cache.create(|dst| {
            vk_draw_anonymous_namespace_shader_cache_dir(dst);
        });
        library::Library::open(crate::text::bytes(shipped), crate::text::bytes(local))
    })
}

pub(crate) unsafe fn program_list() -> Vec<(Vec<u8>, u32)> {
    unsafe {
        let samples =
            ffi::graphics_config_fsaa_samples(ffi::graphics_instance().add(GRAPHICS_CONFIG));
        library::programs(pipeline_library().snapshot(), samples)
    }
}

// VkDraw::(anonymous namespace)::Record
unsafe fn record(key_value: &pipeline::Key, prog: &Info, input: &VertexInput) {
    unsafe {
        let fsaa = ffi::graphics_config_fsaa_samples(ffi::graphics_instance().add(GRAPHICS_CONFIG));
        if !pipeline_library().remember(|| {
            pipeline::encode(
                &prog.name,
                prog.flags,
                key_value,
                input.attributes.iter().copied(),
                &input.divisors,
                fsaa,
            )
        }) {
            let warning = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::vk_draw_anonymous_namespace_log_once(warning.create(|dst| {
                ffi::init_basic_string(
                    dst,
                    c_text(c"more pipelines than are recorded (the rest aren't made ahead)"),
                );
            }));
        }
    }
}

/// A cache key is a value. Program and layout identities already include
/// instancing and all fixed vertex formats. Dynamic strides are set at bind.
unsafe fn draw_key(
    program: &Info,
    state: &State,
    topology: u32,
    surface: pass::Surface,
    vertex: u64,
) -> pipeline::Key {
    unsafe {
        let mut key = pipeline::Key {
            program: program.program.id,
            vertex,
            num_color: surface.count as u32,
            samples: surface.samples,
            color_formats: surface.formats,
            depth_format: surface.depth,
            topology: factory::topology_class(topology).as_raw() as u32,
            ..Default::default()
        };
        if state.wireframe
            && backend::with_device(|_, _, features| features.fill_mode_non_solid != 0)
        {
            key.polygon_mode = VK_POLYGON_MODE_LINE;
        }
        if state.blend {
            let factor = |value| vk_draw_anonymous_namespace_blend_factor(value);
            key.blend = 1
                | (factor(state.blend_src) << 4)
                | (factor(state.blend_dst) << 12)
                | (factor(state.blend_alpha_src) << 20);
            key.blend_alpha_dst = factor(state.blend_alpha_dst);
        }
        let written = surface.written().min(program.outputs as usize);
        let mask = u32::from(state.color_mask & 15);
        for i in 0..written {
            key.write_masks |= mask << (i * 4);
        }
        key.alpha_to_coverage = u32::from(key.samples > 1 && state.alpha_to_coverage);
        key
    }
}

mod bake;
mod cache;
mod factory;
mod library;
mod pipeline;

pub(super) unsafe fn stop_warm() {
    unsafe {
        bake::stop();
    }
}

// VkDraw::(anonymous namespace)::ResetForShutdown
pub(crate) unsafe extern "C" fn vk_draw_anonymous_namespace_reset_for_shutdown() {
    unsafe {
        bake::shutdown();
        pass::reset();
        fallback::reset();
        vk_draw_clear_vertex_input();
        cache::shutdown();
    }
}

pub(crate) use bake::level as vk_draw_precreate_pipelines;
pub(crate) use bake::start as vk_draw_start_warm_up;

// VkDraw::WarmUpProgress
pub(crate) unsafe extern "C" fn vk_draw_warm_up_progress(done: Ptr, total: Ptr) -> bool {
    unsafe {
        let progress = bake::progress();
        if progress.is_none() && bake::complete() {
            return false;
        }
        let (made, count) = progress.unwrap_or_default();
        *done.cast::<u64>() = made;
        *total.cast::<u64>() = count;
        true
    }
}

// VkDraw::DrainWarmUp
pub(crate) unsafe extern "C" fn vk_draw_drain_warm_up() {
    unsafe {
        bake::drain();
        if bake::progress().is_some_and(|(made, total)| made == total) {
            bake::stop();
            cache::save();
            {
                crate::logging::Line::new(INFO, b"__", b"vk_draw.cpp", 1419)
                    .bytes(b"Vulkan: pipeline warm-up done (")
                    .number(cache::count())
                    .bytes(b" pipelines)")
                    .newline();
            }
        }
    }
}

// VkDraw::GetStats
pub(crate) unsafe extern "C" fn vk_draw_get_stats(output: Ptr) -> Ptr {
    unsafe {
        let s_storage = std::pin::pin!(Storage::<32>::new(None));
        let s = s_storage.create(|dst| {
            ffi::init_stats(dst);
        });
        *s.add(STATS_DRAWS).cast::<u64>() = *ffi::global_draws().cast::<u64>();
        *s.add(STATS_PIPELINES).cast::<u64>() = cache::count();
        *s.add(STATS_PASSES).cast::<u64>() = *ffi::global_passes().cast::<u64>();
        *s.add(STATS_SKIPPED).cast::<u64>() = *ffi::global_skipped().cast::<u64>();
        copy_bytes(s, output, 32);
        output
    }
}
