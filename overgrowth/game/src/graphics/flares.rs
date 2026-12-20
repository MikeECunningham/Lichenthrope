//! Graphics/flares from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: flares.cpp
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
#[path = "bindings/flares.rs"]
mod ffi;
use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};

const FLARES_FLARES: usize = 8;
const FLARES_VERT_VBO: usize = 32;
const FLARES_INDEX_VBO: usize = 52;
const FLARES_ANIMATION: usize = 72;
const FLARES_GL_STATE: usize = 84;
const FLARES_SHADER: usize = 112;
const FLARES_FLARE_TEXTURE_MATTE: usize = 120;
const FLARES_FLARE_TEXTURE_STREAKS: usize = 136;
const FLARES_FLARE_TEXTURE_BLUR1: usize = 152;
const FLARES_FLARE_TEXTURE_BLUR2: usize = 168;
const FLARES_FLARE_TEXTURE_COLOR: usize = 184;
const FLARES_OLD_ANGLE: usize = 76;
const FLARES_NEW_ANGLE: usize = 80;
const GL_STATE_BLEND: usize = 2;
const GL_STATE_CULL_FACE: usize = 1;
const GL_STATE_DEPTH_WRITE: usize = 3;
const FLARES_SHADER_ID: usize = 104;
const GRAPHICS_SCENE_DIMS: usize = 1440;
const GRAPHICS_RENDER_DIMS: usize = 1756;
const FLARE_TEX_OPAC: usize = 80;
const FLARE_VISIBLE: usize = 60;
const FLARE_SLOW_VISIBLE: usize = 64;
const FLARE_DISTANT: usize = 56;
const FLARE_POSITION: usize = 24;
const GRAPHICS_CONFIG: usize = 100;
const FLARE_OLD_POSITION: usize = 36;
const FLARE_SIZE_MULT: usize = 92;
const GRAPHICS_HDR_WHITE_POINT: usize = 988;
const FLARE_BRIGHTNESS: usize = 48;
const FLARE_COLOR: usize = 68;
const FLARE_QUERY: usize = 0;
const OCC_QUERY_CREATED: usize = 1;
const OCC_QUERY_ID: usize = 4;
const OCC_QUERY_STARTED: usize = 0;
const FLARE_VISIBLE_MULT: usize = 96;
const GRAPHICS_VIEWPORT_DIM: usize = 1088;
const SHADERS_BOUND_PROGRAM: usize = 48;
const FLARE_DIFFUSE: usize = 52;
const PX_SRGB: u32 = 1u32;
const K_OCCLUSION_QUERY: u32 = 0u32;
const K_VBO_STATIC: u32 = 4u32;
const K_VBO_FLOAT: u32 = 2u32;
const K_VBO_ELEMENT: u32 = 1u32;
const K_SHARP: u32 = 1u32;

// Flares::Flares
pub(crate) unsafe extern "C" fn initialize_flares_flares(this: Ptr) {
    unsafe {
        ffi::init_vector(this.add(FLARES_FLARES));
        ffi::init_vbo_container(this.add(FLARES_VERT_VBO));
        ffi::init_vbo_container(this.add(FLARES_INDEX_VBO));
        *this.add(FLARES_ANIMATION).cast::<f32>() = 0.0f32;
        ffi::init_gl_state(this.add(FLARES_GL_STATE));
        *this.add(FLARES_SHADER).cast::<Ptr>() = c_text(c"flare");
        ffi::init_asset_ref(this.add(FLARES_FLARE_TEXTURE_MATTE));
        ffi::init_asset_ref(this.add(FLARES_FLARE_TEXTURE_STREAKS));
        ffi::init_asset_ref(this.add(FLARES_FLARE_TEXTURE_BLUR1));
        ffi::init_asset_ref(this.add(FLARES_FLARE_TEXTURE_BLUR2));
        ffi::init_asset_ref(this.add(FLARES_FLARE_TEXTURE_COLOR));
        *this.add(FLARES_OLD_ANGLE).cast::<f32>() = 0.0f32;
        *this.add(FLARES_NEW_ANGLE).cast::<f32>() = 90.0f32;
        *this.add(FLARES_GL_STATE).add(GL_STATE_BLEND).cast::<bool>() = true;
        *this
            .add(FLARES_GL_STATE)
            .add(GL_STATE_CULL_FACE)
            .cast::<bool>() = false;
        *this
            .add(FLARES_GL_STATE)
            .add(GL_STATE_DEPTH_WRITE)
            .cast::<bool>() = false;
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this.add(FLARES_SHADER_ID).cast::<i32>() = ffi::shaders_return_program(
                ffi::shaders_instance(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, *this.add(FLARES_SHADER).cast::<Ptr>());
                }),
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            ffi::asset_ref_assign(
                this.add(FLARES_FLARE_TEXTURE_MATTE),
                tmp_3.create(|dst| {
                    ffi::asset_manager_load_sync(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        tmp_2.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"Data/Textures/eyeflarematte.tga"));
                        }),
                        PX_SRGB,
                        0i32 as u32,
                    );
                }),
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_5 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            ffi::asset_ref_assign(
                this.add(FLARES_FLARE_TEXTURE_STREAKS),
                tmp_5.create(|dst| {
                    ffi::asset_manager_load_sync(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        tmp_4.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                c_text(c"Data/Textures/eyeflarestreaks_nocompress.tga"),
                            );
                        }),
                        PX_SRGB,
                        0i32 as u32,
                    );
                }),
            );
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_7 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            ffi::asset_ref_assign(
                this.add(FLARES_FLARE_TEXTURE_BLUR1),
                tmp_7.create(|dst| {
                    ffi::asset_manager_load_sync(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        tmp_6.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                c_text(c"Data/Textures/eyeflarestreaksblur1_nocompress.tga"),
                            );
                        }),
                        PX_SRGB,
                        0i32 as u32,
                    );
                }),
            );
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_9 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            ffi::asset_ref_assign(
                this.add(FLARES_FLARE_TEXTURE_BLUR2),
                tmp_9.create(|dst| {
                    ffi::asset_manager_load_sync(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        tmp_8.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                c_text(c"Data/Textures/eyeflarestreaksblur2_nocompress.tga"),
                            );
                        }),
                        PX_SRGB,
                        0i32 as u32,
                    );
                }),
            );
        }
        {
            let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_11 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            ffi::asset_ref_assign(
                this.add(FLARES_FLARE_TEXTURE_COLOR),
                tmp_11.create(|dst| {
                    ffi::asset_manager_load_sync(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        tmp_10.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                c_text(c"Data/Textures/eyeflarecolor_nocompress.tga"),
                            );
                        }),
                        PX_SRGB,
                        0i32 as u32,
                    );
                }),
            );
        }
    }
}

// Flares::~Flares
pub(crate) unsafe extern "C" fn destroy_flares_flares(this: Ptr) {
    unsafe {
        ffi::flares_cleanup_flares(this);
        for slot in [
            FLARES_FLARE_TEXTURE_COLOR,
            FLARES_FLARE_TEXTURE_BLUR2,
            FLARES_FLARE_TEXTURE_BLUR1,
            FLARES_FLARE_TEXTURE_STREAKS,
            FLARES_FLARE_TEXTURE_MATTE,
        ] {
            crate::asset::assetref::release(this.add(slot));
        }
        super::vbocontainer::destroy_vbo_container_vbo_container(this.add(FLARES_INDEX_VBO));
        super::vbocontainer::destroy_vbo_container_vbo_container(this.add(FLARES_VERT_VBO));
        crate::view::records::WIDE.free(this.add(FLARES_FLARES));
    }
}

unsafe fn new_flare() -> Ptr {
    unsafe { crate::view::allocations::new_scalar::<104>() }
}
unsafe fn delete_flare(p: Ptr) {
    if !p.is_null() {
        unsafe {
            crate::view::records::geometry::OCC_QUERY.free(p);
            crate::view::allocations::delete_scalar::<104>(p);
        }
    }
}

// SceneToOutput

// Overgrowth Online (DLSS): the post effects' pixels per scene pixel (1 without an upscaler)
pub(crate) unsafe extern "C" fn scene_to_output(axis: i32) -> f32 {
    unsafe {
        let graphics: Ptr = ffi::graphics_instance();
        if *(array_element::<4>(graphics.add(GRAPHICS_SCENE_DIMS), axis as isize)).cast::<i32>()
            > 0i32
        {
            (*(array_element::<4>(graphics.add(GRAPHICS_RENDER_DIMS), axis as isize)).cast::<i32>()
                as f32)
                / (*(array_element::<4>(graphics.add(GRAPHICS_SCENE_DIMS), axis as isize))
                    .cast::<i32>() as f32)
        } else {
            1.0f32
        }
    }
}

// DrawQuad
pub(crate) unsafe extern "C" fn draw_quad() {
    unsafe {
        ffi::graphics_draw_elements(
            ffi::graphics_instance(),
            4i32 as u32,
            6i32 as u32,
            5125i32 as u32,
            NULL,
        );
    }
}

// Flares::DrawFlare
pub(crate) unsafe extern "C" fn flares_draw_flare(this: Ptr, which: i32) {
    unsafe {
        let flare: Ptr =
            *(view::elements::<8>(this.add(FLARES_FLARES)).get(which as u64)).cast::<Ptr>();
        if ((*flare.add(FLARE_TEX_OPAC).cast::<f32>() <= 0.0f32)
            && (*flare.add(FLARE_TEX_OPAC).wrapping_add(4).cast::<f32>() <= 0.0f32))
            && (*flare.add(FLARE_TEX_OPAC).wrapping_add(8).cast::<f32>() <= 0.0f32)
        {
            return;
        }
        if (*flare.add(FLARE_VISIBLE).cast::<f32>() == 0.0f32)
            && (*flare.add(FLARE_SLOW_VISIBLE).cast::<f32>() == 0.0f32)
        {
            return;
        }
        let graphics: Ptr = ffi::graphics_instance();
        let textures: Ptr = ffi::textures_instance();
        let shaders: Ptr = ffi::shaders_instance();
        let cam: Ptr = ffi::active_cameras_get();
        let cam_to_flare_storage = std::pin::pin!(Storage::<12>::new(None));
        let cam_to_flare = cam_to_flare_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let cam_pos_storage = std::pin::pin!(Storage::<12>::new(None));
        let cam_pos = cam_pos_storage.create(|dst| {
            ffi::camera_get_pos(cam).store(dst);
        });
        if *flare.add(FLARE_DISTANT).cast::<bool>() {
            view::Components::<3>::load(flare.add(FLARE_POSITION)).store(cam_to_flare);
        } else {
            {
                let tmp = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp.create(|dst| {
                    view::Components::<3>::load(flare.add(FLARE_POSITION))
                        .sub(view::Components::<3>::load(cam_pos))
                        .store(dst);
                }))
                .store(cam_to_flare);
            }
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_2.create(|dst| {
                ffi::normalize(dst, cam_to_flare);
            }))
            .store(cam_to_flare);
        }
        let dot_prod: f32 = view::Components::<3>::load(cam_to_flare)
            .dot(view::Components::<3>::load(ffi::camera_get_facing(cam)));
        if dot_prod < 0.0f32 {
            return;
        }
        let zoom: f32 =
            (ffi::graphics_config_screen_height(graphics.add(GRAPHICS_CONFIG)) as f32) / 1100.0f32;
        let model_view_storage = std::pin::pin!(Storage::<64>::new(None));
        let model_view = model_view_storage.create(|dst| {
            ffi::init_tmat4x4(dst);
        });
        let flare_pos_storage = std::pin::pin!(Storage::<12>::new(None));
        let flare_pos = flare_pos_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let interp_pos_storage = std::pin::pin!(Storage::<12>::new(None));
        let interp_pos = {
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            interp_pos_storage.create(|dst| {
                ffi::mix(
                    dst,
                    tmp_3.create(|dst| {
                        copy_bytes(flare.add(FLARE_OLD_POSITION), dst, 12);
                    }),
                    tmp_4.create(|dst| {
                        copy_bytes(flare.add(FLARE_POSITION), dst, 12);
                    }),
                    ffi::timer_get_interp_weight(ffi::global_game_timer()),
                );
            })
        };
        if *flare.add(FLARE_DISTANT).cast::<bool>() {
            {
                let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp_5.create(|dst| {
                    view::Components::<3>::load(interp_pos)
                        .add(view::Components::<3>::load(cam_pos))
                        .store(dst);
                }))
                .store(flare_pos);
            }
        } else {
            view::Components::<3>::load(interp_pos).store(flare_pos);
        }
        let projected_storage = std::pin::pin!(Storage::<12>::new(None));
        let projected = projected_storage.create(|dst| {
            ffi::camera_project_point(cam, flare_pos).store(dst);
        });
        let size: f32 = (512_f32 * zoom) * *flare.add(FLARE_SIZE_MULT).cast::<f32>();
        {
            let tmp_6 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_8 = std::pin::pin!(Storage::<64>::new(None));
            ffi::tmat4x4_assign(
                model_view,
                tmp_8.create(|dst| {
                    ffi::glm_translate(
                        dst,
                        model_view,
                        tmp_7.create(|dst| {
                            ffi::init_tvec3(
                                dst,
                                projected.wrapping_offset((0i32 as isize).wrapping_mul(4)),
                                projected.wrapping_offset((1i32 as isize).wrapping_mul(4)),
                                tmp_6.put(0.0f32),
                            );
                        }),
                    );
                }),
            );
        }
        // Draw flare itself
        let model_view2_storage = std::pin::pin!(Storage::<64>::new(None));
        let model_view2 = {
            let tmp_9 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_10 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_11 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_12 = std::pin::pin!(Storage::<12>::new(None));
            model_view2_storage.create(|dst| {
                ffi::glm_scale(
                    dst,
                    model_view,
                    tmp_12.create(|dst| {
                        ffi::init_tvec3(
                            dst,
                            tmp_9.put(size * 0.5f32),
                            tmp_10.put(size * 0.5f32),
                            tmp_11.put(1.0f32),
                        );
                    }),
                );
            })
        };
        {
            let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_mat4(
                shaders,
                tmp_13.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"modelview_mat"));
                }),
                model_view2,
            );
        }
        let mut color_alpha: f32 = 0.0f32;
        let mut total_opac: f32 = *flare.add(FLARE_TEX_OPAC).cast::<f32>()
            + *flare.add(FLARE_TEX_OPAC).wrapping_add(4).cast::<f32>();
        {
            total_opac = crate::math::scalar::maximum::<f32>(
                0.0f32,
                crate::math::scalar::minimum::<f32>(1.0f32, total_opac),
            );
        }
        let mult: f32 = ffi::powf(
            *ffi::graphics_instance()
                .add(GRAPHICS_HDR_WHITE_POINT)
                .cast::<f32>(),
            2.2_f32,
        );
        if total_opac > 0.0f32 {
            let base_alpha: f32 = {
                *flare.add(FLARE_SLOW_VISIBLE).cast::<f32>()
                    + crate::math::scalar::maximum::<f32>(
                        0.0f32,
                        *flare.add(FLARE_SLOW_VISIBLE).cast::<f32>()
                            - *flare.add(FLARE_VISIBLE).cast::<f32>(),
                    )
            };
            color_alpha = (base_alpha * *flare.add(FLARE_BRIGHTNESS).cast::<f32>()) * total_opac;
            {
                let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_19 = std::pin::pin!(Storage::<16>::new(None));
                ffi::shaders_set_uniform_vec4(
                    shaders,
                    tmp_18.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"color"));
                    }),
                    tmp_19.create(|dst| {
                        ({
                            let v = view::Components::<3>::load(flare.add(FLARE_COLOR)).0;
                            view::Components::<4>([
                                v[0],
                                v[1],
                                v[2],
                                ((color_alpha * 0.5f32) * mult),
                            ])
                        })
                        .store(dst);
                    }),
                );
            }
            ffi::graphics_set_blend_func(graphics, 770i32, 771i32);
            {
                let tmp_20 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::textures_bind_texture(
                    textures,
                    tmp_20.create(|dst| {
                        ffi::texture_asset_get_texture_ref(
                            dst,
                            ffi::asset_ref_get(this.add(FLARES_FLARE_TEXTURE_MATTE)),
                        );
                    }),
                );
            }
            ffi::draw_quad();
        }
        ffi::graphics_set_blend_func(graphics, 770i32, 1i32);
        let texref_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let texref = texref_storage.create(|dst| {
            ffi::init_asset_ref(dst);
        });
        {
            let mut i: i32 = 0i32;
            while i < 3i32 {
                {
                    {
                        match i {
                            0i32 => {
                                ffi::asset_ref_assign(
                                    texref,
                                    this.add(FLARES_FLARE_TEXTURE_STREAKS),
                                );
                            }
                            1i32 => {
                                ffi::asset_ref_assign(texref, this.add(FLARES_FLARE_TEXTURE_BLUR1));
                            }
                            2i32 => {
                                ffi::asset_ref_assign(texref, this.add(FLARES_FLARE_TEXTURE_BLUR2));
                            }
                            _ => {}
                        }
                    }
                    let opac_mult: f32 =
                        *(array_element::<4>(flare.add(FLARE_TEX_OPAC), i as isize)).cast::<f32>();
                    {
                        let tmp_21 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                        ffi::textures_bind_texture(
                            textures,
                            tmp_21.create(|dst| {
                                ffi::texture_asset_get_texture_ref(dst, ffi::asset_ref_get(texref));
                            }),
                        );
                    }
                    let mut color_alpha_2: f32 = (((1.0f32
                        - *this.add(FLARES_ANIMATION).cast::<f32>())
                        * *flare.add(FLARE_VISIBLE).cast::<f32>())
                        * *flare.add(FLARE_BRIGHTNESS).cast::<f32>())
                        * opac_mult;
                    {
                        let tmp_22 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_23 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::shaders_set_uniform_vec4(
                            shaders,
                            tmp_22.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"color"));
                            }),
                            tmp_23.create(|dst| {
                                ({
                                    let v = view::Components::<3>::load(flare.add(FLARE_COLOR)).0;
                                    view::Components::<4>([
                                        v[0],
                                        v[1],
                                        v[2],
                                        (color_alpha_2 * mult),
                                    ])
                                })
                                .store(dst);
                            }),
                        );
                    }
                    let scaled_model_view_storage = std::pin::pin!(Storage::<64>::new(None));
                    let scaled_model_view = {
                        let tmp_24 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_25 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_26 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_27 = std::pin::pin!(Storage::<12>::new(None));
                        scaled_model_view_storage.create(|dst| {
                            ffi::glm_scale(
                                dst,
                                model_view2,
                                tmp_27.create(|dst| {
                                    ffi::init_tvec3(
                                        dst,
                                        tmp_24.put(
                                            1.0f32
                                                + (*this.add(FLARES_ANIMATION).cast::<f32>()
                                                    * *ffi::global_flare_grow().cast::<f32>()),
                                        ),
                                        tmp_25.put(
                                            1.0f32
                                                + (*this.add(FLARES_ANIMATION).cast::<f32>()
                                                    * *ffi::global_flare_grow().cast::<f32>()),
                                        ),
                                        tmp_26.put(1.0f32),
                                    );
                                }),
                            );
                        })
                    };
                    {
                        let tmp_28 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_29 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_30 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_31 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_32 = std::pin::pin!(Storage::<64>::new(None));
                        ffi::tmat4x4_assign(
                            scaled_model_view,
                            tmp_32.create(|dst| {
                                ffi::glm_rotate(
                                    dst,
                                    scaled_model_view,
                                    this.add(FLARES_OLD_ANGLE),
                                    tmp_31.create(|dst| {
                                        ffi::init_tvec3(
                                            dst,
                                            tmp_28.put(0.0f32),
                                            tmp_29.put(0.0f32),
                                            tmp_30.put(1.0f32),
                                        );
                                    }),
                                );
                            }),
                        );
                    }
                    {
                        let tmp_33 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_mat4(
                            shaders,
                            tmp_33.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"modelview_mat"));
                            }),
                            scaled_model_view,
                        );
                    }
                    ffi::draw_quad();
                    color_alpha_2 = ((*this.add(FLARES_ANIMATION).cast::<f32>()
                        * *flare.add(FLARE_VISIBLE).cast::<f32>())
                        * *flare.add(FLARE_BRIGHTNESS).cast::<f32>())
                        * opac_mult;
                    {
                        let tmp_34 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_35 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::shaders_set_uniform_vec4(
                            shaders,
                            tmp_34.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"color"));
                            }),
                            tmp_35.create(|dst| {
                                ({
                                    let v = view::Components::<3>::load(flare.add(FLARE_COLOR)).0;
                                    view::Components::<4>([
                                        v[0],
                                        v[1],
                                        v[2],
                                        (color_alpha_2 * mult),
                                    ])
                                })
                                .store(dst);
                            }),
                        );
                    }
                    {
                        let tmp_36 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_37 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_38 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_39 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_40 = std::pin::pin!(Storage::<64>::new(None));
                        ffi::tmat4x4_assign(
                            scaled_model_view,
                            tmp_40.create(|dst| {
                                ffi::glm_scale(
                                    dst,
                                    model_view2,
                                    tmp_39.create(|dst| {
                                        ffi::init_tvec3(
                                            dst,
                                            tmp_36.put(
                                                (1.0f32 - *ffi::global_flare_grow().cast::<f32>())
                                                    + (*this.add(FLARES_ANIMATION).cast::<f32>()
                                                        * *ffi::global_flare_grow().cast::<f32>()),
                                            ),
                                            tmp_37.put(
                                                (1.0f32 - *ffi::global_flare_grow().cast::<f32>())
                                                    + (*this.add(FLARES_ANIMATION).cast::<f32>()
                                                        * *ffi::global_flare_grow().cast::<f32>()),
                                            ),
                                            tmp_38.put(1.0f32),
                                        );
                                    }),
                                );
                            }),
                        );
                    }
                    {
                        let tmp_41 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_42 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_43 = std::pin::pin!(Storage::<4>::new(None));
                        let tmp_44 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_45 = std::pin::pin!(Storage::<64>::new(None));
                        ffi::tmat4x4_assign(
                            scaled_model_view,
                            tmp_45.create(|dst| {
                                ffi::glm_rotate(
                                    dst,
                                    scaled_model_view,
                                    this.add(FLARES_NEW_ANGLE),
                                    tmp_44.create(|dst| {
                                        ffi::init_tvec3(
                                            dst,
                                            tmp_41.put(0.0f32),
                                            tmp_42.put(0.0f32),
                                            tmp_43.put(1.0f32),
                                        );
                                    }),
                                );
                            }),
                        );
                    }
                    {
                        let tmp_46 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::shaders_set_uniform_mat4(
                            shaders,
                            tmp_46.create(|dst| {
                                ffi::init_basic_string(dst, c_text(c"modelview_mat"));
                            }),
                            scaled_model_view,
                        );
                    }
                    ffi::draw_quad();
                }
                i = i.wrapping_add(1i32);
            }
        }
        // Draw rainbow streaks
        if *flare.add(FLARE_TEX_OPAC).cast::<f32>() > 0.0f32 {
            {
                let tmp_47 = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                ffi::textures_bind_texture(
                    textures,
                    tmp_47.create(|dst| {
                        ffi::texture_asset_get_texture_ref(
                            dst,
                            ffi::asset_ref_get(this.add(FLARES_FLARE_TEXTURE_COLOR)),
                        );
                    }),
                );
            }
            color_alpha = ((((dot_prod * dot_prod) * *flare.add(FLARE_VISIBLE).cast::<f32>())
                * *flare.add(FLARE_BRIGHTNESS).cast::<f32>())
                * 0.1_f32)
                * *flare.add(FLARE_TEX_OPAC).cast::<f32>();
            {
                let tmp_48 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_49 = std::pin::pin!(Storage::<16>::new(None));
                ffi::shaders_set_uniform_vec4(
                    shaders,
                    tmp_48.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"color"));
                    }),
                    tmp_49.create(|dst| {
                        ({
                            let v = view::Components::<3>::load(flare.add(FLARE_COLOR)).0;
                            view::Components::<4>([
                                v[0],
                                v[1],
                                v[2],
                                ((color_alpha * 0.7_f32) * mult),
                            ])
                        })
                        .store(dst);
                    }),
                );
            }
            let inner_model_view_storage = std::pin::pin!(Storage::<64>::new(None));
            let inner_model_view = {
                let tmp_50 = std::pin::pin!(Storage::<4>::new(None));
                let tmp_51 = std::pin::pin!(Storage::<4>::new(None));
                let tmp_52 = std::pin::pin!(Storage::<4>::new(None));
                let tmp_53 = std::pin::pin!(Storage::<12>::new(None));
                inner_model_view_storage.create(|dst| {
                    ffi::glm_translate(
                        dst,
                        model_view,
                        tmp_53.create(|dst| {
                            ffi::init_tvec3(
                                dst,
                                tmp_50.put(
                                    (((ffi::graphics_config_screen_width(
                                        graphics.add(GRAPHICS_CONFIG),
                                    ))
                                    .wrapping_div(2i32)
                                        as f32)
                                        - *(projected
                                            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>())
                                        * 0.3_f32,
                                ),
                                tmp_51.put(
                                    (((ffi::graphics_config_screen_height(
                                        graphics.add(GRAPHICS_CONFIG),
                                    ))
                                    .wrapping_div(2i32)
                                        as f32)
                                        - *(projected
                                            .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                        .cast::<f32>())
                                        * 0.3_f32,
                                ),
                                tmp_52.put(0.0f32),
                            );
                        }),
                    );
                })
            };
            {
                let tmp_54 = std::pin::pin!(Storage::<4>::new(None));
                let tmp_55 = std::pin::pin!(Storage::<4>::new(None));
                let tmp_56 = std::pin::pin!(Storage::<4>::new(None));
                let tmp_57 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_58 = std::pin::pin!(Storage::<64>::new(None));
                ffi::tmat4x4_assign(
                    inner_model_view,
                    tmp_58.create(|dst| {
                        ffi::glm_scale(
                            dst,
                            inner_model_view,
                            tmp_57.create(|dst| {
                                ffi::init_tvec3(
                                    dst,
                                    tmp_54.put(size * 1.5f32),
                                    tmp_55.put(size * 1.5f32),
                                    tmp_56.put(1.0f32),
                                );
                            }),
                        );
                    }),
                );
            }
            {
                let tmp_59 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_mat4(
                    shaders,
                    tmp_59.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"modelview_mat"));
                    }),
                    inner_model_view,
                );
            }
            ffi::draw_quad();
            {
                let tmp_60 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_61 = std::pin::pin!(Storage::<16>::new(None));
                ffi::shaders_set_uniform_vec4(
                    shaders,
                    tmp_60.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"color"));
                    }),
                    tmp_61.create(|dst| {
                        ({
                            let v = view::Components::<3>::load(flare.add(FLARE_COLOR)).0;
                            view::Components::<4>([v[0], v[1], v[2], (color_alpha * mult)])
                        })
                        .store(dst);
                    }),
                );
            }
            {
                let tmp_62 = std::pin::pin!(Storage::<4>::new(None));
                let tmp_63 = std::pin::pin!(Storage::<4>::new(None));
                let tmp_64 = std::pin::pin!(Storage::<4>::new(None));
                let tmp_65 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_66 = std::pin::pin!(Storage::<64>::new(None));
                ffi::tmat4x4_assign(
                    inner_model_view,
                    tmp_66.create(|dst| {
                        ffi::glm_translate(
                            dst,
                            model_view,
                            tmp_65.create(|dst| {
                                ffi::init_tvec3(
                                    dst,
                                    tmp_62.put(
                                        (((ffi::graphics_config_screen_width(
                                            graphics.add(GRAPHICS_CONFIG),
                                        ))
                                        .wrapping_div(2i32)
                                            as f32)
                                            - *(projected
                                                .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>())
                                            * 0.6_f32,
                                    ),
                                    tmp_63.put(
                                        (((ffi::graphics_config_screen_height(
                                            graphics.add(GRAPHICS_CONFIG),
                                        ))
                                        .wrapping_div(2i32)
                                            as f32)
                                            - *(projected
                                                .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>())
                                            * 0.6_f32,
                                    ),
                                    tmp_64.put(0.0f32),
                                );
                            }),
                        );
                    }),
                );
            }
            {
                let tmp_67 = std::pin::pin!(Storage::<4>::new(None));
                let tmp_68 = std::pin::pin!(Storage::<4>::new(None));
                let tmp_69 = std::pin::pin!(Storage::<4>::new(None));
                let tmp_70 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_71 = std::pin::pin!(Storage::<64>::new(None));
                ffi::tmat4x4_assign(
                    inner_model_view,
                    tmp_71.create(|dst| {
                        ffi::glm_scale(
                            dst,
                            inner_model_view,
                            tmp_70.create(|dst| {
                                ffi::init_tvec3(
                                    dst,
                                    tmp_67.put(size * 3.0f32),
                                    tmp_68.put(size * 3.0f32),
                                    tmp_69.put(1.0f32),
                                );
                            }),
                        );
                    }),
                );
            }
            {
                let tmp_72 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_mat4(
                    shaders,
                    tmp_72.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"modelview_mat"));
                    }),
                    inner_model_view,
                );
            }
            ffi::draw_quad();
        }
    }
}

// Flares::OcclusionQuery
pub(crate) unsafe extern "C" fn flares_occlusion_query(this: Ptr, which: i32) {
    unsafe {
        let graphics: Ptr = ffi::graphics_instance();
        let textures: Ptr = ffi::textures_instance();
        let shaders: Ptr = ffi::shaders_instance();
        let cam: Ptr = ffi::active_cameras_get();
        let flare: Ptr =
            *(view::elements::<8>(this.add(FLARES_FLARES)).get(which as u64)).cast::<Ptr>();
        let active_cam_id: i32 = ffi::active_cameras_get_id();
        if (view::elements::<8>(flare.add(FLARE_QUERY)).len() as i32) <= active_cam_id {
            ffi::vector_resize(
                flare.add(FLARE_QUERY),
                active_cam_id.wrapping_add(1i32) as u64,
            );
        }
        let query: Ptr = view::elements::<8>(flare.add(FLARE_QUERY)).get(active_cam_id as u64);
        if *ffi::global_g_perform_occlusion_query().cast::<bool>() {
            // (Overgrowth Online stage 5.0: the queries through Graphics)
            if !(*query.add(OCC_QUERY_CREATED).cast::<bool>()) {
                *query.add(OCC_QUERY_ID).cast::<u32>() =
                    ffi::graphics_create_query(graphics, K_OCCLUSION_QUERY);
                *query.add(OCC_QUERY_CREATED).cast::<bool>() = true;
            }
            let mut count: u32 = 0i32 as u32;
            if *query.add(OCC_QUERY_STARTED).cast::<bool>() {
                let _p241 = crate::graphics::frame_timers::zone(c"glGetQueryObjectuiv a");
                count = (if ffi::graphics_query_available(
                    graphics,
                    *query.add(OCC_QUERY_ID).cast::<u32>(),
                ) {
                    1i32
                } else {
                    0i32
                }) as u32;
            } else {
                count = 1i32 as u32;
            }
            if count != 0u32 {
                if *query.add(OCC_QUERY_STARTED).cast::<bool>() {
                    let _p249 = crate::graphics::frame_timers::zone(c"glGetQueryObjectuiv b");
                    {
                        count = crate::math::scalar::minimum::<u64>(
                            ffi::graphics_query_result(
                                graphics,
                                *query.add(OCC_QUERY_ID).cast::<u32>(),
                            ),
                            4294967295u32 as u64,
                        ) as u32;
                    }
                    let total: u32 = {
                        5i32.wrapping_mul(5i32)
                            .wrapping_mul(crate::math::scalar::maximum::<i32>(
                                1i32,
                                ffi::graphics_config_fsaa_samples(graphics.add(GRAPHICS_CONFIG)),
                            )) as u32
                    };
                    {
                        *flare.add(FLARE_VISIBLE).cast::<f32>() = crate::math::scalar::minimum::<f32>(
                            1.0f32,
                            crate::math::scalar::maximum::<f32>(
                                0.0f32,
                                (count as f32) / (total as f32),
                            ),
                        );
                    }
                    {
                        let place = flare.add(FLARE_VISIBLE);
                        *place.cast::<f32>() =
                            *place.cast::<f32>() * *flare.add(FLARE_VISIBLE_MULT).cast::<f32>();
                    };
                } else {
                    *query.add(OCC_QUERY_STARTED).cast::<bool>() = true;
                    *flare.add(FLARE_VISIBLE).cast::<f32>() = 0.0f32;
                }
                {
                    let _p260 = crate::graphics::frame_timers::zone(c"glBeginQuery");
                    ffi::graphics_begin_occlusion_query(
                        graphics,
                        *query.add(OCC_QUERY_ID).cast::<u32>(),
                    );
                }
                if *flare.add(FLARE_VISIBLE_MULT).cast::<f32>() > 0.0f32 {
                    let cam_to_flare_storage = std::pin::pin!(Storage::<12>::new(None));
                    let cam_to_flare = cam_to_flare_storage.create(|dst| {
                        (view::Components::<3>::splat(0.0)).store(dst);
                    });
                    let cam_pos_storage = std::pin::pin!(Storage::<12>::new(None));
                    let cam_pos = cam_pos_storage.create(|dst| {
                        ffi::camera_get_pos(cam).store(dst);
                    });
                    if *flare.add(FLARE_DISTANT).cast::<bool>() {
                        view::Components::<3>::load(flare.add(FLARE_POSITION)).store(cam_to_flare);
                    } else {
                        {
                            let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
                            view::Components::<3>::load(tmp_8.create(|dst| {
                                view::Components::<3>::load(flare.add(FLARE_POSITION))
                                    .sub(view::Components::<3>::load(cam_pos))
                                    .store(dst);
                            }))
                            .store(cam_to_flare);
                        }
                    }
                    {
                        let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
                        view::Components::<3>::load(tmp_9.create(|dst| {
                            ffi::normalize(dst, cam_to_flare);
                        }))
                        .store(cam_to_flare);
                    }
                    let dot_prod: f32 = view::Components::<3>::load(cam_to_flare)
                        .dot(view::Components::<3>::load(ffi::camera_get_facing(cam)));
                    if dot_prod > 0.0f32 {
                        let flare_pos_storage = std::pin::pin!(Storage::<12>::new(None));
                        let flare_pos = flare_pos_storage.create(|dst| {
                            (view::Components::<3>::splat(0.0)).store(dst);
                        });
                        if *flare.add(FLARE_DISTANT).cast::<bool>() {
                            {
                                let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
                                view::Components::<3>::load(tmp_10.create(|dst| {
                                    view::Components::<3>::load(flare.add(FLARE_POSITION))
                                        .add(view::Components::<3>::load(cam_pos))
                                        .store(dst);
                                }))
                                .store(flare_pos);
                            }
                        } else {
                            view::Components::<3>::load(flare.add(FLARE_POSITION)).store(flare_pos);
                        }
                        let projected_storage = std::pin::pin!(Storage::<12>::new(None));
                        let projected = projected_storage.create(|dst| {
                            ffi::camera_project_point(cam, flare_pos).store(dst);
                        });
                        let modelview_storage = std::pin::pin!(Storage::<64>::new(None));
                        let modelview = modelview_storage.create(|dst| {
                            ffi::init_tmat4x4(dst);
                        });
                        if *flare.add(FLARE_DISTANT).cast::<bool>() {
                            {
                                let tmp_11 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_12 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_13 = std::pin::pin!(Storage::<64>::new(None));
                                ffi::tmat4x4_assign(
                                    modelview,
                                    tmp_13.create(|dst| {
                                        ffi::glm_translate(
                                            dst,
                                            modelview,
                                            tmp_12.create(|dst| {
                                                ffi::init_tvec3(
                                                    dst,
                                                    projected.wrapping_offset(
                                                        (0i32 as isize).wrapping_mul(4),
                                                    ),
                                                    projected.wrapping_offset(
                                                        (1i32 as isize).wrapping_mul(4),
                                                    ),
                                                    tmp_11.put(-99.9_f32),
                                                );
                                            }),
                                        );
                                    }),
                                );
                            }
                        } else {
                            // (reversed-Z: the ortho below puts eye z 200 * depth - 100 at that depth)
                            {
                                let tmp_14 = std::pin::pin!(Storage::<4>::new(None));
                                let tmp_15 = std::pin::pin!(Storage::<12>::new(None));
                                let tmp_16 = std::pin::pin!(Storage::<64>::new(None));
                                ffi::tmat4x4_assign(
                                    modelview,
                                    tmp_16.create(|dst| {
                                        ffi::glm_translate(
                                            dst,
                                            modelview,
                                            tmp_15.create(|dst| {
                                                ffi::init_tvec3(
                                                    dst,
                                                    projected.wrapping_offset(
                                                        (0i32 as isize).wrapping_mul(4),
                                                    ),
                                                    projected.wrapping_offset(
                                                        (1i32 as isize).wrapping_mul(4),
                                                    ),
                                                    tmp_14.put(
                                                        (*(projected.wrapping_offset(
                                                            (2i32 as isize).wrapping_mul(4),
                                                        ))
                                                        .cast::<f32>()
                                                            * 200.0f32)
                                                            - 100.0f32,
                                                    ),
                                                );
                                            }),
                                        );
                                    }),
                                );
                            }
                        }
                        // (Overgrowth Online DLSS: still _occlusion_size of the scene's own pixels)
                        {
                            let tmp_17 = std::pin::pin!(Storage::<4>::new(None));
                            let tmp_18 = std::pin::pin!(Storage::<4>::new(None));
                            let tmp_19 = std::pin::pin!(Storage::<4>::new(None));
                            let tmp_20 = std::pin::pin!(Storage::<12>::new(None));
                            let tmp_21 = std::pin::pin!(Storage::<64>::new(None));
                            ffi::tmat4x4_assign(
                                modelview,
                                tmp_21.create(|dst| {
                                    ffi::glm_scale(
                                        dst,
                                        modelview,
                                        tmp_20.create(|dst| {
                                            ffi::init_tvec3(
                                                dst,
                                                tmp_17.put(
                                                    (5_f32 * 0.5f32) * ffi::scene_to_output(0i32),
                                                ),
                                                tmp_18.put(
                                                    (5_f32 * 0.5f32) * ffi::scene_to_output(1i32),
                                                ),
                                                tmp_19.put(1.0f32),
                                            );
                                        }),
                                    );
                                }),
                            );
                        }
                        {
                            let tmp_22 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::shaders_set_uniform_mat4(
                                shaders,
                                tmp_22.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"modelview_mat"));
                                }),
                                modelview,
                            );
                        }
                        {
                            let tmp_23 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_24 = std::pin::pin!(Storage::<16>::new(None));
                            ffi::shaders_set_uniform_vec4(
                                shaders,
                                tmp_23.create(|dst| {
                                    ffi::init_basic_string(dst, c_text(c"color"));
                                }),
                                tmp_24.create(|dst| {
                                    (view::Components::<4>([1.0f32, 0.0f32, 0.0f32, 0.01_f32]))
                                        .store(dst);
                                }),
                            );
                        }
                        ffi::textures_bind_blank_texture(textures);
                        ffi::graphics_set_depth_test(graphics, true);
                        ffi::draw_quad();
                        ffi::graphics_set_depth_test(graphics, false);
                    }
                }
                {
                    let _p308 = crate::graphics::frame_timers::zone(c"glEndQuery");
                    ffi::graphics_end_occlusion_query(graphics);
                }
            }
        } else {
            *flare.add(FLARE_VISIBLE).cast::<f32>() = 1.0f32;
        }
    }
}

// Flares::Draw
pub(crate) unsafe extern "C" fn flares_draw(this: Ptr, flare_type: u32) {
    unsafe {
        // Lens flares belong to a player's view, not the environment captured by
        // light probes/reflections. The dedicated preview camera also has a
        // negative ID, which cannot index the per-player occlusion query array.
        if *ffi::global_g_debug_runtime_disable_flares_draw().cast::<bool>()
            || (ffi::active_cameras_get_id() == -2i32)
        {
            return;
        }
        let graphics: Ptr = ffi::graphics_instance();
        let shaders: Ptr = ffi::shaders_instance();
        // Set basic gl state
        ffi::graphics_set_gl_state(graphics, this.add(FLARES_GL_STATE));
        ffi::shaders_set_program(
            ffi::shaders_instance(),
            *this.add(FLARES_SHADER_ID).cast::<i32>(),
        );
        // the scene's viewport is smaller, the same span of them
        let proj_storage = std::pin::pin!(Storage::<64>::new(None));
        let proj = proj_storage.create(|dst| {
            ffi::init_tmat4x4(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_7 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_8 = std::pin::pin!(Storage::<64>::new(None));
            ffi::tmat4x4_assign(
                proj,
                tmp_8.create(|dst| {
                    ffi::reverse_z(
                        dst,
                        tmp_7.create(|dst| {
                            ffi::glm_ortho(
                                dst,
                                tmp.put(0.0f32),
                                tmp_2.put(
                                    (*graphics
                                        .add(GRAPHICS_VIEWPORT_DIM)
                                        .wrapping_add(8)
                                        .cast::<i32>() as f32)
                                        * ffi::scene_to_output(0i32),
                                ),
                                tmp_3.put(0.0f32),
                                tmp_4.put(
                                    (*graphics
                                        .add(GRAPHICS_VIEWPORT_DIM)
                                        .wrapping_add(12)
                                        .cast::<i32>() as f32)
                                        * ffi::scene_to_output(1i32),
                                ),
                                tmp_5.put(-100.0f32),
                                tmp_6.put(100.0f32),
                            );
                        }),
                    );
                }),
            );
        }
        {
            let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_mat4(
                shaders,
                tmp_9.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"proj_mat"));
                }),
                proj,
            );
        }
        // Make sure quad-drawing VBOs are filled
        static ONCE_DATA: OnceValue<64> = OnceValue::new(None);
        let data = ONCE_DATA.get(|dst| {
            {
                zero_bytes(dst, 64);
                *dst.add(0).cast::<f32>() = 0i32 as f32;
                *dst.add(4).cast::<f32>() = 0i32 as f32;
                *dst.add(8).cast::<f32>() = 1i32.wrapping_neg() as f32;
                *dst.add(12).cast::<f32>() = 1i32.wrapping_neg() as f32;
                *dst.add(16).cast::<f32>() = 1_f32;
                *dst.add(20).cast::<f32>() = 0i32 as f32;
                *dst.add(24).cast::<f32>() = 1_f32;
                *dst.add(28).cast::<f32>() = 1i32.wrapping_neg() as f32;
                *dst.add(32).cast::<f32>() = 1_f32;
                *dst.add(36).cast::<f32>() = 1_f32;
                *dst.add(40).cast::<f32>() = 1_f32;
                *dst.add(44).cast::<f32>() = 1_f32;
                *dst.add(48).cast::<f32>() = 0i32 as f32;
                *dst.add(52).cast::<f32>() = 1_f32;
                *dst.add(56).cast::<f32>() = 1i32.wrapping_neg() as f32;
                *dst.add(60).cast::<f32>() = 1_f32;
            };
        });
        static ONCE_INDEX: OnceValue<24> = OnceValue::new(None);
        let index = ONCE_INDEX.get(|dst| {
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
        if !(ffi::vbo_container_valid(this.add(FLARES_VERT_VBO))) {
            let _p350 = crate::graphics::frame_timers::zone(c"vert_vbo fill");
            ffi::vbo_container_fill(
                this.add(FLARES_VERT_VBO),
                ((K_VBO_STATIC as i32) | (K_VBO_FLOAT as i32)) as i8,
                64u64 as u32,
                data,
            );
            ffi::vbo_container_fill(
                this.add(FLARES_INDEX_VBO),
                ((K_VBO_STATIC as i32) | (K_VBO_ELEMENT as i32)) as i8,
                24u64 as u32,
                index,
            );
        }
        static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
        let layout = ONCE_LAYOUT.get(|dst| {
            ffi::init_vertex_layout(dst);
        });
        if ffi::vertex_layout_count(layout) == 0i32 {
            ffi::vertex_layout_add(
                layout,
                c_text(c"vert_attrib"),
                0i32 as u32,
                2i32,
                5126i32 as u32,
                0i32 as u8,
                (2i32 as u64).wrapping_mul(4u64) as u32,
            );
            ffi::vertex_layout_add_2(layout, c_text(c"tex_attrib"), 0i32 as u32, 2i32);
        }
        {
            let buffers_storage = std::pin::pin!(Storage::<8>::new(None));
            let buffers = buffers_storage.create(|dst| {
                {
                    zero_bytes(dst, 8);
                    *dst.add(0).cast::<u32>() = ffi::vbo_container_id(this.add(FLARES_VERT_VBO));
                    *dst.add(4).cast::<u32>() = ffi::vbo_container_id(this.add(FLARES_VERT_VBO));
                };
            });
            let offsets_storage = std::pin::pin!(Storage::<16>::new(None));
            let offsets = offsets_storage.create(|dst| {
                {
                    zero_bytes(dst, 16);
                    *dst.add(0).cast::<i64>() = 0i32 as i64;
                    *dst.add(8).cast::<i64>() = 0i32 as i64;
                };
            });
            let strides_storage = std::pin::pin!(Storage::<8>::new(None));
            let strides = strides_storage.create(|dst| {
                {
                    zero_bytes(dst, 8);
                    *dst.add(0).cast::<i32>() = (4i32 as u64).wrapping_mul(4u64) as i32;
                    *dst.add(4).cast::<i32>() = (4i32 as u64).wrapping_mul(4u64) as i32;
                };
            });
            ffi::graphics_begin_vertex_layout(
                graphics,
                layout,
                *shaders.add(SHADERS_BOUND_PROGRAM).cast::<i32>(),
                3i32 as u32,
                buffers,
                offsets,
                strides,
                ffi::vbo_container_id(this.add(FLARES_INDEX_VBO)),
            );
        }
        {
            let mut i: u32 = 0i32 as u32;
            while (i as u64) < view::elements::<8>(this.add(FLARES_FLARES)).len() {
                {
                    let mut to_draw: bool = false;
                    if (flare_type as i32) == (K_SHARP as i32) {
                        let _p374 = crate::graphics::frame_timers::zone(c"OcclusionQuery");
                        ffi::flares_occlusion_query(this, i as i32);
                        if *((*(view::elements::<8>(this.add(FLARES_FLARES)).get(i as u64))
                            .cast::<Ptr>())
                        .add(FLARE_DIFFUSE))
                        .cast::<f32>()
                            < crate::math::lighting::SOFT_GLARE
                        {
                            to_draw = true;
                        }
                    } else {
                        if *((*(view::elements::<8>(this.add(FLARES_FLARES)).get(i as u64))
                            .cast::<Ptr>())
                        .add(FLARE_DIFFUSE))
                        .cast::<f32>()
                            >= crate::math::lighting::SOFT_GLARE
                        {
                            to_draw = true;
                        }
                    }
                    if to_draw {
                        let _p388 = crate::graphics::frame_timers::zone(c"DrawFlare");
                        ffi::flares_draw_flare(this, i as i32);
                    }
                }
                i = i.wrapping_add(1u32);
            }
        }
        ffi::graphics_end_vertex_layout(graphics);
        ffi::graphics_reset_vertex_attrib_arrays(graphics);
        ffi::graphics_bind_element_vbo(graphics, 0i32);
        ffi::graphics_bind_array_vbo(graphics, 0i32);
    }
}

// Flares::Update
pub(crate) unsafe extern "C" fn flares_update(this: Ptr, timestep: f32) {
    unsafe {
        {
            let place = this.add(FLARES_ANIMATION);
            *place.cast::<f32>() =
                *place.cast::<f32>() + (timestep * *ffi::global_flicker_speed().cast::<f32>());
        };
        if *this.add(FLARES_ANIMATION).cast::<f32>() > 1.0f32 {
            {
                let place = this.add(FLARES_ANIMATION);
                *place.cast::<f32>() = *place.cast::<f32>() - 1.0f32;
            };
            *this.add(FLARES_OLD_ANGLE).cast::<f32>() = *this.add(FLARES_NEW_ANGLE).cast::<f32>();
            *this.add(FLARES_NEW_ANGLE).cast::<f32>() = ffi::ranged_random_float(0.0f32, 360.0f32);
        }
        {
            let range1: Ptr = this.add(FLARES_FLARES);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let flare: Ptr = *view::cursor(begin1).cast::<Ptr>();
                    {
                        view::Components::<3>::load(flare.add(FLARE_POSITION))
                            .store(flare.add(FLARE_OLD_POSITION));
                        *flare.add(FLARE_SLOW_VISIBLE).cast::<f32>() = ffi::mix_2(
                            *flare.add(FLARE_VISIBLE).cast::<f32>(),
                            *flare.add(FLARE_SLOW_VISIBLE).cast::<f32>(),
                            *ffi::global_slow_visible_inertia().cast::<f32>(),
                        );
                        if (*flare.add(FLARE_VISIBLE).cast::<f32>() == 0.0f32)
                            && (*flare.add(FLARE_SLOW_VISIBLE).cast::<f32>() < 0.01_f32)
                        {
                            *flare.add(FLARE_SLOW_VISIBLE).cast::<f32>() = 0.0f32;
                        }
                        let fade_speed: f32 = 3.0f32;
                        let fade_step: f32 = fade_speed * timestep;
                        let mut curr_tex: i32 = 1i32.wrapping_neg();
                        if *flare.add(FLARE_DIFFUSE).cast::<f32>()
                            < crate::math::lighting::SHARP_GLARE
                        {
                            curr_tex = 0i32;
                        } else {
                            if *flare.add(FLARE_DIFFUSE).cast::<f32>()
                                < crate::math::lighting::SOFT_GLARE
                            {
                                curr_tex = 1i32;
                            } else {
                                if *flare.add(FLARE_DIFFUSE).cast::<f32>()
                                    < crate::math::lighting::NO_GLARE
                                {
                                    curr_tex = 2i32;
                                }
                            }
                        }
                        {
                            let mut i: i32 = 0i32;
                            while i < 3i32 {
                                {
                                    if curr_tex == i {
                                        {
                                            *(array_element::<4>(
                                                flare.add(FLARE_TEX_OPAC),
                                                i as isize,
                                            ))
                                            .cast::<f32>() = crate::math::scalar::minimum::<f32>(
                                                1.0f32,
                                                *(array_element::<4>(
                                                    flare.add(FLARE_TEX_OPAC),
                                                    i as isize,
                                                ))
                                                .cast::<f32>()
                                                    + fade_step,
                                            );
                                        }
                                    } else {
                                        {
                                            *(array_element::<4>(
                                                flare.add(FLARE_TEX_OPAC),
                                                i as isize,
                                            ))
                                            .cast::<f32>() = crate::math::scalar::maximum::<f32>(
                                                0.0f32,
                                                *(array_element::<4>(
                                                    flare.add(FLARE_TEX_OPAC),
                                                    i as isize,
                                                ))
                                                .cast::<f32>()
                                                    - fade_step,
                                            );
                                        }
                                    }
                                }
                                i = i.wrapping_add(1i32);
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// Flares::MakeFlare
pub(crate) unsafe extern "C" fn flares_make_flare(
    this: Ptr,
    mut position: crate::view::Components<3>,
    brightness: f32,
    distant: bool,
) -> Ptr {
    let position = (&raw mut position).cast::<u8>();
    unsafe {
        let mut flare: Ptr = ffi::new_flare();
        view::Components::<3>::load(position).store(flare.add(FLARE_POSITION));
        *flare.add(FLARE_BRIGHTNESS).cast::<f32>() = brightness;
        *flare.add(FLARE_DISTANT).cast::<bool>() = distant;
        *flare.add(FLARE_DIFFUSE).cast::<f32>() = 1.0f32;
        *flare.add(FLARE_VISIBLE).cast::<f32>() = 0.0f32;
        *flare.add(FLARE_SLOW_VISIBLE).cast::<f32>() = 0.0f32;
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                (view::Components::<3>([1.0f32, 1.0f32, 1.0f32])).store(dst);
            }))
            .store(flare.add(FLARE_COLOR));
        }
        *flare.add(FLARE_TEX_OPAC).cast::<f32>() = 1.0f32;
        *flare.add(FLARE_TEX_OPAC).wrapping_add(4).cast::<f32>() = 0.0f32;
        *flare.add(FLARE_TEX_OPAC).wrapping_add(8).cast::<f32>() = 0.0f32;
        *flare.add(FLARE_SIZE_MULT).cast::<f32>() = 1.0f32;
        *flare.add(FLARE_VISIBLE_MULT).cast::<f32>() = 1.0f32;
        view::Components::<3>::load(position).store(flare.add(FLARE_OLD_POSITION));
        ffi::vector_push_back(this.add(FLARES_FLARES), (&raw mut flare).cast::<u8>());
        flare
    }
}

// Flares::DeleteFlare
pub(crate) unsafe extern "C" fn flares_delete_flare(this: Ptr, mut flare: Ptr) {
    unsafe {
        let flare_iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let flare_iter = {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            flare_iter_storage.create(|dst| {
                ffi::std_find(
                    dst,
                    tmp.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(this.add(FLARES_FLARES)).first);
                    }),
                    tmp_2.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(this.add(FLARES_FLARES)).last);
                    }),
                    (&raw mut flare).cast::<u8>(),
                );
            })
        };
        if {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(flare_iter)
                != view::cursor(tmp_3.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(this.add(FLARES_FLARES)).last);
                }))
        } {
            let flare_2: Ptr = *view::cursor(flare_iter).cast::<Ptr>();
            {
                let range2: Ptr = flare_2.add(FLARE_QUERY);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let i: Ptr = view::cursor(begin2);
                        {
                            if *i.add(OCC_QUERY_CREATED).cast::<bool>() {
                                ffi::graphics_delete_query(
                                    ffi::graphics_instance(),
                                    *i.add(OCC_QUERY_ID).cast::<u32>(),
                                );
                            }
                        }
                    }
                    view::advance_cursor(begin2, 8);
                }
            }
            ffi::delete_flare(flare_2);
            {
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                tmp_5.create(|dst| {
                    ffi::vector_erase(
                        dst,
                        this.add(FLARES_FLARES),
                        tmp_4.create(|dst| {
                            ffi::init_normal_iterator(dst, flare_iter);
                        }),
                    );
                });
            }
        }
    }
}

// Flares::GetShaderNames
pub(crate) unsafe extern "C" fn flares_get_shader_names(this: Ptr, preload_shaders: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *(ffi::map_at(
                preload_shaders,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, *this.add(FLARES_SHADER).cast::<Ptr>());
                }),
            ))
            .cast::<i32>() = 0i32;
        }
    }
}

// Flares::CleanupFlares
pub(crate) unsafe extern "C" fn flares_cleanup_flares(this: Ptr) {
    unsafe {
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            view::set_pointer(dst, view::elements::<8>(this.add(FLARES_FLARES)).first);
        });
        while {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(it)
                != view::cursor(tmp.create(|dst| {
                    view::set_pointer(dst, view::elements::<8>(this.add(FLARES_FLARES)).last);
                }))
        } {
            {
                let flare: Ptr = *view::cursor(it).cast::<Ptr>();
                {
                    let range2: Ptr = flare.add(FLARE_QUERY);
                    let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let begin2 = begin2_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(range2).first);
                    });
                    let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                    let end2 = end2_storage.create(|dst| {
                        view::set_pointer(dst, view::elements::<8>(range2).last);
                    });
                    while view::cursor(begin2) != view::cursor(end2) {
                        {
                            let i: Ptr = view::cursor(begin2);
                            {
                                if *i.add(OCC_QUERY_CREATED).cast::<bool>() {
                                    ffi::graphics_delete_query(
                                        ffi::graphics_instance(),
                                        *i.add(OCC_QUERY_ID).cast::<u32>(),
                                    );
                                }
                            }
                        }
                        view::advance_cursor(begin2, 8);
                    }
                }
                ffi::delete_flare(*view::cursor(it).cast::<Ptr>());
            }
            view::advance_cursor(it, 8);
        }
        ffi::vector_clear(this.add(FLARES_FLARES));
    }
}
