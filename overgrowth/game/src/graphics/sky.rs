//! Graphics/sky from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: sky.cpp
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
#[path = "bindings/sky.rs"]
mod ffi;
use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};

const GRAPHICS_VENDOR: usize = 208;
const SKY_SKY_DOME_MODEL: usize = 96;
const MODEL_VBO_VERTICES: usize = 408;
const SKY_SKY_LAND_MODEL: usize = 800;
const SKY_HORIZON_MODEL: usize = 2208;
const SKY_CUBE_MAP_TEXTURE_REF: usize = 0;
const SKY_SIMPLE_TEX_3D_FLIPPED: usize = 16;
const GL_STATE_BLEND: usize = 2;
const GL_STATE_CULL_FACE: usize = 1;
const GL_STATE_DEPTH_TEST: usize = 0;
const GL_STATE_DEPTH_WRITE: usize = 3;
const SKY_SKY_TEXTURE_REF: usize = 64;
const SKY_SKY_ROTATION: usize = 2976;
const MODEL_VBO_TEX_COORDS: usize = 488;
const MODEL_VBO_FACES: usize = 548;
const MODEL_FACES: usize = 200;
const SKY_FOG: usize = 24;
const SKY_HORIZON_TEXTURE_REF: usize = 80;
const SKY_SPEC_CUBE_MAP_TEXTURE_REF: usize = 4;
const SKY_LOAD_RESOURCES_QUEUED: usize = 57;
const SKY_DISPLAYING_YCOCG_SKY: usize = 40;
const SCENE_GRAPH_FOG_AMOUNT: usize = 700;
const SCENE_GRAPH_HAZE_MULT: usize = 704;
const SCENE_GRAPH_PRIMARY_LIGHT: usize = 0;
const SCENE_LIGHT_POS: usize = 0;
const SCENE_LIGHT_COLOR: usize = 12;
const SCENE_LIGHT_INTENSITY: usize = 24;
const SKY_SKY_TINT: usize = 2980;
const SKY_ORIGINAL_SPEC_CUBE_MAP_TEXTURE_REF: usize = 8;
const CAMERA_BIAS_MATRIX: usize = 1168;
const GRAPHICS_CASCADE_SHADOW_MAT: usize = 652;
const GRAPHICS_SIMPLE_SHADOW_MAT: usize = 908;
const GRAPHICS_STATIC_SHADOW_DEPTH_REF: usize = 300;
const GRAPHICS_CASCADE_SHADOW_DEPTH_REF: usize = 304;
const SKY_SKY_BOX_MODEL: usize = 1504;
const SKY_DOME_TEXTURE_NAME: usize = 2912;
const SKY_MODIFIED: usize = 48;
const SKY_LIVE_UPDATED: usize = 3004;
const SKY_CACHED: usize = 56;
const SKY_LIGHTING_CHANGED: usize = 41;
const GRAPHICS_CONFIG: usize = 100;
const SKY_LEVEL_NAME: usize = 2944;
const MODEL_VERTICES: usize = 8;
const SKY_SHADER: usize = 32;
const SKY_SKY_BASE_TINT: usize = 2992;
const SPHERE: u32 = 1u32;
const INTEL: u32 = 3u32;
const DRAW_LAND: u32 = 1u32;
const DRAW_HORIZON: u32 = 2u32;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;
const K_WRITE_DIR: u32 = 2u32;
const K_MOD_WRITE_DIRS: u32 = 16u32;
const PX_NOCONVERT: u32 = 4u32;
const PX_SRGB: u32 = 1u32;
const PX_NOMIPMAP: u32 = 2u32;
const PX_NOREDUCE: u32 = 16u32;
const MIPMAPS: u32 = 0u32;
const K_FULL_DRAW: u32 = 16u32;

// (anonymous namespace)::PixelCoordFromByte

// (anonymous namespace)::ByteFromPixelCoord

// (anonymous namespace)::GetMipmapLevel

// (anonymous namespace)::ProcessCubeMap
pub(crate) unsafe extern "C" fn anonymous_namespace_process_cube_map(src_ref: Ptr, ref_value: Ptr) {
    unsafe {
        let graphics: Ptr = ffi::graphics_instance();
        let _p120 = crate::graphics::frame_timers::gpu_zone(c"Sky::ProcessCubeMap");
        // Read source cube map
        let mut tex_width: i32 = ffi::textures_get_width(ffi::textures_instance(), src_ref);
        // Find out how much source has to be scaled down to match target
        let mut mip: i32 = 0i32;
        while tex_width > 128i32 {
            mip = mip.wrapping_add(1i32);
            tex_width = tex_width.wrapping_div(2i32);
        }
        ffi::graphics_push_render_target(graphics);
        {
            let mut i: i32 = 0i32;
            while i < 6i32 {
                {
                    // (Overgrowth Online stage 5.0: face i of the source's mip into face i of the
                    // target's level 0, through BlitRenderTarget)
                    let src_face_storage =
                        std::pin::pin!(Storage::<112>::new(Some(ffi::drop_render_target)));
                    let src_face = {
                        let tmp =
                            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_render_target)));
                        src_face_storage.create(|dst| {
                            ffi::init_render_target_2(
                                dst,
                                ffi::render_target_color(
                                    tmp.create(|dst| {
                                        ffi::init_render_target(dst);
                                    }),
                                    src_ref,
                                    mip,
                                    i,
                                ),
                            );
                        })
                    };
                    let dst_face_storage =
                        std::pin::pin!(Storage::<112>::new(Some(ffi::drop_render_target)));
                    let dst_face = {
                        let tmp_2 =
                            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_render_target)));
                        dst_face_storage.create(|dst| {
                            ffi::init_render_target_2(
                                dst,
                                ffi::render_target_color(
                                    tmp_2.create(|dst| {
                                        ffi::init_render_target(dst);
                                    }),
                                    ref_value,
                                    0i32,
                                    i,
                                ),
                            );
                        })
                    };
                    ffi::graphics_bind_render_target(graphics, dst_face);
                    // (Overgrowth Online stage 5.0: the face has no depth attachment, so this is the
                    // colour-only clear the colour+depth one was)
                    {
                        let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::graphics_set_clear_color(
                            graphics,
                            tmp_3.create(|dst| {
                                (view::Components::<4>([1.0f32, 0.0f32, 1.0f32, 1.0f32]))
                                    .store(dst);
                            }),
                        );
                    }
                    ffi::graphics_clear_color_only(graphics);
                    // Intel actually cares about the scissor test flag in the blit, so we have to disable it.
                    ffi::graphics_set_scissor_test(ffi::graphics_instance(), false);
                    // scissor rect is the viewport, the test off just above)
                    ffi::graphics_set_viewport_only(graphics, 0i32, 0i32, 128i32, 128i32);
                    ffi::graphics_set_depth_test(ffi::graphics_instance(), false);
                    let face_rect_storage = std::pin::pin!(Storage::<16>::new(None));
                    let face_rect = face_rect_storage.create(|dst| {
                        ffi::init_pixel_rect(dst, 0i32, 0i32, 128i32, 128i32);
                    });
                    ffi::graphics_blit_render_target(
                        graphics, src_face, 0i32, face_rect, dst_face, 0i32, face_rect,
                    );
                }
                i = i.wrapping_add(1i32);
            }
        }
        ffi::graphics_pop_render_target(graphics);
        {
            let tmp_4 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
            ffi::cubemap_mip_chain(
                tmp_4.create(|dst| {
                    ffi::init_texture_ref(dst, ref_value);
                }),
                SPHERE,
                NULL,
            );
        }
        if (*ffi::graphics_instance().add(GRAPHICS_VENDOR).cast::<u32>() as i32) == (INTEL as i32) {
            {
                let tmp_5 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::cubemap_mip_chain(
                    tmp_5.create(|dst| {
                        ffi::init_texture_ref(dst, ref_value);
                    }),
                    SPHERE,
                    NULL,
                );
            }
        }
    }
}

// CubeFaceTransform
pub(crate) unsafe extern "C" fn cube_face_transform(output: Ptr, i: i32) -> Ptr {
    unsafe {
        let mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let mat = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            mat_storage.create(|dst| {
                ffi::init_tmat4x4(dst, tmp.put(1.0f32));
            })
        };
        {
            match i {
                0i32 => {
                    {
                        let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_5 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_7 = std::pin::pin!(Storage::<64>::new(None));
                        ffi::tmat4x4_assign(
                            mat,
                            tmp_7.create(|dst| {
                                ffi::glm_rotate(
                                    dst,
                                    mat,
                                    tmp_2.put(-90.0f32),
                                    tmp_6.create(|dst| {
                                        ffi::init_tvec3(
                                            dst,
                                            tmp_3.put(0.0f32),
                                            tmp_4.put(1.0f32),
                                            tmp_5.put(0.0f32),
                                        );
                                    }),
                                );
                            }),
                        );
                    }
                    {
                        let tmp_8 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_9 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_10 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_11 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_12 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_13 = std::pin::pin!(Storage::<64>::new(None));
                        ffi::tmat4x4_assign(
                            mat,
                            tmp_13.create(|dst| {
                                ffi::glm_rotate(
                                    dst,
                                    mat,
                                    tmp_8.put(180.0f32),
                                    tmp_12.create(|dst| {
                                        ffi::init_tvec3(
                                            dst,
                                            tmp_9.put(0.0f32),
                                            tmp_10.put(0.0f32),
                                            tmp_11.put(1.0f32),
                                        );
                                    }),
                                );
                            }),
                        );
                    }
                }
                1i32 => {
                    {
                        let tmp_14 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_15 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_16 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_17 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_18 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_19 = std::pin::pin!(Storage::<64>::new(None));
                        ffi::tmat4x4_assign(
                            mat,
                            tmp_19.create(|dst| {
                                ffi::glm_rotate(
                                    dst,
                                    mat,
                                    tmp_14.put(90.0f32),
                                    tmp_18.create(|dst| {
                                        ffi::init_tvec3(
                                            dst,
                                            tmp_15.put(0.0f32),
                                            tmp_16.put(1.0f32),
                                            tmp_17.put(0.0f32),
                                        );
                                    }),
                                );
                            }),
                        );
                    }
                    {
                        let tmp_20 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_21 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_22 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_23 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_24 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_25 = std::pin::pin!(Storage::<64>::new(None));
                        ffi::tmat4x4_assign(
                            mat,
                            tmp_25.create(|dst| {
                                ffi::glm_rotate(
                                    dst,
                                    mat,
                                    tmp_20.put(180.0f32),
                                    tmp_24.create(|dst| {
                                        ffi::init_tvec3(
                                            dst,
                                            tmp_21.put(0.0f32),
                                            tmp_22.put(0.0f32),
                                            tmp_23.put(1.0f32),
                                        );
                                    }),
                                );
                            }),
                        );
                    }
                }
                2i32 => {
                    let tmp_26 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_27 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_28 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_29 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_30 = std::pin::pin!(Storage::<12>::new(None));
                    let tmp_31 = std::pin::pin!(Storage::<64>::new(None));
                    ffi::tmat4x4_assign(
                        mat,
                        tmp_31.create(|dst| {
                            ffi::glm_rotate(
                                dst,
                                mat,
                                tmp_26.put(-90.0f32),
                                tmp_30.create(|dst| {
                                    ffi::init_tvec3(
                                        dst,
                                        tmp_27.put(1.0f32),
                                        tmp_28.put(0.0f32),
                                        tmp_29.put(0.0f32),
                                    );
                                }),
                            );
                        }),
                    );
                }
                3i32 => {
                    let tmp_32 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_33 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_34 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_35 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_36 = std::pin::pin!(Storage::<12>::new(None));
                    let tmp_37 = std::pin::pin!(Storage::<64>::new(None));
                    ffi::tmat4x4_assign(
                        mat,
                        tmp_37.create(|dst| {
                            ffi::glm_rotate(
                                dst,
                                mat,
                                tmp_32.put(90.0f32),
                                tmp_36.create(|dst| {
                                    ffi::init_tvec3(
                                        dst,
                                        tmp_33.put(1.0f32),
                                        tmp_34.put(0.0f32),
                                        tmp_35.put(0.0f32),
                                    );
                                }),
                            );
                        }),
                    );
                }
                4i32 => {
                    {
                        let tmp_38 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_39 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_40 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_41 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_42 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_43 = std::pin::pin!(Storage::<64>::new(None));
                        ffi::tmat4x4_assign(
                            mat,
                            tmp_43.create(|dst| {
                                ffi::glm_rotate(
                                    dst,
                                    mat,
                                    tmp_38.put(-180.0f32),
                                    tmp_42.create(|dst| {
                                        ffi::init_tvec3(
                                            dst,
                                            tmp_39.put(0.0f32),
                                            tmp_40.put(1.0f32),
                                            tmp_41.put(0.0f32),
                                        );
                                    }),
                                );
                            }),
                        );
                    }
                    {
                        let tmp_44 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_45 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_46 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_47 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_48 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_49 = std::pin::pin!(Storage::<64>::new(None));
                        ffi::tmat4x4_assign(
                            mat,
                            tmp_49.create(|dst| {
                                ffi::glm_rotate(
                                    dst,
                                    mat,
                                    tmp_44.put(180.0f32),
                                    tmp_48.create(|dst| {
                                        ffi::init_tvec3(
                                            dst,
                                            tmp_45.put(0.0f32),
                                            tmp_46.put(0.0f32),
                                            tmp_47.put(1.0f32),
                                        );
                                    }),
                                );
                            }),
                        );
                    }
                }
                5i32 => {
                    let tmp_50 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_51 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_52 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_53 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_54 = std::pin::pin!(Storage::<12>::new(None));
                    let tmp_55 = std::pin::pin!(Storage::<64>::new(None));
                    ffi::tmat4x4_assign(
                        mat,
                        tmp_55.create(|dst| {
                            ffi::glm_rotate(
                                dst,
                                mat,
                                tmp_50.put(180.0f32),
                                tmp_54.create(|dst| {
                                    ffi::init_tvec3(
                                        dst,
                                        tmp_51.put(0.0f32),
                                        tmp_52.put(0.0f32),
                                        tmp_53.put(1.0f32),
                                    );
                                }),
                            );
                        }),
                    );
                }
                _ => {}
            }
        }
        ffi::init_tmat4x4_2(output, mat);
        output
    }
}

// Sky::RenderCubeMap
pub(crate) unsafe extern "C" fn sky_render_cube_map(this: Ptr, flags: i32, land_texture_ref: Ptr) {
    unsafe {
        let _p195 = crate::graphics::frame_timers::gpu_zone(c"Sky::RenderCubeMap");
        let graphics: Ptr = ffi::graphics_instance();
        let textures: Ptr = ffi::textures_instance();
        let shaders: Ptr = ffi::shaders_instance();
        if !(ffi::vbo_container_valid(this.add(SKY_SKY_DOME_MODEL).add(MODEL_VBO_VERTICES))) {
            ffi::model_create_vbo(this.add(SKY_SKY_DOME_MODEL));
        }
        if !(ffi::vbo_container_valid(this.add(SKY_SKY_LAND_MODEL).add(MODEL_VBO_VERTICES))) {
            ffi::model_create_vbo(this.add(SKY_SKY_LAND_MODEL));
        }
        if !(ffi::vbo_container_valid(this.add(SKY_HORIZON_MODEL).add(MODEL_VBO_VERTICES))) {
            ffi::model_create_vbo(this.add(SKY_HORIZON_MODEL));
        }
        let size: i32 = ffi::textures_get_width(textures, this.add(SKY_CUBE_MAP_TEXTURE_REF));
        ffi::graphics_push_viewport(graphics);
        ffi::graphics_set_viewport(graphics, 0i32, 0i32, size, size);
        // Set 90 degree projection matrix
        let proj_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let proj_mat = {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<64>::new(None));
            proj_mat_storage.create(|dst| {
                ffi::reverse_z(
                    dst,
                    tmp_5.create(|dst| {
                        ffi::glm_perspective(
                            dst,
                            tmp.put(90.0f32),
                            tmp_2.put(1.0f32),
                            tmp_3.put(0.01_f32),
                            tmp_4.put(100.0f32),
                        );
                    }),
                );
            })
        };
        ffi::graphics_push_render_target(graphics);
        // Overgrowth Online (GL 4.6 stage 2.4): the sky models' layout (dome, land,
        // horizon: position 3, tex coord 2, each in its own buffer)
        static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
        let layout = ONCE_LAYOUT.get(|dst| {
            ffi::init_vertex_layout(dst);
        });
        if ffi::vertex_layout_count(layout) == 0i32 {
            ffi::vertex_layout_add(layout, c_text(c"vert_coord"), 0i32 as u32, 3i32);
            ffi::vertex_layout_add(layout, c_text(c"tex_coord"), 1i32 as u32, 2i32);
        }
        {
            let mut i: i32 = 0i32;
            while i < 6i32 {
                {
                    let view_mat_storage = std::pin::pin!(Storage::<64>::new(None));
                    let view_mat = view_mat_storage.create(|dst| {
                        ffi::cube_face_transform(dst, i);
                    });
                    // Render into cube map face i (Overgrowth Online stage 5.0: through BindRenderTarget)
                    {
                        let tmp_6 =
                            std::pin::pin!(Storage::<112>::new(Some(ffi::drop_render_target)));
                        ffi::graphics_bind_render_target(
                            graphics,
                            ffi::render_target_color(
                                tmp_6.create(|dst| {
                                    ffi::init_render_target(dst);
                                }),
                                this.add(SKY_CUBE_MAP_TEXTURE_REF),
                                0i32,
                                i,
                            ),
                        );
                    }
                    // Set up shader
                    let shader_id: i32 = {
                        let tmp_7 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_return_program(
                            shaders,
                            tmp_7.create(|dst| {
                                ffi::init_basic_string(
                                    dst,
                                    *this.add(SKY_SIMPLE_TEX_3D_FLIPPED).cast::<Ptr>(),
                                );
                            }),
                        )
                    };
                    ffi::shaders_set_program(shaders, shader_id);
                    {
                        let tmp_8 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_9 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::shaders_set_uniform_vec4(
                            shaders,
                            tmp_8.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"color"));
                            }),
                            tmp_9.create(|dst| {
                                (view::Components::<4>::splat(1.0f32)).store(dst);
                            }),
                        );
                    }
                    ffi::graphics_bind_array_vbo(graphics, 0i32);
                    let temp_gl_state_storage = std::pin::pin!(Storage::<20>::new(None));
                    let temp_gl_state = temp_gl_state_storage.create(|dst| {
                        ffi::init_gl_state(dst);
                    });
                    *temp_gl_state.add(GL_STATE_BLEND).cast::<bool>() = false;
                    *temp_gl_state.add(GL_STATE_CULL_FACE).cast::<bool>() = false;
                    *temp_gl_state.add(GL_STATE_DEPTH_TEST).cast::<bool>() = false;
                    *temp_gl_state.add(GL_STATE_DEPTH_WRITE).cast::<bool>() = false;
                    ffi::graphics_set_gl_state(graphics, temp_gl_state);
                    // Clear framebuffer and draw skydome (if valid texture)
                    if ffi::asset_ref_valid(this.add(SKY_SKY_TEXTURE_REF)) {
                        let _p252 = crate::graphics::frame_timers::gpu_zone(c"Draw skydome");
                        {
                            let tmp_10 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::graphics_set_clear_color(
                                graphics,
                                tmp_10.create(|dst| {
                                    (view::Components::<4>([0.0f32, 0.0f32, 0.0f32, 1.0f32]))
                                        .store(dst);
                                }),
                            );
                        }
                        ffi::graphics_clear_color_only(graphics);
                        let model_mat_storage = std::pin::pin!(Storage::<64>::new(None));
                        let model_mat = {
                            let tmp_11 = std::pin::pin!(Storage::<4>::new(None));
                            model_mat_storage.create(|dst| {
                                ffi::init_tmat4x4(dst, tmp_11.put(1.0f32));
                            })
                        };
                        {
                            let tmp_12 = std::pin::pin!(Storage::<4>::new(None));
                            let tmp_13 = std::pin::pin!(Storage::<4>::new(None));
                            let tmp_14 = std::pin::pin!(Storage::<4>::new(None));
                            let tmp_15 = std::pin::pin!(Storage::<4>::new(None));
                            let tmp_16 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_17 = std::pin::pin!(Storage::<64>::new(None));
                            ffi::tmat4x4_assign(
                                model_mat,
                                tmp_17.create(|dst| {
                                    ffi::glm_rotate(
                                        dst,
                                        model_mat,
                                        tmp_12.put(
                                            180.0f32 + *this.add(SKY_SKY_ROTATION).cast::<f32>(),
                                        ),
                                        tmp_16.create(|dst| {
                                            ffi::init_tvec3(
                                                dst,
                                                tmp_13.put(0.0f32),
                                                tmp_14.put(1.0f32),
                                                tmp_15.put(0.0f32),
                                            );
                                        }),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_18 = std::pin::pin!(Storage::<4>::new(None));
                            let tmp_19 = std::pin::pin!(Storage::<4>::new(None));
                            let tmp_20 = std::pin::pin!(Storage::<4>::new(None));
                            let tmp_21 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_22 = std::pin::pin!(Storage::<64>::new(None));
                            ffi::tmat4x4_assign(
                                model_mat,
                                tmp_22.create(|dst| {
                                    ffi::glm_scale(
                                        dst,
                                        model_mat,
                                        tmp_21.create(|dst| {
                                            ffi::init_tvec3(
                                                dst,
                                                tmp_18.put(-1.0f32),
                                                tmp_19.put(1.0f32),
                                                tmp_20.put(-1.0f32),
                                            );
                                        }),
                                    );
                                }),
                            );
                        }
                        let mvp_mat_storage = std::pin::pin!(Storage::<64>::new(None));
                        let mvp_mat = {
                            let tmp_23 = std::pin::pin!(Storage::<64>::new(None));
                            mvp_mat_storage.create(|dst| {
                                ffi::glm_detail_star(
                                    dst,
                                    tmp_23.create(|dst| {
                                        ffi::glm_detail_star(dst, proj_mat, view_mat);
                                    }),
                                    model_mat,
                                );
                            })
                        };
                        {
                            let tmp_24 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_set_uniform_mat4(
                                shaders,
                                tmp_24.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"mvp_mat"));
                                }),
                                mvp_mat,
                            );
                        }
                        ffi::textures_bind_texture(
                            ffi::textures_instance(),
                            this.add(SKY_SKY_TEXTURE_REF),
                        );
                        let vbos_storage = std::pin::pin!(Storage::<16>::new(None));
                        let vbos = vbos_storage.create(|dst| {
                            {
                                zero_bytes(dst, 16);
                                *dst.add(0).cast::<Ptr>() =
                                    this.add(SKY_SKY_DOME_MODEL).add(MODEL_VBO_VERTICES);
                                *dst.add(8).cast::<Ptr>() =
                                    this.add(SKY_SKY_DOME_MODEL).add(MODEL_VBO_TEX_COORDS);
                            };
                        });
                        ffi::graphics_begin_vertex_layout(
                            graphics,
                            layout,
                            shader_id,
                            vbos,
                            ffi::vbo_container_id(
                                this.add(SKY_SKY_DOME_MODEL).add(MODEL_VBO_FACES),
                            ),
                        );
                        ffi::graphics_draw_elements(
                            graphics,
                            4i32 as u32,
                            view::elements::<4>(this.add(SKY_SKY_DOME_MODEL).add(MODEL_FACES)).len()
                                as u32,
                            5125i32 as u32,
                            NULL,
                        );
                        ffi::graphics_end_vertex_layout(graphics);
                        ffi::graphics_reset_vertex_attrib_arrays(graphics);
                    } else {
                        {
                            let tmp_25 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::graphics_set_clear_color(
                                graphics,
                                tmp_25.create(|dst| {
                                    (view::Components::<4>([0.15_f32, 0.15_f32, 0.15_f32, 1.0f32]))
                                        .store(dst);
                                }),
                            );
                        }
                        ffi::graphics_clear_color_only(graphics);
                    }
                    if (flags & (DRAW_LAND as i32)) != 0i32 {
                        let _p279 = crate::graphics::frame_timers::gpu_zone(c"Draw land");
                        {
                            let model_mat_2_storage = std::pin::pin!(Storage::<64>::new(None));
                            let model_mat_2 = {
                                let tmp_26 = std::pin::pin!(Storage::<4>::new(None));
                                model_mat_2_storage.create(|dst| {
                                    ffi::init_tmat4x4(dst, tmp_26.put(1.0f32));
                                })
                            };
                            {
                                let tmp_27 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_28 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_29 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_30 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_31 = std::pin::pin!(Storage::<64>::new(None));
                                ffi::tmat4x4_assign(
                                    model_mat_2,
                                    tmp_31.create(|dst| {
                                        ffi::glm_translate(
                                            dst,
                                            model_mat_2,
                                            tmp_30.create(|dst| {
                                                ffi::init_tvec3(
                                                    dst,
                                                    tmp_27.put(0.0f32),
                                                    tmp_28.put(-0.2_f32),
                                                    tmp_29.put(0.0f32),
                                                );
                                            }),
                                        );
                                    }),
                                );
                            }
                            let mvp_mat_2_storage = std::pin::pin!(Storage::<64>::new(None));
                            let mvp_mat_2 = {
                                let tmp_32 = std::pin::pin!(Storage::<64>::new(None));
                                mvp_mat_2_storage.create(|dst| {
                                    ffi::glm_detail_star(
                                        dst,
                                        tmp_32.create(|dst| {
                                            ffi::glm_detail_star(dst, proj_mat, view_mat);
                                        }),
                                        model_mat_2,
                                    );
                                })
                            };
                            {
                                let tmp_33 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::shaders_set_uniform_mat4(
                                    shaders,
                                    tmp_33.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"mvp_mat"));
                                    }),
                                    mvp_mat_2,
                                );
                            }
                            if !land_texture_ref.is_null()
                                && ffi::texture_ref_valid(land_texture_ref)
                            {
                                ffi::textures_bind_texture_2(
                                    ffi::textures_instance(),
                                    land_texture_ref,
                                );
                            } else {
                                {
                                    let tmp_34 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    let tmp_35 = std::pin::pin!(Storage::<12>::new(None));
                                    let tmp_36 = std::pin::pin!(Storage::<16>::new(None));
                                    ffi::shaders_set_uniform_vec4(
                                        shaders,
                                        tmp_34.create(|dst| {
                                            ffi::init_basic_string(dst, c_text(c"color"));
                                        }),
                                        tmp_36.create(|dst| {
                                            ({
                                                let v = view::Components::<3>::load(tmp_35.create(
                                                    |dst| {
                                                        (view::Components::<3>::splat(0.5f32))
                                                            .store(dst);
                                                    },
                                                ))
                                                .0;
                                                view::Components::<4>([v[0], v[1], v[2], 1.0f32])
                                            })
                                            .store(dst);
                                        }),
                                    );
                                }
                                ffi::textures_bind_blank_texture(ffi::textures_instance());
                            }
                            let vbos_2_storage = std::pin::pin!(Storage::<16>::new(None));
                            let vbos_2 = vbos_2_storage.create(|dst| {
                                {
                                    zero_bytes(dst, 16);
                                    *dst.add(0).cast::<Ptr>() =
                                        this.add(SKY_SKY_LAND_MODEL).add(MODEL_VBO_VERTICES);
                                    *dst.add(8).cast::<Ptr>() =
                                        this.add(SKY_SKY_LAND_MODEL).add(MODEL_VBO_TEX_COORDS);
                                };
                            });
                            ffi::graphics_begin_vertex_layout(
                                graphics,
                                layout,
                                shader_id,
                                vbos_2,
                                ffi::vbo_container_id(
                                    this.add(SKY_SKY_LAND_MODEL).add(MODEL_VBO_FACES),
                                ),
                            );
                            ffi::graphics_draw_elements(
                                graphics,
                                4i32 as u32,
                                view::elements::<4>(this.add(SKY_SKY_LAND_MODEL).add(MODEL_FACES))
                                    .len() as u32,
                                5125i32 as u32,
                                NULL,
                            );
                            ffi::graphics_end_vertex_layout(graphics);
                            ffi::graphics_reset_vertex_attrib_arrays(graphics);
                        }
                        if (flags & (DRAW_HORIZON as i32)) != 0i32 {
                            let _p301 = crate::graphics::frame_timers::gpu_zone(c"Draw horizon");
                            // Draw fog band
                            let model_mat_3_storage = std::pin::pin!(Storage::<64>::new(None));
                            let model_mat_3 = {
                                let tmp_37 = std::pin::pin!(Storage::<4>::new(None));
                                model_mat_3_storage.create(|dst| {
                                    ffi::init_tmat4x4(dst, tmp_37.put(1.0f32));
                                })
                            };
                            {
                                let tmp_38 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_39 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_40 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_41 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_42 = std::pin::pin!(Storage::<64>::new(None));
                                ffi::tmat4x4_assign(
                                    model_mat_3,
                                    tmp_42.create(|dst| {
                                        ffi::glm_translate(
                                            dst,
                                            model_mat_3,
                                            tmp_41.create(|dst| {
                                                ffi::init_tvec3(
                                                    dst,
                                                    tmp_38.put(0.0f32),
                                                    tmp_39.put(-0.017_f32),
                                                    tmp_40.put(0.0f32),
                                                );
                                            }),
                                        );
                                    }),
                                );
                            }
                            {
                                let tmp_43 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_44 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_45 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_46 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_47 = std::pin::pin!(Storage::<64>::new(None));
                                ffi::tmat4x4_assign(
                                    model_mat_3,
                                    tmp_47.create(|dst| {
                                        ffi::glm_scale(
                                            dst,
                                            model_mat_3,
                                            tmp_46.create(|dst| {
                                                ffi::init_tvec3(
                                                    dst,
                                                    tmp_43.put(1.0f32),
                                                    tmp_44.put(0.3_f32),
                                                    tmp_45.put(1.0f32),
                                                );
                                            }),
                                        );
                                    }),
                                );
                            }
                            ffi::graphics_set_blend(graphics, true);
                            let shader_id_2: i32 = {
                                let tmp_48 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::shaders_return_program(
                                    shaders,
                                    tmp_48.create(|dst| {
                                        ffi::init_basic_string(
                                            dst,
                                            *this.add(SKY_FOG).cast::<Ptr>(),
                                        );
                                    }),
                                )
                            };
                            ffi::shaders_set_program(shaders, shader_id_2);
                            {
                                let tmp_49 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_50 = std::pin::pin!(Storage::<16>::new(None));
                                ffi::shaders_set_uniform_vec4(
                                    shaders,
                                    tmp_49.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"color"));
                                    }),
                                    tmp_50.create(|dst| {
                                        (view::Components::<4>::splat(1.0f32)).store(dst);
                                    }),
                                );
                            }
                            let mvp_mat_3_storage = std::pin::pin!(Storage::<64>::new(None));
                            let mvp_mat_3 = {
                                let tmp_51 = std::pin::pin!(Storage::<64>::new(None));
                                mvp_mat_3_storage.create(|dst| {
                                    ffi::glm_detail_star(
                                        dst,
                                        tmp_51.create(|dst| {
                                            ffi::glm_detail_star(dst, proj_mat, view_mat);
                                        }),
                                        model_mat_3,
                                    );
                                })
                            };
                            {
                                let tmp_52 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::shaders_set_uniform_mat4(
                                    shaders,
                                    tmp_52.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"mvp_mat"));
                                    }),
                                    mvp_mat_3,
                                );
                            }
                            {
                                let tmp_53 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::shaders_set_uniform_mat4(
                                    shaders,
                                    tmp_53.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"model_mat"));
                                    }),
                                    model_mat_3,
                                );
                            }
                            ffi::textures_bind_texture(
                                ffi::textures_instance(),
                                this.add(SKY_HORIZON_TEXTURE_REF),
                            );
                            ffi::textures_bind_texture_3(
                                ffi::textures_instance(),
                                this.add(SKY_SPEC_CUBE_MAP_TEXTURE_REF),
                                3i32,
                            );
                            let vbos_3_storage = std::pin::pin!(Storage::<16>::new(None));
                            let vbos_3 = vbos_3_storage.create(|dst| {
                                {
                                    zero_bytes(dst, 16);
                                    *dst.add(0).cast::<Ptr>() =
                                        this.add(SKY_HORIZON_MODEL).add(MODEL_VBO_VERTICES);
                                    *dst.add(8).cast::<Ptr>() =
                                        this.add(SKY_HORIZON_MODEL).add(MODEL_VBO_TEX_COORDS);
                                };
                            });
                            ffi::graphics_begin_vertex_layout(
                                graphics,
                                layout,
                                shader_id_2,
                                vbos_3,
                                ffi::vbo_container_id(
                                    this.add(SKY_HORIZON_MODEL).add(MODEL_VBO_FACES),
                                ),
                            );
                            ffi::graphics_draw_elements(
                                graphics,
                                4i32 as u32,
                                view::elements::<4>(this.add(SKY_HORIZON_MODEL).add(MODEL_FACES))
                                    .len() as u32,
                                5125i32 as u32,
                                NULL,
                            );
                            ffi::graphics_end_vertex_layout(graphics);
                            ffi::graphics_reset_vertex_attrib_arrays(graphics);
                        }
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        // Restore old state
        ffi::graphics_pop_render_target(graphics);
        ffi::graphics_pop_viewport(graphics);
        ffi::textures_bind_texture_2(ffi::textures_instance(), this.add(SKY_CUBE_MAP_TEXTURE_REF));
        {
            let _p333 = crate::graphics::frame_timers::zone(c"glGenerateMipmap");
            ffi::textures_generate_mipmap(
                ffi::textures_instance(),
                this.add(SKY_CUBE_MAP_TEXTURE_REF),
            );
        }
    }
}

// GetSkyGLState
pub(crate) unsafe extern "C" fn get_sky_gl_state(output: Ptr) -> Ptr {
    unsafe {
        let gl_state_storage = std::pin::pin!(Storage::<20>::new(None));
        let gl_state = gl_state_storage.create(|dst| {
            ffi::init_gl_state(dst);
        });
        *gl_state.add(GL_STATE_DEPTH_TEST).cast::<bool>() = true;
        *gl_state.add(GL_STATE_CULL_FACE).cast::<bool>() = false;
        *gl_state.add(GL_STATE_DEPTH_WRITE).cast::<bool>() = false;
        *gl_state.add(GL_STATE_BLEND).cast::<bool>() = false;
        copy_bytes(gl_state, output, 20);
        output
    }
}

// Sky::Draw
pub(crate) unsafe extern "C" fn sky_draw(this: Ptr, scenegraph: Ptr) {
    unsafe {
        if *ffi::global_g_debug_runtime_disable_sky_draw().cast::<bool>() {
            return;
        }
        if *this.add(SKY_LOAD_RESOURCES_QUEUED).cast::<bool>() {
            return;
        }
        let graphics: Ptr = ffi::graphics_instance();
        let shaders: Ptr = ffi::shaders_instance();
        let textures: Ptr = ffi::textures_instance();
        let cam: Ptr = ffi::active_cameras_get();
        {
            let tmp = std::pin::pin!(Storage::<20>::new(None));
            ffi::graphics_set_gl_state(
                graphics,
                tmp.create(|dst| {
                    ffi::get_sky_gl_state(dst);
                }),
            );
        }
        let view_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let view_mat = view_mat_storage.create(|dst| {
            ffi::camera_get_view_matrix(dst, cam);
        });
        let proj_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let proj_mat = proj_mat_storage.create(|dst| {
            ffi::camera_get_proj_matrix(dst, cam);
        });
        let projection_view_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let projection_view_mat = projection_view_mat_storage.create(|dst| {
            ffi::mat4_star(dst, proj_mat, view_mat);
        });
        let k_shader_str_size: i32 = 1024i32;
        let buf_storage = std::pin::pin!(Storage::<2048>::new(None));
        let buf = buf_storage.zeroed();
        let shader_str_storage = std::pin::pin!(Storage::<16>::new(None));
        let shader_str = shader_str_storage.create(|dst| {
            {
                zero_bytes(dst, 16);
                *dst.add(0).cast::<Ptr>() = buf;
                *dst.add(8).cast::<Ptr>() = buf.wrapping_add(1024);
            };
        });
        ffi::format_string(
            *shader_str.cast::<Ptr>(),
            k_shader_str_size,
            c_text(c"envobject #SKY %s"),
            *ffi::global_global_shader_suffix().cast::<Ptr>(),
        );
        if *this.add(SKY_DISPLAYING_YCOCG_SKY).cast::<bool>() {
            // YCOCG_SRGB is ignored when preloading beacuse the use-case is unclear.
            // Perhaps it can be set once? Notice global_shader_suffix should be last for preloading
            ffi::format_string(
                *shader_str.wrapping_add(8).cast::<Ptr>(),
                k_shader_str_size,
                c_text(c"%s #YCOCG_SRGB"),
                *shader_str.cast::<Ptr>(),
            );
            ffi::std_swap(shader_str, shader_str.wrapping_add(8));
        }
        let the_shader: i32 = {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_program(
                shaders,
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, *shader_str.cast::<Ptr>());
                }),
            )
        };
        ffi::shaders_set_program(shaders, the_shader);
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
            ffi::shaders_set_uniform_float(
                shaders,
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"time"));
                }),
                tmp_4.put(ffi::timer_get_render_time(ffi::global_game_timer())),
            );
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_float(
                shaders,
                tmp_5.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"fog_amount"));
                }),
                scenegraph.add(SCENE_GRAPH_FOG_AMOUNT),
            );
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_float(
                shaders,
                tmp_6.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"haze_mult"));
                }),
                scenegraph.add(SCENE_GRAPH_HAZE_MULT),
            );
        }
        {
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_vec3(
                shaders,
                tmp_7.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"ws_light"));
                }),
                scenegraph
                    .add(SCENE_GRAPH_PRIMARY_LIGHT)
                    .add(SCENE_LIGHT_POS),
            );
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_9 = std::pin::pin!(Storage::<16>::new(None));
            ffi::shaders_set_uniform_vec4(
                shaders,
                tmp_8.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"primary_light_color"));
                }),
                tmp_9.create(|dst| {
                    ({
                        let v = view::Components::<3>::load(
                            scenegraph
                                .add(SCENE_GRAPH_PRIMARY_LIGHT)
                                .add(SCENE_LIGHT_COLOR),
                        )
                        .0;
                        view::Components::<4>([
                            v[0],
                            v[1],
                            v[2],
                            *scenegraph
                                .add(SCENE_GRAPH_PRIMARY_LIGHT)
                                .add(SCENE_LIGHT_INTENSITY)
                                .cast::<f32>(),
                        ])
                    })
                    .store(dst);
                }),
            );
        }
        {
            let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_vec3(
                shaders,
                tmp_10.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"tint"));
                }),
                this.add(SKY_SKY_TINT),
            );
        }
        {
            let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_mat4(
                shaders,
                tmp_11.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"projection_view_mat"));
                }),
                ffi::mat4_as_const_float(projection_view_mat),
            );
        }
        {
            let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_13 = std::pin::pin!(Storage::<12>::new(None));
            ffi::shaders_set_uniform_vec3(
                shaders,
                tmp_12.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"cam_pos"));
                }),
                tmp_13.create(|dst| {
                    ffi::camera_get_pos(ffi::active_cameras_get()).store(dst);
                }),
            );
        }
        ffi::textures_bind_texture_2(textures, this.add(SKY_CUBE_MAP_TEXTURE_REF));
        ffi::textures_bind_texture_3(
            textures,
            this.add(SKY_ORIGINAL_SPEC_CUBE_MAP_TEXTURE_REF),
            1i32,
        );
        ffi::textures_bind_texture_3(textures, this.add(SKY_SPEC_CUBE_MAP_TEXTURE_REF), 2i32);
        {
            let shadow_matrix_storage =
                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let shadow_matrix = shadow_matrix_storage.create(|dst| {
                ffi::init_vector_3(dst);
            });
            ffi::vector_resize(shadow_matrix, 4i32 as u64);
            {
                let mut i: i32 = 0i32;
                while i < 4i32 {
                    {
                        {
                            let tmp_14 = std::pin::pin!(Storage::<64>::new(None));
                            ffi::mat4_assign(
                                view::elements::<64>(shadow_matrix).get(i as u64),
                                tmp_14.create(|dst| {
                                    ffi::mat4_star(
                                        dst,
                                        cam.add(CAMERA_BIAS_MATRIX),
                                        array_element::<64>(
                                            graphics.add(GRAPHICS_CASCADE_SHADOW_MAT),
                                            i as isize,
                                        ),
                                    );
                                }),
                            );
                        }
                    }
                    i = i.wrapping_add(1i32);
                }
            }
            let temp_shadow_matrix_storage =
                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let temp_shadow_matrix = temp_shadow_matrix_storage.create(|dst| {
                ffi::init_vector_4(dst, shadow_matrix);
            });
            if *ffi::global_g_simple_shadows().cast::<bool>()
                || !(*ffi::global_g_level_shadows().cast::<bool>())
            {
                {
                    let tmp_15 = std::pin::pin!(Storage::<64>::new(None));
                    ffi::mat4_assign(
                        view::elements::<64>(temp_shadow_matrix).get(3i32 as u64),
                        tmp_15.create(|dst| {
                            ffi::mat4_star(
                                dst,
                                cam.add(CAMERA_BIAS_MATRIX),
                                graphics.add(GRAPHICS_SIMPLE_SHADOW_MAT),
                            );
                        }),
                    );
                }
            }
            {
                let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_mat4_array(
                    shaders,
                    tmp_16.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"shadow_matrix"));
                    }),
                    temp_shadow_matrix,
                );
            }
        }
        if *ffi::global_g_simple_shadows().cast::<bool>()
            || !(*ffi::global_g_level_shadows().cast::<bool>())
        {
            ffi::textures_bind_texture_3(
                ffi::textures_instance(),
                graphics.add(GRAPHICS_STATIC_SHADOW_DEPTH_REF),
                4i32,
            );
        } else {
            ffi::textures_bind_texture_3(
                ffi::textures_instance(),
                graphics.add(GRAPHICS_CASCADE_SHADOW_DEPTH_REF),
                4i32,
            );
        }
        ffi::draw_model_verts(
            this.add(SKY_SKY_BOX_MODEL),
            c_text(c"vertex_attrib"),
            shaders,
            graphics,
            the_shader,
        );
    }
}

// Sky::Dispose
pub(crate) unsafe extern "C" fn sky_dispose(this: Ptr) {
    unsafe {
        ffi::texture_ref_clear(this.add(SKY_CUBE_MAP_TEXTURE_REF));
        ffi::texture_ref_clear(this.add(SKY_SPEC_CUBE_MAP_TEXTURE_REF));
        ffi::texture_ref_clear(this.add(SKY_ORIGINAL_SPEC_CUBE_MAP_TEXTURE_REF));
        ffi::textures_delete_unused_textures(ffi::textures_instance());
        ffi::model_dispose(this.add(SKY_SKY_DOME_MODEL));
        ffi::model_dispose(this.add(SKY_SKY_LAND_MODEL));
        ffi::model_dispose(this.add(SKY_SKY_BOX_MODEL));
        ffi::model_dispose(this.add(SKY_HORIZON_MODEL));
    }
}

// Sky::Reload
pub(crate) unsafe extern "C" fn sky_reload(this: Ptr) {
    unsafe {
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        ffi::find_image_path(
            view::characters(this.add(SKY_DOME_TEXTURE_NAME)).first,
            abs_path,
            2048i32,
            (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
        );
        let check_modified: i64 = ffi::get_date_modified_int64(abs_path);
        if (check_modified != (1i32.wrapping_neg() as i64))
            && (check_modified > *this.add(SKY_MODIFIED).cast::<i64>())
        {
            *this.add(SKY_LIVE_UPDATED).cast::<bool>() = true;
            ffi::sky_queue_load_resources(this);
        }
    }
}

// Sky::LightingChanged
pub(crate) unsafe extern "C" fn sky_lighting_changed(this: Ptr, terrain_exists: bool) {
    unsafe {
        if *this.add(SKY_MODIFIED).cast::<i64>() != (1i32.wrapping_neg() as i64) {
            *this.add(SKY_LIVE_UPDATED).cast::<bool>() = true;
            *this.add(SKY_CACHED).cast::<bool>() = false;
            *this.add(SKY_LIGHTING_CHANGED).cast::<bool>() = true;
            ffi::sky_queue_load_resources(this);
            ffi::sky_bake_first_pass(this);
            if !terrain_exists {
                ffi::sky_bake_second_pass(this, NULL);
            }
        }
    }
}

// Sky::QueueLoadResources
pub(crate) unsafe extern "C" fn sky_queue_load_resources(this: Ptr) {
    unsafe {
        *this.add(SKY_LOAD_RESOURCES_QUEUED).cast::<bool>() = true;
    }
}

// Sky::LoadResources
pub(crate) unsafe extern "C" fn sky_load_resources(this: Ptr) {
    unsafe {
        ffi::sky_dispose(this);
        let _p451 = crate::graphics::frame_timers::gpu_zone(c"Sky::LoadResources");
        // Scale down skybox if using low-res textures
        let mut sky_box_res: i32 =
            512i32.wrapping_div(ffi::graphics_config_texture_reduction_factor(
                ffi::graphics_instance().add(GRAPHICS_CONFIG),
            ));
        sky_box_res = crate::math::scalar::maximum::<i32>(
            ({
                static CONSTANT: i32 = 128i32;
                (&raw const CONSTANT).cast_mut().cast::<u8>()
            })
            .cast::<i32>()
            .read(),
            sky_box_res,
        );
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        ffi::find_image_path(
            view::characters(this.add(SKY_DOME_TEXTURE_NAME)).first,
            abs_path,
            2048i32,
            (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
        );
        let src_modified: i64 = ffi::get_date_modified_int64(abs_path);
        let mut cache_modified: i64 = src_modified;
        let mut curr_modified: i64 = 0i64;
        let path_storage = std::pin::pin!(Storage::<64>::new({
            unsafe extern "C" fn destroy_values(base: Ptr) {
                for i in (0..2).rev() {
                    unsafe { ffi::drop_basic_string(base.add(i * 32)) }
                }
            }
            Some(destroy_values)
        }));
        let path = path_storage.create(|dst| ffi::init_array_basic_string(dst));
        {
            let mut i: i32 = 0i32;
            while i < 2i32 {
                {
                    {
                        match i {
                            0i32 => {
                                let tmp = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::basic_string_assign(
                                    array_element::<32>(path, i as isize),
                                    tmp_3.create(|dst| {
                                        ffi::std_add_3(
                                            dst,
                                            tmp_2.create(|dst| {
                                                ffi::std_add_2(
                                                    dst,
                                                    tmp.create(|dst| {
                                                        ffi::std_add(
                                                            dst,
                                                            this.add(SKY_DOME_TEXTURE_NAME),
                                                            c_text(c"_"),
                                                        );
                                                    }),
                                                    this.add(SKY_LEVEL_NAME),
                                                );
                                            }),
                                            c_text(c"_cube.dds"),
                                        );
                                    }),
                                );
                            }
                            1i32 => {
                                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::basic_string_assign(
                                    array_element::<32>(path, i as isize),
                                    tmp_6.create(|dst| {
                                        ffi::std_add_3(
                                            dst,
                                            tmp_5.create(|dst| {
                                                ffi::std_add_2(
                                                    dst,
                                                    tmp_4.create(|dst| {
                                                        ffi::std_add(
                                                            dst,
                                                            this.add(SKY_DOME_TEXTURE_NAME),
                                                            c_text(c"_"),
                                                        );
                                                    }),
                                                    this.add(SKY_LEVEL_NAME),
                                                );
                                            }),
                                            c_text(c"_cube_blur.dds"),
                                        );
                                    }),
                                );
                            }
                            _ => {}
                        }
                    }
                    // Pick most recently modified cubemap from install dir or user write dir
                    ffi::find_file_path(
                        view::characters(array_element::<32>(path, i as isize)).first,
                        abs_path,
                        2048i32,
                        (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
                        false,
                    );
                    curr_modified = ffi::get_date_modified_int64(abs_path);
                    ffi::find_file_path(
                        view::characters(array_element::<32>(path, i as isize)).first,
                        abs_path,
                        2048i32,
                        (K_WRITE_DIR as i32) | (K_MOD_WRITE_DIRS as i32),
                        false,
                    );
                    let write_modified: i64 = ffi::get_date_modified_int64(abs_path);
                    if (curr_modified == (1i32.wrapping_neg() as i64))
                        || (write_modified > curr_modified)
                    {
                        curr_modified = write_modified;
                    }
                    cache_modified =
                        crate::math::scalar::minimum::<i64>(cache_modified, curr_modified);
                    if curr_modified == (1i32.wrapping_neg() as i64) {}
                }
                i = i.wrapping_add(1i32);
            }
        }
        *this.add(SKY_MODIFIED).cast::<i64>() = src_modified;
        *this.add(SKY_CACHED).cast::<bool>() = false;
        {
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::model_load_obj(
                this.add(SKY_SKY_BOX_MODEL),
                tmp_7.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Data/Models/skybox.obj"));
                }),
            );
        }
        // Allocate resources for skybox creation and blurring
        if !(*this.add(SKY_CACHED).cast::<bool>()) {
            if view::elements::<4>(this.add(SKY_SKY_DOME_MODEL).add(MODEL_VERTICES)).is_empty() {
                {
                    let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::model_load_obj(
                        this.add(SKY_SKY_DOME_MODEL),
                        tmp_8.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"Data/Models/skydome.obj"));
                        }),
                    );
                }
                {
                    let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::model_load_obj(
                        this.add(SKY_SKY_LAND_MODEL),
                        tmp_9.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"Data/Models/skyland.obj"));
                        }),
                    );
                }
                {
                    let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::model_load_obj(
                        this.add(SKY_HORIZON_MODEL),
                        tmp_10.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"Data/Models/horizonband.obj"));
                        }),
                    );
                }
            }
            ffi::textures_set_wrap(ffi::textures_instance(), 10497i32 as u32, 33071i32 as u32);
            ffi::textures_set_filters(ffi::textures_instance(), 9729i32 as u32, 9729i32 as u32);
            {
                let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_12 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                ffi::asset_ref_assign(
                    this.add(SKY_SKY_TEXTURE_REF),
                    tmp_12.create(|dst| {
                        ffi::asset_manager_load_sync(
                            dst,
                            ffi::engine_get_asset_manager(ffi::engine_instance()),
                            tmp_11.create(|dst| {
                                ffi::init_basic_string(
                                    dst,
                                    view::characters(this.add(SKY_DOME_TEXTURE_NAME)).first,
                                );
                            }),
                            ((((PX_NOCONVERT as i32) | (PX_SRGB as i32)) | (PX_NOMIPMAP as i32))
                                | (PX_NOREDUCE as i32)) as u32,
                            0i32 as u32,
                        );
                    }),
                );
            }
            {
                let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_14 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                ffi::asset_ref_assign(
                    this.add(SKY_HORIZON_TEXTURE_REF),
                    tmp_14.create(|dst| {
                        ffi::asset_manager_load_sync(
                            dst,
                            ffi::engine_get_asset_manager(ffi::engine_instance()),
                            tmp_13.create(|dst| {
                                ffi::init_basic_string(
                                    dst,
                                    c_text(c"Data/Textures/skies/horizonband_nocompress.tga"),
                                );
                            }),
                            PX_SRGB,
                            0i32 as u32,
                        );
                    }),
                );
            }
            ffi::textures_set_wrap_2(ffi::textures_instance(), 10497i32 as u32);
            ffi::textures_set_filters(ffi::textures_instance(), 9987i32 as u32, 9729i32 as u32);
            {
                let tmp_15 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::texture_ref_assign(
                    this.add(SKY_CUBE_MAP_TEXTURE_REF),
                    tmp_15.create(|dst| {
                        ffi::textures_make_cubemap_texture(
                            dst,
                            ffi::textures_instance(),
                            sky_box_res,
                            sky_box_res,
                            34842i32,
                            6408i32,
                            MIPMAPS,
                        );
                    }),
                );
            }
            ffi::textures_set_texture_name(
                ffi::textures_instance(),
                this.add(SKY_CUBE_MAP_TEXTURE_REF),
                c_text(c"Sky Cubemap"),
            );
            {
                let tmp_16 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::texture_ref_assign(
                    this.add(SKY_SPEC_CUBE_MAP_TEXTURE_REF),
                    tmp_16.create(|dst| {
                        ffi::textures_make_cubemap_texture(
                            dst,
                            ffi::textures_instance(),
                            128i32,
                            128i32,
                            6408i32,
                            6408i32,
                            MIPMAPS,
                        );
                    }),
                );
            }
            ffi::textures_set_texture_name(
                ffi::textures_instance(),
                this.add(SKY_SPEC_CUBE_MAP_TEXTURE_REF),
                c_text(c"Sky Spec Cubemap"),
            );
            ffi::texture_ref_assign(
                this.add(SKY_ORIGINAL_SPEC_CUBE_MAP_TEXTURE_REF),
                this.add(SKY_SPEC_CUBE_MAP_TEXTURE_REF),
            );
        }
    }
}

// Sky::BakeFirstPass
pub(crate) unsafe extern "C" fn sky_bake_first_pass(this: Ptr) {
    unsafe {
        if *this.add(SKY_LOAD_RESOURCES_QUEUED).cast::<bool>() {
            ffi::sky_load_resources(this);
            *this.add(SKY_LOAD_RESOURCES_QUEUED).cast::<bool>() = false;
        }
        if !(*this.add(SKY_CACHED).cast::<bool>()) {
            *this.add(SKY_DISPLAYING_YCOCG_SKY).cast::<bool>() = false;
            ffi::sky_render_cube_map(this, 0i32, NULL);
            {
                let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                let tmp_2 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::anonymous_namespace_process_cube_map(
                    tmp.create(|dst| {
                        ffi::init_texture_ref(dst, this.add(SKY_CUBE_MAP_TEXTURE_REF));
                    }),
                    tmp_2.create(|dst| {
                        ffi::init_texture_ref(dst, this.add(SKY_SPEC_CUBE_MAP_TEXTURE_REF));
                    }),
                );
            }
        }
    }
}

// Sky::BakeSecondPass
pub(crate) unsafe extern "C" fn sky_bake_second_pass(this: Ptr, land_texture_ref: Ptr) {
    unsafe {
        if !(*this.add(SKY_CACHED).cast::<bool>()) {
            ffi::sky_render_cube_map(this, DRAW_LAND as i32, land_texture_ref);
            {
                let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                let tmp_2 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::anonymous_namespace_process_cube_map(
                    tmp.create(|dst| {
                        ffi::init_texture_ref(dst, this.add(SKY_CUBE_MAP_TEXTURE_REF));
                    }),
                    tmp_2.create(|dst| {
                        ffi::init_texture_ref(dst, this.add(SKY_SPEC_CUBE_MAP_TEXTURE_REF));
                    }),
                );
            }
            ffi::sky_render_cube_map(
                this,
                (DRAW_LAND as i32) | (DRAW_HORIZON as i32),
                land_texture_ref,
            );
            {
                let tmp_3 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                let tmp_4 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::anonymous_namespace_process_cube_map(
                    tmp_3.create(|dst| {
                        ffi::init_texture_ref(dst, this.add(SKY_CUBE_MAP_TEXTURE_REF));
                    }),
                    tmp_4.create(|dst| {
                        ffi::init_texture_ref(dst, this.add(SKY_SPEC_CUBE_MAP_TEXTURE_REF));
                    }),
                );
            }
            if !(*this.add(SKY_LIGHTING_CHANGED).cast::<bool>()) {
                ffi::asset_ref_clear(this.add(SKY_HORIZON_TEXTURE_REF));
                ffi::asset_ref_clear(this.add(SKY_SKY_TEXTURE_REF));
                ffi::model_dispose(this.add(SKY_SKY_DOME_MODEL));
                ffi::model_dispose(this.add(SKY_SKY_LAND_MODEL));
                ffi::model_dispose(this.add(SKY_HORIZON_MODEL));
            }
            *this.add(SKY_DISPLAYING_YCOCG_SKY).cast::<bool>() = false;
            ffi::textures_delete_unused_textures(ffi::textures_instance());
            *this.add(SKY_LIGHTING_CHANGED).cast::<bool>() = false;
        }
        *this.add(SKY_LIVE_UPDATED).cast::<bool>() = false;
    }
}

// Sky::Sky
pub(crate) unsafe fn initialize_sky_sky(this: Ptr) {
    unsafe {
        ffi::init_texture_ref_2(this.add(SKY_CUBE_MAP_TEXTURE_REF));
        ffi::init_texture_ref_2(this.add(SKY_SPEC_CUBE_MAP_TEXTURE_REF));
        ffi::init_texture_ref_2(this.add(SKY_ORIGINAL_SPEC_CUBE_MAP_TEXTURE_REF));
        *this.add(SKY_SIMPLE_TEX_3D_FLIPPED).cast::<Ptr>() = c_text(c"simple_tex_3d #FLIPPED");
        *this.add(SKY_FOG).cast::<Ptr>() = c_text(c"fog");
        *this.add(SKY_SHADER).cast::<Ptr>() = c_text(c"envobject #SKY");
        *this.add(SKY_LIGHTING_CHANGED).cast::<bool>() = false;
        *this.add(SKY_MODIFIED).cast::<i64>() = 1i32.wrapping_neg() as i64;
        ffi::init_asset_ref(this.add(SKY_SKY_TEXTURE_REF));
        ffi::init_asset_ref(this.add(SKY_HORIZON_TEXTURE_REF));
        ffi::init_model(this.add(SKY_SKY_DOME_MODEL));
        ffi::init_model(this.add(SKY_SKY_LAND_MODEL));
        ffi::init_model(this.add(SKY_SKY_BOX_MODEL));
        ffi::init_model(this.add(SKY_HORIZON_MODEL));
        ffi::init_basic_string_2(this.add(SKY_DOME_TEXTURE_NAME));
        ffi::init_basic_string_2(this.add(SKY_LEVEL_NAME));
        *this.add(SKY_SKY_ROTATION).cast::<f32>() = 0.0f32;
        (view::Components::<3>::splat(1.0f32)).store(this.add(SKY_SKY_TINT));
        (view::Components::<3>::splat(1.0f32)).store(this.add(SKY_SKY_BASE_TINT));
        *this.add(SKY_LIVE_UPDATED).cast::<bool>() = false;
    }
}

// Sky::GetShaderNames
pub(crate) unsafe extern "C" fn sky_get_shader_names(this: Ptr, shader_names: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(ffi::map_at(
                shader_names,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, *this.add(SKY_SIMPLE_TEX_3D_FLIPPED).cast::<Ptr>());
                }),
            ))
            .cast::<i32>() = 0i32;
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(ffi::map_at(
                shader_names,
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, *this.add(SKY_FOG).cast::<Ptr>());
                }),
            ))
            .cast::<i32>() = 0i32;
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(ffi::map_at(
                shader_names,
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, *this.add(SKY_SHADER).cast::<Ptr>());
                }),
            ))
            .cast::<i32>() = K_FULL_DRAW as i32;
        }
    }
}

// Sky::SetSpecularCubeMapTexture
pub(crate) unsafe extern "C" fn sky_set_specular_cube_map_texture(
    this: Ptr,
    new_spec_cube_map_texture_ref: Ptr,
) {
    unsafe {
        ffi::texture_ref_assign(
            this.add(SKY_SPEC_CUBE_MAP_TEXTURE_REF),
            new_spec_cube_map_texture_ref,
        );
    }
}

// Sky::GetSpecularCubeMapTexture
pub(crate) unsafe extern "C" fn sky_get_specular_cube_map_texture(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::init_texture_ref(output, this.add(SKY_SPEC_CUBE_MAP_TEXTURE_REF));
        output
    }
}

pub(crate) unsafe extern "C" fn delete_sky(sky: Ptr) {
    if sky.is_null() {
        return;
    }
    unsafe {
        for slot in [SKY_LEVEL_NAME, SKY_DOME_TEXTURE_NAME] {
            crate::text::destroy(sky.add(slot));
        }
        for slot in [
            SKY_HORIZON_MODEL,
            SKY_SKY_BOX_MODEL,
            SKY_SKY_LAND_MODEL,
            SKY_SKY_DOME_MODEL,
        ] {
            super::model::destroy_model_model(sky.add(slot));
        }
        for slot in [SKY_HORIZON_TEXTURE_REF, SKY_SKY_TEXTURE_REF] {
            crate::asset::assetref::release(sky.add(slot));
        }
        for slot in [
            SKY_ORIGINAL_SPEC_CUBE_MAP_TEXTURE_REF,
            SKY_SPEC_CUBE_MAP_TEXTURE_REF,
            SKY_CUBE_MAP_TEXTURE_REF,
        ] {
            super::textureref::destroy_texture_ref_texture_ref(sky.add(slot));
        }
        crate::view::allocations::delete_scalar::<3008>(sky);
    }
}
