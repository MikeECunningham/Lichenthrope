//! Objects/hotspot from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: hotspot.cpp
//      Developer: Wolfire Games LLC
//         Author: Phillip Isola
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
#[path = "bindings/hotspot.rs"]
mod ffi;
use crate::scripting::angelscript::callable::HostCall;
use crate::{NULL, Ptr, Storage, c_text, copy_bytes, view};

const HOTSPOT_ABSTRACT_COLLISION: usize = 656;
const HOTSPOT_AS_CONTEXT: usize = 784;
const HOTSPOT_COLLISION_OBJECT: usize = 792;
const OBJECT_COLLIDABLE: usize = 224;
const OBJECT_BOX: usize = 64;
const BOX_DIMS: usize = 12;
const OBJECT_SCENEGRAPH: usize = 344;
const SCENE_GRAPH_ABSTRACT_BULLET_WORLD: usize = 33408;
const BULLET_OBJECT_BODY: usize = 152;
const BULLET_WORLD_DYNAMICS_WORLD: usize = 128;
const BULLET_OBJECT_OWNER_OBJECT: usize = 208;
const HOTSPOT_AS_FUNCS: usize = 660;
const DISPOSE: usize = 48;
const OBJECT_OBJ_FILE: usize = 144;
const HOTSPOT_M_SCRIPT_FILE: usize = 800;
const AS_DATA_SCENEGRAPH: usize = 0;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const MAP_EDITOR_GUI: usize = 8;
const AS_DATA_GUI: usize = 8;
const ENGINE_SAVE_FILE: usize = 256;
const HOTSPOT_HUD_IMAGES: usize = 760;
const HOTSPOT_AS_COLLISIONS: usize = 648;
const OBJECT_SP: usize = 360;
const INIT: usize = 0;
const SET_PARAMETERS: usize = 4;
const RECEIVE_MESSAGE: usize = 8;
const UPDATE: usize = 12;
const PRE_DRAW: usize = 16;
const DRAW: usize = 20;
const DRAW_EDITOR: usize = 24;
const RESET: usize = 28;
const SET_ENABLED: usize = 32;
const HANDLE_EVENT: usize = 36;
const HANDLE_EVENT_ITEM: usize = 40;
const GET_TYPE_STRING: usize = 44;
const PRE_SCRIPT_RELOAD: usize = 52;
const POST_SCRIPT_RELOAD: usize = 56;
const CONNECT_TO: usize = 60;
const DISCONNECT: usize = 64;
const CONNECTED_FROM: usize = 68;
const DISCONNECTED_FROM: usize = 72;
const ACCEPT_CONNECTIONS_FROM: usize = 76;
const ACCEPT_CONNECTIONS_FROM_OBJ: usize = 80;
const ACCEPT_CONNECTIONS_TO_OBJ: usize = 84;
const LAUNCH_CUSTOM_GUI: usize = 88;
const OBJECT_INSPECTOR_READ_ONLY: usize = 92;
const HOTSPOT_MESSAGE_QUEUE: usize = 848;
const ONLINE_HOTSPOT_EVENT_DEPTH: usize = 2152;
const MAP_EDITOR_STATE: usize = 0;
const HOTSPOT_BILLBOARD_TEXTURE_REF: usize = 832;
const OBJECT_CONNECTED_TO: usize = 320;
const OBJECT_CONNECTED_FROM: usize = 296;
const AS_ARG_TYPE: usize = 0;
const AS_ARG_DATA: usize = 8;
const ENTITY_DESCRIPTION_FIELDS: usize = 24;
const ENTITY_DESCRIPTION_FIELD_TYPE: usize = 0;
const HOTSPOT_FILE_BILLBOARD_COLOR_MAP: usize = 56;
const HOTSPOT_FILE_SCRIPT: usize = 88;
const OBJECT_UNFINALIZED_CONNECTED_TO: usize = 272;
const OBJECT_UNFINALIZED_CONNECTED_FROM: usize = 248;
const AS_ARG_STR_DATA: usize = 16;
const BW_STATIC: u32 = 8u32;
const CF_NO_CONTACT_RESPONSE: u32 = 4u32;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;
const ERROR: u32 = 16u32;
const SCRIPT: u32 = 8u32;
const QUEUE_SCRIPT: u32 = 9u32;
const RESET_2: u32 = 2u32;
const K_IN_GAME: u32 = 0u32;
const K_STRAIGHT: u32 = 1u32;
const EDF_FILE_PATH: u32 = 9u32;
const EDF_CONNECTIONS: u32 = 12u32;
const EDF_CONNECTIONS_FROM: u32 = 40u32;
const AS_OBJECT: u32 = 6u32;
const PX_SRGB: u32 = 1u32;
const DELETE_ON_DRAW: u32 = 0u32;
const AS_BOOL: u32 = 7u32;
const AS_INT: u32 = 1u32;
const AS_FLOAT: u32 = 3u32;
const AS_STRING: u32 = 8u32;
const AS_OBJ_REF: u32 = 1u32;
const AS_OBJ_NOCOUNT: u32 = 262144u32;

// Hotspot::Hotspot
pub(crate) unsafe extern "C" fn initialize_hotspot_hotspot(this: Ptr) {
    unsafe {
        *this.add(HOTSPOT_ABSTRACT_COLLISION).cast::<bool>() = true;
        *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>() = NULL;
        *this.add(HOTSPOT_COLLISION_OBJECT).cast::<Ptr>() = NULL;
        *this.add(OBJECT_COLLIDABLE).cast::<bool>() = false;
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                (view::Components::<3>::splat(4.0f32)).store(dst);
            }))
            .store(this.add(OBJECT_BOX).add(BOX_DIMS));
        }
    }
}

// Hotspot::~Hotspot
pub(crate) unsafe extern "C" fn destroy_hotspot_hotspot(this: Ptr) {
    unsafe {
        if !(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>()).is_null() {
            ffi::delete_as_context(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>());
            *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>() = NULL;
        }
        if !(*this.add(HOTSPOT_COLLISION_OBJECT).cast::<Ptr>()).is_null() {
            ffi::bullet_world_remove_object(
                *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_ABSTRACT_BULLET_WORLD))
                .cast::<Ptr>(),
                this.add(HOTSPOT_COLLISION_OBJECT),
            );
            *this.add(HOTSPOT_COLLISION_OBJECT).cast::<Ptr>() = NULL;
        }
    }
}

/// A hotspot's query box lives in the abstract world. Its allocation can
/// change on every group move, even when the owner keeps its scene ID.
pub(crate) unsafe fn collision_body(this: Ptr) -> Ptr {
    unsafe { this.add(HOTSPOT_COLLISION_OBJECT).cast::<Ptr>().read() }
}

// Hotspot::UpdateCollisionShape
pub(crate) unsafe extern "C" fn hotspot_update_collision_shape(this: Ptr) {
    unsafe {
        if !(*this.add(HOTSPOT_COLLISION_OBJECT).cast::<Ptr>()).is_null() {
            ffi::bullet_world_remove_object(
                *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_ABSTRACT_BULLET_WORLD))
                .cast::<Ptr>(),
                this.add(HOTSPOT_COLLISION_OBJECT),
            );
            *this.add(HOTSPOT_COLLISION_OBJECT).cast::<Ptr>() = NULL;
        }
        if *this.add(HOTSPOT_ABSTRACT_COLLISION).cast::<bool>() {
            let scale_storage = std::pin::pin!(Storage::<12>::new(None));
            let scale = scale_storage.create(|dst| {
                copy_bytes(ffi::object_get_scale(this), dst, 12);
            });
            *(scale.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>() = ffi::std_fabs(
                *(scale.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>(),
            );
            *(scale.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>() = ffi::std_fabs(
                *(scale.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>(),
            );
            *(scale.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>() = ffi::std_fabs(
                *(scale.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>(),
            );
            {
                let tmp = std::pin::pin!(Storage::<12>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                *this.add(HOTSPOT_COLLISION_OBJECT).cast::<Ptr>() = ffi::bullet_world_create_box(
                    *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                        .add(SCENE_GRAPH_ABSTRACT_BULLET_WORLD))
                    .cast::<Ptr>(),
                    tmp.create(|dst| {
                        (view::Components::<3>::splat(0.0f32)).store(dst);
                    }),
                    tmp_2.create(|dst| {
                        ffi::star(dst, scale, 4.0f32);
                    }),
                    BW_STATIC as u8,
                );
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<64>::new(None));
                let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_6 = std::pin::pin!(Storage::<16>::new(None));
                ffi::bullet_object_set_transform(
                    *this.add(HOTSPOT_COLLISION_OBJECT).cast::<Ptr>(),
                    tmp_3.create(|dst| {
                        ({
                            let v =
                                view::Components::<3>::load(ffi::object_get_translation(this)).0;
                            view::Components::<4>([v[0], v[1], v[2], 1.0])
                        })
                        .store(dst);
                    }),
                    tmp_4.create(|dst| {
                        ffi::mat4_from_quaternion(dst, ffi::object_get_rotation(this));
                    }),
                    tmp_6.create(|dst| {
                        ({
                            let v = view::Components::<3>::load(tmp_5.create(|dst| {
                                (view::Components::<3>::splat(1.0f32)).store(dst);
                            }))
                            .0;
                            view::Components::<4>([v[0], v[1], v[2], 1.0])
                        })
                        .store(dst);
                    }),
                );
            }
            ffi::bt_collision_object_set_interpolation_world_transform(
                *((*this.add(HOTSPOT_COLLISION_OBJECT).cast::<Ptr>()).add(BULLET_OBJECT_BODY))
                    .cast::<Ptr>(),
                ffi::bt_collision_object_get_world_transform(
                    *((*this.add(HOTSPOT_COLLISION_OBJECT).cast::<Ptr>()).add(BULLET_OBJECT_BODY))
                        .cast::<Ptr>(),
                ),
            );
            ffi::bt_collision_object_set_collision_flags(
                *((*this.add(HOTSPOT_COLLISION_OBJECT).cast::<Ptr>()).add(BULLET_OBJECT_BODY))
                    .cast::<Ptr>(),
                ffi::bt_collision_object_get_collision_flags(
                    *((*this.add(HOTSPOT_COLLISION_OBJECT).cast::<Ptr>()).add(BULLET_OBJECT_BODY))
                        .cast::<Ptr>(),
                ) | (CF_NO_CONTACT_RESPONSE as i32),
            );
            ffi::bullet_object_set_visibility(
                *this.add(HOTSPOT_COLLISION_OBJECT).cast::<Ptr>(),
                true,
            );
            ffi::bullet_object_fix_discontinuity(*this.add(HOTSPOT_COLLISION_OBJECT).cast::<Ptr>());
            ffi::bullet_object_sleep(*this.add(HOTSPOT_COLLISION_OBJECT).cast::<Ptr>());
            ffi::bt_collision_world_update_single_aabb(
                *((*((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
                    .add(SCENE_GRAPH_ABSTRACT_BULLET_WORLD))
                .cast::<Ptr>())
                .add(BULLET_WORLD_DYNAMICS_WORLD))
                .cast::<Ptr>(),
                *((*this.add(HOTSPOT_COLLISION_OBJECT).cast::<Ptr>()).add(BULLET_OBJECT_BODY))
                    .cast::<Ptr>(),
            );
            *((*this.add(HOTSPOT_COLLISION_OBJECT).cast::<Ptr>())
                .add(BULLET_OBJECT_OWNER_OBJECT))
            .cast::<Ptr>() = this;
        }
    }
}

// Hotspot::Dispose
pub(crate) unsafe extern "C" fn hotspot_dispose(this: Ptr) {
    unsafe {
        ffi::as_context_call_script_function(
            *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
            *this.add(HOTSPOT_AS_FUNCS).add(DISPOSE).cast::<i32>(),
        );
    }
}

// Hotspot::GetDisplayName
pub(crate) unsafe extern "C" fn hotspot_get_display_name(this: Ptr, buf: Ptr, buf_size: i32) {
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
                c_text(c"%d: Hotspot: %s"),
                ffi::object_get_id(this),
                view::characters(this.add(OBJECT_OBJ_FILE)).first,
            );
        } else {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::format_string_2(
                    buf,
                    buf_size,
                    c_text(c"%s: Hotspot: %s"),
                    view::characters(tmp_2.create(|dst| {
                        ffi::object_get_name(dst, this);
                    }))
                    .first,
                    view::characters(this.add(OBJECT_OBJ_FILE)).first,
                );
            }
        }
    }
}

// Hotspot::DrawImGuiEditor
pub(crate) unsafe extern "C" fn hotspot_draw_im_gui_editor(this: Ptr) {
    unsafe {
        crate::gui::dimgui::format::text(format!(
            "Script: {}",
            crate::gui::controls::string(view::characters(this.add(HOTSPOT_M_SCRIPT_FILE)).first)
        ));
        ffi::im_gui_same_line();
        if ffi::im_gui_button(c_text(c"Preview script")) {
            crate::globals::SHOW_SCRIPT.set(if ffi::std_equal(
                ffi::global_preview_script_name(),
                this.add(HOTSPOT_M_SCRIPT_FILE),
            ) {
                !(crate::globals::SHOW_SCRIPT.get())
            } else {
                true
            });
            ffi::basic_string_assign(
                ffi::global_preview_script_name(),
                this.add(HOTSPOT_M_SCRIPT_FILE),
            );
        }
    }
}

// Hotspot::Initialize
pub(crate) unsafe extern "C" fn hotspot_initialize(this: Ptr) -> bool {
    unsafe {
        ffi::hotspot_update_collision_shape(this);
        let script_file_path_storage =
            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let script_file_path = script_file_path_storage.create(|dst| {
            ffi::std_add(
                dst,
                ffi::global_script_dir_path(),
                this.add(HOTSPOT_M_SCRIPT_FILE),
            );
        });
        if !(view::characters(this.add(HOTSPOT_M_SCRIPT_FILE)).is_empty())
            && ffi::file_exists(
                view::characters(script_file_path).first,
                (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
            )
        {
            let as_data_storage = std::pin::pin!(Storage::<16>::new(None));
            let as_data = as_data_storage.create(|dst| {
                ffi::init_as_data(dst);
            });
            *as_data.add(AS_DATA_SCENEGRAPH).cast::<Ptr>() =
                *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>();
            *as_data.add(AS_DATA_GUI).cast::<Ptr>() =
                *((*((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                    .cast::<Ptr>())
                .add(MAP_EDITOR_GUI))
                .cast::<Ptr>();
            *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>() =
                ffi::new_as_context(c_text(c"hotspot"), as_data);
            ffi::attach_ui_queries(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>());
            ffi::attach_active_camera(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>());
            ffi::attach_screen_width(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>());
            ffi::attach_physics(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>());
            ffi::attach_engine(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>());
            ffi::attach_scenegraph(
                *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
            );
            ffi::attach_text_canvas_texture_to_as_context(
                *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
            );
            ffi::attach_level(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>());
            ffi::attach_interlevel_data(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>());
            ffi::attach_placeholder_object(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>());
            ffi::attach_token_iterator(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>());
            ffi::attach_string_convert(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>());
            ffi::attach_messages(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>());
            ffi::attach_save_file(
                *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                ffi::engine_instance().add(ENGINE_SAVE_FILE),
            );
            ffi::attach_imgui(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>());
            ffi::attach_online(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>());
            ffi::hud_images_attach_to_context(
                this.add(HOTSPOT_HUD_IMAGES),
                *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
            );
            ffi::unique_ptr_reset(
                this.add(HOTSPOT_AS_COLLISIONS),
                ffi::new_as_collisions(*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()),
            );
            ffi::as_collisions_attach_to_context(
                ffi::unique_ptr_get(this.add(HOTSPOT_AS_COLLISIONS)),
                *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
            );
            ffi::script_params_register_script_type(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>());
            ffi::script_params_register_script_instance(
                this.add(OBJECT_SP),
                *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
            );
            ffi::as_context_register_global_property(
                *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                c_text(c"Hotspot hotspot"),
                this,
            );
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *this.add(HOTSPOT_AS_FUNCS).add(INIT).cast::<i32>() =
                    ffi::as_context_register_expected_function(
                        *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                        tmp.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"void Init()"));
                        }),
                        false,
                    );
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *this.add(HOTSPOT_AS_FUNCS).add(SET_PARAMETERS).cast::<i32>() =
                    ffi::as_context_register_expected_function(
                        *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                        tmp_2.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"void SetParameters()"));
                        }),
                        false,
                    );
            }
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *this
                    .add(HOTSPOT_AS_FUNCS)
                    .add(RECEIVE_MESSAGE)
                    .cast::<i32>() = ffi::as_context_register_expected_function(
                    *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                    tmp_3.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"void ReceiveMessage(string)"));
                    }),
                    false,
                );
            }
            {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *this.add(HOTSPOT_AS_FUNCS).add(UPDATE).cast::<i32>() =
                    ffi::as_context_register_expected_function(
                        *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                        tmp_4.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"void Update()"));
                        }),
                        false,
                    );
            }
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *this.add(HOTSPOT_AS_FUNCS).add(PRE_DRAW).cast::<i32>() =
                    ffi::as_context_register_expected_function(
                        *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                        tmp_5.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                c_text(c"void PreDraw(float curr_game_time)"),
                            );
                        }),
                        false,
                    );
            }
            {
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *this.add(HOTSPOT_AS_FUNCS).add(DRAW).cast::<i32>() =
                    ffi::as_context_register_expected_function(
                        *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                        tmp_6.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"void Draw()"));
                        }),
                        false,
                    );
            }
            {
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *this.add(HOTSPOT_AS_FUNCS).add(DRAW_EDITOR).cast::<i32>() =
                    ffi::as_context_register_expected_function(
                        *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                        tmp_7.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"void DrawEditor()"));
                        }),
                        false,
                    );
            }
            {
                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *this.add(HOTSPOT_AS_FUNCS).add(RESET).cast::<i32>() =
                    ffi::as_context_register_expected_function(
                        *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                        tmp_8.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"void Reset()"));
                        }),
                        false,
                    );
            }
            {
                let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *this.add(HOTSPOT_AS_FUNCS).add(SET_ENABLED).cast::<i32>() =
                    ffi::as_context_register_expected_function(
                        *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                        tmp_9.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"void SetEnabled(bool val)"));
                        }),
                        false,
                    );
            }
            {
                let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *this.add(HOTSPOT_AS_FUNCS).add(HANDLE_EVENT).cast::<i32>() =
                    ffi::as_context_register_expected_function(
                        *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                        tmp_10.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                c_text(c"void HandleEvent(string event, MovementObject @mo)"),
                            );
                        }),
                        false,
                    );
            }
            {
                let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *this
                    .add(HOTSPOT_AS_FUNCS)
                    .add(HANDLE_EVENT_ITEM)
                    .cast::<i32>() = ffi::as_context_register_expected_function(
                    *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                    tmp_11.create(|dst| {
                        ffi::init_basic_string(
                            dst,
                            c_text(c"void HandleEventItem(string event, ItemObject @obj)"),
                        );
                    }),
                    false,
                );
            }
            {
                let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *this
                    .add(HOTSPOT_AS_FUNCS)
                    .add(GET_TYPE_STRING)
                    .cast::<i32>() = ffi::as_context_register_expected_function(
                    *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                    tmp_12.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"string GetTypeString()"));
                    }),
                    false,
                );
            }
            {
                let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *this.add(HOTSPOT_AS_FUNCS).add(DISPOSE).cast::<i32>() =
                    ffi::as_context_register_expected_function(
                        *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                        tmp_13.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"void Dispose()"));
                        }),
                        false,
                    );
            }
            {
                let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *this
                    .add(HOTSPOT_AS_FUNCS)
                    .add(PRE_SCRIPT_RELOAD)
                    .cast::<i32>() = ffi::as_context_register_expected_function(
                    *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                    tmp_14.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"void PreScriptReload()"));
                    }),
                    false,
                );
            }
            {
                let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *this
                    .add(HOTSPOT_AS_FUNCS)
                    .add(POST_SCRIPT_RELOAD)
                    .cast::<i32>() = ffi::as_context_register_expected_function(
                    *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                    tmp_15.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"void PostScriptReload()"));
                    }),
                    false,
                );
            }
            {
                let tmp_16 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *this.add(HOTSPOT_AS_FUNCS).add(CONNECT_TO).cast::<i32>() =
                    ffi::as_context_register_expected_function(
                        *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                        tmp_16.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"bool ConnectTo(Object @other)"));
                        }),
                        false,
                    );
            }
            {
                let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *this.add(HOTSPOT_AS_FUNCS).add(DISCONNECT).cast::<i32>() =
                    ffi::as_context_register_expected_function(
                        *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                        tmp_17.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"bool Disconnect(Object @other)"));
                        }),
                        false,
                    );
            }
            {
                let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *this.add(HOTSPOT_AS_FUNCS).add(CONNECTED_FROM).cast::<i32>() =
                    ffi::as_context_register_expected_function(
                        *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                        tmp_18.create(|dst| {
                            ffi::init_basic_string(
                                dst,
                                c_text(c"void ConnectedFrom(Object @other)"),
                            );
                        }),
                        false,
                    );
            }
            {
                let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *this
                    .add(HOTSPOT_AS_FUNCS)
                    .add(DISCONNECTED_FROM)
                    .cast::<i32>() = ffi::as_context_register_expected_function(
                    *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                    tmp_19.create(|dst| {
                        ffi::init_basic_string(
                            dst,
                            c_text(c"void DisconnectedFrom(Object @other)"),
                        );
                    }),
                    false,
                );
            }
            {
                let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *this
                    .add(HOTSPOT_AS_FUNCS)
                    .add(ACCEPT_CONNECTIONS_FROM)
                    .cast::<i32>() = ffi::as_context_register_expected_function(
                    *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                    tmp_20.create(|dst| {
                        ffi::init_basic_string(
                            dst,
                            c_text(c"bool AcceptConnectionsFrom(ConnectionType type)"),
                        );
                    }),
                    false,
                );
            }
            {
                let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *this
                    .add(HOTSPOT_AS_FUNCS)
                    .add(ACCEPT_CONNECTIONS_FROM_OBJ)
                    .cast::<i32>() = ffi::as_context_register_expected_function(
                    *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                    tmp_21.create(|dst| {
                        ffi::init_basic_string(
                            dst,
                            c_text(c"bool AcceptConnectionsFrom(Object @other)"),
                        );
                    }),
                    false,
                );
            }
            {
                let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *this
                    .add(HOTSPOT_AS_FUNCS)
                    .add(ACCEPT_CONNECTIONS_TO_OBJ)
                    .cast::<i32>() = ffi::as_context_register_expected_function(
                    *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                    tmp_22.create(|dst| {
                        ffi::init_basic_string(
                            dst,
                            c_text(c"bool AcceptConnectionsTo(Object @other)"),
                        );
                    }),
                    false,
                );
            }
            {
                let tmp_23 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *this
                    .add(HOTSPOT_AS_FUNCS)
                    .add(LAUNCH_CUSTOM_GUI)
                    .cast::<i32>() = ffi::as_context_register_expected_function(
                    *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                    tmp_23.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"void LaunchCustomGUI()"));
                    }),
                    false,
                );
            }
            {
                let tmp_24 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                *this
                    .add(HOTSPOT_AS_FUNCS)
                    .add(OBJECT_INSPECTOR_READ_ONLY)
                    .cast::<i32>() = ffi::as_context_register_expected_function(
                    *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                    tmp_24.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"bool ObjectInspectorReadOnly()"));
                    }),
                    false,
                );
            }
            let path_storage = std::pin::pin!(Storage::<2048>::new(None));
            let path = path_storage.zeroed();
            {
                let tmp_25 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::format_string_3(
                    path,
                    2048i32,
                    c_text(c"%sashotspot_docs.h"),
                    view::characters(tmp_25.create(|dst| {
                        ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                    }))
                    .first,
                );
            }
            ffi::as_context_export_docs(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(), path);
            let script_path_storage = std::pin::pin!(Storage::<4108>::new(None));
            let script_path = script_path_storage.create(|dst| {
                ffi::find_file_path(
                    dst,
                    script_file_path,
                    (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
                );
            });
            ffi::as_context_load_script(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(), script_path);
            ffi::as_context_call_script_function(
                *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                *this.add(HOTSPOT_AS_FUNCS).add(INIT).cast::<i32>(),
            );
            ffi::as_context_call_script_function(
                *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                *this.add(HOTSPOT_AS_FUNCS).add(SET_PARAMETERS).cast::<i32>(),
            );
            true
        } else {
            {
                crate::logging::Line::new(ERROR, b"__", b"hotspot.cpp", 202)
                    .bytes(b"Hotspot script \x22")
                    .text(script_file_path)
                    .bytes(b"\x22 not found")
                    .newline();
            }
            false
        }
    }
}

// Hotspot::ReceiveObjectMessageVAList
pub(crate) unsafe extern "C" fn hotspot_receive_object_message_va_list(
    this: Ptr,
    type_value: u32,
    args: Ptr,
) {
    unsafe {
        'choice_1: {
            match type_value as i32 {
                key if key == (SCRIPT as i32) => {
                    {
                        let str_value: Ptr = ffi::next_std_string(args);
                        let args_2_storage =
                            std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
                        let args_2 = args_2_storage.create(|dst| {
                            ffi::init_as_arglist(dst);
                        });
                        ffi::as_arglist_add_object(args_2, str_value);
                        ffi::as_context_call_script_function_2(
                            *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                            *this
                                .add(HOTSPOT_AS_FUNCS)
                                .add(RECEIVE_MESSAGE)
                                .cast::<i32>(),
                            args_2,
                        );
                        break 'choice_1;
                    }
                    {
                        let mut str_value_2: Ptr = ffi::next_std_string(args);
                        ffi::queue_push(this.add(HOTSPOT_MESSAGE_QUEUE), str_value_2);
                        break 'choice_1;
                    }
                    {
                        ffi::hotspot_reset(this);
                        let str_value_3_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let str_value_3 = str_value_3_storage.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"reset"));
                        });
                        ffi::object_receive_object_message(this, SCRIPT, str_value_3);
                        break 'choice_1;
                    }
                    ffi::object_receive_object_message_va_list(this, type_value, args);
                }
                key if key == (QUEUE_SCRIPT as i32) => {
                    {
                        let str_value_2: Ptr = ffi::next_std_string(args);
                        ffi::queue_push(this.add(HOTSPOT_MESSAGE_QUEUE), str_value_2);
                        break 'choice_1;
                    }
                    {
                        ffi::hotspot_reset(this);
                        let str_value_3_storage_2 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let str_value_3 = str_value_3_storage_2.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"reset"));
                        });
                        ffi::object_receive_object_message(this, SCRIPT, str_value_3);
                        break 'choice_1;
                    }
                    ffi::object_receive_object_message_va_list(this, type_value, args);
                }
                key if key == (RESET_2 as i32) => {
                    {
                        ffi::hotspot_reset(this);
                        let str_value_3_storage_3 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let str_value_3 = str_value_3_storage_3.create(|dst| {
                            ffi::init_basic_string(dst, c_text(c"reset"));
                        });
                        ffi::object_receive_object_message(this, SCRIPT, str_value_3);
                        break 'choice_1;
                    }
                    ffi::object_receive_object_message_va_list(this, type_value, args);
                }
                _ => {
                    ffi::object_receive_object_message_va_list(this, type_value, args);
                }
            }
        }
    }
}

// These two level scripts use PreDraw to update real scene geometry.
// A renderer can run zero or several times per tick, and during loading.
// Keep visual effects on their original path while dispatching the moving
// collision shapes at the same point in the hotspot list in every world.
fn moves_geometry(file: &[u8]) -> bool {
    [
        b"hotspots/water_bob_fast.as".as_slice(),
        b"hotspots/spike.as",
    ]
    .iter()
    .any(|path| file.eq_ignore_ascii_case(path))
}

unsafe fn fixed_transform(this: Ptr) -> bool {
    crate::main::scenegraph::placements::fixed_hotspots()
        && unsafe { moves_geometry(crate::text::bytes(this.add(HOTSPOT_M_SCRIPT_FILE))) }
}

// Hotspot::Update
pub(crate) unsafe extern "C" fn hotspot_update(this: Ptr, _timestep: f32) {
    unsafe {
        if !(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>()).is_null() {
            {
                let place = ffi::online_instance().add(ONLINE_HOTSPOT_EVENT_DEPTH);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
            };
            while (ffi::queue_empty(this.add(HOTSPOT_MESSAGE_QUEUE)) as i32) == (false as i32) {
                let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
                let args = args_storage.create(|dst| {
                    ffi::init_as_arglist(dst);
                });
                let str_value_storage =
                    std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let str_value = str_value_storage.create(|dst| {
                    ffi::init_basic_string_2(
                        dst,
                        ffi::queue_front(this.add(HOTSPOT_MESSAGE_QUEUE)),
                    );
                });
                ffi::as_arglist_add_object(args, str_value);
                ffi::as_context_call_script_function_2(
                    *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                    *this
                        .add(HOTSPOT_AS_FUNCS)
                        .add(RECEIVE_MESSAGE)
                        .cast::<i32>(),
                    args,
                );
                ffi::queue_pop(this.add(HOTSPOT_MESSAGE_QUEUE));
            }
            if fixed_transform(this) {
                draw_callback(this, crate::internal::timer::GAME.time.get());
            }
            ffi::as_context_call_script_function(
                *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                *this.add(HOTSPOT_AS_FUNCS).add(UPDATE).cast::<i32>(),
            );
            {
                let place = ffi::online_instance().add(ONLINE_HOTSPOT_EVENT_DEPTH);
                *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
            };
        }
    }
}

// Hotspot::PreDrawFrame
pub(crate) unsafe extern "C" fn hotspot_pre_draw_frame(this: Ptr, curr_game_time: f32) {
    unsafe {
        if crate::graphics::passes::Pass::HotspotPreDrawFrame.disabled()
            || fixed_transform(this)
        {
            return;
        }
        let _zone = crate::graphics::frame_timers::zone(c"Hotspot::PreDrawFrame");
        draw_callback(this, curr_game_time);
    }
}

unsafe fn draw_callback(this: Ptr, mut curr_game_time: f32) {
    unsafe {
        let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
        let args = args_storage.create(|dst| {
            ffi::init_as_arglist(dst);
        });
        ffi::as_arglist_add(args, (&raw mut curr_game_time).cast::<u8>());
        ffi::as_context_call_script_function_2(
            *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
            *this.add(HOTSPOT_AS_FUNCS).add(PRE_DRAW).cast::<i32>(),
            args,
        );
    }
}

// Hotspot::Draw
pub(crate) unsafe extern "C" fn hotspot_draw(this: Ptr) {
    unsafe {
        if crate::graphics::passes::Pass::HotspotDraw.disabled() {
            return;
        }
        ffi::as_context_call_script_function(
            *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
            *this.add(HOTSPOT_AS_FUNCS).add(DRAW).cast::<i32>(),
        );
        if (*((*((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
            .cast::<Ptr>())
        .add(MAP_EDITOR_STATE))
        .cast::<u32>() as i32)
            != (K_IN_GAME as i32)
        {
            ffi::as_context_call_script_function(
                *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                *this.add(HOTSPOT_AS_FUNCS).add(DRAW_EDITOR).cast::<i32>(),
            );
        }
        if !(ffi::graphics_media_mode(ffi::graphics_instance()))
            && ffi::asset_ref_valid(this.add(HOTSPOT_BILLBOARD_TEXTURE_REF))
        {
            {
                let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                ffi::draw_billboard(
                    tmp.create(|dst| {
                        ffi::texture_asset_get_texture_ref(
                            dst,
                            ffi::asset_ref_get(this.add(HOTSPOT_BILLBOARD_TEXTURE_REF)),
                        );
                    }),
                    tmp_4.create(|dst| {
                        view::Components::<3>::load(ffi::object_get_translation(this))
                            .add(view::Components::<3>::load(tmp_3.create(|dst| {
                                view::Components::<3>::load(ffi::object_get_scale(this))
                                    .mul(view::Components::<3>::load(tmp_2.create(|dst| {
                                        (view::Components::<3>([0.0f32, 0.5f32, 0.0f32]))
                                            .store(dst);
                                    })))
                                    .store(dst);
                            })))
                            .store(dst);
                    }),
                    2.0f32,
                    tmp_5.create(|dst| {
                        (view::Components::<4>::splat(1.0f32)).store(dst);
                    }),
                    K_STRAIGHT,
                );
            }
        }
        ffi::hud_images_draw(this.add(HOTSPOT_HUD_IMAGES));
    }
}

// Hotspot::Reset
pub(crate) unsafe extern "C" fn hotspot_reset(this: Ptr) {
    unsafe {
        if !(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>()).is_null() {
            ffi::as_context_call_script_function(
                *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                *this.add(HOTSPOT_AS_FUNCS).add(RESET).cast::<i32>(),
            );
        }
    }
}

// Hotspot::SetEnabled
pub(crate) unsafe extern "C" fn hotspot_set_enabled(this: Ptr, mut val: bool) {
    unsafe {
        ffi::object_set_enabled(this, val);
        let _p282 = crate::graphics::frame_timers::zone(c"Hotspot::SetEnabled");
        let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
        let args = args_storage.create(|dst| {
            ffi::init_as_arglist(dst);
        });
        ffi::as_arglist_add_2(args, (&raw mut val).cast::<u8>());
        ffi::as_context_call_script_function_2(
            *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
            *this.add(HOTSPOT_AS_FUNCS).add(SET_ENABLED).cast::<i32>(),
            args,
        );
    }
}

// Hotspot::lineCheck
pub(crate) unsafe extern "C" fn hotspot_line_check(
    this: Ptr,
    start: Ptr,
    end: Ptr,
    point: Ptr,
    normal: Ptr,
) -> i32 {
    unsafe { ffi::object_line_check_editor_cube(this, start, end, point, normal) }
}

// Hotspot::Moved
pub(crate) unsafe extern "C" fn hotspot_moved(this: Ptr, type_value: u32) {
    unsafe {
        ffi::object_moved(this, type_value);
        if !(*this.add(HOTSPOT_COLLISION_OBJECT).cast::<Ptr>()).is_null() {
            ffi::hotspot_update_collision_shape(this);
        }
    }
}

// Hotspot::GetDesc
pub(crate) unsafe extern "C" fn hotspot_get_desc(this: Ptr, desc: Ptr) {
    unsafe {
        ffi::object_get_desc(this, desc);
        ffi::entity_description_add_string(desc, EDF_FILE_PATH, this.add(OBJECT_OBJ_FILE));
        ffi::entity_description_add_int_vec(desc, EDF_CONNECTIONS, this.add(OBJECT_CONNECTED_TO));
        ffi::entity_description_add_int_vec(
            desc,
            EDF_CONNECTIONS_FROM,
            this.add(OBJECT_CONNECTED_FROM),
        );
    }
}

// Hotspot::NotifyDeleted
pub(crate) unsafe extern "C" fn hotspot_notify_deleted(this: Ptr, o: Ptr) {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
            iter_storage.create(|dst| {
                ffi::std_find(
                    dst,
                    tmp.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<4>(this.add(OBJECT_CONNECTED_TO)).first,
                        );
                    }),
                    tmp_2.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<4>(this.add(OBJECT_CONNECTED_TO)).last,
                        );
                    }),
                    tmp_3.put(ffi::object_get_id(o)),
                );
            })
        };
        if {
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(iter)
                != view::cursor(tmp_4.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(this.add(OBJECT_CONNECTED_TO)).last);
                }))
        } {
            ffi::hotspot_disconnect(
                this,
                ffi::scene_graph_get_object_from_id(
                    *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                    *view::cursor(iter).cast::<i32>(),
                ),
            );
        }
        ffi::object_notify_deleted(this, o);
    }
}

// Hotspot::HandleEvent
pub(crate) unsafe extern "C" fn hotspot_handle_event(this: Ptr, event: Ptr, mo: Ptr) {
    unsafe {
        if (*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>()).is_null() {
            return;
        }
        let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
        let args = args_storage.create(|dst| {
            ffi::init_as_arglist(dst);
        });
        ffi::as_arglist_add_object(args, event);
        ffi::as_arglist_add_object(args, mo);
        {
            let place = ffi::online_instance().add(ONLINE_HOTSPOT_EVENT_DEPTH);
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
        };
        ffi::as_context_call_script_function_2(
            *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
            *this.add(HOTSPOT_AS_FUNCS).add(HANDLE_EVENT).cast::<i32>(),
            args,
        );
        {
            let place = ffi::online_instance().add(ONLINE_HOTSPOT_EVENT_DEPTH);
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
        };
    }
}

// Hotspot::HandleEventItem
pub(crate) unsafe extern "C" fn hotspot_handle_event_item(this: Ptr, event: Ptr, obj: Ptr) {
    unsafe {
        if (*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>()).is_null() {
            return;
        }
        let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
        let args = args_storage.create(|dst| {
            ffi::init_as_arglist(dst);
        });
        ffi::as_arglist_add_object(args, event);
        ffi::as_arglist_add_object(args, obj);
        ffi::as_context_call_script_function_2(
            *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
            *this
                .add(HOTSPOT_AS_FUNCS)
                .add(HANDLE_EVENT_ITEM)
                .cast::<i32>(),
            args,
        );
    }
}

// Hotspot::SetScriptParams
pub(crate) unsafe extern "C" fn hotspot_set_script_params(this: Ptr, spm: Ptr) {
    unsafe {
        ffi::object_set_script_params(this, spm);
    }
}

// Hotspot::UpdateScriptParams
pub(crate) unsafe extern "C" fn hotspot_update_script_params(this: Ptr) {
    unsafe {
        if !(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>()).is_null() {
            ffi::as_context_call_script_function(
                *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                *this.add(HOTSPOT_AS_FUNCS).add(SET_PARAMETERS).cast::<i32>(),
            );
        }
    }
}

// Hotspot::GetTypeString
pub(crate) unsafe extern "C" fn hotspot_get_type_string(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        if (*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>()).is_null() {
            ffi::init_basic_string(output, c_text(c"unknown - no script"));
            return output;
        }
        let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
        let args = args_storage.create(|dst| {
            ffi::init_as_arglist(dst);
        });
        let ret_val_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_as_arg)));
        let ret_val = ret_val_storage.create(|dst| {
            ffi::init_as_arg(dst);
        });
        *ret_val.add(AS_ARG_TYPE).cast::<u32>() = AS_OBJECT;
        let success: bool = ffi::as_context_call_script_function_3(
            *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
            *this
                .add(HOTSPOT_AS_FUNCS)
                .add(GET_TYPE_STRING)
                .cast::<i32>(),
            args,
            ret_val,
        );
        if success {
            ffi::init_basic_string_2(output, *ret_val.add(AS_ARG_DATA).cast::<Ptr>());
            output
        } else {
            ffi::init_basic_string(
                output,
                c_text(c"unknown - hotspot has no 'GetTypeString()' function"),
            );
            output
        }
    }
}

// Hotspot::ASHasVar
pub(crate) unsafe extern "C" fn hotspot_as_has_var(this: Ptr, name: Ptr) -> bool {
    unsafe {
        ffi::as_context_get_var_ptr(
            *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
            view::characters(name).first,
        ) != NULL
    }
}

// Hotspot::ASGetIntVar
pub(crate) unsafe extern "C" fn hotspot_as_get_int_var(this: Ptr, name: Ptr) -> i32 {
    unsafe {
        crate::scripting::angelscript::asmodule::variables::variable(
            *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
            name,
        )
        .int()
    }
}

// Hotspot::ASGetArrayIntVar
pub(crate) unsafe extern "C" fn hotspot_as_get_array_int_var(
    this: Ptr,
    name: Ptr,
    index: i32,
) -> i32 {
    unsafe {
        crate::scripting::angelscript::asmodule::variables::variable(
            *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
            name,
        )
        .array_int(index)
    }
}

// Hotspot::ASGetFloatVar
pub(crate) unsafe extern "C" fn hotspot_as_get_float_var(this: Ptr, name: Ptr) -> f32 {
    unsafe {
        crate::scripting::angelscript::asmodule::variables::variable(
            *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
            name,
        )
        .float()
    }
}

// Hotspot::ASGetBoolVar
pub(crate) unsafe extern "C" fn hotspot_as_get_bool_var(this: Ptr, name: Ptr) -> bool {
    unsafe {
        crate::scripting::angelscript::asmodule::variables::variable(
            *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
            name,
        )
        .boolean()
    }
}

// Hotspot::ASSetIntVar
pub(crate) unsafe extern "C" fn hotspot_as_set_int_var(this: Ptr, name: Ptr, value: i32) {
    unsafe {
        crate::scripting::angelscript::asmodule::variables::variable(
            *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
            name,
        )
        .set_int(value)
    }
}

// Hotspot::ASSetArrayIntVar
pub(crate) unsafe extern "C" fn hotspot_as_set_array_int_var(
    this: Ptr,
    name: Ptr,
    index: i32,
    value: i32,
) {
    unsafe {
        crate::scripting::angelscript::asmodule::variables::variable(
            *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
            name,
        )
        .set_array_int(index, value)
    }
}

// Hotspot::ASSetFloatVar
pub(crate) unsafe extern "C" fn hotspot_as_set_float_var(this: Ptr, name: Ptr, value: f32) {
    unsafe {
        crate::scripting::angelscript::asmodule::variables::variable(
            *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
            name,
        )
        .set_float(value)
    }
}

// Hotspot::ASSetBoolVar
pub(crate) unsafe extern "C" fn hotspot_as_set_bool_var(this: Ptr, name: Ptr, value: bool) {
    unsafe {
        crate::scripting::angelscript::asmodule::variables::variable(
            *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
            name,
        )
        .set_boolean(value)
    }
}

// Hotspot::SetFromDesc
pub(crate) unsafe extern "C" fn hotspot_set_from_desc(this: Ptr, desc: Ptr) -> bool {
    unsafe {
        let mut ret: bool = ffi::object_set_from_desc(this, desc);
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
                                    key if key == (EDF_FILE_PATH as i32) => {
                                        {
                                            let type_file_storage = std::pin::pin!(
                                                Storage::<32>::new(Some(ffi::drop_basic_string))
                                            );
                                            let type_file = type_file_storage.create(|dst| {
                                                ffi::init_basic_string_3(dst);
                                            });
                                            ffi::entity_description_field_read_string(
                                                field, type_file,
                                            );
                                            if ffi::std_different(
                                                this.add(OBJECT_OBJ_FILE),
                                                type_file,
                                            ) {
                                                ffi::basic_string_assign(
                                                    this.add(OBJECT_OBJ_FILE),
                                                    type_file,
                                                );
                                                let hfr_storage = std::pin::pin!(
                                                    Storage::<16>::new(Some(ffi::drop_asset_ref))
                                                );
                                                let hfr = hfr_storage.create(|dst| {
                                                    ffi::asset_manager_load_sync(
                                                        dst,
                                                        ffi::engine_get_asset_manager(
                                                            ffi::engine_instance(),
                                                        ),
                                                        type_file,
                                                    );
                                                });
                                                if ffi::asset_ref_valid_2(hfr) {
                                                    if ffi::std_different_2(
                                                    ffi::asset_ref_get_2(hfr).add(HOTSPOT_FILE_BILLBOARD_COLOR_MAP),
                                                     c_text(c"Data/UI/spawner/thumbs/Hotspot/empty.png")
                                                ) {
                                                    ffi::hotspot_set_billboard_color_map(
                                                        this,
                                                         ffi::asset_ref_get_2(hfr).add(HOTSPOT_FILE_BILLBOARD_COLOR_MAP)
                                                    );
                                                }
                                                    ffi::hotspot_set_script_file(
                                                        this,
                                                        ffi::asset_ref_get_2(hfr)
                                                            .add(HOTSPOT_FILE_SCRIPT),
                                                    );
                                                } else {
                                                    ret = false;
                                                }
                                            }
                                            break 'choice_2;
                                        }
                                        {
                                            ffi::entity_description_field_read_int_vec(
                                                field,
                                                this.add(OBJECT_UNFINALIZED_CONNECTED_TO),
                                            );
                                            break 'choice_2;
                                        }
                                        {
                                            ffi::entity_description_field_read_int_vec(
                                                field,
                                                this.add(OBJECT_UNFINALIZED_CONNECTED_FROM),
                                            );
                                            break 'choice_2;
                                        }
                                    }
                                    key if key == (EDF_CONNECTIONS as i32) => {
                                        {
                                            ffi::entity_description_field_read_int_vec(
                                                field,
                                                this.add(OBJECT_UNFINALIZED_CONNECTED_TO),
                                            );
                                            break 'choice_2;
                                        }
                                        {
                                            ffi::entity_description_field_read_int_vec(
                                                field,
                                                this.add(OBJECT_UNFINALIZED_CONNECTED_FROM),
                                            );
                                            break 'choice_2;
                                        }
                                    }
                                    key if key == (EDF_CONNECTIONS_FROM as i32) => {
                                        ffi::entity_description_field_read_int_vec(
                                            field,
                                            this.add(OBJECT_UNFINALIZED_CONNECTED_FROM),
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

// Hotspot::SetBillboardColorMap
pub(crate) unsafe extern "C" fn hotspot_set_billboard_color_map(this: Ptr, color_map: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
            ffi::asset_ref_assign(
                this.add(HOTSPOT_BILLBOARD_TEXTURE_REF),
                tmp.create(|dst| {
                    ffi::asset_manager_load_sync_2(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        color_map,
                        PX_SRGB,
                        0i32 as u32,
                    );
                }),
            );
        }
        if (ffi::asset_ref_valid(this.add(HOTSPOT_BILLBOARD_TEXTURE_REF)) as i32) == (false as i32)
        {
            {
                crate::logging::Line::new(ERROR, b"__", b"hotspot.cpp", 439)
                    .bytes(b"Failed to load Hotspot Billboard texture: ")
                    .text(color_map)
                    .bytes(b" for ")
                    .pointer((this) as *mut u8)
                    .newline();
            }
        }
    }
}

// GetWind
pub(crate) unsafe fn get_wind(
    mut check_where: crate::view::Components<3>,
    curr_game_time: f32,
    change_rate: f32,
) -> crate::view::Components<3> {
    let check_where = (&raw mut check_where).cast::<u8>();

    unsafe {
        let wind_vel_storage = std::pin::pin!(Storage::<12>::new(None));
        let wind_vel = wind_vel_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        {
            let place = check_where.wrapping_offset((0i32 as isize).wrapping_mul(4));
            *place.cast::<f32>() =
                *place.cast::<f32>() + ((curr_game_time * 0.7_f32) * change_rate);
        };
        {
            let place = check_where.wrapping_offset((1i32 as isize).wrapping_mul(4));
            *place.cast::<f32>() =
                *place.cast::<f32>() + ((curr_game_time * 0.3_f32) * change_rate);
        };
        {
            let place = check_where.wrapping_offset((2i32 as isize).wrapping_mul(4));
            *place.cast::<f32>() = *place.cast::<f32>() + ((curr_game_time * 0.5f32) * change_rate);
        };
        *(wind_vel.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>() =
            (ffi::std_sin(
                *(check_where.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>(),
            ) + ffi::std_cos(
                *(check_where.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()
                    * 1.3_f32,
            )) + ffi::std_sin(
                *(check_where.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>()
                    * 3.0f32,
            );
        *(wind_vel.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>() = (ffi::std_sin(
            *(check_where.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>() * 1.2_f32,
        )
            + ffi::std_cos(
                *(check_where.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()
                    * 1.8_f32,
            ))
            + ffi::std_sin(
                *(check_where.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>()
                    * 0.8_f32,
            );
        *(wind_vel.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>() = (ffi::std_sin(
            *(check_where.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>() * 1.6_f32,
        )
            + ffi::std_cos(
                *(check_where.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()
                    * 0.5f32,
            ))
            + ffi::std_sin(
                *(check_where.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>()
                    * 1.2_f32,
            );
        crate::view::Components::<3>::load(wind_vel)
    }
}

// Hotspot::Reload
pub(crate) unsafe extern "C" fn hotspot_reload(this: Ptr) {
    unsafe {
        if !(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>()).is_null() {
            ffi::as_context_call_script_function(
                *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                *this
                    .add(HOTSPOT_AS_FUNCS)
                    .add(PRE_SCRIPT_RELOAD)
                    .cast::<i32>(),
            );
            ffi::as_context_reload(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>());
            ffi::as_context_call_script_function(
                *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                *this
                    .add(HOTSPOT_AS_FUNCS)
                    .add(POST_SCRIPT_RELOAD)
                    .cast::<i32>(),
            );
        }
    }
}

// CFireRibbonUpdate
pub(crate) unsafe extern "C" fn c_fire_ribbon_update(
    obj: Ptr,
    delta_time: f32,
    curr_game_time: f32,
    fire_pos: Ptr,
) {
    unsafe {
        let particles: Ptr = ffi::as_i_script_object_get_address_of_property(obj, 0i32 as u32);
        let _rel_pos: Ptr = ffi::as_i_script_object_get_address_of_property(obj, 1i32 as u32);
        let pos: Ptr = ffi::as_i_script_object_get_address_of_property(obj, 2i32 as u32);
        let _base_rand: Ptr = ffi::as_i_script_object_get_address_of_property(obj, 3i32 as u32);
        let spawn_new_particle_delay: Ptr =
            ffi::as_i_script_object_get_address_of_property(obj, 4i32 as u32);
        {
            let place = spawn_new_particle_delay;
            *place.cast::<f32>() = *place.cast::<f32>() - delta_time;
        };
        if *spawn_new_particle_delay.cast::<f32>() <= 0.0f32 {
            ffi::c_script_array_resize(
                particles,
                ffi::c_script_array_get_size(particles).wrapping_add(1i32 as u32),
            );
            let particle: Ptr = ffi::c_script_array_at(
                particles,
                ffi::c_script_array_get_size(particles).wrapping_sub(1i32 as u32),
            );
            view::Components::<3>::load(pos).store(
                ffi::as_i_script_object_get_address_of_property(particle, 0i32 as u32),
            );
            {
                let tmp = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp.create(|dst| {
                    (view::Components::<3>([(0.0f64 as f32), (0.0f64 as f32), (0.0f64 as f32)]))
                        .store(dst);
                }))
                .store(ffi::as_i_script_object_get_address_of_property(
                    particle,
                    1i32 as u32,
                ));
            }
            *(ffi::as_i_script_object_get_address_of_property(particle, 2i32 as u32))
                .cast::<f32>() = ffi::ranged_random_float(0.5f64 as f32, 1.5f64 as f32);
            *(ffi::as_i_script_object_get_address_of_property(particle, 3i32 as u32))
                .cast::<f32>() = curr_game_time;
            while *spawn_new_particle_delay.cast::<f32>() <= 0.0f32 {
                {
                    let place = spawn_new_particle_delay;
                    *place.cast::<f32>() = *place.cast::<f32>() + 0.1_f32;
                };
            }
        }
        let max_particles: i32 = 5i32;
        if (ffi::c_script_array_get_size(particles) as i32) > max_particles {
            {
                let mut i: i32 = 0i32;
                while i < max_particles {
                    {
                        let dst_particle: Ptr = ffi::c_script_array_at(particles, i as u32);
                        let src_particle: Ptr = ffi::c_script_array_at(
                            particles,
                            (ffi::c_script_array_get_size(particles)
                                .wrapping_sub(max_particles as u32))
                            .wrapping_add(i as u32),
                        );
                        ffi::as_i_script_object_copy_from(dst_particle, src_particle);
                    }
                    i = i.wrapping_add(1i32);
                }
            }
            ffi::c_script_array_resize(particles, max_particles as u32);
        }
        {
            let mut i_2: i32 = 0i32;
            let len: i32 = ffi::c_script_array_get_size(particles) as i32;
            while i_2 < len {
                {
                    let particle_2: Ptr = ffi::c_script_array_at(particles, i_2 as u32);
                    let particle_pos: Ptr =
                        ffi::as_i_script_object_get_address_of_property(particle_2, 0i32 as u32);
                    let particle_vel: Ptr =
                        ffi::as_i_script_object_get_address_of_property(particle_2, 1i32 as u32);
                    let particle_heat: Ptr =
                        ffi::as_i_script_object_get_address_of_property(particle_2, 2i32 as u32);
                    {
                        let target = particle_vel;
                        view::Components::<3>::load(target)
                            .mul(view::Components::<3>::splat(ffi::std_pow(
                                0.2_f32, delta_time,
                            )))
                            .store(target)
                    };
                    {
                        let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                        {
                            let target = particle_pos;
                            view::Components::<3>::load(target)
                                .add(view::Components::<3>::load(tmp_2.create(|dst| {
                                    ffi::star(dst, particle_vel, delta_time);
                                })))
                                .store(target)
                        };
                    }
                    {
                        let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                        {
                            let target = particle_vel;
                            view::Components::<3>::load(target)
                                .add(view::Components::<3>::load(tmp_6.create(|dst| {
                                    ffi::star(
                                        dst,
                                        tmp_5.create(|dst| {
                                            ffi::star(
                                                dst,
                                                tmp_4.create(|dst| {
                                                    ffi::get_wind(
                                                        crate::view::Components::<3>::load(
                                                            tmp_3.create(|dst| {
                                                                ffi::star(
                                                                    dst,
                                                                    particle_pos,
                                                                    5.0f32,
                                                                );
                                                            }),
                                                        ),
                                                        curr_game_time,
                                                        10.0f32,
                                                    )
                                                    .store(dst);
                                                }),
                                                delta_time,
                                            );
                                        }),
                                        1.0f32,
                                    );
                                })))
                                .store(target)
                        };
                    }
                    {
                        let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
                        {
                            let target = particle_vel;
                            view::Components::<3>::load(target)
                                .add(view::Components::<3>::load(tmp_10.create(|dst| {
                                    ffi::star(
                                        dst,
                                        tmp_9.create(|dst| {
                                            ffi::star(
                                                dst,
                                                tmp_8.create(|dst| {
                                                    ffi::get_wind(
                                                        crate::view::Components::<3>::load(
                                                            tmp_7.create(|dst| {
                                                                ffi::star(
                                                                    dst,
                                                                    particle_pos,
                                                                    30.0f32,
                                                                );
                                                            }),
                                                        ),
                                                        curr_game_time,
                                                        10.0f32,
                                                    )
                                                    .store(dst);
                                                }),
                                                delta_time,
                                            );
                                        }),
                                        2.0f32,
                                    );
                                })))
                                .store(target)
                        };
                    }
                    let rel_storage = std::pin::pin!(Storage::<12>::new(None));
                    let rel = rel_storage.create(|dst| {
                        view::Components::<3>::load(particle_pos)
                            .sub(view::Components::<3>::load(fire_pos))
                            .store(dst);
                    });
                    *(rel.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>() =
                        0.0f64 as f32;
                    {
                        {
                            let place = particle_heat;
                            *place.cast::<f32>() = *place.cast::<f32>()
                                - ((delta_time
                                    * (2.0f32
                                        + crate::math::scalar::minimum::<f32>(
                                            1.0f32,
                                            ffi::powf(
                                                view::Components::<3>::load(rel)
                                                    .dot(view::Components::<3>::load(rel)),
                                                2.0f64 as f32,
                                            ) * 64.0f32,
                                        )))
                                    * 2.0f32);
                        };
                    }
                    if (view::Components::<3>::load(rel).dot(view::Components::<3>::load(rel))
                        as f64)
                        > 1.0f64
                    {
                        {
                            let tmp_13 = std::pin::pin!(Storage::<12>::new(None));
                            view::Components::<3>::load(tmp_13.create(|dst| {
                                ffi::normalize(dst, rel);
                            }))
                            .store(rel);
                        }
                    }
                    {
                        let tmp_14 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_15 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_16 = std::pin::pin!(Storage::<12>::new(None));
                        {
                            let target = particle_vel;
                            view::Components::<3>::load(target)
                                .add(view::Components::<3>::load(tmp_16.create(|dst| {
                                    ffi::star(
                                        dst,
                                        tmp_15.create(|dst| {
                                            ffi::star(
                                                dst,
                                                tmp_14.create(|dst| {
                                                    ffi::star(dst, rel, delta_time);
                                                }),
                                                -3.0f32,
                                            );
                                        }),
                                        6.0f32,
                                    );
                                })))
                                .store(target)
                        };
                    }
                    {
                        let place = particle_vel.wrapping_offset((1i32 as isize).wrapping_mul(4));
                        *place.cast::<f32>() = *place.cast::<f32>() + (delta_time * 12.0f32);
                    };
                }
                i_2 = i_2.wrapping_add(1i32);
            }
        }
    }
}

// CFireRibbonPreDraw
pub(crate) unsafe extern "C" fn c_fire_ribbon_pre_draw(obj: Ptr, curr_game_time: f32) {
    unsafe {
        let particles: Ptr = ffi::as_i_script_object_get_address_of_property(obj, 0i32 as u32);
        let base_rand: Ptr = ffi::as_i_script_object_get_address_of_property(obj, 3i32 as u32);
        let debug_draw: Ptr = ffi::debug_draw_instance();
        let ribbon_id: i32 = ffi::debug_draw_add_ribbon(debug_draw, DELETE_ON_DRAW);
        let element: Ptr = ffi::debug_draw_get_element(ffi::debug_draw_instance(), ribbon_id);
        let ribbon: Ptr = element;
        let flame_width: f32 = 0.12_f32;
        {
            let mut i: i32 = 0i32;
            let len: i32 = ffi::c_script_array_get_size(particles) as i32;
            while i < len {
                {
                    let particle: Ptr = ffi::c_script_array_at(particles, i as u32);
                    let particle_pos: Ptr =
                        ffi::as_i_script_object_get_address_of_property(particle, 0i32 as u32);
                    let _particle_vel: Ptr =
                        ffi::as_i_script_object_get_address_of_property(particle, 1i32 as u32);
                    let particle_heat: Ptr =
                        ffi::as_i_script_object_get_address_of_property(particle, 2i32 as u32);
                    let particle_spawn_time: Ptr =
                        ffi::as_i_script_object_get_address_of_property(particle, 3i32 as u32);
                    {
                        let tmp = std::pin::pin!(Storage::<16>::new(None));
                        ffi::debug_draw_ribbon_add_point(
                            ribbon,
                            particle_pos,
                            tmp.create(|dst| {
                                (view::Components::<4>([
                                    *particle_heat.cast::<f32>(),
                                    (*particle_spawn_time.cast::<f32>() + *base_rand.cast::<f32>()),
                                    (curr_game_time + *base_rand.cast::<f32>()),
                                    (0.0f64 as f32),
                                ]))
                                .store(dst);
                            }),
                            flame_width,
                        );
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
    }
}

// ASSetCollisionEnabled
pub(crate) unsafe extern "C" fn as_set_collision_enabled(hotspot: Ptr, val: bool) {
    unsafe {
        if (val as i32) != (*hotspot.add(HOTSPOT_ABSTRACT_COLLISION).cast::<bool>() as i32) {
            *hotspot.add(HOTSPOT_ABSTRACT_COLLISION).cast::<bool>() = val;
            ffi::hotspot_update_collision_shape(hotspot);
        }
    }
}

// Hotspot::AcceptConnectionsFromImplemented
pub(crate) unsafe extern "C" fn hotspot_accept_connections_from_implemented(this: Ptr) -> bool {
    unsafe {
        if (*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>()).is_null() {
            return false;
        }
        ffi::as_context_has_function(
            *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
            *this
                .add(HOTSPOT_AS_FUNCS)
                .add(ACCEPT_CONNECTIONS_FROM_OBJ)
                .cast::<i32>(),
        ) || ffi::as_context_has_function(
            *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
            *this
                .add(HOTSPOT_AS_FUNCS)
                .add(ACCEPT_CONNECTIONS_FROM)
                .cast::<i32>(),
        )
    }
}

// Hotspot::AcceptConnectionsFrom
pub(crate) unsafe extern "C" fn hotspot_accept_connections_from(
    this: Ptr,
    type_value: u32,
    other: Ptr,
) -> bool {
    unsafe {
        let mut return_value: bool = false;
        if !(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>()).is_null() {
            let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
            let args = args_storage.create(|dst| {
                ffi::init_as_arglist(dst);
            });
            let ret_val_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_as_arg)));
            let ret_val = ret_val_storage.create(|dst| {
                ffi::init_as_arg(dst);
            });
            *ret_val.add(AS_ARG_TYPE).cast::<u32>() = AS_BOOL;
            *ret_val.add(AS_ARG_DATA).cast::<Ptr>() = (&raw mut return_value).cast::<u8>();
            ffi::as_arglist_add_object(args, other);
            if !(ffi::as_context_call_script_function_3(
                *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                *this
                    .add(HOTSPOT_AS_FUNCS)
                    .add(ACCEPT_CONNECTIONS_FROM_OBJ)
                    .cast::<i32>(),
                args,
                ret_val,
            )) {
                ffi::as_arglist_clear(args);
                {
                    let tmp = std::pin::pin!(Storage::<4>::new(None));
                    ffi::as_arglist_add_3(args, tmp.put(type_value as i32));
                }
                ffi::as_context_call_script_function_3(
                    *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                    *this
                        .add(HOTSPOT_AS_FUNCS)
                        .add(ACCEPT_CONNECTIONS_FROM)
                        .cast::<i32>(),
                    args,
                    ret_val,
                );
            }
        }
        return_value
    }
}

// Hotspot::AcceptConnectionsTo
pub(crate) unsafe extern "C" fn hotspot_accept_connections_to(this: Ptr, other: Ptr) -> bool {
    unsafe {
        let mut return_value: bool = false;
        if !(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>()).is_null() {
            let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
            let args = args_storage.create(|dst| {
                ffi::init_as_arglist(dst);
            });
            let ret_val_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_as_arg)));
            let ret_val = ret_val_storage.create(|dst| {
                ffi::init_as_arg(dst);
            });
            *ret_val.add(AS_ARG_TYPE).cast::<u32>() = AS_BOOL;
            *ret_val.add(AS_ARG_DATA).cast::<Ptr>() = (&raw mut return_value).cast::<u8>();
            ffi::as_arglist_add_object(args, other);
            ffi::as_context_call_script_function_3(
                *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                *this
                    .add(HOTSPOT_AS_FUNCS)
                    .add(ACCEPT_CONNECTIONS_TO_OBJ)
                    .cast::<i32>(),
                args,
                ret_val,
            );
        }
        return_value
    }
}

// Hotspot::ConnectTo
pub(crate) unsafe extern "C" fn hotspot_connect_to(
    this: Ptr,
    other: Ptr,
    _checking_other: bool,
) -> bool {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(tmp_4.create(|dst| {
                ffi::std_find(
                    dst,
                    tmp.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<4>(this.add(OBJECT_CONNECTED_TO)).first,
                        );
                    }),
                    tmp_2.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<4>(this.add(OBJECT_CONNECTED_TO)).last,
                        );
                    }),
                    tmp_3.put(ffi::object_get_id(other)),
                );
            })) != view::cursor(tmp_5.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(this.add(OBJECT_CONNECTED_TO)).last);
            }))
        } {
            return false;
        }
        let mut return_value: bool = false;
        if !(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>()).is_null() {
            let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
            let args = args_storage.create(|dst| {
                ffi::init_as_arglist(dst);
            });
            ffi::as_arglist_add_object(args, other);
            let ret_val_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_as_arg)));
            let ret_val = ret_val_storage.create(|dst| {
                ffi::init_as_arg(dst);
            });
            *ret_val.add(AS_ARG_TYPE).cast::<u32>() = AS_BOOL;
            *ret_val.add(AS_ARG_DATA).cast::<Ptr>() = (&raw mut return_value).cast::<u8>();
            ffi::as_context_call_script_function_3(
                *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                *this.add(HOTSPOT_AS_FUNCS).add(CONNECT_TO).cast::<i32>(),
                args,
                ret_val,
            );
        }
        if return_value {
            {
                let tmp_6 = std::pin::pin!(Storage::<4>::new(None));
                ffi::vector_push_back(
                    this.add(OBJECT_CONNECTED_TO),
                    tmp_6.put(ffi::object_get_id(other)),
                );
            }
            ffi::object_connected_from(other, this);
        }
        return_value
    }
}

// Hotspot::Disconnect
pub(crate) unsafe extern "C" fn hotspot_disconnect(
    this: Ptr,
    other: Ptr,
    _from_socket: bool,
    _checking_other: bool,
) -> bool {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(tmp_4.create(|dst| {
                ffi::std_find(
                    dst,
                    tmp.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<4>(this.add(OBJECT_CONNECTED_TO)).first,
                        );
                    }),
                    tmp_2.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<4>(this.add(OBJECT_CONNECTED_TO)).last,
                        );
                    }),
                    tmp_3.put(ffi::object_get_id(other)),
                );
            })) == view::cursor(tmp_5.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(this.add(OBJECT_CONNECTED_TO)).last);
            }))
        } {
            return false;
        }
        let mut return_value: bool = false;
        if !(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>()).is_null() {
            let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
            let args = args_storage.create(|dst| {
                ffi::init_as_arglist(dst);
            });
            ffi::as_arglist_add_object(args, other);
            let ret_val_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_as_arg)));
            let ret_val = ret_val_storage.create(|dst| {
                ffi::init_as_arg(dst);
            });
            *ret_val.add(AS_ARG_TYPE).cast::<u32>() = AS_BOOL;
            *ret_val.add(AS_ARG_DATA).cast::<Ptr>() = (&raw mut return_value).cast::<u8>();
            ffi::as_context_call_script_function_3(
                *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                *this.add(HOTSPOT_AS_FUNCS).add(DISCONNECT).cast::<i32>(),
                args,
                ret_val,
            );
        }
        if return_value {
            {
                let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_8 = std::pin::pin!(Storage::<4>::new(None));
                let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                tmp_13.create(|dst| {
                    ffi::vector_erase(
                        dst,
                        this.add(OBJECT_CONNECTED_TO),
                        tmp_10.create(|dst| {
                            ffi::init_normal_iterator(
                                dst,
                                tmp_9.create(|dst| {
                                    ffi::std_remove(
                                        dst,
                                        tmp_6.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<4>(this.add(OBJECT_CONNECTED_TO))
                                                    .first,
                                            );
                                        }),
                                        tmp_7.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<4>(this.add(OBJECT_CONNECTED_TO))
                                                    .last,
                                            );
                                        }),
                                        tmp_8.put(ffi::object_get_id(other)),
                                    );
                                }),
                            );
                        }),
                        tmp_12.create(|dst| {
                            ffi::init_normal_iterator(
                                dst,
                                tmp_11.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<4>(this.add(OBJECT_CONNECTED_TO)).last,
                                    );
                                }),
                            );
                        }),
                    );
                });
            }
            ffi::object_disconnected_from(other, this);
        }
        return_value
    }
}

// Hotspot::ConnectedFrom
pub(crate) unsafe extern "C" fn hotspot_connected_from(this: Ptr, other: Ptr) {
    unsafe {
        if !(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>()).is_null() {
            let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
            let args = args_storage.create(|dst| {
                ffi::init_as_arglist(dst);
            });
            ffi::as_arglist_add_object(args, other);
            ffi::as_context_call_script_function_2(
                *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                *this.add(HOTSPOT_AS_FUNCS).add(CONNECTED_FROM).cast::<i32>(),
                args,
            );
        }
        {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::vector_push_back(
                this.add(OBJECT_CONNECTED_FROM),
                tmp.put(ffi::object_get_id(other)),
            );
        }
    }
}

// Hotspot::DisconnectedFrom
pub(crate) unsafe extern "C" fn hotspot_disconnected_from(this: Ptr, other: Ptr) {
    unsafe {
        if !(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>()).is_null() {
            let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
            let args = args_storage.create(|dst| {
                ffi::init_as_arglist(dst);
            });
            ffi::as_arglist_add_object(args, other);
            ffi::as_context_call_script_function_2(
                *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                *this
                    .add(HOTSPOT_AS_FUNCS)
                    .add(DISCONNECTED_FROM)
                    .cast::<i32>(),
                args,
            );
        }
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
            tmp_8.create(|dst| {
                ffi::vector_erase(
                    dst,
                    this.add(OBJECT_CONNECTED_FROM),
                    tmp_5.create(|dst| {
                        ffi::init_normal_iterator(
                            dst,
                            tmp_4.create(|dst| {
                                ffi::std_remove(
                                    dst,
                                    tmp.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<4>(this.add(OBJECT_CONNECTED_FROM))
                                                .first,
                                        );
                                    }),
                                    tmp_2.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<4>(this.add(OBJECT_CONNECTED_FROM))
                                                .last,
                                        );
                                    }),
                                    tmp_3.put(ffi::object_get_id(other)),
                                );
                            }),
                        );
                    }),
                    tmp_7.create(|dst| {
                        ffi::init_normal_iterator(
                            dst,
                            tmp_6.create(|dst| {
                                view::set_pointer(
                                    dst,
                                    view::elements::<4>(this.add(OBJECT_CONNECTED_FROM)).last,
                                );
                            }),
                        );
                    }),
                );
            });
        }
    }
}

// Hotspot::ASGetConnectedObjects
pub(crate) unsafe extern "C" fn hotspot_as_get_connected_objects(this: Ptr) -> Ptr {
    unsafe {
        let engine: Ptr = ffi::as_context_get_engine(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>());
        let array_type: Ptr =
            ffi::as_i_script_engine_get_type_info_by_decl(engine, c_text(c"array<int>"));
        let array: Ptr = ffi::c_script_array_create(array_type);
        ffi::c_script_array_reserve(
            array,
            view::elements::<4>(this.add(OBJECT_CONNECTED_TO)).len() as u32,
        );
        {
            let range1: Ptr = this.add(OBJECT_CONNECTED_TO);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let i: Ptr = view::cursor(begin1);
                    {
                        ffi::c_script_array_insert_last(array, i);
                    }
                }
                view::advance_cursor(begin1, 4);
            }
        }
        array
    }
}

// Hotspot::HasCustomGUI
pub(crate) unsafe extern "C" fn hotspot_has_custom_gui(this: Ptr) -> bool {
    unsafe {
        !(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>()).is_null()
            && ffi::as_context_has_function(
                *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                *this
                    .add(HOTSPOT_AS_FUNCS)
                    .add(LAUNCH_CUSTOM_GUI)
                    .cast::<i32>(),
            )
    }
}

// Hotspot::LaunchCustomGUI
pub(crate) unsafe extern "C" fn hotspot_launch_custom_gui(this: Ptr) {
    unsafe {
        if !(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>()).is_null() {
            ffi::as_context_call_script_function(
                *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                *this
                    .add(HOTSPOT_AS_FUNCS)
                    .add(LAUNCH_CUSTOM_GUI)
                    .cast::<i32>(),
            );
        }
    }
}

// Hotspot::ObjectInspectorReadOnly
pub(crate) unsafe extern "C" fn hotspot_object_inspector_read_only(this: Ptr) -> bool {
    unsafe {
        let mut return_value: bool = false;
        if !(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>()).is_null() {
            let ret_val_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_as_arg)));
            let ret_val = ret_val_storage.create(|dst| {
                ffi::init_as_arg(dst);
            });
            *ret_val.add(AS_ARG_TYPE).cast::<u32>() = AS_BOOL;
            *ret_val.add(AS_ARG_DATA).cast::<Ptr>() = (&raw mut return_value).cast::<u8>();
            ffi::as_context_call_script_function_3(
                *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                *this
                    .add(HOTSPOT_AS_FUNCS)
                    .add(OBJECT_INSPECTOR_READ_ONLY)
                    .cast::<i32>(),
                NULL,
                ret_val,
            );
        }
        return_value
    }
}

// Hotspot::HasFunction
pub(crate) unsafe extern "C" fn hotspot_has_function(this: Ptr, function_definition: Ptr) -> bool {
    unsafe {
        let mut result_2: bool = false;
        if !(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>()).is_null() {
            result_2 = ffi::as_context_has_function_2(
                *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                function_definition,
            );
        }
        result_2
    }
}

// Hotspot::QueryIntFunction
pub(crate) unsafe extern "C" fn hotspot_query_int_function(this: Ptr, function: Ptr) -> i32 {
    unsafe {
        if !(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>()).is_null() {
            let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
            let args = args_storage.create(|dst| {
                ffi::init_as_arglist(dst);
            });
            let mut val: i32 = 0i32;
            let return_val_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_as_arg)));
            let return_val = return_val_storage.create(|dst| {
                ffi::init_as_arg(dst);
            });
            *return_val.add(AS_ARG_TYPE).cast::<u32>() = AS_INT;
            *return_val.add(AS_ARG_DATA).cast::<Ptr>() = (&raw mut val).cast::<u8>();
            ffi::as_context_call_script_function_4(
                *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                function,
                args,
                return_val,
            );
            val
        } else {
            1i32.wrapping_neg()
        }
    }
}

// Hotspot::QueryIntFunction
pub(crate) unsafe extern "C" fn hotspot_query_int_function_2(
    this: Ptr,
    function: Ptr,
    mut argument: i32,
) -> i32 {
    unsafe {
        if !(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>()).is_null()
            && ffi::as_context_has_function_2(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(), function)
        {
            let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
            let args = args_storage.create(|dst| {
                ffi::init_as_arglist(dst);
            });
            ffi::as_arglist_add_3(args, (&raw mut argument).cast::<u8>());
            let mut val: i32 = 1i32.wrapping_neg();
            let return_val_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_as_arg)));
            let return_val = return_val_storage.create(|dst| {
                ffi::init_as_arg(dst);
            });
            *return_val.add(AS_ARG_TYPE).cast::<u32>() = AS_INT;
            *return_val.add(AS_ARG_DATA).cast::<Ptr>() = (&raw mut val).cast::<u8>();
            ffi::as_context_call_script_function_4(
                *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                function,
                args,
                return_val,
            );
            return val;
        }
        1i32.wrapping_neg()
    }
}

// Hotspot::QueryBoolFunction
pub(crate) unsafe extern "C" fn hotspot_query_bool_function(this: Ptr, function: Ptr) -> bool {
    unsafe {
        if !(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>()).is_null() {
            let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
            let args = args_storage.create(|dst| {
                ffi::init_as_arglist(dst);
            });
            let mut val: bool = false;
            let return_val_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_as_arg)));
            let return_val = return_val_storage.create(|dst| {
                ffi::init_as_arg(dst);
            });
            *return_val.add(AS_ARG_TYPE).cast::<u32>() = AS_BOOL;
            *return_val.add(AS_ARG_DATA).cast::<Ptr>() = (&raw mut val).cast::<u8>();
            ffi::as_context_call_script_function_4(
                *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                function,
                args,
                return_val,
            );
            val
        } else {
            false
        }
    }
}

// Hotspot::QueryFloatFunction
pub(crate) unsafe extern "C" fn hotspot_query_float_function(this: Ptr, function: Ptr) -> f32 {
    unsafe {
        if !(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>()).is_null() {
            let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
            let args = args_storage.create(|dst| {
                ffi::init_as_arglist(dst);
            });
            let mut val: f32 = 0.0f32;
            let return_val_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_as_arg)));
            let return_val = return_val_storage.create(|dst| {
                ffi::init_as_arg(dst);
            });
            *return_val.add(AS_ARG_TYPE).cast::<u32>() = AS_FLOAT;
            *return_val.add(AS_ARG_DATA).cast::<Ptr>() = (&raw mut val).cast::<u8>();
            ffi::as_context_call_script_function_4(
                *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                function,
                args,
                return_val,
            );
            val
        } else {
            -1.0f32
        }
    }
}

// Hotspot::QueryStringFunction
pub(crate) unsafe extern "C" fn hotspot_query_string_function(
    output: Ptr,
    this: Ptr,
    function: Ptr,
) -> Ptr {
    unsafe {
        if !(*this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>()).is_null() {
            let args_storage = std::pin::pin!(Storage::<144>::new(Some(ffi::drop_as_arglist)));
            let args = args_storage.create(|dst| {
                ffi::init_as_arglist(dst);
            });
            let val_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let _val = val_storage.create(|dst| {
                ffi::init_basic_string_3(dst);
            });
            let return_val_storage = std::pin::pin!(Storage::<72>::new(Some(ffi::drop_as_arg)));
            let return_val = return_val_storage.create(|dst| {
                ffi::init_as_arg(dst);
            });
            *return_val.add(AS_ARG_TYPE).cast::<u32>() = AS_STRING;
            ffi::as_context_call_script_function_4(
                *this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>(),
                function,
                args,
                return_val,
            );
            ffi::init_basic_string_2(output, return_val.add(AS_ARG_STR_DATA));
            output
        } else {
            ffi::init_basic_string(output, c_text(c""));
            output
        }
    }
}

// ConnectTo
pub(crate) unsafe extern "C" fn connect_to(obj: Ptr, other: Ptr) -> bool {
    unsafe {
        if other.is_null() {
            return false;
        }
        ffi::hotspot_connect_to(obj, other)
    }
}

// Disconnect
pub(crate) unsafe extern "C" fn disconnect(obj: Ptr, other: Ptr) -> bool {
    unsafe {
        if other.is_null() {
            return false;
        }
        ffi::hotspot_disconnect(obj, other)
    }
}

// DefineHotspotTypePublic
pub(crate) unsafe extern "C" fn define_hotspot_type_public(as_context: Ptr) {
    unsafe {
        ffi::as_context_register_object_type(
            as_context,
            c_text(c"Hotspot"),
            0i32,
            ((AS_OBJ_REF as i32) | (AS_OBJ_NOCOUNT as i32)) as u32,
        );
        ffi::as_i_script_engine_register_interface(
            ffi::as_context_get_engine(as_context),
            c_text(c"C_ACCEL"),
        );
        HostCall::Method(crate::objects::object::id as *const ()).method(
            as_context,
            c"Hotspot",
            c"int GetID()",
            None,
        );
        HostCall::Method(crate::objects::hotspot::hotspot_get_type_string as *const ()).method(
            as_context,
            c"Hotspot",
            c"string GetTypeString()",
            None,
        );
        HostCall::Method(crate::objects::hotspot::hotspot_as_has_var as *const ()).method(
            as_context,
            c"Hotspot",
            c"bool HasVar(string& in name)",
            None,
        );
        HostCall::Method(crate::objects::hotspot::hotspot_as_get_bool_var as *const ()).method(
            as_context,
            c"Hotspot",
            c"bool GetBoolVar(string& in name)",
            None,
        );
        HostCall::Method(crate::objects::hotspot::hotspot_as_get_int_var as *const ()).method(
            as_context,
            c"Hotspot",
            c"int GetIntVar(string& in name)",
            None,
        );
        HostCall::Method(crate::objects::hotspot::hotspot_as_get_array_int_var as *const ())
            .method(
                as_context,
                c"Hotspot",
                c"int GetArrayIntVar(const string &in name, int index)",
                None,
            );
        HostCall::Method(crate::objects::hotspot::hotspot_as_get_float_var as *const ()).method(
            as_context,
            c"Hotspot",
            c"float GetFloatVar(string& in name)",
            None,
        );
        HostCall::Method(crate::objects::hotspot::hotspot_as_set_int_var as *const ()).method(
            as_context,
            c"Hotspot",
            c"void SetIntVar(string& in name, int value)",
            None,
        );
        HostCall::Method(crate::objects::hotspot::hotspot_as_set_array_int_var as *const ())
            .method(
                as_context,
                c"Hotspot",
                c"void SetArrayIntVar(const string &in name, int index, int value)",
                None,
            );
        HostCall::Method(crate::objects::hotspot::hotspot_as_set_float_var as *const ()).method(
            as_context,
            c"Hotspot",
            c"void SetFloatVar(string& in name, float value)",
            None,
        );
        HostCall::Method(crate::objects::hotspot::hotspot_as_set_bool_var as *const ()).method(
            as_context,
            c"Hotspot",
            c"void SetBoolVar(string& in name, bool value)",
            None,
        );
        HostCall::Method(crate::objects::hotspot::hotspot_as_get_connected_objects as *const ())
            .method(
                as_context,
                c"Hotspot",
                c"array<int> @GetConnectedObjects()",
                None,
            );
        HostCall::Method(crate::objects::hotspot::hotspot_has_function as *const ()).method(
            as_context,
            c"Hotspot",
            c"bool HasFunction(const string &in function_definition)",
            None,
        );
        HostCall::Method(crate::objects::hotspot::hotspot_query_int_function as *const ()).method(
            as_context,
            c"Hotspot",
            c"int QueryIntFunction(const string &in function)",
            None,
        );
        HostCall::Method(crate::objects::hotspot::hotspot_query_int_function_2 as *const ())
            .method(
                as_context,
                c"Hotspot",
                c"int QueryIntFunction(const string &in function, int argument)",
                None,
            );
        HostCall::Method(crate::objects::hotspot::hotspot_query_bool_function as *const ()).method(
            as_context,
            c"Hotspot",
            c"bool QueryBoolFunction(const string &in function)",
            None,
        );
        HostCall::Method(crate::objects::hotspot::hotspot_query_float_function as *const ())
            .method(
                as_context,
                c"Hotspot",
                c"float QueryFloatFunction(const string &in function)",
                None,
            );
        HostCall::Method(crate::objects::hotspot::hotspot_query_string_function as *const ())
            .method(
                as_context,
                c"Hotspot",
                c"string QueryStringFunction(const string &in function)",
                None,
            );
        HostCall::ObjectFirst(self::as_set_collision_enabled as *const ()).method(
            as_context,
            c"Hotspot",
            c"void SetCollisionEnabled(bool)",
            None,
        );
        // Inherited from Object
        HostCall::ObjectFirst(crate::objects::hotspot::connect_to as *const ()).method(
            as_context,
            c"Hotspot",
            c"bool ConnectTo(Object@)",
            None,
        );
        HostCall::ObjectFirst(crate::objects::hotspot::disconnect as *const ()).method(
            as_context,
            c"Hotspot",
            c"bool Disconnect(Object@)",
            None,
        );
        HostCall::Cdecl(crate::objects::hotspot::c_fire_ribbon_update as *const ()).function(
            as_context,
            c"void CFireRibbonUpdate(C_ACCEL @, float delta_time, float curr_game_time, vec3 &in pos)",
            None,
        );
        HostCall::Cdecl(crate::objects::hotspot::c_fire_ribbon_pre_draw as *const ()).function(
            as_context,
            c"void CFireRibbonPreDraw(C_ACCEL @, float curr_game_time)",
            None,
        );
        ffi::as_context_docs_close_brace(as_context);
    }
}

pub(crate) unsafe extern "C" fn has_script(this: Ptr) -> bool {
    unsafe { !this.add(HOTSPOT_AS_CONTEXT).cast::<Ptr>().read().is_null() }
}

pub(crate) unsafe fn set_script_file(this: Ptr, file: Ptr) {
    unsafe {
        crate::text::assign(this.add(HOTSPOT_M_SCRIPT_FILE), file);
    }
}

#[cfg(test)]
mod dispatch_tests {
    use super::*;
    #[test]
    fn simulation_only_owns_transform_callbacks() {
        assert!(moves_geometry(b"Hotspots/Water_Bob_Fast.as"));
        assert!(moves_geometry(b"hotspots/spike.as"));
        assert!(!moves_geometry(b"hotspots/water_bob.as"));
        assert!(!moves_geometry(b"hotspots/ambient_sound.as"));
        assert!(!moves_geometry(b"custom/hotspots/water_bob_fast.as"));
    }
}

pub(in crate::objects) mod lifetime;
pub(crate) use lifetime::INFO as CLASS;
