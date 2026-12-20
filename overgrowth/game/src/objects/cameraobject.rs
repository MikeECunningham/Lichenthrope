//! Objects/cameraobject from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: cameraobject.cpp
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
#[path = "bindings/cameraobject.rs"]
mod ffi;
use crate::scripting::angelscript::callable::HostCall;
use crate::{NULL, OnceValue, Ptr, Storage, c_text, view, zero_bytes};

const CAMERA_OBJECT_AS_CONTEXT: usize = 656;
const OBJECT_SCENEGRAPH: usize = 344;
const AS_DATA_SCENEGRAPH: usize = 0;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const MAP_EDITOR_GUI: usize = 8;
const AS_DATA_GUI: usize = 8;
const CAMERA_OBJECT_AS_COLLISIONS: usize = 664;
const CAMERA_OBJECT_VELOCITY: usize = 696;
const CAMERA_OBJECT_CONTROLLED: usize = 648;
const CAMERA_OBJECT_FROZEN: usize = 692;
const CAMERA_OBJECT_IGNORE_MOUSE_INPUT: usize = 712;
const CAMERA_OBJECT_HAS_POSITION_INITIALIZED: usize = 713;
const CAMERA_OBJECT_AS_FUNCS: usize = 716;
const INIT: usize = 0;
const FRAME_SELECTION: usize = 4;
const OBJECT_UPDATE_LIST_ENTRY: usize = 232;
const SDL_ASSERT_DATA_ALWAYS_IGNORE: usize = 0;
const SDL_ASSERT_DATA_TRIGGER_COUNT: usize = 4;
const SDL_ASSERT_DATA_CONDITION: usize = 8;
const SDL_ASSERT_DATA_FILENAME: usize = 16;
const SDL_ASSERT_DATA_LINENUM: usize = 24;
const SDL_ASSERT_DATA_FUNCTION: usize = 32;
const SDL_ASSERT_DATA_NEXT: usize = 40;
const AS_OBJ_REF: u32 = 1u32;
const AS_OBJ_NOHANDLE: u32 = 16u32;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;
const SDL_ASSERTION_RETRY: u32 = 0u32;
const SDL_ASSERTION_BREAK: u32 = 1u32;

// CameraObject::Draw

// Camera cannot see itself
pub(crate) unsafe extern "C" fn camera_object_draw(_this: Ptr) {
    {}
}

// CameraObject::GetDisplayName
pub(crate) unsafe extern "C" fn camera_object_get_display_name(this: Ptr, buf: Ptr, buf_size: i32) {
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
                c_text(c"%d, Camera"),
                ffi::object_get_id(this),
            );
        } else {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::format_string_2(
                    buf,
                    buf_size,
                    c_text(c"%s, Camera"),
                    view::characters(tmp_2.create(|dst| {
                        ffi::object_get_name(dst, this);
                    }))
                    .first,
                );
            }
        }
    }
}

// CameraObject::Update

// Give camera fps controls
pub(crate) unsafe extern "C" fn camera_object_update(this: Ptr, _timestep: f32) {
    unsafe {
        static ONCE_K_UPDATE_STR: OnceValue<32> = OnceValue::new(Some(ffi::drop_basic_string));
        let k_update_str = ONCE_K_UPDATE_STR.get(|dst| {
            ffi::init_basic_string(dst, c_text(c"void Update()"));
        });
        ffi::as_context_call_script_function(
            *this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>(),
            k_update_str,
        );
    }
}

// CameraObject::Reload
pub(crate) unsafe extern "C" fn camera_object_reload(this: Ptr) {
    unsafe {
        ffi::as_context_reload(*this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>());
    }
}

// CameraObject::Initialize
pub(crate) unsafe extern "C" fn camera_object_initialize(this: Ptr) -> bool {
    unsafe {
        let as_data_storage = std::pin::pin!(Storage::<16>::new(None));
        let as_data = as_data_storage.create(|dst| {
            ffi::init_as_data(dst);
        });
        *as_data.add(AS_DATA_SCENEGRAPH).cast::<Ptr>() = *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>();
        *as_data.add(AS_DATA_GUI).cast::<Ptr>() =
            *((*((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                .cast::<Ptr>())
            .add(MAP_EDITOR_GUI))
            .cast::<Ptr>();
        *this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>() =
            ffi::new_as_context(c_text(c"camera_object"), as_data);
        ffi::attach_ui_queries(*this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>());
        ffi::attach_active_camera(*this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>());
        ffi::attach_screen_width(*this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>());
        ffi::attach_physics(*this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>());
        ffi::attach_engine(*this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>());
        ffi::attach_scenegraph(
            *this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>(),
            *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
        );
        ffi::attach_text_canvas_texture_to_as_context(
            *this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>(),
        );
        ffi::attach_level(*this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>());
        ffi::attach_interlevel_data(*this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>());
        ffi::attach_messages(*this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>());
        ffi::attach_token_iterator(*this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>());
        ffi::attach_string_convert(*this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>());
        ffi::attach_online(*this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>());
        *this.add(CAMERA_OBJECT_AS_COLLISIONS).cast::<Ptr>() =
            ffi::new_as_collisions(*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>());
        ffi::as_collisions_attach_to_context(
            *this.add(CAMERA_OBJECT_AS_COLLISIONS).cast::<Ptr>(),
            *this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>(),
        );
        ffi::as_context_register_object_type(
            *this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>(),
            c_text(c"CameraObject"),
            0i32,
            ((AS_OBJ_REF as i32) | (AS_OBJ_NOHANDLE as i32)) as u32,
        );
        ffi::as_context_register_object_property(
            *this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>(),
            c_text(c"CameraObject"),
            c_text(c"vec3 velocity"),
            CAMERA_OBJECT_VELOCITY as i32,
        );
        ffi::as_context_register_object_property(
            *this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>(),
            c_text(c"CameraObject"),
            c_text(c"bool controlled"),
            CAMERA_OBJECT_CONTROLLED as i32,
        );
        ffi::as_context_register_object_property(
            *this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>(),
            c_text(c"CameraObject"),
            c_text(c"bool frozen"),
            CAMERA_OBJECT_FROZEN as i32,
        );
        ffi::as_context_register_object_property(
            *this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>(),
            c_text(c"CameraObject"),
            c_text(c"bool ignore_mouse_input"),
            CAMERA_OBJECT_IGNORE_MOUSE_INPUT as i32,
        );
        ffi::as_context_register_object_property(
            *this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>(),
            c_text(c"CameraObject"),
            c_text(c"bool has_position_initialized"),
            CAMERA_OBJECT_HAS_POSITION_INITIALIZED as i32,
        );
        HostCall::Method(crate::objects::object::translation as *const ()).method(
            *this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>(),
            c"CameraObject",
            c"const vec3& GetTranslation()",
            None,
        );
        HostCall::Method(crate::objects::object::rotation as *const ()).method(
            *this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>(),
            c"CameraObject",
            c"const quaternion& GetRotation()",
            None,
        );
        HostCall::Virtual(crate::scripting::angelscript::callable::OBJECT_TRANSLATION).method(
            *this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>(),
            c"CameraObject",
            c"void SetTranslation(const vec3 &in vec)",
            None,
        );
        HostCall::Virtual(crate::scripting::angelscript::callable::OBJECT_ROTATION).method(
            *this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>(),
            c"CameraObject",
            c"void SetRotation(const quaternion &in quat)",
            None,
        );
        ffi::as_context_docs_close_brace(*this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>());
        ffi::as_context_register_global_property(
            *this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>(),
            c_text(c"CameraObject co"),
            this,
        );
        {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this.add(CAMERA_OBJECT_AS_FUNCS).add(INIT).cast::<i32>() =
                ffi::as_context_register_expected_function(
                    *this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>(),
                    tmp_5.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"void Init()"));
                    }),
                    true,
                );
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *this
                .add(CAMERA_OBJECT_AS_FUNCS)
                .add(FRAME_SELECTION)
                .cast::<i32>() = ffi::as_context_register_expected_function(
                *this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>(),
                tmp_6.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"void FrameSelection(bool)"));
                }),
                true,
            );
        }
        let path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let path = path_storage.zeroed();
        {
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::format_string_2(
                path,
                2048i32,
                c_text(c"%sascameraobject_docs.h"),
                view::characters(tmp_7.create(|dst| {
                    ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                }))
                .first,
            );
        }
        ffi::as_context_export_docs(*this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>(), path);
        let script_path_storage = std::pin::pin!(Storage::<4108>::new(None));
        let script_path = {
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            script_path_storage.create(|dst| {
                ffi::find_file_path(
                    dst,
                    tmp_8.create(|dst| {
                        ffi::std_add(dst, ffi::global_script_dir_path(), c_text(c"cam.as"));
                    }),
                    (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
                );
            })
        };
        if ffi::path_is_valid(script_path) {
            if ffi::as_context_load_script(
                *this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>(),
                script_path,
            ) {
                ffi::as_context_call_script_function_2(
                    *this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>(),
                    *this.add(CAMERA_OBJECT_AS_FUNCS).add(INIT).cast::<i32>(),
                );
                loop {
                    {
                        'cycle_2: while !(*this.add(OBJECT_UPDATE_LIST_ENTRY).cast::<i32>()
                            == 1i32.wrapping_neg())
                        {
                            'body_2: {
                                static ONCE_SDL_ASSERT_DATA: OnceValue<48> = OnceValue::new(None);
                                let sdl_assert_data = ONCE_SDL_ASSERT_DATA.get(|dst| {
                                    {
                                        zero_bytes(dst, 48);
                                        *dst.add(SDL_ASSERT_DATA_ALWAYS_IGNORE).cast::<i32>() =
                                            0i32;
                                        *dst.add(SDL_ASSERT_DATA_TRIGGER_COUNT).cast::<u32>() =
                                            0i32 as u32;
                                        *dst.add(SDL_ASSERT_DATA_CONDITION).cast::<Ptr>() =
                                            c_text(c"update_list_entry == -1");
                                        *dst.add(SDL_ASSERT_DATA_FILENAME).cast::<Ptr>() = NULL;
                                        *dst.add(SDL_ASSERT_DATA_LINENUM).cast::<i32>() = 0i32;
                                        *dst.add(SDL_ASSERT_DATA_FUNCTION).cast::<Ptr>() = NULL;
                                        *dst.add(SDL_ASSERT_DATA_NEXT).cast::<Ptr>() = NULL;
                                    };
                                });
                                let sdl_assert_state: u32 = ffi::sdl_report_assertion(
                                    sdl_assert_data,
                                    c_text(c"Initialize"),
                                    c_text(c"Source/Objects/cameraobject.cpp"),
                                    123i32,
                                );
                                if (sdl_assert_state as i32) == (SDL_ASSERTION_RETRY as i32) {
                                    break 'body_2;
                                } else {
                                    if (sdl_assert_state as i32) == (SDL_ASSERTION_BREAK as i32) {
                                        ffi::builtin_debugtrap();
                                    }
                                }
                                break 'cycle_2;
                            }
                        }
                    }
                    if !false {
                        break;
                    }
                }
                *this.add(OBJECT_UPDATE_LIST_ENTRY).cast::<i32>() =
                    ffi::scene_graph_link_update_object(
                        *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                        this,
                    );
                true
            } else {
                ffi::fatal_error(
                    c_text(c"Error"),
                    c_text(c"We don't handle the case of an invalid camera, fix the camera script"),
                );
                false
            }
        } else {
            ffi::fatal_error(
                c_text(c"Error"),
                c_text(
                    c"We don't handle the case of an invalid camera, missing camera script file.",
                ),
            );
            false
        }
    }
}

// CameraObject::FrameSelection
pub(crate) unsafe extern "C" fn camera_object_frame_selection(this: Ptr, mut v: bool) {
    unsafe {
        if !(*this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>()).is_null() {
            let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
            let args = args_storage.create(|dst| {
                ffi::init_as_arglist(dst);
            });
            ffi::as_arglist_add(args, (&raw mut v).cast::<u8>());
            ffi::as_context_call_script_function_3(
                *this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>(),
                *this
                    .add(CAMERA_OBJECT_AS_FUNCS)
                    .add(FRAME_SELECTION)
                    .cast::<i32>(),
                args,
            );
        }
    }
}

// CameraObject::~CameraObject
pub(crate) unsafe extern "C" fn destroy_camera_object_camera_object(this: Ptr) {
    unsafe {
        ffi::delete_as_context(*this.add(CAMERA_OBJECT_AS_CONTEXT).cast::<Ptr>());
        ffi::delete_as_collisions(*this.add(CAMERA_OBJECT_AS_COLLISIONS).cast::<Ptr>());
    }
}

pub(in crate::objects) mod lifetime;
