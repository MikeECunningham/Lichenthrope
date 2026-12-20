//! Objects/placeholderobject from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: placeholderobject.cpp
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
#[path = "bindings/placeholderobject.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text, view};

const PLACEHOLDER_OBJECT_UNSAVED_CHANGES: usize = 680;
const PLACEHOLDER_OBJECT_SPECIAL_TYPE: usize = 704;
const PLACEHOLDER_OBJECT_CONNECT_TO_TYPE_FILTER_FLAGS: usize = 712;
const PLACEHOLDER_OBJECT_VISIBLE: usize = 720;
const PLACEHOLDER_OBJECT_CONNECT_ID: usize = 724;
const PLACEHOLDER_OBJECT_TITLE_DEBUG_STRING_ID: usize = 848;
const PLACEHOLDER_OBJECT_EDITOR_LABEL_SCALE_PREV: usize = 868;
const OBJECT_BOX: usize = 64;
const BOX_DIMS: usize = 12;
const PLACEHOLDER_OBJECT_PREVIEW_OBJECTS: usize = 792;
const PLACEHOLDER_OBJECT_PREVIEW_PATH: usize = 728;
const ENV_OBJECT_PLACEHOLDER: usize = 1088;
const ENV_OBJECT_ADDED_TO_PHYSICS_SCENE: usize = 1076;
const OBJECT_SCENEGRAPH: usize = 344;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const MAP_EDITOR_STATE: usize = 0;
const PLACEHOLDER_OBJECT_BILLBOARD_TEXTURE_REF: usize = 688;
const PLACEHOLDER_OBJECT_BILLBOARD_PATH: usize = 760;
const OBJECT_SP: usize = 360;
const ENTITY_DESCRIPTION_FIELDS: usize = 24;
const ENTITY_DESCRIPTION_FIELD_TYPE: usize = 0;
const ENTITY_DESCRIPTION_FIELD_DATA: usize = 8;
const OBJECT_OBJ_FILE: usize = 144;
const PLACEHOLDER_OBJECT_LABEL_POSITION_UPDATE: usize = 852;
const PLACEHOLDER_OBJECT_EDITOR_DISPLAY_NAME: usize = 648;
const PLACEHOLDER_OBJECT_PREV_EDITOR_LABEL: usize = 816;
const OBJECT_EDITOR_LABEL: usize = 176;
const OBJECT_EDITOR_LABEL_SCALE: usize = 220;
const OBJECT_EDITOR_LABEL_OFFSET: usize = 208;
const PLACEHOLDER_OBJECT_EDITOR_LABEL_OFFSET_PREV: usize = 856;
const K_SPAWN: u32 = 0u32;
const MOVEMENT_OBJECT: u32 = 21u32;
const ENV_OBJECT: u32 = 20u32;
const ERROR: u32 = 16u32;
const PLACEHOLDER_OBJECT: u32 = 35u32;
const K_IN_GAME: u32 = 0u32;
const K_PREVIEW_CAMERA: u32 = 2u32;
const DRAW: u32 = 7u32;
const K_EDITOR_CAMERA: u32 = 1u32;
const K_STRAIGHT: u32 = 1u32;
const DELETE_ON_DRAW: u32 = 0u32;
const EDF_FILE_PATH: u32 = 9u32;
const EDF_BILLBOARD_PATH: u32 = 10u32;
const EDF_SPECIAL_TYPE: u32 = 11u32;
const EDF_CONNECTIONS: u32 = 12u32;
const PX_SRGB: u32 = 1u32;
const HOTSPOT_OBJECT: u32 = 26u32;
const ANY_TYPE: u32 = 0u32;
const NO_TYPE: u32 = 1u32;
const K_CT_MOVEMENT_OBJECTS: u32 = 1u32;
const K_PLAYER_CONNECT: u32 = 2u32;
const PERSISTENT: u32 = 3u32;
const DD_NO_FLAG: u32 = 0u32;

// PlaceholderObject::PlaceholderObject
pub(crate) unsafe extern "C" fn initialize_placeholder_object_placeholder_object(this: Ptr) {
    unsafe {
        *this.add(PLACEHOLDER_OBJECT_UNSAVED_CHANGES).cast::<bool>() = false;
        *this.add(PLACEHOLDER_OBJECT_SPECIAL_TYPE).cast::<u32>() = K_SPAWN;
        *this
            .add(PLACEHOLDER_OBJECT_CONNECT_TO_TYPE_FILTER_FLAGS)
            .cast::<u64>() = 1u64.wrapping_shl((MOVEMENT_OBJECT as i32) as u32);
        *this.add(PLACEHOLDER_OBJECT_VISIBLE).cast::<bool>() = true;
        *this.add(PLACEHOLDER_OBJECT_CONNECT_ID).cast::<i32>() = 1i32.wrapping_neg();
        *this
            .add(PLACEHOLDER_OBJECT_TITLE_DEBUG_STRING_ID)
            .cast::<i32>() = 1i32.wrapping_neg();
        *this
            .add(PLACEHOLDER_OBJECT_EDITOR_LABEL_SCALE_PREV)
            .cast::<f32>() = 0.0f32;
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                (view::Components::<3>::splat(1.0f32)).store(dst);
            }))
            .store(this.add(OBJECT_BOX).add(BOX_DIMS));
        }
    }
}

// PlaceholderObject::DisposePreviewObjects
pub(crate) unsafe extern "C" fn placeholder_object_dispose_preview_objects(this: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(PLACEHOLDER_OBJECT_PREVIEW_OBJECTS);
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
                    let preview_object: Ptr = view::cursor(begin1);
                    {
                        ffi::delete_object(*preview_object.cast::<Ptr>());
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        ffi::vector_clear(this.add(PLACEHOLDER_OBJECT_PREVIEW_OBJECTS));
    }
}

// PlaceholderObject::SetPreview
pub(crate) unsafe extern "C" fn placeholder_object_set_preview(this: Ptr, path: Ptr) {
    unsafe {
        if ffi::std_equal(this.add(PLACEHOLDER_OBJECT_PREVIEW_PATH), path) {
            return;
        }
        ffi::basic_string_assign(this.add(PLACEHOLDER_OBJECT_PREVIEW_PATH), path);
        ffi::placeholder_object_dispose_preview_objects(this);
        let desc_list_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let desc_list = desc_list_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        let file_type_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let file_type = file_type_storage.create(|dst| {
            ffi::init_basic_string(dst);
        });
        let source_storage = std::pin::pin!(Storage::<4108>::new(None));
        let source = source_storage.create(|dst| {
            ffi::init_path(dst);
        });
        ffi::actors_editor_load_entities_from_file(path, desc_list, file_type, source);
        ffi::vector_reserve(
            this.add(PLACEHOLDER_OBJECT_PREVIEW_OBJECTS),
            view::elements::<48>(desc_list).len(),
        );
        {
            let range1: Ptr = desc_list;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let i: Ptr = view::cursor(begin1);
                    {
                        let mut obj: Ptr = ffi::create_object_from_desc(i);
                        if !obj.is_null() {
                            if (ffi::object_get_type(obj) as i32) == (ENV_OBJECT as i32) {
                                let eo: Ptr = obj;
                                *eo.add(ENV_OBJECT_PLACEHOLDER).cast::<bool>() = true;
                                *eo.add(ENV_OBJECT_ADDED_TO_PHYSICS_SCENE).cast::<bool>() = true;
                            }
                            if !(*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).is_null() {
                                *obj.add(OBJECT_SCENEGRAPH).cast::<Ptr>() =
                                    *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>();
                                ffi::object_initialize(obj);
                            }
                            ffi::vector_push_back(
                                this.add(PLACEHOLDER_OBJECT_PREVIEW_OBJECTS),
                                (&raw mut obj).cast::<u8>(),
                            );
                        } else {
                            {
                                crate::logging::Line::new(
                                    ERROR,
                                    b"__",
                                    b"placeholderobject.cpp",
                                    95,
                                )
                                .bytes(b"Failed at loading content for Placeholder Preview object")
                                .newline();
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 48);
            }
        }
    }
}

// PlaceholderObject::~PlaceholderObject
pub(crate) unsafe extern "C" fn destroy_placeholder_object_placeholder_object(this: Ptr) {
    unsafe {
        ffi::placeholder_object_clear_editor_label(this);
        ffi::placeholder_object_dispose_preview_objects(this);
    }
}

// PlaceholderObject::Draw
pub(crate) unsafe extern "C" fn placeholder_object_draw(this: Ptr) {
    unsafe {
        if *ffi::global_g_debug_runtime_disable_placeholder_object_draw().cast::<bool>() {
            return;
        }
        if (((!(ffi::map_editor_is_type_enabled(
            *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                .cast::<Ptr>(),
            PLACEHOLDER_OBJECT,
        )) || ((*((*((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>())
            .add(SCENE_GRAPH_MAP_EDITOR))
        .cast::<Ptr>())
        .add(MAP_EDITOR_STATE))
        .cast::<u32>() as i32)
            == (K_IN_GAME as i32)))
            || !(*this.add(PLACEHOLDER_OBJECT_VISIBLE).cast::<bool>()))
            || ffi::graphics_media_mode(ffi::graphics_instance()))
            || (ffi::camera_get_flags(ffi::active_cameras_get()) == (K_PREVIEW_CAMERA as i32))
        {
            if *this
                .add(PLACEHOLDER_OBJECT_TITLE_DEBUG_STRING_ID)
                .cast::<i32>()
                != 1i32.wrapping_neg()
            {
                ffi::debug_draw_set_visible(
                    ffi::debug_draw_instance(),
                    *this
                        .add(PLACEHOLDER_OBJECT_TITLE_DEBUG_STRING_ID)
                        .cast::<i32>(),
                    false,
                );
            }
        } else {
            if *this
                .add(PLACEHOLDER_OBJECT_TITLE_DEBUG_STRING_ID)
                .cast::<i32>()
                != 1i32.wrapping_neg()
            {
                ffi::debug_draw_set_visible(
                    ffi::debug_draw_instance(),
                    *this
                        .add(PLACEHOLDER_OBJECT_TITLE_DEBUG_STRING_ID)
                        .cast::<i32>(),
                    true,
                );
            }
            let old_shadow_cache_dirty: bool = *ffi::global_shadow_cache_dirty().cast::<bool>();
            {
                let range2: Ptr = this.add(PLACEHOLDER_OBJECT_PREVIEW_OBJECTS);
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
                        let preview_object: Ptr = view::cursor(begin2);
                        {
                            ffi::object_set_transformation_matrix(
                                *preview_object.cast::<Ptr>(),
                                ffi::object_get_transform(this),
                            );
                            ffi::object_receive_object_message(*preview_object.cast::<Ptr>(), DRAW);
                        }
                    }
                    view::advance_cursor(begin2, 8);
                }
            }
            *ffi::global_shadow_cache_dirty().cast::<bool>() = old_shadow_cache_dirty;
            if ffi::camera_get_flags(ffi::active_cameras_get()) == (K_EDITOR_CAMERA as i32) {
                if ffi::asset_ref_valid(this.add(PLACEHOLDER_OBJECT_BILLBOARD_TEXTURE_REF)) {
                    {
                        let tmp = std::pin::pin!(Storage::<4>::new(Some(ffi::drop_texture_ref)));
                        let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::debug_draw_add_billboard(
                            ffi::debug_draw_instance(),
                            tmp.create(|dst| {
                                ffi::texture_asset_get_texture_ref(
                                    dst,
                                    ffi::asset_ref_get(
                                        this.add(PLACEHOLDER_OBJECT_BILLBOARD_TEXTURE_REF),
                                    ),
                                );
                            }),
                            ffi::object_get_translation(this),
                            *(ffi::object_get_scale(this)
                                .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                            .cast::<f32>(),
                            tmp_2.create(|dst| {
                                (view::Components::<4>::splat(1.0f32)).store(dst);
                            }),
                            K_STRAIGHT,
                            DELETE_ON_DRAW,
                        );
                    }
                }
                ffi::placeholder_object_draw_editor_label(this);
            } else {
                ffi::placeholder_object_clear_editor_label(this);
            }
            if *this.add(PLACEHOLDER_OBJECT_CONNECT_ID).cast::<i32>() != 1i32.wrapping_neg() {
                let obj: Ptr = ffi::scene_graph_get_object_from_id(
                    *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                    *this.add(PLACEHOLDER_OBJECT_CONNECT_ID).cast::<i32>(),
                );
                if !obj.is_null() {
                    {
                        let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                        ffi::debug_draw_add_line(
                            ffi::debug_draw_instance(),
                            ffi::object_get_translation(this),
                            ffi::object_get_translation(obj),
                            tmp_3.create(|dst| {
                                (view::Components::<4>([1.0f32, 1.0f32, 1.0f32, 0.5f32]))
                                    .store(dst);
                            }),
                            DELETE_ON_DRAW,
                        );
                    }
                }
            }
        }
    }
}

// PlaceholderObject::GetDesc
pub(crate) unsafe extern "C" fn placeholder_object_get_desc(this: Ptr, desc: Ptr) {
    unsafe {
        ffi::object_get_desc(this, desc);
        ffi::entity_description_add_string(
            desc,
            EDF_FILE_PATH,
            this.add(PLACEHOLDER_OBJECT_PREVIEW_PATH),
        );
        if ffi::asset_ref_valid(this.add(PLACEHOLDER_OBJECT_BILLBOARD_TEXTURE_REF)) {
            ffi::entity_description_add_string(
                desc,
                EDF_BILLBOARD_PATH,
                this.add(PLACEHOLDER_OBJECT_BILLBOARD_PATH),
            );
        }
        {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::entity_description_add_int(
                desc,
                EDF_SPECIAL_TYPE,
                tmp.put(*this.add(PLACEHOLDER_OBJECT_SPECIAL_TYPE).cast::<u32>() as i32),
            );
        }
        let connections_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let connections = connections_storage.create(|dst| {
            ffi::init_vector_2(dst);
        });
        ffi::vector_push_back_2(connections, this.add(PLACEHOLDER_OBJECT_CONNECT_ID));
        ffi::entity_description_add_int_vec(desc, EDF_CONNECTIONS, connections);
    }
}

// PlaceholderObject::SetFromDesc
pub(crate) unsafe extern "C" fn placeholder_object_set_from_desc(this: Ptr, desc: Ptr) -> bool {
    unsafe {
        let ret: bool = ffi::object_set_from_desc(this, desc);
        if ret {
            // Kludge to fill in the idName: (if the idName field is blank -- fill it in based on the object id
            if {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                (ffi::script_params_has_param(
                    this.add(OBJECT_SP),
                    tmp.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"LocName"));
                    }),
                ) && ffi::script_params_is_param_string(
                    this.add(OBJECT_SP),
                    tmp_2.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"LocName"));
                    }),
                )) && ffi::std_equal_2(
                    ffi::script_params_get_string_val(
                        this.add(OBJECT_SP),
                        tmp_3.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"LocName"));
                        }),
                    ),
                    c_text(c""),
                )
            } {
                let location_chars_storage = std::pin::pin!(Storage::<256>::new(None));
                let location_chars = location_chars_storage.zeroed();
                ffi::sprintf(
                    location_chars,
                    c_text(c"location%d"),
                    ffi::object_get_id(this),
                );
                let location_str_storage =
                    std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let location_str = location_str_storage.create(|dst| {
                    ffi::init_basic_string_2(dst, location_chars);
                });
                {
                    let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::script_params_as_remove(
                        this.add(OBJECT_SP),
                        tmp_4.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"LocName"));
                        }),
                    );
                }
                {
                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::script_params_as_add_string(
                        this.add(OBJECT_SP),
                        tmp_5.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"LocName"));
                        }),
                        location_str,
                    );
                }
            }
            if {
                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                (ffi::script_params_has_param(
                    this.add(OBJECT_SP),
                    tmp_6.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"Name"));
                    }),
                ) && ffi::script_params_is_param_string(
                    this.add(OBJECT_SP),
                    tmp_7.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"Name"));
                    }),
                )) && ffi::std_equal_2(
                    ffi::script_params_get_string_val(
                        this.add(OBJECT_SP),
                        tmp_8.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"Name"));
                        }),
                    ),
                    c_text(c"arena_spawn"),
                )
            } {
                {
                    let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::placeholder_object_set_billboard(
                        this,
                        tmp_9.create(|dst| {
                            ffi::init_basic_string_2(
                                dst,
                                c_text(
                                    c"Data/UI/spawner/thumbs/Utility/placeholder_arena_spawn.png",
                                ),
                            );
                        }),
                    );
                }
            }
            if {
                let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                (ffi::script_params_has_param(
                    this.add(OBJECT_SP),
                    tmp_10.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"Name"));
                    }),
                ) && ffi::script_params_is_param_string(
                    this.add(OBJECT_SP),
                    tmp_11.create(|dst| {
                        ffi::init_basic_string_2(dst, c_text(c"Name"));
                    }),
                )) && ffi::std_equal_2(
                    ffi::script_params_get_string_val(
                        this.add(OBJECT_SP),
                        tmp_12.create(|dst| {
                            ffi::init_basic_string_2(dst, c_text(c"Name"));
                        }),
                    ),
                    c_text(c"arena_battle"),
                )
            } {
                {
                    let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::placeholder_object_set_billboard(
                        this,
                        tmp_13.create(|dst| {
                            ffi::init_basic_string_2(
                                dst,
                                c_text(
                                    c"Data/UI/spawner/thumbs/Utility/placeholder_arena_battle.png",
                                ),
                            );
                        }),
                    );
                }
            }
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
                                            let path_storage = std::pin::pin!(Storage::<32>::new(
                                                Some(ffi::drop_basic_string)
                                            ));
                                            let path = path_storage.create(|dst| {
                                                ffi::init_basic_string(dst);
                                            });
                                            ffi::entity_description_field_read_string(field, path);
                                            ffi::placeholder_object_set_preview(this, path);
                                            break 'choice_2;
                                        }
                                        {
                                            let path_2_storage = std::pin::pin!(
                                                Storage::<32>::new(Some(ffi::drop_basic_string))
                                            );
                                            let path_2 = path_2_storage.create(|dst| {
                                                ffi::init_basic_string(dst);
                                            });
                                            ffi::entity_description_field_read_string(
                                                field, path_2,
                                            );
                                            ffi::placeholder_object_set_billboard(this, path_2);
                                            break 'choice_2;
                                        }
                                        ffi::memread(
                                            this.add(PLACEHOLDER_OBJECT_SPECIAL_TYPE),
                                            4u64,
                                            1i32 as u64,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                    }
                                    key if key == (EDF_BILLBOARD_PATH as i32) => {
                                        {
                                            let path_2_storage_2 = std::pin::pin!(
                                                Storage::<32>::new(Some(ffi::drop_basic_string))
                                            );
                                            let path_2 = path_2_storage_2.create(|dst| {
                                                ffi::init_basic_string(dst);
                                            });
                                            ffi::entity_description_field_read_string(
                                                field, path_2,
                                            );
                                            ffi::placeholder_object_set_billboard(this, path_2);
                                            break 'choice_2;
                                        }
                                        ffi::memread(
                                            this.add(PLACEHOLDER_OBJECT_SPECIAL_TYPE),
                                            4u64,
                                            1i32 as u64,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                    }
                                    key if key == (EDF_SPECIAL_TYPE as i32) => {
                                        ffi::memread(
                                            this.add(PLACEHOLDER_OBJECT_SPECIAL_TYPE),
                                            4u64,
                                            1i32 as u64,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                    }
                                    key if key == (EDF_CONNECTIONS as i32) => {
                                        let connections_storage = std::pin::pin!(
                                            Storage::<24>::new(Some(ffi::drop_vector_2))
                                        );
                                        let connections = connections_storage.create(|dst| {
                                            ffi::init_vector_2(dst);
                                        });
                                        ffi::entity_description_field_read_int_vec(
                                            field,
                                            connections,
                                        );
                                        if !(view::elements::<4>(connections).is_empty()) {
                                            *this
                                                .add(PLACEHOLDER_OBJECT_CONNECT_ID)
                                                .cast::<i32>() =
                                                *(view::elements::<4>(connections)
                                                    .get(0i32 as u64))
                                                .cast::<i32>();
                                        }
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

// PlaceholderObject::SetVisible
pub(crate) unsafe extern "C" fn placeholder_object_set_visible(this: Ptr, visible: bool) {
    unsafe {
        *this.add(PLACEHOLDER_OBJECT_VISIBLE).cast::<bool>() = visible;
    }
}

// PlaceholderObject::GetSpecialType
pub(crate) unsafe extern "C" fn placeholder_object_get_special_type(this: Ptr) -> u32 {
    unsafe { *this.add(PLACEHOLDER_OBJECT_SPECIAL_TYPE).cast::<u32>() }
}

// PlaceholderObject::SetSpecialType
pub(crate) unsafe extern "C" fn placeholder_object_set_special_type(this: Ptr, val: u32) {
    unsafe {
        *this.add(PLACEHOLDER_OBJECT_SPECIAL_TYPE).cast::<u32>() = val;
    }
}

// PlaceholderObject::Initialize
pub(crate) unsafe extern "C" fn placeholder_object_initialize(this: Ptr) -> bool {
    unsafe {
        {
            let range1: Ptr = this.add(PLACEHOLDER_OBJECT_PREVIEW_OBJECTS);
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
                    let obj: Ptr = *view::cursor(begin1).cast::<Ptr>();
                    {
                        *obj.add(OBJECT_SCENEGRAPH).cast::<Ptr>() =
                            *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>();
                        ffi::object_initialize(obj);
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        ffi::basic_string_assign_2(this.add(OBJECT_OBJ_FILE), c_text(c"placeholder_object"));
        true
    }
}

// PlaceholderObject::SetBillboard
pub(crate) unsafe extern "C" fn placeholder_object_set_billboard(this: Ptr, path: Ptr) {
    unsafe {
        ffi::textures_set_wrap(ffi::textures_instance(), 33071i32 as u32, 33071i32 as u32);
        {
            let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            ffi::asset_ref_assign(
                this.add(PLACEHOLDER_OBJECT_BILLBOARD_TEXTURE_REF),
                tmp.create(|dst| {
                    ffi::asset_manager_load_sync(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        path,
                        PX_SRGB,
                        0i32 as u32,
                    );
                }),
            );
        }
        ffi::basic_string_assign(this.add(PLACEHOLDER_OBJECT_BILLBOARD_PATH), path);
    }
}

// PlaceholderObject::GetConnectToTypeFilterFlags
pub(crate) unsafe extern "C" fn placeholder_object_get_connect_to_type_filter_flags(
    this: Ptr,
) -> u64 {
    unsafe {
        *this
            .add(PLACEHOLDER_OBJECT_CONNECT_TO_TYPE_FILTER_FLAGS)
            .cast::<u64>()
    }
}

// PlaceholderObject::SetConnectToTypeFilterFlags
pub(crate) unsafe extern "C" fn placeholder_object_set_connect_to_type_filter_flags(
    this: Ptr,
    entity_type_flags: u64,
) {
    unsafe {
        *this
            .add(PLACEHOLDER_OBJECT_CONNECT_TO_TYPE_FILTER_FLAGS)
            .cast::<u64>() = entity_type_flags;
    }
}

// PlaceholderObject::ConnectTo
pub(crate) unsafe extern "C" fn placeholder_object_connect_to(
    this: Ptr,
    other: Ptr,
    checking_other: bool,
) -> bool {
    unsafe {
        if (ffi::object_get_type(other) as i32) == (HOTSPOT_OBJECT as i32) {
            return ffi::object_connect_to(this, other, checking_other);
        }
        if !ffi::placeholder_object_connectable(this) {
            return false;
        }
        if (*this
            .add(PLACEHOLDER_OBJECT_CONNECT_TO_TYPE_FILTER_FLAGS)
            .cast::<u64>()
            == 1u64.wrapping_shl((ANY_TYPE as i32) as u32))
            || ((*this
                .add(PLACEHOLDER_OBJECT_CONNECT_TO_TYPE_FILTER_FLAGS)
                .cast::<u64>()
                != 1u64.wrapping_shl((NO_TYPE as i32) as u32))
                && ((1u64.wrapping_shl((ffi::object_get_type(other) as i32) as u32)
                    & *this
                        .add(PLACEHOLDER_OBJECT_CONNECT_TO_TYPE_FILTER_FLAGS)
                        .cast::<u64>())
                    != (0i32 as u64)))
        {
            // If the target object is part of a prefab, we want to connect the placeholder to the prefab, to maintain the connection.
            let parent: Ptr = ffi::object_get_prefab_parent(other);
            if !parent.is_null() {
                *this.add(PLACEHOLDER_OBJECT_CONNECT_ID).cast::<i32>() = ffi::object_get_id(parent);
            } else {
                *this.add(PLACEHOLDER_OBJECT_CONNECT_ID).cast::<i32>() = ffi::object_get_id(other);
            }
            true
        } else {
            false
        }
    }
}

// PlaceholderObject::AcceptConnectionsFrom
pub(crate) unsafe extern "C" fn placeholder_object_accept_connections_from(
    this: Ptr,
    type_value: u32,
    _object: Ptr,
) -> bool {
    unsafe {
        ffi::placeholder_object_connectable(this)
            && ((type_value as i32) == (K_CT_MOVEMENT_OBJECTS as i32))
    }
}

// PlaceholderObject::Disconnect
pub(crate) unsafe extern "C" fn placeholder_object_disconnect(
    this: Ptr,
    other: Ptr,
    from_socket: bool,
    checking_other: bool,
) -> bool {
    unsafe {
        if (ffi::object_get_type(other) as i32) == (HOTSPOT_OBJECT as i32) {
            return ffi::object_disconnect(this, other, from_socket, checking_other);
        }
        if !ffi::placeholder_object_connectable(this) {
            return false;
        }
        if *this.add(PLACEHOLDER_OBJECT_CONNECT_ID).cast::<i32>() == ffi::object_get_id(other) {
            *this.add(PLACEHOLDER_OBJECT_CONNECT_ID).cast::<i32>() = 1i32.wrapping_neg();
            true
        } else {
            false
        }
    }
}

// PlaceholderObject::GetConnectionIDs
pub(crate) unsafe extern "C" fn placeholder_object_get_connection_i_ds(this: Ptr, cons: Ptr) {
    unsafe {
        if *this.add(PLACEHOLDER_OBJECT_CONNECT_ID).cast::<i32>() != 1i32.wrapping_neg() {
            ffi::vector_push_back_2(cons, this.add(PLACEHOLDER_OBJECT_CONNECT_ID));
        }
    }
}

// PlaceholderObject::connectable
pub(crate) unsafe extern "C" fn placeholder_object_connectable(this: Ptr) -> bool {
    unsafe {
        (*this.add(PLACEHOLDER_OBJECT_SPECIAL_TYPE).cast::<u32>() as i32)
            == (K_PLAYER_CONNECT as i32)
    }
}

// PlaceholderObject::GetConnectID
pub(crate) unsafe extern "C" fn placeholder_object_get_connect_id(this: Ptr) -> i32 {
    unsafe { *this.add(PLACEHOLDER_OBJECT_CONNECT_ID).cast::<i32>() }
}

// PlaceholderObject::NotifyDeleted
pub(crate) unsafe extern "C" fn placeholder_object_notify_deleted(this: Ptr, o: Ptr) {
    unsafe {
        ffi::object_notify_deleted(this, o);
        if *this.add(PLACEHOLDER_OBJECT_CONNECT_ID).cast::<i32>() == ffi::object_get_id(o) {
            *this.add(PLACEHOLDER_OBJECT_CONNECT_ID).cast::<i32>() = 1i32.wrapping_neg();
        }
    }
}

// PlaceholderObject::Moved
pub(crate) unsafe extern "C" fn placeholder_object_moved(this: Ptr, type_value: u32) {
    unsafe {
        ffi::object_moved(this, type_value);
        *this
            .add(PLACEHOLDER_OBJECT_LABEL_POSITION_UPDATE)
            .cast::<bool>() = true;
    }
}

// PlaceholderObject::GetDisplayName
pub(crate) unsafe extern "C" fn placeholder_object_get_display_name(
    this: Ptr,
    buf: Ptr,
    buf_size: i32,
) {
    unsafe {
        if view::characters(this.add(PLACEHOLDER_OBJECT_EDITOR_DISPLAY_NAME)).len() > (0i32 as u64)
        {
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
                    c_text(c"%d, %s"),
                    ffi::object_get_id(this),
                    view::characters(this.add(PLACEHOLDER_OBJECT_EDITOR_DISPLAY_NAME)).first,
                );
            } else {
                {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::format_string_2(
                        buf,
                        buf_size,
                        c_text(c"%s, %s"),
                        view::characters(tmp_2.create(|dst| {
                            ffi::object_get_name(dst, this);
                        }))
                        .first,
                        view::characters(this.add(PLACEHOLDER_OBJECT_EDITOR_DISPLAY_NAME)).first,
                    );
                }
            }
        } else {
            if {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                view::characters(tmp_3.create(|dst| {
                    ffi::object_get_name(dst, this);
                }))
                .is_empty()
            } {
                ffi::format_string_3(
                    buf,
                    buf_size,
                    c_text(c"%d: Empty Object"),
                    ffi::object_get_id(this),
                );
            } else {
                {
                    let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::format_string_4(
                        buf,
                        buf_size,
                        c_text(c"%s: Empty Object"),
                        view::characters(tmp_4.create(|dst| {
                            ffi::object_get_name(dst, this);
                        }))
                        .first,
                    );
                }
            }
        }
    }
}

// PlaceholderObject::GetSanity
pub(crate) unsafe extern "C" fn placeholder_object_get_sanity(
    this: Ptr,
) -> crate::dispatch::values::Sanity {
    unsafe {
        let disconnected = this
            .add(PLACEHOLDER_OBJECT_SPECIAL_TYPE)
            .cast::<u32>()
            .read()
            == K_PLAYER_CONNECT
            && this.add(PLACEHOLDER_OBJECT_CONNECT_ID).cast::<i32>().read() == -1;
        crate::dispatch::values::Sanity {
            entity_type: ffi::placeholder_object_get_type(this),
            id: ffi::object_get_id(this),
            flags: u32::from(disconnected),
        }
    }
}

// PlaceholderObject::DrawEditorLabel
pub(crate) unsafe extern "C" fn placeholder_object_draw_editor_label(this: Ptr) {
    unsafe {
        let _p340 = crate::graphics::frame_timers::zone(c"DrawEditorLabel");
        if ffi::std_different(
            this.add(PLACEHOLDER_OBJECT_PREV_EDITOR_LABEL),
            this.add(OBJECT_EDITOR_LABEL),
        ) || (*this.add(OBJECT_EDITOR_LABEL_SCALE).cast::<f32>()
            != *this
                .add(PLACEHOLDER_OBJECT_EDITOR_LABEL_SCALE_PREV)
                .cast::<f32>())
        {
            ffi::placeholder_object_clear_editor_label(this);
        }
        if (*this
            .add(PLACEHOLDER_OBJECT_TITLE_DEBUG_STRING_ID)
            .cast::<i32>()
            == 1i32.wrapping_neg())
            && ((view::characters(this.add(OBJECT_EDITOR_LABEL)).is_empty() as i32)
                == (false as i32))
        {
            {
                let tmp = std::pin::pin!(Storage::<12>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                *this
                    .add(PLACEHOLDER_OBJECT_TITLE_DEBUG_STRING_ID)
                    .cast::<i32>() = ffi::debug_draw_add_text(
                    ffi::debug_draw_instance(),
                    tmp.create(|dst| {
                        (view::Components::<3>::splat(0.0f32)).store(dst);
                    }),
                    this.add(OBJECT_EDITOR_LABEL),
                    this.add(OBJECT_EDITOR_LABEL_SCALE),
                    PERSISTENT,
                    tmp_2.put(DD_NO_FLAG),
                );
            }
            ffi::basic_string_assign(
                this.add(PLACEHOLDER_OBJECT_PREV_EDITOR_LABEL),
                this.add(OBJECT_EDITOR_LABEL),
            );
            *this
                .add(PLACEHOLDER_OBJECT_EDITOR_LABEL_SCALE_PREV)
                .cast::<f32>() = *this.add(OBJECT_EDITOR_LABEL_SCALE).cast::<f32>();
            *this
                .add(PLACEHOLDER_OBJECT_LABEL_POSITION_UPDATE)
                .cast::<bool>() = true;
        }
        if (*this
            .add(PLACEHOLDER_OBJECT_LABEL_POSITION_UPDATE)
            .cast::<bool>()
            || (view::Components::<3>::load(this.add(OBJECT_EDITOR_LABEL_OFFSET)).0
                != view::Components::<3>::load(
                    this.add(PLACEHOLDER_OBJECT_EDITOR_LABEL_OFFSET_PREV),
                )
                .0))
            && (*this
                .add(PLACEHOLDER_OBJECT_TITLE_DEBUG_STRING_ID)
                .cast::<i32>()
                != 1i32.wrapping_neg())
        {
            {
                let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                ffi::debug_draw_set_position(
                    ffi::debug_draw_instance(),
                    *this
                        .add(PLACEHOLDER_OBJECT_TITLE_DEBUG_STRING_ID)
                        .cast::<i32>(),
                    tmp_4.create(|dst| {
                        view::Components::<3>::load(ffi::object_get_translation(this))
                            .add(view::Components::<3>::load(tmp_3.create(|dst| {
                                ffi::star(
                                    dst,
                                    this.add(OBJECT_EDITOR_LABEL_OFFSET),
                                    *(ffi::object_get_scale(this)
                                        .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>(),
                                );
                            })))
                            .store(dst);
                    }),
                );
            }
            view::Components::<3>::load(this.add(OBJECT_EDITOR_LABEL_OFFSET))
                .store(this.add(PLACEHOLDER_OBJECT_EDITOR_LABEL_OFFSET_PREV));
            *this
                .add(PLACEHOLDER_OBJECT_LABEL_POSITION_UPDATE)
                .cast::<bool>() = false;
        }
    }
}

// PlaceholderObject::ClearEditorLabel
pub(crate) unsafe extern "C" fn placeholder_object_clear_editor_label(this: Ptr) {
    unsafe {
        if *this
            .add(PLACEHOLDER_OBJECT_TITLE_DEBUG_STRING_ID)
            .cast::<i32>()
            != 1i32.wrapping_neg()
        {
            ffi::debug_draw_remove(
                ffi::debug_draw_instance(),
                *this
                    .add(PLACEHOLDER_OBJECT_TITLE_DEBUG_STRING_ID)
                    .cast::<i32>(),
            );
            *this
                .add(PLACEHOLDER_OBJECT_TITLE_DEBUG_STRING_ID)
                .cast::<i32>() = 1i32.wrapping_neg();
        }
    }
}

// PlaceholderObject::RemapReferences
pub(crate) unsafe extern "C" fn placeholder_object_remap_references(this: Ptr, id_map: Ptr) {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different_2(
                tmp.create(|dst| {
                    ffi::map_find(dst, id_map, this.add(PLACEHOLDER_OBJECT_CONNECT_ID));
                }),
                tmp_2.create(|dst| {
                    ffi::map_end(dst, id_map);
                }),
            )
        } {
            *this.add(PLACEHOLDER_OBJECT_CONNECT_ID).cast::<i32>() =
                *(ffi::map_at(id_map, this.add(PLACEHOLDER_OBJECT_CONNECT_ID))).cast::<i32>();
        } else {
            *this.add(PLACEHOLDER_OBJECT_CONNECT_ID).cast::<i32>() = 1i32.wrapping_neg();
        }
    }
}

pub(in crate::objects) mod lifetime;
