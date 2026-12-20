//! Objects/reflectioncaptureobject from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: reflectioncaptureobject.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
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
#[path = "bindings/reflectioncaptureobject.rs"]
mod ffi;
use crate::{NULL, OnceValue, Ptr, Storage, c_text, view, zero_bytes};

const OBJECT_OBJ_FILE: usize = 144;
const OBJECT_SP: usize = 360;
const REFLECTION_CAPTURE_OBJECT_DIRTY: usize = 648;
const OBJECT_BOX: usize = 64;
const BOX_DIMS: usize = 12;
const OBJECT_SCENEGRAPH: usize = 344;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const REFLECTION_CAPTURE_OBJECT_CUBE_MAP_REF: usize = 652;
const MAP_EDITOR_STATE: usize = 0;
const GL_STATE_BLEND: usize = 2;
const GL_STATE_CULL_FACE: usize = 1;
const GL_STATE_DEPTH_TEST: usize = 0;
const GL_STATE_DEPTH_WRITE: usize = 3;
const SCENE_GRAPH_LIGHT_PROBE_COLLECTION: usize = 272;
const LIGHT_PROBE_COLLECTION_PROBE_MODEL_ID: usize = 296;
const MODEL_VBO_LOADED: usize = 404;
const MODEL_VBO_VERTICES: usize = 408;
const MODEL_VBO_FACES: usize = 548;
const MODEL_FACES: usize = 200;
const REFLECTION_CAPTURE_OBJECT_AVG_COLOR: usize = 656;
const ENTITY_DESCRIPTION_FIELDS: usize = 24;
const ENTITY_DESCRIPTION_FIELD_TYPE: usize = 0;
const ENTITY_DESCRIPTION_FIELD_DATA: usize = 8;
const REFLECTION_CAPTURE_OBJECT: u32 = 41u32;
const K_IN_GAME: u32 = 0u32;
const K_EDITOR_CAMERA: u32 = 1u32;
const EDF_GI_COEFFICIENTS: u32 = 29u32;

// ReflectionCaptureObject::Initialize
pub(crate) unsafe extern "C" fn reflection_capture_object_initialize(this: Ptr) -> bool {
    unsafe {
        ffi::basic_string_assign(
            this.add(OBJECT_OBJ_FILE),
            c_text(c"reflection_capture_object"),
        );
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_as_add_int_checkbox(
                this.add(OBJECT_SP),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Global"));
                }),
                false,
            );
        }
        true
    }
}

// ReflectionCaptureObject::Moved
pub(crate) unsafe extern "C" fn reflection_capture_object_moved(this: Ptr, type_value: u32) {
    unsafe {
        ffi::object_moved(this, type_value);
        *this.add(REFLECTION_CAPTURE_OBJECT_DIRTY).cast::<bool>() = true;
    }
}

// ReflectionCaptureObject::Dispose
pub(crate) unsafe extern "C" fn reflection_capture_object_dispose(this: Ptr) {
    unsafe {
        ffi::object_dispose(this);
    }
}

// ReflectionCaptureObject::ReflectionCaptureObject
pub(crate) unsafe extern "C" fn initialize_reflection_capture_object_reflection_capture_object(
    this: Ptr,
) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                (view::Components::<3>::splat(2.0f32)).store(dst);
            }))
            .store(this.add(OBJECT_BOX).add(BOX_DIMS));
        }
    }
}

// ReflectionCaptureObject::Draw
pub(crate) unsafe extern "C" fn reflection_capture_object_draw(this: Ptr) {
    unsafe {
        if *ffi::global_g_debug_runtime_disable_reflection_capture_object_draw().cast::<bool>() {
            return;
        }
        if (((ffi::map_editor_is_type_enabled(
            *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                .cast::<Ptr>(),
            REFLECTION_CAPTURE_OBJECT,
        ) && ffi::texture_ref_valid(this.add(REFLECTION_CAPTURE_OBJECT_CUBE_MAP_REF)))
            && !(ffi::graphics_media_mode(ffi::graphics_instance())))
            && ((*((*((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                .cast::<Ptr>())
            .add(MAP_EDITOR_STATE))
            .cast::<u32>() as i32)
                != (K_IN_GAME as i32)))
            && (ffi::camera_get_flags(ffi::active_cameras_get()) == (K_EDITOR_CAMERA as i32))
        {
            let _p73 = crate::graphics::frame_timers::gpu_zone(c"ReflectionCaptureObject::Draw");
            let shaders: Ptr = ffi::shaders_instance();
            let graphics: Ptr = ffi::graphics_instance();
            let gl_state_storage = std::pin::pin!(Storage::<20>::new(None));
            let gl_state = gl_state_storage.create(|dst| {
                ffi::init_gl_state(dst);
            });
            *gl_state.add(GL_STATE_BLEND).cast::<bool>() = false;
            *gl_state.add(GL_STATE_CULL_FACE).cast::<bool>() = true;
            *gl_state.add(GL_STATE_DEPTH_TEST).cast::<bool>() = true;
            *gl_state.add(GL_STATE_DEPTH_WRITE).cast::<bool>() = true;
            ffi::graphics_set_gl_state(graphics, gl_state);
            let shader_id: i32 = {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_return_program(
                    shaders,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"reflectioncapture"));
                    }),
                )
            };
            ffi::shaders_set_program(shaders, shader_id);
            let camera: Ptr = ffi::active_cameras_get();
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                ffi::shaders_set_uniform_vec3(
                    shaders,
                    tmp_2.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"cam_pos"));
                    }),
                    tmp_3.create(|dst| {
                        ffi::camera_get_pos(camera).store(dst);
                    }),
                );
            }
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::shaders_set_uniform_mat4(
                    shaders,
                    tmp_4.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"model_mat"));
                    }),
                    ffi::mat4_as_const_float(ffi::object_get_transform(this)),
                );
            }
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_6 = std::pin::pin!(Storage::<64>::new(None));
                ffi::shaders_set_uniform_mat4(
                    shaders,
                    tmp_5.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"view_mat"));
                    }),
                    ffi::mat4_as_const_float(tmp_6.create(|dst| {
                        ffi::camera_get_view_matrix(dst, camera);
                    })),
                );
            }
            {
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_8 = std::pin::pin!(Storage::<64>::new(None));
                ffi::shaders_set_uniform_mat4(
                    shaders,
                    tmp_7.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"proj_mat"));
                    }),
                    ffi::mat4_as_const_float(tmp_8.create(|dst| {
                        ffi::camera_get_proj_matrix(dst, camera);
                    })),
                );
            }
            ffi::textures_bind_texture(
                ffi::textures_instance(),
                this.add(REFLECTION_CAPTURE_OBJECT_CUBE_MAP_REF),
            );
            let probe_model: Ptr = ffi::models_get_model(
                ffi::models_instance(),
                *(((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION))
                .add(LIGHT_PROBE_COLLECTION_PROBE_MODEL_ID))
                .cast::<i32>(),
            );
            if !(*probe_model.add(MODEL_VBO_LOADED).cast::<bool>()) {
                ffi::model_create_vbo(probe_model);
            }
            // Overgrowth Online (GL 4.6 stage 2.4): the probe sphere (positions only)
            static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
            let layout = ONCE_LAYOUT.get(|dst| {
                ffi::init_vertex_layout(dst);
            });
            if ffi::vertex_layout_count(layout) == 0i32 {
                ffi::vertex_layout_add(layout, c_text(c"vertex"), 0i32 as u32, 3i32);
            }
            let vbos_storage = std::pin::pin!(Storage::<8>::new(None));
            let vbos = vbos_storage.create(|dst| {
                {
                    zero_bytes(dst, 8);
                    *dst.add(0).cast::<Ptr>() = probe_model.add(MODEL_VBO_VERTICES);
                };
            });
            ffi::graphics_begin_vertex_layout(
                graphics,
                layout,
                shader_id,
                vbos,
                ffi::vbo_container_id(probe_model.add(MODEL_VBO_FACES)),
            );
            ffi::graphics_draw_elements(
                graphics,
                4i32 as u32,
                view::elements::<4>(probe_model.add(MODEL_FACES)).len() as u32,
                5125i32 as u32,
                NULL,
            );
            ffi::graphics_end_vertex_layout(graphics);
            ffi::graphics_reset_vertex_attrib_arrays(graphics);
        }
    }
}

// ReflectionCaptureObject::GetDisplayName
pub(crate) unsafe extern "C" fn reflection_capture_object_get_display_name(
    this: Ptr,
    buf: Ptr,
    buf_size: i32,
) {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            view::characters(tmp.create(|dst| {
                ffi::object_get_name(dst, this);
            }))
            .is_empty()
        } {
            ffi::format_string(
                buf,
                buf_size,
                c_text(c"%d: Reflection Capture"),
                ffi::object_get_id(this),
            );
        } else {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::format_string_2(
                    buf,
                    buf_size,
                    c_text(c"%s: Reflection Capture"),
                    view::characters(tmp_2.create(|dst| {
                        ffi::object_get_name(dst, this);
                    }))
                    .first,
                );
            }
        }
    }
}

// ReflectionCaptureObject::GetDesc
pub(crate) unsafe extern "C" fn reflection_capture_object_get_desc(this: Ptr, desc: Ptr) {
    unsafe {
        ffi::object_get_desc(this, desc);
        let data_size: u64 = (18u32 as u64).wrapping_mul(4u64);
        let data_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let data = data_storage.create(|dst| {
            ffi::init_vector(dst, data_size);
        });
        ffi::memcpy(
            view::elements::<1>(data).get(0i32 as u64),
            this.add(REFLECTION_CAPTURE_OBJECT_AVG_COLOR),
            data_size,
        );
        ffi::entity_description_add_data(desc, EDF_GI_COEFFICIENTS, data);
    }
}

// ReflectionCaptureObject::SetFromDesc
pub(crate) unsafe extern "C" fn reflection_capture_object_set_from_desc(
    this: Ptr,
    desc: Ptr,
) -> bool {
    unsafe {
        let ret: bool = ffi::object_set_from_desc(this, desc);
        if ret {
            {
                let range2: Ptr = desc.add(ENTITY_DESCRIPTION_FIELDS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<32>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let field: Ptr = view::cursor(begin2);
                        {
                            'choice_2: {
                                match *field.add(ENTITY_DESCRIPTION_FIELD_TYPE).cast::<i32>() {
                                    key if key == (EDF_GI_COEFFICIENTS as i32) => {
                                        ffi::memcpy(
                                            this.add(REFLECTION_CAPTURE_OBJECT_AVG_COLOR),
                                            view::elements::<1>(
                                                field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                            )
                                            .get(0i32 as u64),
                                            (18u32 as u64).wrapping_mul(4u64),
                                        );
                                        break 'choice_2;
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                    view::advance_cursor(begin2, 32);
                }
            }
        }
        ret
    }
}

pub(in crate::objects) mod lifetime;
