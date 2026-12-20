//! Graphics/hudimage from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: hudimage.cpp
//      Developer: Wolfire Games LLC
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

#[rustfmt::skip]
#[path = "bindings/hudimage.rs"]
mod ffi;
use crate::scripting::angelscript::callable::HostCall;
use crate::{NULL, OnceValue, Ptr, Storage, c_text, view, zero_bytes};

const HUD_IMAGE_POS: usize = 24;
const HUD_IMAGES_HUD_IMAGES: usize = 0;
const CONTEXT_X: usize = 8;
const CONTEXT_Y: usize = 12;
const CONTEXT_WIDTH: usize = 16;
const CONTEXT_HEIGHT: usize = 20;
const HUD_IMAGE_COLOR: usize = 64;
const HUD_IMAGE_TEXTURE_REF: usize = 0;
const HUD_IMAGE_TEXT: usize = 80;
const HUD_IMAGE_TEX_SCALE: usize = 48;
const SAMPLER_STATE_WRAP_S: usize = 8;
const SAMPLER_STATE_WRAP_T: usize = 12;
const HUD_IMAGE_TEX_OFFSET: usize = 56;
const HUD_IMAGE_SCALE: usize = 36;
const HUD_IMAGE_TEXTURE_ASSET: usize = 8;
const K_VBO_FLOAT: u32 = 2u32;
const K_VBO_DYNAMIC: u32 = 8u32;
const K_VBO_FRAME: u32 = 64u32;
const K_VBO_ELEMENT: u32 = 1u32;
const K_VBO_STATIC: u32 = 4u32;
const AS_OBJ_REF: u32 = 1u32;
const AS_OBJ_NOCOUNT: u32 = 262144u32;
const AS_OBJ_NOHANDLE: u32 = 16u32;
const PX_NOMIPMAP: u32 = 2u32;
const PX_NOREDUCE: u32 = 16u32;
const ERROR: u32 = 16u32;

// HUDImageZCompare::operator()
pub(crate) unsafe extern "C" fn hud_image_z_compare_invoke(_this: Ptr, a: Ptr, b: Ptr) -> bool {
    unsafe {
        *(a.add(HUD_IMAGE_POS)
            .wrapping_offset((2i32 as isize).wrapping_mul(4)))
        .cast::<f32>()
            < *(b
                .add(HUD_IMAGE_POS)
                .wrapping_offset((2i32 as isize).wrapping_mul(4)))
            .cast::<f32>()
    }
}

// HUDImages::Draw
pub(crate) unsafe extern "C" fn hud_images_draw(this: Ptr) {
    unsafe {
        let _p63 = crate::graphics::frame_timers::gpu_zone(c"HUDImages::Draw()");
        if view::elements::<88>(this.add(HUD_IMAGES_HUD_IMAGES)).is_empty() {
            return;
        }
        let graphics: Ptr = ffi::graphics_instance();
        let shaders: Ptr = ffi::shaders_instance();
        let textures: Ptr = ffi::textures_instance();
        let menu: Ptr = ffi::player_menu_ui_current();
        let previous_scissor: bool = ffi::graphics_scissor_test_enabled(graphics);
        if !menu.is_null() {
            ffi::graphics_set_scissor_rect(
                graphics,
                *menu.add(CONTEXT_X).cast::<i32>(),
                *menu.add(CONTEXT_Y).cast::<i32>(),
                *menu.add(CONTEXT_WIDTH).cast::<i32>(),
                *menu.add(CONTEXT_HEIGHT).cast::<i32>(),
            );
            ffi::graphics_set_scissor_test(graphics, true);
        }
        {
            let _p80 = crate::graphics::frame_timers::zone(c"HUDImages sort");
            // Sort HUD images so we can draw them in order of depth
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<1>::new(None));
                ffi::std_sort(
                    tmp.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<88>(this.add(HUD_IMAGES_HUD_IMAGES)).first,
                        );
                    }),
                    tmp_2.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<88>(this.add(HUD_IMAGES_HUD_IMAGES)).last,
                        );
                    }),
                    tmp_3.create(|dst| {
                        zero_bytes(dst, 1);
                    }),
                );
            }
        }
        let shader_id: i32 = {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_program(
                shaders,
                tmp_4.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"simple_2d #TEXTURE #FLIPPED"));
                }),
            )
        };
        ffi::shaders_set_program(shaders, shader_id);
        let mvp_mat_id: i32 = {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_shader_variable(
                shaders,
                tmp_5.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"mvp_mat"));
                }),
                shader_id,
            )
        };
        let color_id: i32 = {
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_shader_variable(
                shaders,
                tmp_6.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"color"));
                }),
                shader_id,
            )
        };
        crate::graphics::graphics::apply_state(graphics, crate::graphics::state::GlState::HUD);
        let proj_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let proj_mat = proj_mat_storage.create(|dst| {
            ffi::init_tmat4x4(dst);
        });
        {
            let tmp_7 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_8 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_9 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_10 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_11 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_12 = std::pin::pin!(Storage::<64>::new(None));
            ffi::tmat4x4_assign(
                proj_mat,
                tmp_12.create(|dst| {
                    ffi::reverse_z(
                        dst,
                        tmp_11.create(|dst| {
                            ffi::glm_ortho(
                                dst,
                                tmp_7.put(0.0f32),
                                tmp_8.put(ffi::player_menu_ui_width() as f32),
                                tmp_9.put(0.0f32),
                                tmp_10.put(ffi::player_menu_ui_height() as f32),
                            );
                        }),
                    );
                }),
            );
        }
        ffi::shaders_set_uniform_mat4(ffi::shaders_instance(), mvp_mat_id, proj_mat);
        // Overgrowth Online (GL 4.6 stage 2.4): tex coord then position, interleaved
        static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
        let layout = ONCE_LAYOUT.get(|dst| {
            ffi::init_vertex_layout(dst);
        });
        if ffi::vertex_layout_count(layout) == 0i32 {
            ffi::vertex_layout_add(
                layout,
                c_text(c"vert_coord"),
                0i32 as u32,
                2i32,
                5126i32 as u32,
                0i32 as u8,
                (2i32 as u64).wrapping_mul(4u64) as u32,
            );
            ffi::vertex_layout_add_2(layout, c_text(c"tex_coord"), 0i32 as u32, 2i32);
        }
        {
            let _p105 = crate::graphics::frame_timers::zone(c"HUDImages draw loop");
            {
                let range1: Ptr = this.add(HUD_IMAGES_HUD_IMAGES);
                let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin1 = begin1_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<88>(range1).first);
                });
                let end1_storage = std::pin::pin!(Storage::<8>::new(None));
                let end1 = end1_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<88>(range1).last);
                });
                while view::cursor(begin1) != view::cursor(end1) {
                    'body_1: {
                        let hi: Ptr = view::cursor(begin1);
                        {
                            let _p107 = crate::graphics::frame_timers::gpu_zone(
                                c"HUDImages draw iteration",
                            );
                            if *(hi
                                .add(HUD_IMAGE_COLOR)
                                .wrapping_offset((3i32 as isize).wrapping_mul(4)))
                            .cast::<f32>()
                                <= 0.0f32
                            {
                                break 'body_1;
                            }
                            let mut width: i32 =
                                ffi::textures_get_width(textures, hi.add(HUD_IMAGE_TEXTURE_REF));
                            let mut height: i32 =
                                ffi::textures_get_height(textures, hi.add(HUD_IMAGE_TEXTURE_REF));
                            if !(*hi.add(HUD_IMAGE_TEXT).cast::<bool>()) {
                                // Image need to be scaled up to compensate for texture reduction
                                width = ffi::textures_get_reduced_width(
                                    textures,
                                    hi.add(HUD_IMAGE_TEXTURE_REF),
                                );
                                height = ffi::textures_get_reduced_height(
                                    textures,
                                    hi.add(HUD_IMAGE_TEXTURE_REF),
                                );
                                // Image use non-premultiplied alpha
                                ffi::graphics_set_blend_func(graphics, 770i32, 771i32);
                            } else {
                                ffi::graphics_set_blend_func(graphics, 1i32, 771i32);
                            }
                            if ffi::texture_ref_valid(hi.add(HUD_IMAGE_TEXTURE_REF)) {
                                ffi::textures_bind_texture(textures, hi.add(HUD_IMAGE_TEXTURE_REF));
                                // This draw's wrap, by a sampler (the texture keeps its own)
                                let hud_sampler_storage = std::pin::pin!(Storage::<36>::new(None));
                                let hud_sampler = hud_sampler_storage.create(|dst| {
                                    ffi::textures_get_sampler_state(
                                        dst,
                                        textures,
                                        hi.add(HUD_IMAGE_TEXTURE_REF),
                                    );
                                });
                                *hud_sampler.add(SAMPLER_STATE_WRAP_S).cast::<i32>() = if *(hi
                                    .add(HUD_IMAGE_TEX_SCALE)
                                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                .cast::<f32>()
                                    != 1.0f32
                                {
                                    10497i32
                                } else {
                                    33071i32
                                };
                                *hud_sampler.add(SAMPLER_STATE_WRAP_T).cast::<i32>() = if *(hi
                                    .add(HUD_IMAGE_TEX_SCALE)
                                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                .cast::<f32>()
                                    != 1.0f32
                                {
                                    10497i32
                                } else {
                                    33071i32
                                };
                                ffi::textures_bind_sampler(textures, 0i32, hud_sampler);
                                ffi::shaders_set_uniform_vec4(
                                    ffi::shaders_instance(),
                                    color_id,
                                    hi.add(HUD_IMAGE_COLOR),
                                );
                                let to: Ptr = hi.add(HUD_IMAGE_TEX_OFFSET);
                                let ts: Ptr = hi.add(HUD_IMAGE_TEX_SCALE);
                                let s: Ptr = hi.add(HUD_IMAGE_SCALE);
                                let p: Ptr = hi.add(HUD_IMAGE_POS);
                                let w: f32 = width as f32;
                                let h: f32 = height as f32;
                                let data_storage = std::pin::pin!(Storage::<64>::new(None));
                                let data = data_storage.create(|dst| {
                                    {
                                        zero_bytes(dst, 64);
                                        *dst.add(0).cast::<f32>() = *(to
                                            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>();
                                        *dst.add(4).cast::<f32>() = *(to
                                            .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>();
                                        *dst.add(8).cast::<f32>() = *(p
                                            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>();
                                        *dst.add(12).cast::<f32>() = *(p
                                            .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>();
                                        *dst.add(16).cast::<f32>() = *(ts
                                            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                            + *(to
                                                .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>();
                                        *dst.add(20).cast::<f32>() = *(to
                                            .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>();
                                        *dst.add(24).cast::<f32>() = *(p
                                            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                            + (w * *(s
                                                .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>());
                                        *dst.add(28).cast::<f32>() = *(p
                                            .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>();
                                        *dst.add(32).cast::<f32>() = *(ts
                                            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                            + *(to
                                                .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>();
                                        *dst.add(36).cast::<f32>() = *(ts
                                            .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                            + *(to
                                                .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>();
                                        *dst.add(40).cast::<f32>() = *(p
                                            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                            + (w * *(s
                                                .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>());
                                        *dst.add(44).cast::<f32>() = *(p
                                            .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                            + (h * *(s
                                                .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>());
                                        *dst.add(48).cast::<f32>() = *(to
                                            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>();
                                        *dst.add(52).cast::<f32>() = *(ts
                                            .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                            + *(to
                                                .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>();
                                        *dst.add(56).cast::<f32>() = *(p
                                            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>();
                                        *dst.add(60).cast::<f32>() = *(p
                                            .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>()
                                            + (h * *(s
                                                .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>());
                                    };
                                });
                                if *hi.add(HUD_IMAGE_TEXT).cast::<bool>() {
                                    *data.wrapping_add(4).cast::<f32>() =
                                        1.0f32 - *data.wrapping_add(4).cast::<f32>();
                                    *data.wrapping_add(20).cast::<f32>() =
                                        1.0f32 - *data.wrapping_add(20).cast::<f32>();
                                    *data.wrapping_add(36).cast::<f32>() =
                                        1.0f32 - *data.wrapping_add(36).cast::<f32>();
                                    *data.wrapping_add(52).cast::<f32>() =
                                        1.0f32 - *data.wrapping_add(52).cast::<f32>();
                                }
                                static ONCE_INDICES: OnceValue<24> = OnceValue::new(None);
                                let indices = ONCE_INDICES.get(|dst| {
                                    {
                                        zero_bytes(dst, 24);
                                        *dst.add(0).cast::<u32>() = 0i32 as u32;
                                        *dst.add(4).cast::<u32>() = 1i32 as u32;
                                        *dst.add(8).cast::<u32>() = 2i32 as u32;
                                        *dst.add(12).cast::<u32>() = 0i32 as u32;
                                        *dst.add(16).cast::<u32>() = 2i32 as u32;
                                        *dst.add(20).cast::<u32>() = 3i32 as u32;
                                    };
                                });
                                static ONCE_DATA_VBO: OnceValue<64> =
                                    OnceValue::new(Some(ffi::drop_vbo_ring_container));
                                let data_vbo = ONCE_DATA_VBO.get(|dst| {
                                    ffi::init_vbo_ring_container(
                                        dst,
                                        64u64 as u32,
                                        (((K_VBO_FLOAT as i32) | (K_VBO_DYNAMIC as i32))
                                            | (K_VBO_FRAME as i32))
                                            as i8,
                                    );
                                });
                                static ONCE_INDEX_VBO: OnceValue<20> =
                                    OnceValue::new(Some(ffi::drop_vbo_container));
                                let index_vbo = ONCE_INDEX_VBO.get(|dst| {
                                    ffi::init_vbo_container(dst);
                                });
                                if !ffi::vbo_container_valid(index_vbo) {
                                    ffi::vbo_container_fill(
                                        index_vbo,
                                        ((K_VBO_ELEMENT as i32) | (K_VBO_STATIC as i32)) as i8,
                                        24u64 as u32,
                                        indices,
                                    );
                                }
                                ffi::vbo_ring_container_fill(data_vbo, 64u64 as u32, data);
                                {
                                    let buffers_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let buffers = buffers_storage.create(|dst| {
                                        {
                                            zero_bytes(dst, 8);
                                            *dst.add(0).cast::<u32>() =
                                                ffi::vbo_ring_container_id(data_vbo);
                                            *dst.add(4).cast::<u32>() =
                                                ffi::vbo_ring_container_id(data_vbo);
                                        };
                                    });
                                    let offsets_storage = std::pin::pin!(Storage::<16>::new(None));
                                    let offsets = offsets_storage.create(|dst| {
                                        {
                                            zero_bytes(dst, 16);
                                            *dst.add(0).cast::<i64>() =
                                                ffi::vbo_ring_container_offset(data_vbo) as i64;
                                            *dst.add(8).cast::<i64>() =
                                                ffi::vbo_ring_container_offset(data_vbo) as i64;
                                        };
                                    });
                                    let strides_storage = std::pin::pin!(Storage::<8>::new(None));
                                    let strides = strides_storage.create(|dst| {
                                        {
                                            zero_bytes(dst, 8);
                                            *dst.add(0).cast::<i32>() =
                                                (4i32 as u64).wrapping_mul(4u64) as i32;
                                            *dst.add(4).cast::<i32>() =
                                                (4i32 as u64).wrapping_mul(4u64) as i32;
                                        };
                                    });
                                    ffi::graphics_begin_vertex_layout(
                                        graphics,
                                        layout,
                                        shader_id,
                                        if ffi::vbo_ring_container_valid(data_vbo) {
                                            3u32
                                        } else {
                                            0u32
                                        },
                                        buffers,
                                        offsets,
                                        strides,
                                        ffi::vbo_container_id(index_vbo),
                                    );
                                }
                                ffi::graphics_draw_elements(
                                    graphics,
                                    4i32 as u32,
                                    6i32 as u32,
                                    5125i32 as u32,
                                    NULL,
                                );
                            }
                        }
                    }
                    view::advance_cursor(begin1, 88);
                }
            }
        }
        ffi::graphics_end_vertex_layout(graphics);
        ffi::graphics_reset_vertex_attrib_arrays(graphics);
        ffi::vector_clear(this.add(HUD_IMAGES_HUD_IMAGES));
        if !menu.is_null() {
            ffi::graphics_set_scissor_test(graphics, previous_scissor);
        }
    }
}

// HUDImages::AddImage
pub(crate) unsafe extern "C" fn hud_images_add_image(this: Ptr) -> Ptr {
    unsafe {
        ffi::vector_resize(
            this.add(HUD_IMAGES_HUD_IMAGES),
            (view::elements::<88>(this.add(HUD_IMAGES_HUD_IMAGES)).len()).wrapping_add(1i32 as u64),
        );
        let hud_image: Ptr = view::elements::<88>(this.add(HUD_IMAGES_HUD_IMAGES)).back();
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                (view::Components::<3>::splat(0.0f32)).store(dst);
            }))
            .store(hud_image.add(HUD_IMAGE_POS));
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            view::Components::<2>::load(tmp_2.create(|dst| {
                (view::Components::<2>::splat(0.0f32)).store(dst);
            }))
            .store(hud_image.add(HUD_IMAGE_TEX_OFFSET));
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            view::Components::<2>::load(tmp_3.create(|dst| {
                (view::Components::<2>::splat(1.0f32)).store(dst);
            }))
            .store(hud_image.add(HUD_IMAGE_TEX_SCALE));
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_4.create(|dst| {
                (view::Components::<3>::splat(1.0f32)).store(dst);
            }))
            .store(hud_image.add(HUD_IMAGE_SCALE));
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
            view::Components::<4>::load(tmp_5.create(|dst| {
                (view::Components::<4>::splat(1.0f32)).store(dst);
            }))
            .store(hud_image.add(HUD_IMAGE_COLOR));
        }
        hud_image
    }
}

// HUDImages::AttachToContext
pub(crate) unsafe extern "C" fn hud_images_attach_to_context(this: Ptr, as_context: Ptr) {
    unsafe {
        ffi::as_context_register_object_type(
            as_context,
            c_text(c"HUDImage"),
            0i32,
            ((AS_OBJ_REF as i32) | (AS_OBJ_NOCOUNT as i32)) as u32,
        );
        ffi::as_context_register_object_property(
            as_context,
            c_text(c"HUDImage"),
            c_text(c"vec3 position"),
            HUD_IMAGE_POS as i32,
        );
        ffi::as_context_register_object_property(
            as_context,
            c_text(c"HUDImage"),
            c_text(c"vec3 scale"),
            HUD_IMAGE_SCALE as i32,
        );
        ffi::as_context_register_object_property(
            as_context,
            c_text(c"HUDImage"),
            c_text(c"vec2 tex_scale"),
            HUD_IMAGE_TEX_SCALE as i32,
        );
        ffi::as_context_register_object_property(
            as_context,
            c_text(c"HUDImage"),
            c_text(c"vec2 tex_offset"),
            HUD_IMAGE_TEX_OFFSET as i32,
        );
        ffi::as_context_register_object_property(
            as_context,
            c_text(c"HUDImage"),
            c_text(c"vec4 color"),
            HUD_IMAGE_COLOR as i32,
        );
        HostCall::Method(crate::graphics::hudimage::hud_image_get_width as *const ()).method(
            as_context,
            c"HUDImage",
            c"float GetWidth() const",
            None,
        );
        HostCall::Method(crate::graphics::hudimage::hud_image_get_height as *const ()).method(
            as_context,
            c"HUDImage",
            c"float GetHeight() const",
            None,
        );
        HostCall::Method(crate::graphics::hudimage::hud_image_set_image_from_path as *const ())
            .method(
                as_context,
                c"HUDImage",
                c"bool SetImageFromPath(const string &in)",
                None,
            );
        HostCall::Method(crate::graphics::hudimage::hud_image_set_image_from_text as *const ())
            .method(
                as_context,
                c"HUDImage",
                c"void SetImageFromText(const TextCanvasTexture@)",
                None,
            );
        ffi::as_context_docs_close_brace(as_context);
        ffi::as_context_register_object_type(
            as_context,
            c_text(c"HUDImages"),
            0i32,
            ((AS_OBJ_REF as i32) | (AS_OBJ_NOHANDLE as i32)) as u32,
        );
        HostCall::Method(crate::graphics::hudimage::hud_images_add_image as *const ()).method(
            as_context,
            c"HUDImages",
            c"HUDImage@ AddImage()",
            None,
        );
        HostCall::Method(crate::graphics::hudimage::hud_images_draw as *const ()).method(
            as_context,
            c"HUDImages",
            c"void Draw()",
            None,
        );
        ffi::as_context_docs_close_brace(as_context);
        ffi::as_context_register_global_property(as_context, c_text(c"HUDImages hud"), this);
    }
}

// HUDImage::SetImageFromText
pub(crate) unsafe extern "C" fn hud_image_set_image_from_text(this: Ptr, text_canvas_texture: Ptr) {
    unsafe {
        ffi::asset_ref_clear(this.add(HUD_IMAGE_TEXTURE_ASSET));
        {
            let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::texture_ref_assign(
                this.add(HUD_IMAGE_TEXTURE_REF),
                tmp.create(|dst| {
                    ffi::text_canvas_texture_get_texture(dst, text_canvas_texture);
                }),
            );
        }
        *this.add(HUD_IMAGE_TEXT).cast::<bool>() = true;
    }
}

// HUDImage::SetImageFromPath
pub(crate) unsafe extern "C" fn hud_image_set_image_from_path(this: Ptr, path: Ptr) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            ffi::asset_ref_assign(
                this.add(HUD_IMAGE_TEXTURE_ASSET),
                tmp.create(|dst| {
                    ffi::asset_manager_load_sync(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        path,
                        ((PX_NOMIPMAP as i32) | (PX_NOREDUCE as i32)) as u32,
                        0i32 as u32,
                    );
                }),
            );
        }
        if ffi::asset_ref_valid(this.add(HUD_IMAGE_TEXTURE_ASSET)) {
            {
                let tmp_2 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::texture_ref_assign(
                    this.add(HUD_IMAGE_TEXTURE_REF),
                    tmp_2.create(|dst| {
                        ffi::texture_asset_get_texture_ref(
                            dst,
                            ffi::asset_ref_get(this.add(HUD_IMAGE_TEXTURE_ASSET)),
                        );
                    }),
                );
            }
            *this.add(HUD_IMAGE_TEXT).cast::<bool>() = false;
            true
        } else {
            {
                crate::logging::Line::new(ERROR, b"__", b"hudimage.cpp", 238)
                    .bytes(b"Loading ")
                    .text(path)
                    .bytes(b"for HUDImage failed, will disable rendering for this object");
            }
            ffi::texture_ref_clear(this.add(HUD_IMAGE_TEXTURE_REF));
            false
        }
    }
}

// HUDImage::GetWidth
pub(crate) unsafe extern "C" fn hud_image_get_width(this: Ptr) -> f32 {
    unsafe {
        ffi::textures_get_reduced_width(ffi::textures_instance(), this.add(HUD_IMAGE_TEXTURE_REF))
            as f32
    }
}

// HUDImage::GetHeight
pub(crate) unsafe extern "C" fn hud_image_get_height(this: Ptr) -> f32 {
    unsafe {
        ffi::textures_get_reduced_height(ffi::textures_instance(), this.add(HUD_IMAGE_TEXTURE_REF))
            as f32
    }
}

// HUDImages owns image records, including their texture and asset references.
pub(crate) unsafe fn create_images(dst: Ptr) {
    unsafe { dst.write_bytes(0, 24) }
}

pub(crate) unsafe extern "C" fn release_images(dst: Ptr) {
    unsafe { crate::view::records::attachments::IMAGES.free(dst) }
}
