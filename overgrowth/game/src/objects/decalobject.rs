//! Objects/decalobject from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: decalobject.cpp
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
#[path = "bindings/decalobject.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text, copy_bytes, view};

const OBJECT_COLLIDABLE: usize = 224;
const OBJECT_BOX: usize = 64;
const BOX_DIMS: usize = 12;
const TIMER_GAME_TIME: usize = 16;
const DECAL_OBJECT_SPAWN_TIME: usize = 680;
const DECAL_OBJECT_TEXTURE: usize = 688;
const OBJECT_OBJ_FILE: usize = 144;
const PAIR_SECOND: usize = 32;
const DECAL_OBJECT_COLOR_TINT_COMPONENT: usize = 648;
const DECAL_OBJECT_DECAL_FILE_REF: usize = 704;
const DECAL_FILE_SPECIAL_TYPE: usize = 152;
const OBJECT_SCENEGRAPH: usize = 344;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const ENTITY_DESCRIPTION_FIELDS: usize = 24;
const ENTITY_DESCRIPTION_FIELD_TYPE: usize = 0;
const DECAL_FILE_COLOR_MAP: usize = 56;
const DECAL_FILE_NORMAL_MAP: usize = 88;
const DELETE_ON_DRAW: u32 = 0u32;
const SET_COLOR: u32 = 4u32;
const SET_OVERBRIGHT: u32 = 5u32;
const EDF_FILE_PATH: u32 = 9u32;

// DecalObject::DecalObject
pub(crate) unsafe extern "C" fn initialize_decal_object_decal_object(this: Ptr) {
    unsafe {
        *this.add(OBJECT_COLLIDABLE).cast::<bool>() = false;
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                (view::Components::<3>::splat(1.0f32)).store(dst);
            }))
            .store(this.add(OBJECT_BOX).add(BOX_DIMS));
        }
        *this.add(DECAL_OBJECT_SPAWN_TIME).cast::<f32>() =
            *ffi::global_game_timer().add(TIMER_GAME_TIME).cast::<f32>();
    }
}

// DecalObject::Initialize
pub(crate) unsafe extern "C" fn decal_object_initialize(_this: Ptr) -> bool {
    true
}

// DecalObject::Dispose
pub(crate) unsafe extern "C" fn decal_object_dispose(this: Ptr) {
    unsafe {
        ffi::reference_counter_set(this.add(DECAL_OBJECT_TEXTURE), NULL);
        let tmp = std::pin::pin!(Storage::<8>::new(None));
        let texit: Ptr = tmp.create(|dst| {
            ffi::map_find(dst, ffi::global_texture_cache(), this.add(OBJECT_OBJ_FILE));
        });
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                texit,
                tmp_2.create(|dst| {
                    ffi::map_end(dst, ffi::global_texture_cache());
                }),
            )
        } {
            if ffi::reference_counter_get_reference_count(
                ffi::rb_tree_iterator_get(texit).add(PAIR_SECOND),
            ) == 1i32
            {
                {
                    let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                    let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_4.create(|dst| {
                        ffi::map_erase(
                            dst,
                            ffi::global_texture_cache(),
                            tmp_3.create(|dst| {
                                copy_bytes(texit, dst, 8);
                            }),
                        );
                    });
                }
            }
        }
    }
}

// DecalObject::GetDisplayName
pub(crate) unsafe extern "C" fn decal_object_get_display_name(this: Ptr, buf: Ptr, buf_size: i32) {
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
                c_text(c"%d, Decal: %s"),
                ffi::object_get_id(this),
                view::characters(this.add(OBJECT_OBJ_FILE)).first,
            );
        } else {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::format_string_2(
                    buf,
                    buf_size,
                    c_text(c"%s, Decal: %s"),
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

// DecalObject::Draw
pub(crate) unsafe extern "C" fn decal_object_draw(this: Ptr) {
    unsafe {
        if *ffi::global_g_debug_runtime_disable_decal_object_draw().cast::<bool>() {
            return;
        }
        // Add fading line in the direction of the decal projector
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<16>::new(None));
            ffi::debug_draw_add_line(
                ffi::debug_draw_instance(),
                tmp_2.create(|dst| {
                    ffi::mat4_star(
                        ffi::object_get_transform(this),
                        tmp.create(|dst| {
                            (view::Components::<3>([0.0f32, 0.5f32, 0.0f32])).store(dst);
                        }),
                    )
                    .store(dst);
                }),
                tmp_4.create(|dst| {
                    ffi::mat4_star(
                        ffi::object_get_transform(this),
                        tmp_3.create(|dst| {
                            (view::Components::<3>([0.0f32, -0.5f32, 0.0f32])).store(dst);
                        }),
                    )
                    .store(dst);
                }),
                tmp_5.create(|dst| {
                    (view::Components::<4>([0.0f32, 0.0f32, 0.0f32, 1.0f32])).store(dst);
                }),
                tmp_6.create(|dst| {
                    (view::Components::<4>([0.0f32, 0.0f32, 0.0f32, 0.0f32])).store(dst);
                }),
                DELETE_ON_DRAW,
            );
        }
        // Add cross on the side from which the decal is projected
        {
            let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_8 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_11 = std::pin::pin!(Storage::<16>::new(None));
            let tmp_12 = std::pin::pin!(Storage::<16>::new(None));
            ffi::debug_draw_add_line(
                ffi::debug_draw_instance(),
                tmp_8.create(|dst| {
                    ffi::mat4_star(
                        ffi::object_get_transform(this),
                        tmp_7.create(|dst| {
                            (view::Components::<3>([-0.5f32, 0.5f32, -0.5f32])).store(dst);
                        }),
                    )
                    .store(dst);
                }),
                tmp_10.create(|dst| {
                    ffi::mat4_star(
                        ffi::object_get_transform(this),
                        tmp_9.create(|dst| {
                            (view::Components::<3>([0.5f32, 0.5f32, 0.5f32])).store(dst);
                        }),
                    )
                    .store(dst);
                }),
                tmp_11.create(|dst| {
                    (view::Components::<4>([0.0f32, 0.0f32, 0.0f32, 1.0f32])).store(dst);
                }),
                tmp_12.create(|dst| {
                    (view::Components::<4>([0.0f32, 0.0f32, 0.0f32, 1.0f32])).store(dst);
                }),
                DELETE_ON_DRAW,
            );
        }
        {
            let tmp_13 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_14 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_15 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_16 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_17 = std::pin::pin!(Storage::<16>::new(None));
            let tmp_18 = std::pin::pin!(Storage::<16>::new(None));
            ffi::debug_draw_add_line(
                ffi::debug_draw_instance(),
                tmp_14.create(|dst| {
                    ffi::mat4_star(
                        ffi::object_get_transform(this),
                        tmp_13.create(|dst| {
                            (view::Components::<3>([-0.5f32, 0.5f32, 0.5f32])).store(dst);
                        }),
                    )
                    .store(dst);
                }),
                tmp_16.create(|dst| {
                    ffi::mat4_star(
                        ffi::object_get_transform(this),
                        tmp_15.create(|dst| {
                            (view::Components::<3>([0.5f32, 0.5f32, -0.5f32])).store(dst);
                        }),
                    )
                    .store(dst);
                }),
                tmp_17.create(|dst| {
                    (view::Components::<4>([0.0f32, 0.0f32, 0.0f32, 1.0f32])).store(dst);
                }),
                tmp_18.create(|dst| {
                    (view::Components::<4>([0.0f32, 0.0f32, 0.0f32, 1.0f32])).store(dst);
                }),
                DELETE_ON_DRAW,
            );
        }
    }
}

// DecalObject::ReceiveObjectMessageVAList
pub(crate) unsafe extern "C" fn decal_object_receive_object_message_va_list(
    this: Ptr,
    type_value: u32,
    args: Ptr,
) {
    unsafe {
        'choice_1: {
            match type_value as i32 {
                key if key == (SET_COLOR as i32) || key == (SET_OVERBRIGHT as i32) => {
                    {
                        ffi::color_tint_component_receive_object_message_va_list(
                            this.add(DECAL_OBJECT_COLOR_TINT_COMPONENT),
                            type_value,
                            args,
                        );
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

// DecalObject::PreDrawFrame
pub(crate) unsafe extern "C" fn decal_object_pre_draw_frame(this: Ptr, curr_game_time: f32) {
    unsafe {
        if *ffi::global_g_debug_runtime_disable_decal_object_pre_draw_frame().cast::<bool>() {
            return;
        }
        if (*((ffi::asset_ref_get(this.add(DECAL_OBJECT_DECAL_FILE_REF)))
            .add(DECAL_FILE_SPECIAL_TYPE))
        .cast::<i32>()
            == 6i32)
            && ((curr_game_time - *this.add(DECAL_OBJECT_SPAWN_TIME).cast::<f32>()) > 2.0f32)
        {
            ffi::map_editor_remove_object(
                *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                    .cast::<Ptr>(),
                this,
                *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                true,
            );
        }
    }
}

// DecalObject::GetDesc
pub(crate) unsafe extern "C" fn decal_object_get_desc(this: Ptr, desc: Ptr) {
    unsafe {
        ffi::object_get_desc(this, desc);
        ffi::entity_description_add_string(desc, EDF_FILE_PATH, this.add(OBJECT_OBJ_FILE));
        ffi::color_tint_component_add_to_description(
            this.add(DECAL_OBJECT_COLOR_TINT_COMPONENT),
            desc,
        );
    }
}

// DecalObject::SetFromDesc
pub(crate) unsafe extern "C" fn decal_object_set_from_desc(this: Ptr, desc: Ptr) -> bool {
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
                                    key if key == (EDF_FILE_PATH as i32) => {
                                        let type_file_storage = std::pin::pin!(Storage::<32>::new(
                                            Some(ffi::drop_basic_string)
                                        ));
                                        let type_file = type_file_storage.create(|dst| {
                                            ffi::init_basic_string(dst);
                                        });
                                        ffi::entity_description_field_read_string(field, type_file);
                                        if ffi::std_different_2(
                                            type_file,
                                            this.add(OBJECT_OBJ_FILE),
                                        ) {
                                            ffi::decal_object_load(this, type_file);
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
            ffi::color_tint_component_set_from_description(
                this.add(DECAL_OBJECT_COLOR_TINT_COMPONENT),
                desc,
            );
        }
        ret
    }
}

// DecalObject::Load
pub(crate) unsafe extern "C" fn decal_object_load(this: Ptr, type_file: Ptr) {
    unsafe {
        ffi::basic_string_assign(this.add(OBJECT_OBJ_FILE), type_file);
        {
            let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            ffi::asset_ref_assign(
                this.add(DECAL_OBJECT_DECAL_FILE_REF),
                tmp.create(|dst| {
                    ffi::asset_manager_load_sync(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        type_file,
                    );
                }),
            );
        }
        let texit_storage = std::pin::pin!(Storage::<8>::new(None));
        let texit = texit_storage.create(|dst| {
            ffi::map_find(dst, ffi::global_texture_cache(), type_file);
        });
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal(
                texit,
                tmp_2.create(|dst| {
                    ffi::map_end(dst, ffi::global_texture_cache());
                }),
            )
        } {
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_5 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_reference_counter)));
                ffi::reference_counter_assign(
                    this.add(DECAL_OBJECT_TEXTURE),
                    tmp_5.create(|dst| {
                        ffi::decal_textures_allocate_texture(
                            dst,
                            ffi::decal_textures_instance(),
                            tmp_3.create(|dst| {
                                ffi::init_basic_string_2(
                                    dst,
                                    (ffi::asset_ref_get(this.add(DECAL_OBJECT_DECAL_FILE_REF)))
                                        .add(DECAL_FILE_COLOR_MAP),
                                );
                            }),
                            tmp_4.create(|dst| {
                                ffi::init_basic_string_2(
                                    dst,
                                    (ffi::asset_ref_get(this.add(DECAL_OBJECT_DECAL_FILE_REF)))
                                        .add(DECAL_FILE_NORMAL_MAP),
                                );
                            }),
                        );
                    }),
                );
            }
            ffi::reference_counter_assign(
                ffi::map_at(ffi::global_texture_cache(), type_file),
                this.add(DECAL_OBJECT_TEXTURE),
            );
        } else {
            ffi::reference_counter_assign(
                this.add(DECAL_OBJECT_TEXTURE),
                ffi::map_at(ffi::global_texture_cache(), type_file),
            );
        }
    }
}

pub(in crate::objects) mod lifetime;
