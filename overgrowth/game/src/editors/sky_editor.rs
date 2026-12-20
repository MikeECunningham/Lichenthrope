//! Editors/sky_editor from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: sky_editor.cpp
//      Developer: Wolfire Games LLC
//         Author: Phillip Isola
//    Description: Editor for the sky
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
#[path = "bindings/sky_editor.rs"]
mod ffi;
use crate::{NULL, OnceValue, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};

const SKY_EDITOR_SUN_DIR: usize = 16;
const SKY_EDITOR_TRANSLATION_OFFSET: usize = 28;
const SKY_EDITOR_ROTATION_ZERO: usize = 48;
const SKY_EDITOR_M_GL_STATE: usize = 76;
const SKY_EDITOR_M_VIEWING_TRANSFORM: usize = 96;
const SKY_EDITOR_SCENEGRAPH: usize = 160;
const SKY_EDITOR_M_SUN_SELECTED: usize = 0;
const SKY_EDITOR_M_TOOL: usize = 4;
const SKY_EDITOR_M_SUN_ANGULAR_RAD: usize = 60;
const SKY_EDITOR_M_SUN_COLOR_ANGLE: usize = 68;
const SKY_EDITOR_M_SUN_TRANSLATING: usize = 72;
const SKY_EDITOR_M_SUN_SCALING: usize = 73;
const SKY_EDITOR_M_SUN_ROTATING: usize = 74;
const SKY_EDITOR_M_LIGHTING_CHANGED: usize = 168;
const GL_STATE_DEPTH_TEST: usize = 0;
const GL_STATE_CULL_FACE: usize = 1;
const GL_STATE_BLEND: usize = 2;
const GL_STATE_DEPTH_WRITE: usize = 3;
const LINE_SEGMENT_END: usize = 12;
const LINE_SEGMENT_START: usize = 0;
const MOUSE_MOUSE_DOUBLE_CLICK: usize = 168;
const MOUSE_MOUSE_DOWN: usize = 180;
const SKY_EDITOR_SCALE_ANGLE_ZERO: usize = 44;
const CAMERA_M_CAMERA_OBJECT: usize = 1240;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const MAP_EDITOR_STATE: usize = 0;
const SCENE_GRAPH_SKY: usize = 48;
const SCENE_GRAPH_TERRAIN_OBJECT: usize = 264;
const SKY_DOME_TEXTURE_NAME: usize = 2912;
const SCENE_GRAPH_PRIMARY_LIGHT: usize = 0;
const SCENE_LIGHT_POS: usize = 0;
const SKY_EDITOR_FLARE: usize = 8;
const FLARE_POSITION: usize = 24;
const SKY_EDITOR_M_SUN_BRIGHTNESS: usize = 64;
const FLARE_DIFFUSE: usize = 52;
const SCENE_LIGHT_INTENSITY: usize = 24;
const SCENE_LIGHT_COLOR: usize = 12;
const FLARE_COLOR: usize = 68;
const SAVED_CHUNK_OBJ_ID: usize = 12;
const SAVED_CHUNK_TYPE: usize = 8;
const SAVED_CHUNK_DESC: usize = 16;
const ENTITY_DESCRIPTION_FIELDS: usize = 24;
const ENTITY_DESCRIPTION_FIELD_TYPE: usize = 0;
const ENTITY_DESCRIPTION_FIELD_DATA: usize = 8;
const VEC3_ENTRIES: usize = 0;
const SKY_INFO_DOME_TEXTURE_PATH: usize = 0;
const SKY_INFO_RAY_TO_SUN: usize = 40;
const SKY_INFO_SUN_ANGULAR_RAD: usize = 32;
const SKY_INFO_SUN_COLOR_ANGLE: usize = 36;
const SKY_LEVEL_NAME: usize = 2944;
const SCENE_GRAPH_LEVEL_NAME: usize = 4824;
const NO_TOOL: u32 = 5u32;
const K_VBO_DYNAMIC: u32 = 8u32;
const K_VBO_FLOAT: u32 = 2u32;
const TRANSLATE: u32 = 1u32;
const SCALE: u32 = 2u32;
const ROTATE: u32 = 3u32;
const TRANSLATE_CURSOR: u32 = 1u32;
const SCALE_CURSOR: u32 = 2u32;
const ROTATE_CURSOR: u32 = 3u32;
const DEFAULT_CURSOR: u32 = 0u32;
const LEFT: u32 = 0u32;
const CLICKED: u32 = 1u32;
const ROTATE_CIRCLE_CURSOR: u32 = 4u32;
const K_SKY_DRAG: u32 = 4u32;
const K_IDLE: u32 = 1u32;
const SKY_EDITOR: u32 = 1u32;
const EDF_SUN_RADIUS: u32 = 24u32;
const EDF_SUN_COLOR_ANGLE: u32 = 25u32;
const EDF_SUN_DIRECTION: u32 = 26u32;

// SkyEditor::SkyEditor
pub(crate) unsafe fn initialize_sky_editor_sky_editor(this: Ptr, s: Ptr) {
    unsafe {
        (view::Components::<3>([1.0f32, 0.0f32, 0.0f32])).store(this.add(SKY_EDITOR_SUN_DIR));
        (view::Components::<4>([0.0f32, 0.0f32, 0.0f32, 0.0f32]))
            .store(this.add(SKY_EDITOR_TRANSLATION_OFFSET));
        (view::Components::<3>([1.0f32, 0.0f32, 0.0f32])).store(this.add(SKY_EDITOR_ROTATION_ZERO));
        ffi::init_gl_state(this.add(SKY_EDITOR_M_GL_STATE));
        ffi::init_mat4(this.add(SKY_EDITOR_M_VIEWING_TRANSFORM));
        *this.add(SKY_EDITOR_SCENEGRAPH).cast::<Ptr>() = s;
        *this.add(SKY_EDITOR_M_SUN_SELECTED).cast::<bool>() = false;
        *this.add(SKY_EDITOR_M_TOOL).cast::<u32>() = NO_TOOL;
        *this.add(SKY_EDITOR_M_SUN_ANGULAR_RAD).cast::<f32>() =
            crate::math::lighting::DEFAULT_ANGLE;
        ffi::sky_editor_calc_brightness_from_angular_rad(this);
        *this.add(SKY_EDITOR_M_SUN_COLOR_ANGLE).cast::<f32>() = 0.0f32;
        *this.add(SKY_EDITOR_M_SUN_TRANSLATING).cast::<bool>() = false;
        *this.add(SKY_EDITOR_M_SUN_SCALING).cast::<bool>() = false;
        *this.add(SKY_EDITOR_M_SUN_ROTATING).cast::<bool>() = false;
        *this.add(SKY_EDITOR_M_LIGHTING_CHANGED).cast::<bool>() = false;
        *this
            .add(SKY_EDITOR_M_GL_STATE)
            .add(GL_STATE_DEPTH_TEST)
            .cast::<bool>() = false;
        *this
            .add(SKY_EDITOR_M_GL_STATE)
            .add(GL_STATE_CULL_FACE)
            .cast::<bool>() = false;
        *this
            .add(SKY_EDITOR_M_GL_STATE)
            .add(GL_STATE_BLEND)
            .cast::<bool>() = true;
        *this
            .add(SKY_EDITOR_M_GL_STATE)
            .add(GL_STATE_DEPTH_WRITE)
            .cast::<bool>() = false;
    }
}

// SkyEditor::Draw
pub(crate) unsafe extern "C" fn sky_editor_draw(this: Ptr) {
    unsafe {
        if *this.add(SKY_EDITOR_M_SUN_SELECTED).cast::<bool>() {
            let cam: Ptr = ffi::active_cameras_get();
            let graphics: Ptr = ffi::graphics_instance();
            let shaders: Ptr = ffi::shaders_instance();
            // align with sun ray
            let origin_dir_storage = std::pin::pin!(Storage::<12>::new(None));
            let origin_dir = origin_dir_storage.create(|dst| {
                (view::Components::<3>([(0i32 as f32), (0i32 as f32), 1_f32])).store(dst);
            });
            let mut angle: f32 = ffi::get_angle_between(this.add(SKY_EDITOR_SUN_DIR), origin_dir);
            let around_storage = std::pin::pin!(Storage::<12>::new(None));
            let around = around_storage.create(|dst| {
                view::Components::<3>::load(origin_dir)
                    .cross(view::Components::<3>::load(this.add(SKY_EDITOR_SUN_DIR)))
                    .store(dst);
            });
            let quat_a_storage = std::pin::pin!(Storage::<16>::new(None));
            let quat_a = {
                let tmp = std::pin::pin!(Storage::<12>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                quat_a_storage.create(|dst| {
                    ffi::init_quaternion(
                        dst,
                        tmp_2.create(|dst| {
                            ({
                                let v = view::Components::<3>::load(tmp.create(|dst| {
                                    ffi::normalize(dst, around);
                                }))
                                .0;
                                view::Components::<4>([
                                    v[0],
                                    v[1],
                                    v[2],
                                    ((angle * std::f32::consts::PI) / 180.0f32),
                                ])
                            })
                            .store(dst);
                        }),
                    );
                })
            };
            // align with rotation around z so up y is maintained as (0,1,0)
            let curr_up_storage = std::pin::pin!(Storage::<12>::new(None));
            let curr_up = curr_up_storage.create(|dst| {
                copy_bytes(ffi::camera_get_up_vector(cam), dst, 12);
            });
            {
                let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp_5.create(|dst| {
                    ffi::normalize(
                        dst,
                        tmp_4.create(|dst| {
                            ffi::star(
                                dst,
                                tmp_3.create(|dst| {
                                    ffi::invert(dst, quat_a);
                                }),
                                curr_up,
                            );
                        }),
                    );
                }))
                .store(curr_up);
            }
            let sun_up_vector_storage = std::pin::pin!(Storage::<12>::new(None));
            let sun_up_vector = sun_up_vector_storage.create(|dst| {
                (view::Components::<3>([0.0f32, 1.0f32, 0.0f32])).store(dst);
            });
            *(curr_up.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>() =
                *(sun_up_vector.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>();
            angle = ffi::get_angle_between(sun_up_vector, curr_up);
            {
                let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp_6.create(|dst| {
                    view::Components::<3>::load(curr_up)
                        .cross(view::Components::<3>::load(sun_up_vector))
                        .store(dst);
                }))
                .store(around);
            }
            let quat_b_storage = std::pin::pin!(Storage::<16>::new(None));
            let quat_b = {
                let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_8 = std::pin::pin!(Storage::<16>::new(None));
                quat_b_storage.create(|dst| {
                    ffi::init_quaternion(
                        dst,
                        tmp_8.create(|dst| {
                            ({
                                let v = view::Components::<3>::load(tmp_7.create(|dst| {
                                    ffi::normalize(dst, around);
                                }))
                                .0;
                                view::Components::<4>([
                                    v[0],
                                    v[1],
                                    v[2],
                                    ((-angle * std::f32::consts::PI) / 180.0f32),
                                ])
                            })
                            .store(dst);
                        }),
                    );
                })
            };
            {
                let tmp_9 = std::pin::pin!(Storage::<16>::new(None));
                let tmp_10 = std::pin::pin!(Storage::<64>::new(None));
                ffi::mat4_assign(
                    this.add(SKY_EDITOR_M_VIEWING_TRANSFORM),
                    tmp_10.create(|dst| {
                        ffi::mat4_from_quaternion(
                            dst,
                            tmp_9.create(|dst| {
                                ffi::star_2(dst, quat_a, quat_b);
                            }),
                        );
                    }),
                );
            }
            let camera_pos_storage = std::pin::pin!(Storage::<12>::new(None));
            let camera_pos = camera_pos_storage.create(|dst| {
                ffi::camera_get_pos(cam).store(dst);
            });
            ffi::mat4_add_translation(this.add(SKY_EDITOR_M_VIEWING_TRANSFORM), camera_pos);
            ffi::graphics_set_gl_state(graphics, this.add(SKY_EDITOR_M_GL_STATE));
            ffi::graphics_set_depth_func(graphics, 515i32);
            let mvp_storage = std::pin::pin!(Storage::<64>::new(None));
            let mvp = {
                let tmp_11 = std::pin::pin!(Storage::<64>::new(None));
                let tmp_12 = std::pin::pin!(Storage::<64>::new(None));
                let tmp_13 = std::pin::pin!(Storage::<64>::new(None));
                mvp_storage.create(|dst| {
                    ffi::mat4_star(
                        dst,
                        tmp_13.create(|dst| {
                            ffi::mat4_star(
                                dst,
                                tmp_11.create(|dst| {
                                    ffi::camera_get_proj_matrix(dst, cam);
                                }),
                                tmp_12.create(|dst| {
                                    ffi::camera_get_view_matrix(dst, cam);
                                }),
                            );
                        }),
                        this.add(SKY_EDITOR_M_VIEWING_TRANSFORM),
                    );
                })
            };
            let rgb_storage = std::pin::pin!(Storage::<12>::new(None));
            let rgb = rgb_storage.create(|dst| {
                (view::Components::<3>::splat(0.0)).store(dst);
            });
            let scale: f32 = ffi::tanf(*this.add(SKY_EDITOR_M_SUN_ANGULAR_RAD).cast::<f32>());
            let circle_scale_storage = std::pin::pin!(Storage::<64>::new(None));
            let circle_scale = circle_scale_storage.create(|dst| {
                ffi::init_mat4(dst);
            });
            {
                let tmp_14 = std::pin::pin!(Storage::<12>::new(None));
                ffi::mat4_set_scale(
                    circle_scale,
                    tmp_14.create(|dst| {
                        (view::Components::<3>([scale, scale, 1.0f32])).store(dst);
                    }),
                );
            }
            let circle_mvp_storage = std::pin::pin!(Storage::<64>::new(None));
            let circle_mvp = circle_mvp_storage.create(|dst| {
                ffi::mat4_star(dst, mvp, circle_scale);
            });
            // Draw circle
            let mut shader_id: i32 = {
                let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_return_program(
                    shaders,
                    tmp_15.create(|dst| {
                        ffi::init_basic_string(
                            dst,
                            c_text(c"3d_color #COLOR_ATTRIB #NO_VELOCITY_BUF"),
                        );
                    }),
                )
            };
            ffi::shaders_set_program(shaders, shader_id);
            {
                let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_mat4(
                    shaders,
                    tmp_16.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"mvp"));
                    }),
                    ffi::mat4_as_const_float(circle_mvp),
                );
            }
            let data_storage = std::pin::pin!(Storage::<1036>::new(None));
            let data = data_storage.zeroed();
            let mut index: i32 = 0i32;
            {
                let mut i: i32 = 0i32;
                while i <= 36i32 {
                    {
                        let angle_2: f32 = ((i as f32) * (std::f64::consts::PI as f32)) / 18.0f32;
                        if *this.add(SKY_EDITOR_M_SUN_ROTATING).cast::<bool>() {
                            {
                                let tmp_17 = std::pin::pin!(Storage::<12>::new(None));
                                view::Components::<3>::load(tmp_17.create(|dst| {
                                    ffi::sky_editor_calc_color_from_angle(
                                        this,
                                        crate::math::scalar::RAD_TO_DEG * angle_2,
                                    )
                                    .store(dst);
                                }))
                                .store(rgb);
                            }
                            *(array_element::<4>(data, index.wrapping_add(0i32) as isize))
                                .cast::<f32>() = *(rgb
                                .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                            .cast::<f32>();
                            *(array_element::<4>(data, index.wrapping_add(1i32) as isize))
                                .cast::<f32>() = *(rgb
                                .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                            .cast::<f32>();
                            *(array_element::<4>(data, index.wrapping_add(2i32) as isize))
                                .cast::<f32>() = *(rgb
                                .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                            .cast::<f32>();
                            *(array_element::<4>(data, index.wrapping_add(3i32) as isize))
                                .cast::<f32>() = 1.0f32;
                        } else {
                            *(array_element::<4>(data, index.wrapping_add(0i32) as isize))
                                .cast::<f32>() = 0.4_f32;
                            *(array_element::<4>(data, index.wrapping_add(1i32) as isize))
                                .cast::<f32>() = 0.4_f32;
                            *(array_element::<4>(data, index.wrapping_add(2i32) as isize))
                                .cast::<f32>() = 0.4_f32;
                            *(array_element::<4>(data, index.wrapping_add(3i32) as isize))
                                .cast::<f32>() = 0.3_f32;
                        }
                        *(array_element::<4>(data, index.wrapping_add(4i32) as isize))
                            .cast::<f32>() = ffi::cosf(angle_2);
                        *(array_element::<4>(data, index.wrapping_add(5i32) as isize))
                            .cast::<f32>() = ffi::sinf(angle_2);
                        *(array_element::<4>(data, index.wrapping_add(6i32) as isize))
                            .cast::<f32>() = 1.0f32;
                        index = index.wrapping_add(7i32);
                    }
                    i = i.wrapping_add(1i32);
                }
            }
            static ONCE_DATA_VBO: OnceValue<20> = OnceValue::new(Some(ffi::drop_vbo_container));
            let data_vbo = ONCE_DATA_VBO.get(|dst| {
                ffi::init_vbo_container(dst);
            });
            ffi::vbo_container_fill(
                data_vbo,
                ((K_VBO_DYNAMIC as i32) | (K_VBO_FLOAT as i32)) as i8,
                1036u64 as u32,
                data,
            );
            static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
            let layout = ONCE_LAYOUT.get(|dst| {
                ffi::init_vertex_layout(dst);
            });
            if ffi::vertex_layout_count(layout) == 0i32 {
                ffi::vertex_layout_add(layout, c_text(c"vert_attrib"), 0i32 as u32, 3i32);
                ffi::vertex_layout_add(layout, c_text(c"color_attrib"), 1i32 as u32, 4i32);
            }
            {
                let buffers_storage = std::pin::pin!(Storage::<8>::new(None));
                let buffers = buffers_storage.create(|dst| {
                    {
                        zero_bytes(dst, 8);
                        *dst.add(0).cast::<u32>() = ffi::vbo_container_id(data_vbo);
                        *dst.add(4).cast::<u32>() = ffi::vbo_container_id(data_vbo);
                    };
                });
                let offsets_storage = std::pin::pin!(Storage::<16>::new(None));
                let offsets = offsets_storage.create(|dst| {
                    {
                        zero_bytes(dst, 16);
                        *dst.add(0).cast::<i64>() = 4u64.wrapping_mul(4i32 as u64) as i64;
                        *dst.add(8).cast::<i64>() = 0i32 as i64;
                    };
                });
                let strides_storage = std::pin::pin!(Storage::<8>::new(None));
                let strides = strides_storage.create(|dst| {
                    {
                        zero_bytes(dst, 8);
                        *dst.add(0).cast::<i32>() = (7i32 as u64).wrapping_mul(4u64) as i32;
                        *dst.add(4).cast::<i32>() = (7i32 as u64).wrapping_mul(4u64) as i32;
                    };
                });
                ffi::graphics_begin_vertex_layout(
                    graphics,
                    layout,
                    shader_id,
                    if ffi::vbo_container_valid(data_vbo) {
                        3u32
                    } else {
                        0u32
                    },
                    buffers,
                    offsets,
                    strides,
                    0i32 as u32,
                );
            }
            ffi::graphics_draw_arrays(ffi::graphics_instance(), 3i32 as u32, 0i32, 37i32 as u32);
            ffi::graphics_end_vertex_layout(graphics);
            ffi::graphics_reset_vertex_attrib_arrays(graphics);
            // Draw handle
            {
                {
                    let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    shader_id = ffi::shaders_return_program(
                        shaders,
                        tmp_18.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                c_text(c"3d_color #COLOR_UNIFORM #NO_VELOCITY_BUF"),
                            );
                        }),
                    );
                }
                ffi::shaders_set_program(shaders, shader_id);
                let translate_mat_storage = std::pin::pin!(Storage::<64>::new(None));
                let translate_mat = translate_mat_storage.create(|dst| {
                    ffi::init_mat4(dst);
                });
                {
                    let tmp_19 = std::pin::pin!(Storage::<12>::new(None));
                    ffi::mat4_set_translation(
                        translate_mat,
                        tmp_19.create(|dst| {
                            (view::Components::<3>([
                                (ffi::cosf(
                                    crate::math::scalar::DEG_TO_RAD
                                        * *this.add(SKY_EDITOR_M_SUN_COLOR_ANGLE).cast::<f32>(),
                                ) * scale),
                                (ffi::sinf(
                                    crate::math::scalar::DEG_TO_RAD
                                        * *this.add(SKY_EDITOR_M_SUN_COLOR_ANGLE).cast::<f32>(),
                                ) * scale),
                                0.0f32,
                            ]))
                            .store(dst);
                        }),
                    );
                }
                let handle_mvp_storage = std::pin::pin!(Storage::<64>::new(None));
                let handle_mvp = handle_mvp_storage.create(|dst| {
                    ffi::mat4_star(dst, mvp, translate_mat);
                });
                {
                    let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::shaders_set_uniform_mat4(
                        shaders,
                        tmp_20.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"mvp"));
                        }),
                        ffi::mat4_as_const_float(handle_mvp),
                    );
                }
                {
                    let tmp_21 = std::pin::pin!(Storage::<12>::new(None));
                    view::Components::<3>::load(tmp_21.create(|dst| {
                        ffi::sky_editor_calc_color_from_angle(
                            this,
                            *this.add(SKY_EDITOR_M_SUN_COLOR_ANGLE).cast::<f32>(),
                        )
                        .store(dst);
                    }))
                    .store(rgb);
                }
                {
                    let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_23 = std::pin::pin!(Storage::<16>::new(None));
                    ffi::shaders_set_uniform_vec4(
                        shaders,
                        tmp_22.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"color_uniform"));
                        }),
                        tmp_23.create(|dst| {
                            ({
                                let v = view::Components::<3>::load(rgb).0;
                                view::Components::<4>([v[0], v[1], v[2], 1.0f32])
                            })
                            .store(dst);
                        }),
                    );
                }
                ffi::graphics_set_wireframe(graphics, false);
                let data_2_storage = std::pin::pin!(Storage::<120>::new(None));
                let data_2 = data_2_storage.zeroed();
                *data_2.cast::<f32>() = 0.0f32;
                *data_2.wrapping_add(4).cast::<f32>() = 0.0f32;
                *data_2.wrapping_add(8).cast::<f32>() = 1.0f32;
                let mut index_2: i32 = 3i32;
                {
                    let mut angle_3: f32 = (std::f64::consts::PI as f32) * 2_f32;
                    while angle_3 >= (0i32 as f32) {
                        {
                            *(array_element::<4>(data_2, index_2.wrapping_add(0i32) as isize))
                                .cast::<f32>() =
                                ffi::cosf(angle_3) * crate::math::lighting::ORB_SCALE;
                            *(array_element::<4>(data_2, index_2.wrapping_add(1i32) as isize))
                                .cast::<f32>() =
                                ffi::sinf(angle_3) * crate::math::lighting::ORB_SCALE;
                            *(array_element::<4>(data_2, index_2.wrapping_add(2i32) as isize))
                                .cast::<f32>() = 1.0f32;
                            index_2 = index_2.wrapping_add(3i32);
                        }
                        angle_3 = angle_3 - ((std::f64::consts::PI as f32) / 4.0f32);
                    }
                }
                ffi::vbo_container_fill(
                    data_vbo,
                    ((K_VBO_DYNAMIC as i32) | (K_VBO_FLOAT as i32)) as i8,
                    120u64 as u32,
                    data_2,
                );
                let buffers_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let buffers_2 = buffers_2_storage.create(|dst| {
                    {
                        zero_bytes(dst, 8);
                        *dst.add(0).cast::<u32>() = ffi::vbo_container_id(data_vbo);
                        *dst.add(4).cast::<u32>() = 0i32 as u32;
                    };
                });
                let offsets_2_storage = std::pin::pin!(Storage::<16>::new(None));
                let offsets_2 = offsets_2_storage.create(|dst| {
                    {
                        zero_bytes(dst, 16);
                        *dst.add(0).cast::<i64>() = 0i32 as i64;
                        *dst.add(8).cast::<i64>() = 0i32 as i64;
                    };
                });
                let strides_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let strides_2 = strides_2_storage.create(|dst| {
                    {
                        zero_bytes(dst, 8);
                        *dst.add(0).cast::<i32>() = (3i32 as u64).wrapping_mul(4u64) as i32;
                        *dst.add(4).cast::<i32>() = 0i32;
                    };
                });
                ffi::graphics_begin_vertex_layout(
                    graphics,
                    layout,
                    shader_id,
                    if ffi::vbo_container_valid(data_vbo) {
                        1u32
                    } else {
                        0u32
                    },
                    buffers_2,
                    offsets_2,
                    strides_2,
                    0i32 as u32,
                );
                ffi::graphics_draw_arrays(
                    ffi::graphics_instance(),
                    6i32 as u32,
                    0i32,
                    10i32 as u32,
                );
                {
                    let tmp_24 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_25 = std::pin::pin!(Storage::<12>::new(None));
                    let tmp_26 = std::pin::pin!(Storage::<16>::new(None));
                    ffi::shaders_set_uniform_vec4(
                        shaders,
                        tmp_24.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"color_uniform"));
                        }),
                        tmp_26.create(|dst| {
                            ({
                                let v = view::Components::<3>::load(tmp_25.create(|dst| {
                                    (view::Components::<3>::splat(0.4_f32)).store(dst);
                                }))
                                .0;
                                view::Components::<4>([v[0], v[1], v[2], 0.3_f32])
                            })
                            .store(dst);
                        }),
                    );
                }
                ffi::graphics_draw_arrays(ffi::graphics_instance(), 3i32 as u32, 1i32, 9i32 as u32);
                ffi::graphics_end_vertex_layout(graphics);
                ffi::graphics_reset_vertex_attrib_arrays(graphics);
            }
        }
    }
}

// SkyEditor::UpdateCursor
pub(crate) unsafe extern "C" fn sky_editor_update_cursor(this: Ptr, cursor: Ptr) {
    unsafe {
        {
            match *this.add(SKY_EDITOR_M_TOOL).cast::<u32>() as i32 {
                key if key == (TRANSLATE as i32) => {
                    ffi::game_cursor_set_cursor(cursor, TRANSLATE_CURSOR);
                }
                key if key == (SCALE as i32) => {
                    ffi::game_cursor_set_cursor(cursor, SCALE_CURSOR);
                }
                key if key == (ROTATE as i32) => {
                    ffi::game_cursor_set_cursor(cursor, ROTATE_CURSOR);
                }
                _ => {
                    ffi::game_cursor_set_cursor(cursor, DEFAULT_CURSOR);
                }
            }
        }
    }
}

// SkyEditor::MouseOverColorOrb
pub(crate) unsafe extern "C" fn sky_editor_mouse_over_color_orb(this: Ptr, mouseray: Ptr) -> bool {
    unsafe {
        let scale: f32 = ffi::tanf(*this.add(SKY_EDITOR_M_SUN_ANGULAR_RAD).cast::<f32>());
        let mouseray_dir_storage = std::pin::pin!(Storage::<12>::new(None));
        let mouseray_dir = {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            mouseray_dir_storage.create(|dst| {
                ffi::normalize(
                    dst,
                    tmp.create(|dst| {
                        view::Components::<3>::load(mouseray.add(LINE_SEGMENT_END))
                            .sub(view::Components::<3>::load(
                                mouseray.add(LINE_SEGMENT_START),
                            ))
                            .store(dst);
                    }),
                );
            })
        };
        let p_storage = std::pin::pin!(Storage::<12>::new(None));
        let p = {
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            p_storage.create(|dst| {
                ffi::mat4_star_2(
                    this.add(SKY_EDITOR_M_VIEWING_TRANSFORM),
                    tmp_2.create(|dst| {
                        (view::Components::<3>([
                            (ffi::cosf(
                                crate::math::scalar::DEG_TO_RAD
                                    * *this.add(SKY_EDITOR_M_SUN_COLOR_ANGLE).cast::<f32>(),
                            ) * scale),
                            (ffi::sinf(
                                crate::math::scalar::DEG_TO_RAD
                                    * *this.add(SKY_EDITOR_M_SUN_COLOR_ANGLE).cast::<f32>(),
                            ) * scale),
                            1.0f32,
                        ]))
                        .store(dst);
                    }),
                )
                .store(dst);
            })
        };
        let n_storage = std::pin::pin!(Storage::<12>::new(None));
        let n = n_storage.create(|dst| {
            ffi::sub(dst, this.add(SKY_EDITOR_SUN_DIR));
        });
        let r: f32 = crate::math::lighting::ORB_SCALE;
        let to_dist: f32 =
            ffi::ray_plane_intersection(mouseray.add(LINE_SEGMENT_START), mouseray_dir, p, n);
        if to_dist < (0i32 as f32) {
            return false;
        }
        let hit_point_storage = std::pin::pin!(Storage::<12>::new(None));
        let hit_point = {
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            hit_point_storage.create(|dst| {
                view::Components::<3>::load(mouseray.add(LINE_SEGMENT_START))
                    .add(view::Components::<3>::load(tmp_3.create(|dst| {
                        view::Components::<3>::load(mouseray_dir)
                            .mul(view::Components::<3>::splat(to_dist))
                            .store(dst);
                    })))
                    .store(dst);
            })
        };
        {
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            ffi::length(tmp_4.create(|dst| {
                view::Components::<3>::load(hit_point)
                    .sub(view::Components::<3>::load(p))
                    .store(dst);
            })) < r
        }
    }
}

// SkyEditor::OmniGetTool
pub(crate) unsafe extern "C" fn sky_editor_omni_get_tool(
    this: Ptr,
    angle_from_sun: f32,
    mouseray: Ptr,
) -> u32 {
    unsafe {
        if !(*this.add(SKY_EDITOR_M_SUN_SELECTED).cast::<bool>()) {
            NO_TOOL
        } else {
            if ffi::sky_editor_mouse_over_color_orb(this, mouseray) {
                ROTATE
            } else {
                if angle_from_sun
                    <= (*this.add(SKY_EDITOR_M_SUN_ANGULAR_RAD).cast::<f32>() * 0.8_f32)
                {
                    TRANSLATE
                } else {
                    if angle_from_sun
                        <= (*this.add(SKY_EDITOR_M_SUN_ANGULAR_RAD).cast::<f32>() * 1.4_f32)
                    {
                        SCALE
                    } else {
                        NO_TOOL
                    }
                }
            }
        }
    }
}

// SkyEditor::HandleSelect
pub(crate) unsafe extern "C" fn sky_editor_handle_select(this: Ptr, angle_from_sun: f32) -> bool {
    unsafe {
        let mouse: Ptr = ffi::input_get_mouse(ffi::input_instance());
        if *(array_element::<1>(mouse.add(MOUSE_MOUSE_DOUBLE_CLICK), LEFT as isize)).cast::<bool>()
        {
            if (angle_from_sun as f64) < (std::f64::consts::PI / 50_f64) {
                *this.add(SKY_EDITOR_M_SUN_SELECTED).cast::<bool>() = true;
                return true;
            } else {
                *this.add(SKY_EDITOR_M_SUN_SELECTED).cast::<bool>() = false;
                return true;
            }
        }
        false
    }
}

// SkyEditor::HandleSunTranslate
pub(crate) unsafe extern "C" fn sky_editor_handle_sun_translate(this: Ptr, _angle_from_sun: f32) {
    unsafe {
        let mouse: Ptr = ffi::input_get_mouse(ffi::input_instance());
        if (!(*this.add(SKY_EDITOR_M_SUN_TRANSLATING).cast::<bool>())
            && (*(array_element::<4>(mouse.add(MOUSE_MOUSE_DOWN), LEFT as isize)).cast::<i32>()
                == (CLICKED as i32)))
            && *this.add(SKY_EDITOR_M_SUN_SELECTED).cast::<bool>()
        {
            ffi::sky_editor_handle_transformation_started(this);
            *this.add(SKY_EDITOR_M_SUN_TRANSLATING).cast::<bool>() = true;
            let sun_center_storage = std::pin::pin!(Storage::<16>::new(None));
            let sun_center = {
                let tmp = std::pin::pin!(Storage::<16>::new(None));
                sun_center_storage.create(|dst| {
                    ffi::mat4_star_3(
                        this.add(SKY_EDITOR_M_VIEWING_TRANSFORM),
                        tmp.create(|dst| {
                            (view::Components::<4>([0.0f32, 0.0f32, 1.0f32, 1.0f32])).store(dst);
                        }),
                    )
                    .store(dst);
                })
            };
            let ray_through_sun_center_storage = std::pin::pin!(Storage::<12>::new(None));
            let ray_through_sun_center = {
                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                ray_through_sun_center_storage.create(|dst| {
                    ffi::normalize(
                        dst,
                        tmp_4.create(|dst| {
                            view::Components::<3>::load(tmp_2.create(|dst| {
                                ffi::vec4_xyz(dst, sun_center);
                            }))
                            .sub(view::Components::<3>::load(tmp_3.create(|dst| {
                                ffi::camera_get_pos(ffi::active_cameras_get()).store(dst);
                            })))
                            .store(dst);
                        }),
                    );
                })
            };
            {
                let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_6 = std::pin::pin!(Storage::<16>::new(None));
                view::Components::<4>::load(tmp_6.create(|dst| {
                    ({
                        let v = view::Components::<3>::load(tmp_5.create(|dst| {
                            view::Components::<3>::load(ray_through_sun_center)
                                .sub(view::Components::<3>::load(ffi::camera_get_mouse_ray(
                                    ffi::active_cameras_get(),
                                )))
                                .store(dst);
                        }))
                        .0;
                        view::Components::<4>([v[0], v[1], v[2], 0.0f32])
                    })
                    .store(dst);
                }))
                .store(this.add(SKY_EDITOR_TRANSLATION_OFFSET));
            }
            {
                let tmp_7 = std::pin::pin!(Storage::<64>::new(None));
                let tmp_8 = std::pin::pin!(Storage::<16>::new(None));
                view::Components::<4>::load(tmp_8.create(|dst| {
                    ffi::mat4_star_3(
                        tmp_7.create(|dst| {
                            ffi::invert_2(dst, this.add(SKY_EDITOR_M_VIEWING_TRANSFORM));
                        }),
                        this.add(SKY_EDITOR_TRANSLATION_OFFSET),
                    )
                    .store(dst);
                }))
                .store(this.add(SKY_EDITOR_TRANSLATION_OFFSET));
            }
        } else {
            if *this.add(SKY_EDITOR_M_SUN_TRANSLATING).cast::<bool>() {
                if *(array_element::<4>(mouse.add(MOUSE_MOUSE_DOWN), LEFT as isize)).cast::<i32>()
                    != 0i32
                {
                    {
                        let tmp_9 = std::pin::pin!(Storage::<16>::new(None));
                        let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_11 = std::pin::pin!(Storage::<12>::new(None));
                        ffi::sky_editor_place_sun(
                            this,
                            tmp_11.create(|dst| {
                                view::Components::<3>::load(ffi::camera_get_mouse_ray(
                                    ffi::active_cameras_get(),
                                ))
                                .add(view::Components::<3>::load(tmp_10.create(|dst| {
                                    ffi::vec4_xyz(
                                        dst,
                                        tmp_9.create(|dst| {
                                            ffi::mat4_star_3(
                                                this.add(SKY_EDITOR_M_VIEWING_TRANSFORM),
                                                this.add(SKY_EDITOR_TRANSLATION_OFFSET),
                                            )
                                            .store(dst);
                                        }),
                                    );
                                })))
                                .store(dst);
                            }),
                        );
                    }
                } else {
                    {
                        let tmp_12 = std::pin::pin!(Storage::<16>::new(None));
                        let tmp_13 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_14 = std::pin::pin!(Storage::<12>::new(None));
                        ffi::sky_editor_place_sun(
                            this,
                            tmp_14.create(|dst| {
                                view::Components::<3>::load(ffi::camera_get_mouse_ray(
                                    ffi::active_cameras_get(),
                                ))
                                .add(view::Components::<3>::load(tmp_13.create(|dst| {
                                    ffi::vec4_xyz(
                                        dst,
                                        tmp_12.create(|dst| {
                                            ffi::mat4_star_3(
                                                this.add(SKY_EDITOR_M_VIEWING_TRANSFORM),
                                                this.add(SKY_EDITOR_TRANSLATION_OFFSET),
                                            )
                                            .store(dst);
                                        }),
                                    );
                                })))
                                .store(dst);
                            }),
                        );
                    }
                    *this.add(SKY_EDITOR_M_SUN_TRANSLATING).cast::<bool>() = false;
                    ffi::sky_editor_handle_transformation_stopped(this);
                }
            }
        }
        *ffi::global_shadow_cache_dirty().cast::<bool>() = true;
        *ffi::global_shadow_cache_dirty_sun_moved().cast::<bool>() = true;
    }
}

// SkyEditor::HandleSunScale
pub(crate) unsafe extern "C" fn sky_editor_handle_sun_scale(this: Ptr, angle_from_sun: f32) {
    unsafe {
        let mouse: Ptr = ffi::input_get_mouse(ffi::input_instance());
        if (!(*this.add(SKY_EDITOR_M_SUN_SCALING).cast::<bool>())
            && (*(array_element::<4>(mouse.add(MOUSE_MOUSE_DOWN), LEFT as isize)).cast::<i32>()
                == (CLICKED as i32)))
            && *this.add(SKY_EDITOR_M_SUN_SELECTED).cast::<bool>()
        {
            ffi::sky_editor_handle_transformation_started(this);
            *this.add(SKY_EDITOR_M_SUN_SCALING).cast::<bool>() = true;
            *this.add(SKY_EDITOR_SCALE_ANGLE_ZERO).cast::<f32>() = angle_from_sun;
            if *ffi::active_cameras_get()
                .add(CAMERA_M_CAMERA_OBJECT)
                .cast::<Ptr>()
                != NULL
            {
                ffi::camera_object_ignore_mouse_input(
                    *ffi::active_cameras_get()
                        .add(CAMERA_M_CAMERA_OBJECT)
                        .cast::<Ptr>(),
                    true,
                );
            }
        } else {
            if *this.add(SKY_EDITOR_M_SUN_SCALING).cast::<bool>() {
                if *(array_element::<4>(mouse.add(MOUSE_MOUSE_DOWN), LEFT as isize)).cast::<i32>()
                    != 0i32
                {
                    if *this.add(SKY_EDITOR_SCALE_ANGLE_ZERO).cast::<f32>() != (0i32 as f32) {
                        let factor: f32 =
                            angle_from_sun / *this.add(SKY_EDITOR_SCALE_ANGLE_ZERO).cast::<f32>();
                        ffi::sky_editor_scale_sun(this, factor);
                        *this.add(SKY_EDITOR_SCALE_ANGLE_ZERO).cast::<f32>() = angle_from_sun;
                    }
                } else {
                    if *this.add(SKY_EDITOR_SCALE_ANGLE_ZERO).cast::<f32>() != (0i32 as f32) {
                        let factor_2: f32 =
                            angle_from_sun / *this.add(SKY_EDITOR_SCALE_ANGLE_ZERO).cast::<f32>();
                        ffi::sky_editor_scale_sun(this, factor_2);
                        *this.add(SKY_EDITOR_SCALE_ANGLE_ZERO).cast::<f32>() = angle_from_sun;
                    }
                    *this.add(SKY_EDITOR_M_SUN_SCALING).cast::<bool>() = false;
                    if *ffi::active_cameras_get()
                        .add(CAMERA_M_CAMERA_OBJECT)
                        .cast::<Ptr>()
                        != NULL
                    {
                        ffi::camera_object_ignore_mouse_input(
                            *ffi::active_cameras_get()
                                .add(CAMERA_M_CAMERA_OBJECT)
                                .cast::<Ptr>(),
                            false,
                        );
                    }
                    ffi::sky_editor_handle_transformation_stopped(this);
                }
            }
        }
    }
}

// GetSignedAngleBetween
pub(crate) unsafe extern "C" fn get_signed_angle_between(n: Ptr, v1: Ptr, v2: Ptr) -> f32 {
    unsafe {
        let a_storage = std::pin::pin!(Storage::<12>::new(None));
        let a = a_storage.create(|dst| {
            ffi::normalize(dst, v1);
        });
        let b_storage = std::pin::pin!(Storage::<12>::new(None));
        let b = b_storage.create(|dst| {
            ffi::normalize(dst, v2);
        });
        let mut d: f32 = view::Components::<3>::load(a).dot(view::Components::<3>::load(b));
        d = crate::math::scalar::clamp(d, -1.0f32, 1.0f32);
        if d != 0.0f32 {
            let c_storage = std::pin::pin!(Storage::<16>::new(None));
            let c = {
                let tmp = std::pin::pin!(Storage::<12>::new(None));
                c_storage.create(|dst| {
                    ({
                        let v = view::Components::<3>::load(tmp.create(|dst| {
                            view::Components::<3>::load(a)
                                .cross(view::Components::<3>::load(b))
                                .store(dst);
                        }))
                        .0;
                        view::Components::<4>([v[0], v[1], v[2], 1.0])
                    })
                    .store(dst);
                })
            };
            {
                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                crate::math::scalar::RAD_TO_DEG
                    * ffi::atan2f(
                        view::Components::<4>::load(tmp_3.create(|dst| {
                            ({
                                let v = view::Components::<3>::load(tmp_2.create(|dst| {
                                    ffi::normalize(dst, n);
                                }))
                                .0;
                                view::Components::<4>([v[0], v[1], v[2], 1.0])
                            })
                            .store(dst);
                        }))
                        .dot(view::Components::<4>::load(c)),
                        d,
                    )
            }
        } else {
            0.0f32
        }
    }
}

// SkyEditor::HandleSunRotate
pub(crate) unsafe extern "C" fn sky_editor_handle_sun_rotate(
    this: Ptr,
    _angle_from_sun: f32,
    mouseray: Ptr,
    cursor: Ptr,
) {
    unsafe {
        let mouse: Ptr = ffi::input_get_mouse(ffi::input_instance());
        if (!(*this.add(SKY_EDITOR_M_SUN_ROTATING).cast::<bool>())
            && (*(array_element::<4>(mouse.add(MOUSE_MOUSE_DOWN), LEFT as isize)).cast::<i32>()
                == (CLICKED as i32)))
            && *this.add(SKY_EDITOR_M_SUN_SELECTED).cast::<bool>()
        {
            ffi::sky_editor_handle_transformation_started(this);
            *this.add(SKY_EDITOR_M_SUN_ROTATING).cast::<bool>() = true;
            let dir_storage = std::pin::pin!(Storage::<12>::new(None));
            let dir = {
                let tmp = std::pin::pin!(Storage::<12>::new(None));
                dir_storage.create(|dst| {
                    ffi::normalize(
                        dst,
                        tmp.create(|dst| {
                            view::Components::<3>::load(mouseray)
                                .sub(view::Components::<3>::load(this.add(SKY_EDITOR_SUN_DIR)))
                                .store(dst);
                        }),
                    );
                })
            };
            ffi::game_cursor_set_cursor(cursor, ROTATE_CIRCLE_CURSOR);
            ffi::game_cursor_set_rotation(
                cursor,
                90_f32 - *this.add(SKY_EDITOR_M_SUN_COLOR_ANGLE).cast::<f32>(),
            );
            view::Components::<3>::load(dir).store(this.add(SKY_EDITOR_ROTATION_ZERO));
            if *ffi::active_cameras_get()
                .add(CAMERA_M_CAMERA_OBJECT)
                .cast::<Ptr>()
                != NULL
            {
                ffi::camera_object_ignore_mouse_input(
                    *ffi::active_cameras_get()
                        .add(CAMERA_M_CAMERA_OBJECT)
                        .cast::<Ptr>(),
                    true,
                );
            }
        } else {
            if *this.add(SKY_EDITOR_M_SUN_ROTATING).cast::<bool>() {
                if *(array_element::<4>(mouse.add(MOUSE_MOUSE_DOWN), LEFT as isize)).cast::<i32>()
                    != 0i32
                {
                    let dir_2_storage = std::pin::pin!(Storage::<12>::new(None));
                    let dir_2 = {
                        let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                        dir_2_storage.create(|dst| {
                            ffi::normalize(
                                dst,
                                tmp_2.create(|dst| {
                                    view::Components::<3>::load(mouseray)
                                        .sub(view::Components::<3>::load(
                                            this.add(SKY_EDITOR_SUN_DIR),
                                        ))
                                        .store(dst);
                                }),
                            );
                        })
                    };
                    let angle: f32 = -(ffi::get_signed_angle_between(
                        this.add(SKY_EDITOR_SUN_DIR),
                        dir_2,
                        this.add(SKY_EDITOR_ROTATION_ZERO),
                    ));
                    ffi::sky_editor_rotate_sun(this, angle);
                    ffi::game_cursor_set_rotation(
                        cursor,
                        90_f32 - *this.add(SKY_EDITOR_M_SUN_COLOR_ANGLE).cast::<f32>(),
                    );
                    view::Components::<3>::load(dir_2).store(this.add(SKY_EDITOR_ROTATION_ZERO));
                } else {
                    let dir_3_storage = std::pin::pin!(Storage::<12>::new(None));
                    let dir_3 = {
                        let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                        dir_3_storage.create(|dst| {
                            ffi::normalize(
                                dst,
                                tmp_3.create(|dst| {
                                    view::Components::<3>::load(mouseray)
                                        .sub(view::Components::<3>::load(
                                            this.add(SKY_EDITOR_SUN_DIR),
                                        ))
                                        .store(dst);
                                }),
                            );
                        })
                    };
                    let angle_2: f32 = -(ffi::get_signed_angle_between(
                        this.add(SKY_EDITOR_SUN_DIR),
                        dir_3,
                        this.add(SKY_EDITOR_ROTATION_ZERO),
                    ));
                    ffi::sky_editor_rotate_sun(this, angle_2);
                    ffi::game_cursor_set_rotation(cursor, 0i32 as f32);
                    ffi::game_cursor_set_cursor(cursor, ROTATE_CIRCLE_CURSOR);
                    view::Components::<3>::load(dir_3).store(this.add(SKY_EDITOR_ROTATION_ZERO));
                    *this.add(SKY_EDITOR_M_SUN_ROTATING).cast::<bool>() = false;
                    if *ffi::active_cameras_get()
                        .add(CAMERA_M_CAMERA_OBJECT)
                        .cast::<Ptr>()
                        != NULL
                    {
                        ffi::camera_object_ignore_mouse_input(
                            *ffi::active_cameras_get()
                                .add(CAMERA_M_CAMERA_OBJECT)
                                .cast::<Ptr>(),
                            false,
                        );
                    }
                    ffi::sky_editor_handle_transformation_stopped(this);
                }
            }
        }
    }
}

// SkyEditor::HandleTransformationStarted
pub(crate) unsafe extern "C" fn sky_editor_handle_transformation_started(this: Ptr) {
    unsafe {
        *((*((*this.add(SKY_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
            .cast::<Ptr>())
        .add(MAP_EDITOR_STATE))
        .cast::<u32>() = K_SKY_DRAG;
    }
}

// SkyEditor::HandleTransformationStopped
pub(crate) unsafe extern "C" fn sky_editor_handle_transformation_stopped(this: Ptr) {
    unsafe {
        *((*((*this.add(SKY_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
            .cast::<Ptr>())
        .add(MAP_EDITOR_STATE))
        .cast::<u32>() = K_IDLE;
        ffi::sky_lighting_changed(
            *((*this.add(SKY_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_SKY)).cast::<Ptr>(),
            *((*this.add(SKY_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_TERRAIN_OBJECT))
                .cast::<Ptr>()
                != NULL,
        );
        ffi::map_editor_queue_save_history_state(
            *((*this.add(SKY_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                .cast::<Ptr>(),
        );
    }
}

// SkyEditor::SaveSky
pub(crate) unsafe extern "C" fn sky_editor_save_sky(this: Ptr, root: Ptr) {
    unsafe {
        let sky: Ptr = ffi::new_ti_xml_element(c_text(c"Sky"));
        ffi::ti_xml_node_link_end_child(root, sky);
        let mut sky_el: Ptr = NULL;
        sky_el = ffi::new_ti_xml_element(c_text(c"DomeTexture"));
        ffi::ti_xml_node_link_end_child(
            sky_el,
            ffi::new_ti_xml_text(
                view::characters(
                    (*((*this.add(SKY_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_SKY))
                        .cast::<Ptr>())
                    .add(SKY_DOME_TEXTURE_NAME),
                )
                .first,
            ),
        );
        ffi::ti_xml_node_link_end_child(sky, sky_el);
        let num1_storage = std::pin::pin!(Storage::<392>::new(Some(ffi::drop_basic_stringstream)));
        let num1 = num1_storage.create(|dst| {
            ffi::init_basic_stringstream(dst);
        });
        let num_string_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let num_string = num_string_storage.create(|dst| {
            ffi::init_basic_string_2(dst);
        });
        ffi::basic_ostream_append(
            num1.add(16),
            *this.add(SKY_EDITOR_M_SUN_ANGULAR_RAD).cast::<f32>(),
        );
        sky_el = ffi::new_ti_xml_element(c_text(c"SunAngularRad"));
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                num_string,
                tmp.create(|dst| {
                    ffi::basic_stringstream_str(dst, num1);
                }),
            );
        }
        ffi::ti_xml_node_link_end_child(
            sky_el,
            ffi::new_ti_xml_text(view::characters(num_string).first),
        );
        ffi::ti_xml_node_link_end_child(sky, sky_el);
        let num2_storage = std::pin::pin!(Storage::<392>::new(Some(ffi::drop_basic_stringstream)));
        let num2 = num2_storage.create(|dst| {
            ffi::init_basic_stringstream(dst);
        });
        ffi::basic_ostream_append(
            num2.add(16),
            ffi::convert_to_first_cycle(
                *this.add(SKY_EDITOR_M_SUN_COLOR_ANGLE).cast::<f32>(),
                360.0f32,
            ),
        );
        sky_el = ffi::new_ti_xml_element(c_text(c"SunColorAngle"));
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                num_string,
                tmp_2.create(|dst| {
                    ffi::basic_stringstream_str(dst, num2);
                }),
            );
        }
        ffi::ti_xml_node_link_end_child(
            sky_el,
            ffi::new_ti_xml_text(view::characters(num_string).first),
        );
        ffi::ti_xml_node_link_end_child(sky, sky_el);
        sky_el = ffi::new_ti_xml_element(c_text(c"RayToSun"));
        ffi::ti_xml_element_set_double_attribute(
            sky_el,
            c_text(c"r0"),
            *(this
                .add(SKY_EDITOR_SUN_DIR)
                .wrapping_offset((0i32 as isize).wrapping_mul(4)))
            .cast::<f32>() as f64,
        );
        ffi::ti_xml_element_set_double_attribute(
            sky_el,
            c_text(c"r1"),
            *(this
                .add(SKY_EDITOR_SUN_DIR)
                .wrapping_offset((1i32 as isize).wrapping_mul(4)))
            .cast::<f32>() as f64,
        );
        ffi::ti_xml_element_set_double_attribute(
            sky_el,
            c_text(c"r2"),
            *(this
                .add(SKY_EDITOR_SUN_DIR)
                .wrapping_offset((2i32 as isize).wrapping_mul(4)))
            .cast::<f32>() as f64,
        );
        ffi::ti_xml_node_link_end_child(sky, sky_el);
    }
}

// SkyEditor::PlaceSun
pub(crate) unsafe extern "C" fn sky_editor_place_sun(this: Ptr, dir: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                ffi::normalize(dst, dir);
            }))
            .store(this.add(SKY_EDITOR_SUN_DIR));
        }
        view::Components::<3>::load(this.add(SKY_EDITOR_SUN_DIR)).store(
            ((*this.add(SKY_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_PRIMARY_LIGHT))
                .add(SCENE_LIGHT_POS),
        );
        view::Components::<3>::load(this.add(SKY_EDITOR_SUN_DIR))
            .store((*this.add(SKY_EDITOR_FLARE).cast::<Ptr>()).add(FLARE_POSITION));
        *this.add(SKY_EDITOR_M_LIGHTING_CHANGED).cast::<bool>() = true;
    }
}

// SkyEditor::ScaleSun
pub(crate) unsafe extern "C" fn sky_editor_scale_sun(this: Ptr, factor: f32) {
    unsafe {
        let mut new_angular_rad: f32 =
            *this.add(SKY_EDITOR_M_SUN_ANGULAR_RAD).cast::<f32>() * factor;
        new_angular_rad = crate::math::scalar::clamp(
            new_angular_rad,
            crate::math::lighting::MIN_ANGLE,
            crate::math::lighting::MAX_ANGLE,
        );
        *this.add(SKY_EDITOR_M_SUN_ANGULAR_RAD).cast::<f32>() = new_angular_rad;
        // scale brightness to be proportional to sun's surface area
        ffi::sky_editor_calc_brightness_from_angular_rad(this);
        *((*this.add(SKY_EDITOR_FLARE).cast::<Ptr>()).add(FLARE_DIFFUSE)).cast::<f32>() =
            *this.add(SKY_EDITOR_M_SUN_BRIGHTNESS).cast::<f32>();
        *(((*this.add(SKY_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_PRIMARY_LIGHT))
            .add(SCENE_LIGHT_INTENSITY))
        .cast::<f32>() = 1.0f32;
        if *this.add(SKY_EDITOR_M_SUN_BRIGHTNESS).cast::<f32>() > crate::math::lighting::NO_GLARE {
            let range: f32 =
                crate::math::lighting::MAX_BRIGHTNESS - crate::math::lighting::NO_GLARE;
            let intensity: f32 = {
                crate::math::scalar::maximum::<f32>(
                    0.0f32,
                    1.0f32
                        - ((*this.add(SKY_EDITOR_M_SUN_BRIGHTNESS).cast::<f32>()
                            - crate::math::lighting::NO_GLARE)
                            / range),
                )
            };
            *(((*this.add(SKY_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_PRIMARY_LIGHT))
                .add(SCENE_LIGHT_INTENSITY))
            .cast::<f32>() = intensity;
        }
        if *this.add(SKY_EDITOR_M_SUN_BRIGHTNESS).cast::<f32>() < crate::math::lighting::SHARP_GLARE
        {
            let range_2: f32 =
                crate::math::lighting::SHARP_GLARE - crate::math::lighting::MIN_BRIGHTNESS;
            let intensity_2: f32 = {
                crate::math::scalar::maximum::<f32>(
                    0.0f32,
                    1.0f32
                        + (((crate::math::lighting::SHARP_GLARE
                            - *this.add(SKY_EDITOR_M_SUN_BRIGHTNESS).cast::<f32>())
                            * 2.0f32)
                            / range_2),
                )
            };
            *(((*this.add(SKY_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_PRIMARY_LIGHT))
                .add(SCENE_LIGHT_INTENSITY))
            .cast::<f32>() = intensity_2;
        }
    }
}

// SkyEditor::RotateSun
pub(crate) unsafe extern "C" fn sky_editor_rotate_sun(this: Ptr, angle: f32) {
    unsafe {
        {
            let place = this.add(SKY_EDITOR_M_SUN_COLOR_ANGLE);
            *place.cast::<f32>() = *place.cast::<f32>() + angle;
        };
        let rgb_storage = std::pin::pin!(Storage::<12>::new(None));
        let rgb = rgb_storage.create(|dst| {
            ffi::sky_editor_calc_color_from_angle(
                this,
                *this.add(SKY_EDITOR_M_SUN_COLOR_ANGLE).cast::<f32>(),
            )
            .store(dst);
        });
        view::Components::<3>::load(rgb).store(
            ((*this.add(SKY_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_PRIMARY_LIGHT))
                .add(SCENE_LIGHT_COLOR),
        );
        view::Components::<3>::load(rgb)
            .store((*this.add(SKY_EDITOR_FLARE).cast::<Ptr>()).add(FLARE_COLOR));
    }
}

// SkyEditor::CalcBrightnessFromAngularRad
pub(crate) unsafe extern "C" fn sky_editor_calc_brightness_from_angular_rad(this: Ptr) {
    unsafe {
        let size: f32 = ffi::std_tan(*this.add(SKY_EDITOR_M_SUN_ANGULAR_RAD).cast::<f32>());
        *this.add(SKY_EDITOR_M_SUN_BRIGHTNESS).cast::<f32>() =
            (size * size) * crate::math::lighting::BRIGHTNESS;
    }
}

// SkyEditor::CalcColorFromAngle
pub(crate) unsafe extern "C" fn sky_editor_calc_color_from_angle(
    _this: Ptr,
    angle: f32,
) -> crate::view::Components<3> {
    let phase = unsafe { ffi::convert_to_first_cycle(angle, 360.0) };
    crate::math::lighting::sky_color(phase)
}

// SkyEditor::SaveHistoryState
pub(crate) unsafe extern "C" fn sky_editor_save_history_state(
    this: Ptr,
    chunk_list: Ptr,
    state_id: i32,
) {
    unsafe {
        let saved_chunk_storage = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_saved_chunk)));
        let saved_chunk = saved_chunk_storage.create(|dst| {
            ffi::init_saved_chunk(dst);
        });
        *saved_chunk.add(SAVED_CHUNK_OBJ_ID).cast::<i32>() = 0i32;
        *saved_chunk.add(SAVED_CHUNK_TYPE).cast::<u32>() = SKY_EDITOR;
        ffi::entity_description_add_float(
            saved_chunk.add(SAVED_CHUNK_DESC),
            EDF_SUN_RADIUS,
            this.add(SKY_EDITOR_M_SUN_ANGULAR_RAD),
        );
        ffi::entity_description_add_float(
            saved_chunk.add(SAVED_CHUNK_DESC),
            EDF_SUN_COLOR_ANGLE,
            this.add(SKY_EDITOR_M_SUN_COLOR_ANGLE),
        );
        ffi::entity_description_add_vec3(
            saved_chunk.add(SAVED_CHUNK_DESC),
            EDF_SUN_DIRECTION,
            this.add(SKY_EDITOR_SUN_DIR),
        );
        ffi::add_chunk_to_history(chunk_list, state_id, saved_chunk);
    }
}

// SkyEditor::ReadChunk
pub(crate) unsafe extern "C" fn sky_editor_read_chunk(this: Ptr, the_chunk: Ptr) -> bool {
    unsafe {
        let mut something_changed: bool = false;
        let desc: Ptr = the_chunk.add(SAVED_CHUNK_DESC);
        {
            let range1: Ptr = desc.add(ENTITY_DESCRIPTION_FIELDS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let field: Ptr = view::cursor(begin1);
                    {
                        'choice_2: {
                            match *field.add(ENTITY_DESCRIPTION_FIELD_TYPE).cast::<i32>() {
                                key if key == (EDF_SUN_RADIUS as i32) => {
                                    {
                                        let old_m_sun_angular_rad: f32 =
                                            *this.add(SKY_EDITOR_M_SUN_ANGULAR_RAD).cast::<f32>();
                                        ffi::memread(
                                            this.add(SKY_EDITOR_M_SUN_ANGULAR_RAD),
                                            4u64,
                                            1i32 as u64,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                        if *this.add(SKY_EDITOR_M_SUN_ANGULAR_RAD).cast::<f32>()
                                            != old_m_sun_angular_rad
                                        {
                                            something_changed = true;
                                        }
                                        break 'choice_2;
                                    }
                                    {
                                        let mut old_m_sun_color_angle: f32 =
                                            *this.add(SKY_EDITOR_M_SUN_COLOR_ANGLE).cast::<f32>();
                                        ffi::memread(
                                            this.add(SKY_EDITOR_M_SUN_COLOR_ANGLE),
                                            4u64,
                                            1i32 as u64,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                        if *this.add(SKY_EDITOR_M_SUN_COLOR_ANGLE).cast::<f32>()
                                            != old_m_sun_color_angle
                                        {
                                            something_changed = true;
                                        }
                                        break 'choice_2;
                                    }
                                    {
                                        let old_m_sun_ray_storage =
                                            std::pin::pin!(Storage::<12>::new(None));
                                        let old_m_sun_ray = old_m_sun_ray_storage.create(|dst| {
                                            copy_bytes(this.add(SKY_EDITOR_SUN_DIR), dst, 12);
                                        });
                                        ffi::memread(
                                            this.add(SKY_EDITOR_SUN_DIR).add(VEC3_ENTRIES),
                                            4u64,
                                            3i32 as u64,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                        if view::Components::<3>::load(this.add(SKY_EDITOR_SUN_DIR))
                                            .0
                                            != view::Components::<3>::load(old_m_sun_ray).0
                                        {
                                            something_changed = true;
                                        }
                                        break 'choice_2;
                                    }
                                }
                                key if key == (EDF_SUN_COLOR_ANGLE as i32) => {
                                    {
                                        let old_m_sun_color_angle: f32 =
                                            *this.add(SKY_EDITOR_M_SUN_COLOR_ANGLE).cast::<f32>();
                                        ffi::memread(
                                            this.add(SKY_EDITOR_M_SUN_COLOR_ANGLE),
                                            4u64,
                                            1i32 as u64,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                        if *this.add(SKY_EDITOR_M_SUN_COLOR_ANGLE).cast::<f32>()
                                            != old_m_sun_color_angle
                                        {
                                            something_changed = true;
                                        }
                                        break 'choice_2;
                                    }
                                    {
                                        let old_m_sun_ray_storage_2 =
                                            std::pin::pin!(Storage::<12>::new(None));
                                        let old_m_sun_ray = old_m_sun_ray_storage_2.create(|dst| {
                                            copy_bytes(this.add(SKY_EDITOR_SUN_DIR), dst, 12);
                                        });
                                        ffi::memread(
                                            this.add(SKY_EDITOR_SUN_DIR).add(VEC3_ENTRIES),
                                            4u64,
                                            3i32 as u64,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                        if view::Components::<3>::load(this.add(SKY_EDITOR_SUN_DIR))
                                            .0
                                            != view::Components::<3>::load(old_m_sun_ray).0
                                        {
                                            something_changed = true;
                                        }
                                        break 'choice_2;
                                    }
                                }
                                key if key == (EDF_SUN_DIRECTION as i32) => {
                                    let old_m_sun_ray_storage_3 =
                                        std::pin::pin!(Storage::<12>::new(None));
                                    let old_m_sun_ray = old_m_sun_ray_storage_3.create(|dst| {
                                        copy_bytes(this.add(SKY_EDITOR_SUN_DIR), dst, 12);
                                    });
                                    ffi::memread(
                                        this.add(SKY_EDITOR_SUN_DIR).add(VEC3_ENTRIES),
                                        4u64,
                                        3i32 as u64,
                                        field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                    );
                                    if view::Components::<3>::load(this.add(SKY_EDITOR_SUN_DIR)).0
                                        != view::Components::<3>::load(old_m_sun_ray).0
                                    {
                                        something_changed = true;
                                    }
                                    break 'choice_2;
                                }
                                _ => {}
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 32);
            }
        }
        if something_changed {
            ffi::sky_editor_place_sun(this, this.add(SKY_EDITOR_SUN_DIR));
            ffi::sky_editor_scale_sun(this, 1.0f32);
            ffi::sky_editor_rotate_sun(this, 0.0f32);
        }
        something_changed
    }
}

// SkyEditor::ApplySkyInfo
pub(crate) unsafe extern "C" fn sky_editor_apply_sky_info(this: Ptr, si: Ptr) {
    unsafe {
        ffi::basic_string_assign_2(
            (*((*this.add(SKY_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_SKY))
                .cast::<Ptr>())
            .add(SKY_DOME_TEXTURE_NAME),
            si.add(SKY_INFO_DOME_TEXTURE_PATH),
        );
        ffi::sky_editor_place_sun(this, si.add(SKY_INFO_RAY_TO_SUN));
        *this.add(SKY_EDITOR_M_SUN_ANGULAR_RAD).cast::<f32>() =
            *si.add(SKY_INFO_SUN_ANGULAR_RAD).cast::<f32>();
        ffi::sky_editor_scale_sun(this, 1.0f32);
        ffi::sky_editor_rotate_sun(this, *si.add(SKY_INFO_SUN_COLOR_ANGLE).cast::<f32>());
        ffi::basic_string_assign_2(
            (*((*this.add(SKY_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_SKY))
                .cast::<Ptr>())
            .add(SKY_LEVEL_NAME),
            (*this.add(SKY_EDITOR_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_LEVEL_NAME),
        );
        *this.add(SKY_EDITOR_M_LIGHTING_CHANGED).cast::<bool>() = false;
    }
}
