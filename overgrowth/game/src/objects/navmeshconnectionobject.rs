//! Objects/navmeshconnectionobject from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: navmeshconnectionobject.cpp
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
#[path = "bindings/navmeshconnectionobject.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text, view, zero_bytes};

const OBJECT_PERMISSION_FLAGS: usize = 40;
const OBJECT_BOX: usize = 64;
const BOX_DIMS: usize = 12;
const NAVMESH_CONNECTION_OBJECT_CONNECTIONS: usize = 648;
const NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID: usize = 0;
const NAV_MESH_CONNECTION_DATA_OFFMESH_CONNECTION_ID: usize = 4;
const NAV_MESH_CONNECTION_DATA_POLY_AREA: usize = 8;
const OBJECT_SCENEGRAPH: usize = 344;
const ENTITY_DESCRIPTION_FIELDS: usize = 24;
const ENTITY_DESCRIPTION_FIELD_TYPE: usize = 0;
const OBJECT_UPDATE_LIST_ENTRY: usize = 232;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const MAP_EDITOR_STATE: usize = 0;
const OBJECT_EDITOR_VISIBLE: usize = 88;
const PAIR_SECOND: usize = 4;
const CAN_SCALE: u32 = 4u32;
const CAN_ROTATE: u32 = 1u32;
const HOTSPOT_OBJECT: u32 = 26u32;
const SAMPLE_POLYAREA_DISABLED: u32 = 11u32;
const K_CT_NAVMESH_CONNECTIONS: u32 = 6u32;
const MOVEMENT_OBJECT: u32 = 21u32;
const NAVMESH_CONNECTION_OBJECT: u32 = 40u32;
const EDF_FILE_PATH: u32 = 9u32;
const EDF_NAV_MESH_CONNECTIONS: u32 = 30u32;
const SAMPLE_POLYAREA_JUMP1: u32 = 6u32;
const SAMPLE_POLYAREA_JUMP2: u32 = 7u32;
const SAMPLE_POLYAREA_JUMP3: u32 = 8u32;
const SAMPLE_POLYAREA_JUMP4: u32 = 9u32;
const SAMPLE_POLYAREA_JUMP5: u32 = 10u32;
const K_IN_GAME: u32 = 0u32;
const DELETE_ON_DRAW: u32 = 0u32;
const WARNING: u32 = 8u32;
const DD_NO_FLAG: u32 = 0u32;
const DD_DASHED: u32 = 16u32;

// NavmeshConnectionObject::NavmeshConnectionObject
pub(crate) unsafe extern "C" fn initialize_navmesh_connection_object_navmesh_connection_object(
    this: Ptr,
) {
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

// NavmeshConnectionObject::ConnectTo
pub(crate) unsafe extern "C" fn navmesh_connection_object_connect_to(
    this: Ptr,
    other: Ptr,
    checking_other: bool,
) -> bool {
    unsafe {
        if (ffi::object_get_type(other) as i32)
            != (ffi::navmesh_connection_object_get_type(this) as i32)
        {
            false
        } else {
            if (ffi::object_get_type(other) as i32) == (HOTSPOT_OBJECT as i32) {
                ffi::object_connect_to(this, other, checking_other)
            } else {
                let ppo: Ptr = other;
                if ppo == this {
                    false
                } else {
                    let other_id: i32 = ffi::object_get_id(ppo);
                    {
                        let range4: Ptr = this.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS);
                        let begin4_storage = std::pin::pin!(Storage::<8>::new(None));
                        let begin4 = begin4_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<12>(range4).first);
                        });
                        let end4_storage = std::pin::pin!(Storage::<8>::new(None));
                        let end4 = end4_storage.create(|dst| {
                            view::set_pointer(dst, view::elements::<12>(range4).last);
                        });
                        while view::cursor(begin4) != view::cursor(end4) {
                            {
                                let connection: Ptr = view::cursor(begin4);
                                {
                                    if *connection
                                        .add(NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID)
                                        .cast::<i32>()
                                        == other_id
                                    {
                                        return false;
                                    }
                                }
                            }
                            view::advance_cursor(begin4, 12);
                        }
                    }
                    let d_storage = std::pin::pin!(Storage::<12>::new(None));
                    let d = d_storage.create(|dst| {
                        zero_bytes(dst, 12);
                    });
                    *d.add(NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID)
                        .cast::<i32>() = other_id;
                    *d.add(NAV_MESH_CONNECTION_DATA_OFFMESH_CONNECTION_ID)
                        .cast::<i32>() = 1i32.wrapping_neg();
                    *d.add(NAV_MESH_CONNECTION_DATA_POLY_AREA).cast::<u32>() =
                        SAMPLE_POLYAREA_DISABLED;
                    ffi::vector_push_back(this.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS), d);
                    if !checking_other {
                        ffi::navmesh_connection_object_connect_to(ppo, this, true);
                    }
                    true
                }
            }
        }
    }
}

// NavmeshConnectionObject::AcceptConnectionsFrom
pub(crate) unsafe extern "C" fn navmesh_connection_object_accept_connections_from(
    _this: Ptr,
    type_value: u32,
    _object: Ptr,
) -> bool {
    (type_value as i32) == (K_CT_NAVMESH_CONNECTIONS as i32)
}

// NavmeshConnectionObject::Disconnect
pub(crate) unsafe extern "C" fn navmesh_connection_object_disconnect(
    this: Ptr,
    other: Ptr,
    from_socket: bool,
    checking_other: bool,
) -> bool {
    unsafe {
        if (ffi::object_get_type(other) as i32) == (MOVEMENT_OBJECT as i32) {
            ffi::object_disconnect(this, other, from_socket, checking_other)
        } else {
            if (ffi::object_get_type(other) as i32)
                != (ffi::navmesh_connection_object_get_type(this) as i32)
            {
                false
            } else {
                let ppo: Ptr = other;
                if ppo == this {
                    false
                } else {
                    let other_id: i32 = ffi::object_get_id(ppo);
                    let iter_storage = std::pin::pin!(Storage::<8>::new(None));
                    let iter = iter_storage.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<12>(this.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS))
                                .first,
                        );
                    });
                    'cycle_1: while {
                        let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                        view::cursor(iter)
                            != view::cursor(tmp_2.create(|dst| {
                                view::set_pointer(
                                    dst,
                                    view::elements::<12>(
                                        this.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS),
                                    )
                                    .last,
                                );
                            }))
                    } {
                        {
                            if *view::cursor(iter)
                                .add(NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID)
                                .cast::<i32>()
                                == other_id
                            {
                                {
                                    let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                                    tmp_4.create(|dst| {
                                        ffi::vector_erase(
                                            dst,
                                            this.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS),
                                            tmp_3.create(|dst| {
                                                ffi::init_normal_iterator(dst, iter);
                                            }),
                                        );
                                    });
                                }
                                break 'cycle_1;
                            }
                        }
                        {
                            let tmp = std::pin::pin!(Storage::<8>::new(None));
                            tmp.create(|dst| {
                                ffi::normal_iterator_next(dst, iter, 0i32);
                            });
                        }
                    }
                    if !checking_other {
                        ffi::navmesh_connection_object_disconnect(ppo, this, from_socket, true);
                    }
                    true
                }
            }
        }
    }
}

// NavmeshConnectionObject::GetConnectionIDs
pub(crate) unsafe extern "C" fn navmesh_connection_object_get_connection_i_ds(
    this: Ptr,
    cons: Ptr,
) {
    unsafe {
        {
            let range1: Ptr = this.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<12>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<12>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let connection: Ptr = view::cursor(begin1);
                    {
                        ffi::vector_push_back_2(
                            cons,
                            connection.add(NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID),
                        );
                    }
                }
                view::advance_cursor(begin1, 12);
            }
        }
    }
}

// NavmeshConnectionObject::ResetConnectionOffMeshReference
pub(crate) unsafe extern "C" fn navmesh_connection_object_reset_connection_off_mesh_reference(
    this: Ptr,
) {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            view::set_pointer(
                dst,
                view::elements::<12>(this.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS)).first,
            );
        });
        while {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(iter)
                != view::cursor(tmp_2.create(|dst| {
                    view::set_pointer(
                        dst,
                        view::elements::<12>(this.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS)).last,
                    );
                }))
        } {
            {
                *view::cursor(iter)
                    .add(NAV_MESH_CONNECTION_DATA_OFFMESH_CONNECTION_ID)
                    .cast::<i32>() = 1i32.wrapping_neg();
                // We have to sync up the connection back to us.
                let other_obj: Ptr = ffi::scene_graph_get_object_from_id(
                    *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                    *view::cursor(iter)
                        .add(NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID)
                        .cast::<i32>(),
                );
                if !other_obj.is_null()
                    && ((ffi::object_get_type(other_obj) as i32)
                        == (NAVMESH_CONNECTION_OBJECT as i32))
                {
                    let nmco: Ptr = other_obj;
                    let other_storage = std::pin::pin!(Storage::<8>::new(None));
                    let other =
                        other_storage.put(ffi::navmesh_connection_object_get_connection_to(
                            nmco,
                            ffi::object_get_id(this),
                        ));
                    if {
                        let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                        view::cursor(other)
                            != view::cursor(tmp_3.create(|dst| {
                                view::set_pointer(
                                    dst,
                                    view::elements::<12>(
                                        nmco.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS),
                                    )
                                    .last,
                                );
                            }))
                    } {
                        *view::cursor(other)
                            .add(NAV_MESH_CONNECTION_DATA_OFFMESH_CONNECTION_ID)
                            .cast::<i32>() = 1i32.wrapping_neg();
                    }
                }
            }
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                tmp.create(|dst| {
                    ffi::normal_iterator_next(dst, iter, 0i32);
                });
            }
        }
    }
}

// NavmeshConnectionObject::ResetPolyAreaAssignment
pub(crate) unsafe extern "C" fn navmesh_connection_object_reset_poly_area_assignment(this: Ptr) {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            view::set_pointer(
                dst,
                view::elements::<12>(this.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS)).first,
            );
        });
        while {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(iter)
                != view::cursor(tmp_2.create(|dst| {
                    view::set_pointer(
                        dst,
                        view::elements::<12>(this.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS)).last,
                    );
                }))
        } {
            {
                *view::cursor(iter)
                    .add(NAV_MESH_CONNECTION_DATA_POLY_AREA)
                    .cast::<u32>() = SAMPLE_POLYAREA_DISABLED;
                // We have to sync up the connection back to us.
                let other_obj: Ptr = ffi::scene_graph_get_object_from_id(
                    *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                    *view::cursor(iter)
                        .add(NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID)
                        .cast::<i32>(),
                );
                if !other_obj.is_null()
                    && ((ffi::object_get_type(other_obj) as i32)
                        == (NAVMESH_CONNECTION_OBJECT as i32))
                {
                    let nmco: Ptr = other_obj;
                    let other_storage = std::pin::pin!(Storage::<8>::new(None));
                    let other =
                        other_storage.put(ffi::navmesh_connection_object_get_connection_to(
                            nmco,
                            ffi::object_get_id(this),
                        ));
                    if {
                        let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                        view::cursor(other)
                            != view::cursor(tmp_3.create(|dst| {
                                view::set_pointer(
                                    dst,
                                    view::elements::<12>(
                                        nmco.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS),
                                    )
                                    .last,
                                );
                            }))
                    } {
                        *view::cursor(other)
                            .add(NAV_MESH_CONNECTION_DATA_POLY_AREA)
                            .cast::<u32>() = SAMPLE_POLYAREA_DISABLED;
                    }
                }
            }
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                tmp.create(|dst| {
                    ffi::normal_iterator_next(dst, iter, 0i32);
                });
            }
        }
    }
}

// NavmeshConnectionObject::GetConnectionTo
pub(crate) unsafe extern "C" fn navmesh_connection_object_get_connection_to(
    this: Ptr,
    other_object_id: i32,
) -> Ptr {
    unsafe {
        view::elements::<12>(this.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS)).find(|entry| {
            entry
                .add(NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID)
                .cast::<i32>()
                .read()
                == other_object_id
        })
    }
}

// NavmeshConnectionObject::NotifyDeleted
pub(crate) unsafe extern "C" fn navmesh_connection_object_notify_deleted(this: Ptr, o: Ptr) {
    unsafe {
        ffi::object_notify_deleted(this, o);
        ffi::navmesh_connection_object_disconnect_2(this, o, true);
    }
}

// NavmeshConnectionObject::GetDesc
pub(crate) unsafe extern "C" fn navmesh_connection_object_get_desc(this: Ptr, desc: Ptr) {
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
        ffi::entity_description_add_nav_mesh_connnection_vec(
            desc,
            EDF_NAV_MESH_CONNECTIONS,
            this.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS),
        );
    }
}

// NavmeshConnectionObject::SetFromDesc
pub(crate) unsafe extern "C" fn navmesh_connection_object_set_from_desc(
    this: Ptr,
    desc: Ptr,
) -> bool {
    unsafe {
        let ret: bool = ffi::object_set_from_desc(this, desc);
        if ret {
            // Keeping this to maintain compatability for now. There shouldn't be any alphas running this though.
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
                                    key if key == (EDF_NAV_MESH_CONNECTIONS as i32) => {
                                        ffi::entity_description_field_read_nav_mesh_connection_data_vec(
                                        field,
                                         this.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS)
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

// NavmeshConnectionObject::Initialize
pub(crate) unsafe extern "C" fn navmesh_connection_object_initialize(this: Ptr) -> bool {
    unsafe {
        {};
        *this.add(OBJECT_UPDATE_LIST_ENTRY).cast::<i32>() =
            ffi::scene_graph_link_update_object(*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(), this);
        true
    }
}

// NavmeshConnectionObject::Update
pub(crate) unsafe extern "C" fn navmesh_connection_object_update(this: Ptr, _timestep: f32) {
    unsafe {
        // We do this in update aswell, in case we're not drawing.
        ffi::navmesh_connection_object_update_poly_areas(this);
    }
}

// NavmeshConnectionObject::UpdatePolyAreas
pub(crate) unsafe extern "C" fn navmesh_connection_object_update_poly_areas(this: Ptr) {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            view::set_pointer(
                dst,
                view::elements::<12>(this.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS)).first,
            );
        });
        while {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            view::cursor(iter)
                != view::cursor(tmp_2.create(|dst| {
                    view::set_pointer(
                        dst,
                        view::elements::<12>(this.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS)).last,
                    );
                }))
        } {
            {
                // Categorize the poly
                if (*view::cursor(iter)
                    .add(NAV_MESH_CONNECTION_DATA_POLY_AREA)
                    .cast::<u32>() as i32)
                    == (SAMPLE_POLYAREA_DISABLED as i32)
                {
                    let other: Ptr = ffi::scene_graph_get_object_from_id(
                        *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                        *view::cursor(iter)
                            .add(NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID)
                            .cast::<i32>(),
                    );
                    if !other.is_null() {
                        let dist: f32 = {
                            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                            ffi::length(tmp_3.create(|dst| {
                                view::Components::<3>::load(ffi::object_get_translation(this))
                                    .sub(view::Components::<3>::load(ffi::object_get_translation(
                                        other,
                                    )))
                                    .store(dst);
                            }))
                        };
                        if dist < 2.0f32 {
                            *view::cursor(iter)
                                .add(NAV_MESH_CONNECTION_DATA_POLY_AREA)
                                .cast::<u32>() = SAMPLE_POLYAREA_JUMP1;
                        } else {
                            if dist < 5.0f32 {
                                *view::cursor(iter)
                                    .add(NAV_MESH_CONNECTION_DATA_POLY_AREA)
                                    .cast::<u32>() = SAMPLE_POLYAREA_JUMP2;
                            } else {
                                if dist < 9.0f32 {
                                    *view::cursor(iter)
                                        .add(NAV_MESH_CONNECTION_DATA_POLY_AREA)
                                        .cast::<u32>() = SAMPLE_POLYAREA_JUMP3;
                                } else {
                                    if dist < 14.0f32 {
                                        *view::cursor(iter)
                                            .add(NAV_MESH_CONNECTION_DATA_POLY_AREA)
                                            .cast::<u32>() = SAMPLE_POLYAREA_JUMP4;
                                    } else {
                                        *view::cursor(iter)
                                            .add(NAV_MESH_CONNECTION_DATA_POLY_AREA)
                                            .cast::<u32>() = SAMPLE_POLYAREA_JUMP5;
                                    }
                                }
                            }
                        }
                    }
                }
            }
            {
                let tmp = std::pin::pin!(Storage::<8>::new(None));
                tmp.create(|dst| {
                    ffi::normal_iterator_next(dst, iter, 0i32);
                });
            }
        }
    }
}

// NavmeshConnectionObject::Draw
pub(crate) unsafe extern "C" fn navmesh_connection_object_draw(this: Ptr) {
    unsafe {
        if crate::graphics::passes::Pass::NavmeshConnectionObjectDraw.disabled() {
            return;
        }
        if (!(ffi::graphics_media_mode(ffi::graphics_instance()))
            && ((*((*((*this.add(OBJECT_SCENEGRAPH).cast::<Ptr>()).add(SCENE_GRAPH_MAP_EDITOR))
                .cast::<Ptr>())
            .add(MAP_EDITOR_STATE))
            .cast::<u32>() as i32)
                != (K_IN_GAME as i32)))
            && *this.add(OBJECT_EDITOR_VISIBLE).cast::<bool>()
        {
            {
                let tmp = std::pin::pin!(Storage::<16>::new(None));
                ffi::debug_draw_add_wire_sphere(
                    ffi::debug_draw_instance(),
                    ffi::object_get_translation(this),
                    0.5f32,
                    tmp.create(|dst| {
                        (view::Components::<4>([0.2_f32, 0.2_f32, 0.9_f32, 0.5f32])).store(dst);
                    }),
                    DELETE_ON_DRAW,
                );
            }
            // Need to do this to ensure the state is updated for rendering.
            ffi::navmesh_connection_object_update_poly_areas(this);
            let iter_storage = std::pin::pin!(Storage::<8>::new(None));
            let iter = iter_storage.create(|dst| {
                view::set_pointer(
                    dst,
                    view::elements::<12>(this.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS)).first,
                );
            });
            while {
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                view::cursor(iter)
                    != view::cursor(tmp_3.create(|dst| {
                        view::set_pointer(
                            dst,
                            view::elements::<12>(this.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS))
                                .last,
                        );
                    }))
            } {
                {
                    let obj: Ptr = ffi::scene_graph_get_object_from_id(
                        *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                        *view::cursor(iter)
                            .add(NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID)
                            .cast::<i32>(),
                    );
                    if obj == NULL {
                        loop {
                            {
                                static WARNED: crate::switch::Switch = crate::switch::Switch::new(false);
                                if !WARNED.get() && !WARNED.replace(true) {
                                    {
                                        crate::logging::Line::new(
                                            WARNING,
                                            b"__",
                                            b"navmeshconnectionobject.cpp",
                                            243,
                                        )
                                        .bytes(b"Navemesh connection object is connected to -1")
                                        .newline();
                                    }
                                }
                            }
                            if !false {
                                break;
                            }
                        }
                        return;
                    }
                    // All connections are two way right now, so we only draw in one direction.
                    if ffi::object_get_id(this) > ffi::object_get_id(obj) {
                        let color_storage = std::pin::pin!(Storage::<16>::new(None));
                        let color = color_storage.create(|dst| {
                            (view::Components::<4>([1.0f32, (0i32 as f32), (0i32 as f32), 1.0f32]))
                                .store(dst);
                        });
                        let mut dd_flag: u32 = DD_NO_FLAG;
                        if *view::cursor(iter)
                            .add(NAV_MESH_CONNECTION_DATA_OFFMESH_CONNECTION_ID)
                            .cast::<i32>()
                            == 1i32.wrapping_neg()
                        {
                            dd_flag = DD_DASHED;
                        }
                        let poly_area: u32 = *view::cursor(iter)
                            .add(NAV_MESH_CONNECTION_DATA_POLY_AREA)
                            .cast::<u32>();
                        if (poly_area as i32) == (SAMPLE_POLYAREA_JUMP1 as i32) {
                            {
                                let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                                view::Components::<4>::load(tmp_5.create(|dst| {
                                    (view::Components::<4>([
                                        (0i32 as f32),
                                        0.9_f32,
                                        (0i32 as f32),
                                        1.0f32,
                                    ]))
                                    .store(dst);
                                }))
                                .store(color);
                            }
                        } else {
                            if (poly_area as i32) == (SAMPLE_POLYAREA_JUMP2 as i32) {
                                {
                                    let tmp_6 = std::pin::pin!(Storage::<16>::new(None));
                                    view::Components::<4>::load(tmp_6.create(|dst| {
                                        (view::Components::<4>([
                                            (83_f32 / 255.0f32),
                                            1.0f32,
                                            (26_f32 / 255.0f32),
                                            1.0f32,
                                        ]))
                                        .store(dst);
                                    }))
                                    .store(color);
                                }
                            } else {
                                if (poly_area as i32) == (SAMPLE_POLYAREA_JUMP3 as i32) {
                                    {
                                        let tmp_7 = std::pin::pin!(Storage::<16>::new(None));
                                        view::Components::<4>::load(tmp_7.create(|dst| {
                                            (view::Components::<4>([
                                                (184_f32 / 255.0f32),
                                                (138_f32 / 255.0f32),
                                                ((0i32 as f32) / 255.0f32),
                                                1.0f32,
                                            ]))
                                            .store(dst);
                                        }))
                                        .store(color);
                                    }
                                } else {
                                    if (poly_area as i32) == (SAMPLE_POLYAREA_JUMP4 as i32) {
                                        {
                                            let tmp_8 = std::pin::pin!(Storage::<16>::new(None));
                                            view::Components::<4>::load(tmp_8.create(|dst| {
                                                (view::Components::<4>([
                                                    (0i32 as f32),
                                                    (61_f32 / 255.0f32),
                                                    (245_f32 / 255.0f32),
                                                    1.0f32,
                                                ]))
                                                .store(dst);
                                            }))
                                            .store(color);
                                        }
                                    } else {
                                        if (poly_area as i32) == (SAMPLE_POLYAREA_JUMP5 as i32) {
                                            {
                                                let tmp_9 =
                                                    std::pin::pin!(Storage::<16>::new(None));
                                                view::Components::<4>::load(tmp_9.create(|dst| {
                                                    (view::Components::<4>([
                                                        (102_f32 / 255.0f32),
                                                        (51_f32 / 255.0f32),
                                                        1.0f32,
                                                        1.0f32,
                                                    ]))
                                                    .store(dst);
                                                }))
                                                .store(color);
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        ffi::debug_draw_add_line(
                            ffi::debug_draw_instance(),
                            ffi::object_get_translation(this),
                            ffi::object_get_translation(obj),
                            color,
                            DELETE_ON_DRAW,
                            (&raw mut dd_flag).cast::<u8>(),
                        );
                    }
                }
                {
                    let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                    tmp_2.create(|dst| {
                        ffi::normal_iterator_next(dst, iter, 0i32);
                    });
                }
            }
        }
    }
}

// NavmeshConnectionObject::FinalizeLoadedConnections
pub(crate) unsafe extern "C" fn navmesh_connection_object_finalize_loaded_connections(this: Ptr) {
    unsafe {
        ffi::object_finalize_loaded_connections(this);
        // Remove all connections that aren't to other navmesh objects.
        {
            let mut i: u64 = 0i32 as u64;
            while i < view::elements::<12>(this.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS)).len() {
                {
                    let obj: Ptr = ffi::scene_graph_get_object_from_id(
                        *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                        *((view::elements::<12>(this.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS))
                            .get(i))
                        .add(NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID))
                        .cast::<i32>(),
                    );
                    if !obj.is_null() {
                        if (ffi::object_get_type(obj) as i32) != (NAVMESH_CONNECTION_OBJECT as i32)
                        {
                            {
                                crate::logging::Line::new(
                                    WARNING,
                                    b"__",
                                    b"navmeshconnectionobject.cpp",
                                    282,
                                )
                                .bytes(b"We have an unexpected connection between a ")
                                .c_string(ffi::c_string_from_entity_type(
                                    ffi::navmesh_connection_object_get_type(this),
                                ))
                                .bytes(b" and a ")
                                .c_string(ffi::c_string_from_entity_type(ffi::object_get_type(obj)))
                                .bytes(b" removing.")
                                .newline();
                            }
                            {
                                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                                tmp_5.create(|dst|{
                                    ffi::vector_erase(
                                        dst,
                                         this.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS),
                                         tmp_4.create(|dst|{
                                            ffi::init_normal_iterator(
                                                dst,
                                                 tmp_3.create(|dst|{
                                                    view::set_pointer(
                                                        dst,
                                                        view::cursor(
                                                            tmp_2.create(|dst|{
                                                                view::set_pointer(
                                                                    dst,
                                                                    view::elements::<12>(this.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS)).first
                                                                );
                                                            })
                                                        ).wrapping_offset(((i as i64) as isize).wrapping_mul(12))
                                                    );
                                                })
                                            );
                                        })
                                    );
                                });
                            }
                            i = i.wrapping_sub(1u64);
                        }
                    }
                }
                i = i.wrapping_add(1u64);
            }
        }
        // Make sure all connections are symmetric
        {
            let range1: Ptr = this.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<12>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<12>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let connection: Ptr = view::cursor(begin1);
                    {
                        let obj_2: Ptr = ffi::scene_graph_get_object_from_id(
                            *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>(),
                            *connection
                                .add(NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID)
                                .cast::<i32>(),
                        );
                        if !obj_2.is_null() {
                            ffi::object_connect_to_2(obj_2, this, true);
                        }
                    }
                }
                view::advance_cursor(begin1, 12);
            }
        }
    }
}

// NavmeshConnectionObject::RemapReferences
pub(crate) unsafe extern "C" fn navmesh_connection_object_remap_references(this: Ptr, id_map: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(NAVMESH_CONNECTION_OBJECT_CONNECTIONS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<12>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<12>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let connection: Ptr = view::cursor(begin1);
                    {
                        if {
                            let tmp = std::pin::pin!(Storage::<8>::new(None));
                            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                            ffi::std_different(
                                tmp.create(|dst| {
                                    ffi::map_find(
                                        dst,
                                        id_map,
                                        connection.add(NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID),
                                    );
                                }),
                                tmp_2.create(|dst| {
                                    ffi::map_end(dst, id_map);
                                }),
                            )
                        } {
                            *connection
                                .add(NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID)
                                .cast::<i32>() = *(ffi::map_at(
                                id_map,
                                connection.add(NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID),
                            ))
                            .cast::<i32>();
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
                                *connection
                                    .add(NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID)
                                    .cast::<i32>() = 1i32.wrapping_neg();
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 12);
            }
        }
    }
}

// NavmeshConnectionObject::Moved
pub(crate) unsafe extern "C" fn navmesh_connection_object_moved(this: Ptr, type_value: u32) {
    unsafe {
        ffi::object_moved(this, type_value);
        // These beomce outdated if we are modified.
        // When pasting the object, it is moved before adding it to the scenegraph
        if *this.add(OBJECT_SCENEGRAPH).cast::<Ptr>() != NULL {
            ffi::navmesh_connection_object_reset_connection_off_mesh_reference(this);
            ffi::navmesh_connection_object_reset_poly_area_assignment(this);
        }
    }
}

pub(in crate::objects) mod lifetime;
