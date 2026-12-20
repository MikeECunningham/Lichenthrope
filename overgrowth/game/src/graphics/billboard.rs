//! Graphics/Billboard from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: Billboard.cpp
//      Developer: Wolfire Games LLC
//         Author: Phillip Isola
//    Description: Images that rotate to face the camera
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
#[path = "bindings/billboard.rs"]
mod ffi;
use crate::{OnceValue, Ptr, Storage, c_text, copy_bytes, view, zero_bytes};

const GL_STATE_BLEND: usize = 2;
const GL_STATE_CULL_FACE: usize = 1;
const GL_STATE_DEPTH_WRITE: usize = 3;
const GL_STATE_DEPTH_TEST: usize = 0;
const GL_STATE_BLEND_SRC: usize = 4;
const GRAPHICS_USE_SAMPLE_ALPHA_TO_COVERAGE: usize = 1496;
const GRAPHICS_HDR_WHITE_POINT: usize = 988;
const K_VBO_FLOAT: u32 = 2u32;
const K_VBO_STATIC: u32 = 4u32;
const K_STRAIGHT_BLEND: u32 = 2u32;
const K_PREMULTIPLIED: u32 = 0u32;
const K_GEOMETRY: u32 = 1u32;

// DrawBillboard
pub(crate) unsafe extern "C" fn draw_billboard(
    texture_ref: Ptr,
    pos: Ptr,
    mut scale: f32,
    color: Ptr,
    alpha_mode: u32,
) {
    unsafe {
        if !ffi::texture_ref_valid(texture_ref) {
            return;
        }
        let cam: Ptr = ffi::active_cameras_get();
        if {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            !(ffi::camera_check_sphere_in_frustum(
                cam,
                crate::view::Components::<3>::load(tmp.create(|dst| {
                    copy_bytes(pos, dst, 12);
                })),
                scale * 0.25f32,
            ) != 0i32)
        } {
            return;
        }
        let _p49 = crate::graphics::frame_timers::gpu_zone(c"DrawBillboard()");
        if !(ffi::vbo_container_valid(ffi::reference_counter_get(ffi::global_vbo()))) {
            let origo_storage = std::pin::pin!(Storage::<12>::new(None));
            let origo = origo_storage.create(|dst| {
                {
                    zero_bytes(dst, 12);
                    *dst.add(0).cast::<f32>() = 0.0f32;
                    *dst.add(4).cast::<f32>() = 0.0f32;
                    *dst.add(8).cast::<f32>() = 0.0f32;
                };
            });
            ffi::vbo_container_fill(
                ffi::reference_counter_get(ffi::global_vbo()),
                ((K_VBO_FLOAT as i32) | (K_VBO_STATIC as i32)) as i8,
                12u64 as u32,
                origo,
            );
        }
        let shaders: Ptr = ffi::shaders_instance();
        let graphics: Ptr = ffi::graphics_instance();
        let gl_state_storage = std::pin::pin!(Storage::<20>::new(None));
        let gl_state = gl_state_storage.create(|dst| {
            ffi::init_gl_state(dst);
        });
        {
            let _p65 = crate::graphics::frame_timers::gpu_zone(c"GLState");
            *gl_state.add(GL_STATE_BLEND).cast::<bool>() =
                (alpha_mode as i32) == (K_STRAIGHT_BLEND as i32);
            *gl_state.add(GL_STATE_CULL_FACE).cast::<bool>() = false;
            *gl_state.add(GL_STATE_DEPTH_WRITE).cast::<bool>() =
                !(*gl_state.add(GL_STATE_BLEND).cast::<bool>());
            *gl_state.add(GL_STATE_DEPTH_TEST).cast::<bool>() = true;
            if (alpha_mode as i32) == (K_PREMULTIPLIED as i32) {
                *gl_state.add(GL_STATE_BLEND_SRC).cast::<i32>() = 1i32;
            }
            ffi::graphics_set_gl_state(graphics, gl_state);
        }
        let mut shader_id: i32 = 0i32;
        {
            let _p79 = crate::graphics::frame_timers::gpu_zone(c"Shader");
            if *graphics
                .add(GRAPHICS_USE_SAMPLE_ALPHA_TO_COVERAGE)
                .cast::<bool>()
                || *gl_state.add(GL_STATE_BLEND).cast::<bool>()
            {
                {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    shader_id = ffi::shaders_return_program(
                        shaders,
                        tmp_2.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                c_text(c"billboard #ALPHA_TO_COVERAGE #FLIP_Y"),
                            );
                        }),
                        K_GEOMETRY,
                    );
                }
            } else {
                {
                    let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    shader_id = ffi::shaders_return_program(
                        shaders,
                        tmp_3.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"billboard #FLIP_Y"));
                        }),
                        K_GEOMETRY,
                    );
                }
            }
            ffi::shaders_set_program(shaders, shader_id);
        }
        ffi::textures_bind_texture(ffi::textures_instance(), texture_ref);
        let model_storage = std::pin::pin!(Storage::<64>::new(None));
        let model = model_storage.create(|dst| {
            ffi::init_mat4(dst);
        });
        ffi::mat4_set_translation(model, pos);
        {
            let _p95 = crate::graphics::frame_timers::gpu_zone(c"Uniforms");
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_5 = std::pin::pin!(Storage::<64>::new(None));
                let tmp_6 = std::pin::pin!(Storage::<64>::new(None));
                ffi::shaders_set_uniform_mat4(
                    shaders,
                    tmp_4.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"mv"));
                    }),
                    ffi::mat4_as_const_float(tmp_6.create(|dst| {
                        ffi::mat4_star(
                            dst,
                            tmp_5.create(|dst| {
                                ffi::camera_get_view_matrix(dst, cam);
                            }),
                            model,
                        );
                    })),
                );
            }
            {
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_8 = std::pin::pin!(Storage::<64>::new(None));
                ffi::shaders_set_uniform_mat4(
                    shaders,
                    tmp_7.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"p"));
                    }),
                    ffi::mat4_as_const_float(tmp_8.create(|dst| {
                        ffi::camera_get_proj_matrix(dst, cam);
                    })),
                );
            }
            {
                let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                ffi::shaders_set_uniform_vec2(
                    shaders,
                    tmp_9.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"billboardDim"));
                    }),
                    tmp_10.create(|dst| {
                        (view::Components::<2>([1_f32, 1_f32])).store(dst);
                    }),
                );
            }
            let temp_color_storage = std::pin::pin!(Storage::<16>::new(None));
            let temp_color = temp_color_storage.create(|dst| {
                copy_bytes(color, dst, 16);
            });
            let mult: f32 = ffi::powf(
                *ffi::graphics_instance()
                    .add(GRAPHICS_HDR_WHITE_POINT)
                    .cast::<f32>(),
                2.2_f32,
            );
            {
                let place = temp_color.wrapping_offset((0i32 as isize).wrapping_mul(4));
                *place.cast::<f32>() = *place.cast::<f32>() * mult;
            };
            {
                let place = temp_color.wrapping_offset((1i32 as isize).wrapping_mul(4));
                *place.cast::<f32>() = *place.cast::<f32>() * mult;
            };
            {
                let place = temp_color.wrapping_offset((2i32 as isize).wrapping_mul(4));
                *place.cast::<f32>() = *place.cast::<f32>() * mult;
            };
            {
                let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_vec4(
                    shaders,
                    tmp_11.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"color"));
                    }),
                    temp_color,
                );
            }
            {
                let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_float(
                    shaders,
                    tmp_12.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"scale"));
                    }),
                    (&raw mut scale).cast::<u8>(),
                );
            }
        }
        {
            let _p110 = crate::graphics::frame_timers::gpu_zone(c"Attrib");
            // Overgrowth Online (GL 4.6 stage 2.4): the billboard's point (position only)
            static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
            let layout = ONCE_LAYOUT.get(|dst| {
                ffi::init_vertex_layout(dst);
            });
            if ffi::vertex_layout_count(layout) == 0i32 {
                ffi::vertex_layout_add(layout, c_text(c"vert_attrib"), 0i32 as u32, 3i32);
            }
            let buffers_storage = std::pin::pin!(Storage::<4>::new(None));
            let buffers = buffers_storage.create(|dst| {
                {
                    zero_bytes(dst, 4);
                    *dst.add(0).cast::<u32>() =
                        ffi::vbo_container_id(ffi::reference_counter_get(ffi::global_vbo()));
                };
            });
            let offsets_storage = std::pin::pin!(Storage::<8>::new(None));
            let offsets = offsets_storage.create(|dst| {
                {
                    zero_bytes(dst, 8);
                    *dst.add(0).cast::<i64>() = 0i32 as i64;
                };
            });
            let strides_storage = std::pin::pin!(Storage::<4>::new(None));
            let strides = strides_storage.create(|dst| {
                {
                    zero_bytes(dst, 4);
                    *dst.add(0).cast::<i32>() = 4u64.wrapping_mul(3i32 as u64) as i32;
                };
            });
            ffi::graphics_begin_vertex_layout(
                graphics,
                layout,
                shader_id,
                1i32 as u32,
                buffers,
                offsets,
                strides,
                0i32 as u32,
            );
        }
        if *graphics
            .add(GRAPHICS_USE_SAMPLE_ALPHA_TO_COVERAGE)
            .cast::<bool>()
        {
            ffi::graphics_set_alpha_to_coverage(ffi::graphics_instance(), true);
        }
        {
            let _p127 = crate::graphics::frame_timers::gpu_zone(c"DrawArrays");
            ffi::graphics_draw_arrays(
                graphics,
                0i32 as u32,
                0i32,
                ((ffi::vbo_container_size(ffi::reference_counter_get(ffi::global_vbo())) as u64)
                    .wrapping_div(4u64))
                .wrapping_div(3i32 as u64) as u32,
            );
        }
        ffi::graphics_end_vertex_layout(graphics);
        if *graphics
            .add(GRAPHICS_USE_SAMPLE_ALPHA_TO_COVERAGE)
            .cast::<bool>()
        {
            ffi::graphics_set_alpha_to_coverage(ffi::graphics_instance(), false);
        }
        ffi::graphics_reset_vertex_attrib_arrays(graphics);
    }
}
