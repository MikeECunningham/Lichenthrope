//! Graphics/graphics from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: graphics.cpp
//      Developer: Wolfire Games LLC
//    Modified By: Overgrowth Online (crxhvrd)
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

use crate::graphics::{drivers::gl, resources};
#[rustfmt::skip]
#[path = "bindings/graphics.rs"]
mod ffi;
use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};

const GRAPHICS_CONFIG: usize = 100;
const RENDER_TARGET_NUM_COLOR: usize = 96;
const RENDER_TARGET_COLOR: usize = 0;
const ATTACHMENT_TEX: usize = 0;
const ATTACHMENT_LEVEL: usize = 4;
const ATTACHMENT_LAYER: usize = 8;
const RENDER_TARGET_DEPTH: usize = 100;
const GRAPHICS_CLEAR_COLOR: usize = 1136;
const GRAPHICS_SHADOW_STATE: usize = 4;
const GRAPHICS_SHADOW_STATE_SCISSOR_TEST: usize = 46;
const GRAPHICS_GL_SCISSOR: usize = 1120;
const GRAPHICS_SHADOW_STATE_POLYGON_OFFSET_ENABLE: usize = 44;
const GRAPHICS_SHADOW_STATE_ALPHA_TO_COVERAGE: usize = 45;
const GRAPHICS_SHADOW_STATE_COLOR_MASK: usize = 47;
const GRAPHICS_INITIALIZED: usize = 1518;
const GRAPHICS_VIEWPORT_DIM: usize = 1088;
const VIEWPORT_DIMS_ENTRIES: usize = 0;
const GRAPHICS_VIEWPORT_DIMS_STACK: usize = 1008;
const GRAPHICS_GL_VIEWPORT: usize = 1104;
const GRAPHICS_SHADOW_STATE_GL_STATE: usize = 8;
const GL_STATE_BLEND: usize = 2;
const GL_STATE_DEPTH_TEST: usize = 0;
const GL_STATE_CULL_FACE: usize = 1;
const GL_STATE_DEPTH_WRITE: usize = 3;
const GL_STATE_BLEND_SRC: usize = 4;
const GL_STATE_BLEND_DST: usize = 8;
const GL_STATE_BLEND_ALPHA_SRC: usize = 16;
const GL_STATE_BLEND_ALPHA_DST: usize = 12;
const RENDER_TARGET_KEY_NAMES: usize = 0;
const RENDER_TARGET_KEY_LEVELS: usize = 36;
const RENDER_TARGET_KEY_LAYERS: usize = 72;
const GRAPHICS_RENDER_TARGETS: usize = 1776;
const CACHED_FRAMEBUFFER_KEY: usize = 0;
const CACHED_FRAMEBUFFER_FBO: usize = 108;
const CACHED_FRAMEBUFFER_DRAW_COUNT: usize = 112;
const GRAPHICS_CURRENT_TARGET: usize = 1600;
const GRAPHICS_CURRENT_FBO: usize = 1712;
const GRAPHICS_CURRENT_DRAW_COUNT: usize = 1716;
const RENDER_TARGET_STATE_TARGET: usize = 0;
const RENDER_TARGET_STATE_DRAW_COUNT: usize = 112;
const GRAPHICS_RENDER_TARGET_STACK: usize = 1520;
const PIXEL_RECT_X: usize = 0;
const PIXEL_RECT_Y: usize = 4;
const PIXEL_RECT_W: usize = 8;
const PIXEL_RECT_H: usize = 12;
const UNIFORM_RING_BUFFER_GL_ID: usize = 4;
const UNIFORM_RING_BUFFER_OFFSET: usize = 8;
const UNIFORM_RING_BUFFER_NEXT_OFFSET: usize = 12;
const ALLOCATION_PTR: usize = 8;
const ALLOCATION_BUFFER: usize = 0;
const ALLOCATION_OFFSET: usize = 4;
const GRAPHICS_MAX_UNIFORM_BLOCK_SIZE: usize = 1740;
const GRAPHICS_MAX_TEXTURE_BUFFER_SIZE: usize = 1744;
const GRAPHICS_WIREFRAME: usize = 1736;
const GRAPHICS_POINT_SIZE: usize = 1732;
const SDL_ASSERT_DATA_ALWAYS_IGNORE: usize = 0;
const SDL_ASSERT_DATA_TRIGGER_COUNT: usize = 4;
const SDL_ASSERT_DATA_CONDITION: usize = 8;
const SDL_ASSERT_DATA_FILENAME: usize = 16;
const SDL_ASSERT_DATA_LINENUM: usize = 24;
const SDL_ASSERT_DATA_FUNCTION: usize = 32;
const SDL_ASSERT_DATA_NEXT: usize = 40;
const GRAPHICS_VBO_ARRAY_BOUND: usize = 1152;
const GRAPHICS_VBO_ELEMENT_BOUND: usize = 1156;
const GRAPHICS_VERTEX_LAYOUT_BOUND: usize = 1800;
const GRAPHICS_SCENE_DIMS: usize = 1440;
const GRAPHICS_WINDOW_DIMS: usize = 1748;
const GRAPHICS_SCREENSHOT_MODE: usize = 292;
const GRAPHICS_QUEUED_SCREENSHOT_PATH: usize = 256;
const GRAPHICS_QUEUED_SCREENSHOT: usize = 248;
const GRAPHICS_PRE_SCREENSHOT_MEDIA_MODE_STATE: usize = 288;
const GRAPHICS_SDL_WINDOW: usize = 184;
const GRAPHICS_SETTINGS_CHANGED: usize = 1519;
const GRAPHICS_SHADOW_STATE_DEPTH_FUNC_UNSET: usize = 4;
const GRAPHICS_SHADOW_STATE_DEPTH_FUNC_TYPE: usize = 0;
const GRAPHICS_GL_LIB_LOADED: usize = 0;
const GRAPHICS_GL_CONTEXT: usize = 56;
const GRAPHICS_ACTIVE_VERTEX_ATTRIB_ARRAYS: usize = 64;
const GRAPHICS_WANTED_VERTEX_ATTRIB_ARRAYS: usize = 80;
const GRAPHICS_MAX_VERTEX_ATTRIB_ARRAYS: usize = 84;
const GRAPHICS_SHADER: usize = 88;
const GRAPHICS_DEPTH_PREPASS: usize = 192;
const GRAPHICS_SHADOW_SIZE: usize = 296;
const GRAPHICS_CASCADE_SHADOW_RES: usize = 312;
const GRAPHICS_SHADOW_RES: usize = 1000;
const GRAPHICS_MULTISAMPLE_FRAMEBUFFER_EXISTS: usize = 1160;
const GRAPHICS_FRAMEBUFFER_EXISTS: usize = 1288;
const GRAPHICS_OLD_FSAA_SAMPLES: usize = 1504;
const GRAPHICS_OLD_POST_EFFECTS_ENABLE: usize = 1516;
const GRAPHICS_FIRST_LOAD: usize = 1517;
const GRAPHICS_OLD_RENDER_DIMS: usize = 1508;
const GRAPHICS_CONFIG_DYNAMIC_CHARACTER_CUBEMAP: usize = 0;
const GRAPHICS_MEDIA_MODE: usize = 52;
const GRAPHICS_SHADOW_STATE_CLIENT_STATES: usize = 28;
const GRAPHICS_SHADOW_STATE_CLIENT_ACTIVE_TEXTURES: usize = 40;
const GRAPHICS_STATIC_SHADOW_DEPTH_REF: usize = 300;
const GRAPHICS_CASCADE_SHADOW_DEPTH_REF: usize = 304;
const GRAPHICS_CASCADE_SHADOW_COLOR_REF: usize = 308;
const GRAPHICS_SCREEN_COLOR_TEX: usize = 1404;
const GRAPHICS_SCREEN_VEL_TEX: usize = 1408;
const GRAPHICS_SCREEN_DEPTH_TEX: usize = 1412;
const GRAPHICS_SCREEN_MV_TEX: usize = 1416;
const GRAPHICS_SCREEN_RR_ALBEDO_TEX: usize = 1424;
const GRAPHICS_SCREEN_RR_SPECULAR_TEX: usize = 1428;
const GRAPHICS_SCREEN_RR_NORMAL_TEX: usize = 1432;
const GRAPHICS_RR_GUIDES: usize = 1436;
const GRAPHICS_POST_COLOR_TEX: usize = 1456;
const GRAPHICS_POST_EFFECTS: usize = 196;
const POST_EFFECTS_TEMP_SCREEN_TEX: usize = 0;
const POST_EFFECTS_TONE_MAPPED_TEX: usize = 4;
const POST_EFFECTS_MOTION_BLUR_TEX: usize = 8;
const GRAPHICS_MULTISAMPLE_TARGET: usize = 1164;
const GRAPHICS_SCENE_TARGET: usize = 1292;
const GRAPHICS_CURRENT_FULLSCREEN_TYPE: usize = 96;
const SDL_DISPLAY_MODE_W: usize = 4;
const SDL_DISPLAY_MODE_H: usize = 8;
const SDL_DISPLAY_MODE_FORMAT: usize = 0;
const GRAPHICS_FEATURES: usize = 1;
const GRAPHICS_VENDOR: usize = 208;
const GRAPHICS_DRAWING_SHADOW: usize = 1004;
const GRAPHICS_LINE_WIDTH: usize = 1728;
const GRAPHICS_USE_SAMPLE_ALPHA_TO_COVERAGE: usize = 1496;
const GRAPHICS_RENDER_DIMS: usize = 1756;
const GRAPHICS_OLD_TEMPORAL_AA: usize = 1420;
const GRAPHICS_OLD_SCENE_DIMS: usize = 1448;
const GRAPHICS_OLD_RR_GUIDES: usize = 1437;
const GRAPHICS_MULTISAMPLE_COLOR_TEX: usize = 1276;
const GRAPHICS_MULTISAMPLE_VEL_TEX: usize = 1280;
const GRAPHICS_MULTISAMPLE_DEPTH_TEX: usize = 1284;
const GRAPHICS_NOISE_REF: usize = 216;
const GRAPHICS_PURE_NOISE_REF: usize = 232;
const GRAPHICS_MAX_TEXTURE_UNITS: usize = 1500;
const GRAPHICS_CONFIG_SEAMLESS_CUBEMAPS: usize = 1;
const GRAPHICS_VAO: usize = 68;
const GRAPHICS_VAO_CONTEXT: usize = 72;
const GRAPHICS_CONFIG_MOTION_BLUR_AMOUNT: usize = 4;
const GRAPHICS_RENDER_OUTPUT_DIMS: usize = 1764;
const SHADERS_BOUND_PROGRAM: usize = 48;
const SHADERS_PROGRAMS: usize = 24;
const PROGRAM_GL_PROGRAM: usize = 0;
const STATS_PIPELINES: usize = 8;
const FRAME_DIAG_SLOT_WAIT_MS: usize = 16;
const FRAME_DIAG_SUBMITS: usize = 0;
const FRAME_DIAG_WAITS: usize = 4;
const FRAME_DIAG_WAIT_MS: usize = 8;
const PROGRAM_NAME: usize = 8;
const PAIR_SECOND_2: usize = 8;
const ATTRIB_NAME: usize = 0;
const ATTRIB_BINDING: usize = 32;
const ATTRIB_SIZE: usize = 36;
const ATTRIB_TYPE: usize = 40;
const ATTRIB_NORMALIZED: usize = 44;
const ATTRIB_OFFSET: usize = 48;
const VERTEX_LAYOUT_ATTRIBS: usize = 0;
const VERTEX_LAYOUT_DIVISORS: usize = 24;
const VERTEX_LAYOUT_PROGRAM_VAO: usize = 72;
const PAIR_FIRST_2: usize = 0;
const PAIR_SECOND_3: usize = 4;
const VERTEX_LAYOUT_VAOS: usize = 48;
const VAO_LOCATIONS: usize = 8;
const VAO_VAO: usize = 0;
const VAO_ENABLED: usize = 32;
const GRAPHICS_LAYOUT_VAO_BOUND: usize = 1804;
const GRAPHICS_STATIC_SHADOW_TARGET: usize = 428;
const GRAPHICS_CASCADE_SHADOW_TARGET: usize = 316;
const GRAPHICS_CASCADE_SHADOW_COLOR_TARGET: usize = 540;
const FATAL: u32 = 32u32;
const ERROR: u32 = 16u32;
const K_TIMESTAMP_QUERY: u32 = 1u32;
const SDL_ASSERTION_RETRY: u32 = 0u32;
const SDL_ASSERTION_BREAK: u32 = 1u32;
const K_RENDER: u32 = 1u32;
const K_WINDOW: u32 = 0u32;
const K_TEXTURE: u32 = 2u32;
const K_GAMEPLAY: u32 = 0u32;
const K_TRANSPARENT_GAMEPLAY: u32 = 1u32;
const K_WINDOWED: u32 = 0u32;
const WARNING: u32 = 8u32;
const INFO: u32 = 4u32;
const SDL_GL_RED_SIZE: u32 = 0u32;
const SDL_GL_GREEN_SIZE: u32 = 1u32;
const SDL_GL_BLUE_SIZE: u32 = 2u32;
const SDL_GL_ALPHA_SIZE: u32 = 3u32;
const SDL_GL_DEPTH_SIZE: u32 = 6u32;
const SDL_GL_DOUBLEBUFFER: u32 = 5u32;
const SDL_GL_CONTEXT_PROFILE_MASK: u32 = 21u32;
const SDL_GL_CONTEXT_PROFILE_CORE: u32 = 1u32;
const SDL_GL_CONTEXT_MAJOR_VERSION: u32 = 17u32;
const SDL_GL_CONTEXT_MINOR_VERSION: u32 = 18u32;
const SDL_GL_FRAMEBUFFER_SRGB_CAPABLE: u32 = 23u32;
const SDL_GL_CONTEXT_FLAGS: u32 = 20u32;
const SDL_GL_CONTEXT_DEBUG_FLAG: u32 = 1u32;
const SDL_GL_MULTISAMPLEBUFFERS: u32 = 13u32;
const SDL_GL_MULTISAMPLESAMPLES: u32 = 14u32;
const K_FULLSCREEN: u32 = 1u32;
const K_WINDOWED_BORDERLESS: u32 = 2u32;
const K_FULLSCREEN_BORDERLESS: u32 = 3u32;
const SDL_WINDOW_RESIZABLE: u32 = 32u32;
const SDL_WINDOW_FULLSCREEN: u32 = 1u32;
const SDL_WINDOW_BORDERLESS: u32 = 16u32;
const SDL_WINDOW_VULKAN: u32 = 268435456u32;
const SDL_WINDOW_OPENGL: u32 = 2u32;
const SDL_PIXELFORMAT_RGB888: u32 = 370546692u32;
const PX_NOREDUCE: u32 = 16u32;
const PX_NOCONVERT: u32 = 4u32;
const SDL_TRUE: u32 = 1u32;
const SDL_FALSE: u32 = 0u32;

// Resolve texture references only at the renderer boundary, while the
// graphics context owns the display and texture registry.
unsafe fn vk_target_of(target: Ptr) -> super::vulkan::vk_draw::Target {
    use super::vulkan::vk_draw::{Attachment, Target};
    unsafe {
        let textures = ffi::textures_instance();
        let resolve = |a: Ptr| {
            let tex = a.add(ATTACHMENT_TEX);
            let texture = if ffi::texture_ref_valid(tex) {
                ffi::textures_ensure_in_vram(textures, tex);
                ffi::textures_return_texture(textures, tex)
            } else {
                0
            };
            Attachment {
                texture,
                level: a.add(ATTACHMENT_LEVEL).cast::<i32>().read(),
                layer: a.add(ATTACHMENT_LAYER).cast::<i32>().read(),
            }
        };
        Target::new(
            target.add(RENDER_TARGET_NUM_COLOR).cast::<i32>().read(),
            |i| resolve(target.add(RENDER_TARGET_COLOR + 12 * i)),
            || {
                let depth = target.add(RENDER_TARGET_DEPTH);
                ffi::texture_ref_valid(depth.add(ATTACHMENT_TEX)).then(|| resolve(depth))
            },
        )
    }
}

unsafe fn vk_clear(this: Ptr, color: bool, depth: bool) {
    unsafe {
        let rgba = color.then(|| this.add(GRAPHICS_CLEAR_COLOR).cast::<[f32; 4]>().read());
        let clip = this
            .add(GRAPHICS_SHADOW_STATE + GRAPHICS_SHADOW_STATE_SCISSOR_TEST)
            .cast::<bool>()
            .read()
            .then(|| this.add(GRAPHICS_GL_SCISSOR).cast::<[i32; 4]>().read());
        ffi::vk_draw_clear(rgba, depth, clip);
    }
}

// Graphics::Clear

// Clear the framebuffer
pub(crate) unsafe extern "C" fn graphics_clear(this: Ptr, clear_color_b: bool) {
    unsafe {
        ffi::graphics_set_depth_write(this, true);
        if ffi::use_vulkan() {
            vk_clear(this, clear_color_b, true);
            return;
        }
        // Only clear the color buffer if will not be overdrawn anyways
        if clear_color_b {
            gl(|gl| gl.Clear((16384i32 | 256i32) as u32));
        } else {
            gl(|gl| gl.Clear(256i32 as u32));
        }
    }
}

// Graphics::setPolygonOffset
pub(crate) unsafe extern "C" fn graphics_set_polygon_offset(this: Ptr, new_polygon_offset: bool) {
    unsafe {
        if (new_polygon_offset as i32)
            == (*this
                .add(GRAPHICS_SHADOW_STATE)
                .add(GRAPHICS_SHADOW_STATE_POLYGON_OFFSET_ENABLE)
                .cast::<bool>() as i32)
        {
            return;
        }
        *this
            .add(GRAPHICS_SHADOW_STATE)
            .add(GRAPHICS_SHADOW_STATE_POLYGON_OFFSET_ENABLE)
            .cast::<bool>() = new_polygon_offset;
        if !ffi::use_vulkan() {
            (if *this
                .add(GRAPHICS_SHADOW_STATE)
                .add(GRAPHICS_SHADOW_STATE_POLYGON_OFFSET_ENABLE)
                .cast::<bool>()
            {
                gl(|gl| gl.Enable(32823i32 as u32))
            } else {
                gl(|gl| gl.Disable(32823i32 as u32))
            });
        }
    }
}

// Graphics::setAlphaToCoverage
pub(crate) unsafe extern "C" fn graphics_set_alpha_to_coverage(this: Ptr, alpha_to_coverage: bool) {
    unsafe {
        if (alpha_to_coverage as i32)
            == (*this
                .add(GRAPHICS_SHADOW_STATE)
                .add(GRAPHICS_SHADOW_STATE_ALPHA_TO_COVERAGE)
                .cast::<bool>() as i32)
        {
            return;
        }
        *this
            .add(GRAPHICS_SHADOW_STATE)
            .add(GRAPHICS_SHADOW_STATE_ALPHA_TO_COVERAGE)
            .cast::<bool>() = alpha_to_coverage;
        if !ffi::use_vulkan() {
            (if alpha_to_coverage {
                gl(|gl| gl.Enable(32926i32 as u32))
            } else {
                gl(|gl| gl.Disable(32926i32 as u32))
            });
        }
    }
}

// Graphics::setScissorTest
pub(crate) unsafe extern "C" fn graphics_set_scissor_test(this: Ptr, scissor_test: bool) {
    unsafe {
        if (scissor_test as i32)
            == (*this
                .add(GRAPHICS_SHADOW_STATE)
                .add(GRAPHICS_SHADOW_STATE_SCISSOR_TEST)
                .cast::<bool>() as i32)
        {
            return;
        }
        *this
            .add(GRAPHICS_SHADOW_STATE)
            .add(GRAPHICS_SHADOW_STATE_SCISSOR_TEST)
            .cast::<bool>() = scissor_test;
        if !ffi::use_vulkan() {
            (if scissor_test {
                gl(|gl| gl.Enable(3089i32 as u32))
            } else {
                gl(|gl| gl.Disable(3089i32 as u32))
            });
        }
    }
}

// Graphics::setColorMask
pub(crate) unsafe extern "C" fn graphics_set_color_mask(
    this: Ptr,
    red: bool,
    green: bool,
    blue: bool,
    alpha: bool,
) {
    unsafe {
        let mask: u8 = ((((if red { 1i32 } else { 0i32 }) | (if green { 2i32 } else { 0i32 }))
            | (if blue { 4i32 } else { 0i32 }))
            | (if alpha { 8i32 } else { 0i32 })) as u8;
        if (mask as i32)
            == (*this
                .add(GRAPHICS_SHADOW_STATE)
                .add(GRAPHICS_SHADOW_STATE_COLOR_MASK)
                .cast::<u8>() as i32)
        {
            return;
        }
        *this
            .add(GRAPHICS_SHADOW_STATE)
            .add(GRAPHICS_SHADOW_STATE_COLOR_MASK)
            .cast::<u8>() = mask;
        if !ffi::use_vulkan() {
            gl(|gl| gl.ColorMask(red as u8, green as u8, blue as u8, alpha as u8));
        }
    }
}

// Graphics::setSimpleShadows
pub(crate) unsafe extern "C" fn graphics_set_simple_shadows(this: Ptr, val: bool) {
    unsafe {
        if (*ffi::global_g_simple_shadows().cast::<bool>() as i32) == (val as i32) {
            return;
        }
        *ffi::global_g_simple_shadows().cast::<bool>() = val;
        if *this.add(GRAPHICS_INITIALIZED).cast::<bool>() {
            ffi::graphics_init_screen(this);
        }
    }
}

// Graphics::setSimpleWater
pub(crate) unsafe extern "C" fn graphics_set_simple_water(_this: Ptr, val: bool) {
    unsafe {
        *ffi::global_g_simple_water().cast::<bool>() = val;
    }
}

// Graphics::SetParticleFieldSimple
pub(crate) unsafe extern "C" fn graphics_set_particle_field_simple(_this: Ptr, val: bool) {
    unsafe {
        *ffi::global_g_particle_field_simple().cast::<bool>() = val;
    }
}

// Graphics::setAttribEnvObjInstancing
pub(crate) unsafe extern "C" fn graphics_set_attrib_env_obj_instancing(_this: Ptr, val: bool) {
    unsafe {
        *ffi::global_g_attrib_envobj_instancing_enabled().cast::<bool>() = val;
    }
}

// Graphics::PushViewport
pub(crate) unsafe extern "C" fn graphics_push_viewport(this: Ptr) {
    unsafe {
        let dims_storage = std::pin::pin!(Storage::<16>::new(None));
        let dims = dims_storage.create(|dst| {
            zero_bytes(dst, 16);
        });
        {
            let mut i: i32 = 0i32;
            while i < 4i32 {
                {
                    *(array_element::<4>(dims.add(VIEWPORT_DIMS_ENTRIES), i as isize))
                        .cast::<i32>() =
                        *(array_element::<4>(this.add(GRAPHICS_VIEWPORT_DIM), i as isize))
                            .cast::<i32>();
                }
                i = i.wrapping_add(1i32);
            }
        }
        ffi::stack_push(this.add(GRAPHICS_VIEWPORT_DIMS_STACK), dims);
    }
}

// Graphics::PopViewport
pub(crate) unsafe extern "C" fn graphics_pop_viewport(this: Ptr) {
    unsafe {
        if !(!(ffi::stack_empty(this.add(GRAPHICS_VIEWPORT_DIMS_STACK)))) {
            {
                crate::logging::Line::new(FATAL, b"__", b"graphics.cpp", 284)
                    .bytes(b"Failed assert \x22!viewport_dims_stack.empty()\x22")
                    .newline();
            }
        }
        let dims_storage = std::pin::pin!(Storage::<16>::new(None));
        let dims = dims_storage.create(|dst| {
            copy_bytes(
                ffi::stack_top(this.add(GRAPHICS_VIEWPORT_DIMS_STACK)),
                dst,
                16,
            );
        });
        ffi::stack_pop(this.add(GRAPHICS_VIEWPORT_DIMS_STACK));
        {
            let mut i: i32 = 0i32;
            while i < 4i32 {
                {
                    *(array_element::<4>(this.add(GRAPHICS_VIEWPORT_DIM), i as isize))
                        .cast::<i32>() =
                        *(array_element::<4>(dims.add(VIEWPORT_DIMS_ENTRIES), i as isize))
                            .cast::<i32>();
                    *(array_element::<4>(this.add(GRAPHICS_GL_VIEWPORT), i as isize))
                        .cast::<i32>() = {
                        let place = array_element::<4>(this.add(GRAPHICS_GL_SCISSOR), i as isize);
                        *place.cast::<i32>() =
                            *(array_element::<4>(this.add(GRAPHICS_VIEWPORT_DIM), i as isize))
                                .cast::<i32>();
                        *place.cast::<i32>()
                    };
                }
                i = i.wrapping_add(1i32);
            }
        }
        if !ffi::use_vulkan() {
            gl(|gl| {
                gl.Scissor(
                    *this.add(GRAPHICS_VIEWPORT_DIM).cast::<i32>(),
                    *this
                        .add(GRAPHICS_VIEWPORT_DIM)
                        .wrapping_add(4)
                        .cast::<i32>(),
                    *this
                        .add(GRAPHICS_VIEWPORT_DIM)
                        .wrapping_add(8)
                        .cast::<i32>(),
                    *this
                        .add(GRAPHICS_VIEWPORT_DIM)
                        .wrapping_add(12)
                        .cast::<i32>(),
                )
            });
            gl(|gl| {
                gl.Viewport(
                    *this.add(GRAPHICS_VIEWPORT_DIM).cast::<i32>(),
                    *this
                        .add(GRAPHICS_VIEWPORT_DIM)
                        .wrapping_add(4)
                        .cast::<i32>(),
                    *this
                        .add(GRAPHICS_VIEWPORT_DIM)
                        .wrapping_add(8)
                        .cast::<i32>(),
                    *this
                        .add(GRAPHICS_VIEWPORT_DIM)
                        .wrapping_add(12)
                        .cast::<i32>(),
                )
            });
        }
    }
}

// Graphics::setBlend
pub(crate) unsafe extern "C" fn graphics_set_blend(this: Ptr, new_blend: bool) {
    unsafe {
        let gl_state: Ptr = this
            .add(GRAPHICS_SHADOW_STATE)
            .add(GRAPHICS_SHADOW_STATE_GL_STATE);
        if (new_blend as i32) == (*gl_state.add(GL_STATE_BLEND).cast::<bool>() as i32) {
            return;
        }
        *gl_state.add(GL_STATE_BLEND).cast::<bool>() =
            !(*gl_state.add(GL_STATE_BLEND).cast::<bool>());
        if !ffi::use_vulkan() {
            (if *gl_state.add(GL_STATE_BLEND).cast::<bool>() {
                gl(|gl| gl.Enable(3042i32 as u32))
            } else {
                gl(|gl| gl.Disable(3042i32 as u32))
            });
        }
    }
}

// Graphics::setDepthTest
pub(crate) unsafe extern "C" fn graphics_set_depth_test(this: Ptr, new_depth_test: bool) {
    unsafe {
        let gl_state: Ptr = this
            .add(GRAPHICS_SHADOW_STATE)
            .add(GRAPHICS_SHADOW_STATE_GL_STATE);
        if (new_depth_test as i32) == (*gl_state.add(GL_STATE_DEPTH_TEST).cast::<bool>() as i32) {
            return;
        }
        *gl_state.add(GL_STATE_DEPTH_TEST).cast::<bool>() =
            !(*gl_state.add(GL_STATE_DEPTH_TEST).cast::<bool>());
        if !ffi::use_vulkan() {
            (if *gl_state.add(GL_STATE_DEPTH_TEST).cast::<bool>() {
                gl(|gl| gl.Enable(2929i32 as u32))
            } else {
                gl(|gl| gl.Disable(2929i32 as u32))
            });
        }
    }
}

// Graphics::setCullFace
pub(crate) unsafe extern "C" fn graphics_set_cull_face(this: Ptr, new_cull_face: bool) {
    unsafe {
        let gl_state: Ptr = this
            .add(GRAPHICS_SHADOW_STATE)
            .add(GRAPHICS_SHADOW_STATE_GL_STATE);
        if (new_cull_face as i32) == (*gl_state.add(GL_STATE_CULL_FACE).cast::<bool>() as i32) {
            return;
        }
        *gl_state.add(GL_STATE_CULL_FACE).cast::<bool>() =
            !(*gl_state.add(GL_STATE_CULL_FACE).cast::<bool>());
        if !ffi::use_vulkan() {
            (if *gl_state.add(GL_STATE_CULL_FACE).cast::<bool>() {
                gl(|gl| gl.Enable(2884i32 as u32))
            } else {
                gl(|gl| gl.Disable(2884i32 as u32))
            });
        }
    }
}

// Graphics::setDepthWrite
pub(crate) unsafe extern "C" fn graphics_set_depth_write(this: Ptr, new_depth_write: bool) {
    unsafe {
        let gl_state: Ptr = this
            .add(GRAPHICS_SHADOW_STATE)
            .add(GRAPHICS_SHADOW_STATE_GL_STATE);
        if (new_depth_write as i32) == (*gl_state.add(GL_STATE_DEPTH_WRITE).cast::<bool>() as i32) {
            return;
        }
        *gl_state.add(GL_STATE_DEPTH_WRITE).cast::<bool>() =
            !(*gl_state.add(GL_STATE_DEPTH_WRITE).cast::<bool>());
        if !ffi::use_vulkan() {
            (if *gl_state.add(GL_STATE_DEPTH_WRITE).cast::<bool>() {
                gl(|gl| gl.DepthMask(1i32 as u8))
            } else {
                gl(|gl| gl.DepthMask(0i32 as u8))
            });
        }
    }
}

pub(crate) unsafe fn apply_state(this: Ptr, state: crate::graphics::state::GlState) {
    unsafe {
        ffi::graphics_set_depth_test(this, state.depth_test);
        ffi::graphics_set_cull_face(this, state.cull_face);
        ffi::graphics_set_blend(this, state.blend);
        ffi::graphics_set_depth_write(this, state.depth_write);
        ffi::graphics_set_blend_func(
            this,
            state.blend_src,
            state.blend_dst,
            state.blend_alpha_src,
            state.blend_alpha_dst,
        );
    }
}
// Graphics::setGLState
pub(crate) unsafe extern "C" fn graphics_set_gl_state(this: Ptr, state: Ptr) {
    unsafe { apply_state(this, state.cast::<crate::graphics::state::GlState>().read()) }
}

// Graphics::StartTextureSpaceRenderingCustom
pub(crate) unsafe extern "C" fn graphics_start_texture_space_rendering_custom(
    this: Ptr,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
) {
    unsafe {
        ffi::graphics_push_viewport(this);
        ffi::graphics_set_viewport(this, x, y, x.wrapping_add(width), y.wrapping_add(height));
    }
}

// Graphics::EndTextureSpaceRendering
pub(crate) unsafe extern "C" fn graphics_end_texture_space_rendering(this: Ptr) {
    unsafe {
        ffi::graphics_pop_viewport(this);
    }
}

// Graphics::RenderTargetKey::operator==

// Overgrowth Online (GL 4.6 stages 2.5, 5.0): render targets (see graphics.h)
pub(crate) unsafe extern "C" fn render_target_key_equal(this: Ptr, o: Ptr) -> bool {
    unsafe {
        {
            let mut i: i32 = 0i32;
            while i <= 8i32 {
                {
                    if ((*(array_element::<4>(this.add(RENDER_TARGET_KEY_NAMES), i as isize))
                        .cast::<u32>()
                        != *(array_element::<4>(o.add(RENDER_TARGET_KEY_NAMES), i as isize))
                            .cast::<u32>())
                        || (*(array_element::<4>(this.add(RENDER_TARGET_KEY_LEVELS), i as isize))
                            .cast::<i32>()
                            != *(array_element::<4>(o.add(RENDER_TARGET_KEY_LEVELS), i as isize))
                                .cast::<i32>()))
                        || (*(array_element::<4>(this.add(RENDER_TARGET_KEY_LAYERS), i as isize))
                            .cast::<i32>()
                            != *(array_element::<4>(o.add(RENDER_TARGET_KEY_LAYERS), i as isize))
                                .cast::<i32>())
                    {
                        return false;
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        true
    }
}

// SetDrawBuffersOf
pub(crate) unsafe extern "C" fn set_draw_buffers_of(fbo: u32, count: i32) {
    unsafe {
        if ffi::use_vulkan() {
            return;
        }
        let bufs_storage = std::pin::pin!(Storage::<32>::new(None));
        let bufs = bufs_storage.zeroed();
        {
            let mut i: i32 = 0i32;
            while i < 8i32 {
                {
                    *(array_element::<4>(bufs, i as isize)).cast::<u32>() =
                        36064i32.wrapping_add(i) as u32;
                }
                i = i.wrapping_add(1i32);
            }
        }
        if count > 0i32 {
            gl(|gl| gl.NamedFramebufferDrawBuffers(fbo, count, bufs.cast()));
        } else {
            gl(|gl| gl.NamedFramebufferDrawBuffer(fbo, 0i32 as u32));
        }
    }
}

// Graphics::FramebufferFor
pub(crate) unsafe extern "C" fn graphics_framebuffer_for(this: Ptr, target: Ptr) -> u32 {
    unsafe {
        if ffi::render_target_is_window(target) {
            return 0i32 as u32;
        }
        let textures: Ptr = ffi::textures_instance();
        let key_value_storage = std::pin::pin!(Storage::<108>::new(None));
        let key_value = key_value_storage.create(|dst| {
            zero_bytes(dst, 108);
        });
        {
            let mut i: i32 = 0i32;
            while i <= 8i32 {
                {
                    let a: Ptr = if i < 8i32 {
                        if i < *target.add(RENDER_TARGET_NUM_COLOR).cast::<i32>() {
                            array_element::<12>(target.add(RENDER_TARGET_COLOR), i as isize)
                        } else {
                            NULL
                        }
                    } else {
                        target.add(RENDER_TARGET_DEPTH)
                    };
                    *(array_element::<4>(key_value.add(RENDER_TARGET_KEY_NAMES), i as isize))
                        .cast::<u32>() = 0i32 as u32;
                    *(array_element::<4>(key_value.add(RENDER_TARGET_KEY_LEVELS), i as isize))
                        .cast::<i32>() = 0i32;
                    *(array_element::<4>(key_value.add(RENDER_TARGET_KEY_LAYERS), i as isize))
                        .cast::<i32>() = 1i32.wrapping_neg();
                    if (a != NULL) && ffi::texture_ref_valid(a.add(ATTACHMENT_TEX)) {
                        ffi::textures_ensure_in_vram(textures, a.add(ATTACHMENT_TEX));
                        *(array_element::<4>(key_value.add(RENDER_TARGET_KEY_NAMES), i as isize))
                            .cast::<u32>() =
                            ffi::textures_return_texture(textures, a.add(ATTACHMENT_TEX));
                        *(array_element::<4>(
                            key_value.add(RENDER_TARGET_KEY_LEVELS),
                            i as isize,
                        ))
                        .cast::<i32>() = *a.add(ATTACHMENT_LEVEL).cast::<i32>();
                        *(array_element::<4>(
                            key_value.add(RENDER_TARGET_KEY_LAYERS),
                            i as isize,
                        ))
                        .cast::<i32>() = *a.add(ATTACHMENT_LAYER).cast::<i32>();
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        {
            let range1: Ptr = this.add(GRAPHICS_RENDER_TARGETS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<116>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<116>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let c: Ptr = view::cursor(begin1);
                    {
                        if ffi::render_target_key_equal(c.add(CACHED_FRAMEBUFFER_KEY), key_value) {
                            return *c.add(CACHED_FRAMEBUFFER_FBO).cast::<u32>();
                        }
                    }
                }
                view::advance_cursor(begin1, 116);
            }
        }
        let mut fbo: u32 = 0i32 as u32;
        if ffi::use_vulkan() {
            fbo = crate::graphics::state::next_render_id();
        } else {
            gl(|gl| gl.CreateFramebuffers(1i32, (&raw mut fbo).cast()));
            {
                let mut i_2: i32 = 0i32;
                while i_2 <= 8i32 {
                    'body_3: {
                        if *(array_element::<4>(
                            key_value.add(RENDER_TARGET_KEY_NAMES),
                            i_2 as isize,
                        ))
                        .cast::<u32>()
                            == (0i32 as u32)
                        {
                            break 'body_3;
                        }
                        let attachment: u32 = (if i_2 < 8i32 {
                            36064i32.wrapping_add(i_2)
                        } else {
                            36096i32
                        }) as u32;
                        if *(array_element::<4>(
                            key_value.add(RENDER_TARGET_KEY_LAYERS),
                            i_2 as isize,
                        ))
                        .cast::<i32>()
                            < 0i32
                        {
                            gl(|gl| {
                                gl.NamedFramebufferTexture(
                                    fbo,
                                    attachment,
                                    *(array_element::<4>(
                                        key_value.add(RENDER_TARGET_KEY_NAMES),
                                        i_2 as isize,
                                    ))
                                    .cast::<u32>(),
                                    *(array_element::<4>(
                                        key_value.add(RENDER_TARGET_KEY_LEVELS),
                                        i_2 as isize,
                                    ))
                                    .cast::<i32>(),
                                )
                            });
                        } else {
                            gl(|gl| {
                                gl.NamedFramebufferTextureLayer(
                                    fbo,
                                    attachment,
                                    *(array_element::<4>(
                                        key_value.add(RENDER_TARGET_KEY_NAMES),
                                        i_2 as isize,
                                    ))
                                    .cast::<u32>(),
                                    *(array_element::<4>(
                                        key_value.add(RENDER_TARGET_KEY_LEVELS),
                                        i_2 as isize,
                                    ))
                                    .cast::<i32>(),
                                    *(array_element::<4>(
                                        key_value.add(RENDER_TARGET_KEY_LAYERS),
                                        i_2 as isize,
                                    ))
                                    .cast::<i32>(),
                                )
                            });
                        }
                    }
                    i_2 = i_2.wrapping_add(1i32);
                }
            }
            ffi::set_draw_buffers_of(fbo, *target.add(RENDER_TARGET_NUM_COLOR).cast::<i32>());
            gl(|gl| {
                gl.NamedFramebufferReadBuffer(
                    fbo,
                    (if *target.add(RENDER_TARGET_NUM_COLOR).cast::<i32>() > 0i32 {
                        36064i32
                    } else {
                        0i32
                    }) as u32,
                )
            });
            let status: u32 = gl(|gl| gl.CheckNamedFramebufferStatus(fbo, 36160i32 as u32));
            if status != (36053i32 as u32) {
                {
                    crate::logging::Line::new(ERROR, b"__", b"graphics.cpp", 419)
                        .bytes(b"Render target incomplete (0x")
                        .number((status) as u32)
                        .bytes(b"), ")
                        .number((target.add(RENDER_TARGET_NUM_COLOR)).cast::<i32>().read())
                        .bytes(b" colour attachment(s)")
                        .newline();
                }
            }
        }
        let c_2_storage = std::pin::pin!(Storage::<116>::new(None));
        let c_2 = c_2_storage.create(|dst| {
            zero_bytes(dst, 116);
        });
        ffi::render_target_key_assign(c_2.add(CACHED_FRAMEBUFFER_KEY), key_value);
        *c_2.add(CACHED_FRAMEBUFFER_FBO).cast::<u32>() = fbo;
        *c_2.add(CACHED_FRAMEBUFFER_DRAW_COUNT).cast::<i32>() =
            *target.add(RENDER_TARGET_NUM_COLOR).cast::<i32>();
        ffi::vector_push_back(this.add(GRAPHICS_RENDER_TARGETS), c_2);
        fbo
    }
}

// Graphics::BindRenderTarget
pub(crate) unsafe extern "C" fn graphics_bind_render_target(this: Ptr, target: Ptr) {
    unsafe {
        ffi::render_target_assign(this.add(GRAPHICS_CURRENT_TARGET), target);
        *this.add(GRAPHICS_CURRENT_FBO).cast::<u32>() = ffi::graphics_framebuffer_for(this, target);
        if ffi::use_vulkan() {
            ffi::vk_draw_set_target(vk_target_of(target));
            ffi::vk_draw_set_draw_count(-1);
        } else {
            gl(|gl| {
                gl.BindFramebuffer(
                    36160i32 as u32,
                    *this.add(GRAPHICS_CURRENT_FBO).cast::<u32>(),
                )
            });
        }
        *this.add(GRAPHICS_CURRENT_DRAW_COUNT).cast::<i32>() = 1i32.wrapping_neg();
        ffi::graphics_set_draw_buffers(this, *target.add(RENDER_TARGET_NUM_COLOR).cast::<i32>());
    }
}

// Graphics::BindRenderTarget
pub(crate) unsafe extern "C" fn graphics_bind_render_target_2(
    this: Ptr,
    color: Ptr,
    color_level: i32,
    depth: Ptr,
    depth_level: i32,
) {
    unsafe {
        let target_storage = std::pin::pin!(Storage::<112>::new(Some(ffi::drop_render_target)));
        let target = target_storage.create(|dst| {
            ffi::init_render_target(dst);
        });
        if ffi::texture_ref_valid(color) {
            ffi::render_target_color(target, color, color_level);
        }
        if ffi::texture_ref_valid(depth) {
            ffi::render_target_depth(target, depth, depth_level);
        }
        ffi::graphics_bind_render_target(this, target);
    }
}

// Graphics::BindWindow
pub(crate) unsafe extern "C" fn graphics_bind_window(this: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<112>::new(Some(ffi::drop_render_target)));
            ffi::graphics_bind_render_target(
                this,
                tmp.create(|dst| {
                    ffi::init_render_target(dst);
                }),
            );
        }
    }
}

// Graphics::PushRenderTarget
pub(crate) unsafe extern "C" fn graphics_push_render_target(this: Ptr) {
    unsafe {
        let s_storage = std::pin::pin!(Storage::<116>::new(Some(ffi::drop_render_target_state)));
        let s = s_storage.create(|dst| {
            ffi::init_render_target_state(dst);
        });
        ffi::render_target_assign(
            s.add(RENDER_TARGET_STATE_TARGET),
            this.add(GRAPHICS_CURRENT_TARGET),
        );
        *s.add(RENDER_TARGET_STATE_DRAW_COUNT).cast::<i32>() =
            *this.add(GRAPHICS_CURRENT_DRAW_COUNT).cast::<i32>();
        ffi::stack_push_2(this.add(GRAPHICS_RENDER_TARGET_STACK), s);
    }
}

// Graphics::PopRenderTarget
pub(crate) unsafe extern "C" fn graphics_pop_render_target(this: Ptr) {
    unsafe {
        let s_storage = std::pin::pin!(Storage::<116>::new(Some(ffi::drop_render_target_state)));
        let s = s_storage.create(|dst| {
            ffi::init_render_target_state_2(
                dst,
                ffi::stack_top_2(this.add(GRAPHICS_RENDER_TARGET_STACK)),
            );
        });
        ffi::stack_pop_2(this.add(GRAPHICS_RENDER_TARGET_STACK));
        ffi::graphics_bind_render_target(this, s.add(RENDER_TARGET_STATE_TARGET));
        if *s.add(RENDER_TARGET_STATE_DRAW_COUNT).cast::<i32>() >= 0i32 {
            ffi::graphics_set_draw_buffers(
                this,
                *s.add(RENDER_TARGET_STATE_DRAW_COUNT).cast::<i32>(),
            );
        }
    }
}

// Graphics::SetDrawBuffers
pub(crate) unsafe extern "C" fn graphics_set_draw_buffers(this: Ptr, count: i32) {
    unsafe {
        if *this.add(GRAPHICS_CURRENT_FBO).cast::<u32>() == (0i32 as u32) {
            return;
        }
        if count == *this.add(GRAPHICS_CURRENT_DRAW_COUNT).cast::<i32>() {
            return;
        }
        if ffi::use_vulkan() {
            ffi::vk_draw_set_draw_count(count);
        }
        {
            let range1: Ptr = this.add(GRAPHICS_RENDER_TARGETS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<116>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<116>(range1).last);
            });
            'cycle_1: while view::cursor(begin1) != view::cursor(end1) {
                {
                    let c: Ptr = view::cursor(begin1);
                    {
                        if *c.add(CACHED_FRAMEBUFFER_FBO).cast::<u32>()
                            == *this.add(GRAPHICS_CURRENT_FBO).cast::<u32>()
                        {
                            if *c.add(CACHED_FRAMEBUFFER_DRAW_COUNT).cast::<i32>() != count {
                                ffi::set_draw_buffers_of(
                                    *c.add(CACHED_FRAMEBUFFER_FBO).cast::<u32>(),
                                    count,
                                );
                                *c.add(CACHED_FRAMEBUFFER_DRAW_COUNT).cast::<i32>() = count;
                            }
                            break 'cycle_1;
                        }
                    }
                }
                view::advance_cursor(begin1, 116);
            }
        }
        *this.add(GRAPHICS_CURRENT_DRAW_COUNT).cast::<i32>() = count;
    }
}

// Graphics::SetClearColor
pub(crate) unsafe extern "C" fn graphics_set_clear_color(this: Ptr, color: Ptr) {
    unsafe {
        {
            let mut i: i32 = 0i32;
            while i < 4i32 {
                {
                    *(array_element::<4>(this.add(GRAPHICS_CLEAR_COLOR), i as isize))
                        .cast::<f32>() =
                        *(color.wrapping_offset((i as isize).wrapping_mul(4))).cast::<f32>();
                }
                i = i.wrapping_add(1i32);
            }
        }
        if ffi::use_vulkan() {
            return;
        }
        gl(|gl| {
            gl.ClearColor(
                *(color.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>(),
                *(color.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>(),
                *(color.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>(),
                *(color.wrapping_offset((3i32 as isize).wrapping_mul(4))).cast::<f32>(),
            )
        });
    }
}

// Graphics::BlitRenderTarget
pub(crate) unsafe extern "C" fn graphics_blit_render_target(
    this: Ptr,
    src_value: Ptr,
    src_color: i32,
    s: Ptr,
    dst_value: Ptr,
    dst_color: i32,
    d: Ptr,
    depth: bool,
    linear: bool,
) {
    unsafe {
        let src_fbo: u32 = ffi::graphics_framebuffer_for(this, src_value);
        let dst_fbo: u32 = ffi::graphics_framebuffer_for(this, dst_value);
        let mut mask: u32 = 256i32 as u32;
        if !depth {
            mask = 16384i32 as u32;
            if !ffi::use_vulkan() {
                gl(|gl| {
                    gl.NamedFramebufferReadBuffer(
                        src_fbo,
                        (if src_fbo != (0i32 as u32) {
                            36064i32.wrapping_add(src_color)
                        } else {
                            1029i32
                        }) as u32,
                    )
                });
                gl(|gl| {
                    gl.NamedFramebufferDrawBuffer(
                        dst_fbo,
                        (if dst_fbo != (0i32 as u32) {
                            36064i32.wrapping_add(dst_color)
                        } else {
                            1029i32
                        }) as u32,
                    )
                });
            }
            {
                let range2: Ptr = this.add(GRAPHICS_RENDER_TARGETS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<116>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<116>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let c: Ptr = view::cursor(begin2);
                        {
                            if *c.add(CACHED_FRAMEBUFFER_FBO).cast::<u32>() == dst_fbo {
                                *c.add(CACHED_FRAMEBUFFER_DRAW_COUNT).cast::<i32>() =
                                    1i32.wrapping_neg();
                            }
                        }
                    }
                    view::advance_cursor(begin2, 116);
                }
            }
            if dst_fbo == *this.add(GRAPHICS_CURRENT_FBO).cast::<u32>() {
                *this.add(GRAPHICS_CURRENT_DRAW_COUNT).cast::<i32>() = 1i32.wrapping_neg();
            }
        }
        if ffi::use_vulkan() {
            let endpoints = |r: Ptr| {
                let [x, y, w, h] = r.cast::<[i32; 4]>().read_unaligned();
                [x, y, x.saturating_add(w), y.saturating_add(h)]
            };
            ffi::vk_draw_blit(
                vk_target_of(src_value),
                src_color,
                endpoints(s),
                vk_target_of(dst_value),
                dst_color,
                endpoints(d),
                depth,
                linear,
            );
            return;
        }
        let scissor: bool = *this
            .add(GRAPHICS_SHADOW_STATE)
            .add(GRAPHICS_SHADOW_STATE_SCISSOR_TEST)
            .cast::<bool>();
        ffi::graphics_set_scissor_test(this, false);
        if !ffi::use_vulkan() {
            gl(|gl| {
                gl.BlitNamedFramebuffer(
                    src_fbo,
                    dst_fbo,
                    *s.add(PIXEL_RECT_X).cast::<i32>(),
                    *s.add(PIXEL_RECT_Y).cast::<i32>(),
                    (*s.add(PIXEL_RECT_X).cast::<i32>())
                        .wrapping_add(*s.add(PIXEL_RECT_W).cast::<i32>()),
                    (*s.add(PIXEL_RECT_Y).cast::<i32>())
                        .wrapping_add(*s.add(PIXEL_RECT_H).cast::<i32>()),
                    *d.add(PIXEL_RECT_X).cast::<i32>(),
                    *d.add(PIXEL_RECT_Y).cast::<i32>(),
                    (*d.add(PIXEL_RECT_X).cast::<i32>())
                        .wrapping_add(*d.add(PIXEL_RECT_W).cast::<i32>()),
                    (*d.add(PIXEL_RECT_Y).cast::<i32>())
                        .wrapping_add(*d.add(PIXEL_RECT_H).cast::<i32>()),
                    mask,
                    (if linear && !depth { 9729i32 } else { 9728i32 }) as u32,
                )
            });
        }
        ffi::graphics_set_scissor_test(this, scissor);
        if (!depth && (src_fbo != (0i32 as u32))) && !ffi::use_vulkan() {
            gl(|gl| gl.NamedFramebufferReadBuffer(src_fbo, 36064i32 as u32));
        }
        if (dst_fbo == *this.add(GRAPHICS_CURRENT_FBO).cast::<u32>())
            && (*this.add(GRAPHICS_CURRENT_DRAW_COUNT).cast::<i32>() < 0i32)
        {
            ffi::graphics_set_draw_buffers(
                this,
                *this
                    .add(GRAPHICS_CURRENT_TARGET)
                    .add(RENDER_TARGET_NUM_COLOR)
                    .cast::<i32>(),
            );
        }
    }
}

// ReadPixelBytes

// The bytes glReadPixels writes per pixel (what the Vulkan stub zero-fills)
pub(crate) unsafe extern "C" fn read_pixel_bytes(format: u32, type_value: u32) -> u64 {
    {
        {
            match type_value {
                key if key == (32821i32 as u32)
                    || key == (33639i32 as u32)
                    || key == (33640i32 as u32)
                    || key == (35899i32 as u32)
                    || key == (35902i32 as u32)
                    || key == (34042i32 as u32) =>
                {
                    return 4i32 as u64;
                }
                key if key == (33635i32 as u32)
                    || key == (32819i32 as u32)
                    || key == (33637i32 as u32)
                    || key == (32820i32 as u32)
                    || key == (33638i32 as u32) =>
                {
                    return 2i32 as u64;
                }
                key if key == (36269i32 as u32) => {
                    return 8i32 as u64;
                }
                _ => {}
            }
        }
        let mut components: u64 = 4i32 as u64;
        {
            match format {
                key if key == (6403i32 as u32)
                    || key == (6404i32 as u32)
                    || key == (6405i32 as u32)
                    || key == (36244i32 as u32)
                    || key == (6402i32 as u32)
                    || key == (6401i32 as u32) =>
                {
                    components = 1i32 as u64;
                }
                key if key == (33319i32 as u32) || key == (33320i32 as u32) => {
                    components = 2i32 as u64;
                }
                key if key == (6407i32 as u32)
                    || key == (32992i32 as u32)
                    || key == (36248i32 as u32)
                    || key == (36250i32 as u32) =>
                {
                    components = 3i32 as u64;
                }
                _ => {}
            }
        }
        {
            match type_value {
                key if key == (5121i32 as u32) || key == (5120i32 as u32) => components,
                key if key == (5123i32 as u32)
                    || key == (5122i32 as u32)
                    || key == (5131i32 as u32) =>
                {
                    components.wrapping_mul(2i32 as u64)
                }
                _ => components.wrapping_mul(4i32 as u64),
            }
        }
    }
}

// Graphics::ReadPixels
pub(crate) unsafe extern "C" fn graphics_read_pixels(
    this: Ptr,
    r: Ptr,
    format: u32,
    type_value: u32,
    out_value: Ptr,
    color: i32,
) {
    unsafe {
        if ffi::use_vulkan() {
            if (*r.add(PIXEL_RECT_W).cast::<i32>() > 0i32)
                && (*r.add(PIXEL_RECT_H).cast::<i32>() > 0i32)
            {
                let row: u64 = (*r.add(PIXEL_RECT_W).cast::<i32>() as u64)
                    .wrapping_mul(ffi::read_pixel_bytes(format, type_value));
                let stride: u64 = row.wrapping_add(3i32 as u64) & !(3i32 as u64);
                ffi::vk_draw_read_pixels(
                    *r.add(PIXEL_RECT_X).cast::<i32>(),
                    *r.add(PIXEL_RECT_Y).cast::<i32>(),
                    *r.add(PIXEL_RECT_W).cast::<i32>(),
                    *r.add(PIXEL_RECT_H).cast::<i32>(),
                    format,
                    type_value,
                    out_value,
                    (stride.wrapping_mul(
                        (*r.add(PIXEL_RECT_H).cast::<i32>()).wrapping_sub(1i32) as u64
                    ))
                    .wrapping_add(row),
                    color,
                );
            }
            return;
        }
        gl(|gl| {
            gl.NamedFramebufferReadBuffer(
                *this.add(GRAPHICS_CURRENT_FBO).cast::<u32>(),
                (if *this.add(GRAPHICS_CURRENT_FBO).cast::<u32>() != (0i32 as u32) {
                    36064i32.wrapping_add(color)
                } else {
                    1029i32
                }) as u32,
            )
        });
        gl(|gl| {
            gl.ReadPixels(
                *r.add(PIXEL_RECT_X).cast::<i32>(),
                *r.add(PIXEL_RECT_Y).cast::<i32>(),
                *r.add(PIXEL_RECT_W).cast::<i32>(),
                *r.add(PIXEL_RECT_H).cast::<i32>(),
                format,
                type_value,
                out_value.cast(),
            )
        });
    }
}

// Graphics::BindUniformRing
pub(crate) unsafe extern "C" fn graphics_bind_uniform_ring(_this: Ptr, binding: i32, ring: Ptr) {
    unsafe {
        if ffi::use_vulkan() {
            ffi::vk_draw_set_uniform_buffer(
                binding as u32,
                *ring.add(UNIFORM_RING_BUFFER_GL_ID).cast::<i32>() as u32,
                *ring.add(UNIFORM_RING_BUFFER_OFFSET).cast::<i32>() as u64,
                (*ring.add(UNIFORM_RING_BUFFER_NEXT_OFFSET).cast::<i32>())
                    .wrapping_sub(*ring.add(UNIFORM_RING_BUFFER_OFFSET).cast::<i32>())
                    as u64,
            );
            return;
        }
        gl(|gl| {
            gl.BindBufferRange(
                35345i32 as u32,
                binding as u32,
                *ring.add(UNIFORM_RING_BUFFER_GL_ID).cast::<i32>() as u32,
                (*ring.add(UNIFORM_RING_BUFFER_OFFSET).cast::<i32>() as i64) as isize,
                ((*ring.add(UNIFORM_RING_BUFFER_NEXT_OFFSET).cast::<i32>())
                    .wrapping_sub(*ring.add(UNIFORM_RING_BUFFER_OFFSET).cast::<i32>())
                    as i64) as isize,
            )
        });
    }
}

// Graphics::BindUniformData
pub(crate) unsafe extern "C" fn graphics_bind_uniform_data(
    _this: Ptr,
    binding: i32,
    data: Ptr,
    size: u64,
) {
    unsafe {
        let mut align: i32 = 256i32;
        resources::get_integerv(35380i32 as u32, (&raw mut align).cast::<u8>());
        let a_storage = std::pin::pin!(Storage::<16>::new(None));
        let a = a_storage.put(ffi::frame_ring_allocate(size, align as u64));
        ffi::memcpy(*a.add(ALLOCATION_PTR).cast::<Ptr>(), data, size);
        if ffi::use_vulkan() {
            ffi::vk_draw_set_uniform_buffer(
                binding as u32,
                *a.add(ALLOCATION_BUFFER).cast::<u32>(),
                *a.add(ALLOCATION_OFFSET).cast::<u32>() as u64,
                size,
            );
        } else {
            gl(|gl| {
                gl.BindBufferRange(
                    35345i32 as u32,
                    binding as u32,
                    *a.add(ALLOCATION_BUFFER).cast::<u32>(),
                    (*a.add(ALLOCATION_OFFSET).cast::<u32>() as i64) as isize,
                    (size as i64) as isize,
                )
            });
        }
    }
}

// Graphics::MaxUniformBlockSize
pub(crate) unsafe extern "C" fn graphics_max_uniform_block_size(this: Ptr) -> i32 {
    unsafe {
        if *this.add(GRAPHICS_MAX_UNIFORM_BLOCK_SIZE).cast::<i32>() <= 0i32 {
            resources::get_integerv(35376i32 as u32, this.add(GRAPHICS_MAX_UNIFORM_BLOCK_SIZE));
        }
        *this.add(GRAPHICS_MAX_UNIFORM_BLOCK_SIZE).cast::<i32>()
    }
}

// Graphics::MaxTextureBufferSize
pub(crate) unsafe extern "C" fn graphics_max_texture_buffer_size(this: Ptr) -> i32 {
    unsafe {
        if *this.add(GRAPHICS_MAX_TEXTURE_BUFFER_SIZE).cast::<i32>() <= 0i32 {
            resources::get_integerv(35883i32 as u32, this.add(GRAPHICS_MAX_TEXTURE_BUFFER_SIZE));
        }
        *this.add(GRAPHICS_MAX_TEXTURE_BUFFER_SIZE).cast::<i32>()
    }
}

// Graphics::CreateQuery
pub(crate) unsafe extern "C" fn graphics_create_query(_this: Ptr, kind: u32) -> u32 {
    unsafe {
        if ffi::use_vulkan() {
            return ffi::vk_queries_create((kind as i32) == (K_TIMESTAMP_QUERY as i32));
        }
        let mut q: u32 = 0i32 as u32;
        gl(|gl| {
            gl.CreateQueries(
                (if (kind as i32) == (K_TIMESTAMP_QUERY as i32) {
                    36392i32
                } else {
                    35092i32
                }) as u32,
                1i32,
                (&raw mut q).cast(),
            )
        });
        q
    }
}

// Graphics::DeleteQuery
pub(crate) unsafe extern "C" fn graphics_delete_query(_this: Ptr, mut query: u32) {
    unsafe {
        if ffi::use_vulkan() {
            ffi::vk_queries_delete(query);
            return;
        }
        gl(|gl| gl.DeleteQueries(1i32, (&raw mut query).cast()));
    }
}

// Graphics::BeginOcclusionQuery
pub(crate) unsafe extern "C" fn graphics_begin_occlusion_query(_this: Ptr, query: u32) {
    unsafe {
        if ffi::use_vulkan() {
            ffi::vk_queries_begin_occlusion(query);
            return;
        }
        gl(|gl| gl.BeginQuery(35092i32 as u32, query));
    }
}

// Graphics::EndOcclusionQuery
pub(crate) unsafe extern "C" fn graphics_end_occlusion_query(_this: Ptr) {
    unsafe {
        if ffi::use_vulkan() {
            ffi::vk_queries_end_occlusion();
            return;
        }
        gl(|gl| gl.EndQuery(35092i32 as u32));
    }
}

// Graphics::WriteTimestamp
pub(crate) unsafe extern "C" fn graphics_write_timestamp(_this: Ptr, query: u32) {
    unsafe {
        if ffi::use_vulkan() {
            ffi::vk_queries_write_timestamp(query);
            return;
        }
        gl(|gl| gl.QueryCounter(query, 36392i32 as u32));
    }
}

// Graphics::QueryAvailable
pub(crate) unsafe extern "C" fn graphics_query_available(_this: Ptr, query: u32) -> bool {
    unsafe {
        if ffi::use_vulkan() {
            return ffi::vk_queries_available(query);
        }
        let mut available: u32 = 0i32 as u32;
        gl(|gl| gl.GetQueryObjectuiv(query, 34919i32 as u32, (&raw mut available).cast()));
        available != (0i32 as u32)
    }
}

// Graphics::QueryResult
pub(crate) unsafe extern "C" fn graphics_query_result(_this: Ptr, query: u32) -> u64 {
    unsafe {
        if ffi::use_vulkan() {
            return ffi::vk_queries_result(query);
        }
        let mut result_2: u64 = 0i32 as u64;
        gl(|gl| gl.GetQueryObjectui64v(query, 34918i32 as u32, (&raw mut result_2).cast()));
        result_2
    }
}

// Graphics::PushDebugGroup
pub(crate) unsafe extern "C" fn graphics_push_debug_group(_this: Ptr, name: Ptr) {
    unsafe {
        if ffi::use_vulkan() {
            ffi::vk_backend_begin_label(name);
            return;
        }
        if (ffi::global_gl_version_4_3()) || (ffi::global_gl_khr_debug()) {
            gl(|gl| {
                gl.PushDebugGroup(
                    33354i32 as u32,
                    0i32 as u32,
                    1i32.wrapping_neg(),
                    name.cast(),
                )
            });
        }
    }
}

// Graphics::PopDebugGroup
pub(crate) unsafe extern "C" fn graphics_pop_debug_group(_this: Ptr) {
    unsafe {
        if ffi::use_vulkan() {
            ffi::vk_backend_end_label();
            return;
        }
        if (ffi::global_gl_version_4_3()) || (ffi::global_gl_khr_debug()) {
            gl(|gl| gl.PopDebugGroup());
        }
    }
}

// Graphics::SetWireframe
pub(crate) unsafe extern "C" fn graphics_set_wireframe(this: Ptr, wireframe: bool) {
    unsafe {
        if (wireframe as i32) != (*this.add(GRAPHICS_WIREFRAME).cast::<bool>() as i32) {
            if !ffi::use_vulkan() {
                gl(|gl| {
                    gl.PolygonMode(
                        1032i32 as u32,
                        (if wireframe { 6913i32 } else { 6914i32 }) as u32,
                    )
                });
            }
            *this.add(GRAPHICS_WIREFRAME).cast::<bool>() = wireframe;
        }
    }
}

// Graphics::SetPointSize
pub(crate) unsafe extern "C" fn graphics_set_point_size(this: Ptr, size: f32) {
    unsafe {
        if size != *this.add(GRAPHICS_POINT_SIZE).cast::<f32>() {
            if !ffi::use_vulkan() {
                gl(|gl| gl.PointSize(size));
            }
            *this.add(GRAPHICS_POINT_SIZE).cast::<f32>() = size;
        }
    }
}

// Graphics::SetScissorRect
pub(crate) unsafe extern "C" fn graphics_set_scissor_rect(
    this: Ptr,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
) {
    unsafe {
        *this.add(GRAPHICS_GL_SCISSOR).cast::<i32>() = x;
        *this.add(GRAPHICS_GL_SCISSOR).wrapping_add(4).cast::<i32>() = y;
        *this.add(GRAPHICS_GL_SCISSOR).wrapping_add(8).cast::<i32>() = width;
        *this.add(GRAPHICS_GL_SCISSOR).wrapping_add(12).cast::<i32>() = height;
        if ffi::use_vulkan() {
            return;
        }
        gl(|gl| gl.Scissor(x, y, width, height));
    }
}

// Graphics::SetViewportOnly
pub(crate) unsafe extern "C" fn graphics_set_viewport_only(
    this: Ptr,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
) {
    unsafe {
        *this.add(GRAPHICS_GL_VIEWPORT).cast::<i32>() = x;
        *this.add(GRAPHICS_GL_VIEWPORT).wrapping_add(4).cast::<i32>() = y;
        *this.add(GRAPHICS_GL_VIEWPORT).wrapping_add(8).cast::<i32>() = width;
        *this
            .add(GRAPHICS_GL_VIEWPORT)
            .wrapping_add(12)
            .cast::<i32>() = height;
        if ffi::use_vulkan() {
            return;
        }
        gl(|gl| gl.Viewport(x, y, width, height));
    }
}

// Graphics::SetViewportIndexed
pub(crate) unsafe extern "C" fn graphics_set_viewport_indexed(
    this: Ptr,
    index: i32,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
) {
    unsafe {
        if index == 0i32 {
            *this.add(GRAPHICS_GL_VIEWPORT).cast::<i32>() = {
                let place = this.add(GRAPHICS_GL_SCISSOR);
                *place.cast::<i32>() = x;
                *place.cast::<i32>()
            };
            *this.add(GRAPHICS_GL_VIEWPORT).wrapping_add(4).cast::<i32>() = {
                let place = this.add(GRAPHICS_GL_SCISSOR).wrapping_add(4);
                *place.cast::<i32>() = y;
                *place.cast::<i32>()
            };
            *this.add(GRAPHICS_GL_VIEWPORT).wrapping_add(8).cast::<i32>() = {
                let place = this.add(GRAPHICS_GL_SCISSOR).wrapping_add(8);
                *place.cast::<i32>() = width;
                *place.cast::<i32>()
            };
            *this
                .add(GRAPHICS_GL_VIEWPORT)
                .wrapping_add(12)
                .cast::<i32>() = {
                let place = this.add(GRAPHICS_GL_SCISSOR).wrapping_add(12);
                *place.cast::<i32>() = height;
                *place.cast::<i32>()
            };
        }
        if ffi::use_vulkan() {
            return;
        }
        gl(|gl| gl.ScissorIndexed(index as u32, x, y, width, height));
        gl(|gl| {
            gl.ViewportIndexedf(
                index as u32,
                x as f32,
                y as f32,
                width as f32,
                height as f32,
            )
        });
    }
}

// Graphics::ClearColorOnly
pub(crate) unsafe extern "C" fn graphics_clear_color_only(this: Ptr) {
    unsafe {
        if ffi::use_vulkan() {
            vk_clear(this, true, false);
            return;
        }
        gl(|gl| gl.Clear(16384i32 as u32));
    }
}

// Graphics::ForgetRenderTargets
pub(crate) unsafe extern "C" fn graphics_forget_render_targets(this: Ptr, texture_name: u32) {
    unsafe {
        {
            let mut i: u64 = 0i32 as u64;
            while i < view::elements::<116>(this.add(GRAPHICS_RENDER_TARGETS)).len() {
                let mut uses: bool = false;
                {
                    let mut a: i32 = 0i32;
                    while a <= 8i32 {
                        {
                            uses = uses
                                || (*(array_element::<4>(
                                    ((view::elements::<116>(this.add(GRAPHICS_RENDER_TARGETS))
                                        .get(i))
                                    .add(CACHED_FRAMEBUFFER_KEY))
                                    .add(RENDER_TARGET_KEY_NAMES),
                                    a as isize,
                                ))
                                .cast::<u32>()
                                    == texture_name);
                        }
                        a = a.wrapping_add(1i32);
                    }
                }
                if uses {
                    if *this.add(GRAPHICS_CURRENT_FBO).cast::<u32>()
                        == *((view::elements::<116>(this.add(GRAPHICS_RENDER_TARGETS)).get(i))
                            .add(CACHED_FRAMEBUFFER_FBO))
                        .cast::<u32>()
                    {
                        if !ffi::use_vulkan() {
                            gl(|gl| gl.BindFramebuffer(36160i32 as u32, 0i32 as u32));
                        }
                        *this.add(GRAPHICS_CURRENT_FBO).cast::<u32>() = 0i32 as u32;
                        {
                            let tmp =
                                std::pin::pin!(Storage::<112>::new(Some(ffi::drop_render_target)));
                            ffi::render_target_assign_2(
                                this.add(GRAPHICS_CURRENT_TARGET),
                                tmp.create(|dst| {
                                    ffi::init_render_target(dst);
                                }),
                            );
                        }
                    }
                    if !ffi::use_vulkan() {
                        gl(|gl| {
                            gl.DeleteFramebuffers(
                                1i32,
                                ((view::elements::<116>(this.add(GRAPHICS_RENDER_TARGETS)).get(i))
                                    .add(CACHED_FRAMEBUFFER_FBO))
                                .cast(),
                            )
                        });
                    }
                    ffi::cached_framebuffer_assign(
                        view::elements::<116>(this.add(GRAPHICS_RENDER_TARGETS)).get(i),
                        view::elements::<116>(this.add(GRAPHICS_RENDER_TARGETS)).back(),
                    );
                    ffi::vector_pop_back(this.add(GRAPHICS_RENDER_TARGETS));
                } else {
                    i = i.wrapping_add(1u64);
                }
            }
        }
    }
}

// Graphics::BindVBO
pub(crate) unsafe extern "C" fn graphics_bind_vbo(this: Ptr, target: i32, val: i32) {
    unsafe {
        {
            match target {
                34962i32 => {
                    ffi::graphics_bind_array_vbo(this, val);
                }
                34963i32 => {
                    ffi::graphics_bind_element_vbo(this, val);
                }
                _ => loop {
                    {
                        'cycle_3: while !false {
                            'body_3: {
                                static ONCE_SDL_ASSERT_DATA: OnceValue<48> = OnceValue::new(None);
                                let sdl_assert_data = ONCE_SDL_ASSERT_DATA.get(|dst| {
                                    {
                                        zero_bytes(dst, 48);
                                        *dst.add(SDL_ASSERT_DATA_ALWAYS_IGNORE).cast::<i32>() =
                                            0i32;
                                        *dst.add(SDL_ASSERT_DATA_TRIGGER_COUNT).cast::<u32>() =
                                            0i32 as u32;
                                        *dst.add(SDL_ASSERT_DATA_CONDITION).cast::<Ptr>() =
                                            c_text(c"false");
                                        *dst.add(SDL_ASSERT_DATA_FILENAME).cast::<Ptr>() = NULL;
                                        *dst.add(SDL_ASSERT_DATA_LINENUM).cast::<i32>() = 0i32;
                                        *dst.add(SDL_ASSERT_DATA_FUNCTION).cast::<Ptr>() = NULL;
                                        *dst.add(SDL_ASSERT_DATA_NEXT).cast::<Ptr>() = NULL;
                                    };
                                });
                                let sdl_assert_state: u32 = ffi::sdl_report_assertion(
                                    sdl_assert_data,
                                    c_text(c"BindVBO"),
                                    c_text(c"Source/Graphics/graphics.cpp"),
                                    840i32,
                                );
                                if (sdl_assert_state as i32) == (SDL_ASSERTION_RETRY as i32) {
                                    break 'body_3;
                                } else {
                                    if (sdl_assert_state as i32) == (SDL_ASSERTION_BREAK as i32) {
                                        ffi::builtin_debugtrap();
                                    }
                                }
                                break 'cycle_3;
                            }
                        }
                    }
                    if !false {
                        break;
                    }
                },
            }
        }
    }
}

// Graphics::UnbindVBO

// Helping function to explicitally unbind a buffer (if it's bound)
// This will prevent the rebind-saving routine from messing up the state.
pub(crate) unsafe extern "C" fn graphics_unbind_vbo(this: Ptr, target: i32, val: i32) {
    unsafe {
        if (target == 34962i32) && (*this.add(GRAPHICS_VBO_ARRAY_BOUND).cast::<i32>() == val) {
            ffi::graphics_bind_vbo(this, 34962i32, 0i32);
        }
        if (target == 34963i32) && (*this.add(GRAPHICS_VBO_ELEMENT_BOUND).cast::<i32>() == val) {
            ffi::graphics_bind_vbo(this, 34963i32, 0i32);
        }
    }
}

// LayoutLeftBound
pub(crate) unsafe extern "C" fn layout_left_bound(graphics: Ptr, where_value: Ptr) {
    unsafe {
        static mut warned: i32 = 0i32;
        if warned < 8i32 {
            {
                crate::logging::Line::new(ERROR, b"__", b"graphics.cpp", 863)
                    .bytes(b"A vertex layout was still bound when the engine's VAO was used (missing EndVertexLayout): ")
                    .c_string(*ffi::global_g_layout_label().cast::<Ptr>())
                    .bytes(b" at ")
                    .c_string(where_value)
                    .newline();
            }
            warned = warned.wrapping_add(1i32);
        }
        ffi::graphics_end_vertex_layout(graphics);
    }
}

// Graphics::BindArrayVBO
pub(crate) unsafe extern "C" fn graphics_bind_array_vbo(this: Ptr, val: i32) {
    unsafe {
        if *this.add(GRAPHICS_VERTEX_LAYOUT_BOUND).cast::<bool>() {
            ffi::layout_left_bound(this, c_text(c"BindArrayVBO"));
        }
        if *this.add(GRAPHICS_VBO_ARRAY_BOUND).cast::<i32>() != val {
            *this.add(GRAPHICS_VBO_ARRAY_BOUND).cast::<i32>() = val;
            if !ffi::use_vulkan() {
                gl(|gl| gl.BindBuffer(34962i32 as u32, val as u32));
            }
        } else {
        }
    }
}

// Graphics::BindElementVBO
pub(crate) unsafe extern "C" fn graphics_bind_element_vbo(this: Ptr, val: i32) {
    unsafe {
        if *this.add(GRAPHICS_VERTEX_LAYOUT_BOUND).cast::<bool>() {
            ffi::layout_left_bound(this, c_text(c"BindElementVBO"));
        }
        if *this.add(GRAPHICS_VBO_ELEMENT_BOUND).cast::<i32>() != val {
            *this.add(GRAPHICS_VBO_ELEMENT_BOUND).cast::<i32>() = val;
            if !ffi::use_vulkan() {
                gl(|gl| gl.BindBuffer(34963i32 as u32, val as u32));
            }
        }
    }
}

// Graphics::startDraw

// Start the scene drawing by clearing and setting the matrixmode
pub(crate) unsafe extern "C" fn graphics_start_draw(
    this: Ptr,
    mut start: crate::view::Components<2>,
    mut end: crate::view::Components<2>,
    screen_type: u32,
) {
    let start = (&raw mut start).cast::<u8>();
    let end = (&raw mut end).cast::<u8>();
    unsafe {
        let _p899 = crate::graphics::frame_timers::gpu_zone(c"Graphics::startDraw()");
        if (screen_type as i32) == (K_RENDER as i32) {
            ffi::graphics_set_viewport(
                this,
                ((*this.add(GRAPHICS_SCENE_DIMS).cast::<i32>() as f32)
                    * *(start.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>())
                    as i32,
                ((*this.add(GRAPHICS_SCENE_DIMS).wrapping_add(4).cast::<i32>() as f32)
                    * *(start.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>())
                    as i32,
                ((*this.add(GRAPHICS_SCENE_DIMS).cast::<i32>() as f32)
                    * *(end.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>())
                    as i32,
                ((*this.add(GRAPHICS_SCENE_DIMS).wrapping_add(4).cast::<i32>() as f32)
                    * *(end.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>())
                    as i32,
            );
        } else {
            if (screen_type as i32) == (K_WINDOW as i32) {
                ffi::graphics_set_viewport(
                    this,
                    ((*this.add(GRAPHICS_WINDOW_DIMS).cast::<i32>() as f32)
                        * *(start.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>())
                        as i32,
                    ((*this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4).cast::<i32>() as f32)
                        * *(start.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>())
                        as i32,
                    ((*this.add(GRAPHICS_WINDOW_DIMS).cast::<i32>() as f32)
                        * *(end.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>())
                        as i32,
                    ((*this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4).cast::<i32>() as f32)
                        * *(end.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>())
                        as i32,
                );
            } else {
                if (screen_type as i32) == (K_TEXTURE as i32) {
                    ffi::graphics_set_viewport(
                        this,
                        *(start.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>()
                            as i32,
                        *(start.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()
                            as i32,
                        *(end.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>()
                            as i32,
                        *(end.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()
                            as i32,
                    );
                }
            }
        }
    }
}

// Graphics::TakeScreenshot
pub(crate) unsafe extern "C" fn graphics_take_screenshot(this: Ptr) {
    unsafe {
        let width: u64 = *this.add(GRAPHICS_WINDOW_DIMS).cast::<i32>() as u64;
        let height: u64 = *this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4).cast::<i32>() as u64;
        let size: u64 = width.wrapping_mul(height);
        let pixels: Ptr = ffi::new_array_unsigned_char(size.wrapping_mul(4i32 as u64));
        ffi::memset(pixels, 0i32, size.wrapping_mul(4i32 as u64));
        // (Overgrowth Online stage 5.0: the window's back buffer, through ReadPixels)
        ffi::graphics_push_render_target(this);
        ffi::graphics_bind_window(this);
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ffi::graphics_read_pixels(
                this,
                tmp.create(|dst| {
                    ffi::init_pixel_rect(dst, 0i32, 0i32, width as i32, height as i32);
                }),
                32993i32 as u32,
                33639i32 as u32,
                pixels,
            );
        }
        ffi::graphics_pop_render_target(this);
        if (*this.add(GRAPHICS_SCREENSHOT_MODE).cast::<u32>() as i32) == (K_GAMEPLAY as i32) {
            let mut index3: i32 = 0i32;
            let mut index4: i32 = 0i32;
            {
                let mut i: u32 = 0i32 as u32;
                while (i as u64) < width.wrapping_mul(height) {
                    {
                        *(array_element::<1>(pixels, index3.wrapping_add(0i32) as isize))
                            .cast::<u8>() =
                            *(array_element::<1>(pixels, index4.wrapping_add(0i32) as isize))
                                .cast::<u8>();
                        *(array_element::<1>(pixels, index3.wrapping_add(1i32) as isize))
                            .cast::<u8>() =
                            *(array_element::<1>(pixels, index4.wrapping_add(1i32) as isize))
                                .cast::<u8>();
                        *(array_element::<1>(pixels, index3.wrapping_add(2i32) as isize))
                            .cast::<u8>() =
                            *(array_element::<1>(pixels, index4.wrapping_add(2i32) as isize))
                                .cast::<u8>();
                        index3 = index3.wrapping_add(3i32);
                        index4 = index4.wrapping_add(4i32);
                    }
                    i = i.wrapping_add(1u32);
                }
            }
            let path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let path = path_storage.create(|dst| {
                ffi::init_basic_string(dst, this.add(GRAPHICS_QUEUED_SCREENSHOT_PATH));
            });
            ffi::basic_string_clear(this.add(GRAPHICS_QUEUED_SCREENSHOT_PATH));
            if view::characters(path).is_empty() {
                {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_assign(
                        path,
                        tmp_2.create(|dst| {
                            ffi::image_export_find_empty_sequential_file(
                                dst,
                                c_text(c"Screenshots/OvergrowthScreenshot"),
                                c_text(c".jpg"),
                            );
                        }),
                    );
                }
            }
            // Overgrowth Online: ".png": lossless (screenshot comparisons), upright and RGB
            if (view::characters(path).len() > (4i32 as u64))
                && (ffi::basic_string_compare(
                    path,
                    view::characters(path).len().wrapping_sub(4i32 as u64),
                    4i32 as u64,
                    c_text(c".png"),
                ) == 0i32)
            {
                ffi::image_export_save_screenshot_png(
                    view::characters(path).first,
                    pixels,
                    width,
                    height,
                );
            } else {
                ffi::image_export_save_jpeg(view::characters(path).first, pixels, width, height);
            }
        } else {
            if (*this.add(GRAPHICS_SCREENSHOT_MODE).cast::<u32>() as i32)
                == (K_TRANSPARENT_GAMEPLAY as i32)
            {
                let path_2_storage =
                    std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let path_2 = path_2_storage.create(|dst| {
                    ffi::image_export_find_empty_sequential_file(
                        dst,
                        c_text(c"Screenshots/OvergrowthScreenshot"),
                        c_text(c".png"),
                    );
                });
                ffi::image_export_save_png_transparent(
                    view::characters(path_2).first,
                    pixels,
                    width,
                    height,
                );
            }
        }
        ffi::delete_unsigned_char(pixels);
    }
}

// Graphics::SwapToScreen

// End the scene drawing by drawing the backbuffer to the screen
pub(crate) unsafe extern "C" fn graphics_swap_to_screen(this: Ptr) {
    unsafe {
        if !(ffi::stack_empty(this.add(GRAPHICS_VIEWPORT_DIMS_STACK))) {
            {
                crate::logging::Line::new(FATAL, b"__", b"graphics.cpp", 965)
                    .bytes(b"Failed assert \x22viewport_dims_stack.empty()\x22")
                    .newline();
            }
        }
        let _p966 = crate::graphics::frame_timers::gpu_zone(c"Graphics::SwapToScreen()");
        // Overgrowth Online: the finished frame, before the swap. After it the back
        // buffer is undefined, and overlays that hook the swap (RivaTuner/Afterburner,
        // Steam) have drawn into it: screenshots came out with their OSD
        if *this.add(GRAPHICS_QUEUED_SCREENSHOT).cast::<i32>() == 2i32 {
            ffi::graphics_take_screenshot(this);
            *this.add(GRAPHICS_QUEUED_SCREENSHOT).cast::<i32>() = 0i32;
            ffi::graphics_set_media_mode(
                this,
                *this
                    .add(GRAPHICS_PRE_SCREENSHOT_MEDIA_MODE_STATE)
                    .cast::<bool>(),
            );
        }
        if ffi::use_vulkan() {
            ffi::vk_draw_present();
            ffi::log_slow_frame();
            if ffi::vk_backend_frames_presented() == VULKAN_GUARD_FRAMES {
                retire_vulkan_start_guard();
            }
        } else {
            ffi::sdl_gl_swap_window(*this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>());
            ffi::log_slow_frame();
        }
        ffi::frame_ring_end_frame();
        if *this.add(GRAPHICS_QUEUED_SCREENSHOT).cast::<i32>() != 0i32 {
            {
                let place = this.add(GRAPHICS_QUEUED_SCREENSHOT);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
            };
        }
        *this.add(GRAPHICS_SETTINGS_CHANGED).cast::<bool>() = false;
    }
}

// Graphics::setViewport

// Set area of screen to draw to
pub(crate) unsafe extern "C" fn graphics_set_viewport(
    this: Ptr,
    startx: i32,
    starty: i32,
    endx: i32,
    endy: i32,
) {
    unsafe {
        *this.add(GRAPHICS_VIEWPORT_DIM).cast::<i32>() = startx;
        *this
            .add(GRAPHICS_VIEWPORT_DIM)
            .wrapping_add(4)
            .cast::<i32>() = starty;
        *this
            .add(GRAPHICS_VIEWPORT_DIM)
            .wrapping_add(8)
            .cast::<i32>() = endx.wrapping_sub(startx);
        *this
            .add(GRAPHICS_VIEWPORT_DIM)
            .wrapping_add(12)
            .cast::<i32>() = endy.wrapping_sub(starty);
        {
            let mut i: i32 = 0i32;
            while i < 4i32 {
                {
                    *(array_element::<4>(this.add(GRAPHICS_GL_VIEWPORT), i as isize))
                        .cast::<i32>() = {
                        let place = array_element::<4>(this.add(GRAPHICS_GL_SCISSOR), i as isize);
                        *place.cast::<i32>() =
                            *(array_element::<4>(this.add(GRAPHICS_VIEWPORT_DIM), i as isize))
                                .cast::<i32>();
                        *place.cast::<i32>()
                    };
                }
                i = i.wrapping_add(1i32);
            }
        }
        if !ffi::use_vulkan() {
            gl(|gl| {
                gl.Scissor(
                    *this.add(GRAPHICS_VIEWPORT_DIM).cast::<i32>(),
                    *this
                        .add(GRAPHICS_VIEWPORT_DIM)
                        .wrapping_add(4)
                        .cast::<i32>(),
                    *this
                        .add(GRAPHICS_VIEWPORT_DIM)
                        .wrapping_add(8)
                        .cast::<i32>(),
                    *this
                        .add(GRAPHICS_VIEWPORT_DIM)
                        .wrapping_add(12)
                        .cast::<i32>(),
                )
            });
            gl(|gl| {
                gl.Viewport(
                    *this.add(GRAPHICS_VIEWPORT_DIM).cast::<i32>(),
                    *this
                        .add(GRAPHICS_VIEWPORT_DIM)
                        .wrapping_add(4)
                        .cast::<i32>(),
                    *this
                        .add(GRAPHICS_VIEWPORT_DIM)
                        .wrapping_add(8)
                        .cast::<i32>(),
                    *this
                        .add(GRAPHICS_VIEWPORT_DIM)
                        .wrapping_add(12)
                        .cast::<i32>(),
                )
            });
        }
    }
}

// Graphics::setAdditiveBlend
pub(crate) unsafe extern "C" fn graphics_set_additive_blend(this: Ptr, additive: bool) {
    unsafe {
        if additive {
            ffi::graphics_set_blend_func_2(this, 770i32, 1i32);
        } else {
            ffi::graphics_set_blend_func_2(this, 770i32, 771i32);
        }
    }
}

// Graphics::SetBlendFunc
pub(crate) unsafe extern "C" fn graphics_set_blend_func(
    this: Ptr,
    src_value: i32,
    dst_value: i32,
    alpha_src: i32,
    alpha_dst: i32,
) {
    unsafe {
        let gl_state: Ptr = this
            .add(GRAPHICS_SHADOW_STATE)
            .add(GRAPHICS_SHADOW_STATE_GL_STATE);
        if (((src_value != *gl_state.add(GL_STATE_BLEND_SRC).cast::<i32>())
            || (dst_value != *gl_state.add(GL_STATE_BLEND_DST).cast::<i32>()))
            || (alpha_src != *gl_state.add(GL_STATE_BLEND_ALPHA_SRC).cast::<i32>()))
            || (alpha_dst != *gl_state.add(GL_STATE_BLEND_ALPHA_DST).cast::<i32>())
        {
            if !ffi::use_vulkan() {
                gl(|gl| {
                    gl.BlendFuncSeparate(
                        src_value as u32,
                        dst_value as u32,
                        alpha_src as u32,
                        alpha_dst as u32,
                    )
                });
            }
            *gl_state.add(GL_STATE_BLEND_SRC).cast::<i32>() = src_value;
            *gl_state.add(GL_STATE_BLEND_DST).cast::<i32>() = dst_value;
            *gl_state.add(GL_STATE_BLEND_ALPHA_SRC).cast::<i32>() = alpha_src;
            *gl_state.add(GL_STATE_BLEND_ALPHA_DST).cast::<i32>() = alpha_dst;
        }
    }
}

// Graphics::setDepthFunc
pub(crate) unsafe extern "C" fn graphics_set_depth_func(this: Ptr, type_value: i32) {
    unsafe {
        if *this
            .add(GRAPHICS_SHADOW_STATE)
            .add(GRAPHICS_SHADOW_STATE_DEPTH_FUNC_UNSET)
            .cast::<bool>()
            || (type_value
                != *this
                    .add(GRAPHICS_SHADOW_STATE)
                    .add(GRAPHICS_SHADOW_STATE_DEPTH_FUNC_TYPE)
                    .cast::<i32>())
        {
            // Overgrowth Online (GL 4.6 stage 4a): reversed-Z, nearer is greater. The engine
            // asks in the usual terms (LESS = nearer passes) and gets the reversed test
            let mut reversed: u32 = type_value as u32;
            {
                match type_value {
                    513i32 => {
                        reversed = 516i32 as u32;
                    }
                    515i32 => {
                        reversed = 518i32 as u32;
                    }
                    516i32 => {
                        reversed = 513i32 as u32;
                    }
                    518i32 => {
                        reversed = 515i32 as u32;
                    }
                    _ => {}
                }
            }
            if !ffi::use_vulkan() {
                gl(|gl| gl.DepthFunc(reversed));
            }
            *this
                .add(GRAPHICS_SHADOW_STATE)
                .add(GRAPHICS_SHADOW_STATE_DEPTH_FUNC_TYPE)
                .cast::<i32>() = type_value;
            *this
                .add(GRAPHICS_SHADOW_STATE)
                .add(GRAPHICS_SHADOW_STATE_DEPTH_FUNC_UNSET)
                .cast::<bool>() = false;
        }
    }
}

// Graphics::Graphics
pub(crate) unsafe extern "C" fn initialize_graphics_graphics(this: Ptr) {
    unsafe {
        *this.add(GRAPHICS_GL_LIB_LOADED).cast::<bool>() = false;
        *this.add(GRAPHICS_GL_CONTEXT).cast::<Ptr>() = NULL;
        *this.add(GRAPHICS_ACTIVE_VERTEX_ATTRIB_ARRAYS).cast::<u32>() = 0i32 as u32;
        *this.add(GRAPHICS_WANTED_VERTEX_ATTRIB_ARRAYS).cast::<u32>() = 0i32 as u32;
        *this.add(GRAPHICS_MAX_VERTEX_ATTRIB_ARRAYS).cast::<i32>() = 0i32;
        *this.add(GRAPHICS_SHADER).cast::<Ptr>() = c_text(c"post");
        *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>() = NULL;
        *this.add(GRAPHICS_DEPTH_PREPASS).cast::<bool>() = true;
        *this.add(GRAPHICS_SHADOW_SIZE).cast::<f32>() = 20_f32;
        *this.add(GRAPHICS_CASCADE_SHADOW_RES).cast::<u32>() = 4096i32 as u32;
        *this.add(GRAPHICS_SHADOW_RES).cast::<u32>() = 1024i32.wrapping_mul(2i32) as u32;
        *this.add(GRAPHICS_VBO_ARRAY_BOUND).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(GRAPHICS_VBO_ELEMENT_BOUND).cast::<i32>() = 1i32.wrapping_neg();
        *this
            .add(GRAPHICS_MULTISAMPLE_FRAMEBUFFER_EXISTS)
            .cast::<bool>() = false;
        *this.add(GRAPHICS_FRAMEBUFFER_EXISTS).cast::<bool>() = false;
        *this.add(GRAPHICS_OLD_FSAA_SAMPLES).cast::<i32>() = 0i32;
        *this.add(GRAPHICS_OLD_POST_EFFECTS_ENABLE).cast::<bool>() = false;
        *this.add(GRAPHICS_FIRST_LOAD).cast::<bool>() = true;
        *this.add(GRAPHICS_INITIALIZED).cast::<bool>() = false;
        *this.add(GRAPHICS_SETTINGS_CHANGED).cast::<bool>() = false;
        *this.add(GRAPHICS_CURRENT_FBO).cast::<u32>() = 0i32 as u32;
        *this.add(GRAPHICS_CURRENT_DRAW_COUNT).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(GRAPHICS_POINT_SIZE).cast::<f32>() = -1.0f32;
        *this.add(GRAPHICS_WIREFRAME).cast::<bool>() = false;
        *this.add(GRAPHICS_MAX_UNIFORM_BLOCK_SIZE).cast::<i32>() = 0i32;
        *this.add(GRAPHICS_MAX_TEXTURE_BUFFER_SIZE).cast::<i32>() = 0i32;
        *this.add(GRAPHICS_OLD_RENDER_DIMS).cast::<i32>() = 0i32;
        *this
            .add(GRAPHICS_OLD_RENDER_DIMS)
            .wrapping_add(4)
            .cast::<i32>() = 0i32;
        ffi::graphics_config_set_detail_object_decals(this.add(GRAPHICS_CONFIG), true);
        ffi::graphics_config_set_detail_object_shadows(this.add(GRAPHICS_CONFIG), true);
        ffi::graphics_config_set_detail_object_lowres(this.add(GRAPHICS_CONFIG), false);
        ffi::graphics_config_set_simple_fog(this.add(GRAPHICS_CONFIG), false);
        ffi::graphics_config_set_split_screen(this.add(GRAPHICS_CONFIG), false);
        ffi::graphics_config_set_fsaa_samples(this.add(GRAPHICS_CONFIG), 0i32);
        ffi::graphics_config_set_anisotropy(this.add(GRAPHICS_CONFIG), 0i32 as f32);
        ffi::graphics_config_set_target_monitor(this.add(GRAPHICS_CONFIG), 0i32);
        ffi::graphics_config_set_fullscreen(this.add(GRAPHICS_CONFIG), K_WINDOWED);
        ffi::graphics_config_set_v_sync(this.add(GRAPHICS_CONFIG), false);
        ffi::graphics_config_set_limit_fps_in_game(this.add(GRAPHICS_CONFIG), false);
        ffi::graphics_config_set_max_frame_rate(this.add(GRAPHICS_CONFIG), 60i32);
        *this
            .add(GRAPHICS_CONFIG)
            .add(GRAPHICS_CONFIG_DYNAMIC_CHARACTER_CUBEMAP)
            .cast::<bool>() = false;
        *this
            .add(GRAPHICS_SHADOW_STATE)
            .add(GRAPHICS_SHADOW_STATE_DEPTH_FUNC_UNSET)
            .cast::<bool>() = true;
        *this.add(GRAPHICS_MEDIA_MODE).cast::<bool>() = false;
        ffi::memset(
            this.add(GRAPHICS_SHADOW_STATE)
                .add(GRAPHICS_SHADOW_STATE_CLIENT_STATES),
            0i32,
            11u64,
        );
        *this
            .add(GRAPHICS_SHADOW_STATE)
            .add(GRAPHICS_SHADOW_STATE_CLIENT_ACTIVE_TEXTURES)
            .cast::<i32>() = 0i32;
    }
}

// Graphics::Initialize
pub(crate) unsafe extern "C" fn graphics_initialize(this: Ptr) {
    unsafe {
        *this.add(GRAPHICS_INITIALIZED).cast::<bool>() = true;
    }
}

// Graphics::GetShaderNames
pub(crate) unsafe extern "C" fn graphics_get_shader_names(this: Ptr, preload_shaders: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(ffi::map_at(
                preload_shaders,
                tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, *this.add(GRAPHICS_SHADER).cast::<Ptr>());
                }),
            ))
            .cast::<i32>() = 0i32;
        }
        if ffi::temporal_enabled() {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *(ffi::map_at(
                    preload_shaders,
                    tmp_2.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"taa #MOTION"));
                    }),
                ))
                .cast::<i32>() = 0i32;
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *(ffi::map_at(
                    preload_shaders,
                    tmp_3.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"taa #RESOLVE"));
                    }),
                ))
                .cast::<i32>() = 0i32;
            }
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *(ffi::map_at(
                    preload_shaders,
                    tmp_4.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"taa #SHARPEN"));
                    }),
                ))
                .cast::<i32>() = 0i32;
            }
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *(ffi::map_at(
                    preload_shaders,
                    tmp_5.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"taa #REACTIVE"));
                    }),
                ))
                .cast::<i32>() = 0i32;
            }
        }
    }
}

// Graphics::WindowResized
pub(crate) unsafe extern "C" fn graphics_window_resized(
    this: Ptr,
    _value: crate::view::WindowSize,
) {
    unsafe {
        if (ffi::graphics_config_full_screen(this.add(GRAPHICS_CONFIG)) as i32)
            == (K_WINDOWED as i32)
        {
            ffi::graphics_check_for_window_resize(this);
        }
    }
}

// Graphics::Dispose
pub(crate) unsafe extern "C" fn graphics_dispose(this: Ptr) {
    unsafe {
        ffi::texture_ref_clear(this.add(GRAPHICS_STATIC_SHADOW_DEPTH_REF));
        ffi::texture_ref_clear(this.add(GRAPHICS_CASCADE_SHADOW_DEPTH_REF));
        ffi::texture_ref_clear(this.add(GRAPHICS_CASCADE_SHADOW_COLOR_REF));
        ffi::texture_ref_clear(this.add(GRAPHICS_SCREEN_COLOR_TEX));
        ffi::texture_ref_clear(this.add(GRAPHICS_SCREEN_VEL_TEX));
        ffi::texture_ref_clear(this.add(GRAPHICS_SCREEN_DEPTH_TEX));
        ffi::texture_ref_clear(this.add(GRAPHICS_SCREEN_MV_TEX));
        ffi::texture_ref_clear(this.add(GRAPHICS_SCREEN_RR_ALBEDO_TEX));
        ffi::texture_ref_clear(this.add(GRAPHICS_SCREEN_RR_SPECULAR_TEX));
        ffi::texture_ref_clear(this.add(GRAPHICS_SCREEN_RR_NORMAL_TEX));
        *this.add(GRAPHICS_RR_GUIDES).cast::<bool>() = false;
        ffi::texture_ref_clear(this.add(GRAPHICS_POST_COLOR_TEX));
        ffi::texture_ref_clear(
            this.add(GRAPHICS_POST_EFFECTS)
                .add(POST_EFFECTS_TEMP_SCREEN_TEX),
        );
        ffi::texture_ref_clear(
            this.add(GRAPHICS_POST_EFFECTS)
                .add(POST_EFFECTS_TONE_MAPPED_TEX),
        );
        ffi::texture_ref_clear(
            this.add(GRAPHICS_POST_EFFECTS)
                .add(POST_EFFECTS_MOTION_BLUR_TEX),
        );
        if ffi::use_vulkan() {
            let presented = ffi::vk_backend_frames_presented();
            ffi::vk_backend_shutdown();
            // Closing the menu normally can take less than 120 frames. Keep
            // the recovery file until shutdown returns, and preserve it on a
            // failed start with no successful presentation.
            if (1..VULKAN_GUARD_FRAMES).contains(&presented) {
                retire_vulkan_start_guard();
            }
        }
        if !(*this.add(GRAPHICS_GL_CONTEXT).cast::<Ptr>()).is_null() {
            super::drivers::detach_gl();
            ffi::sdl_gl_delete_context(*this.add(GRAPHICS_GL_CONTEXT).cast::<Ptr>());
            *this.add(GRAPHICS_GL_CONTEXT).cast::<Ptr>() = NULL;
        }
        if !(*this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>()).is_null() {
            ffi::sdl_destroy_window(*this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>());
            *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>() = NULL;
        }
    }
}

// glErrorString
pub(crate) unsafe extern "C" fn gl_error_string(err_code: u32) -> Ptr {
    {
        {
            match err_code {
                key if key == (0i32 as u32) => c_text(c"No error"),
                key if key == (1280i32 as u32) => c_text(c"Invalid enum"),
                key if key == (1281i32 as u32) => c_text(c"Invalid value"),
                key if key == (1282i32 as u32) => c_text(c"Invalid operation"),
                key if key == (1286i32 as u32) => c_text(c"Invalid framebuffer operation"),
                key if key == (1285i32 as u32) => c_text(c"Out of memory"),
                key if key == (1284i32 as u32) => c_text(c"Stack underflow"),
                key if key == (1283i32 as u32) => c_text(c"Stack overflow"),
                _ => c_text(c"Unknown GL error code"),
            }
        }
    }
}

// CheckGLError
pub(crate) unsafe extern "C" fn check_gl_error(line: i32, file: Ptr, exterrmsg: Ptr) -> bool {
    unsafe {
        if ffi::use_vulkan() {
            return false;
        }
        let mut err_code: u32 = 0u32;
        let mut err_string: Ptr = NULL;
        err_code = gl(|gl| gl.GetError());
        if err_code != (0i32 as u32) {
            err_string = ffi::gl_error_string(err_code);
            let error_msg_storage = std::pin::pin!(Storage::<1024>::new(None));
            let error_msg = error_msg_storage.zeroed();
            let mut i: i32 = 0i32;
            let mut last_slash: i32 = 0i32;
            while (*(array_element::<1>(file, i as isize)).cast::<i8>() as i32) != (0i8 as i32) {
                if ((*(array_element::<1>(file, i as isize)).cast::<i8>() as i32) == (92i8 as i32))
                    || ((*(array_element::<1>(file, i as isize)).cast::<i8>() as i32)
                        == (47i8 as i32))
                {
                    last_slash = i.wrapping_add(1i32);
                }
                i = i.wrapping_add(1i32);
            }
            if !exterrmsg.is_null() {
                ffi::format_string(
                    error_msg,
                    1024i32,
                    c_text(c"%s\x0a%s"),
                    exterrmsg,
                    err_string,
                );
            } else {
                ffi::format_string_2(
                    error_msg,
                    1024i32,
                    c_text(c"On line %d of %s: \x0a%s"),
                    line,
                    array_element::<1>(file, last_slash as isize),
                    err_string,
                );
            }
            ffi::display_error(c_text(c"OpenGL error"), error_msg);
            true
        } else {
            false
        }
    }
}

// CheckGLErrorStr
pub(crate) unsafe extern "C" fn check_gl_error_str(output_2: Ptr, length: u32) -> bool {
    unsafe {
        if ffi::use_vulkan() {
            return false;
        }
        let mut err_code: u32 = 0u32;
        let mut err_string: Ptr = NULL;
        err_code = gl(|gl| gl.GetError());
        if err_code != (0i32 as u32) {
            err_string = ffi::gl_error_string(err_code);
            ffi::format_string_3(output_2, length as i32, c_text(c"%s"), err_string);
            return true;
        }
        false
    }
}

// Graphics::BlitDepthBuffer
pub(crate) unsafe extern "C" fn graphics_blit_depth_buffer(this: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_program(
                ffi::shaders_instance(),
                ffi::shaders_return_program(
                    ffi::shaders_instance(),
                    tmp.create(|dst| {
                        ffi::init_basic_string_2(dst, *this.add(GRAPHICS_SHADER).cast::<Ptr>());
                    }),
                ),
            );
        }
        let state_storage = std::pin::pin!(Storage::<20>::new(None));
        let state = state_storage.create(|dst| {
            ffi::init_gl_state(dst);
        });
        *state.add(GL_STATE_DEPTH_TEST).cast::<bool>() = true;
        *state.add(GL_STATE_DEPTH_WRITE).cast::<bool>() = true;
        *state.add(GL_STATE_BLEND).cast::<bool>() = false;
        *state.add(GL_STATE_CULL_FACE).cast::<bool>() = false;
        ffi::graphics_set_gl_state(this, state);
        // The above code is here to fix a mysterious problem
        // (Overgrowth Online stage 5.0: through BlitRenderTarget)
        let all_storage = std::pin::pin!(Storage::<16>::new(None));
        let all = all_storage.create(|dst| {
            ffi::init_pixel_rect(
                dst,
                0i32,
                0i32,
                *this.add(GRAPHICS_SCENE_DIMS).cast::<i32>(),
                *this.add(GRAPHICS_SCENE_DIMS).wrapping_add(4).cast::<i32>(),
            );
        });
        ffi::graphics_blit_render_target(
            this,
            this.add(GRAPHICS_MULTISAMPLE_TARGET),
            0i32,
            all,
            this.add(GRAPHICS_SCENE_TARGET),
            0i32,
            all,
            true,
        );
        ffi::shaders_no_program(ffi::shaders_instance());
    }
}

pub(crate) fn apply_vsync(val: bool) {
    if ffi::use_vulkan() {
        ffi::vk_backend_set_vsync(val);
    } else if val {
        if ffi::sdl_gl_set_swap_interval(-1) == -1 {
            ffi::sdl_gl_set_swap_interval(1);
        }
    } else {
        ffi::sdl_gl_set_swap_interval(0);
    }
}

// Graphics::SetAnisotropy
pub(crate) unsafe extern "C" fn graphics_set_anisotropy(this: Ptr, val: f32) {
    unsafe {
        if (ffi::use_vulkan() || (ffi::global_gl_version_4_6()))
            || (ffi::global_gl_ext_texture_filter_anisotropic())
        {
            static ONCE_MAX_ANISOTROPY: OnceValue<4> = OnceValue::new(None);
            let max_anisotropy = ONCE_MAX_ANISOTROPY.get(|dst| {
                *dst.cast::<f32>() = -1.0f32;
            });
            if *max_anisotropy.cast::<f32>() == -1.0f32 {
                resources::get_floatv(34047i32 as u32, max_anisotropy);
            }
            // set it on whichever texture happened to be bound)
            ffi::graphics_config_set_anisotropy(
                this.add(GRAPHICS_CONFIG),
                crate::math::scalar::minimum::<f32>(val, (max_anisotropy).cast::<f32>().read()),
            );
        } else {
            ffi::graphics_config_set_anisotropy(this.add(GRAPHICS_CONFIG), 0.0f32);
        }
    }
}

// GetDrawableSize

// The window's size in pixels, on either renderer (Overgrowth Online stage 5.2)
pub(crate) unsafe extern "C" fn get_drawable_size(window: Ptr, w: Ptr, h: Ptr) {
    unsafe {
        if ffi::use_vulkan() {
            ffi::vk_backend_get_drawable_size(window, w, h);
        } else {
            ffi::sdl_gl_get_drawable_size(window, w, h);
        }
    }
}

// SDL_GL_SetAttributeErrCheck
pub(crate) unsafe extern "C" fn sdl_gl_set_attribute_err_check(attr: u32, value: i32) {
    unsafe {
        if ffi::sdl_gl_set_attribute(attr, value) != 0i32 {
            ffi::fatal_error(
                c_text(c"Error"),
                c_text(c"Could not set SDL_GL_attribute %d"),
                attr as i32,
            );
        }
    }
}

// amd_debug_callback
extern "system" fn amd_debug_callback(
    _id: u32,
    _category: u32,
    _severity: u32,
    _length: i32,
    message: *const std::ffi::c_char,
    _user_param: *mut std::ffi::c_void,
) {
    if message.is_null() {
        return;
    }
    let message = message.cast_mut().cast::<u8>();
    unsafe {
        {
            crate::logging::Line::new(WARNING, b"__", b"graphics.cpp", 1333)
                .c_string(message)
                .newline();
        }
        if *ffi::global_g_opengl_callback_error_dialog().cast::<bool>() {
            ffi::display_error(c_text(c"GL debug error"), message);
        }
    }
}

// arb_debug_enum_string
pub(crate) unsafe extern "C" fn arb_debug_enum_string(val: u32) -> Ptr {
    {
        {
            match val {
                key if key == (33350i32 as u32) => c_text(c"Source: API"),
                key if key == (33351i32 as u32) => c_text(c"Source: Window System"),
                key if key == (33352i32 as u32) => c_text(c"Source: Shader Compiler"),
                key if key == (33353i32 as u32) => c_text(c"Source: Third Party"),
                key if key == (33354i32 as u32) => c_text(c"Source: Application"),
                key if key == (33355i32 as u32) => c_text(c"Source: Other"),
                key if key == (33356i32 as u32) => c_text(c"Type: Error"),
                key if key == (33357i32 as u32) => c_text(c"Type: Deprecated Behavior"),
                key if key == (33358i32 as u32) => c_text(c"Type: Undefined Behavior"),
                key if key == (33359i32 as u32) => c_text(c"Type: Portability"),
                key if key == (33360i32 as u32) => c_text(c"Type: Performance"),
                key if key == (33361i32 as u32) => c_text(c"Type: Other"),
                key if key == (37190i32 as u32) => c_text(c"Severity: High"),
                key if key == (37191i32 as u32) => c_text(c"Severity: Medium"),
                key if key == (37192i32 as u32) => c_text(c"Severity: Low"),
                _ => c_text(c"Unknown ARB Debug Enum"),
            }
        }
    }
}

// NoteGLDebugMessage
pub(crate) unsafe extern "C" fn note_gl_debug_message(type_value: u32, id: u32, message: Ptr) {
    unsafe {
        if ((type_value != (33356i32 as u32)) && (type_value != (33358i32 as u32)))
            && (type_value != (33357i32 as u32))
        {
            return;
        }
        {
            let place = ffi::global_g_gl_debug_problem_count();
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
        };
        let key_value_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let key_value = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            key_value_storage.create(|dst| {
                ffi::std_add_2(
                    dst,
                    tmp_2.create(|dst| {
                        ffi::std_add(
                            dst,
                            tmp.create(|dst| {
                                ffi::std_to_string(dst, id);
                            }),
                            c_text(c": "),
                        );
                    }),
                    tmp_4.create(|dst| {
                        ffi::basic_string_substr(
                            dst,
                            tmp_3.create(|dst| {
                                ffi::init_basic_string_2(
                                    dst,
                                    if !message.is_null() {
                                        message
                                    } else {
                                        c_text(c"")
                                    },
                                );
                            }),
                            0i32 as u64,
                            200i32 as u64,
                        );
                    }),
                );
            })
        };
        if (ffi::map_size(ffi::global_g_gl_debug_problems()) < (64i32 as u64))
            || (ffi::map_count(ffi::global_g_gl_debug_problems(), key_value) != 0u64)
        {
            let occurrences: i32 = {
                let place = ffi::map_at_2(ffi::global_g_gl_debug_problems(), key_value);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                *place.cast::<i32>()
            };
            if (type_value == (33356i32 as u32)) && (occurrences == 1i32) {
                {
                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    crate::logging::Line::new(ERROR, b"__", b"graphics.cpp", 1391)
                        .bytes(b"OpenGL driver error call stack for ")
                        .text(key_value)
                        .bytes(b"\x0a")
                        .text(tmp_6.create(|dst| {
                            ffi::generate_stacktrace(dst);
                        }))
                        .newline();
                }
            }
        }
    }
}

// GLDebugOutputAlive
pub(crate) unsafe extern "C" fn gl_debug_output_alive() -> bool {
    unsafe { *ffi::global_g_gl_debug_alive().cast::<bool>() }
}

// GLDebugProblemCount
pub(crate) unsafe extern "C" fn gl_debug_problem_count() -> i32 {
    unsafe { *ffi::global_g_gl_debug_problem_count().cast::<i32>() }
}

// GLDebugProblems
pub(crate) unsafe extern "C" fn gl_debug_problems(output: Ptr) -> Ptr {
    unsafe {
        ffi::init_map(output, ffi::global_g_gl_debug_problems());
        output
    }
}

// arb_debug_callback
extern "system" fn arb_debug_callback(
    source: u32,
    type_value: u32,
    id: u32,
    severity: u32,
    _length: i32,
    message: *const std::ffi::c_char,
    _user_param: *mut std::ffi::c_void,
) {
    if message.is_null() {
        return;
    }
    let message = message.cast_mut().cast::<u8>();
    unsafe {
        if ((source == (33354i32 as u32)) && (type_value == (33384i32 as u32)))
            && (id == (20303i32 as u32))
        {
            *ffi::global_g_gl_debug_alive().cast::<bool>() = true;
            return;
        }
        let k_buf_size: i32 = 1024i32;
        let buf_storage = std::pin::pin!(Storage::<1024>::new(None));
        let buf = buf_storage.zeroed();
        ffi::format_string_6(
            buf,
            k_buf_size,
            c_text(c"%s\x0a%s\x0aID: %d\x0a%s\x0a%s"),
            ffi::arb_debug_enum_string(source),
            ffi::arb_debug_enum_string(type_value),
            id,
            ffi::arb_debug_enum_string(severity),
            message,
        );
        if ((source == (33350i32 as u32)) && (type_value == (33361i32 as u32)))
            && (id == (131185i32 as u32))
        {
            return;
        }
        if (source == (33350i32 as u32)) && (id == (131186i32 as u32)) {
            return;
        }
        if ((source == (33350i32 as u32)) && (type_value == (33360i32 as u32)))
            && (id == (131218i32 as u32))
        {
            return;
        }
        if ((source == (33350i32 as u32)) && (type_value == (33360i32 as u32)))
            && (id == (2i32 as u32))
        {
            return;
        }
        if ((source == (33350i32 as u32)) && (type_value == (33360i32 as u32)))
            && (id == (131154i32 as u32))
        {
            return;
        }
        {
            crate::logging::Line::new(WARNING, b"__", b"graphics.cpp", 1443)
                .c_string(buf)
                .newline();
        }
        ffi::note_gl_debug_message(type_value, id, message);
        if *ffi::global_g_opengl_callback_error_dialog().cast::<bool>() {
            ffi::display_error(c_text(c"GL debug error"), buf);
        }
    }
}

// Graphics::InitScreen

// Set up the screen
pub(crate) unsafe extern "C" fn graphics_init_screen(this: Ptr) {
    unsafe {
        let _p1454 = crate::graphics::frame_timers::zone(c"Graphics::InitScreen");
        let textures: Ptr = ffi::textures_instance();
        let shaders: Ptr = ffi::shaders_instance();
        if *this.add(GRAPHICS_FIRST_LOAD).cast::<bool>() {
            let n_video_driver: i32 = ffi::sdl_get_num_video_drivers();
            {
                crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 1460)
                    .bytes(b"There are ")
                    .number((n_video_driver) as i32)
                    .bytes(b" available video drivers.")
                    .newline();
            }
            {
                crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 1461)
                    .bytes(b"Video drivers are following:")
                    .newline();
            }
            {
                let mut i: i32 = 0i32;
                while i < n_video_driver {
                    {
                        {
                            crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 1464)
                                .bytes(b"Video driver ")
                                .number((i) as i32)
                                .bytes(b": ")
                                .c_string(ffi::sdl_get_video_driver(i))
                                .newline();
                        }
                    }
                    i = i.wrapping_add(1i32);
                }
            }
            // Initialize default video driver
            if ffi::sdl_video_init(NULL) < 0i32 {
                ffi::fatal_error_2(
                    c_text(c"Error"),
                    c_text(c"Could not initialize default video driver"),
                );
            } else {
                {
                    crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 1471)
                        .bytes(b"Initialized video driver: ")
                        .c_string(ffi::sdl_get_current_video_driver())
                        .newline();
                }
            }
            // GL attributes are set either way: a failed Vulkan start makes a GL window.) A
            // Vulkan start that never reached its first frames (the game or the driver died
            // there) makes the next start OpenGL's, saved in the config (stage 5.8)
            let renderer_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let renderer = {
                renderer_storage.create(|dst| {
                    ffi::string_variant_str(
                        dst,
                        crate::internal::config::lookup::global_value("renderer"),
                    );
                })
            };
            let mut want_vulkan: bool = ffi::std_equal(renderer, c_text(c"vulkan"))
                || ffi::std_equal(renderer, c_text(c"auto"));
            if {
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                want_vulkan
                    && (ffi::fileexists(
                        view::characters(tmp_6.create(|dst| {
                            ffi::vulkan_start_guard(dst);
                        }))
                        .first,
                    ) == 0i32)
            } {
                {
                    crate::logging::Line::new(ERROR, b"__", b"graphics.cpp", 1481)
                        .bytes(b"The last Vulkan start didn't reach its first frames: OpenGL from now on (Settings, Graphics, Renderer)")
                        .newline();
                }
                {
                    let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::deletefile(
                        view::characters(tmp_8.create(|dst| {
                            ffi::vulkan_start_guard(dst);
                        }))
                        .first,
                    );
                }
                {
                    let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::string_variant_assign(
                        ffi::config_get_ref(ffi::global_config(), c_text(c"renderer")),
                        tmp_9.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"gl"));
                        }),
                    );
                }
                {
                    let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::config_save(
                        ffi::global_config(),
                        tmp_10.create(|dst| {
                            ffi::get_config_path(dst);
                        }),
                    );
                }
                want_vulkan = false;
            }
            if want_vulkan {
                {
                    let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::createfile(
                        view::characters(tmp_11.create(|dst| {
                            ffi::vulkan_start_guard(dst);
                        }))
                        .first,
                    );
                }
            }
            crate::globals::select_vulkan(want_vulkan && ffi::vk_backend_load_vulkan());
            // Set GL attributes
            ffi::sdl_gl_set_attribute_err_check(SDL_GL_RED_SIZE, 8i32);
            ffi::sdl_gl_set_attribute_err_check(SDL_GL_GREEN_SIZE, 8i32);
            ffi::sdl_gl_set_attribute_err_check(SDL_GL_BLUE_SIZE, 8i32);
            ffi::sdl_gl_set_attribute_err_check(SDL_GL_ALPHA_SIZE, 8i32);
            ffi::sdl_gl_set_attribute_err_check(SDL_GL_DEPTH_SIZE, 24i32);
            ffi::sdl_gl_set_attribute_err_check(SDL_GL_DOUBLEBUFFER, 1i32);
            ffi::sdl_gl_set_attribute_err_check(
                SDL_GL_CONTEXT_PROFILE_MASK,
                SDL_GL_CONTEXT_PROFILE_CORE as i32,
            );
            ffi::sdl_gl_set_attribute_err_check(SDL_GL_CONTEXT_MAJOR_VERSION, 4i32);
            ffi::sdl_gl_set_attribute_err_check(SDL_GL_CONTEXT_MINOR_VERSION, 6i32);
            ffi::sdl_gl_set_attribute_err_check(SDL_GL_FRAMEBUFFER_SRGB_CAPABLE, 1i32);
            let gl_debug_context: bool = { crate::internal::config::lookup::boolean("gl_debug") };
            if gl_debug_context {
                ffi::sdl_gl_set_attribute_err_check(
                    SDL_GL_CONTEXT_FLAGS,
                    SDL_GL_CONTEXT_DEBUG_FLAG as i32,
                );
            }
            // MSAA is handled later with renderbuffers and fbo
            ffi::sdl_gl_set_attribute_err_check(SDL_GL_MULTISAMPLEBUFFERS, false as i32);
            ffi::sdl_gl_set_attribute_err_check(SDL_GL_MULTISAMPLESAMPLES, 0i32);
            {
                crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 1518)
                    .bytes(b"Attribute group 1 set")
                    .newline();
            }
            // Create window
            let window_title: Ptr = c_text(c"Lichenthrope");
            let mut window_flags: u32 = 0i32 as u32;
            let mut target_monitor: i32 =
                ffi::graphics_config_target_monitor(this.add(GRAPHICS_CONFIG));
            if target_monitor >= ffi::config_get_monitor_count(ffi::global_config()) {
                target_monitor =
                    (ffi::config_get_monitor_count(ffi::global_config())).wrapping_sub(1i32);
                ffi::string_variant_assign_2(
                    ffi::config_get_ref(ffi::global_config(), c_text(c"target_monitor")),
                    target_monitor,
                );
            }
            *this.add(GRAPHICS_CURRENT_FULLSCREEN_TYPE).cast::<u32>() =
                ffi::graphics_config_full_screen(this.add(GRAPHICS_CONFIG));
            'choice_2: {
                match ffi::graphics_config_full_screen(this.add(GRAPHICS_CONFIG)) as i32 {
                    key if key == (K_WINDOWED as i32) => {
                        {
                            window_flags = window_flags | SDL_WINDOW_RESIZABLE;
                            *this.add(GRAPHICS_WINDOW_DIMS).cast::<i32>() =
                                ffi::graphics_config_screen_width(this.add(GRAPHICS_CONFIG));
                            *this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4).cast::<i32>() =
                                ffi::graphics_config_screen_height(this.add(GRAPHICS_CONFIG));
                            break 'choice_2;
                        }
                        {
                            window_flags = window_flags | SDL_WINDOW_FULLSCREEN;
                            *this.add(GRAPHICS_WINDOW_DIMS).cast::<i32>() =
                                ffi::graphics_config_screen_width(this.add(GRAPHICS_CONFIG));
                            *this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4).cast::<i32>() =
                                ffi::graphics_config_screen_height(this.add(GRAPHICS_CONFIG));
                            break 'choice_2;
                        }
                        {
                            window_flags = window_flags | SDL_WINDOW_BORDERLESS;
                            *this.add(GRAPHICS_WINDOW_DIMS).cast::<i32>() =
                                ffi::graphics_config_screen_width(this.add(GRAPHICS_CONFIG));
                            *this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4).cast::<i32>() =
                                ffi::graphics_config_screen_height(this.add(GRAPHICS_CONFIG));
                            break 'choice_2;
                        }
                        {
                            window_flags = window_flags | SDL_WINDOW_BORDERLESS;
                            let display_mode_storage = std::pin::pin!(Storage::<24>::new(None));
                            let display_mode = display_mode_storage.create(|dst| {
                                zero_bytes(dst, 24);
                            });
                            ffi::sdl_get_current_display_mode(target_monitor, display_mode);
                            *this.add(GRAPHICS_WINDOW_DIMS).cast::<i32>() =
                                *display_mode.add(SDL_DISPLAY_MODE_W).cast::<i32>();
                            *this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4).cast::<i32>() =
                                *display_mode.add(SDL_DISPLAY_MODE_H).cast::<i32>();
                        }
                    }
                    key if key == (K_FULLSCREEN as i32) => {
                        {
                            window_flags = window_flags | SDL_WINDOW_FULLSCREEN;
                            *this.add(GRAPHICS_WINDOW_DIMS).cast::<i32>() =
                                ffi::graphics_config_screen_width(this.add(GRAPHICS_CONFIG));
                            *this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4).cast::<i32>() =
                                ffi::graphics_config_screen_height(this.add(GRAPHICS_CONFIG));
                            break 'choice_2;
                        }
                        {
                            window_flags = window_flags | SDL_WINDOW_BORDERLESS;
                            *this.add(GRAPHICS_WINDOW_DIMS).cast::<i32>() =
                                ffi::graphics_config_screen_width(this.add(GRAPHICS_CONFIG));
                            *this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4).cast::<i32>() =
                                ffi::graphics_config_screen_height(this.add(GRAPHICS_CONFIG));
                            break 'choice_2;
                        }
                        {
                            window_flags = window_flags | SDL_WINDOW_BORDERLESS;
                            let display_mode_storage_2 = std::pin::pin!(Storage::<24>::new(None));
                            let display_mode = display_mode_storage_2.create(|dst| {
                                zero_bytes(dst, 24);
                            });
                            ffi::sdl_get_current_display_mode(target_monitor, display_mode);
                            *this.add(GRAPHICS_WINDOW_DIMS).cast::<i32>() =
                                *display_mode.add(SDL_DISPLAY_MODE_W).cast::<i32>();
                            *this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4).cast::<i32>() =
                                *display_mode.add(SDL_DISPLAY_MODE_H).cast::<i32>();
                        }
                    }
                    key if key == (K_WINDOWED_BORDERLESS as i32) => {
                        {
                            window_flags = window_flags | SDL_WINDOW_BORDERLESS;
                            *this.add(GRAPHICS_WINDOW_DIMS).cast::<i32>() =
                                ffi::graphics_config_screen_width(this.add(GRAPHICS_CONFIG));
                            *this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4).cast::<i32>() =
                                ffi::graphics_config_screen_height(this.add(GRAPHICS_CONFIG));
                            break 'choice_2;
                        }
                        {
                            window_flags = window_flags | SDL_WINDOW_BORDERLESS;
                            let display_mode_storage_3 = std::pin::pin!(Storage::<24>::new(None));
                            let display_mode = display_mode_storage_3.create(|dst| {
                                zero_bytes(dst, 24);
                            });
                            ffi::sdl_get_current_display_mode(target_monitor, display_mode);
                            *this.add(GRAPHICS_WINDOW_DIMS).cast::<i32>() =
                                *display_mode.add(SDL_DISPLAY_MODE_W).cast::<i32>();
                            *this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4).cast::<i32>() =
                                *display_mode.add(SDL_DISPLAY_MODE_H).cast::<i32>();
                        }
                    }
                    key if key == (K_FULLSCREEN_BORDERLESS as i32) => {
                        window_flags = window_flags | SDL_WINDOW_BORDERLESS;
                        let display_mode_storage_4 = std::pin::pin!(Storage::<24>::new(None));
                        let display_mode = display_mode_storage_4.create(|dst| {
                            zero_bytes(dst, 24);
                        });
                        ffi::sdl_get_current_display_mode(target_monitor, display_mode);
                        *this.add(GRAPHICS_WINDOW_DIMS).cast::<i32>() =
                            *display_mode.add(SDL_DISPLAY_MODE_W).cast::<i32>();
                        *this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4).cast::<i32>() =
                            *display_mode.add(SDL_DISPLAY_MODE_H).cast::<i32>();
                    }
                    _ => {}
                }
            }
            let desktop_mode_storage = std::pin::pin!(Storage::<24>::new(None));
            let desktop_mode = desktop_mode_storage.create(|dst| {
                zero_bytes(dst, 24);
            });
            ffi::sdl_get_current_display_mode(target_monitor, desktop_mode);
            if (*this.add(GRAPHICS_WINDOW_DIMS).cast::<i32>()
                > *desktop_mode.add(SDL_DISPLAY_MODE_W).cast::<i32>())
                || (*this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4).cast::<i32>()
                    > *desktop_mode.add(SDL_DISPLAY_MODE_H).cast::<i32>())
            {
                let mut fits_w: bool = false;
                let mut fits_h: bool = false;
                let display_mode_count: i32 = ffi::sdl_get_num_display_modes(target_monitor);
                {
                    let mut i_2: i32 = 0i32;
                    'cycle_3: while i_2 < display_mode_count {
                        {
                            let mode_storage = std::pin::pin!(Storage::<24>::new(None));
                            let mode = mode_storage.create(|dst| {
                                zero_bytes(dst, 24);
                            });
                            ffi::sdl_get_display_mode(target_monitor, i_2, mode);
                            if *mode.add(SDL_DISPLAY_MODE_W).cast::<i32>()
                                >= *this.add(GRAPHICS_WINDOW_DIMS).cast::<i32>()
                            {
                                fits_w = true;
                            }
                            if *mode.add(SDL_DISPLAY_MODE_H).cast::<i32>()
                                >= *this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4).cast::<i32>()
                            {
                                fits_h = true;
                            }
                            if fits_w && fits_h {
                                break 'cycle_3;
                            }
                        }
                        i_2 = i_2.wrapping_add(1i32);
                    }
                }
                // When DPI scaling is active in windows the window might not fit (says windows)
                // but if it's fullscreen the display settings will be overridden anyway
                if (!fits_w || !fits_h)
                    || ((ffi::graphics_config_full_screen(this.add(GRAPHICS_CONFIG)) as i32)
                        != (K_FULLSCREEN as i32))
                {
                    *this.add(GRAPHICS_WINDOW_DIMS).cast::<i32>() =
                        crate::math::scalar::minimum::<i32>(
                            (this.add(GRAPHICS_WINDOW_DIMS)).cast::<i32>().read(),
                            (desktop_mode.add(SDL_DISPLAY_MODE_W)).cast::<i32>().read(),
                        );
                    *this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4).cast::<i32>() =
                        crate::math::scalar::minimum::<i32>(
                            (this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4))
                                .cast::<i32>()
                                .read(),
                            (desktop_mode.add(SDL_DISPLAY_MODE_H)).cast::<i32>().read(),
                        );
                    ffi::string_variant_assign_2(
                        ffi::config_get_ref(ffi::global_config(), c_text(c"screenwidth")),
                        *this.add(GRAPHICS_WINDOW_DIMS).cast::<i32>(),
                    );
                    ffi::string_variant_assign_2(
                        ffi::config_get_ref(ffi::global_config(), c_text(c"screenheight")),
                        *this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4).cast::<i32>(),
                    );
                    ffi::graphics_config_set_screen_width(
                        this.add(GRAPHICS_CONFIG),
                        *this.add(GRAPHICS_WINDOW_DIMS).cast::<i32>(),
                    );
                    ffi::graphics_config_set_screen_height(
                        this.add(GRAPHICS_CONFIG),
                        *this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4).cast::<i32>(),
                    );
                }
            }
            *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>() = NULL;
            if ffi::use_vulkan() {
                *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>() = ffi::sdl_create_window(
                    window_title,
                    (536805376u32 | (target_monitor as u32)) as i32,
                    (536805376u32 | (target_monitor as u32)) as i32,
                    *this.add(GRAPHICS_WINDOW_DIMS).cast::<i32>(),
                    *this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4).cast::<i32>(),
                    window_flags | SDL_WINDOW_VULKAN,
                );
                if {
                    (*this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>() == NULL)
                        || !(ffi::vk_backend_init(
                            *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                            ffi::graphics_config_v_sync(this.add(GRAPHICS_CONFIG)),
                            crate::internal::config::lookup::integer("vk_validation"),
                        ))
                } {
                    {
                        let tmp_16 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_17 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_18 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_19 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        crate::logging::Line::new(ERROR, b"__", b"graphics.cpp", 1608)
                            .bytes(b"The Vulkan renderer didn't start")
                            .text(
                                if !(*this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>()).is_null() {
                                    tmp_16.create(|dst| {
                                        ffi::init_basic_string_2(dst, c_text(c""));
                                    })
                                } else {
                                    tmp_19.create(|dst| {
                                        ffi::std_add(
                                            dst,
                                            tmp_18.create(|dst| {
                                                ffi::std_add(
                                                    dst,
                                                    tmp_17.create(|dst| {
                                                        ffi::init_basic_string_2(
                                                            dst,
                                                            c_text(c" (window: "),
                                                        );
                                                    }),
                                                    ffi::sdl_get_error(),
                                                );
                                            }),
                                            c_text(c")"),
                                        );
                                    })
                                },
                            )
                            .bytes(b": using OpenGL")
                            .newline();
                    }
                    if !(*this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>()).is_null() {
                        ffi::sdl_destroy_window(*this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>());
                        *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>() = NULL;
                    }
                    crate::globals::select_vulkan(false);
                }
            }
            if !ffi::use_vulkan() {
                if want_vulkan {
                    {
                        let tmp_20 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::deletefile(
                            view::characters(tmp_20.create(|dst| {
                                ffi::vulkan_start_guard(dst);
                            }))
                            .first,
                        );
                    }
                }
                *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>() = ffi::sdl_create_window(
                    window_title,
                    (536805376u32 | (target_monitor as u32)) as i32,
                    (536805376u32 | (target_monitor as u32)) as i32,
                    *this.add(GRAPHICS_WINDOW_DIMS).cast::<i32>(),
                    *this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4).cast::<i32>(),
                    window_flags | SDL_WINDOW_OPENGL,
                );
            } else {
                // (the GPU lost or out of reach later: the next start is OpenGL's, stage 5.8)
                super::vulkan::vk_backend::hooks::on_fatal(graphics_init_screen_callback);
            }
            if (*this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>()).is_null() {
                let sdl_error: Ptr = ffi::sdl_get_error();
                {
                    crate::logging::Line::new(ERROR, b"__", b"graphics.cpp", 1635)
                        .bytes(b"Unable to create window, sdl reason: ")
                        .c_string(sdl_error)
                        .newline();
                }
                if ffi::strcmp(c_text(c"No matching GL pixel format available"), sdl_error) == 0i32
                {
                    ffi::fatal_error_2(
                        c_text(c"Error"),
                         c_text(c"Could not create window. Make sure your computer is set to 32 bit color depth")
                    );
                } else {
                    ffi::fatal_error_2(c_text(c"Error"), c_text(c"Could not create window"));
                }
            }
            {
                crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 1642)
                    .bytes(b"Created window")
                    .newline();
            }
            // Raising SDL's minimum above the requested size silently grows
            // the drawable. The engine keeps rendering and capturing the old
            // dimensions, cutting the top off ImGui (30 px at 800 x 450).
            let extent = this.add(GRAPHICS_WINDOW_DIMS).cast::<[i32; 2]>().read();
            ffi::sdl_set_window_minimum_size(
                *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                extent[0].clamp(1, 640),
                extent[1].clamp(1, 480),
            );
            {
                crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 1644)
                    .bytes(b"Set minimum size")
                    .newline();
            }
            // Set window to be fullscreen (or not)
            let fullscreen_mode_storage = std::pin::pin!(Storage::<24>::new(None));
            let fullscreen_mode = fullscreen_mode_storage.create(|dst| {
                zero_bytes(dst, 24);
            });
            ffi::sdl_memset(fullscreen_mode, 0i32, 24u64);
            *fullscreen_mode.add(SDL_DISPLAY_MODE_FORMAT).cast::<u32>() = SDL_PIXELFORMAT_RGB888;
            *fullscreen_mode.add(SDL_DISPLAY_MODE_W).cast::<i32>() =
                *this.add(GRAPHICS_WINDOW_DIMS).cast::<i32>();
            *fullscreen_mode.add(SDL_DISPLAY_MODE_H).cast::<i32>() =
                *this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4).cast::<i32>();
            let closest_fullscreen_mode_storage = std::pin::pin!(Storage::<24>::new(None));
            let closest_fullscreen_mode = closest_fullscreen_mode_storage.create(|dst| {
                zero_bytes(dst, 24);
            });
            ffi::sdl_get_closest_display_mode(
                target_monitor,
                fullscreen_mode,
                closest_fullscreen_mode,
            );
            if ffi::sdl_set_window_display_mode(
                *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                closest_fullscreen_mode,
            ) != 0i32
            {
                ffi::fatal_error_2(
                    c_text(c"Error"),
                    c_text(c"Could not set window display mode"),
                );
            }
            {
                crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 1656)
                    .bytes(b"Set display mode")
                    .newline();
            }
            if ffi::use_vulkan() {
                ffi::get_drawable_size(
                    *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                    this.add(GRAPHICS_WINDOW_DIMS),
                    this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4),
                );
            } else {
                *this.add(GRAPHICS_GL_CONTEXT).cast::<Ptr>() =
                    ffi::sdl_gl_create_context(*this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>());
                if *this.add(GRAPHICS_GL_CONTEXT).cast::<Ptr>() == NULL {
                    {
                        crate::logging::Line::new(ERROR, b"__", b"graphics.cpp", 1663)
                            .bytes(b"OpenGL 4.6 context: ")
                            .c_string(ffi::sdl_get_error())
                            .newline();
                    }
                    ffi::fatal_error_2(
                        c_text(c"Error"),
                         c_text(
                            c"Overgrowth Online needs OpenGL 4.6, which this graphics driver doesn't offer. Update the graphics driver (every GPU since about 2012 has OpenGL 4.6), or hold Shift when starting Overgrowth for the normal game."
                        )
                    );
                }
                {
                    crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 1666)
                        .bytes(b"Created OpenGL Context")
                        .newline();
                }
                ffi::get_drawable_size(
                    *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                    this.add(GRAPHICS_WINDOW_DIMS),
                    this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4),
                );
                // Check what GL context we actually received
                let data_storage = std::pin::pin!(Storage::<20>::new(None));
                let data = data_storage.zeroed();
                ffi::sdl_gl_get_attribute(SDL_GL_RED_SIZE, data);
                ffi::sdl_gl_get_attribute(SDL_GL_GREEN_SIZE, data.wrapping_add(4));
                ffi::sdl_gl_get_attribute(SDL_GL_BLUE_SIZE, data.wrapping_add(8));
                ffi::sdl_gl_get_attribute(SDL_GL_ALPHA_SIZE, data.wrapping_add(12));
                ffi::sdl_gl_get_attribute(SDL_GL_DEPTH_SIZE, data.wrapping_add(16));
                {
                    crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 1675)
                        .bytes(b"RGBA bits, depth: ")
                        .number((data).cast::<i32>().read())
                        .bytes(b" ")
                        .number((data.wrapping_add(4)).cast::<i32>().read())
                        .bytes(b" ")
                        .number((data.wrapping_add(8)).cast::<i32>().read())
                        .bytes(b" ")
                        .number((data.wrapping_add(12)).cast::<i32>().read())
                        .bytes(b" ")
                        .number((data.wrapping_add(16)).cast::<i32>().read())
                        .newline();
                }
                ffi::sdl_gl_get_attribute(SDL_GL_DOUBLEBUFFER, data);
                ffi::sdl_gl_get_attribute(SDL_GL_MULTISAMPLEBUFFERS, data.wrapping_add(4));
                ffi::sdl_gl_get_attribute(SDL_GL_MULTISAMPLESAMPLES, data.wrapping_add(8));
                if !(*data.cast::<i32>() != 0i32) {
                    ffi::fatal_error_2(
                        c_text(c"Error"),
                        c_text(c"Could not create double-buffered OpenGL context"),
                    );
                }
                {
                    crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 1682)
                        .bytes(b"Anti-aliasing samples: ")
                        .number((data.wrapping_add(8)).cast::<i32>().read())
                        .newline();
                }
                let mut sdl_gl_major: i32 = 0i32;
                let mut sdl_gl_minor: i32 = 0i32;
                let mut sdl_gl_profile_mask: i32 = 0i32;
                ffi::sdl_gl_get_attribute(
                    SDL_GL_CONTEXT_PROFILE_MASK,
                    (&raw mut sdl_gl_profile_mask).cast::<u8>(),
                );
                ffi::sdl_gl_get_attribute(
                    SDL_GL_CONTEXT_MAJOR_VERSION,
                    (&raw mut sdl_gl_major).cast::<u8>(),
                );
                ffi::sdl_gl_get_attribute(
                    SDL_GL_CONTEXT_MINOR_VERSION,
                    (&raw mut sdl_gl_minor).cast::<u8>(),
                );
                {
                    crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 1688)
                        .bytes(b"SDL OpenGL Context Result: ")
                        .number((sdl_gl_major) as i32)
                        .bytes(b".")
                        .number((sdl_gl_minor) as i32)
                        .bytes(b" With a ")
                        .c_string(ffi::sdl_g_lprofile_string(sdl_gl_profile_mask as u32))
                        .bytes(b" profile context")
                        .newline();
                }
                if !super::drivers::attach_gl() {
                    ffi::fatal_error_2(
                        c_text(c"Error"),
                        c_text(c"Could not initialize the OpenGL driver"),
                    );
                }
                {
                    crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 1694)
                        .bytes(b"OpenGL context initialized")
                        .newline();
                }
                let mut gl_major: i32 = 0i32;
                let mut gl_minor: i32 = 0i32;
                if sdl_gl_major >= 3i32 {
                    gl(|gl| gl.GetIntegerv(33307i32 as u32, (&raw mut gl_major).cast()));
                    gl(|gl| gl.GetIntegerv(33308i32 as u32, (&raw mut gl_minor).cast()));
                    {
                        crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 1703)
                            .bytes(b"OpenGL Self Reported version string: ")
                            .optional_string(
                                gl(|gl| gl.GetString(7938i32 as u32))
                                    .cast_mut()
                                    .cast::<u8>(),
                            )
                            .newline();
                    }
                    {
                        crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 1704)
                            .bytes(b"OpenGL Self Reported version values: ")
                            .number((gl_major) as i32)
                            .bytes(b".")
                            .number((gl_minor) as i32)
                            .newline();
                    }
                    {
                        crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 1705)
                            .bytes(b"OpenGL renderer: ")
                            .optional_string(
                                gl(|gl| gl.GetString(7937i32 as u32))
                                    .cast_mut()
                                    .cast::<u8>(),
                            )
                            .bytes(b", vendor: ")
                            .optional_string(
                                gl(|gl| gl.GetString(7936i32 as u32))
                                    .cast_mut()
                                    .cast::<u8>(),
                            )
                            .bytes(b", GLSL ")
                            .optional_string(
                                gl(|gl| gl.GetString(35724i32 as u32))
                                    .cast_mut()
                                    .cast::<u8>(),
                            )
                            .newline();
                    }
                    ffi::graphics_log_gpu_memory(this, c_text(c"at start"));
                } else {
                    if sdl_gl_major >= 2i32 {
                        {
                            crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 1709)
                                .bytes(b"OpenGL Self Reported version: ")
                                .optional_string(
                                    gl(|gl| gl.GetString(7938i32 as u32))
                                        .cast_mut()
                                        .cast::<u8>(),
                                )
                                .newline();
                        }
                    } else {
                        {
                            crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 1711)
                                .bytes(b"OpenGL has no self reporting routine for 1.x contexts.")
                                .newline();
                        }
                    }
                }
                if ffi::global_gl_version_4_6() {
                    {
                        crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 1715)
                            .bytes(b"Context seems acceptable for running the application, continuing.")
                            .newline();
                    }
                } else {
                    ffi::fatal_error_2(
                        c_text(c"Error"),
                         c_text(
                            c"Overgrowth Online needs OpenGL 4.6, which this graphics driver doesn't offer. Update the graphics driver (every GPU since about 2012 has OpenGL 4.6), or hold Shift when starting Overgrowth for the normal game."
                        )
                    );
                }
            }
            ffi::detect_and_set_open_gl_feature_restrictions();
            {
                *ffi::global_g_s3tc_dxt5_textures().cast::<bool>() =
                    crate::internal::config::lookup::boolean("gl_load_s3tc")
                        && *ffi::global_g_s3tc_dxt5_support().cast::<bool>();
            }
            if (*ffi::global_g_s3tc_dxt5_textures().cast::<bool>() as i32) == (false as i32) {
                ffi::fatal_error_2(
                    c_text(c"Error"),
                     c_text(
                        c"No support for S3TC DXT5 textures detected. This means either your GPU is too old to run the game, or your drivers are out-of-date"
                    )
                );
            }
            if !ffi::use_vulkan() {
                // (this was a local of the same name: the setting never reached the callback)
                let gl_debug: bool = { crate::internal::config::lookup::boolean("gl_debug") };
                {
                    let tmp_46 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    *ffi::global_g_opengl_callback_error_dialog().cast::<bool>() =
                        ffi::string_variant_to_number(ffi::config_at(
                            ffi::global_config(),
                            tmp_46.create(|dst| {
                                ffi::init_basic_string_2(
                                    dst,
                                    c_text(c"opengl_callback_error_dialog"),
                                );
                            }),
                        )) && !gl_debug;
                }
                if {
                    crate::internal::config::lookup::boolean("opengl_callback_errors") || gl_debug
                } {
                    {
                        crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 1735)
                            .bytes(b"Activating OpenGL callback errors, [opengl_callback_errors]")
                            .newline();
                    }
                    if ffi::global_gl_khr_debug() {
                        gl(|gl| {
                            gl.DebugMessageCallback(Some(arb_debug_callback), std::ptr::null())
                        });
                        gl(|gl| gl.Enable(37600i32 as u32));
                        gl(|gl| gl.Enable(33346i32 as u32));
                        gl(|gl| {
                            gl.DebugMessageInsert(
                                33354i32 as u32,
                                33384i32 as u32,
                                20303i32 as u32,
                                37190i32 as u32,
                                1i32.wrapping_neg(),
                                (c_text(c"Overgrowth Online: GL debug output check")).cast(),
                            )
                        });
                    } else {
                        if ffi::global_gl_arb_debug_output() {
                            gl(|gl| {
                                gl.DebugMessageCallbackARB(
                                    Some(arb_debug_callback),
                                    std::ptr::null(),
                                )
                            });
                            gl(|gl| gl.Enable(33346i32 as u32));
                        } else {
                            if ffi::global_gl_amd_debug_output() {
                                gl(|gl| {
                                    gl.DebugMessageEnableAMD(
                                        0i32 as u32,
                                        0i32 as u32,
                                        0i32,
                                        std::ptr::null(),
                                        true as u8,
                                    )
                                });
                                gl(|gl| {
                                    gl.DebugMessageCallbackAMD(
                                        Some(amd_debug_callback),
                                        std::ptr::null_mut(),
                                    )
                                });
                            }
                        }
                    }
                } else {
                    {
                        crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 1754)
                            .bytes(b"Deactivating OpenGL callback errors, [opengl_callback_errors]")
                            .newline();
                    }
                }
            }
            ffi::frame_timers_init();
            if ffi::use_vulkan() {
                ffi::graphics_features_set_frame_buffer_fsaa_enabled(
                    this.add(GRAPHICS_FEATURES),
                    true,
                );
                *ffi::global_g_attrib_envobj_instancing_support().cast::<bool>() = true;
            } else {
                while gl(|gl| gl.GetError()) != (0i32 as u32) {}
                // Determine what framebuffer features are supported
                if ((ffi::global_gl_version_3_0()) || (ffi::global_gl_ext_framebuffer_object()))
                    || (ffi::global_gl_arb_framebuffer_object())
                {
                } else {
                    ffi::fatal_error_2(
                        c_text(c"Error"),
                        c_text(c"No support for Framebuffer Objects detected"),
                    );
                }
                ffi::graphics_features_set_frame_buffer_fsaa_enabled(
                    this.add(GRAPHICS_FEATURES),
                    (ffi::global_gl_version_3_0())
                        || (ffi::global_gl_ext_framebuffer_multisample()),
                );
                // Determine what instanced array features are supported
                if (ffi::global_gl_version_3_3()) || (ffi::global_gl_arb_instanced_arrays()) {
                    *ffi::global_g_attrib_envobj_instancing_support().cast::<bool>() = true;
                } else {
                    *ffi::global_g_attrib_envobj_instancing_support().cast::<bool>() = false;
                }
                ffi::apply_vsync(ffi::graphics_config_v_sync(this.add(GRAPHICS_CONFIG)));
                gl(|gl| gl.ClipControl(36001i32 as u32, 37727i32 as u32));
                gl(|gl| gl.ClearDepth(0.0f64));
                gl(|gl| gl.DepthFunc(516i32 as u32));
                // Clear screen
                {
                    let tmp_50 = std::pin::pin!(Storage::<16>::new(None));
                    ffi::graphics_set_clear_color(
                        this,
                        tmp_50.create(|dst| {
                            (view::Components::<4>([0.5f32, 0.5f32, 0.5f32, 0.0f32])).store(dst);
                        }),
                    );
                }
                ffi::graphics_set_viewport(
                    this,
                    0i32,
                    0i32,
                    *this.add(GRAPHICS_WINDOW_DIMS).cast::<i32>(),
                    *this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4).cast::<i32>(),
                );
                gl(|gl| gl.Clear((16384i32 | 256i32) as u32));
                ffi::sdl_gl_swap_window(*this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>());
            }
            ffi::textures_reset_vram(textures);
            ffi::shaders_reset_vram(shaders);
            *this.add(GRAPHICS_VENDOR).cast::<u32>() = ffi::get_gl_vendor();
            ffi::graphics_set_anisotropy(
                this,
                ffi::graphics_config_anisotropy(this.add(GRAPHICS_CONFIG)),
            );
            ffi::graphics_features_set_hdr_enable(
                this.add(GRAPHICS_FEATURES),
                (ffi::use_vulkan() || (ffi::global_gl_version_3_0()))
                    || (ffi::global_gl_arb_texture_float()),
            );
            // Set initial GL state so it is in sync with shadow state
            if !ffi::use_vulkan() {
                gl(|gl| gl.Disable(2929i32 as u32));
                gl(|gl| gl.Disable(2884i32 as u32));
                gl(|gl| gl.Disable(3042i32 as u32));
                gl(|gl| gl.BlendFunc(770i32 as u32, 771i32 as u32));
                gl(|gl| {
                    gl.BlendFuncSeparate(770i32 as u32, 771i32 as u32, 1i32 as u32, 771i32 as u32)
                });
            }
            *this
                .add(GRAPHICS_SHADOW_STATE)
                .add(GRAPHICS_SHADOW_STATE_GL_STATE)
                .add(GL_STATE_DEPTH_TEST)
                .cast::<bool>() = false;
            *this
                .add(GRAPHICS_SHADOW_STATE)
                .add(GRAPHICS_SHADOW_STATE_GL_STATE)
                .add(GL_STATE_CULL_FACE)
                .cast::<bool>() = false;
            *this
                .add(GRAPHICS_SHADOW_STATE)
                .add(GRAPHICS_SHADOW_STATE_GL_STATE)
                .add(GL_STATE_BLEND)
                .cast::<bool>() = false;
            *this
                .add(GRAPHICS_SHADOW_STATE)
                .add(GRAPHICS_SHADOW_STATE_GL_STATE)
                .add(GL_STATE_BLEND_SRC)
                .cast::<i32>() = 770i32;
            *this
                .add(GRAPHICS_SHADOW_STATE)
                .add(GRAPHICS_SHADOW_STATE_GL_STATE)
                .add(GL_STATE_BLEND_DST)
                .cast::<i32>() = 771i32;
            *this
                .add(GRAPHICS_SHADOW_STATE)
                .add(GRAPHICS_SHADOW_STATE_GL_STATE)
                .add(GL_STATE_BLEND_ALPHA_SRC)
                .cast::<i32>() = 1i32;
            *this
                .add(GRAPHICS_SHADOW_STATE)
                .add(GRAPHICS_SHADOW_STATE_GL_STATE)
                .add(GL_STATE_BLEND_ALPHA_DST)
                .cast::<i32>() = 771i32;
            *this
                .add(GRAPHICS_SHADOW_STATE)
                .add(GRAPHICS_SHADOW_STATE_POLYGON_OFFSET_ENABLE)
                .cast::<bool>() = false;
            *this.add(GRAPHICS_CURRENT_FBO).cast::<u32>() = 0i32 as u32;
            {
                let tmp_51 = std::pin::pin!(Storage::<112>::new(Some(ffi::drop_render_target)));
                ffi::render_target_assign_2(
                    this.add(GRAPHICS_CURRENT_TARGET),
                    tmp_51.create(|dst| {
                        ffi::init_render_target(dst);
                    }),
                );
            }
            *this.add(GRAPHICS_CURRENT_DRAW_COUNT).cast::<i32>() = 1i32.wrapping_neg();
            *this.add(GRAPHICS_DRAWING_SHADOW).cast::<bool>() = false;
            *this.add(GRAPHICS_LINE_WIDTH).cast::<i32>() = 1i32.wrapping_neg();
            let assumed_floats: i32 = 32i32;
            let mut max_varying_floats: i32 = 0i32;
            resources::get_integerv(35659i32 as u32, (&raw mut max_varying_floats).cast::<u8>());
            if max_varying_floats < assumed_floats {
                let mut oss_storage =
                    Box::pin(Storage::<376>::new(Some(ffi::drop_basic_ostringstream)));
                let oss_storage = oss_storage.as_mut();
                let oss = oss_storage.create(|dst| {
                    ffi::init_basic_ostringstream(dst);
                });
                ffi::std_append(
                    ffi::basic_ostream_append(
                        ffi::std_append(
                            ffi::std_append(
                                ffi::basic_ostream_append(
                                    ffi::std_append(oss, c_text(c"Only ")),
                                    max_varying_floats,
                                ),
                                c_text(c" varying floats supported, "),
                            ),
                            c_text(c"up to "),
                        ),
                        assumed_floats,
                    ),
                    c_text(c" are used in shaders."),
                );
                {
                    let tmp_52 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::display_error(
                        c_text(c"Warning"),
                        view::characters(tmp_52.create(|dst| {
                            ffi::basic_ostringstream_str(dst, oss);
                        }))
                        .first,
                    );
                }
            }
            ffi::textures_set_wrap(textures, 33071i32 as u32);
            let mut w: i32 = ffi::graphics_config_screen_width(this.add(GRAPHICS_CONFIG));
            let mut h: i32 = ffi::graphics_config_screen_height(this.add(GRAPHICS_CONFIG));
            ffi::graphics_set_up_window_dims(
                this,
                (&raw mut w).cast::<u8>(),
                (&raw mut h).cast::<u8>(),
            );
            ffi::decal_textures_init(ffi::decal_textures_instance());
            if (ffi::global_gl_version_4_0()) || (ffi::global_gl_arb_tessellation_shader()) {
                gl(|gl| gl.PatchParameteri(36466i32 as u32, 3i32));
            }
        }
        *ffi::global_last_shadow_update_time().cast::<f32>() = 0.0f32;
        *this
            .add(GRAPHICS_USE_SAMPLE_ALPHA_TO_COVERAGE)
            .cast::<bool>() = true;
        if ffi::graphics_config_fsaa_samples(this.add(GRAPHICS_CONFIG)) < 2i32 {
            *this
                .add(GRAPHICS_USE_SAMPLE_ALPHA_TO_COVERAGE)
                .cast::<bool>() = false;
        }
        // Overgrowth Online (DLSS): the scene's own size: render_dims, or less where an
        // upscaler brings it up to render_dims before the post effects
        {
            let scale: f32 = ffi::temporal_render_scale();
            {
                let mut i_3: i32 = 0i32;
                while i_3 < 2i32 {
                    {
                        {
                            *(array_element::<4>(this.add(GRAPHICS_SCENE_DIMS), i_3 as isize))
                                .cast::<i32>() = if scale < 1.0f32 {
                                crate::math::scalar::maximum::<i32>(
                                    1i32,
                                    (((*(array_element::<4>(
                                        this.add(GRAPHICS_RENDER_DIMS),
                                        i_3 as isize,
                                    ))
                                    .cast::<i32>() as f32)
                                        * scale)
                                        + 0.5f32) as i32,
                                )
                            } else {
                                *(array_element::<4>(this.add(GRAPHICS_RENDER_DIMS), i_3 as isize))
                                    .cast::<i32>()
                            };
                        }
                    }
                    i_3 = i_3.wrapping_add(1i32);
                }
            }
        }
        let rr_wanted: bool = ffi::temporal_ray_reconstruction_wanted();
        if ((((((*this.add(GRAPHICS_RENDER_DIMS).cast::<i32>()
            != *this.add(GRAPHICS_OLD_RENDER_DIMS).cast::<i32>())
            || (*this.add(GRAPHICS_RENDER_DIMS).wrapping_add(4).cast::<i32>()
                != *this
                    .add(GRAPHICS_OLD_RENDER_DIMS)
                    .wrapping_add(4)
                    .cast::<i32>()))
            || (ffi::graphics_config_fsaa_samples(this.add(GRAPHICS_CONFIG))
                != *this.add(GRAPHICS_OLD_FSAA_SAMPLES).cast::<i32>()))
            || (ffi::graphics_config_temporal_aa(this.add(GRAPHICS_CONFIG))
                != *this.add(GRAPHICS_OLD_TEMPORAL_AA).cast::<i32>()))
            || (*this.add(GRAPHICS_SCENE_DIMS).cast::<i32>()
                != *this.add(GRAPHICS_OLD_SCENE_DIMS).cast::<i32>()))
            || (*this.add(GRAPHICS_SCENE_DIMS).wrapping_add(4).cast::<i32>()
                != *this
                    .add(GRAPHICS_OLD_SCENE_DIMS)
                    .wrapping_add(4)
                    .cast::<i32>()))
            || ((rr_wanted as i32) != (*this.add(GRAPHICS_OLD_RR_GUIDES).cast::<bool>() as i32))
        {
            let _p1879 = crate::graphics::frame_timers::gpu_zone(
                c"Setting up framebuffers for post effects",
            );
            ffi::graphics_push_render_target(this);
            // textures, resolved into the screen textures)
            if *this
                .add(GRAPHICS_MULTISAMPLE_FRAMEBUFFER_EXISTS)
                .cast::<bool>()
            {
                {
                    let tmp_55 = std::pin::pin!(Storage::<112>::new(Some(ffi::drop_render_target)));
                    ffi::render_target_assign_2(
                        this.add(GRAPHICS_MULTISAMPLE_TARGET),
                        tmp_55.create(|dst| {
                            ffi::init_render_target(dst);
                        }),
                    );
                }
                ffi::texture_ref_clear(this.add(GRAPHICS_MULTISAMPLE_COLOR_TEX));
                ffi::texture_ref_clear(this.add(GRAPHICS_MULTISAMPLE_VEL_TEX));
                ffi::texture_ref_clear(this.add(GRAPHICS_MULTISAMPLE_DEPTH_TEX));
                *this
                    .add(GRAPHICS_MULTISAMPLE_FRAMEBUFFER_EXISTS)
                    .cast::<bool>() = false;
            }
            if ffi::graphics_features_frame_buffer_fsaa_enabled(this.add(GRAPHICS_FEATURES))
                && (ffi::graphics_config_fsaa_samples(this.add(GRAPHICS_CONFIG)) > 1i32)
            {
                let samples: i32 = ffi::graphics_config_fsaa_samples(this.add(GRAPHICS_CONFIG));
                let color_format: i32 =
                    if ffi::graphics_features_hdr_enable(this.add(GRAPHICS_FEATURES)) {
                        34842i32
                    } else {
                        32856i32
                    };
                {
                    let tmp_56 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                    ffi::texture_ref_assign(
                        this.add(GRAPHICS_MULTISAMPLE_COLOR_TEX),
                        tmp_56.create(|dst| {
                            ffi::textures_make_multisample_texture(
                                dst,
                                textures,
                                *this.add(GRAPHICS_SCENE_DIMS).cast::<i32>(),
                                *this.add(GRAPHICS_SCENE_DIMS).wrapping_add(4).cast::<i32>(),
                                samples,
                                color_format,
                            );
                        }),
                    );
                }
                ffi::textures_set_texture_name(
                    textures,
                    this.add(GRAPHICS_MULTISAMPLE_COLOR_TEX),
                    c_text(c"Post::Multisample Color"),
                );
                {
                    let tmp_57 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                    ffi::texture_ref_assign(
                        this.add(GRAPHICS_MULTISAMPLE_VEL_TEX),
                        tmp_57.create(|dst| {
                            ffi::textures_make_multisample_texture(
                                dst,
                                textures,
                                *this.add(GRAPHICS_SCENE_DIMS).cast::<i32>(),
                                *this.add(GRAPHICS_SCENE_DIMS).wrapping_add(4).cast::<i32>(),
                                samples,
                                color_format,
                            );
                        }),
                    );
                }
                ffi::textures_set_texture_name(
                    textures,
                    this.add(GRAPHICS_MULTISAMPLE_VEL_TEX),
                    c_text(c"Post::Multisample Velocity"),
                );
                {
                    let tmp_58 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                    ffi::texture_ref_assign(
                        this.add(GRAPHICS_MULTISAMPLE_DEPTH_TEX),
                        tmp_58.create(|dst| {
                            ffi::textures_make_multisample_texture(
                                dst,
                                textures,
                                *this.add(GRAPHICS_SCENE_DIMS).cast::<i32>(),
                                *this.add(GRAPHICS_SCENE_DIMS).wrapping_add(4).cast::<i32>(),
                                samples,
                                36012i32,
                            );
                        }),
                    );
                }
                ffi::textures_set_texture_name(
                    textures,
                    this.add(GRAPHICS_MULTISAMPLE_DEPTH_TEX),
                    c_text(c"Post::Multisample Depth"),
                );
                {
                    let tmp_59 = std::pin::pin!(Storage::<112>::new(Some(ffi::drop_render_target)));
                    ffi::render_target_assign(
                        this.add(GRAPHICS_MULTISAMPLE_TARGET),
                        ffi::render_target_depth_2(
                            ffi::render_target_color_2(
                                ffi::render_target_color_2(
                                    tmp_59.create(|dst| {
                                        ffi::init_render_target(dst);
                                    }),
                                    this.add(GRAPHICS_MULTISAMPLE_COLOR_TEX),
                                ),
                                this.add(GRAPHICS_MULTISAMPLE_VEL_TEX),
                            ),
                            this.add(GRAPHICS_MULTISAMPLE_DEPTH_TEX),
                        ),
                    );
                }
                ffi::graphics_bind_render_target(this, this.add(GRAPHICS_MULTISAMPLE_TARGET));
                *this
                    .add(GRAPHICS_MULTISAMPLE_FRAMEBUFFER_EXISTS)
                    .cast::<bool>() = true;
            }
            if *this.add(GRAPHICS_FRAMEBUFFER_EXISTS).cast::<bool>() {
                {
                    let tmp_60 = std::pin::pin!(Storage::<112>::new(Some(ffi::drop_render_target)));
                    ffi::render_target_assign_2(
                        this.add(GRAPHICS_SCENE_TARGET),
                        tmp_60.create(|dst| {
                            ffi::init_render_target(dst);
                        }),
                    );
                }
                ffi::texture_ref_clear(this.add(GRAPHICS_SCREEN_COLOR_TEX));
                ffi::texture_ref_clear(this.add(GRAPHICS_SCREEN_VEL_TEX));
                ffi::texture_ref_clear(this.add(GRAPHICS_SCREEN_DEPTH_TEX));
                ffi::texture_ref_clear(this.add(GRAPHICS_SCREEN_MV_TEX));
                ffi::texture_ref_clear(this.add(GRAPHICS_POST_COLOR_TEX));
                ffi::texture_ref_clear(
                    this.add(GRAPHICS_POST_EFFECTS)
                        .add(POST_EFFECTS_TEMP_SCREEN_TEX),
                );
                ffi::texture_ref_clear(
                    this.add(GRAPHICS_POST_EFFECTS)
                        .add(POST_EFFECTS_TONE_MAPPED_TEX),
                );
                ffi::texture_ref_clear(
                    this.add(GRAPHICS_POST_EFFECTS)
                        .add(POST_EFFECTS_MOTION_BLUR_TEX),
                );
            }
            ffi::textures_delete_unused_textures(textures);
            {
                let tmp_61 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::texture_ref_assign(
                    this.add(GRAPHICS_SCREEN_COLOR_TEX),
                    tmp_61.create(|dst| {
                        ffi::textures_make_rectangular_texture(
                            dst,
                            textures,
                            *this.add(GRAPHICS_SCENE_DIMS).cast::<i32>(),
                            *this.add(GRAPHICS_SCENE_DIMS).wrapping_add(4).cast::<i32>(),
                            if ffi::graphics_features_hdr_enable(this.add(GRAPHICS_FEATURES)) {
                                34842i32
                            } else {
                                6408i32
                            },
                            6408i32,
                        );
                    }),
                );
            }
            ffi::textures_set_texture_name(
                textures,
                this.add(GRAPHICS_SCREEN_COLOR_TEX),
                c_text(c"Post::Screen Color"),
            );
            {
                let tmp_62 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::texture_ref_assign(
                    this.add(GRAPHICS_SCREEN_VEL_TEX),
                    tmp_62.create(|dst| {
                        ffi::textures_make_rectangular_texture(
                            dst,
                            textures,
                            *this.add(GRAPHICS_SCENE_DIMS).cast::<i32>(),
                            *this.add(GRAPHICS_SCENE_DIMS).wrapping_add(4).cast::<i32>(),
                            if ffi::graphics_features_hdr_enable(this.add(GRAPHICS_FEATURES)) {
                                34842i32
                            } else {
                                6408i32
                            },
                            6408i32,
                        );
                    }),
                );
            }
            ffi::textures_set_texture_name(
                textures,
                this.add(GRAPHICS_SCREEN_VEL_TEX),
                c_text(c"Post::Screen Velocity"),
            );
            {
                let tmp_63 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::texture_ref_assign(
                    this.add(GRAPHICS_SCREEN_DEPTH_TEX),
                    tmp_63.create(|dst| {
                        ffi::textures_make_rectangular_texture(
                            dst,
                            textures,
                            *this.add(GRAPHICS_SCENE_DIMS).cast::<i32>(),
                            *this.add(GRAPHICS_SCENE_DIMS).wrapping_add(4).cast::<i32>(),
                            36012i32,
                            6402i32,
                        );
                    }),
                );
            }
            ffi::textures_set_texture_name(
                textures,
                this.add(GRAPHICS_SCREEN_DEPTH_TEX),
                c_text(c"Post::Screen Depth"),
            );
            if (*this.add(GRAPHICS_SCENE_DIMS).cast::<i32>()
                != *this.add(GRAPHICS_RENDER_DIMS).cast::<i32>())
                || (*this.add(GRAPHICS_SCENE_DIMS).wrapping_add(4).cast::<i32>()
                    != *this.add(GRAPHICS_RENDER_DIMS).wrapping_add(4).cast::<i32>())
            {
                // back into the velocity texture)
                {
                    let tmp_64 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                    ffi::texture_ref_assign(
                        this.add(GRAPHICS_POST_COLOR_TEX),
                        tmp_64.create(|dst| {
                            ffi::textures_make_rectangular_texture(
                                dst,
                                textures,
                                *this.add(GRAPHICS_RENDER_DIMS).cast::<i32>(),
                                *this.add(GRAPHICS_RENDER_DIMS).wrapping_add(4).cast::<i32>(),
                                34842i32,
                                6408i32,
                            );
                        }),
                    );
                }
                ffi::textures_set_texture_name(
                    textures,
                    this.add(GRAPHICS_POST_COLOR_TEX),
                    c_text(c"Post::Upscaled Color"),
                );
                {
                    let tmp_65 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                    ffi::texture_ref_assign(
                        this.add(GRAPHICS_POST_EFFECTS)
                            .add(POST_EFFECTS_MOTION_BLUR_TEX),
                        tmp_65.create(|dst| {
                            ffi::textures_make_rectangular_texture(
                                dst,
                                textures,
                                *this.add(GRAPHICS_RENDER_DIMS).cast::<i32>(),
                                *this.add(GRAPHICS_RENDER_DIMS).wrapping_add(4).cast::<i32>(),
                                34842i32,
                                6408i32,
                            );
                        }),
                    );
                }
                ffi::textures_set_texture_name(
                    textures,
                    this.add(GRAPHICS_POST_EFFECTS)
                        .add(POST_EFFECTS_MOTION_BLUR_TEX),
                    c_text(c"Post::Motion Blurred"),
                );
            }
            {
                let tmp_66 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::texture_ref_assign(
                    this.add(GRAPHICS_POST_EFFECTS)
                        .add(POST_EFFECTS_TEMP_SCREEN_TEX),
                    tmp_66.create(|dst| {
                        ffi::textures_make_rectangular_texture(
                            dst,
                            textures,
                            *this.add(GRAPHICS_RENDER_DIMS).cast::<i32>(),
                            *this.add(GRAPHICS_RENDER_DIMS).wrapping_add(4).cast::<i32>(),
                            if ffi::graphics_features_hdr_enable(ffi::graphics_features(this)) {
                                34842i32
                            } else {
                                6408i32
                            },
                            6408i32,
                        );
                    }),
                );
            }
            ffi::textures_set_texture_name(
                textures,
                this.add(GRAPHICS_POST_EFFECTS)
                    .add(POST_EFFECTS_TEMP_SCREEN_TEX),
                c_text(c"Post::Screen Color - Temp"),
            );
            {
                let tmp_67 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::texture_ref_assign(
                    this.add(GRAPHICS_POST_EFFECTS)
                        .add(POST_EFFECTS_TONE_MAPPED_TEX),
                    tmp_67.create(|dst| {
                        ffi::textures_make_rectangular_texture(
                            dst,
                            textures,
                            *this.add(GRAPHICS_RENDER_DIMS).cast::<i32>(),
                            *this.add(GRAPHICS_RENDER_DIMS).wrapping_add(4).cast::<i32>(),
                            if ffi::graphics_features_hdr_enable(ffi::graphics_features(this)) {
                                34842i32
                            } else {
                                6408i32
                            },
                            6408i32,
                        );
                    }),
                );
            }
            ffi::textures_set_texture_name(
                textures,
                this.add(GRAPHICS_POST_EFFECTS)
                    .add(POST_EFFECTS_TONE_MAPPED_TEX),
                c_text(c"Post::Tone-Mapped"),
            );
            {
                let tmp_68 = std::pin::pin!(Storage::<112>::new(Some(ffi::drop_render_target)));
                ffi::render_target_assign(
                    this.add(GRAPHICS_SCENE_TARGET),
                    ffi::render_target_color_2(
                        ffi::render_target_color_2(
                            tmp_68.create(|dst| {
                                ffi::init_render_target(dst);
                            }),
                            this.add(GRAPHICS_SCREEN_COLOR_TEX),
                        ),
                        this.add(GRAPHICS_SCREEN_VEL_TEX),
                    ),
                );
            }
            if ffi::temporal_enabled() {
                {
                    let tmp_69 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                    ffi::texture_ref_assign(
                        this.add(GRAPHICS_SCREEN_MV_TEX),
                        tmp_69.create(|dst| {
                            ffi::textures_make_rectangular_texture(
                                dst,
                                textures,
                                *this.add(GRAPHICS_SCENE_DIMS).cast::<i32>(),
                                *this.add(GRAPHICS_SCENE_DIMS).wrapping_add(4).cast::<i32>(),
                                34842i32,
                                6408i32,
                            );
                        }),
                    );
                }
                ffi::textures_set_texture_name(
                    textures,
                    this.add(GRAPHICS_SCREEN_MV_TEX),
                    c_text(c"Post::Screen Motion"),
                );
                ffi::render_target_color_2(
                    this.add(GRAPHICS_SCENE_TARGET),
                    this.add(GRAPHICS_SCREEN_MV_TEX),
                );
            }
            ffi::texture_ref_clear(this.add(GRAPHICS_SCREEN_RR_ALBEDO_TEX));
            ffi::texture_ref_clear(this.add(GRAPHICS_SCREEN_RR_SPECULAR_TEX));
            ffi::texture_ref_clear(this.add(GRAPHICS_SCREEN_RR_NORMAL_TEX));
            *this.add(GRAPHICS_RR_GUIDES).cast::<bool>() = false;
            if ffi::temporal_enabled() && rr_wanted {
                {
                    let tmp_70 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                    ffi::texture_ref_assign(
                        this.add(GRAPHICS_SCREEN_RR_ALBEDO_TEX),
                        tmp_70.create(|dst| {
                            ffi::textures_make_rectangular_texture(
                                dst,
                                textures,
                                *this.add(GRAPHICS_SCENE_DIMS).cast::<i32>(),
                                *this.add(GRAPHICS_SCENE_DIMS).wrapping_add(4).cast::<i32>(),
                                32856i32,
                                6408i32,
                            );
                        }),
                    );
                }
                ffi::textures_set_texture_name(
                    textures,
                    this.add(GRAPHICS_SCREEN_RR_ALBEDO_TEX),
                    c_text(c"RR::Diffuse Albedo"),
                );
                {
                    let tmp_71 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                    ffi::texture_ref_assign(
                        this.add(GRAPHICS_SCREEN_RR_SPECULAR_TEX),
                        tmp_71.create(|dst| {
                            ffi::textures_make_rectangular_texture(
                                dst,
                                textures,
                                *this.add(GRAPHICS_SCENE_DIMS).cast::<i32>(),
                                *this.add(GRAPHICS_SCENE_DIMS).wrapping_add(4).cast::<i32>(),
                                32856i32,
                                6408i32,
                            );
                        }),
                    );
                }
                ffi::textures_set_texture_name(
                    textures,
                    this.add(GRAPHICS_SCREEN_RR_SPECULAR_TEX),
                    c_text(c"RR::Specular Albedo"),
                );
                {
                    let tmp_72 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                    ffi::texture_ref_assign(
                        this.add(GRAPHICS_SCREEN_RR_NORMAL_TEX),
                        tmp_72.create(|dst| {
                            ffi::textures_make_rectangular_texture(
                                dst,
                                textures,
                                *this.add(GRAPHICS_SCENE_DIMS).cast::<i32>(),
                                *this.add(GRAPHICS_SCENE_DIMS).wrapping_add(4).cast::<i32>(),
                                34842i32,
                                6408i32,
                            );
                        }),
                    );
                }
                ffi::textures_set_texture_name(
                    textures,
                    this.add(GRAPHICS_SCREEN_RR_NORMAL_TEX),
                    c_text(c"RR::Normal Roughness"),
                );
                ffi::render_target_color_2(
                    ffi::render_target_color_2(
                        ffi::render_target_color_2(
                            this.add(GRAPHICS_SCENE_TARGET),
                            this.add(GRAPHICS_SCREEN_RR_ALBEDO_TEX),
                        ),
                        this.add(GRAPHICS_SCREEN_RR_SPECULAR_TEX),
                    ),
                    this.add(GRAPHICS_SCREEN_RR_NORMAL_TEX),
                );
                *this.add(GRAPHICS_RR_GUIDES).cast::<bool>() = true;
                {
                    crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 1963)
                        .bytes(b"DLSS Ray Reconstruction: the scene writes its guides")
                        .newline();
                }
            }
            ffi::render_target_depth_2(
                this.add(GRAPHICS_SCENE_TARGET),
                this.add(GRAPHICS_SCREEN_DEPTH_TEX),
            );
            ffi::graphics_bind_render_target(this, this.add(GRAPHICS_SCENE_TARGET));
            *this.add(GRAPHICS_FRAMEBUFFER_EXISTS).cast::<bool>() = true;
            ffi::temporal_reset();
            ffi::graphics_pop_render_target(this);
        }
        ffi::graphics_set_up_shadow_textures(this);
        if *this.add(GRAPHICS_FIRST_LOAD).cast::<bool>() {
            ffi::textures_set_wrap(textures, 10497i32 as u32);
            {
                let tmp_74 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_75 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                ffi::asset_ref_assign(
                    this.add(GRAPHICS_NOISE_REF),
                    tmp_75.create(|dst| {
                        ffi::asset_manager_load_sync(
                            dst,
                            ffi::engine_get_asset_manager(ffi::engine_instance()),
                            tmp_74.create(|dst| {
                                ffi::init_basic_string_2(dst, c_text(c"Data/Textures/noise.tga"));
                            }),
                            ((PX_NOREDUCE as i32) | (PX_NOCONVERT as i32)) as u32,
                            0i32 as u32,
                        );
                    }),
                );
            }
            {
                let tmp_76 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_77 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                ffi::asset_ref_assign(
                    this.add(GRAPHICS_PURE_NOISE_REF),
                    tmp_77.create(|dst| {
                        ffi::asset_manager_load_sync(
                            dst,
                            ffi::engine_get_asset_manager(ffi::engine_instance()),
                            tmp_76.create(|dst| {
                                ffi::init_basic_string_2(
                                    dst,
                                    c_text(c"Data/Textures/purenoise_nocompress.tga"),
                                );
                            }),
                            ((PX_NOREDUCE as i32) | (PX_NOCONVERT as i32)) as u32,
                            0i32 as u32,
                        );
                    }),
                );
            }
            resources::get_integerv(35661i32 as u32, this.add(GRAPHICS_MAX_TEXTURE_UNITS));
            {
                crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 1982)
                    .number((this.add(GRAPHICS_MAX_TEXTURE_UNITS)).cast::<i32>().read())
                    .bytes(b" texture units supported.")
                    .newline();
            }
            if *this.add(GRAPHICS_MAX_TEXTURE_UNITS).cast::<i32>() < 16i32 {
                ffi::display_error(
                    c_text(c"Warning"),
                    c_text(c"Fewer than 16 texture units supported!"),
                );
            }
            let mut param: i32 = 0i32;
            resources::get_integerv(35658i32 as u32, (&raw mut param).cast::<u8>());
            {
                crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 1998)
                    .bytes(b"GL_MAX_VERTEX_UNIFORM_COMPONENTS: ")
                    .number((param) as i32)
                    .newline();
            }
        }
        resources::get_integerv(34921i32 as u32, this.add(GRAPHICS_MAX_VERTEX_ATTRIB_ARRAYS));
        *this.add(GRAPHICS_OLD_RENDER_DIMS).cast::<i32>() =
            *this.add(GRAPHICS_RENDER_DIMS).cast::<i32>();
        *this
            .add(GRAPHICS_OLD_RENDER_DIMS)
            .wrapping_add(4)
            .cast::<i32>() = *this.add(GRAPHICS_RENDER_DIMS).wrapping_add(4).cast::<i32>();
        *this.add(GRAPHICS_OLD_SCENE_DIMS).cast::<i32>() =
            *this.add(GRAPHICS_SCENE_DIMS).cast::<i32>();
        *this
            .add(GRAPHICS_OLD_SCENE_DIMS)
            .wrapping_add(4)
            .cast::<i32>() = *this.add(GRAPHICS_SCENE_DIMS).wrapping_add(4).cast::<i32>();
        *this.add(GRAPHICS_OLD_FSAA_SAMPLES).cast::<i32>() =
            ffi::graphics_config_fsaa_samples(this.add(GRAPHICS_CONFIG));
        *this.add(GRAPHICS_OLD_TEMPORAL_AA).cast::<i32>() =
            ffi::graphics_config_temporal_aa(this.add(GRAPHICS_CONFIG));
        *this.add(GRAPHICS_OLD_RR_GUIDES).cast::<bool>() = rr_wanted;
        *this.add(GRAPHICS_FIRST_LOAD).cast::<bool>() = false;
        *this.add(GRAPHICS_GL_LIB_LOADED).cast::<bool>() = true;
        *this.add(GRAPHICS_SETTINGS_CHANGED).cast::<bool>() = true;
        ffi::graphics_set_seamless_cubemaps(
            this,
            *this
                .add(GRAPHICS_CONFIG)
                .add(GRAPHICS_CONFIG_SEAMLESS_CUBEMAPS)
                .cast::<bool>(),
        );
        if !ffi::use_vulkan() {
            if !gl(|gl| gl.GenVertexArrays.is_loaded()) {
                ffi::fatal_error_2(
                    c_text(c"Error"),
                    c_text(c"No support detected for vertex array objects"),
                );
            }
            // Needed for a core context. Overgrowth Online: one per context; a new one
            // has every attribute off, so the cache starts over with it
            if (*this.add(GRAPHICS_VAO).cast::<u32>() == (0i32 as u32))
                || (*this.add(GRAPHICS_VAO_CONTEXT).cast::<Ptr>()
                    != *this.add(GRAPHICS_GL_CONTEXT).cast::<Ptr>())
            {
                gl(|gl| gl.GenVertexArrays(1i32, (this.add(GRAPHICS_VAO)).cast()));
                *this.add(GRAPHICS_VAO_CONTEXT).cast::<Ptr>() =
                    *this.add(GRAPHICS_GL_CONTEXT).cast::<Ptr>();
                *this.add(GRAPHICS_ACTIVE_VERTEX_ATTRIB_ARRAYS).cast::<u32>() = 0i32 as u32;
                *this.add(GRAPHICS_WANTED_VERTEX_ATTRIB_ARRAYS).cast::<u32>() = 0i32 as u32;
            }
            gl(|gl| gl.BindVertexArray(*this.add(GRAPHICS_VAO).cast::<u32>()));
            if (ffi::global_gl_version_4_0()) || (ffi::global_gl_arb_texture_cube_map_array()) {
                {
                    crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 2030)
                        .bytes(b"GL_ARB_texture_cube_map_array is available")
                        .newline();
                }
            } else {
                {
                    crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 2032)
                        .bytes(b"GL_ARB_texture_cube_map_array is NOT available")
                        .newline();
                }
            }
            if !(ffi::global_gl_ext_texture_compression_s3tc()) {
                {
                    crate::logging::Line::new(FATAL, b"__", b"graphics.cpp", 2036)
                        .bytes(b"Missing necessary GL extension: EXT_texture_compression_s3tc")
                        .newline();
                }
            }
            if !(ffi::global_gl_ext_texture_s_rgb()) {
                {
                    crate::logging::Line::new(FATAL, b"__", b"graphics.cpp", 2040)
                        .bytes(b"Missing necessary GL extension: EXT_texture_sRGB")
                        .newline();
                }
            }
        }
        {
            crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 2047)
                .bytes(b"Unassuming that any EBO or VBO is bound")
                .newline();
        }
        *this.add(GRAPHICS_VBO_ELEMENT_BOUND).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(GRAPHICS_VBO_ARRAY_BOUND).cast::<i32>() = 1i32.wrapping_neg();
    }
}
pub(crate) unsafe extern "C" fn graphics_init_screen_callback() {
    unsafe {
        {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::string_variant_assign(
                    ffi::config_get_ref(ffi::global_config(), c_text(c"renderer")),
                    tmp.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"gl"));
                    }),
                );
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::config_save(
                    ffi::global_config(),
                    tmp_2.create(|dst| {
                        ffi::get_config_path(dst);
                    }),
                );
            }
        }
    }
}

// Graphics::BlitColorBuffer
pub(crate) unsafe extern "C" fn graphics_blit_color_buffer(this: Ptr) {
    unsafe {
        // (Overgrowth Online stage 5.0: colour and velocity, through BlitRenderTarget)
        let all_storage = std::pin::pin!(Storage::<16>::new(None));
        let all = all_storage.create(|dst| {
            ffi::init_pixel_rect(
                dst,
                0i32,
                0i32,
                *this.add(GRAPHICS_SCENE_DIMS).cast::<i32>(),
                *this.add(GRAPHICS_SCENE_DIMS).wrapping_add(4).cast::<i32>(),
            );
        });
        ffi::graphics_blit_render_target_2(
            this,
            this.add(GRAPHICS_MULTISAMPLE_TARGET),
            0i32,
            all,
            this.add(GRAPHICS_SCENE_TARGET),
            0i32,
            all,
        );
        ffi::graphics_blit_render_target_2(
            this,
            this.add(GRAPHICS_MULTISAMPLE_TARGET),
            1i32,
            all,
            this.add(GRAPHICS_SCENE_TARGET),
            1i32,
            all,
        );
    }
}

// Graphics::SetFromConfig
pub(crate) unsafe extern "C" fn graphics_set_from_config(this: Ptr, config: Ptr, dynamic: bool) {
    unsafe {
        if dynamic
            && ((ffi::graphics_config_full_screen(this.add(GRAPHICS_CONFIG)) as i32)
                == (K_WINDOWED as i32))
        {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::graphics_config_set_screen_width(
                    this.add(GRAPHICS_CONFIG),
                    ffi::string_variant_to_number_2(ffi::config_at(
                        config,
                        tmp.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"screenwidth"));
                        }),
                    )),
                );
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::graphics_config_set_screen_height(
                    this.add(GRAPHICS_CONFIG),
                    ffi::string_variant_to_number_2(ffi::config_at(
                        config,
                        tmp_2.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"screenheight"));
                        }),
                    )),
                );
            }
        }
        if !dynamic {
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::graphics_config_set_screen_width(
                    this.add(GRAPHICS_CONFIG),
                    ffi::string_variant_to_number_2(ffi::config_at(
                        config,
                        tmp_3.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"screenwidth"));
                        }),
                    )),
                );
            }
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::graphics_config_set_screen_height(
                    this.add(GRAPHICS_CONFIG),
                    ffi::string_variant_to_number_2(ffi::config_at(
                        config,
                        tmp_4.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"screenheight"));
                        }),
                    )),
                );
            }
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::graphics_config_set_fullscreen(
                    this.add(GRAPHICS_CONFIG),
                    ffi::string_variant_to_number_2(ffi::config_at(
                        config,
                        tmp_5.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"fullscreen"));
                        }),
                    )) as u32,
                );
            }
            {
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::graphics_config_set_texture_reduce(
                    this.add(GRAPHICS_CONFIG),
                    ffi::string_variant_to_number_2(ffi::config_at(
                        config,
                        tmp_6.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"texture_reduce"));
                        }),
                    )),
                );
            }
            {
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::graphics_config_set_fsaa_samples(
                    this.add(GRAPHICS_CONFIG),
                    ffi::string_variant_to_number_2(ffi::config_at(
                        config,
                        tmp_7.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"multisample"));
                        }),
                    )),
                );
            }
            // (Overgrowth Online: a DLSS mode chosen as anti-aliasing, before the upscaler
            // setting: the upscaler now, TAA as the anti-aliasing for when it's off)
            let settings: Ptr = config;
            let old_mode: i32 = {
                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::string_variant_to_number_2(ffi::config_at(
                    settings,
                    tmp_8.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"temporal_aa"));
                    }),
                ))
            };
            if {
                let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ((ffi::string_variant_to_number_2(ffi::config_at(
                    settings,
                    tmp_9.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"upscaler"));
                    }),
                )) == 0i32)
                    && (old_mode >= 2i32))
                    && (old_mode <= 6i32)
            } {
                ffi::string_variant_assign_2(
                    ffi::config_get_ref(settings, c_text(c"upscaler")),
                    1i32,
                );
                {
                    let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::string_variant_assign_2(
                        ffi::config_get_ref(settings, c_text(c"upscaler_quality")),
                        crate::math::scalar::minimum::<i32>(
                            4i32,
                            (ffi::string_variant_to_number_2(ffi::config_at(
                                settings,
                                tmp_11.create(|dst| {
                                    ffi::init_basic_string_2(dst, c_text(c"temporal_aa"));
                                }),
                            )))
                            .wrapping_sub(2i32),
                        ),
                    );
                }
                ffi::string_variant_assign_2(
                    ffi::config_get_ref(settings, c_text(c"temporal_aa")),
                    1i32,
                );
            }
            ffi::graphics_config_set_temporal_aa(
                this.add(GRAPHICS_CONFIG),
                ffi::graphics_temporal_mode_from_config(config),
            );
            {
                let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::graphics_config_set_anisotropy(
                    this.add(GRAPHICS_CONFIG),
                    ffi::string_variant_to_number_3(ffi::config_at(
                        config,
                        tmp_13.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"anisotropy"));
                        }),
                    )),
                );
            }
            {
                let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::graphics_config_set_v_sync(
                    this.add(GRAPHICS_CONFIG),
                    ffi::string_variant_to_number(ffi::config_at(
                        config,
                        tmp_14.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"vsync"));
                        }),
                    )),
                );
            }
            {
                let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::graphics_config_set_limit_fps_in_game(
                    this.add(GRAPHICS_CONFIG),
                    ffi::string_variant_to_number(ffi::config_at(
                        config,
                        tmp_15.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"limit_fps_in_game"));
                        }),
                    )),
                );
            }
            {
                let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::graphics_config_set_max_frame_rate(
                    this.add(GRAPHICS_CONFIG),
                    ffi::string_variant_to_number_2(ffi::config_at(
                        config,
                        tmp_16.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"max_frame_rate"));
                        }),
                    )),
                );
            }
            {
                let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *this
                    .add(GRAPHICS_CONFIG)
                    .add(GRAPHICS_CONFIG_MOTION_BLUR_AMOUNT)
                    .cast::<f32>() = ffi::string_variant_to_number_3(ffi::config_at(
                    config,
                    tmp_17.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"motion_blur_amount"));
                    }),
                ));
            }
            {
                let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::graphics_config_set_simple_fog(
                    this.add(GRAPHICS_CONFIG),
                    ffi::string_variant_to_number(ffi::config_at(
                        config,
                        tmp_18.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"simple_fog"));
                        }),
                    )),
                );
            }
            {
                let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::graphics_config_set_detail_objects(
                    this.add(GRAPHICS_CONFIG),
                    ffi::string_variant_to_number(ffi::config_at(
                        config,
                        tmp_19.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"detail_objects"));
                        }),
                    )),
                );
            }
            {
                let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::graphics_config_set_detail_object_decals(
                    this.add(GRAPHICS_CONFIG),
                    ffi::string_variant_to_number(ffi::config_at(
                        config,
                        tmp_20.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"detail_object_decals"));
                        }),
                    )),
                );
            }
            {
                let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::graphics_config_set_detail_object_lowres(
                    this.add(GRAPHICS_CONFIG),
                    ffi::string_variant_to_number(ffi::config_at(
                        config,
                        tmp_21.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"detail_object_lowres"));
                        }),
                    )),
                );
            }
            {
                let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::graphics_config_set_detail_object_shadows(
                    this.add(GRAPHICS_CONFIG),
                    !(ffi::string_variant_to_number(ffi::config_at(
                        config,
                        tmp_22.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"detail_object_disable_shadows"));
                        }),
                    ))),
                );
            }
            {
                let tmp_23 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::graphics_config_set_depth_of_field(
                    this.add(GRAPHICS_CONFIG),
                    ffi::string_variant_to_number(ffi::config_at(
                        config,
                        tmp_23.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"depth_of_field"));
                        }),
                    )),
                );
            }
            {
                let tmp_24 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::graphics_config_set_depth_of_field_reduced(
                    this.add(GRAPHICS_CONFIG),
                    ffi::string_variant_to_number(ffi::config_at(
                        config,
                        tmp_24.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"depth_of_field_reduced"));
                        }),
                    )),
                );
            }
        }
        {
            let tmp_25 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::graphics_config_set_blood(
                this.add(GRAPHICS_CONFIG),
                ffi::string_variant_to_number_2(ffi::config_at(
                    config,
                    tmp_25.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"blood"));
                    }),
                )),
            );
        }
        {
            let tmp_26 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_27 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_28 = std::pin::pin!(Storage::<12>::new(None));
            ffi::graphics_config_set_blood_color(
                this.add(GRAPHICS_CONFIG),
                tmp_28.create(|dst| {
                    ffi::graphics_config_blood_color_from_string(tmp_27.create(|dst| {
                        ffi::string_variant_str(
                            dst,
                            ffi::config_at(
                                config,
                                tmp_26.create(|dst| {
                                    ffi::init_basic_string_2(dst, c_text(c"blood_color"));
                                }),
                            ),
                        );
                    }))
                    .store(dst);
                }),
            );
        }
        {
            let tmp_29 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::graphics_config_set_split_screen(
                this.add(GRAPHICS_CONFIG),
                ffi::string_variant_to_number(ffi::config_at(
                    config,
                    tmp_29.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"split_screen"));
                    }),
                )),
            );
        }
        {
            let tmp_30 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this
                .add(GRAPHICS_CONFIG)
                .add(GRAPHICS_CONFIG_SEAMLESS_CUBEMAPS)
                .cast::<bool>() = ffi::string_variant_to_number(ffi::config_at(
                config,
                tmp_30.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"seamless_cubemaps"));
                }),
            ));
        }
        {
            let tmp_31 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::graphics_set_simple_shadows(
                this,
                ffi::string_variant_to_number(ffi::config_at(
                    config,
                    tmp_31.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"simple_shadows"));
                    }),
                )),
            );
        }
        {
            let tmp_32 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::graphics_set_simple_water(
                this,
                ffi::string_variant_to_number(ffi::config_at(
                    config,
                    tmp_32.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"simple_water"));
                    }),
                )),
            );
        }
        {
            let tmp_33 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::graphics_set_particle_field_simple(
                this,
                ffi::string_variant_to_number(ffi::config_at(
                    config,
                    tmp_33.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"particle_field_simple"));
                    }),
                )),
            );
        }
        {
            let tmp_34 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::graphics_set_detail_objects_reduced(
                this,
                ffi::string_variant_to_number(ffi::config_at(
                    config,
                    tmp_34.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"detail_objects_reduced"));
                    }),
                )),
            );
        }
        {
            let tmp_35 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *ffi::global_g_attrib_envobj_instancing_enabled().cast::<bool>() =
                ffi::string_variant_to_number(ffi::config_at(
                    config,
                    tmp_35.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"attrib_envobj_instancing"));
                    }),
                ));
        }
        {
            let tmp_36 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *ffi::global_g_perform_occlusion_query().cast::<bool>() =
                ffi::string_variant_to_number(ffi::config_at(
                    config,
                    tmp_36.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"occlusion_query"));
                    }),
                ));
        }
        {
            let tmp_37 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *ffi::global_g_gamma_correct_final_output().cast::<bool>() =
                ffi::string_variant_to_number(ffi::config_at(
                    config,
                    tmp_37.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"gamma_correct_final_output"));
                    }),
                ));
        }
        {
            let tmp_38 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::graphics_config_set_target_monitor(
                this.add(GRAPHICS_CONFIG),
                ffi::string_variant_to_number_2(ffi::config_at(
                    config,
                    tmp_38.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"target_monitor"));
                    }),
                )),
            );
        }
    }
}

// Graphics::SetWindowGrab
pub(crate) unsafe extern "C" fn graphics_set_window_grab(this: Ptr, val: bool) {
    unsafe {
        if !val || (ffi::sdl_get_keyboard_focus() == *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>()) {
            ffi::sdl_set_window_grab(
                *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                if val { SDL_TRUE } else { SDL_FALSE },
            );
        }
    }
}

// Graphics::SetLineWidth
pub(crate) unsafe extern "C" fn graphics_set_line_width(this: Ptr, val: i32) {
    unsafe {
        if *this.add(GRAPHICS_LINE_WIDTH).cast::<i32>() != val {
            *this.add(GRAPHICS_LINE_WIDTH).cast::<i32>() = val;
            if !ffi::use_vulkan() {
                gl(|gl| gl.LineWidth(val as f32));
            }
        }
    }
}

// Graphics::LogGPUMemory
pub(crate) unsafe extern "C" fn graphics_log_gpu_memory(_this: Ptr, when: Ptr) {
    unsafe {
        if ffi::use_vulkan() {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 2149)
                    .bytes(b"GPU memory ")
                    .c_string(when)
                    .bytes(b": ")
                    .text(tmp_2.create(|dst| {
                        ffi::vk_backend_memory_description(dst);
                    }))
                    .newline();
            }
            return;
        }
        memory::report(when);
    }
}

// Graphics::ResizeWindow
pub(crate) unsafe extern "C" fn graphics_resize_window(this: Ptr, w: Ptr, h: Ptr) {
    unsafe {
        if (ffi::graphics_config_full_screen(this.add(GRAPHICS_CONFIG)) as i32)
            == (K_FULLSCREEN as i32)
        {
            let fullscreen_mode_storage = std::pin::pin!(Storage::<24>::new(None));
            let fullscreen_mode = fullscreen_mode_storage.create(|dst| {
                zero_bytes(dst, 24);
            });
            ffi::sdl_memset(fullscreen_mode, 0i32, 24u64);
            *fullscreen_mode.add(SDL_DISPLAY_MODE_FORMAT).cast::<u32>() = SDL_PIXELFORMAT_RGB888;
            *fullscreen_mode.add(SDL_DISPLAY_MODE_W).cast::<i32>() = *w.cast::<i32>();
            *fullscreen_mode.add(SDL_DISPLAY_MODE_H).cast::<i32>() = *h.cast::<i32>();
            let closest_fullscreen_mode_storage = std::pin::pin!(Storage::<24>::new(None));
            let closest_fullscreen_mode = closest_fullscreen_mode_storage.create(|dst| {
                zero_bytes(dst, 24);
            });
            if ffi::sdl_get_closest_display_mode(
                ffi::graphics_config_target_monitor(this.add(GRAPHICS_CONFIG)),
                fullscreen_mode,
                closest_fullscreen_mode,
            ) == NULL
            {
                {
                    crate::logging::Line::new(FATAL, b"__", b"graphics.cpp", 2178)
                        .c_string(ffi::sdl_get_error())
                        .newline();
                }
            }
            if ffi::sdl_set_window_display_mode(
                *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                closest_fullscreen_mode,
            ) != 0i32
            {
                {
                    crate::logging::Line::new(FATAL, b"__", b"graphics.cpp", 2181)
                        .c_string(ffi::sdl_get_error())
                        .newline();
                }
            }
            ffi::sdl_set_window_size(
                *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                *closest_fullscreen_mode
                    .add(SDL_DISPLAY_MODE_W)
                    .cast::<i32>(),
                *closest_fullscreen_mode
                    .add(SDL_DISPLAY_MODE_H)
                    .cast::<i32>(),
            );
            *w.cast::<i32>() = *closest_fullscreen_mode
                .add(SDL_DISPLAY_MODE_W)
                .cast::<i32>();
            *h.cast::<i32>() = *closest_fullscreen_mode
                .add(SDL_DISPLAY_MODE_H)
                .cast::<i32>();
        } else {
            ffi::sdl_set_window_size(
                *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                *w.cast::<i32>(),
                *h.cast::<i32>(),
            );
        }
        if ((ffi::graphics_config_full_screen(this.add(GRAPHICS_CONFIG)) as i32)
            == (K_FULLSCREEN_BORDERLESS as i32))
            || ((ffi::graphics_config_full_screen(this.add(GRAPHICS_CONFIG)) as i32)
                == (K_WINDOWED_BORDERLESS as i32))
        {
            let target_monitor: i32 =
                ffi::graphics_config_target_monitor(this.add(GRAPHICS_CONFIG));
            ffi::sdl_set_window_position(
                *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                (805240832u32 | (target_monitor as u32)) as i32,
                (805240832u32 | (target_monitor as u32)) as i32,
            );
        }
        ffi::get_drawable_size(
            *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
            this.add(GRAPHICS_WINDOW_DIMS),
            this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4),
        );
    }
}

// Graphics::SetUpWindowDims
pub(crate) unsafe extern "C" fn graphics_set_up_window_dims(this: Ptr, w: Ptr, h: Ptr) {
    unsafe {
        {
            match ffi::graphics_config_full_screen(this.add(GRAPHICS_CONFIG)) as i32 {
                key if key == (K_WINDOWED as i32) || key == (K_WINDOWED_BORDERLESS as i32) => {
                    ffi::graphics_resize_window(this, w, h);
                    *this.add(GRAPHICS_WINDOW_DIMS).cast::<i32>() = *w.cast::<i32>();
                    *this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4).cast::<i32>() =
                        *h.cast::<i32>();
                    *this.add(GRAPHICS_RENDER_DIMS).cast::<i32>() =
                        *this.add(GRAPHICS_WINDOW_DIMS).cast::<i32>();
                    *this.add(GRAPHICS_RENDER_DIMS).wrapping_add(4).cast::<i32>() =
                        *this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4).cast::<i32>();
                    *this.add(GRAPHICS_RENDER_OUTPUT_DIMS).cast::<i32>() =
                        *this.add(GRAPHICS_WINDOW_DIMS).cast::<i32>();
                    *this
                        .add(GRAPHICS_RENDER_OUTPUT_DIMS)
                        .wrapping_add(4)
                        .cast::<i32>() =
                        *this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4).cast::<i32>();
                }
                key if key == (K_FULLSCREEN as i32) => {
                    ffi::graphics_resize_window(this, w, h);
                    ffi::sdl_get_window_size(
                        *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                        this.add(GRAPHICS_RENDER_DIMS),
                        this.add(GRAPHICS_RENDER_DIMS).wrapping_add(4),
                    );
                    ffi::sdl_get_window_size(
                        *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                        this.add(GRAPHICS_RENDER_OUTPUT_DIMS),
                        this.add(GRAPHICS_RENDER_OUTPUT_DIMS).wrapping_add(4),
                    );
                }
                key if key == (K_FULLSCREEN_BORDERLESS as i32) => {
                    *this.add(GRAPHICS_RENDER_DIMS).cast::<i32>() = *w.cast::<i32>();
                    *this.add(GRAPHICS_RENDER_DIMS).wrapping_add(4).cast::<i32>() =
                        *h.cast::<i32>();
                    *this.add(GRAPHICS_RENDER_OUTPUT_DIMS).cast::<i32>() =
                        *this.add(GRAPHICS_WINDOW_DIMS).cast::<i32>();
                    *this
                        .add(GRAPHICS_RENDER_OUTPUT_DIMS)
                        .wrapping_add(4)
                        .cast::<i32>() =
                        *this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4).cast::<i32>();
                    if *this.add(GRAPHICS_RENDER_OUTPUT_DIMS).cast::<i32>()
                        > ((*this
                            .add(GRAPHICS_RENDER_OUTPUT_DIMS)
                            .wrapping_add(4)
                            .cast::<i32>())
                        .wrapping_mul(*this.add(GRAPHICS_RENDER_DIMS).cast::<i32>()))
                        .wrapping_div(*this.add(GRAPHICS_RENDER_DIMS).wrapping_add(4).cast::<i32>())
                    {
                        *this.add(GRAPHICS_RENDER_OUTPUT_DIMS).cast::<i32>() = ((*this
                            .add(GRAPHICS_RENDER_OUTPUT_DIMS)
                            .wrapping_add(4)
                            .cast::<i32>())
                        .wrapping_mul(*this.add(GRAPHICS_RENDER_DIMS).cast::<i32>()))
                        .wrapping_div(
                            *this.add(GRAPHICS_RENDER_DIMS).wrapping_add(4).cast::<i32>(),
                        );
                    } else {
                        if *this.add(GRAPHICS_RENDER_OUTPUT_DIMS).cast::<i32>()
                            < ((*this
                                .add(GRAPHICS_RENDER_OUTPUT_DIMS)
                                .wrapping_add(4)
                                .cast::<i32>())
                            .wrapping_mul(*this.add(GRAPHICS_RENDER_DIMS).cast::<i32>()))
                            .wrapping_div(
                                *this.add(GRAPHICS_RENDER_DIMS).wrapping_add(4).cast::<i32>(),
                            )
                        {
                            *this
                                .add(GRAPHICS_RENDER_OUTPUT_DIMS)
                                .wrapping_add(4)
                                .cast::<i32>() = ((*this
                                .add(GRAPHICS_RENDER_OUTPUT_DIMS)
                                .cast::<i32>())
                            .wrapping_mul(
                                *this.add(GRAPHICS_RENDER_DIMS).wrapping_add(4).cast::<i32>(),
                            ))
                            .wrapping_div(*this.add(GRAPHICS_RENDER_DIMS).cast::<i32>());
                        }
                    }
                }
                _ => {}
            }
        }
        ffi::graphics_config_set_screen_width(this.add(GRAPHICS_CONFIG), *w.cast::<i32>());
        ffi::graphics_config_set_screen_height(this.add(GRAPHICS_CONFIG), *h.cast::<i32>());
    }
}

// Graphics::SetResolution
pub(crate) unsafe extern "C" fn graphics_set_resolution(
    this: Ptr,
    mut w: i32,
    mut h: i32,
    force: bool,
) {
    unsafe {
        {
            crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 2233)
                .bytes(b"SetResolution has been called")
                .newline();
        }
        if ((*this.add(GRAPHICS_RENDER_DIMS).cast::<i32>() == w)
            && (*this.add(GRAPHICS_RENDER_DIMS).wrapping_add(4).cast::<i32>() == h))
            && !force
        {
            return;
        }
        ffi::graphics_set_up_window_dims(
            this,
            (&raw mut w).cast::<u8>(),
            (&raw mut h).cast::<u8>(),
        );
        if *this.add(GRAPHICS_INITIALIZED).cast::<bool>() {
            ffi::graphics_init_screen(this);
        }
        {
            crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 2241)
                .bytes(b"Updating the screen resolution in the config file.")
                .newline();
        }
        ffi::string_variant_assign_2(
            ffi::config_get_ref(ffi::global_config(), c_text(c"screenwidth")),
            w,
        );
        ffi::string_variant_assign_2(
            ffi::config_get_ref(ffi::global_config(), c_text(c"screenheight")),
            h,
        );
        if *this.add(GRAPHICS_INITIALIZED).cast::<bool>() {
            {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                ffi::engine_inject_window_resize_event(
                    ffi::engine_instance(),
                    (tmp_3.create(|dst| {
                        ffi::init_ivec2(dst, w, h);
                    }))
                    .cast::<crate::view::WindowSize>()
                    .read_unaligned(),
                );
            }
        }
    }
}

// Graphics::SetTargetMonitor
pub(crate) unsafe extern "C" fn graphics_set_target_monitor(this: Ptr, target_monitor: i32) {
    unsafe {
        if ffi::sdl_get_window_display_index(*this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>())
            != target_monitor
        {
            if (*this.add(GRAPHICS_CURRENT_FULLSCREEN_TYPE).cast::<u32>() as i32)
                == (K_FULLSCREEN as i32)
            {
                ffi::sdl_set_window_fullscreen(
                    *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                    SDL_FALSE,
                );
                ffi::sdl_set_window_position(
                    *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                    (805240832u32 | (target_monitor as u32)) as i32,
                    (805240832u32 | (target_monitor as u32)) as i32,
                );
                ffi::sdl_set_window_fullscreen(
                    *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                    SDL_TRUE,
                );
            } else {
                ffi::sdl_set_window_position(
                    *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                    (805240832u32 | (target_monitor as u32)) as i32,
                    (805240832u32 | (target_monitor as u32)) as i32,
                );
            }
            let display_mode_storage = std::pin::pin!(Storage::<24>::new(None));
            let display_mode = display_mode_storage.create(|dst| {
                zero_bytes(dst, 24);
            });
            ffi::sdl_get_desktop_display_mode(
                ffi::graphics_config_target_monitor(this.add(GRAPHICS_CONFIG)),
                display_mode,
            );
            if (*this.add(GRAPHICS_WINDOW_DIMS).cast::<i32>()
                > *display_mode.add(SDL_DISPLAY_MODE_W).cast::<i32>())
                || (*this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4).cast::<i32>()
                    > *display_mode.add(SDL_DISPLAY_MODE_H).cast::<i32>())
            {
                ffi::graphics_set_resolution(
                    this,
                    *display_mode.add(SDL_DISPLAY_MODE_W).cast::<i32>(),
                    *display_mode.add(SDL_DISPLAY_MODE_H).cast::<i32>(),
                    true,
                );
            }
        }
    }
}

// Graphics::CheckForWindowResize
pub(crate) unsafe extern "C" fn graphics_check_for_window_resize(this: Ptr) {
    unsafe {
        let test_storage = std::pin::pin!(Storage::<8>::new(None));
        let test = test_storage.zeroed();
        ffi::get_drawable_size(
            *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
            test,
            test.wrapping_add(4),
        );
        if (*test.cast::<i32>() != *this.add(GRAPHICS_WINDOW_DIMS).cast::<i32>())
            || (*test.wrapping_add(4).cast::<i32>()
                != *this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4).cast::<i32>())
        {
            ffi::graphics_set_resolution(
                this,
                *test.cast::<i32>(),
                *test.wrapping_add(4).cast::<i32>(),
                true,
            );
        }
    }
}

// Graphics::SetFullscreen
pub(crate) unsafe extern "C" fn graphics_set_fullscreen(this: Ptr, val: u32) {
    unsafe {
        ffi::graphics_config_set_fullscreen(this.add(GRAPHICS_CONFIG), val);
        // Reapplying the current mode used to force SetResolution(..., true),
        // recreating every screen target for unrelated settings such as fog.
        if *this.add(GRAPHICS_INITIALIZED).cast::<bool>()
            && ((*this.add(GRAPHICS_CURRENT_FULLSCREEN_TYPE).cast::<u32>() as i32) == (val as i32))
        {
            return;
        }
        // If entering windowed mode, resize the window to half the display resolution and center it,
        // Otherwise the title bar (on windows at least) might appear outside of the screen bounds
        let mut resize: bool = false;
        let mut recenter: bool = false;
        'choice_1: {
            match val as i32 {
                key if key == (K_WINDOWED as i32) => {
                    {
                        if (*this.add(GRAPHICS_CURRENT_FULLSCREEN_TYPE).cast::<u32>() as i32)
                            != (K_WINDOWED as i32)
                        {
                            resize = true;
                            recenter = true;
                        }
                        ffi::sdl_set_window_fullscreen(
                            *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                            SDL_FALSE,
                        );
                        ffi::sdl_set_window_bordered(
                            *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                            SDL_TRUE,
                        );
                        break 'choice_1;
                    }
                    {
                        let mut w: i32 =
                            ffi::graphics_config_screen_width(this.add(GRAPHICS_CONFIG));
                        let mut h: i32 =
                            ffi::graphics_config_screen_height(this.add(GRAPHICS_CONFIG));
                        ffi::graphics_resize_window(
                            this,
                            (&raw mut w).cast::<u8>(),
                            (&raw mut h).cast::<u8>(),
                        );
                        ffi::sdl_set_window_fullscreen(
                            *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                            SDL_WINDOW_FULLSCREEN,
                        );
                        break 'choice_1;
                    }
                    {
                        ffi::sdl_set_window_fullscreen(
                            *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                            SDL_WINDOW_BORDERLESS,
                        );
                        ffi::sdl_set_window_bordered(
                            *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                            SDL_FALSE,
                        );
                        recenter = true;
                        break 'choice_1;
                    }
                    {
                        ffi::sdl_set_window_fullscreen(
                            *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                            SDL_WINDOW_BORDERLESS,
                        );
                        ffi::sdl_set_window_bordered(
                            *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                            SDL_FALSE,
                        );
                        let display_mode_storage = std::pin::pin!(Storage::<24>::new(None));
                        let display_mode = display_mode_storage.create(|dst| {
                            zero_bytes(dst, 24);
                        });
                        ffi::sdl_get_desktop_display_mode(
                            ffi::graphics_config_target_monitor(this.add(GRAPHICS_CONFIG)),
                            display_mode,
                        );
                        ffi::graphics_resize_window(
                            this,
                            display_mode.add(SDL_DISPLAY_MODE_W),
                            display_mode.add(SDL_DISPLAY_MODE_H),
                        );
                        break 'choice_1;
                    }
                }
                key if key == (K_FULLSCREEN as i32) => {
                    {
                        let mut w: i32 =
                            ffi::graphics_config_screen_width(this.add(GRAPHICS_CONFIG));
                        let mut h: i32 =
                            ffi::graphics_config_screen_height(this.add(GRAPHICS_CONFIG));
                        ffi::graphics_resize_window(
                            this,
                            (&raw mut w).cast::<u8>(),
                            (&raw mut h).cast::<u8>(),
                        );
                        ffi::sdl_set_window_fullscreen(
                            *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                            SDL_WINDOW_FULLSCREEN,
                        );
                        break 'choice_1;
                    }
                    {
                        ffi::sdl_set_window_fullscreen(
                            *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                            SDL_WINDOW_BORDERLESS,
                        );
                        ffi::sdl_set_window_bordered(
                            *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                            SDL_FALSE,
                        );
                        recenter = true;
                        break 'choice_1;
                    }
                    {
                        ffi::sdl_set_window_fullscreen(
                            *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                            SDL_WINDOW_BORDERLESS,
                        );
                        ffi::sdl_set_window_bordered(
                            *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                            SDL_FALSE,
                        );
                        let display_mode_storage_2 = std::pin::pin!(Storage::<24>::new(None));
                        let display_mode = display_mode_storage_2.create(|dst| {
                            zero_bytes(dst, 24);
                        });
                        ffi::sdl_get_desktop_display_mode(
                            ffi::graphics_config_target_monitor(this.add(GRAPHICS_CONFIG)),
                            display_mode,
                        );
                        ffi::graphics_resize_window(
                            this,
                            display_mode.add(SDL_DISPLAY_MODE_W),
                            display_mode.add(SDL_DISPLAY_MODE_H),
                        );
                        break 'choice_1;
                    }
                }
                key if key == (K_WINDOWED_BORDERLESS as i32) => {
                    {
                        ffi::sdl_set_window_fullscreen(
                            *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                            SDL_WINDOW_BORDERLESS,
                        );
                        ffi::sdl_set_window_bordered(
                            *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                            SDL_FALSE,
                        );
                        recenter = true;
                        break 'choice_1;
                    }
                    {
                        ffi::sdl_set_window_fullscreen(
                            *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                            SDL_WINDOW_BORDERLESS,
                        );
                        ffi::sdl_set_window_bordered(
                            *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                            SDL_FALSE,
                        );
                        let display_mode_storage_3 = std::pin::pin!(Storage::<24>::new(None));
                        let display_mode = display_mode_storage_3.create(|dst| {
                            zero_bytes(dst, 24);
                        });
                        ffi::sdl_get_desktop_display_mode(
                            ffi::graphics_config_target_monitor(this.add(GRAPHICS_CONFIG)),
                            display_mode,
                        );
                        ffi::graphics_resize_window(
                            this,
                            display_mode.add(SDL_DISPLAY_MODE_W),
                            display_mode.add(SDL_DISPLAY_MODE_H),
                        );
                        break 'choice_1;
                    }
                }
                key if key == (K_FULLSCREEN_BORDERLESS as i32) => {
                    ffi::sdl_set_window_fullscreen(
                        *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                        SDL_WINDOW_BORDERLESS,
                    );
                    ffi::sdl_set_window_bordered(
                        *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                        SDL_FALSE,
                    );
                    let display_mode_storage_4 = std::pin::pin!(Storage::<24>::new(None));
                    let display_mode = display_mode_storage_4.create(|dst| {
                        zero_bytes(dst, 24);
                    });
                    ffi::sdl_get_desktop_display_mode(
                        ffi::graphics_config_target_monitor(this.add(GRAPHICS_CONFIG)),
                        display_mode,
                    );
                    ffi::graphics_resize_window(
                        this,
                        display_mode.add(SDL_DISPLAY_MODE_W),
                        display_mode.add(SDL_DISPLAY_MODE_H),
                    );
                    break 'choice_1;
                }
                _ => {}
            }
        }
        if resize {
            let display_mode_2_storage = std::pin::pin!(Storage::<24>::new(None));
            let display_mode_2 = display_mode_2_storage.create(|dst| {
                zero_bytes(dst, 24);
            });
            ffi::sdl_get_desktop_display_mode(
                ffi::graphics_config_target_monitor(this.add(GRAPHICS_CONFIG)),
                display_mode_2,
            );
            ffi::graphics_set_resolution(
                this,
                (*display_mode_2.add(SDL_DISPLAY_MODE_W).cast::<i32>()).wrapping_div(2i32),
                (*display_mode_2.add(SDL_DISPLAY_MODE_H).cast::<i32>()).wrapping_div(2i32),
                true,
            );
        } else {
            ffi::graphics_set_resolution(
                this,
                *this.add(GRAPHICS_RENDER_DIMS).cast::<i32>(),
                *this.add(GRAPHICS_RENDER_DIMS).wrapping_add(4).cast::<i32>(),
                true,
            );
        }
        if recenter {
            ffi::sdl_set_window_position(
                *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
                (805240832u32
                    | (ffi::graphics_config_target_monitor(this.add(GRAPHICS_CONFIG)) as u32))
                    as i32,
                (805240832u32
                    | (ffi::graphics_config_target_monitor(this.add(GRAPHICS_CONFIG)) as u32))
                    as i32,
            );
        }
        ffi::get_drawable_size(
            *this.add(GRAPHICS_SDL_WINDOW).cast::<Ptr>(),
            this.add(GRAPHICS_WINDOW_DIMS),
            this.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4),
        );
        *this.add(GRAPHICS_CURRENT_FULLSCREEN_TYPE).cast::<u32>() = val;
    }
}

// Graphics::SetFSAA
pub(crate) unsafe extern "C" fn graphics_set_fsaa(this: Ptr, val: i32) {
    unsafe {
        if ffi::graphics_config_fsaa_setting(this.add(GRAPHICS_CONFIG)) != val {
            ffi::graphics_config_set_fsaa_samples(this.add(GRAPHICS_CONFIG), val);
            if *this.add(GRAPHICS_INITIALIZED).cast::<bool>() {
                ffi::graphics_init_screen(this);
            }
        }
    }
}

// Graphics::TemporalModeFromConfig
pub(crate) unsafe extern "C" fn graphics_temporal_mode_from_config(config: Ptr) -> i32 {
    unsafe {
        let quality: i32 = {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            crate::math::scalar::maximum::<i32>(
                0i32,
                crate::math::scalar::minimum::<i32>(
                    4i32,
                    ffi::string_variant_to_number_2(ffi::config_at(
                        config,
                        tmp_3.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"upscaler_quality"));
                        }),
                    )),
                ),
            )
        };
        {
            match {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::string_variant_to_number_2(ffi::config_at(
                    config,
                    tmp_5.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"upscaler"));
                    }),
                ))
            } {
                1i32 => 2i32.wrapping_add(quality),
                2i32 => 7i32.wrapping_add(quality),
                _ => {
                    let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    crate::math::scalar::maximum::<i32>(
                        0i32,
                        crate::math::scalar::minimum::<i32>(
                            11i32,
                            ffi::string_variant_to_number_2(ffi::config_at(
                                config,
                                tmp_8.create(|dst| {
                                    ffi::init_basic_string_2(dst, c_text(c"temporal_aa"));
                                }),
                            )),
                        ),
                    )
                }
            }
        }
    }
}

// Graphics::SetTemporalAA
pub(crate) unsafe extern "C" fn graphics_set_temporal_aa(this: Ptr, val: i32) {
    unsafe {
        if ffi::graphics_config_temporal_aa(this.add(GRAPHICS_CONFIG)) != val {
            ffi::graphics_config_set_temporal_aa(this.add(GRAPHICS_CONFIG), val);
            if *this.add(GRAPHICS_INITIALIZED).cast::<bool>() {
                ffi::graphics_init_screen(this);
            }
        }
    }
}

// Graphics::SetVsync
pub(crate) unsafe extern "C" fn graphics_set_vsync(this: Ptr, val: bool) {
    unsafe {
        if (ffi::graphics_config_v_sync(this.add(GRAPHICS_CONFIG)) as i32) == (val as i32) {
            return;
        }
        ffi::graphics_config_set_v_sync(this.add(GRAPHICS_CONFIG), val);
        ffi::apply_vsync(val);
    }
}

// Graphics::SetLimitFpsInGame
pub(crate) unsafe extern "C" fn graphics_set_limit_fps_in_game(this: Ptr, val: bool) {
    unsafe {
        ffi::graphics_config_set_limit_fps_in_game(this.add(GRAPHICS_CONFIG), val);
    }
}

// Graphics::SetMaxFrameRate
pub(crate) unsafe extern "C" fn graphics_set_max_frame_rate(this: Ptr, val: i32) {
    unsafe {
        ffi::graphics_config_set_max_frame_rate(this.add(GRAPHICS_CONFIG), val);
    }
}

// Graphics::SetSimpleFog
pub(crate) unsafe extern "C" fn graphics_set_simple_fog(this: Ptr, val: bool) {
    unsafe {
        ffi::graphics_config_set_simple_fog(this.add(GRAPHICS_CONFIG), val);
    }
}

// Graphics::SetDepthOfField
pub(crate) unsafe extern "C" fn graphics_set_depth_of_field(this: Ptr, val: bool) {
    unsafe {
        ffi::graphics_config_set_depth_of_field(this.add(GRAPHICS_CONFIG), val);
    }
}

// Graphics::SetDepthOfFieldReduced
pub(crate) unsafe extern "C" fn graphics_set_depth_of_field_reduced(this: Ptr, val: bool) {
    unsafe {
        ffi::graphics_config_set_depth_of_field_reduced(this.add(GRAPHICS_CONFIG), val);
    }
}

// Graphics::SetDetailObjects
pub(crate) unsafe extern "C" fn graphics_set_detail_objects(this: Ptr, val: bool) {
    unsafe {
        ffi::graphics_config_set_detail_objects(this.add(GRAPHICS_CONFIG), val);
    }
}

// Graphics::SetDetailObjectDecals
pub(crate) unsafe extern "C" fn graphics_set_detail_object_decals(this: Ptr, val: bool) {
    unsafe {
        ffi::graphics_config_set_detail_object_decals(this.add(GRAPHICS_CONFIG), val);
    }
}

// Graphics::SetDetailObjectLowres
pub(crate) unsafe extern "C" fn graphics_set_detail_object_lowres(this: Ptr, val: bool) {
    unsafe {
        ffi::graphics_config_set_detail_object_lowres(this.add(GRAPHICS_CONFIG), val);
    }
}

// Graphics::SetDetailObjectsReduced
pub(crate) unsafe extern "C" fn graphics_set_detail_objects_reduced(_this: Ptr, val: bool) {
    unsafe {
        if (*ffi::global_g_detail_objects_reduced().cast::<bool>() as i32) == (val as i32) {
            return;
        }
        *ffi::global_g_detail_objects_reduced().cast::<bool>() = val;
        *ffi::global_g_detail_objects_reduced_dirty().cast::<bool>() = true;
    }
}

// Graphics::SetDetailObjectShadows
pub(crate) unsafe extern "C" fn graphics_set_detail_object_shadows(this: Ptr, val: bool) {
    unsafe {
        ffi::graphics_config_set_detail_object_shadows(this.add(GRAPHICS_CONFIG), val);
    }
}

// Graphics::SetSeamlessCubemaps
pub(crate) unsafe extern "C" fn graphics_set_seamless_cubemaps(this: Ptr, val: bool) {
    unsafe {
        if ffi::use_vulkan() {
            *this
                .add(GRAPHICS_CONFIG)
                .add(GRAPHICS_CONFIG_SEAMLESS_CUBEMAPS)
                .cast::<bool>() = val;
            return;
        }
        if ((ffi::global_gl_version_3_2()) || (ffi::global_gl_arb_seamless_cube_map()))
            || (ffi::global_gl_arb_seamless_cubemap_per_texture())
        {
            if val {
                gl(|gl| gl.Enable(34895i32 as u32));
            } else {
                gl(|gl| gl.Disable(34895i32 as u32));
            }
            *this
                .add(GRAPHICS_CONFIG)
                .add(GRAPHICS_CONFIG_SEAMLESS_CUBEMAPS)
                .cast::<bool>() = val;
        }
    }
}

// ReversedDepthFunc

// Overgrowth Online (GL 4.6 stage 5.4): GL's state for a Vulkan draw
pub(crate) unsafe extern "C" fn reversed_depth_func(s: Ptr) -> i32 {
    unsafe {
        if *s.add(GRAPHICS_SHADOW_STATE_DEPTH_FUNC_UNSET).cast::<bool>() {
            return 516i32;
        }
        {
            match *s.add(GRAPHICS_SHADOW_STATE_DEPTH_FUNC_TYPE).cast::<i32>() {
                513i32 => 516i32,
                515i32 => 518i32,
                516i32 => 513i32,
                518i32 => 515i32,
                _ => *s.add(GRAPHICS_SHADOW_STATE_DEPTH_FUNC_TYPE).cast::<i32>(),
            }
        }
    }
}

// Graphics::VkDrawCall
pub(crate) unsafe extern "C" fn graphics_vk_draw_call(
    this: Ptr,
    mode: u32,
    first: u32,
    count: u32,
    indexed: bool,
    type_value: u32,
    indices: Ptr,
    instances: u32,
) {
    unsafe {
        use super::vulkan::vk_draw::{Draw, State};
        let shadow = this.add(GRAPHICS_SHADOW_STATE);
        let g = shadow.add(GRAPHICS_SHADOW_STATE_GL_STATE);
        let st = State {
            blend: g.add(GL_STATE_BLEND).cast::<bool>().read(),
            blend_src: g.add(GL_STATE_BLEND_SRC).cast::<u32>().read(),
            blend_dst: g.add(GL_STATE_BLEND_DST).cast::<u32>().read(),
            blend_alpha_src: g.add(GL_STATE_BLEND_ALPHA_SRC).cast::<u32>().read(),
            blend_alpha_dst: g.add(GL_STATE_BLEND_ALPHA_DST).cast::<u32>().read(),
            depth_test: g.add(GL_STATE_DEPTH_TEST).cast::<bool>().read(),
            depth_write: g.add(GL_STATE_DEPTH_WRITE).cast::<bool>().read(),
            depth_func: ffi::reversed_depth_func(shadow) as u32,
            cull: g.add(GL_STATE_CULL_FACE).cast::<bool>().read(),
            polygon_offset: shadow
                .add(GRAPHICS_SHADOW_STATE_POLYGON_OFFSET_ENABLE)
                .cast::<bool>()
                .read(),
            alpha_to_coverage: shadow
                .add(GRAPHICS_SHADOW_STATE_ALPHA_TO_COVERAGE)
                .cast::<bool>()
                .read(),
            color_mask: shadow.add(GRAPHICS_SHADOW_STATE_COLOR_MASK).read(),
            wireframe: this.add(GRAPHICS_WIREFRAME).cast::<bool>().read(),
            line_width: this.add(GRAPHICS_LINE_WIDTH).cast::<i32>().read().max(1) as f32,
            scissor_test: shadow
                .add(GRAPHICS_SHADOW_STATE_SCISSOR_TEST)
                .cast::<bool>()
                .read(),
            scissor: this.add(GRAPHICS_GL_SCISSOR).cast::<[i32; 4]>().read(),
            viewport: this.add(GRAPHICS_GL_VIEWPORT).cast::<[i32; 4]>().read(),
        };
        let shaders = ffi::shaders_instance();
        let bound = shaders.add(SHADERS_BOUND_PROGRAM).cast::<i32>().read();
        let programs = view::elements::<400>(shaders.add(SHADERS_PROGRAMS));
        let program = if (bound as u64) < programs.len() {
            programs
                .get(bound as u64)
                .add(PROGRAM_GL_PROGRAM)
                .cast::<u32>()
                .read()
        } else {
            0
        };
        ffi::vk_draw_draw(
            st,
            Draw {
                program,
                mode,
                first,
                count,
                instances,
                indices: indexed.then_some((type_value, indices as u64)),
            },
        );
    }
}

// LogSlowFrame

// (diagnostics, both renderers: config debug_skip_program skips the draws of programs
// whose name has it; debug_log_programs logs each program's first draw)
// (diagnostics, both renderers: config debug_frame_log logs each frame much slower than
// the last 120's median; on Vulkan, where it waited)
pub(crate) unsafe extern "C" fn log_slow_frame() {
    unsafe {
        static ONCE_ON: OnceValue<1> = OnceValue::new(None);
        let on = ONCE_ON.get(|dst| {
            {
                *dst.cast::<bool>() = crate::internal::config::lookup::boolean("debug_frame_log")
            };
        });
        if !(*on.cast::<bool>()) {
            return;
        }
        static ONCE_LAST: OnceValue<8> = OnceValue::new(None);
        let last = ONCE_LAST.get(|dst| {
            *dst.cast::<crate::wall::Time>() = crate::wall::Time::default();
        });
        static mut have_last: bool = false;
        static ONCE_TIMES: OnceValue<80> = OnceValue::new(Some(ffi::drop_deque));
        let times = ONCE_TIMES.get(|dst| {
            ffi::init_deque(dst);
        });
        static ONCE_FRAMES: OnceValue<8> = OnceValue::new(None);
        let frames = ONCE_FRAMES.get(|dst| {
            *dst.cast::<u64>() = 0i32 as u64;
        });
        static ONCE_LAST_PIPELINES: OnceValue<8> = OnceValue::new(None);
        let last_pipelines = ONCE_LAST_PIPELINES.get(|dst| {
            *dst.cast::<u64>() = 0i32 as u64;
        });
        let now = crate::wall::now();
        *frames.cast::<u64>() = (*frames.cast::<u64>()).wrapping_add(1u64);
        let mut pipelines: u64 = 0i32 as u64;
        if ffi::use_vulkan() {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(None));
                pipelines = *((tmp_2.create(|dst| {
                    ffi::vk_draw_get_stats(dst);
                }))
                .add(STATS_PIPELINES))
                .cast::<u64>();
            }
        }
        if have_last {
            let mut ms = (now - *last.cast()).ms();
            if ffi::deque_size(times) >= (60i32 as u64) {
                let sorted_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
                let sorted = {
                    let tmp_5 = std::pin::pin!(Storage::<32>::new(None));
                    let tmp_6 = std::pin::pin!(Storage::<32>::new(None));
                    sorted_storage.create(|dst| {
                        ffi::init_vector(
                            dst,
                            tmp_5.create(|dst| {
                                ffi::deque_begin(dst, times);
                            }),
                            tmp_6.create(|dst| {
                                ffi::deque_end(dst, times);
                            }),
                        );
                    })
                };
                {
                    let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                    ffi::std_nth_element(
                        tmp_7.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(sorted).first);
                        }),
                        tmp_9.create(|dst| {
                            view::set_pointer(
                                dst,
                                view::cursor(tmp_8.create(|dst| {
                                    view::set_pointer(dst, view::elements::<8>(sorted).first);
                                }))
                                .wrapping_offset(
                                    (((view::elements::<8>(sorted).len()).wrapping_div(2i32 as u64)
                                        as i64) as isize)
                                        .wrapping_mul(8),
                                ),
                            );
                        }),
                        tmp_10.create(|dst| {
                            view::set_pointer(dst, view::elements::<8>(sorted).last);
                        }),
                    );
                }
                let median: f64 = *(view::elements::<8>(sorted)
                    .get((view::elements::<8>(sorted).len()).wrapping_div(2i32 as u64)))
                .cast::<f64>();
                if ms > crate::math::scalar::maximum::<f64>(median * 1.6_f64, median + 2.0f64) {
                    let oss_storage =
                        std::pin::pin!(Storage::<376>::new(Some(ffi::drop_basic_ostringstream)));
                    let oss = oss_storage.create(|dst| {
                        ffi::init_basic_ostringstream(dst);
                    });
                    ffi::std_append(
                        ffi::basic_ostream_append_3(
                            ffi::std_append(
                                ffi::basic_ostream_append_3(
                                    ffi::std_append(
                                        ffi::basic_ostream_append_2(
                                            ffi::std_append(oss, c_text(c"Slow frame ")),
                                            *frames.cast::<u64>(),
                                        ),
                                        c_text(c": "),
                                    ),
                                    ms,
                                ),
                                c_text(c" ms (median "),
                            ),
                            median,
                        ),
                        c_text(c")"),
                    );
                    if ffi::use_vulkan() {
                        let d_storage = std::pin::pin!(Storage::<24>::new(None));
                        let d = d_storage.create(|dst| {
                            ffi::vk_backend_last_frame_diag(dst);
                        });
                        ffi::basic_ostream_append_2(
                            ffi::std_append(
                                ffi::basic_ostream_append_3(
                                    ffi::std_append(
                                        ffi::basic_ostream_append_4(
                                            ffi::std_append(
                                                ffi::basic_ostream_append_4(
                                                    ffi::std_append(
                                                        ffi::basic_ostream_append_3(
                                                            ffi::std_append(
                                                                oss,
                                                                c_text(c": slot wait "),
                                                            ),
                                                            *d.add(FRAME_DIAG_SLOT_WAIT_MS)
                                                                .cast::<f64>(),
                                                        ),
                                                        c_text(c" ms, submits "),
                                                    ),
                                                    *d.add(FRAME_DIAG_SUBMITS).cast::<u32>(),
                                                ),
                                                c_text(c", GPU waits "),
                                            ),
                                            *d.add(FRAME_DIAG_WAITS).cast::<u32>(),
                                        ),
                                        c_text(c" ("),
                                    ),
                                    *d.add(FRAME_DIAG_WAIT_MS).cast::<f64>(),
                                ),
                                c_text(c" ms), pipelines +"),
                            ),
                            pipelines.wrapping_sub(*last_pipelines.cast::<u64>()),
                        );
                    }
                    {
                        let tmp_14 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 2511)
                            .text(tmp_14.create(|dst| {
                                ffi::basic_ostringstream_str(dst, oss);
                            }))
                            .newline();
                    }
                }
            }
            ffi::deque_push_back(times, (&raw mut ms).cast::<u8>());
            if ffi::deque_size(times) > (120i32 as u64) {
                ffi::deque_pop_front(times);
            }
        }
        *last.cast() = now;
        have_last = true;
        *last_pipelines.cast::<u64>() = pipelines;
    }
}

struct MenuShaders {
    pending: std::collections::VecDeque<(Vec<u8>, u32)>,
    total: usize,
}
thread_local! {
    // All shader loading is scheduled on the owning graphics thread.
    static MENU_SHADERS:std::cell::OnceCell<std::cell::RefCell<MenuShaders>>=const{std::cell::OnceCell::new()};
}
// Graphics::VulkanMenuWarmUp
pub(crate) unsafe extern "C" fn graphics_vulkan_menu_warm_up(_this: Ptr) {
    unsafe {
        if !ffi::use_vulkan() {
            return;
        }
        let complete = MENU_SHADERS.with(|queue| {
            let work = queue.get_or_init(|| {
                let list = crate::graphics::vulkan::vk_draw::program_list();
                std::cell::RefCell::new(MenuShaders {
                    total: list.len(),
                    pending: list.into(),
                })
            });
            if work.borrow().pending.is_empty() {
                return true;
            }
            // A program is removed before reflection. Hold no queue borrow
            // across a call into the compiler, the driver or a progress callback.
            let start = crate::wall::now();
            let shaders = ffi::shaders_instance();
            while start.elapsed().whole_ms() < 2 {
                let Some((bytes, flags)) = work.borrow_mut().pending.pop_front() else {
                    break;
                };
                let text = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let name = text.create(|dst| {
                    crate::text::from_bytes(dst, bytes.as_ptr().cast_mut(), bytes.len() as u64)
                });
                if ffi::shaders_program_sources_exist(shaders, name) {
                    let id = ffi::shaders_return_program_2(shaders, name, flags);
                    ffi::shaders_create_program(shaders, id);
                }
            }
            false
        });
        if complete {
            ffi::vk_draw_start_warm_up();
            ffi::vk_draw_drain_warm_up();
        }
    }
}

// Graphics::VulkanWarmUpProgress
pub(crate) unsafe extern "C" fn graphics_vulkan_warm_up_progress(
    _this: Ptr,
    done: Ptr,
    total: Ptr,
    pipelines: Ptr,
) -> bool {
    unsafe {
        if !ffi::use_vulkan() {
            return false;
        }
        let Some((finished, count)) = MENU_SHADERS.with(|queue| {
            queue.get().map(|work| {
                let shaders = work.borrow();
                (shaders.total - shaders.pending.len(), shaders.total)
            })
        }) else {
            return false;
        };
        if finished < count {
            done.cast::<i32>().write(finished as i32);
            total.cast::<i32>().write(count as i32);
            pipelines.cast::<bool>().write(false);
            return true;
        }
        let mut d: u64 = 0i32 as u64;
        let mut t: u64 = 0i32 as u64;
        if !(ffi::vk_draw_warm_up_progress((&raw mut d).cast::<u8>(), (&raw mut t).cast::<u8>())) {
            return false;
        }
        *done.cast::<i32>() = d as i32;
        *total.cast::<i32>() = t as i32;
        *pipelines.cast::<bool>() = true;
        true
    }
}

const VULKAN_GUARD_FRAMES: u64 = 120;

unsafe fn retire_vulkan_start_guard() {
    unsafe {
        let path = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        ffi::deletefile(
            view::characters(path.create(|dst| {
                ffi::vulkan_start_guard(dst);
            }))
            .first,
        );
    }
}

// VulkanStartGuard

// Overgrowth Online (GL 4.6 stage 5.8): there from a Vulkan start until its first frames
pub(crate) unsafe extern "C" fn vulkan_start_guard(output: Ptr) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::std_add(
                output,
                tmp.create(|dst| {
                    ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                }),
                c_text(c"vulkan_starting.txt"),
            );
            output
        }
    }
}

// SkipDrawForDebug
pub(crate) unsafe extern "C" fn skip_draw_for_debug() -> bool {
    unsafe {
        static ONCE_SKIP: OnceValue<32> = OnceValue::new(Some(ffi::drop_basic_string));
        let skip = ONCE_SKIP.get(|dst| {
            {
                ffi::string_variant_str(
                    dst,
                    crate::internal::config::lookup::global_value("debug_skip_program"),
                )
            };
        });
        static ONCE_LOG_PROGRAMS: OnceValue<1> = OnceValue::new(None);
        let log_programs = ONCE_LOG_PROGRAMS.get(|dst| {
            {
                *dst.cast::<bool>() = crate::internal::config::lookup::boolean("debug_log_programs")
            };
        });
        if view::characters(skip).is_empty() && !(*log_programs.cast::<bool>()) {
            return false;
        }
        let shaders: Ptr = ffi::shaders_instance();
        if *shaders.add(SHADERS_BOUND_PROGRAM).cast::<i32>() < 0i32 {
            return false;
        }
        let name: Ptr = (view::elements::<400>(shaders.add(SHADERS_PROGRAMS))
            .get(*shaders.add(SHADERS_BOUND_PROGRAM).cast::<i32>() as u64))
        .add(PROGRAM_NAME);
        if *log_programs.cast::<bool>() {
            static ONCE_LOGGED: OnceValue<48> = OnceValue::new(Some(ffi::drop_set));
            let logged = ONCE_LOGGED.get(|dst| {
                ffi::init_set(dst);
            });
            if {
                let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                *((tmp_3.create(|dst| {
                    ffi::set_insert(dst, logged, name);
                }))
                .add(PAIR_SECOND_2))
                .cast::<bool>()
            } {
                {
                    crate::logging::Line::new(INFO, b"__", b"graphics.cpp", 2595)
                        .bytes(b"Draw program: ")
                        .text(name)
                        .newline();
                }
            }
        }
        !view::characters(skip).is_empty() && (ffi::basic_string_find(name, skip) != u64::MAX)
    }
}

// Graphics::DrawArrays
pub(crate) unsafe extern "C" fn graphics_draw_arrays(this: Ptr, mode: u32, first: i32, count: u32) {
    unsafe {
        if ffi::skip_draw_for_debug() {
            return;
        }
        ffi::shaders_flush_shadow_block(ffi::shaders_instance());
        ffi::graphics_set_vertex_attrib_arrays(this);
        if ffi::use_vulkan() {
            ffi::graphics_vk_draw_call(
                this,
                mode,
                first as u32,
                count,
                false,
                0i32 as u32,
                NULL,
                1i32 as u32,
            );
            return;
        }
        gl(|gl| gl.DrawArrays(mode, first, count as i32));
    }
}

// Graphics::DrawElements
pub(crate) unsafe extern "C" fn graphics_draw_elements(
    this: Ptr,
    mode: u32,
    count: u32,
    type_value: u32,
    indices: Ptr,
) {
    unsafe {
        if ffi::skip_draw_for_debug() {
            return;
        }
        ffi::shaders_flush_shadow_block(ffi::shaders_instance());
        ffi::graphics_set_vertex_attrib_arrays(this);
        if ffi::use_vulkan() {
            ffi::graphics_vk_draw_call(
                this,
                mode,
                0i32 as u32,
                count,
                true,
                type_value,
                indices,
                1i32 as u32,
            );
            return;
        }
        gl(|gl| gl.DrawElements(mode, count as i32, type_value, indices.cast()));
    }
}

// Graphics::DrawElementsInstanced
pub(crate) unsafe extern "C" fn graphics_draw_elements_instanced(
    this: Ptr,
    mode: u32,
    count: u32,
    type_value: u32,
    indices: Ptr,
    primcount: u32,
) {
    unsafe {
        if ffi::skip_draw_for_debug() {
            return;
        }
        ffi::shaders_flush_shadow_block(ffi::shaders_instance());
        ffi::graphics_set_vertex_attrib_arrays(this);
        if ffi::use_vulkan() {
            ffi::graphics_vk_draw_call(
                this,
                mode,
                0i32 as u32,
                count,
                true,
                type_value,
                indices,
                primcount,
            );
            return;
        }
        gl(|gl| {
            gl.DrawElementsInstanced(
                mode,
                count as i32,
                type_value,
                indices.cast(),
                primcount as i32,
            )
        });
    }
}

// VertexLayout::Add
pub(crate) unsafe extern "C" fn vertex_layout_add(
    this: Ptr,
    name: Ptr,
    binding: u32,
    size: i32,
    type_value: u32,
    normalized: u8,
    offset: u32,
) {
    unsafe {
        let a_storage = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_attrib)));
        let a = a_storage.create(|dst| {
            ffi::init_attrib(dst);
        });
        ffi::basic_string_assign_2(a.add(ATTRIB_NAME), name);
        *a.add(ATTRIB_BINDING).cast::<u32>() = binding;
        *a.add(ATTRIB_SIZE).cast::<i32>() = size;
        *a.add(ATTRIB_TYPE).cast::<u32>() = type_value;
        *a.add(ATTRIB_NORMALIZED).cast::<u8>() = normalized;
        *a.add(ATTRIB_OFFSET).cast::<u32>() = offset;
        ffi::vector_push_back_2(this.add(VERTEX_LAYOUT_ATTRIBS), a);
        if view::elements::<4>(this.add(VERTEX_LAYOUT_DIVISORS)).len() <= (binding as u64) {
            {
                let tmp = std::pin::pin!(Storage::<4>::new(None));
                ffi::vector_resize(
                    this.add(VERTEX_LAYOUT_DIVISORS),
                    binding.wrapping_add(1i32 as u32) as u64,
                    tmp.put(0i32 as u32),
                );
            }
        }
    }
}

// VertexLayout::SetDivisor
pub(crate) unsafe extern "C" fn vertex_layout_set_divisor(this: Ptr, binding: u32, divisor: u32) {
    unsafe {
        if view::elements::<4>(this.add(VERTEX_LAYOUT_DIVISORS)).len() <= (binding as u64) {
            {
                let tmp = std::pin::pin!(Storage::<4>::new(None));
                ffi::vector_resize(
                    this.add(VERTEX_LAYOUT_DIVISORS),
                    binding.wrapping_add(1i32 as u32) as u64,
                    tmp.put(0i32 as u32),
                );
            }
        }
        *(view::elements::<4>(this.add(VERTEX_LAYOUT_DIVISORS)).get(binding as u64))
            .cast::<u32>() = divisor;
    }
}

// Graphics::BeginVertexLayout
pub(crate) unsafe extern "C" fn graphics_begin_vertex_layout(
    this: Ptr,
    layout: Ptr,
    mut program: i32,
    enabled: u32,
    buffers: Ptr,
    offsets: Ptr,
    strides: Ptr,
    element_buffer: u32,
) {
    unsafe {
        // The VAO for this program's input locations (one per distinct set)
        let mut index: i32 = 1i32.wrapping_neg();
        {
            let range1: Ptr = layout.add(VERTEX_LAYOUT_PROGRAM_VAO);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            'cycle_1: while view::cursor(begin1) != view::cursor(end1) {
                {
                    let pv: Ptr = view::cursor(begin1);
                    {
                        if *pv.add(PAIR_FIRST_2).cast::<i32>() == program {
                            index = *pv.add(PAIR_SECOND_3).cast::<i32>();
                            break 'cycle_1;
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        if index == 1i32.wrapping_neg() {
            let shaders: Ptr = ffi::shaders_instance();
            let locations_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
            let locations = locations_storage.create(|dst| {
                ffi::init_vector_2(
                    dst,
                    view::elements::<56>(layout.add(VERTEX_LAYOUT_ATTRIBS)).len(),
                );
            });
            {
                let mut i: u64 = 0i32 as u64;
                while i < view::elements::<56>(layout.add(VERTEX_LAYOUT_ATTRIBS)).len() {
                    {
                        *(view::elements::<4>(locations).get(i)).cast::<i32>() =
                            ffi::shaders_return_shader_attrib(
                                shaders,
                                (view::elements::<56>(layout.add(VERTEX_LAYOUT_ATTRIBS)).get(i))
                                    .add(ATTRIB_NAME),
                                program,
                            );
                    }
                    i = i.wrapping_add(1u64);
                }
            }
            {
                let mut v: u64 = 0i32 as u64;
                'cycle_3: while v < view::elements::<40>(layout.add(VERTEX_LAYOUT_VAOS)).len() {
                    {
                        let vao = view::elements::<40>(layout.add(VERTEX_LAYOUT_VAOS)).get(v);
                        let attributes =
                            view::elements::<4>(vao.add(VAO_LOCATIONS)).read_slice::<i32>();
                        if attributes == view::elements::<4>(locations).read_slice::<i32>() {
                            index = v as i32;
                            break 'cycle_3;
                        }
                    }
                    v = v.wrapping_add(1u64);
                }
            }
            if index == 1i32.wrapping_neg() {
                let v_2_storage = std::pin::pin!(Storage::<40>::new(Some(ffi::drop_vao)));
                let v_2 = v_2_storage.create(|dst| {
                    ffi::init_vao(dst);
                });
                if ffi::use_vulkan() {
                    *v_2.add(VAO_VAO).cast::<u32>() = crate::graphics::state::next_render_id();
                } else {
                    gl(|gl| gl.CreateVertexArrays(1i32, (v_2.add(VAO_VAO)).cast()));
                    {
                        let mut i_2: u64 = 0i32 as u64;
                        while i_2 < view::elements::<56>(layout.add(VERTEX_LAYOUT_ATTRIBS)).len() {
                            'body_4: {
                                if *(view::elements::<4>(locations).get(i_2)).cast::<i32>()
                                    == 1i32.wrapping_neg()
                                {
                                    break 'body_4;
                                }
                                let a: Ptr =
                                    view::elements::<56>(layout.add(VERTEX_LAYOUT_ATTRIBS))
                                        .get(i_2);
                                gl(|gl| {
                                    gl.VertexArrayAttribFormat(
                                        *v_2.add(VAO_VAO).cast::<u32>(),
                                        *(view::elements::<4>(locations).get(i_2)).cast::<i32>()
                                            as u32,
                                        *a.add(ATTRIB_SIZE).cast::<i32>(),
                                        *a.add(ATTRIB_TYPE).cast::<u32>(),
                                        *a.add(ATTRIB_NORMALIZED).cast::<u8>(),
                                        *a.add(ATTRIB_OFFSET).cast::<u32>(),
                                    )
                                });
                                gl(|gl| {
                                    gl.VertexArrayAttribBinding(
                                        *v_2.add(VAO_VAO).cast::<u32>(),
                                        *(view::elements::<4>(locations).get(i_2)).cast::<i32>()
                                            as u32,
                                        *a.add(ATTRIB_BINDING).cast::<u32>(),
                                    )
                                });
                            }
                            i_2 = i_2.wrapping_add(1u64);
                        }
                    }
                    {
                        let mut b: u64 = 0i32 as u64;
                        while b < view::elements::<4>(layout.add(VERTEX_LAYOUT_DIVISORS)).len() {
                            {
                                gl(|gl| {
                                    gl.VertexArrayBindingDivisor(
                                        *v_2.add(VAO_VAO).cast::<u32>(),
                                        b as u32,
                                        *(view::elements::<4>(layout.add(VERTEX_LAYOUT_DIVISORS))
                                            .get(b))
                                        .cast::<u32>(),
                                    )
                                });
                            }
                            b = b.wrapping_add(1u64);
                        }
                    }
                }
                ffi::vector_assign_2(v_2.add(VAO_LOCATIONS), locations);
                *v_2.add(VAO_ENABLED).cast::<u32>() = 0i32 as u32;
                ffi::vector_push_back_3(layout.add(VERTEX_LAYOUT_VAOS), v_2);
                index = (view::elements::<40>(layout.add(VERTEX_LAYOUT_VAOS)).len() as i32)
                    .wrapping_sub(1i32);
            }
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                ffi::vector_push_back_4(
                    layout.add(VERTEX_LAYOUT_PROGRAM_VAO),
                    tmp.create(|dst| {
                        ffi::std_make_pair(
                            dst,
                            (&raw mut program).cast::<u8>(),
                            (&raw mut index).cast::<u8>(),
                        );
                    }),
                );
            }
        }
        let v_3: Ptr = view::elements::<40>(layout.add(VERTEX_LAYOUT_VAOS)).get(index as u64);
        *ffi::global_g_layout_label().cast::<Ptr>() =
            if view::elements::<56>(layout.add(VERTEX_LAYOUT_ATTRIBS)).is_empty() {
                c_text(c"")
            } else {
                view::characters(
                    (view::elements::<56>(layout.add(VERTEX_LAYOUT_ATTRIBS)).back())
                        .add(ATTRIB_NAME),
                )
                .first
            };
        if !(*this.add(GRAPHICS_VERTEX_LAYOUT_BOUND).cast::<bool>())
            || (*this.add(GRAPHICS_LAYOUT_VAO_BOUND).cast::<u32>()
                != *v_3.add(VAO_VAO).cast::<u32>())
        {
            if !ffi::use_vulkan() {
                gl(|gl| gl.BindVertexArray(*v_3.add(VAO_VAO).cast::<u32>()));
            }
            *this.add(GRAPHICS_LAYOUT_VAO_BOUND).cast::<u32>() = *v_3.add(VAO_VAO).cast::<u32>();
        }
        *this.add(GRAPHICS_VERTEX_LAYOUT_BOUND).cast::<bool>() = true;
        let mut on: u32 = 0i32 as u32;
        {
            let mut i_3: u64 = 0i32 as u64;
            while i_3 < view::elements::<56>(layout.add(VERTEX_LAYOUT_ATTRIBS)).len() {
                {
                    if ((enabled & 1u32.wrapping_shl(i_3 as u32)) != 0u32)
                        && (*(view::elements::<4>(v_3.add(VAO_LOCATIONS)).get(i_3)).cast::<i32>()
                            != 1i32.wrapping_neg())
                    {
                        on = on | 1u32.wrapping_shl(i_3 as u32);
                        if !ffi::use_vulkan() {
                            gl(|gl| {
                                gl.VertexArrayVertexBuffer(
                                    *v_3.add(VAO_VAO).cast::<u32>(),
                                    *((view::elements::<56>(layout.add(VERTEX_LAYOUT_ATTRIBS))
                                        .get(i_3))
                                    .add(ATTRIB_BINDING))
                                    .cast::<u32>(),
                                    *(array_element::<4>(buffers, i_3 as isize)).cast::<u32>(),
                                    (*(array_element::<8>(offsets, i_3 as isize)).cast::<i64>())
                                        as isize,
                                    *(array_element::<4>(strides, i_3 as isize)).cast::<i32>(),
                                )
                            });
                        }
                    }
                }
                i_3 = i_3.wrapping_add(1u64);
            }
        }
        if ffi::use_vulkan() {
            use super::vulkan::vk_draw::{Attribute, VertexInput};
            let mut input = VertexInput::default();
            let locations = view::elements::<4>(v_3.add(VAO_LOCATIONS));
            for (i, a) in view::elements::<56>(layout.add(VERTEX_LAYOUT_ATTRIBS))
                .iter()
                .take(32)
                .enumerate()
            {
                if on & (1 << i) == 0 || (i as u64) >= locations.len() {
                    continue;
                }
                let attribute = Attribute {
                    location: locations.get(i as u64).cast::<u32>().read(),
                    binding: a.add(ATTRIB_BINDING).cast::<u32>().read(),
                    size: a.add(ATTRIB_SIZE).cast::<i32>().read(),
                    kind: a.add(ATTRIB_TYPE).cast::<u32>().read(),
                    normalized: a.add(ATTRIB_NORMALIZED).read() != 0,
                    offset: a.add(ATTRIB_OFFSET).cast::<u32>().read(),
                };
                input.push(
                    attribute,
                    buffers.cast::<u32>().add(i).read(),
                    offsets.cast::<u64>().add(i).read(),
                    strides.cast::<i32>().add(i).read() as u64,
                );
            }
            let divisors = view::elements::<4>(layout.add(VERTEX_LAYOUT_DIVISORS));
            input.bind(
                element_buffer,
                divisors.iter().map(|p| p.cast::<u32>().read()),
            );
            ffi::vk_draw_set_vertex_input(input);
            *v_3.add(VAO_ENABLED).cast::<u32>() = on;
            return;
        }
        let mut changed: u32 = on ^ *v_3.add(VAO_ENABLED).cast::<u32>();
        {
            let mut i_5: u64 = 0i32 as u64;
            while changed != (0i32 as u32) {
                {
                    if (changed & 1u32) != 0u32 {
                        if (on & 1u32.wrapping_shl(i_5 as u32)) != 0u32 {
                            gl(|gl| {
                                gl.EnableVertexArrayAttrib(
                                    *v_3.add(VAO_VAO).cast::<u32>(),
                                    *(view::elements::<4>(v_3.add(VAO_LOCATIONS)).get(i_5))
                                        .cast::<i32>() as u32,
                                )
                            });
                        } else {
                            gl(|gl| {
                                gl.DisableVertexArrayAttrib(
                                    *v_3.add(VAO_VAO).cast::<u32>(),
                                    *(view::elements::<4>(v_3.add(VAO_LOCATIONS)).get(i_5))
                                        .cast::<i32>() as u32,
                                )
                            });
                        }
                    }
                }
                {
                    {
                        i_5 = i_5.wrapping_add(1u64);
                        i_5
                    };
                    {
                        changed = changed.wrapping_shr(1i32 as u32);
                        changed
                    }
                };
            }
        }
        *v_3.add(VAO_ENABLED).cast::<u32>() = on;
        gl(|gl| gl.VertexArrayElementBuffer(*v_3.add(VAO_VAO).cast::<u32>(), element_buffer));
    }
}

// Graphics::BeginVertexLayout
pub(crate) unsafe extern "C" fn graphics_begin_vertex_layout_2(
    this: Ptr,
    layout: Ptr,
    program: i32,
    vbos: Ptr,
    element_buffer: u32,
) {
    unsafe {
        let buffers_storage = std::pin::pin!(Storage::<128>::new(None));
        let buffers = buffers_storage.create(|dst| {
            {
                zero_bytes(dst, 128);
                *dst.add(0).cast::<u32>() = 0i32 as u32;
            };
        });
        let offsets_storage = std::pin::pin!(Storage::<256>::new(None));
        let offsets = offsets_storage.create(|dst| {
            {
                zero_bytes(dst, 256);
                *dst.add(0).cast::<i64>() = 0i32 as i64;
            };
        });
        let strides_storage = std::pin::pin!(Storage::<128>::new(None));
        let strides = strides_storage.create(|dst| {
            {
                zero_bytes(dst, 128);
                *dst.add(0).cast::<i32>() = 0i32;
            };
        });
        let mut enabled: u32 = 0i32 as u32;
        if !(ffi::vertex_layout_count(layout) <= 32i32) {
            {
                crate::logging::Line::new(FATAL, b"__", b"graphics.cpp", 2797)
                    .bytes(b"Failed assert \x22layout.Count() <= 32\x22")
                    .newline();
            }
        }
        {
            let mut i: i32 = 0i32;
            while i < ffi::vertex_layout_count(layout) {
                {
                    *(array_element::<4>(strides, i as isize)).cast::<i32>() =
                        (*((view::elements::<56>(layout.add(VERTEX_LAYOUT_ATTRIBS)).get(i as u64))
                            .add(ATTRIB_SIZE))
                        .cast::<i32>() as u64)
                            .wrapping_mul(4u64) as i32;
                    if !(*(array_element::<8>(vbos, i as isize)).cast::<Ptr>()).is_null()
                        && ffi::vbo_container_valid(
                            *(array_element::<8>(vbos, i as isize)).cast::<Ptr>(),
                        )
                    {
                        *(array_element::<4>(buffers, i as isize)).cast::<u32>() =
                            ffi::vbo_container_id(
                                *(array_element::<8>(vbos, i as isize)).cast::<Ptr>(),
                            );
                        enabled = enabled | 1u32.wrapping_shl(i as u32);
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        ffi::graphics_begin_vertex_layout(
            this,
            layout,
            program,
            enabled,
            buffers,
            offsets,
            strides,
            element_buffer,
        );
    }
}

// Graphics::EndVertexLayout
pub(crate) unsafe extern "C" fn graphics_end_vertex_layout(this: Ptr) {
    unsafe {
        if *this.add(GRAPHICS_VERTEX_LAYOUT_BOUND).cast::<bool>() {
            if ffi::use_vulkan() {
                ffi::vk_draw_clear_vertex_input();
            } else {
                gl(|gl| gl.BindVertexArray(*this.add(GRAPHICS_VAO).cast::<u32>()));
            }
            *this.add(GRAPHICS_VERTEX_LAYOUT_BOUND).cast::<bool>() = false;
            *this.add(GRAPHICS_LAYOUT_VAO_BOUND).cast::<u32>() = 0i32 as u32;
        }
    }
}

// Graphics::ResetVertexAttribArrays
pub(crate) unsafe extern "C" fn graphics_reset_vertex_attrib_arrays(this: Ptr) {
    unsafe {
        *this.add(GRAPHICS_WANTED_VERTEX_ATTRIB_ARRAYS).cast::<u32>() = 0i32 as u32;
    }
}

// BitScanForward
pub(crate) unsafe extern "C" fn bit_scan_forward(index: Ptr, mask: u64) -> u8 {
    unsafe {
        let temp_2: i32 = crate::math::scalar::first_set(mask as i32);
        if temp_2 == 0i32 {
            *index.cast::<u64>() = 0i32 as u64;
            0i32 as u8
        } else {
            *index.cast::<u64>() = temp_2.wrapping_sub(1i32) as u64;
            1i32 as u8
        }
    }
}

// Graphics::SetVertexAttribArrays
pub(crate) unsafe extern "C" fn graphics_set_vertex_attrib_arrays(this: Ptr) {
    unsafe {
        if *this.add(GRAPHICS_VERTEX_LAYOUT_BOUND).cast::<bool>() {
            return;
        }
        if ffi::use_vulkan() {
            *this.add(GRAPHICS_ACTIVE_VERTEX_ATTRIB_ARRAYS).cast::<u32>() =
                *this.add(GRAPHICS_WANTED_VERTEX_ATTRIB_ARRAYS).cast::<u32>();
            return;
        }
        let mut changed_vertex_attrib_arrays: u32 =
            *this.add(GRAPHICS_ACTIVE_VERTEX_ATTRIB_ARRAYS).cast::<u32>()
                ^ *this.add(GRAPHICS_WANTED_VERTEX_ATTRIB_ARRAYS).cast::<u32>();
        while changed_vertex_attrib_arrays != (0i32 as u32) {
            let mut bit: u64 = 0i32 as u64;
            let non_zero: u8 = ffi::bit_scan_forward(
                (&raw mut bit).cast::<u8>(),
                changed_vertex_attrib_arrays as u64,
            );
            if !((non_zero as i32) != 0i32) {
                {
                    crate::logging::Line::new(FATAL, b"__", b"graphics.cpp", 2875)
                        .bytes(b"Failed assert \x22nonZero != 0\x22")
                        .newline();
                }
            }
            let mask: u32 = 1u32.wrapping_shl(bit as u32);
            if !(mask != (0i32 as u32)) {
                {
                    crate::logging::Line::new(FATAL, b"__", b"graphics.cpp", 2877)
                        .bytes(b"Failed assert \x22mask != 0\x22")
                        .newline();
                }
            }
            if (*this.add(GRAPHICS_WANTED_VERTEX_ATTRIB_ARRAYS).cast::<u32>() & mask)
                != (0i32 as u32)
            {
                gl(|gl| gl.EnableVertexAttribArray(bit as u32));
            } else {
                gl(|gl| gl.DisableVertexAttribArray(bit as u32));
            }
            changed_vertex_attrib_arrays = changed_vertex_attrib_arrays ^ mask;
        }
        *this.add(GRAPHICS_ACTIVE_VERTEX_ATTRIB_ARRAYS).cast::<u32>() =
            *this.add(GRAPHICS_WANTED_VERTEX_ATTRIB_ARRAYS).cast::<u32>();
    }
}

// Graphics::ClearGLState
pub(crate) unsafe extern "C" fn graphics_clear_gl_state(this: Ptr) {
    unsafe {
        // reset everything in case someone else has changed these
        *this.add(GRAPHICS_ACTIVE_VERTEX_ATTRIB_ARRAYS).cast::<u32>() = 0i32 as u32;
        *this.add(GRAPHICS_WANTED_VERTEX_ATTRIB_ARRAYS).cast::<u32>() = 0i32 as u32;
        if ffi::use_vulkan() {
            return;
        }
        {
            let mut i: i32 = 0i32;
            while i < *this.add(GRAPHICS_MAX_VERTEX_ATTRIB_ARRAYS).cast::<i32>() {
                {
                    gl(|gl| gl.DisableVertexAttribArray(i as u32));
                }
                i = i.wrapping_add(1i32);
            }
        }
    }
}

// Graphics::SetUpShadowTextures
pub(crate) unsafe extern "C" fn graphics_set_up_shadow_textures(this: Ptr) {
    unsafe {
        let _p2912 = crate::graphics::frame_timers::gpu_zone(c"Set up shadow textures");
        let textures: Ptr = ffi::textures_instance();
        ffi::graphics_push_render_target(this);
        if *this.add(GRAPHICS_FIRST_LOAD).cast::<bool>() {
            {
                let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::texture_ref_assign(
                    this.add(GRAPHICS_STATIC_SHADOW_DEPTH_REF),
                    tmp.create(|dst| {
                        ffi::textures_make_texture(
                            dst,
                            textures,
                            *this.add(GRAPHICS_CASCADE_SHADOW_RES).cast::<u32>() as i32,
                            *this.add(GRAPHICS_CASCADE_SHADOW_RES).cast::<u32>() as i32,
                            33190i32,
                            6402i32,
                        );
                    }),
                );
            }
            ffi::textures_set_texture_name(
                textures,
                this.add(GRAPHICS_STATIC_SHADOW_DEPTH_REF),
                c_text(c"Static Shadow Depth"),
            );
            ffi::textures_set_filters(textures, 9987i32 as u32, 9729i32 as u32);
            {
                let tmp_2 = std::pin::pin!(Storage::<112>::new(Some(ffi::drop_render_target)));
                ffi::render_target_assign(
                    this.add(GRAPHICS_STATIC_SHADOW_TARGET),
                    ffi::render_target_depth_2(
                        tmp_2.create(|dst| {
                            ffi::init_render_target(dst);
                        }),
                        this.add(GRAPHICS_STATIC_SHADOW_DEPTH_REF),
                    ),
                );
            }
            ffi::graphics_bind_render_target(this, this.add(GRAPHICS_STATIC_SHADOW_TARGET));
            ffi::textures_set_sampling_parameter(
                textures,
                this.add(GRAPHICS_STATIC_SHADOW_DEPTH_REF),
                34892i32 as u32,
                34894i32,
            );
            ffi::textures_set_sampling_parameter(
                textures,
                this.add(GRAPHICS_STATIC_SHADOW_DEPTH_REF),
                34893i32 as u32,
                518i32,
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<112>::new(Some(ffi::drop_render_target)));
            ffi::render_target_assign_2(
                this.add(GRAPHICS_CASCADE_SHADOW_TARGET),
                tmp_3.create(|dst| {
                    ffi::init_render_target(dst);
                }),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<112>::new(Some(ffi::drop_render_target)));
            ffi::render_target_assign_2(
                this.add(GRAPHICS_CASCADE_SHADOW_COLOR_TARGET),
                tmp_4.create(|dst| {
                    ffi::init_render_target(dst);
                }),
            );
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::texture_ref_assign(
                this.add(GRAPHICS_CASCADE_SHADOW_DEPTH_REF),
                tmp_5.create(|dst| {
                    ffi::init_texture_ref(dst);
                }),
            );
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::texture_ref_assign(
                this.add(GRAPHICS_CASCADE_SHADOW_COLOR_REF),
                tmp_6.create(|dst| {
                    ffi::init_texture_ref(dst);
                }),
            );
        }
        if !(*ffi::global_g_simple_shadows().cast::<bool>())
            && *ffi::global_g_level_shadows().cast::<bool>()
        {
            {
                let tmp_7 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::texture_ref_assign(
                    this.add(GRAPHICS_CASCADE_SHADOW_DEPTH_REF),
                    tmp_7.create(|dst| {
                        ffi::textures_make_texture(
                            dst,
                            textures,
                            *this.add(GRAPHICS_CASCADE_SHADOW_RES).cast::<u32>() as i32,
                            *this.add(GRAPHICS_CASCADE_SHADOW_RES).cast::<u32>() as i32,
                            33190i32,
                            6402i32,
                        );
                    }),
                );
            }
            ffi::textures_set_texture_name(
                textures,
                this.add(GRAPHICS_CASCADE_SHADOW_DEPTH_REF),
                c_text(c"Cascade Shadow Depth"),
            );
            ffi::textures_set_filters(textures, 9728i32 as u32, 9728i32 as u32);
            {
                let tmp_8 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::texture_ref_assign(
                    this.add(GRAPHICS_CASCADE_SHADOW_COLOR_REF),
                    tmp_8.create(|dst| {
                        ffi::textures_make_texture(
                            dst, textures, 2048i32, 2048i32, 6408i32, 6408i32,
                        );
                    }),
                );
            }
            ffi::textures_set_texture_name(
                textures,
                this.add(GRAPHICS_CASCADE_SHADOW_COLOR_REF),
                c_text(c"Cascade Shadow Color"),
            );
            ffi::textures_set_filters(textures, 9987i32 as u32, 9729i32 as u32);
            {
                let tmp_9 = std::pin::pin!(Storage::<112>::new(Some(ffi::drop_render_target)));
                ffi::render_target_assign(
                    this.add(GRAPHICS_CASCADE_SHADOW_TARGET),
                    ffi::render_target_depth_2(
                        tmp_9.create(|dst| {
                            ffi::init_render_target(dst);
                        }),
                        this.add(GRAPHICS_CASCADE_SHADOW_DEPTH_REF),
                    ),
                );
            }
            {
                let tmp_10 = std::pin::pin!(Storage::<112>::new(Some(ffi::drop_render_target)));
                ffi::render_target_assign(
                    this.add(GRAPHICS_CASCADE_SHADOW_COLOR_TARGET),
                    ffi::render_target_depth_2(
                        ffi::render_target_color_2(
                            tmp_10.create(|dst| {
                                ffi::init_render_target(dst);
                            }),
                            this.add(GRAPHICS_CASCADE_SHADOW_COLOR_REF),
                        ),
                        this.add(GRAPHICS_CASCADE_SHADOW_DEPTH_REF),
                    ),
                );
            }
            ffi::graphics_bind_render_target(this, this.add(GRAPHICS_CASCADE_SHADOW_TARGET));
            ffi::textures_set_sampling_parameter(
                textures,
                this.add(GRAPHICS_CASCADE_SHADOW_DEPTH_REF),
                34892i32 as u32,
                34894i32,
            );
            ffi::textures_set_sampling_parameter(
                textures,
                this.add(GRAPHICS_CASCADE_SHADOW_DEPTH_REF),
                34893i32 as u32,
                518i32,
            );
        }
        ffi::graphics_pop_render_target(this);
        ffi::textures_invalidate_bind_cache(ffi::textures_instance());
    }
}

// Graphics::DebugTracePrint
pub(crate) unsafe extern "C" fn graphics_debug_trace_print(_this: Ptr, _message: Ptr) {
    {}
}

// GraphicsConfig::BloodColorFromString
pub(crate) unsafe extern "C" fn graphics_config_blood_color_from_string(
    blood_color_str: Ptr,
) -> crate::view::Components<3> {
    unsafe {
        let blood_color_storage = std::pin::pin!(Storage::<12>::new(None));
        let blood_color = blood_color_storage.create(|dst| {
            (view::Components::<3>([0.5f32, 0.0f32, 0.0f32])).store(dst);
        });
        {
            let num_chars: i32 = view::characters(blood_color_str).len() as i32;
            *(blood_color.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>() =
                ffi::atof(view::characters(blood_color_str).get(0i32 as u64)) as f32;
            let mut which_num: i32 = 1i32;
            {
                let mut i: i32 = 0i32;
                'cycle_1: while i < num_chars.wrapping_sub(1i32) {
                    {
                        if (*(view::characters(blood_color_str).get(i as u64)).cast::<i8>() as i32)
                            == (32i8 as i32)
                        {
                            *(blood_color.wrapping_offset((which_num as isize).wrapping_mul(4)))
                                .cast::<f32>() = ffi::atof(
                                view::characters(blood_color_str).get(i.wrapping_add(1i32) as u64),
                            ) as f32;
                            which_num = which_num.wrapping_add(1i32);
                            if which_num > 2i32 {
                                break 'cycle_1;
                            }
                        }
                    }
                    i = i.wrapping_add(1i32);
                }
            }
        }
        crate::view::Components::<3>::load(blood_color)
    }
}

/// # Safety
/// The owner is still live. Drop its asset references while textures and
/// the asset manager can both service the final release.
pub(crate) unsafe fn release_textures(owner: Ptr) {
    for field in [GRAPHICS_NOISE_REF, GRAPHICS_PURE_NOISE_REF] {
        unsafe { crate::asset::assetref::clear(owner.add(field)) }
    }
}

// VertexLayout comprises four default-allocator vectors. An empty vector
// uses null begin/end/capacity pointers on the supported libstdc++ ABI.
#[inline]
pub(crate) unsafe extern "C" fn empty_layout(dst: Ptr) {
    unsafe { crate::zero_bytes(dst, 96) }
}
#[inline]
pub(crate) unsafe extern "C" fn vertex_count(layout: Ptr) -> i32 {
    unsafe { view::elements::<56>(layout.add(VERTEX_LAYOUT_ATTRIBS)).len() as i32 }
}

pub(crate) mod layout;
pub(crate) mod lifetime;
#[path = "graphics/memory.rs"]
mod memory;
#[path = "graphics/targets.rs"]
pub(crate) mod targets;
