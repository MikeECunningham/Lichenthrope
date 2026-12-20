//! Graphics/cubemap from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: cubemap.cpp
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
#[path = "bindings/cubemap.rs"]
mod ffi;
use crate::{NULL, OnceValue, Ptr, Storage, c_text, view, zero_bytes};

const HEMISPHERE: u32 = 0u32;
const K_VBO_FLOAT: u32 = 2u32;
const K_VBO_STATIC: u32 = 4u32;
const K_VBO_ELEMENT: u32 = 1u32;

// GetCubeMapRotation
pub(crate) unsafe extern "C" fn get_cube_map_rotation(output: Ptr, i: i32) -> Ptr {
    unsafe {
        let rot_storage = std::pin::pin!(Storage::<128>::new(None));
        let rot = rot_storage.create(|dst| ffi::init_array_mat4(dst));
        if i == 0i32 {
            ffi::mat4_set_rotation_y(rot, std::f32::consts::PI * -0.5f32);
            ffi::mat4_set_rotation_z(rot.wrapping_add(64), std::f32::consts::PI);
            ffi::mat4_star(output, rot, rot.wrapping_add(64));
            return output;
        } else {
            if i == 1i32 {
                ffi::mat4_set_rotation_y(rot, std::f32::consts::PI * 0.5f32);
                ffi::mat4_set_rotation_z(rot.wrapping_add(64), std::f32::consts::PI);
                ffi::mat4_star(output, rot, rot.wrapping_add(64));
                return output;
            } else {
                if i == 2i32 {
                    ffi::mat4_set_rotation_x(rot, std::f32::consts::PI * 0.5f32);
                    ffi::init_mat4(output, rot);
                    return output;
                } else {
                    if i == 3i32 {
                        ffi::mat4_set_rotation_x(rot, std::f32::consts::PI * -0.5f32);
                        ffi::init_mat4(output, rot);
                        return output;
                    } else {
                        if i == 4i32 {
                            ffi::mat4_set_rotation_y(rot, std::f32::consts::PI);
                            ffi::mat4_set_rotation_z(rot.wrapping_add(64), std::f32::consts::PI);
                            ffi::mat4_star(output, rot, rot.wrapping_add(64));
                            return output;
                        } else {
                            if i == 5i32 {
                                ffi::mat4_set_rotation_z(rot, std::f32::consts::PI);
                                ffi::init_mat4(output, rot);
                                return output;
                            }
                        }
                    }
                }
            }
        }
        ffi::fatal_error(
            c_text(c"Error"),
            c_text(c"Getting cube map rotation that is not 0-5"),
        );
        ffi::init_mat4_2(output);
        output
    }
}

// CubemapMipChain
pub(crate) unsafe extern "C" fn cubemap_mip_chain(
    cube_map_tex_ref: Ptr,
    hemisphere_enabled: u32,
    hemisphere_vec: Ptr,
) {
    unsafe {
        let _p67 = crate::graphics::frame_timers::gpu_zone(c"CubemapMipChain");
        let graphics: Ptr = ffi::graphics_instance();
        let shaders: Ptr = ffi::shaders_instance();
        ffi::graphics_push_render_target(graphics);
        let mut tex_width: i32 = 128i32;
        let mut level: i32 = 0i32;
        let mut angle: f32 = (std::f32::consts::PI * 0.5f32) / 32.0f32;
        while tex_width > 1i32 {
            level = level.wrapping_add(1i32);
            tex_width = tex_width.wrapping_div(2i32);
            angle = angle * 2.0f32;
            {
                let mut i: i32 = 0i32;
                while i < 6i32 {
                    {
                        // (Overgrowth Online stage 5.0: face i of this level, through BindRenderTarget)
                        {
                            let tmp =
                                std::pin::pin!(Storage::<112>::new(Some(ffi::drop_render_target)));
                            ffi::graphics_bind_render_target(
                                graphics,
                                ffi::render_target_color(
                                    tmp.create(|dst| {
                                        ffi::init_render_target(dst);
                                    }),
                                    cube_map_tex_ref,
                                    level,
                                    i,
                                ),
                            );
                        }
                        ffi::graphics_set_viewport(graphics, 0i32, 0i32, tex_width, tex_width);
                        {
                            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::graphics_set_clear_color(
                                graphics,
                                tmp_2.create(|dst| {
                                    (view::Components::<4>([0.0f32, 0.0f32, 0.0f32, 0.0f32]))
                                        .store(dst);
                                }),
                            );
                        }
                        ffi::graphics_clear(graphics, true);
                        let rot_storage = std::pin::pin!(Storage::<64>::new(None));
                        let rot = rot_storage.create(|dst| {
                            ffi::get_cube_map_rotation(dst, i);
                        });
                        let mut shader_id: i32 = 0i32;
                        if (hemisphere_enabled as i32) == (HEMISPHERE as i32) {
                            {
                                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                shader_id = ffi::shaders_return_program(
                                    shaders,
                                    tmp_3.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            c_text(c"cubemapblur #HEMISPHERE"),
                                        );
                                    }),
                                );
                            }
                            ffi::shaders_set_program(shaders, shader_id);
                            {
                                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::shaders_set_uniform_vec3(
                                    shaders,
                                    tmp_4.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"hemisphere_dir"));
                                    }),
                                    hemisphere_vec,
                                );
                            }
                        } else {
                            {
                                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                shader_id = ffi::shaders_return_program(
                                    shaders,
                                    tmp_5.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"cubemapblur"));
                                    }),
                                );
                            }
                            ffi::shaders_set_program(shaders, shader_id);
                        }
                        {
                            let tmp_6 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_set_uniform_mat4(
                                shaders,
                                tmp_6.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"rotate"));
                                }),
                                ffi::mat4_as_const_float(rot),
                            );
                        }
                        {
                            let tmp_7 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_set_uniform_float(
                                shaders,
                                tmp_7.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"max_angle"));
                                }),
                                (&raw mut angle).cast::<u8>(),
                            );
                        }
                        // The level above, through a view of that one level (it is read while
                        // this level of the same cube map is drawn into)
                        {
                            let tmp_8 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_9 = std::pin::pin!(Storage::<4>::new(None));
                            ffi::shaders_set_uniform_float(
                                shaders,
                                tmp_8.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"src_mip"));
                                }),
                                tmp_9.put(0.0f32),
                            );
                        }
                        {
                            let tmp_10 =
                                std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                            ffi::textures_bind_texture(
                                ffi::textures_instance(),
                                tmp_10.create(|dst| {
                                    ffi::textures_get_mip_view(
                                        dst,
                                        ffi::textures_instance(),
                                        cube_map_tex_ref,
                                        level.wrapping_sub(1i32),
                                    );
                                }),
                            );
                        }
                        static ONCE_DATA: OnceValue<32> = OnceValue::new(None);
                        let data = ONCE_DATA.get(|dst| {
                            {
                                zero_bytes(dst, 32);
                                *dst.add(0).cast::<f32>() = 1i32.wrapping_neg() as f32;
                                *dst.add(4).cast::<f32>() = 1i32.wrapping_neg() as f32;
                                *dst.add(8).cast::<f32>() = 1_f32;
                                *dst.add(12).cast::<f32>() = 1i32.wrapping_neg() as f32;
                                *dst.add(16).cast::<f32>() = 1_f32;
                                *dst.add(20).cast::<f32>() = 1_f32;
                                *dst.add(24).cast::<f32>() = 1i32.wrapping_neg() as f32;
                                *dst.add(28).cast::<f32>() = 1_f32;
                            };
                        });
                        static ONCE_INDICES: OnceValue<24> = OnceValue::new(None);
                        let indices = ONCE_INDICES.get(|dst| {
                            {
                                zero_bytes(dst, 24);
                                *dst.add(0).cast::<u32>() = 0i32 as u32;
                                *dst.add(4).cast::<u32>() = 1i32 as u32;
                                *dst.add(8).cast::<u32>() = 2i32 as u32;
                                *dst.add(12).cast::<u32>() = 0i32 as u32;
                                *dst.add(16).cast::<u32>() = 3i32 as u32;
                                *dst.add(20).cast::<u32>() = 2i32 as u32;
                            };
                        });
                        static ONCE_DATA_VBO: OnceValue<20> =
                            OnceValue::new(Some(ffi::drop_vbo_container));
                        let data_vbo = ONCE_DATA_VBO.get(|dst| {
                            ffi::init_vbo_container(dst);
                        });
                        static ONCE_INDEX_VBO: OnceValue<20> =
                            OnceValue::new(Some(ffi::drop_vbo_container));
                        let index_vbo = ONCE_INDEX_VBO.get(|dst| {
                            ffi::init_vbo_container(dst);
                        });
                        if !ffi::vbo_container_valid(data_vbo) {
                            ffi::vbo_container_fill(
                                data_vbo,
                                ((K_VBO_FLOAT as i32) | (K_VBO_STATIC as i32)) as i8,
                                32u64 as u32,
                                data,
                            );
                            ffi::vbo_container_fill(
                                index_vbo,
                                ((K_VBO_ELEMENT as i32) | (K_VBO_STATIC as i32)) as i8,
                                24u64 as u32,
                                indices,
                            );
                        }
                        // Overgrowth Online (GL 4.6 stage 2.4): the screen quad (vec2 positions)
                        static ONCE_LAYOUT: OnceValue<96> =
                            OnceValue::new(Some(ffi::drop_vertex_layout));
                        let layout = ONCE_LAYOUT.get(|dst| {
                            ffi::init_vertex_layout(dst);
                        });
                        if ffi::vertex_layout_count(layout) == 0i32 {
                            ffi::vertex_layout_add(layout, c_text(c"vertex"), 0i32 as u32, 2i32);
                        }
                        let vbos_storage = std::pin::pin!(Storage::<8>::new(None));
                        let vbos = vbos_storage.create(|dst| {
                            {
                                zero_bytes(dst, 8);
                                *dst.add(0).cast::<Ptr>() = data_vbo;
                            };
                        });
                        ffi::graphics_begin_vertex_layout(
                            graphics,
                            layout,
                            shader_id,
                            vbos,
                            ffi::vbo_container_id(index_vbo),
                        );
                        ffi::graphics_draw_elements(
                            graphics,
                            4i32 as u32,
                            6i32 as u32,
                            5125i32 as u32,
                            NULL,
                        );
                        ffi::graphics_end_vertex_layout(graphics);
                        ffi::graphics_reset_vertex_attrib_arrays(graphics);
                    }
                    i = i.wrapping_add(1i32);
                }
            }
        }
        ffi::graphics_pop_render_target(graphics);
    }
}
