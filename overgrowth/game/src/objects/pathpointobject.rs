//! Objects/pathpointobject from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: pathpointobject.cpp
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
#[path = "bindings/pathpointobject.rs"]
mod ffi;
use crate::scripting::angelscript::callable::HostCall;
use crate::{Ptr, Storage, c_text, view};

const OBJECT_PERMISSION_FLAGS: usize = 40;
const OBJECT_BOX: usize = 64;
const BOX_DIMS: usize = 12;
pub(crate) const PATH_POINT_OBJECT_CONNECTION_IDS: usize = 648;
const ENTITY_DESCRIPTION_FIELDS: usize = 24;
const ENTITY_DESCRIPTION_FIELD_TYPE: usize = 0;
const OBJECT_SP: usize = 360;
const OBJECT_OBJ_FILE: usize = 144;
const OBJECT_SCENEGRAPH: usize = 344;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const MAP_EDITOR_STATE: usize = 0;
const PAIR_SECOND: usize = 4;
const CAN_SCALE: u32 = 4u32;
const CAN_ROTATE: u32 = 1u32;
const MOVEMENT_OBJECT: u32 = 21u32;
const HOTSPOT_OBJECT: u32 = 26u32;
const PATH_POINT_OBJECT: u32 = 33u32;
const K_CT_MOVEMENT_OBJECTS: u32 = 1u32;
const K_CT_PATH_POINTS: u32 = 4u32;
const EDF_FILE_PATH: u32 = 9u32;
const EDF_CONNECTIONS: u32 = 12u32;
const AS_OBJ_REF: u32 = 1u32;
const AS_OBJ_NOCOUNT: u32 = 262144u32;
const K_IN_GAME: u32 = 0u32;
const DELETE_ON_DRAW: u32 = 0u32;

// PathPointObject::PathPointObject
pub(crate) unsafe extern "C" fn initialize_path_point_object_path_point_object(this: Ptr) {
    unsafe {
        {
            let place = this.add(OBJECT_PERMISSION_FLAGS);
            *place.cast::<i32>() =
                *place.cast::<i32>() & !((CAN_SCALE as i32) | (CAN_ROTATE as i32));
        };
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                (view::Components::<3>::splat(1.0f32)).store(dst);
            }))
            .store(this.add(OBJECT_BOX).add(BOX_DIMS));
        }
    }
}

// PathPointObject::ConnectTo
pub(crate) unsafe extern "C" fn path_point_object_connect_to(
    this: Ptr,
    other: Ptr,
    checking_other: bool,
) -> bool {
    unsafe {
        if (ffi::object_get_type(other) as i32) == (MOVEMENT_OBJECT as i32) {
            ffi::object_connect_to(other, this, true)
        } else {
            if (ffi::object_get_type(other) as i32) == (HOTSPOT_OBJECT as i32) {
                ffi::object_connect_to_2(this, other, checking_other)
            } else {
                if (ffi::object_get_type(other) as i32) != (PATH_POINT_OBJECT as i32) {
                    false
                } else {
                    let ppo: Ptr = other;
                    if ppo == this {
                        false
                    } else {
                        let mut other_id: i32 = ffi::object_get_id(ppo);
                        {
                            let range5: Ptr = this.add(PATH_POINT_OBJECT_CONNECTION_IDS);
                            let begin5_storage = std::pin::pin!(Storage::<8>::new(None));
                            let begin5 = begin5_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range5).first);
                            });
                            let end5_storage = std::pin::pin!(Storage::<8>::new(None));
                            let end5 = end5_storage.create(|dst| {
                                view::set_pointer(dst, view::elements::<4>(range5).last);
                            });
                            while view::cursor(begin5) != view::cursor(end5) {
                                {
                                    let connection_id: i32 = *view::cursor(begin5).cast::<i32>();
                                    {
                                        if connection_id == other_id {
                                            ffi::path_point_object_disconnect(
                                                this,
                                                other,
                                                checking_other,
                                            );
                                        }
                                    }
                                }
                                view::advance_cursor(begin5, 4);
                            }
                        }
                        if !checking_other {
                            {
                                let tmp = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                                tmp_3.create(|dst| {
                                    ffi::vector_insert(
                                        dst,
                                        this.add(PATH_POINT_OBJECT_CONNECTION_IDS),
                                        tmp_2.create(|dst| {
                                            ffi::init_normal_iterator(
                                                dst,
                                                tmp.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<4>(
                                                            this.add(
                                                                PATH_POINT_OBJECT_CONNECTION_IDS,
                                                            ),
                                                        )
                                                        .first,
                                                    );
                                                }),
                                            );
                                        }),
                                        (&raw mut other_id).cast::<u8>(),
                                    );
                                });
                            }
                            ffi::path_point_object_connect_to(ppo, this, true);
                        } else {
                            ffi::vector_push_back(
                                this.add(PATH_POINT_OBJECT_CONNECTION_IDS),
                                (&raw mut other_id).cast::<u8>(),
                            );
                        }
                        true
                    }
                }
            }
        }
    }
}

// PathPointObject::AcceptConnectionsFrom
pub(crate) unsafe extern "C" fn path_point_object_accept_connections_from(
    _this: Ptr,
    type_value: u32,
    _object: Ptr,
) -> bool {
    {
        ((type_value as i32) == (K_CT_MOVEMENT_OBJECTS as i32))
            || ((type_value as i32) == (K_CT_PATH_POINTS as i32))
    }
}

// PathPointObject::Disconnect
pub(crate) unsafe extern "C" fn path_point_object_disconnect(
    this: Ptr,
    other: Ptr,
    from_socket: bool,
    checking_other: bool,
) -> bool {
    unsafe {
        if (ffi::object_get_type(other) as i32) == (MOVEMENT_OBJECT as i32) {
            ffi::object_disconnect(other, this, from_socket, true)
        } else {
            if (ffi::object_get_type(other) as i32) == (HOTSPOT_OBJECT as i32) {
                ffi::object_disconnect_2(this, other, from_socket, checking_other)
            } else {
                if (ffi::object_get_type(other) as i32) != (PATH_POINT_OBJECT as i32) {
                    false
                } else {
                    let ppo: Ptr = other;
                    if ppo == this {
                        false
                    } else {
                        let mut other_id: i32 = ffi::object_get_id(ppo);
                        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
                        let iter = {
                            let tmp = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                            iter_storage.create(|dst| {
                                ffi::std_find(
                                    dst,
                                    tmp.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<4>(
                                                this.add(PATH_POINT_OBJECT_CONNECTION_IDS),
                                            )
                                            .first,
                                        );
                                    }),
                                    tmp_2.create(|dst| {
                                        view::set_pointer(
                                            dst,
                                            view::elements::<4>(
                                                this.add(PATH_POINT_OBJECT_CONNECTION_IDS),
                                            )
                                            .last,
                                        );
                                    }),
                                    (&raw mut other_id).cast::<u8>(),
                                );
                            })
                        };
                        if {
                            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                            view::cursor(iter)
                                != view::cursor(tmp_3.create(|dst| {
                                    view::set_pointer(
                                        dst,
                                        view::elements::<4>(
                                            this.add(PATH_POINT_OBJECT_CONNECTION_IDS),
                                        )
                                        .last,
                                    );
                                }))
                        } {
                            {
                                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                                tmp_5.create(|dst| {
                                    ffi::vector_erase(
                                        dst,
                                        this.add(PATH_POINT_OBJECT_CONNECTION_IDS),
                                        tmp_4.create(|dst| {
                                            ffi::init_normal_iterator(dst, iter);
                                        }),
                                    );
                                });
                            }
                        }
                        if !checking_other {
                            ffi::path_point_object_disconnect_2(ppo, this, from_socket, true);
                        }
                        true
                    }
                }
            }
        }
    }
}

// PathPointObject::GetConnectionIDs
pub(crate) unsafe extern "C" fn path_point_object_get_connection_i_ds(this: Ptr, cons: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(PATH_POINT_OBJECT_CONNECTION_IDS);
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
                    let connection_id: Ptr = view::cursor(begin1);
                    {
                        ffi::vector_push_back(cons, connection_id);
                    }
                }
                view::advance_cursor(begin1, 4);
            }
        }
    }
}

// PathPointObject::NotifyDeleted
pub(crate) unsafe extern "C" fn path_point_object_notify_deleted(this: Ptr, o: Ptr) {
    unsafe {
        ffi::object_notify_deleted(this, o);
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
                            view::elements::<4>(this.add(PATH_POINT_OBJECT_CONNECTION_IDS)).first,
                        );
                    }),
                    tmp_2.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<4>(this.add(PATH_POINT_OBJECT_CONNECTION_IDS)).last,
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
                    view::set_pointer(
                        dst,
                        view::elements::<4>(this.add(PATH_POINT_OBJECT_CONNECTION_IDS)).last,
                    );
                }))
        } {
            {
                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                tmp_6.create(|dst| {
                    ffi::vector_erase(
                        dst,
                        this.add(PATH_POINT_OBJECT_CONNECTION_IDS),
                        tmp_5.create(|dst| {
                            ffi::init_normal_iterator(dst, iter);
                        }),
                    );
                });
            }
        }
    }
}

// PathPointObject::GetDesc
pub(crate) unsafe extern "C" fn path_point_object_get_desc(this: Ptr, desc: Ptr) {
    unsafe {
        ffi::object_get_desc(this, desc);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::entity_description_add_string(
                desc,
                EDF_FILE_PATH,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c""));
                }),
            );
        }
        ffi::entity_description_add_int_vec(
            desc,
            EDF_CONNECTIONS,
            this.add(PATH_POINT_OBJECT_CONNECTION_IDS),
        );
    }
}

// PathPointObject::SetFromDesc
pub(crate) unsafe extern "C" fn path_point_object_set_from_desc(this: Ptr, desc: Ptr) -> bool {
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
                            {
                                match *field.add(ENTITY_DESCRIPTION_FIELD_TYPE).cast::<i32>() {
                                    key if key == (EDF_CONNECTIONS as i32) => {
                                        ffi::entity_description_field_read_int_vec(
                                            field,
                                            this.add(PATH_POINT_OBJECT_CONNECTION_IDS),
                                        );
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

// PathPointObject::Initialize
pub(crate) unsafe extern "C" fn path_point_object_initialize(this: Ptr) -> bool {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_as_add_float(
                this.add(OBJECT_SP),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Wait"));
                }),
                0.0f32,
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_as_add_string(
                this.add(OBJECT_SP),
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Type"));
                }),
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Stand"));
                }),
            );
        }
        ffi::basic_string_assign(this.add(OBJECT_OBJ_FILE), c_text(c"path_point_object"));
        true
    }
}

// ASNumConnectionIDs
pub(crate) unsafe extern "C" fn as_num_connection_i_ds(obj: Ptr) -> i32 {
    unsafe { view::elements::<4>(obj.add(PATH_POINT_OBJECT_CONNECTION_IDS)).len() as i32 }
}

// ASGetConnectionID
pub(crate) unsafe extern "C" fn as_get_connection_id(obj: Ptr, which: i32) -> i32 {
    unsafe {
        *(view::elements::<4>(obj.add(PATH_POINT_OBJECT_CONNECTION_IDS)).get(which as u64))
            .cast::<i32>()
    }
}

// PathPointObject::RegisterToScript
pub(crate) unsafe extern "C" fn path_point_object_register_to_script(as_context: Ptr) {
    unsafe {
        ffi::as_context_register_object_type(
            as_context,
            c_text(c"PathPointObject"),
            0i32,
            ((AS_OBJ_REF as i32) | (AS_OBJ_NOCOUNT as i32)) as u32,
        );
        HostCall::ObjectFirst(crate::objects::pathpointobject::as_num_connection_i_ds as *const ())
            .method(
                as_context,
                c"PathPointObject",
                c"int NumConnectionIDs()",
                None,
            );
        HostCall::ObjectFirst(crate::objects::pathpointobject::as_get_connection_id as *const ())
            .method(
                as_context,
                c"PathPointObject",
                c"int GetConnectionID(int which)",
                None,
            );
        ffi::as_context_docs_close_brace(as_context);
    }
}

// PathPointObject::Draw
pub(crate) unsafe extern "C" fn path_point_object_draw(this: Ptr) {
    unsafe {
        if crate::graphics::passes::Pass::PathpointObjectDraw.disabled() {
            return;
        }
        if (ffi::map_editor_is_type_enabled(
            *((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                .cast::<Ptr>(),
            PATH_POINT_OBJECT,
        ) && !(ffi::graphics_media_mode(ffi::graphics_instance())))
            && ((*((*((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                .cast::<Ptr>())
            .add(MAP_EDITOR_STATE))
            .cast::<u32>() as i32)
                != (K_IN_GAME as i32))
        {
            {
                let tmp = std::pin::pin!(Storage::<16>::new(None));
                ffi::debug_draw_add_wire_sphere(
                    ffi::debug_draw_instance(),
                    ffi::object_get_translation(this),
                    0.5f32,
                    tmp.create(|dst| {
                        (view::Components::<4>([0.0f32, 0.5f32, 0.5f32, 0.5f32])).store(dst);
                    }),
                    DELETE_ON_DRAW,
                );
            }
            {
                let range2: Ptr = this.add(PATH_POINT_OBJECT_CONNECTION_IDS);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<4>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let connection_id: i32 = *view::cursor(begin2).cast::<i32>();
                        {
                            let obj: Ptr = ffi::scene_graph_get_object_from_id(
                                *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                                connection_id,
                            );
                            {
                                let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                                ffi::debug_draw_add_line(
                                    ffi::debug_draw_instance(),
                                    ffi::object_get_translation(this),
                                    ffi::object_get_translation(obj),
                                    tmp_2.create(|dst| {
                                        (view::Components::<4>([0.0f32, 0.5f32, 0.5f32, 0.5f32]))
                                            .store(dst);
                                    }),
                                    DELETE_ON_DRAW,
                                );
                            }
                        }
                    }
                    view::advance_cursor(begin2, 4);
                }
            }
        }
    }
}

// PathPointObject::RemapReferences
pub(crate) unsafe extern "C" fn path_point_object_remap_references(this: Ptr, id_map: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(PATH_POINT_OBJECT_CONNECTION_IDS);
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
                    let connection_id: Ptr = view::cursor(begin1);
                    {
                        if {
                            let tmp = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_different(
                                tmp.create(|dst| {
                                    ffi::map_find(dst, id_map, connection_id);
                                }),
                                tmp_2.create(|dst| {
                                    ffi::map_end(dst, id_map);
                                }),
                            )
                        } {
                            *connection_id.cast::<i32>() =
                                *ffi::map_at(id_map, connection_id).cast::<i32>();
                        } else {
                            // The remapped id could belong to this, in which case it is valid
                            let mut is_this: bool = false;
                            {
                                let range3: Ptr = id_map;
                                let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3 = begin3_storage.create(|dst| {
                                    ffi::map_begin(dst, range3);
                                });
                                let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3 = end3_storage.create(|dst| {
                                    ffi::map_end(dst, range3);
                                });
                                'cycle_2: while ffi::std_different(begin3, end3) {
                                    {
                                        let iter: Ptr = ffi::rb_tree_iterator_star(begin3);
                                        {
                                            if *iter.add(PAIR_SECOND).cast::<i32>()
                                                == ffi::object_get_id(this)
                                            {
                                                is_this = true;
                                                break 'cycle_2;
                                            }
                                        }
                                    }
                                    ffi::rb_tree_iterator_next(begin3);
                                }
                            }
                            if !is_this {
                                *connection_id.cast::<i32>() = 1i32.wrapping_neg();
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 4);
            }
        }
    }
}

pub(in crate::objects) mod lifetime;
pub(crate) use lifetime::INFO as CLASS;
