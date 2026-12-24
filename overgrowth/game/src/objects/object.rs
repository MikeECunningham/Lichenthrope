//! Objects/object from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: object.cpp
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
#[path = "bindings/object.rs"]
mod ffi;
use crate::{NULL, OnceValue, Ptr, Storage, c_text, copy_bytes, view, zero_bytes};

const SAVED_CHUNK_OBJ_ID: usize = 12;
const SAVED_CHUNK_TYPE: usize = 8;
const SAVED_CHUNK_DESC: usize = 16;
const OBJECT_BOX: usize = 64;
const OBJECT_TRANSFORM: usize = 416;
const OBJECT_ROTATION: usize = 620;
const OBJECT_TRANSLATION: usize = 556;
const OBJECT_SCALE: usize = 544;
const OBJECT_PARENT: usize = 240;
const OBJECT_SELECTABLE: usize = 44;
const OBJECT_SELECTED: usize = 352;
const OBJECT_SP: usize = 360;
const OBJECT_CONNECTED_TO: usize = 320;
const OBJECT_CONNECTED_FROM: usize = 296;
const PAIR_SECOND: usize = 32;
const ENTITY_DESCRIPTION_FIELDS: usize = 24;
const ENTITY_DESCRIPTION_FIELD_TYPE: usize = 0;
const VEC3_ENTRIES: usize = 0;
const ENTITY_DESCRIPTION_FIELD_DATA: usize = 8;
const OBJECT_LOADED_TRANSLATION: usize = 584;
const OBJECT_LOADED_SCALE: usize = 596;
const VEC4_ENTRIES: usize = 0;
const OBJECT_LOADED_ROTATION: usize = 568;
const OBJECT_ROTATION_EULER: usize = 636;
const OBJECT_UNFINALIZED_CONNECTED_TO: usize = 272;
const OBJECT_UNFINALIZED_CONNECTED_FROM: usize = 248;
const OBJECT_NAME: usize = 8;
const OBJECT_ROTATION_UPDATED: usize = 616;
const OBJECT_WALLTIME_LAST_UPDATE: usize = 140;
const OBJECT_RECEIVE_DEPTH: usize = 608;
pub(crate) const OBJECT_ONLINE_TRANSFORM_DIRTY: usize = 132;
const OBJECT_SCENEGRAPH: usize = 344;
const OBJECT_UPDATE_LIST_ENTRY: usize = 232;
const SDL_ASSERT_DATA_ALWAYS_IGNORE: usize = 0;
const SDL_ASSERT_DATA_TRIGGER_COUNT: usize = 4;
const SDL_ASSERT_DATA_CONDITION: usize = 8;
const SDL_ASSERT_DATA_FILENAME: usize = 16;
const SDL_ASSERT_DATA_LINENUM: usize = 24;
const SDL_ASSERT_DATA_FUNCTION: usize = 32;
const SDL_ASSERT_DATA_NEXT: usize = 40;
const OBJECT_ROTATION_MAT: usize = 480;
const OBJECT_ID: usize = 612;
const GROUP: u32 = 29u32;
const PREFAB: u32 = 43u32;
const OBJECT: u32 = 2u32;
const GROUP_2: u32 = 3u32;
const HOTSPOT_OBJECT: u32 = 26u32;
const EDF_ID: u32 = 8u32;
const EDF_NAME: u32 = 1u32;
const EDF_TRANSLATION: u32 = 2u32;
const EDF_SCALE: u32 = 3u32;
const EDF_ROTATION: u32 = 4u32;
const EDF_ROTATION_EULER: u32 = 35u32;
const EDF_SCRIPT_PARAMS: u32 = 21u32;
const EDF_HOTSPOT_CONNECTED_TO: u32 = 36u32;
const EDF_HOTSPOT_CONNECTED_FROM: u32 = 37u32;
const EDF_ENTITY_TYPE: u32 = 0u32;
const TOGGLE_IMPOSTER: u32 = 1u32;
const RESET: u32 = 2u32;
const RELOAD: u32 = 3u32;
const FINALIZE_LOADED_CONNECTIONS: u32 = 6u32;
const DRAW: u32 = 7u32;
const UPDATE: u32 = 11u32;
const INFREQUENT_UPDATE: u32 = 12u32;
const WARNING: u32 = 8u32;
const ERROR: u32 = 16u32;
const QUEUE_SCRIPT: u32 = 9u32;
const SCRIPT: u32 = 8u32;
const SDL_ASSERTION_RETRY: u32 = 0u32;
const SDL_ASSERTION_BREAK: u32 = 1u32;
const FATAL: u32 = 32u32;
const K_TRANSLATE: u32 = 1u32;
const K_SCALE: u32 = 4u32;
const K_ROTATE: u32 = 2u32;
const K_ALL: u32 = 7u32;

// Object::SaveHistoryState
pub(crate) unsafe extern "C" fn object_save_history_state(
    this: Ptr,
    chunk_list: Ptr,
    state_id: i32,
) {
    unsafe {
        let saved_chunk_storage = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_saved_chunk)));
        let saved_chunk = saved_chunk_storage.create(|dst| {
            ffi::init_saved_chunk(dst);
        });
        *saved_chunk.add(SAVED_CHUNK_OBJ_ID).cast::<i32>() = ffi::object_get_id(this);
        if ((ffi::object_get_type(this) as i32) != (GROUP as i32))
            && ((ffi::object_get_type(this) as i32) != (PREFAB as i32))
        {
            *saved_chunk.add(SAVED_CHUNK_TYPE).cast::<u32>() = OBJECT;
        } else {
            *saved_chunk.add(SAVED_CHUNK_TYPE).cast::<u32>() = GROUP_2;
        }
        ffi::object_get_desc(this, saved_chunk.add(SAVED_CHUNK_DESC));
        ffi::add_chunk_to_history(chunk_list, state_id, saved_chunk);
    }
}

// Object::lineCheck
pub(crate) unsafe extern "C" fn object_line_check(
    this: Ptr,
    start: Ptr,
    end: Ptr,
    point: Ptr,
    normal: Ptr,
) -> i32 {
    unsafe { ffi::object_line_check_editor_cube(this, start, end, point, normal) }
}

// Object::LineCheckEditorCube
pub(crate) unsafe extern "C" fn object_line_check_editor_cube(
    this: Ptr,
    start: Ptr,
    end: Ptr,
    point: Ptr,
    normal: Ptr,
) -> i32 {
    unsafe {
        let intersecting: i32 = {
            let tmp = std::pin::pin!(Storage::<64>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            ffi::box_line_check(
                this.add(OBJECT_BOX),
                tmp_2.create(|dst| {
                    ffi::mat4_star(
                        tmp.create(|dst| {
                            ffi::invert(dst, this.add(OBJECT_TRANSFORM));
                        }),
                        start,
                    )
                    .store(dst);
                }),
                tmp_4.create(|dst| {
                    ffi::mat4_star(
                        tmp_3.create(|dst| {
                            ffi::invert(dst, this.add(OBJECT_TRANSFORM));
                        }),
                        end,
                    )
                    .store(dst);
                }),
                point,
                normal,
            )
        };
        if intersecting != 1i32.wrapping_neg() {
            if !point.is_null() {
                {
                    let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                    view::Components::<3>::load(tmp_5.create(|dst| {
                        ffi::mat4_star(this.add(OBJECT_TRANSFORM), point).store(dst);
                    }))
                    .store(point);
                }
            }
            if !normal.is_null() {
                {
                    let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                    view::Components::<3>::load(tmp_6.create(|dst| {
                        ffi::star(dst, this.add(OBJECT_ROTATION), normal);
                    }))
                    .store(normal);
                }
            }
        }
        intersecting
    }
}

// Object::HandleTransformationOccurred
pub(crate) unsafe extern "C" fn object_handle_transformation_occurred(this: Ptr) {
    unsafe {
        let online: Ptr = ffi::online_instance();
        if ffi::online_is_active(online) {
            // watch it move, and the edit sync sends where it ends)
            static ONCE_LAST_SENT: OnceValue<8> = OnceValue::new(None);
            let last_sent = ONCE_LAST_SENT.get(|dst| {
                *dst.cast::<Ptr>() = ffi::new_unordered_map();
            });
            let last_sent = *last_sent.cast::<Ptr>();
            let now = crate::wall::now().seconds();
            let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
            let last: Ptr = ffi::unordered_map_at(last_sent, tmp_4.put(ffi::object_get_id(this)));
            if (now - *last.cast::<f64>()) < 0.05_f64 {
                return;
            }
            *last.cast::<f64>() = now;
            {
                let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                let tmp_7 = std::pin::pin!(Storage::<16>::new(None));
                ffi::online_send(
                    online,
                    ffi::object_get_id(this),
                    tmp_5.create(|dst| {
                        copy_bytes(this.add(OBJECT_TRANSLATION), dst, 12);
                    }),
                    tmp_6.create(|dst| {
                        copy_bytes(this.add(OBJECT_SCALE), dst, 12);
                    }),
                    tmp_7.create(|dst| {
                        ffi::init_quaternion(dst, this.add(OBJECT_ROTATION));
                    }),
                );
            }
        }
    }
}

// Object::GetMaterialEvent
pub(crate) unsafe extern "C" fn object_get_material_event(
    _this: Ptr,
    the_event: Ptr,
    _event_pos: Ptr,
    _tri: Ptr,
) -> Ptr {
    unsafe {
        let ref_value_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let ref_value = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ref_value_storage.create(|dst| {
                ffi::asset_manager_load_sync(
                    dst,
                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Data/Materials/default.xml"));
                    }),
                );
            })
        };
        ffi::material_get_event(ffi::asset_ref_get(ref_value), the_event)
    }
}

// Object::GetMaterialEvent
pub(crate) unsafe extern "C" fn object_get_material_event_2(
    _this: Ptr,
    the_event: Ptr,
    _event_pos: Ptr,
    mod_value: Ptr,
    _tri: Ptr,
) -> Ptr {
    unsafe {
        let ref_value_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let ref_value = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ref_value_storage.create(|dst| {
                ffi::asset_manager_load_sync(
                    dst,
                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Data/Materials/default.xml"));
                    }),
                );
            })
        };
        ffi::material_get_event_2(ffi::asset_ref_get(ref_value), the_event, mod_value)
    }
}

// Object::GetMaterialDecal
pub(crate) unsafe extern "C" fn object_get_material_decal(
    _this: Ptr,
    type_value: Ptr,
    _pos: Ptr,
    _tri: Ptr,
) -> Ptr {
    unsafe {
        let ref_value_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let ref_value = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ref_value_storage.create(|dst| {
                ffi::asset_manager_load_sync(
                    dst,
                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Data/Materials/default.xml"));
                    }),
                );
            })
        };
        ffi::material_get_decal(ffi::asset_ref_get(ref_value), type_value)
    }
}

// Object::GetMaterialParticle
pub(crate) unsafe extern "C" fn object_get_material_particle(
    _this: Ptr,
    type_value: Ptr,
    _pos: Ptr,
    _tri: Ptr,
) -> Ptr {
    unsafe {
        let ref_value_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let ref_value = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ref_value_storage.create(|dst| {
                ffi::asset_manager_load_sync(
                    dst,
                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"Data/Materials/default.xml"));
                    }),
                );
            })
        };
        ffi::material_get_particle(ffi::asset_ref_get(ref_value), type_value)
    }
}

// Object::GetColorAtPoint
pub(crate) unsafe extern "C" fn object_get_color_at_point(
    _this: Ptr,
    _pos: Ptr,
    _tri: Ptr,
) -> crate::view::Components<3> {
    view::Components::splat(1.0)
}

// Object::InfrequentUpdate
pub(crate) unsafe extern "C" fn object_infrequent_update(this: Ptr) {
    unsafe {
        if !(*this.add(OBJECT_PARENT).cast::<Ptr>()).is_null() {
            *this.add(OBJECT_SELECTABLE).cast::<bool>() =
                !(ffi::object_locked_children(*this.add(OBJECT_PARENT).cast::<Ptr>()));
        } else {
            *this.add(OBJECT_SELECTABLE).cast::<bool>() = true;
        }
        if (*this.add(OBJECT_SELECTABLE).cast::<bool>() as i32) == (false as i32) {
            *this.add(OBJECT_SELECTED).cast::<u32>() = false as u32;
        }
    }
}

// Object::GetMaterial
pub(crate) unsafe extern "C" fn object_get_material(
    output: Ptr,
    _this: Ptr,
    _pos: Ptr,
    _tri: Ptr,
) -> Ptr {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::asset_manager_load_sync(
                output,
                ffi::engine_get_asset_manager(ffi::engine_instance()),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Data/Materials/default.xml"));
                }),
            );
            output
        }
    }
}

// Object::GetScriptParamMap
pub(crate) unsafe extern "C" fn object_get_script_param_map(this: Ptr) -> Ptr {
    unsafe { ffi::script_params_get_parameter_map(this.add(OBJECT_SP)) }
}

// Object::SetScriptParams
pub(crate) unsafe extern "C" fn object_set_script_params(this: Ptr, spm: Ptr) {
    unsafe {
        ffi::script_params_set_parameter_map(this.add(OBJECT_SP), spm);
        ffi::object_update_script_params(this);
    }
}

// Object::GetPalette
pub(crate) unsafe extern "C" fn object_get_palette(_this: Ptr) -> Ptr {
    unsafe {
        ffi::display_error(
            c_text(c"Error"),
            c_text(c"Getting palette of Object that doesn't have one."),
        );
        NULL
    }
}

// Object::ConnectTo
pub(crate) unsafe extern "C" fn object_connect_to(
    this: Ptr,
    other: Ptr,
    _checking_other: bool,
) -> bool {
    unsafe {
        if (ffi::object_get_type(other) as i32) == (HOTSPOT_OBJECT as i32) {
            {
                let tmp = std::pin::pin!(Storage::<4>::new(None));
                ffi::vector_push_back(
                    this.add(OBJECT_CONNECTED_TO),
                    tmp.put(ffi::object_get_id(other)),
                );
            }
            ffi::object_connected_from(other, this);
            true
        } else {
            false
        }
    }
}

// Object::Disconnect
pub(crate) unsafe extern "C" fn object_disconnect(
    this: Ptr,
    other: Ptr,
    _from_socket: bool,
    _checking_other: bool,
) -> bool {
    unsafe {
        if (ffi::object_get_type(other) as i32) == (HOTSPOT_OBJECT as i32) {
            let iter_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter = {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
                iter_storage.create(|dst| {
                    ffi::std_remove(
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
                })
            };
            if {
                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                view::cursor(iter)
                    == view::cursor(tmp_4.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<4>(this.add(OBJECT_CONNECTED_TO)).last,
                        );
                    }))
            } {
                return false;
            }
            ffi::object_disconnected_from(other, this);
            {
                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                tmp_8.create(|dst| {
                    ffi::vector_erase(
                        dst,
                        this.add(OBJECT_CONNECTED_TO),
                        tmp_5.create(|dst| {
                            ffi::init_normal_iterator(dst, iter);
                        }),
                        tmp_7.create(|dst| {
                            ffi::init_normal_iterator(
                                dst,
                                tmp_6.create(|dst| {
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
            return true;
        }
        false
    }
}

// Object::ConnectedFrom
pub(crate) unsafe extern "C" fn object_connected_from(this: Ptr, object: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::vector_push_back(
                this.add(OBJECT_CONNECTED_FROM),
                tmp.put(ffi::object_get_id(object)),
            );
        }
    }
}

// Object::DisconnectedFrom
pub(crate) unsafe extern "C" fn object_disconnected_from(this: Ptr, object: Ptr) {
    unsafe {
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
                                    tmp_3.put(ffi::object_get_id(object)),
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

// Object::SaveToXML
pub(crate) unsafe extern "C" fn object_save_to_xml(this: Ptr, parent: Ptr) {
    unsafe {
        // Don't save if object has "No Save" parameter with value 1
        let mut no_save: bool = false;
        let script_param_map: Ptr = ffi::script_params_get_parameter_map(this.add(OBJECT_SP));
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            it_storage.create(|dst| {
                ffi::map_find(
                    dst,
                    script_param_map,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, c_text(c"No Save"));
                    }),
                );
            })
        };
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                it,
                tmp_2.create(|dst| {
                    ffi::map_end(dst, script_param_map);
                }),
            )
        } {
            let param: Ptr = ffi::rb_tree_const_iterator_get(it).add(PAIR_SECOND);
            if ffi::script_param_get_int(param) == 1i32 {
                no_save = true;
            }
        }
        if !no_save {
            let desc_storage =
                std::pin::pin!(Storage::<48>::new(Some(ffi::drop_entity_description)));
            let desc = desc_storage.create(|dst| {
                ffi::init_entity_description(dst);
            });
            ffi::object_get_desc(this, desc);
            ffi::entity_description_save_to_xml(desc, parent);
        }
    }
}

// Object::SetFromDesc
pub(crate) unsafe extern "C" fn object_set_from_desc(this: Ptr, desc: Ptr) -> bool {
    unsafe {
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
                                key if key == (EDF_ID as i32) => {
                                    {
                                        let mut id: i32 = 0i32;
                                        ffi::entity_description_field_read_int(
                                            field,
                                            (&raw mut id).cast::<u8>(),
                                        );
                                        ffi::object_set_id(this, id);
                                        break 'choice_2;
                                    }
                                    {
                                        let ename_storage = std::pin::pin!(Storage::<32>::new(
                                            Some(ffi::drop_basic_string)
                                        ));
                                        let ename = ename_storage.create(|dst| {
                                            ffi::init_basic_string_2(dst);
                                        });
                                        ffi::entity_description_field_read_string(field, ename);
                                        ffi::object_set_name(this, ename);
                                        break 'choice_2;
                                    }
                                    {
                                        let translation_storage =
                                            std::pin::pin!(Storage::<12>::new(None));
                                        let translation = translation_storage.create(|dst| {
                                            (view::Components::<3>::splat(0.0)).store(dst);
                                        });
                                        ffi::memread(
                                            translation.add(VEC3_ENTRIES),
                                            4u64,
                                            3i32 as u64,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                        view::Components::<3>::load(translation)
                                            .store(this.add(OBJECT_LOADED_TRANSLATION));
                                        ffi::object_set_translation(this, translation);
                                        break 'choice_2;
                                    }
                                    {
                                        let scale_storage =
                                            std::pin::pin!(Storage::<12>::new(None));
                                        let scale = scale_storage.create(|dst| {
                                            (view::Components::<3>::splat(0.0)).store(dst);
                                        });
                                        ffi::memread(
                                            scale.add(VEC3_ENTRIES),
                                            4u64,
                                            3i32 as u64,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                        view::Components::<3>::load(scale)
                                            .store(this.add(OBJECT_LOADED_SCALE));
                                        ffi::object_set_scale(this, scale);
                                        break 'choice_2;
                                    }
                                    {
                                        let rotation_storage =
                                            std::pin::pin!(Storage::<16>::new(None));
                                        let rotation = rotation_storage.create(|dst| {
                                            (view::Components::<4>([0.0, 0.0, 0.0, 1.0]))
                                                .store(dst);
                                        });
                                        ffi::memread(
                                            rotation.add(VEC4_ENTRIES),
                                            4u64,
                                            4i32 as u64,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                        {
                                            let tmp = std::pin::pin!(Storage::<16>::new(None));
                                            ffi::quaternion_assign(
                                                this.add(OBJECT_LOADED_ROTATION),
                                                tmp.create(|dst| {
                                                    ffi::init_quaternion_2(
                                                        dst,
                                                        *rotation.add(VEC4_ENTRIES).cast::<f32>(),
                                                        *rotation
                                                            .add(VEC4_ENTRIES)
                                                            .wrapping_add(4)
                                                            .cast::<f32>(),
                                                        *rotation
                                                            .add(VEC4_ENTRIES)
                                                            .wrapping_add(8)
                                                            .cast::<f32>(),
                                                        *rotation
                                                            .add(VEC4_ENTRIES)
                                                            .wrapping_add(12)
                                                            .cast::<f32>(),
                                                    );
                                                }),
                                            );
                                        }
                                        ffi::object_set_rotation(
                                            this,
                                            this.add(OBJECT_LOADED_ROTATION),
                                        );
                                        break 'choice_2;
                                    }
                                    {
                                        let rotation_2_storage =
                                            std::pin::pin!(Storage::<12>::new(None));
                                        let rotation_2 = rotation_2_storage.create(|dst| {
                                            (view::Components::<3>::splat(0.0)).store(dst);
                                        });
                                        ffi::memread(
                                            rotation_2.add(VEC3_ENTRIES),
                                            4u64,
                                            3i32 as u64,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                        view::Components::<3>::load(rotation_2)
                                            .store(this.add(OBJECT_ROTATION_EULER));
                                        break 'choice_2;
                                    }
                                    {
                                        let spm_storage =
                                            std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
                                        let spm = spm_storage.create(|dst| {
                                            ffi::init_map(dst);
                                        });
                                        ffi::read_script_parameters_from_ram(
                                            spm,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                        ffi::object_set_script_params(this, spm);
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
                                key if key == (EDF_NAME as i32) => {
                                    {
                                        let ename_storage_2 = std::pin::pin!(Storage::<32>::new(
                                            Some(ffi::drop_basic_string)
                                        ));
                                        let ename = ename_storage_2.create(|dst| {
                                            ffi::init_basic_string_2(dst);
                                        });
                                        ffi::entity_description_field_read_string(field, ename);
                                        ffi::object_set_name(this, ename);
                                        break 'choice_2;
                                    }
                                    {
                                        let translation_storage_2 =
                                            std::pin::pin!(Storage::<12>::new(None));
                                        let translation = translation_storage_2.create(|dst| {
                                            (view::Components::<3>::splat(0.0)).store(dst);
                                        });
                                        ffi::memread(
                                            translation.add(VEC3_ENTRIES),
                                            4u64,
                                            3i32 as u64,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                        view::Components::<3>::load(translation)
                                            .store(this.add(OBJECT_LOADED_TRANSLATION));
                                        ffi::object_set_translation(this, translation);
                                        break 'choice_2;
                                    }
                                    {
                                        let scale_storage_2 =
                                            std::pin::pin!(Storage::<12>::new(None));
                                        let scale = scale_storage_2.create(|dst| {
                                            (view::Components::<3>::splat(0.0)).store(dst);
                                        });
                                        ffi::memread(
                                            scale.add(VEC3_ENTRIES),
                                            4u64,
                                            3i32 as u64,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                        view::Components::<3>::load(scale)
                                            .store(this.add(OBJECT_LOADED_SCALE));
                                        ffi::object_set_scale(this, scale);
                                        break 'choice_2;
                                    }
                                    {
                                        let rotation_storage_2 =
                                            std::pin::pin!(Storage::<16>::new(None));
                                        let rotation = rotation_storage_2.create(|dst| {
                                            (view::Components::<4>([0.0, 0.0, 0.0, 1.0]))
                                                .store(dst);
                                        });
                                        ffi::memread(
                                            rotation.add(VEC4_ENTRIES),
                                            4u64,
                                            4i32 as u64,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                        {
                                            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                                            ffi::quaternion_assign(
                                                this.add(OBJECT_LOADED_ROTATION),
                                                tmp_2.create(|dst| {
                                                    ffi::init_quaternion_2(
                                                        dst,
                                                        *rotation.add(VEC4_ENTRIES).cast::<f32>(),
                                                        *rotation
                                                            .add(VEC4_ENTRIES)
                                                            .wrapping_add(4)
                                                            .cast::<f32>(),
                                                        *rotation
                                                            .add(VEC4_ENTRIES)
                                                            .wrapping_add(8)
                                                            .cast::<f32>(),
                                                        *rotation
                                                            .add(VEC4_ENTRIES)
                                                            .wrapping_add(12)
                                                            .cast::<f32>(),
                                                    );
                                                }),
                                            );
                                        }
                                        ffi::object_set_rotation(
                                            this,
                                            this.add(OBJECT_LOADED_ROTATION),
                                        );
                                        break 'choice_2;
                                    }
                                    {
                                        let rotation_2_storage_2 =
                                            std::pin::pin!(Storage::<12>::new(None));
                                        let rotation_2 = rotation_2_storage_2.create(|dst| {
                                            (view::Components::<3>::splat(0.0)).store(dst);
                                        });
                                        ffi::memread(
                                            rotation_2.add(VEC3_ENTRIES),
                                            4u64,
                                            3i32 as u64,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                        view::Components::<3>::load(rotation_2)
                                            .store(this.add(OBJECT_ROTATION_EULER));
                                        break 'choice_2;
                                    }
                                    {
                                        let spm_storage_2 =
                                            std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
                                        let spm = spm_storage_2.create(|dst| {
                                            ffi::init_map(dst);
                                        });
                                        ffi::read_script_parameters_from_ram(
                                            spm,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                        ffi::object_set_script_params(this, spm);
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
                                key if key == (EDF_TRANSLATION as i32) => {
                                    {
                                        let translation_storage_3 =
                                            std::pin::pin!(Storage::<12>::new(None));
                                        let translation = translation_storage_3.create(|dst| {
                                            (view::Components::<3>::splat(0.0)).store(dst);
                                        });
                                        ffi::memread(
                                            translation.add(VEC3_ENTRIES),
                                            4u64,
                                            3i32 as u64,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                        view::Components::<3>::load(translation)
                                            .store(this.add(OBJECT_LOADED_TRANSLATION));
                                        ffi::object_set_translation(this, translation);
                                        break 'choice_2;
                                    }
                                    {
                                        let scale_storage_3 =
                                            std::pin::pin!(Storage::<12>::new(None));
                                        let scale = scale_storage_3.create(|dst| {
                                            (view::Components::<3>::splat(0.0)).store(dst);
                                        });
                                        ffi::memread(
                                            scale.add(VEC3_ENTRIES),
                                            4u64,
                                            3i32 as u64,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                        view::Components::<3>::load(scale)
                                            .store(this.add(OBJECT_LOADED_SCALE));
                                        ffi::object_set_scale(this, scale);
                                        break 'choice_2;
                                    }
                                    {
                                        let rotation_storage_3 =
                                            std::pin::pin!(Storage::<16>::new(None));
                                        let rotation = rotation_storage_3.create(|dst| {
                                            (view::Components::<4>([0.0, 0.0, 0.0, 1.0]))
                                                .store(dst);
                                        });
                                        ffi::memread(
                                            rotation.add(VEC4_ENTRIES),
                                            4u64,
                                            4i32 as u64,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                        {
                                            let tmp_3 = std::pin::pin!(Storage::<16>::new(None));
                                            ffi::quaternion_assign(
                                                this.add(OBJECT_LOADED_ROTATION),
                                                tmp_3.create(|dst| {
                                                    ffi::init_quaternion_2(
                                                        dst,
                                                        *rotation.add(VEC4_ENTRIES).cast::<f32>(),
                                                        *rotation
                                                            .add(VEC4_ENTRIES)
                                                            .wrapping_add(4)
                                                            .cast::<f32>(),
                                                        *rotation
                                                            .add(VEC4_ENTRIES)
                                                            .wrapping_add(8)
                                                            .cast::<f32>(),
                                                        *rotation
                                                            .add(VEC4_ENTRIES)
                                                            .wrapping_add(12)
                                                            .cast::<f32>(),
                                                    );
                                                }),
                                            );
                                        }
                                        ffi::object_set_rotation(
                                            this,
                                            this.add(OBJECT_LOADED_ROTATION),
                                        );
                                        break 'choice_2;
                                    }
                                    {
                                        let rotation_2_storage_3 =
                                            std::pin::pin!(Storage::<12>::new(None));
                                        let rotation_2 = rotation_2_storage_3.create(|dst| {
                                            (view::Components::<3>::splat(0.0)).store(dst);
                                        });
                                        ffi::memread(
                                            rotation_2.add(VEC3_ENTRIES),
                                            4u64,
                                            3i32 as u64,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                        view::Components::<3>::load(rotation_2)
                                            .store(this.add(OBJECT_ROTATION_EULER));
                                        break 'choice_2;
                                    }
                                    {
                                        let spm_storage_3 =
                                            std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
                                        let spm = spm_storage_3.create(|dst| {
                                            ffi::init_map(dst);
                                        });
                                        ffi::read_script_parameters_from_ram(
                                            spm,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                        ffi::object_set_script_params(this, spm);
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
                                key if key == (EDF_SCALE as i32) => {
                                    {
                                        let scale_storage_4 =
                                            std::pin::pin!(Storage::<12>::new(None));
                                        let scale = scale_storage_4.create(|dst| {
                                            (view::Components::<3>::splat(0.0)).store(dst);
                                        });
                                        ffi::memread(
                                            scale.add(VEC3_ENTRIES),
                                            4u64,
                                            3i32 as u64,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                        view::Components::<3>::load(scale)
                                            .store(this.add(OBJECT_LOADED_SCALE));
                                        ffi::object_set_scale(this, scale);
                                        break 'choice_2;
                                    }
                                    {
                                        let rotation_storage_4 =
                                            std::pin::pin!(Storage::<16>::new(None));
                                        let rotation = rotation_storage_4.create(|dst| {
                                            (view::Components::<4>([0.0, 0.0, 0.0, 1.0]))
                                                .store(dst);
                                        });
                                        ffi::memread(
                                            rotation.add(VEC4_ENTRIES),
                                            4u64,
                                            4i32 as u64,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                        {
                                            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                                            ffi::quaternion_assign(
                                                this.add(OBJECT_LOADED_ROTATION),
                                                tmp_4.create(|dst| {
                                                    ffi::init_quaternion_2(
                                                        dst,
                                                        *rotation.add(VEC4_ENTRIES).cast::<f32>(),
                                                        *rotation
                                                            .add(VEC4_ENTRIES)
                                                            .wrapping_add(4)
                                                            .cast::<f32>(),
                                                        *rotation
                                                            .add(VEC4_ENTRIES)
                                                            .wrapping_add(8)
                                                            .cast::<f32>(),
                                                        *rotation
                                                            .add(VEC4_ENTRIES)
                                                            .wrapping_add(12)
                                                            .cast::<f32>(),
                                                    );
                                                }),
                                            );
                                        }
                                        ffi::object_set_rotation(
                                            this,
                                            this.add(OBJECT_LOADED_ROTATION),
                                        );
                                        break 'choice_2;
                                    }
                                    {
                                        let rotation_2_storage_4 =
                                            std::pin::pin!(Storage::<12>::new(None));
                                        let rotation_2 = rotation_2_storage_4.create(|dst| {
                                            (view::Components::<3>::splat(0.0)).store(dst);
                                        });
                                        ffi::memread(
                                            rotation_2.add(VEC3_ENTRIES),
                                            4u64,
                                            3i32 as u64,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                        view::Components::<3>::load(rotation_2)
                                            .store(this.add(OBJECT_ROTATION_EULER));
                                        break 'choice_2;
                                    }
                                    {
                                        let spm_storage_4 =
                                            std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
                                        let spm = spm_storage_4.create(|dst| {
                                            ffi::init_map(dst);
                                        });
                                        ffi::read_script_parameters_from_ram(
                                            spm,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                        ffi::object_set_script_params(this, spm);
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
                                key if key == (EDF_ROTATION as i32) => {
                                    {
                                        let rotation_storage_5 =
                                            std::pin::pin!(Storage::<16>::new(None));
                                        let rotation = rotation_storage_5.create(|dst| {
                                            (view::Components::<4>([0.0, 0.0, 0.0, 1.0]))
                                                .store(dst);
                                        });
                                        ffi::memread(
                                            rotation.add(VEC4_ENTRIES),
                                            4u64,
                                            4i32 as u64,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                        {
                                            let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                                            ffi::quaternion_assign(
                                                this.add(OBJECT_LOADED_ROTATION),
                                                tmp_5.create(|dst| {
                                                    ffi::init_quaternion_2(
                                                        dst,
                                                        *rotation.add(VEC4_ENTRIES).cast::<f32>(),
                                                        *rotation
                                                            .add(VEC4_ENTRIES)
                                                            .wrapping_add(4)
                                                            .cast::<f32>(),
                                                        *rotation
                                                            .add(VEC4_ENTRIES)
                                                            .wrapping_add(8)
                                                            .cast::<f32>(),
                                                        *rotation
                                                            .add(VEC4_ENTRIES)
                                                            .wrapping_add(12)
                                                            .cast::<f32>(),
                                                    );
                                                }),
                                            );
                                        }
                                        ffi::object_set_rotation(
                                            this,
                                            this.add(OBJECT_LOADED_ROTATION),
                                        );
                                        break 'choice_2;
                                    }
                                    {
                                        let rotation_2_storage_5 =
                                            std::pin::pin!(Storage::<12>::new(None));
                                        let rotation_2 = rotation_2_storage_5.create(|dst| {
                                            (view::Components::<3>::splat(0.0)).store(dst);
                                        });
                                        ffi::memread(
                                            rotation_2.add(VEC3_ENTRIES),
                                            4u64,
                                            3i32 as u64,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                        view::Components::<3>::load(rotation_2)
                                            .store(this.add(OBJECT_ROTATION_EULER));
                                        break 'choice_2;
                                    }
                                    {
                                        let spm_storage_5 =
                                            std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
                                        let spm = spm_storage_5.create(|dst| {
                                            ffi::init_map(dst);
                                        });
                                        ffi::read_script_parameters_from_ram(
                                            spm,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                        ffi::object_set_script_params(this, spm);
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
                                key if key == (EDF_ROTATION_EULER as i32) => {
                                    {
                                        let rotation_2_storage_6 =
                                            std::pin::pin!(Storage::<12>::new(None));
                                        let rotation_2 = rotation_2_storage_6.create(|dst| {
                                            (view::Components::<3>::splat(0.0)).store(dst);
                                        });
                                        ffi::memread(
                                            rotation_2.add(VEC3_ENTRIES),
                                            4u64,
                                            3i32 as u64,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                        view::Components::<3>::load(rotation_2)
                                            .store(this.add(OBJECT_ROTATION_EULER));
                                        break 'choice_2;
                                    }
                                    {
                                        let spm_storage_6 =
                                            std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
                                        let spm = spm_storage_6.create(|dst| {
                                            ffi::init_map(dst);
                                        });
                                        ffi::read_script_parameters_from_ram(
                                            spm,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                        ffi::object_set_script_params(this, spm);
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
                                key if key == (EDF_SCRIPT_PARAMS as i32) => {
                                    {
                                        let spm_storage_7 =
                                            std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
                                        let spm = spm_storage_7.create(|dst| {
                                            ffi::init_map(dst);
                                        });
                                        ffi::read_script_parameters_from_ram(
                                            spm,
                                            field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                        );
                                        ffi::object_set_script_params(this, spm);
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
                                key if key == (EDF_HOTSPOT_CONNECTED_TO as i32) => {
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
                                key if key == (EDF_HOTSPOT_CONNECTED_FROM as i32) => {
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
                view::advance_cursor(begin1, 32);
            }
        }
        true
    }
}

// Object::DrawImGuiEditor
pub(crate) unsafe extern "C" fn object_draw_im_gui_editor(_this: Ptr) {
    {}
}

// IsDifferentEnough
pub(crate) unsafe extern "C" fn is_different_enough(a: Ptr, b: Ptr) -> bool {
    unsafe {
        let mut same: bool = true;
        {
            let mut i: i32 = 0i32;
            while i < 3i32 {
                {
                    if (ffi::std_fabs(
                        *(a.wrapping_offset((i as isize).wrapping_mul(4))).cast::<f32>()
                            - *(b.wrapping_offset((i as isize).wrapping_mul(4))).cast::<f32>(),
                    ) as f64)
                        > 1.0E-4f64
                    {
                        same = false;
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        !same
    }
}

// IsDifferentEnough
pub(crate) unsafe extern "C" fn is_different_enough_2(a: Ptr, b: Ptr) -> bool {
    unsafe {
        let mut same: bool = true;
        {
            let mut i: i32 = 0i32;
            while i < 4i32 {
                {
                    if (ffi::std_fabs(
                        *ffi::quaternion_at(a, i).cast::<f32>()
                            - *ffi::quaternion_at(b, i).cast::<f32>(),
                    ) as f64)
                        > 1.0E-4f64
                    {
                        same = false;
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        !same
    }
}

// Object::GetDesc
pub(crate) unsafe extern "C" fn object_get_desc(this: Ptr, desc: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<4>::new(None));
            ffi::entity_description_add_entity_type(
                desc,
                EDF_ENTITY_TYPE,
                tmp.put(ffi::object_get_type(this)),
            );
        }
        ffi::entity_description_add_string(desc, EDF_NAME, this.add(OBJECT_NAME));
        // Use loaded transforms if they haven't changed much, avoids spamming
        // level xml diffs with changes from slight rounding errors
        if ffi::is_different_enough(
            this.add(OBJECT_LOADED_TRANSLATION),
            ffi::object_get_translation(this),
        ) {
            ffi::entity_description_add_vec3(
                desc,
                EDF_TRANSLATION,
                ffi::object_get_translation(this),
            );
        } else {
            ffi::entity_description_add_vec3(
                desc,
                EDF_TRANSLATION,
                this.add(OBJECT_LOADED_TRANSLATION),
            );
        }
        if ffi::is_different_enough(this.add(OBJECT_LOADED_SCALE), ffi::object_get_scale(this)) {
            ffi::entity_description_add_vec3(desc, EDF_SCALE, ffi::object_get_scale(this));
        } else {
            ffi::entity_description_add_vec3(desc, EDF_SCALE, this.add(OBJECT_LOADED_SCALE));
        }
        if ffi::is_different_enough_2(
            this.add(OBJECT_LOADED_ROTATION),
            ffi::object_get_rotation(this),
        ) {
            ffi::entity_description_add_quaternion(
                desc,
                EDF_ROTATION,
                ffi::object_get_rotation(this),
            );
        } else {
            ffi::entity_description_add_quaternion(
                desc,
                EDF_ROTATION,
                this.add(OBJECT_LOADED_ROTATION),
            );
        }
        if !(*this.add(OBJECT_ROTATION_UPDATED).cast::<bool>()) {
            ffi::entity_description_add_vec3(
                desc,
                EDF_ROTATION_EULER,
                this.add(OBJECT_ROTATION_EULER),
            );
        } else {
            {
                let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                ffi::entity_description_add_vec3(
                    desc,
                    EDF_ROTATION_EULER,
                    tmp_2.create(|dst| {
                        ffi::quaternion_to_euler(dst, ffi::object_get_rotation(this));
                    }),
                );
            }
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
            ffi::entity_description_add_int(desc, EDF_ID, tmp_3.put(ffi::object_get_id(this)));
        }
        ffi::entity_description_add_script_params(
            desc,
            EDF_SCRIPT_PARAMS,
            ffi::script_params_get_parameter_map(this.add(OBJECT_SP)),
        );
        ffi::entity_description_add_int_vec(
            desc,
            EDF_HOTSPOT_CONNECTED_TO,
            this.add(OBJECT_CONNECTED_TO),
        );
        ffi::entity_description_add_int_vec(
            desc,
            EDF_HOTSPOT_CONNECTED_FROM,
            this.add(OBJECT_CONNECTED_FROM),
        );
    }
}

// Object::ReceiveObjectMessage
pub(crate) unsafe extern "C" fn object_receive_object_message(
    this: Ptr,
    type_value: u32,
    variadic_args: Ptr,
) {
    unsafe {
        crate::objects::message::with_cursor(variadic_args, |args| {
            ffi::object_receive_object_message_va_list(this, type_value, args);
        });
    }
}

// Object::ReceiveObjectMessageVAList
pub(crate) unsafe extern "C" fn object_receive_object_message_va_list(
    this: Ptr,
    type_value: u32,
    args: Ptr,
) {
    unsafe {
        {
            match type_value as i32 {
                key if key == (TOGGLE_IMPOSTER as i32) => {
                    ffi::object_toggle_imposter(this);
                }
                key if key == (RESET as i32) => {
                    ffi::object_reset(this);
                }
                key if key == (RELOAD as i32) => {
                    ffi::object_reload(this);
                }
                key if key == (FINALIZE_LOADED_CONNECTIONS as i32) => {
                    ffi::object_finalize_loaded_connections(this);
                }
                key if key == (DRAW as i32) => {
                    ffi::object_draw(this);
                }
                key if key == (UPDATE as i32) => {
                    ffi::object_update(this, ffi::next_double(args) as f32);
                    *this.add(OBJECT_WALLTIME_LAST_UPDATE).cast::<f32>() =
                        crate::internal::timer::GAME.wall_time.get();
                }
                key if key == (INFREQUENT_UPDATE as i32) => {
                    ffi::object_infrequent_update(this);
                }
                _ => {}
            }
        }
    }
}

// Object::ReceiveScriptMessage
pub(crate) unsafe extern "C" fn object_receive_script_message(this: Ptr, msg: Ptr) {
    unsafe {
        {
            let place = this.add(OBJECT_RECEIVE_DEPTH);
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
        };
        if *this.add(OBJECT_RECEIVE_DEPTH).cast::<i32>() > 8i32 {
            {
                crate::logging::Line::new(WARNING, b"__", b"object.cpp", 363)
                    .bytes(b"Deep stack on receive scripts... message: \x22")
                    .text(msg)
                    .bytes(b"\x22 count: ")
                    .number((this.add(OBJECT_RECEIVE_DEPTH)).cast::<i32>().read())
                    .newline();
            }
        }
        if *this.add(OBJECT_RECEIVE_DEPTH).cast::<i32>() > 32i32 {
            {
                crate::logging::Line::new(ERROR, b"__", b"object.cpp", 366)
                    .bytes(b"I've gotten recursed 32 times now, assuming we're in a loop, queueing this message instead \x22")
                    .text(msg)
                    .bytes(b"\x22")
                    .newline();
            }
            ffi::object_receive_object_message(this, QUEUE_SCRIPT, msg);
        } else {
            ffi::object_receive_object_message(this, SCRIPT, msg);
        }
        {
            let place = this.add(OBJECT_RECEIVE_DEPTH);
            *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_sub(1i32);
        };
    }
}

// Object::QueueScriptMessage
pub(crate) unsafe extern "C" fn object_queue_script_message(this: Ptr, msg: Ptr) {
    unsafe {
        ffi::object_receive_object_message(this, QUEUE_SCRIPT, msg);
    }
}

// Object::SetParent
pub(crate) unsafe extern "C" fn object_set_parent(this: Ptr, new_parent: Ptr) {
    unsafe {
        if !(*this.add(OBJECT_PARENT).cast::<Ptr>()).is_null()
            && (*this.add(OBJECT_PARENT).cast::<Ptr>() != new_parent)
        {
            ffi::object_child_lost(*this.add(OBJECT_PARENT).cast::<Ptr>(), this);
        }
        *this.add(OBJECT_PARENT).cast::<Ptr>() = new_parent;
        ffi::object_update_parent_hierarchy(this);
    }
}

// Object::HasParent
pub(crate) unsafe extern "C" fn object_has_parent(this: Ptr) -> bool {
    unsafe { *this.add(OBJECT_PARENT).cast::<Ptr>() != NULL }
}

// Object::NotifyDeleted
pub(crate) unsafe extern "C" fn object_notify_deleted(this: Ptr, o: Ptr) {
    unsafe {
        if *this.add(OBJECT_PARENT).cast::<Ptr>() == o {
            ffi::object_set_parent(this, NULL);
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
                    this.add(OBJECT_CONNECTED_TO),
                    tmp_5.create(|dst| {
                        ffi::init_normal_iterator(
                            dst,
                            tmp_4.create(|dst| {
                                ffi::std_remove(
                                    dst,
                                    tmp.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<4>(this.add(OBJECT_CONNECTED_TO))
                                                .first,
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
                            }),
                        );
                    }),
                    tmp_7.create(|dst| {
                        ffi::init_normal_iterator(
                            dst,
                            tmp_6.create(|dst| {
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
    }
}

// Object::Moved
pub(crate) unsafe extern "C" fn object_moved(this: Ptr, type_value: u32) {
    unsafe {
        if !(*this.add(OBJECT_PARENT).cast::<Ptr>()).is_null() {
            ffi::object_child_moved(*this.add(OBJECT_PARENT).cast::<Ptr>(), type_value);
        }
        *this.add(OBJECT_ONLINE_TRANSFORM_DIRTY).cast::<bool>() = true;
    }
}

// Object::FinalizeLoadedConnections
pub(crate) unsafe extern "C" fn object_finalize_loaded_connections(this: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(OBJECT_UNFINALIZED_CONNECTED_TO);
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
                        let object: Ptr = ffi::scene_graph_get_object_from_id(
                            *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                            *i.cast::<i32>(),
                        );
                        if !object.is_null() {
                            if !ffi::object_connect_to(this, object, false) {
                                {
                                    crate::logging::Line::new(WARNING, b"__", b"object.cpp", 410)
                                        .bytes(b"Failed to connect to the object with id ")
                                        .number((i).cast::<i32>().read())
                                        .bytes(b" after loading")
                                        .newline();
                                }
                            }
                        } else {
                            {
                                crate::logging::Line::new(WARNING, b"__", b"object.cpp", 413)
                                    .bytes(b"Connected to an invalid id ")
                                    .number((i).cast::<i32>().read())
                                    .bytes(b" after loading")
                                    .newline();
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 4);
            }
        }
        {
            let range1_2: Ptr = this.add(OBJECT_UNFINALIZED_CONNECTED_FROM);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<4>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let i_2: Ptr = view::cursor(begin1_2);
                    {
                        let object_2: Ptr = ffi::scene_graph_get_object_from_id(
                            *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                            *i_2.cast::<i32>(),
                        );
                        if !object_2.is_null() {
                            if !ffi::object_connect_to(object_2, this, false) {
                                {
                                    crate::logging::Line::new(WARNING, b"__", b"object.cpp", 421)
                                        .bytes(b"Failed to connect to the object with id ")
                                        .number((i_2).cast::<i32>().read())
                                        .bytes(b" after loading")
                                        .newline();
                                }
                            }
                        } else {
                            {
                                crate::logging::Line::new(WARNING, b"__", b"object.cpp", 424)
                                    .bytes(b"Connected to an invalid id ")
                                    .number((i_2).cast::<i32>().read())
                                    .bytes(b" after loading")
                                    .newline();
                            }
                        }
                    }
                }
                view::advance_cursor(begin1_2, 4);
            }
        }
        ffi::vector_resize(this.add(OBJECT_UNFINALIZED_CONNECTED_TO), 0i32 as u64);
        ffi::vector_resize(this.add(OBJECT_UNFINALIZED_CONNECTED_FROM), 0i32 as u64);
    }
}

// Object::~Object
pub(crate) unsafe extern "C" fn destroy_object_object(this: Ptr) {
    unsafe {
        if !(*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).is_null()
            && (*this.add(OBJECT_UPDATE_LIST_ENTRY).cast::<i32>() != 1i32.wrapping_neg())
        {
            ffi::scene_graph_unlink_update_object(
                *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                this,
                *this.add(OBJECT_UPDATE_LIST_ENTRY).cast::<i32>(),
            );
            *this.add(OBJECT_UPDATE_LIST_ENTRY).cast::<i32>() = 1i32.wrapping_neg();
        }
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
                                *dst.add(SDL_ASSERT_DATA_ALWAYS_IGNORE).cast::<i32>() = 0i32;
                                *dst.add(SDL_ASSERT_DATA_TRIGGER_COUNT).cast::<u32>() = 0i32 as u32;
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
                            c_text(c"~Object"),
                            c_text(c"Source/Objects/object.cpp"),
                            437i32,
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
    }
}

// Object::UpdateTransform
pub(crate) unsafe extern "C" fn object_update_transform(this: Ptr) {
    unsafe {
        if !(!(ffi::is_nan(ffi::quaternion_at_2(this.add(OBJECT_ROTATION), 0i32)))) {
            {
                crate::logging::Line::new(FATAL, b"__", b"object.cpp", 441)
                    .bytes(b"Failed assert \x22!IsNan(rotation_[0])\x22")
                    .newline();
            }
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<64>::new(None));
            ffi::mat4_assign(
                this.add(OBJECT_ROTATION_MAT),
                tmp_2.create(|dst| {
                    ffi::mat4_from_quaternion(dst, this.add(OBJECT_ROTATION));
                }),
            );
        }
        let translation_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let translation_mat = translation_mat_storage.create(|dst| {
            ffi::init_mat4(dst);
        });
        ffi::mat4_set_translation(translation_mat, this.add(OBJECT_TRANSLATION));
        let scale_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let scale_mat = scale_mat_storage.create(|dst| {
            ffi::init_mat4(dst);
        });
        ffi::mat4_set_scale(scale_mat, this.add(OBJECT_SCALE));
        {
            let tmp_3 = std::pin::pin!(Storage::<64>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<64>::new(None));
            ffi::mat4_assign(
                this.add(OBJECT_TRANSFORM),
                tmp_4.create(|dst| {
                    ffi::mat4_star_2(
                        dst,
                        tmp_3.create(|dst| {
                            ffi::mat4_star_2(dst, translation_mat, this.add(OBJECT_ROTATION_MAT));
                        }),
                        scale_mat,
                    );
                }),
            );
        }
    }
}

// Object::SetTranslation
pub(crate) unsafe extern "C" fn object_set_translation(this: Ptr, trans: Ptr) {
    unsafe {
        if view::Components::<3>::load(this.add(OBJECT_TRANSLATION)).0
            != view::Components::<3>::load(trans).0
        {
            view::Components::<3>::load(trans).store(this.add(OBJECT_TRANSLATION));
            ffi::object_update_transform(this);
            ffi::object_moved(this, K_TRANSLATE);
        }
    }
}

// Object::SetScale
pub(crate) unsafe extern "C" fn object_set_scale(this: Ptr, trans: Ptr) {
    unsafe {
        if view::Components::<3>::load(this.add(OBJECT_SCALE)).0
            != view::Components::<3>::load(trans).0
        {
            view::Components::<3>::load(trans).store(this.add(OBJECT_SCALE));
            ffi::object_update_transform(this);
            ffi::object_moved(this, K_SCALE);
        }
    }
}

// Object::SetRotation
pub(crate) unsafe extern "C" fn object_set_rotation(this: Ptr, trans: Ptr) {
    unsafe {
        if ffi::is_different_enough_2(this.add(OBJECT_ROTATION), trans) {
            ffi::quaternion_assign(this.add(OBJECT_ROTATION), trans);
            if !(!(ffi::is_nan(ffi::quaternion_at_2(this.add(OBJECT_ROTATION), 0i32)))) {
                {
                    crate::logging::Line::new(FATAL, b"__", b"object.cpp", 469)
                        .bytes(b"Failed assert \x22!IsNan(rotation_[0])\x22")
                        .newline();
                }
            }
            ffi::object_update_transform(this);
            ffi::object_moved(this, K_ROTATE);
            *this.add(OBJECT_ROTATION_UPDATED).cast::<bool>() = true;
        }
    }
}

// Object::SetTranslationRotationFast
pub(crate) unsafe extern "C" fn object_set_translation_rotation_fast(
    this: Ptr,
    trans: Ptr,
    rotation: Ptr,
) {
    unsafe {
        let mut changed_something: bool = false;
        if view::Components::<3>::load(this.add(OBJECT_TRANSLATION)).0
            != view::Components::<3>::load(trans).0
        {
            view::Components::<3>::load(trans).store(this.add(OBJECT_TRANSLATION));
            changed_something = true;
        }
        if ffi::is_different_enough_2(this.add(OBJECT_ROTATION), rotation) {
            ffi::quaternion_assign(this.add(OBJECT_ROTATION), rotation);
            if !(!(ffi::is_nan(ffi::quaternion_at_2(this.add(OBJECT_ROTATION), 0i32)))) {
                {
                    crate::logging::Line::new(FATAL, b"__", b"object.cpp", 484)
                        .bytes(b"Failed assert \x22!IsNan(rotation_[0])\x22")
                        .newline();
                }
            }
            *this.add(OBJECT_ROTATION_UPDATED).cast::<bool>() = true;
            changed_something = true;
        }
        if changed_something {
            crate::main::scenegraph::placements::touched(this);
            ffi::object_update_transform(this);
        }
    }
}

// Object::SetTransformationMatrix
pub(crate) unsafe extern "C" fn object_set_transformation_matrix(this: Ptr, transform: Ptr) {
    unsafe {
        if ffi::mat4_different(this.add(OBJECT_TRANSFORM), transform) {
            {
                let tmp = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp.create(|dst| {
                    ffi::mat4_get_translation_part(transform).store(dst);
                }))
                .store(this.add(OBJECT_TRANSLATION));
            }
            {
                let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                ffi::quaternion_assign(
                    this.add(OBJECT_ROTATION),
                    tmp_2.create(|dst| {
                        ffi::quaternion_from_mat4(dst, transform);
                    }),
                );
            }
            if !(!(ffi::is_nan(ffi::quaternion_at_2(this.add(OBJECT_ROTATION), 0i32)))) {
                {
                    crate::logging::Line::new(FATAL, b"__", b"object.cpp", 497)
                        .bytes(b"Failed assert \x22!IsNan(rotation_[0])\x22")
                        .newline();
                }
            }
            {
                let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                *(this
                    .add(OBJECT_SCALE)
                    .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                .cast::<f32>() = ffi::length(tmp_5.create(|dst| {
                    ffi::mat4_star_3(
                        transform,
                        tmp_4.create(|dst| {
                            (view::Components::<4>([
                                1_f32,
                                (0i32 as f32),
                                (0i32 as f32),
                                (0i32 as f32),
                            ]))
                            .store(dst);
                        }),
                    )
                    .store(dst);
                }));
            }
            {
                let tmp_6 = std::pin::pin!(Storage::<16>::new(None));
                let tmp_7 = std::pin::pin!(Storage::<16>::new(None));
                *(this
                    .add(OBJECT_SCALE)
                    .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                .cast::<f32>() = ffi::length(tmp_7.create(|dst| {
                    ffi::mat4_star_3(
                        transform,
                        tmp_6.create(|dst| {
                            (view::Components::<4>([
                                (0i32 as f32),
                                1_f32,
                                (0i32 as f32),
                                (0i32 as f32),
                            ]))
                            .store(dst);
                        }),
                    )
                    .store(dst);
                }));
            }
            {
                let tmp_8 = std::pin::pin!(Storage::<16>::new(None));
                let tmp_9 = std::pin::pin!(Storage::<16>::new(None));
                *(this
                    .add(OBJECT_SCALE)
                    .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                .cast::<f32>() = ffi::length(tmp_9.create(|dst| {
                    ffi::mat4_star_3(
                        transform,
                        tmp_8.create(|dst| {
                            (view::Components::<4>([
                                (0i32 as f32),
                                (0i32 as f32),
                                1_f32,
                                (0i32 as f32),
                            ]))
                            .store(dst);
                        }),
                    )
                    .store(dst);
                }));
            }
            ffi::object_update_transform(this);
            ffi::object_moved(this, K_ALL);
        }
    }
}

// Object::GetDisplayName
pub(crate) unsafe extern "C" fn object_get_display_name(this: Ptr, buf: Ptr, buf_size: i32) {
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
                c_text(c"%d, Object from %s"),
                ffi::object_get_id(this),
                ffi::c_string_from_entity_type(ffi::object_get_type(this)),
            );
        } else {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::format_string_2(
                    buf,
                    buf_size,
                    c_text(c"%s, Object from %s"),
                    view::characters(tmp_2.create(|dst| {
                        ffi::object_get_name(dst, this);
                    }))
                    .first,
                    ffi::c_string_from_entity_type(ffi::object_get_type(this)),
                );
            }
        }
    }
}

// Object::GetGroupDepth
pub(crate) unsafe extern "C" fn object_get_group_depth(this: Ptr) -> i32 {
    unsafe {
        if *this.add(OBJECT_PARENT).cast::<Ptr>() == NULL {
            1i32
        } else {
            (ffi::object_get_group_depth(*this.add(OBJECT_PARENT).cast::<Ptr>())).wrapping_add(1i32)
        }
    }
}

// Object::GetPrefabParent
pub(crate) unsafe extern "C" fn object_get_prefab_parent(this: Ptr) -> Ptr {
    unsafe {
        if *this.add(OBJECT_PARENT).cast::<Ptr>() != NULL {
            if (ffi::object_get_type(*this.add(OBJECT_PARENT).cast::<Ptr>()) as i32)
                == (PREFAB as i32)
            {
                return *this.add(OBJECT_PARENT).cast::<Ptr>();
            } else {
                return ffi::object_get_prefab_parent(*this.add(OBJECT_PARENT).cast::<Ptr>());
            }
        }
        NULL
    }
}

// Object::IsInPrefab
pub(crate) unsafe extern "C" fn object_is_in_prefab(this: Ptr) -> bool {
    unsafe { ffi::object_get_prefab_parent(this) != NULL }
}

// Object::Select
pub(crate) unsafe extern "C" fn object_select(this: Ptr, val: bool) {
    unsafe {
        static ONCE_SELECTION_COUNTER: OnceValue<4> = OnceValue::new(None);
        let selection_counter = ONCE_SELECTION_COUNTER.get(|dst| {
            *dst.cast::<u32>() = 1i32 as u32;
        });
        if val && *this.add(OBJECT_SELECTABLE).cast::<bool>() {
            *this.add(OBJECT_SELECTED).cast::<u32>() = {
                let previous = *selection_counter.cast::<u32>();
                *selection_counter.cast::<u32>() =
                    (*selection_counter.cast::<u32>()).wrapping_add(1u32);
                previous
            };
        } else {
            *this.add(OBJECT_SELECTED).cast::<u32>() = false as u32;
        }
    }
}

// Object::GetSanity
pub(crate) unsafe extern "C" fn object_get_sanity(this: Ptr) -> crate::dispatch::values::Sanity {
    unsafe {
        crate::dispatch::values::Sanity {
            entity_type: ffi::object_get_type(this),
            id: this.add(OBJECT_ID).cast::<i32>().read(),
            flags: 0,
        }
    }
}

// Object::Selected
pub(crate) unsafe extern "C" fn object_selected(this: Ptr) -> u32 {
    unsafe { *this.add(OBJECT_SELECTED).cast::<u32>() }
}

// Object::SetRotationEuler
pub(crate) unsafe extern "C" fn object_set_rotation_euler(this: Ptr, trans: Ptr) {
    unsafe {
        view::Components::<3>::load(trans).store(this.add(OBJECT_ROTATION_EULER));
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            ffi::object_set_rotation(
                this,
                tmp.create(|dst| {
                    ffi::euler_to_quaternion(dst, this.add(OBJECT_ROTATION_EULER));
                }),
            );
        }
        *this.add(OBJECT_ROTATION_UPDATED).cast::<bool>() = false;
    }
}

// Object::GetRotationEuler
pub(crate) unsafe extern "C" fn object_get_rotation_euler(this: Ptr) -> crate::view::Components<3> {
    unsafe {
        if *this.add(OBJECT_ROTATION_UPDATED).cast::<bool>() {
            {
                let tmp = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp.create(|dst| {
                    ffi::quaternion_to_euler(dst, this.add(OBJECT_ROTATION));
                }))
                .store(this.add(OBJECT_ROTATION_EULER));
            }
            *this.add(OBJECT_ROTATION_UPDATED).cast::<bool>() = false;
        }
        crate::view::Components::<3>::load(this.add(OBJECT_ROTATION_EULER))
    }
}

// Nonvirtual accessors from Object. The object binding checks these offsets
// against the class layout that scripts and the editor also use.
#[inline]
pub(crate) unsafe extern "C" fn id(object: Ptr) -> i32 {
    unsafe { object.add(OBJECT_ID).cast::<i32>().read() }
}
#[inline]
pub(crate) unsafe extern "C" fn copy_name(out: Ptr, object: Ptr) {
    unsafe { crate::text::copy(out, object.add(OBJECT_NAME)) }
}
#[inline]
pub(crate) unsafe extern "C" fn translation(object: Ptr) -> Ptr {
    unsafe { object.add(OBJECT_TRANSLATION) }
}
#[inline]
pub(crate) unsafe extern "C" fn transform(object: Ptr) -> Ptr {
    unsafe { object.add(OBJECT_TRANSFORM) }
}
#[inline]
pub(crate) unsafe extern "C" fn scale(object: Ptr) -> Ptr {
    unsafe { object.add(OBJECT_SCALE) }
}
#[inline]
pub(crate) unsafe extern "C" fn rotation(object: Ptr) -> Ptr {
    unsafe { object.add(OBJECT_ROTATION) }
}

// The group checkpoint stores IEEE bits and recomputes the matrix through
// the same path as a script edit. Notify the most-derived collision owner.
pub(crate) unsafe fn placement(this: Ptr) -> [u32; 10] {
    unsafe {
        let mut value = [0; 10];
        value[..3].copy_from_slice(&this.add(OBJECT_TRANSLATION).cast::<[u32; 3]>().read());
        value[3..7].copy_from_slice(&this.add(OBJECT_ROTATION).cast::<[u32; 4]>().read());
        value[7..].copy_from_slice(&this.add(OBJECT_SCALE).cast::<[u32; 3]>().read());
        value
    }
}

pub(crate) unsafe fn restore_placement(this: Ptr, value: [u32; 10]) {
    unsafe {
        let previous = placement(this);
        let mut flags = 0;
        for (span, offset, flag) in [
            (0..3, OBJECT_TRANSLATION, K_TRANSLATE),
            (3..7, OBJECT_ROTATION, K_ROTATE),
            (7..10, OBJECT_SCALE, K_SCALE),
        ] {
            if previous[span.clone()] != value[span.clone()] {
                flags |= flag;
                value[span.clone()]
                    .as_ptr()
                    .copy_to_nonoverlapping(this.add(offset).cast::<u32>(), span.len());
            }
        }
        if flags != 0 {
            object_update_transform(this);
            ffi::object_moved(this, flags);
            if flags & K_ROTATE != 0 {
                this.add(OBJECT_ROTATION_UPDATED).cast::<bool>().write(true);
            }
        }
    }
}

// SetTranslationRotationFast changes only these fields. Preserve raw bytes
// including uninitialized padding and any stale lazy Euler cache. Rebuilding
// the matrices on scope exit would round a second time.
type PoseBytes<const N: usize> = [std::mem::MaybeUninit<u8>; N];
pub(crate) struct DisplayPose {
    transform: PoseBytes<128>,
    translation: PoseBytes<12>,
    rotation: PoseBytes<32>,
}
const _: () = {
    assert!(OBJECT_ROTATION_MAT == OBJECT_TRANSFORM + 64);
    assert!(OBJECT_ROTATION == OBJECT_ROTATION_UPDATED + 4);
    assert!(OBJECT_ROTATION_EULER == OBJECT_ROTATION + 16);
};
impl DisplayPose {
    pub(crate) unsafe fn capture(p: Ptr) -> Self {
        unsafe {
            Self {
                transform: p.add(OBJECT_TRANSFORM).cast::<PoseBytes<128>>().read(),
                translation: p.add(OBJECT_TRANSLATION).cast::<PoseBytes<12>>().read(),
                rotation: p
                    .add(OBJECT_ROTATION_UPDATED)
                    .cast::<PoseBytes<32>>()
                    .read(),
            }
        }
    }

    pub(crate) unsafe fn restore(self, p: Ptr) {
        unsafe {
            p.add(OBJECT_TRANSFORM)
                .cast::<PoseBytes<128>>()
                .write(self.transform);
            p.add(OBJECT_TRANSLATION)
                .cast::<PoseBytes<12>>()
                .write(self.translation);
            p.add(OBJECT_ROTATION_UPDATED)
                .cast::<PoseBytes<32>>()
                .write(self.rotation);
        }
    }
}

pub(crate) unsafe fn set_identity(object: Ptr, id: i32) {
    unsafe {
        object.add(OBJECT_ID).cast::<i32>().write(id);
        crate::scripting::scriptparams::script_params_set_object_id(
            object.add(OBJECT_SP),
            id as u32,
        );
    }
}

// The base hook is empty. Qualified calls made by subclasses must not
// dispatch back into the subclass during teardown.
pub(crate) unsafe extern "C" fn base_dispose(_this: Ptr) {}

pub(crate) unsafe extern "C" fn base_locked_children(this: Ptr) -> bool {
    unsafe { !this.add(OBJECT_SELECTABLE).cast::<bool>().read() }
}

pub(crate) unsafe fn set_name(object: Ptr, name: Ptr) {
    unsafe {
        crate::text::assign(object.add(OBJECT_NAME), name);
    }
}

pub(crate) unsafe fn is_nan(value: Ptr) -> bool {
    unsafe { value.cast::<f32>().read().is_nan() }
}

pub(in crate::objects) mod lifetime;
pub(crate) mod messages;
