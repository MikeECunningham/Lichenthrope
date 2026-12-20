//! Editors/actors_editor from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: actors_editor.cpp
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
#[path = "bindings/actors_editor.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text, copy_bytes, view};

const ENV_OBJECT_OFR: usize = 664;
const OBJECT_FILE_DYNAMIC: usize = 739;
const ENV_OBJECT_ADDED_TO_PHYSICS_SCENE: usize = 1076;
const SCENE_GRAPH_LEVEL: usize = 40;
const ENTITY_DESCRIPTION_CHILDREN: usize = 0;
const ENTITY_DESCRIPTION_FIELD_DATA: usize = 8;
const PAIR_SECOND: usize = 4;
const ITEM_CONNECTION_DATA_ID: usize = 0;
const NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID: usize = 0;
const SCENE_GRAPH_OBJECTS: usize = 13120;
const OBJECT_PERMISSION_FLAGS: usize = 40;
const ENTITY_DESCRIPTION_FIELDS: usize = 24;
const ENTITY_DESCRIPTION_FIELD_TYPE: usize = 0;
const CAMERA_OBJECT_CONTROLLED: usize = 648;
const LINE_SEGMENT_START: usize = 0;
const LINE_SEGMENT_END: usize = 12;
const COLLISION_HIT: usize = 0;
const COLLISION_HIT_WHAT: usize = 8;
const COLLISION_HIT_WHERE: usize = 32;
const VEC3_ENTRIES: usize = 0;
const SCENE_GRAPH_DECAL_OBJECTS: usize = 13312;
const SCENE_GRAPH_DYNAMIC_DECALS: usize = 33320;
const OBJECT_BOX: usize = 64;
const BOX_DIMS: usize = 12;
const OBJECT_FILE_GROUND_OFFSET: usize = 744;
const OBJECT_CREATED_ON_THE_FLY: usize = 225;
const GROUP_CHILDREN: usize = 648;
const PREFAB_PREFAB_PATH: usize = 676;
const CHILD_DIRECT_PTR: usize = 0;
const PREFAB_ORIGINAL_SCALE: usize = 4784;
const TYPE_ENABLE_TYPE_ENABLED: usize = 0;
const TYPE_ENABLE_UNKNOWN_TYPES_ENABLED: usize = 48;
const TYPE_ENABLE_CONFIG_POSTFIX: usize = 56;
const PAIR_SECOND_2: usize = 4;
const EDF_ENTITY_TYPE: u32 = 0u32;
const EDF_FILE_PATH: u32 = 9u32;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;
const K_ABS_PATH: u32 = 8u32;
const ENV_OBJECT: u32 = 20u32;
const ERROR: u32 = 16u32;
const WARNING: u32 = 8u32;
const EDF_ID: u32 = 8u32;
const EDF_CONNECTIONS: u32 = 12u32;
const EDF_ITEM_CONNECTIONS: u32 = 13u32;
const EDF_NAV_MESH_CONNECTIONS: u32 = 30u32;
const EDF_CONNECTIONS_FROM: u32 = 40u32;
const CAN_COPY: u32 = 32u32;
const MOVEMENT_OBJECT: u32 = 21u32;
const CAMERA_TYPE: u32 = 2u32;
const ITEM_OBJECT: u32 = 32u32;
const AMBIENT_SOUND_OBJECT: u32 = 34u32;
const PATH_POINT_OBJECT: u32 = 33u32;
const DECAL_OBJECT: u32 = 24u32;
const HOTSPOT_OBJECT: u32 = 26u32;
const GROUP: u32 = 29u32;
const PREFAB: u32 = 43u32;
const PLACEHOLDER_OBJECT: u32 = 35u32;
const LIGHT_PROBE_OBJECT: u32 = 36u32;
const REFLECTION_CAPTURE_OBJECT: u32 = 41u32;
const LIGHT_VOLUME_OBJECT: u32 = 42u32;
const DYNAMIC_LIGHT_OBJECT: u32 = 37u32;
const NAVMESH_HINT_OBJECT: u32 = 38u32;
const NAVMESH_CONNECTION_OBJECT: u32 = 40u32;
const NAVMESH_REGION_OBJECT: u32 = 39u32;
const TERRAIN_TYPE: u32 = 11u32;
const SPAWN_POINT: u32 = 23u32;
const K_EDITOR_CAMERA: u32 = 1u32;
const EDF_TRANSLATION: u32 = 2u32;
const INFO: u32 = 4u32;
const FINALIZE_LOADED_CONNECTIONS: u32 = 6u32;
const RIGGED_OBJECT: u32 = 30u32;

// Reuse the loaded document. A second open could see different mod content.
unsafe fn append_generic_entity(doc: Ptr, path: Ptr, desc_list: Ptr) {
    unsafe {
        let mut type_value: u32 = ffi::check_generic_type(doc);
        let desc_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_entity_description)));
        let desc = desc_storage.create(|dst| {
            ffi::init_entity_description(dst);
        });
        ffi::entity_description_add_entity_type(
            desc,
            EDF_ENTITY_TYPE,
            (&raw mut type_value).cast::<u8>(),
        );
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::entity_description_add_string(
                desc,
                EDF_FILE_PATH,
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, ffi::path_get_original_path(path));
                }),
            );
        }
        ffi::vector_push_back(desc_list, desc);
    }
}

// LoadDescriptionsFromXMLSection
pub(crate) unsafe extern "C" fn load_descriptions_from_xml_section(
    parent: Ptr,
    section: Ptr,
    desc_list: Ptr,
) {
    unsafe {
        let p_node: Ptr = ffi::ti_xml_node_first_child(parent, view::characters(section).first);
        if p_node.is_null() {
            return;
        }
        ffi::load_entity_description_list_from_xml(desc_list, ffi::ti_xml_node_to_element(p_node));
    }
}

// LoadSavedPrefab
pub(crate) unsafe extern "C" fn load_saved_prefab(parent: Ptr, desc_list: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::load_descriptions_from_xml_section(
                parent,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Prefab"));
                }),
                desc_list,
            );
        }
    }
}

// LoadSavedEntitiesDesc
pub(crate) unsafe extern "C" fn load_saved_entities_desc(parent: Ptr, desc_list: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::load_descriptions_from_xml_section(
                parent,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"ActorObjects"));
                }),
                desc_list,
            );
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::load_descriptions_from_xml_section(
                parent,
                tmp_2.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"EnvObjects"));
                }),
                desc_list,
            );
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::load_descriptions_from_xml_section(
                parent,
                tmp_3.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Decals"));
                }),
                desc_list,
            );
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::load_descriptions_from_xml_section(
                parent,
                tmp_4.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Hotspots"));
                }),
                desc_list,
            );
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::load_descriptions_from_xml_section(
                parent,
                tmp_5.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Groups"));
                }),
                desc_list,
            );
        }
    }
}

// ActorsEditor_AddEntity
pub(crate) unsafe extern "C" fn actors_editor_add_entity(
    scenegraph: Ptr,
    o: Ptr,
    id_remap: Ptr,
    group_addition: bool,
    level_loading: bool,
) -> bool {
    unsafe {
        if ((ffi::object_get_type(o) as i32) == (ENV_OBJECT as i32))
            && !(*((ffi::asset_ref_get(o.add(ENV_OBJECT_OFR))).add(OBJECT_FILE_DYNAMIC))
                .cast::<bool>())
        {
            *ffi::global_shadow_cache_dirty().cast::<bool>() = true;
        }
        let children_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let children = children_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        ffi::object_get_children(o, children);
        {
            let range1: Ptr = children;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                'body_1: {
                    let child: Ptr = view::cursor(begin1);
                    {
                        let mut old_id: i32 = ffi::object_get_id(*child.cast::<Ptr>());
                        if (ffi::actors_editor_add_entity(
                            scenegraph,
                            *child.cast::<Ptr>(),
                            id_remap,
                            group_addition,
                            level_loading,
                        ) as i32)
                            == (false as i32)
                        {
                            {
                                crate::logging::Line::new(ERROR, b"__", b"actors_editor.cpp", 136)
                                    .bytes(b"Failed adding child entity, removing from self")
                                    .newline();
                            }
                            ffi::object_child_lost(o, *child.cast::<Ptr>());
                            ffi::delete_object(*child.cast::<Ptr>());
                            *child.cast::<Ptr>() = NULL;
                        } else {
                            if (old_id != ffi::object_get_id(*child.cast::<Ptr>()))
                                && (id_remap == NULL)
                            {
                                {
                                    crate::logging::Line::new(
                                        WARNING,
                                        b"__",
                                        b"actors_editor.cpp",
                                        142,
                                    )
                                    .bytes(b"id_remap is NULL when adding entity with children")
                                    .newline();
                                }
                                break 'body_1;
                            }
                            if id_remap != NULL {
                                {
                                    let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
                                    let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                                    tmp_5.create(|dst| {
                                        ffi::map_insert(
                                            dst,
                                            id_remap,
                                            tmp_4.create(|dst| {
                                                ffi::init_pair(
                                                    dst,
                                                    (&raw mut old_id).cast::<u8>(),
                                                    tmp_3.put(ffi::object_get_id(
                                                        *child.cast::<Ptr>(),
                                                    )),
                                                );
                                            }),
                                        );
                                    });
                                }
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        if (ffi::object_get_type(o) as i32) == (ENV_OBJECT as i32) {
            *o.add(ENV_OBJECT_ADDED_TO_PHYSICS_SCENE).cast::<bool>() = false;
        }
        if !level_loading || (ffi::object_get_id(o) == 1i32.wrapping_neg()) {
            ffi::scene_graph_assign_id(scenegraph, o);
        }
        if ffi::scene_graph_add_object(scenegraph, o) {
            if !level_loading {
                static mut k_buf_size: i32 = 256i32;
                let msg_storage = std::pin::pin!(Storage::<256>::new(None));
                let msg = msg_storage.zeroed();
                ffi::format_string(
                    msg,
                    k_buf_size,
                    c_text(c"added_object %d"),
                    ffi::object_get_id(o),
                );
                {
                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::level_message(
                        *scenegraph.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                        tmp_6.create(|dst| {
                            ffi::init_basic_string(dst, msg);
                        }),
                    );
                }
            }
            true
        } else {
            {
                crate::logging::Line::new(ERROR, b"__", b"actors_editor.cpp", 168)
                    .bytes(b"Failed at adding entity")
                    .newline();
            }
            {
                let range2: Ptr = children;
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
                        let child_2: Ptr = view::cursor(begin2);
                        {
                            if !(*child_2.cast::<Ptr>()).is_null() {
                                ffi::object_set_parent(*child_2.cast::<Ptr>(), NULL);
                            }
                        }
                    }
                    view::advance_cursor(begin2, 8);
                }
            }
            false
        }
    }
}

// GetFlattenedDescList
pub(crate) unsafe extern "C" fn get_flattened_desc_list(desc_list: Ptr, flat_desc_list: Ptr) {
    unsafe {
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
                    let desc_index: Ptr = view::cursor(begin1);
                    {
                        let mut desc: Ptr = desc_index;
                        ffi::vector_push_back_2(flat_desc_list, (&raw mut desc).cast::<u8>());
                        ffi::get_flattened_desc_list(
                            desc.add(ENTITY_DESCRIPTION_CHILDREN),
                            flat_desc_list,
                        );
                    }
                }
                view::advance_cursor(begin1, 48);
            }
        }
    }
}

// LocalizeIDs
pub(crate) unsafe extern "C" fn localize_i_ds(desc_list: Ptr, keep_external_connections: bool) {
    unsafe {
        let flat_desc_list_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let flat_desc_list = flat_desc_list_storage.create(|dst| {
            ffi::init_vector_2(dst);
        });
        ffi::get_flattened_desc_list(desc_list, flat_desc_list);
        let scene_ids_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
        let scene_ids = scene_ids_storage.create(|dst| {
            ffi::init_map(dst);
        });
        {
            let range1: Ptr = flat_desc_list;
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
                    let desc: Ptr = *view::cursor(begin1).cast::<Ptr>();
                    {
                        let edf: Ptr = ffi::entity_description_get_field(desc, EDF_ID);
                        if !edf.is_null() {
                            let mut id: i32 = 0i32;
                            ffi::memread(
                                (&raw mut id).cast::<u8>(),
                                4u64,
                                1i32 as u64,
                                edf.add(ENTITY_DESCRIPTION_FIELD_DATA),
                            );
                            let mut new_id: i32 = ffi::map_size(scene_ids) as i32;
                            {
                                let tmp = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                                tmp_2.create(|dst| {
                                    ffi::map_insert(
                                        dst,
                                        scene_ids,
                                        tmp.create(|dst| {
                                            ffi::init_pair_2(
                                                dst,
                                                (&raw mut id).cast::<u8>(),
                                                (&raw mut new_id).cast::<u8>(),
                                            );
                                        }),
                                    );
                                });
                            }
                            ffi::vector_clear(edf.add(ENTITY_DESCRIPTION_FIELD_DATA));
                            ffi::entity_description_field_write_int(edf, new_id);
                        } else {
                            {
                                crate::logging::Line::new(
                                    WARNING,
                                    b"__",
                                    b"actors_editor.cpp",
                                    205,
                                )
                                .bytes(b"Entity has no ID when trying to localize")
                                .newline();
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        // TODO: do this in O(n) instead of O(n^2)
        {
            let range1_2: Ptr = flat_desc_list;
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let desc_2: Ptr = *view::cursor(begin1_2).cast::<Ptr>();
                    {
                        let mut edf_2: Ptr =
                            ffi::entity_description_get_field(desc_2, EDF_CONNECTIONS);
                        if !edf_2.is_null() {
                            let connections_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
                            let connections = connections_storage.create(|dst| {
                                ffi::init_vector_3(dst);
                            });
                            let write_connections_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
                            let write_connections = write_connections_storage.create(|dst| {
                                ffi::init_vector_3(dst);
                            });
                            ffi::entity_description_field_read_int_vec(edf_2, connections);
                            {
                                let range3: Ptr = connections;
                                let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3 = begin3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(range3).first);
                                });
                                let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3 = end3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(range3).last);
                                });
                                while view::cursor(begin3) != view::cursor(end3) {
                                    {
                                        let mut id_2: i32 = *view::cursor(begin3).cast::<i32>();
                                        {
                                            let iter_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let iter = iter_storage.create(|dst| {
                                                ffi::map_find(
                                                    dst,
                                                    scene_ids,
                                                    (&raw mut id_2).cast::<u8>(),
                                                );
                                            });
                                            if {
                                                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                                                ffi::std_different(
                                                    iter,
                                                    tmp_4.create(|dst| {
                                                        ffi::map_end(dst, scene_ids);
                                                    }),
                                                )
                                            } {
                                                id_2 = *ffi::rb_tree_iterator_get(iter)
                                                    .add(PAIR_SECOND)
                                                    .cast::<i32>();
                                                ffi::vector_push_back_3(
                                                    write_connections,
                                                    (&raw mut id_2).cast::<u8>(),
                                                );
                                            } else {
                                                if keep_external_connections {
                                                    ffi::vector_push_back_3(
                                                        write_connections,
                                                        (&raw mut id_2).cast::<u8>(),
                                                    );
                                                }
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3, 4);
                                }
                            }
                            ffi::vector_clear(edf_2.add(ENTITY_DESCRIPTION_FIELD_DATA));
                            ffi::entity_description_field_write_int_vec(edf_2, write_connections);
                        }
                        edf_2 = ffi::entity_description_get_field(desc_2, EDF_ITEM_CONNECTIONS);
                        if !edf_2.is_null() {
                            let connections_2_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
                            let connections_2 = connections_2_storage.create(|dst| {
                                ffi::init_vector_4(dst);
                            });
                            let write_connections_2_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
                            let write_connections_2 = write_connections_2_storage.create(|dst| {
                                ffi::init_vector_4(dst);
                            });
                            ffi::entity_description_field_read_item_connection_data_vec(
                                edf_2,
                                connections_2,
                            );
                            {
                                let range3_2: Ptr = connections_2;
                                let begin3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3_2 = begin3_2_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<48>(range3_2).first);
                                });
                                let end3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3_2 = end3_2_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<48>(range3_2).last);
                                });
                                while view::cursor(begin3_2) != view::cursor(end3_2) {
                                    {
                                        let item_connection_data_storage =
                                            std::pin::pin!(Storage::<48>::new(Some(
                                                ffi::drop_item_connection_data
                                            ),));
                                        let item_connection_data = item_connection_data_storage
                                            .create(|dst| {
                                                ffi::init_item_connection_data(
                                                    dst,
                                                    view::cursor(begin3_2),
                                                );
                                            });
                                        {
                                            let iter_2_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let iter_2 = iter_2_storage.create(|dst| {
                                                ffi::map_find(
                                                    dst,
                                                    scene_ids,
                                                    item_connection_data
                                                        .add(ITEM_CONNECTION_DATA_ID),
                                                );
                                            });
                                            if {
                                                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                                                ffi::std_different(
                                                    iter_2,
                                                    tmp_5.create(|dst| {
                                                        ffi::map_end(dst, scene_ids);
                                                    }),
                                                )
                                            } {
                                                *item_connection_data
                                                    .add(ITEM_CONNECTION_DATA_ID)
                                                    .cast::<i32>() =
                                                    *ffi::rb_tree_iterator_get(iter_2)
                                                        .add(PAIR_SECOND)
                                                        .cast::<i32>();
                                                ffi::vector_push_back_4(
                                                    write_connections_2,
                                                    item_connection_data,
                                                );
                                            } else {
                                                if keep_external_connections {
                                                    ffi::vector_push_back_4(
                                                        write_connections_2,
                                                        item_connection_data,
                                                    );
                                                }
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3_2, 48);
                                }
                            }
                            ffi::vector_clear(edf_2.add(ENTITY_DESCRIPTION_FIELD_DATA));
                            ffi::entity_description_field_write_item_connection_data_vec(
                                edf_2,
                                write_connections_2,
                            );
                        }
                        edf_2 = ffi::entity_description_get_field(desc_2, EDF_NAV_MESH_CONNECTIONS);
                        if !edf_2.is_null() {
                            let connections_3_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
                            let connections_3 = connections_3_storage.create(|dst| {
                                ffi::init_vector_5(dst);
                            });
                            let write_connections_3_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
                            let write_connections_3 = write_connections_3_storage.create(|dst| {
                                ffi::init_vector_5(dst);
                            });
                            ffi::entity_description_field_read_nav_mesh_connection_data_vec(
                                edf_2,
                                connections_3,
                            );
                            {
                                let range3_3: Ptr = connections_3;
                                let begin3_3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3_3 = begin3_3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<12>(range3_3).first);
                                });
                                let end3_3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3_3 = end3_3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<12>(range3_3).last);
                                });
                                while view::cursor(begin3_3) != view::cursor(end3_3) {
                                    {
                                        let nav_mesh_connection_data_storage =
                                            std::pin::pin!(Storage::<12>::new(None));
                                        let nav_mesh_connection_data =
                                            nav_mesh_connection_data_storage.create(|dst| {
                                                copy_bytes(view::cursor(begin3_3), dst, 12);
                                            });
                                        {
                                            let iter_3_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let iter_3 = iter_3_storage.create(|dst| {
                                                ffi::map_find(
                                                    dst,
                                                    scene_ids,
                                                    nav_mesh_connection_data.add(
                                                        NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID,
                                                    ),
                                                );
                                            });
                                            if {
                                                let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                                                ffi::std_different(
                                                    iter_3,
                                                    tmp_6.create(|dst| {
                                                        ffi::map_end(dst, scene_ids);
                                                    }),
                                                )
                                            } {
                                                *nav_mesh_connection_data
                                                    .add(NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID)
                                                    .cast::<i32>() =
                                                    *ffi::rb_tree_iterator_get(iter_3)
                                                        .add(PAIR_SECOND)
                                                        .cast::<i32>();
                                                ffi::vector_push_back_5(
                                                    write_connections_3,
                                                    nav_mesh_connection_data,
                                                );
                                            } else {
                                                if keep_external_connections {
                                                    ffi::vector_push_back_5(
                                                        write_connections_3,
                                                        nav_mesh_connection_data,
                                                    );
                                                }
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3_3, 12);
                                }
                            }
                            ffi::vector_clear(edf_2.add(ENTITY_DESCRIPTION_FIELD_DATA));
                            ffi::entity_description_field_write_nav_mesh_connection_data_vec(
                                edf_2,
                                write_connections_3,
                            );
                        }
                        edf_2 = ffi::entity_description_get_field(desc_2, EDF_CONNECTIONS_FROM);
                        if !edf_2.is_null() {
                            let connections_4_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
                            let connections_4 = connections_4_storage.create(|dst| {
                                ffi::init_vector_3(dst);
                            });
                            let write_connections_4_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
                            let write_connections_4 = write_connections_4_storage.create(|dst| {
                                ffi::init_vector_3(dst);
                            });
                            ffi::entity_description_field_read_int_vec(edf_2, connections_4);
                            {
                                let range3_4: Ptr = connections_4;
                                let begin3_4_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3_4 = begin3_4_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(range3_4).first);
                                });
                                let end3_4_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3_4 = end3_4_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(range3_4).last);
                                });
                                while view::cursor(begin3_4) != view::cursor(end3_4) {
                                    {
                                        let mut id_3: i32 = *view::cursor(begin3_4).cast::<i32>();
                                        {
                                            let iter_4_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let iter_4 = iter_4_storage.create(|dst| {
                                                ffi::map_find(
                                                    dst,
                                                    scene_ids,
                                                    (&raw mut id_3).cast::<u8>(),
                                                );
                                            });
                                            if {
                                                let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                                                ffi::std_different(
                                                    iter_4,
                                                    tmp_7.create(|dst| {
                                                        ffi::map_end(dst, scene_ids);
                                                    }),
                                                )
                                            } {
                                                id_3 = *ffi::rb_tree_iterator_get(iter_4)
                                                    .add(PAIR_SECOND)
                                                    .cast::<i32>();
                                                ffi::vector_push_back_3(
                                                    write_connections_4,
                                                    (&raw mut id_3).cast::<u8>(),
                                                );
                                            } else {
                                                if keep_external_connections {
                                                    ffi::vector_push_back_3(
                                                        write_connections_4,
                                                        (&raw mut id_3).cast::<u8>(),
                                                    );
                                                }
                                            }
                                        }
                                    }
                                    view::advance_cursor(begin3_4, 4);
                                }
                            }
                            ffi::vector_clear(edf_2.add(ENTITY_DESCRIPTION_FIELD_DATA));
                            ffi::entity_description_field_write_int_vec(edf_2, write_connections_4);
                        }
                    }
                }
                view::advance_cursor(begin1_2, 8);
            }
        }
    }
}

// ActorsEditor_CopySelectedEntities
pub(crate) unsafe extern "C" fn actors_editor_copy_selected_entities(
    scenegraph: Ptr,
    desc_list: Ptr,
) {
    unsafe {
        ffi::vector_clear_2(desc_list);
        // Add non-grouped objects to copy list
        {
            let range1: Ptr = scenegraph.add(SCENE_GRAPH_OBJECTS);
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
                        if (ffi::object_selected(obj) != 0u32)
                            && ((*obj.add(OBJECT_PERMISSION_FLAGS).cast::<i32>()
                                & (CAN_COPY as i32))
                                != 0i32)
                        {
                            ffi::vector_resize(
                                desc_list,
                                (view::elements::<48>(desc_list).len()).wrapping_add(1i32 as u64),
                            );
                            ffi::object_get_desc(obj, view::elements::<48>(desc_list).back());
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
    }
}

// GetTypeFromDesc
pub(crate) unsafe extern "C" fn get_type_from_desc(desc: Ptr) -> u32 {
    unsafe {
        let mut type_value: u32 = 0u32;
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
            'cycle_1: while view::cursor(begin1) != view::cursor(end1) {
                {
                    let field: Ptr = view::cursor(begin1);
                    {
                        if *field.add(ENTITY_DESCRIPTION_FIELD_TYPE).cast::<i32>()
                            == (EDF_ENTITY_TYPE as i32)
                        {
                            ffi::memread(
                                (&raw mut type_value).cast::<u8>(),
                                4u64,
                                1i32 as u64,
                                field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                            );
                            break 'cycle_1;
                        }
                    }
                }
                view::advance_cursor(begin1, 32);
            }
        }
        type_value
    }
}

// CreateObjectFromDesc
pub(crate) unsafe extern "C" fn create_object_from_desc(desc: Ptr) -> Ptr {
    unsafe {
        let _p301 = crate::graphics::frame_timers::zone(c"CreateObjectFromDesc");
        let type_value: u32 = ffi::get_type_from_desc(desc);
        let mut obj: Ptr = NULL;
        {
            match type_value as i32 {
                key if key == (MOVEMENT_OBJECT as i32) => {
                    obj = ffi::new_movement_object();
                }
                key if key == (CAMERA_TYPE as i32) => {
                    obj = ffi::new_editor_camera_object();
                    *obj.add(CAMERA_OBJECT_CONTROLLED).cast::<bool>() = true;
                    ffi::camera_set_camera_object(ffi::active_cameras_get(), obj);
                    ffi::camera_set_flags(ffi::active_cameras_get(), K_EDITOR_CAMERA as i32);
                }
                key if key == (ITEM_OBJECT as i32) => {
                    obj = ffi::new_item_object();
                }
                key if key == (AMBIENT_SOUND_OBJECT as i32) => {
                    obj = ffi::new_ambient_sound_object();
                }
                key if key == (PATH_POINT_OBJECT as i32) => {
                    obj = ffi::new_path_point_object();
                }
                key if key == (ENV_OBJECT as i32) => {
                    obj = ffi::new_env_object();
                }
                key if key == (DECAL_OBJECT as i32) => {
                    obj = ffi::new_decal_object();
                }
                key if key == (HOTSPOT_OBJECT as i32) => {
                    obj = ffi::new_hotspot();
                }
                key if key == (GROUP as i32) => {
                    obj = ffi::new_group();
                }
                key if key == (PREFAB as i32) => {
                    obj = ffi::new_prefab();
                }
                key if key == (PLACEHOLDER_OBJECT as i32) => {
                    obj = ffi::new_placeholder_object();
                }
                key if key == (LIGHT_PROBE_OBJECT as i32) => {
                    obj = ffi::new_light_probe_object();
                }
                key if key == (REFLECTION_CAPTURE_OBJECT as i32) => {
                    obj = ffi::new_reflection_capture_object();
                }
                key if key == (LIGHT_VOLUME_OBJECT as i32) => {
                    obj = ffi::new_light_volume_object();
                }
                key if key == (DYNAMIC_LIGHT_OBJECT as i32) => {
                    obj = ffi::new_dynamic_light_object();
                }
                key if key == (NAVMESH_HINT_OBJECT as i32) => {
                    obj = ffi::new_navmesh_hint_object();
                }
                key if key == (NAVMESH_CONNECTION_OBJECT as i32) => {
                    obj = ffi::new_navmesh_connection_object();
                }
                key if key == (NAVMESH_REGION_OBJECT as i32) => {
                    obj = ffi::new_navmesh_region_object();
                }
                key if key == (TERRAIN_TYPE as i32) || key == (SPAWN_POINT as i32) => {}
                _ => {
                    ffi::fatal_error(
                        c_text(c"Error"),
                        c_text(
                            c"ActorsEditor::CreateObjectFromDesc does not support this object type",
                        ),
                    );
                }
            }
        }
        if !obj.is_null() {
            if (false as i32) == (ffi::object_set_from_desc(obj, desc) as i32) {
                ffi::delete_object(obj);
                obj = NULL;
            }
        }
        obj
    }
}

// ActorsEditor_AddEntitiesAtMouse
pub(crate) unsafe extern "C" fn actors_editor_add_entities_at_mouse(
    output: Ptr,
    source: Ptr,
    scenegraph: Ptr,
    desc_list: Ptr,
    mut mouseray: crate::view::LineSegment,
    in_new_prefab: bool,
) -> Ptr {
    let mouseray = (&raw mut mouseray).cast::<u8>();
    unsafe {
        if view::elements::<48>(desc_list).is_empty() {
            ffi::init_vector(output);
            return output;
        }
        let c_storage = std::pin::pin!(Storage::<48>::new(None));
        let c = c_storage.create(|dst| {
            ffi::scene_graph_line_check_collidable(
                dst,
                scenegraph,
                mouseray.add(LINE_SEGMENT_START),
                mouseray.add(LINE_SEGMENT_END),
                NULL,
            );
        });
        let spawn_pos_storage = std::pin::pin!(Storage::<12>::new(None));
        let spawn_pos = {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            spawn_pos_storage.create(|dst| {
                view::Components::<3>::load(mouseray.add(LINE_SEGMENT_START))
                    .add(view::Components::<3>::load(tmp_3.create(|dst| {
                        ffi::star(
                            dst,
                            tmp_2.create(|dst| {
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
                            }),
                            10.0f32,
                        );
                    })))
                    .store(dst);
            })
        };
        if *c.add(COLLISION_HIT).cast::<bool>()
            && (*c.add(COLLISION_HIT_WHAT).cast::<Ptr>() != NULL)
        {
            view::Components::<3>::load(c.add(COLLISION_HIT_WHERE)).store(spawn_pos);
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
            ffi::actors_editor_add_entities_at_position(
                output,
                source,
                scenegraph,
                desc_list,
                tmp_4.create(|dst| {
                    copy_bytes(spawn_pos, dst, 12);
                }),
                in_new_prefab,
            );
            output
        }
    }
}

// ActorsEditor_AddEntitiesAtPosition
pub(crate) unsafe extern "C" fn actors_editor_add_entities_at_position(
    output: Ptr,
    source: Ptr,
    scenegraph: Ptr,
    desc_list: Ptr,
    mut spawn_pos: crate::view::Components<3>,
    in_new_prefab: bool,
    hostid: i32,
) -> Ptr {
    let spawn_pos = (&raw mut spawn_pos).cast::<u8>();
    unsafe {
        let online: Ptr = ffi::online_instance();
        // (Overgrowth Online: a builder makes it here, and the edit sync sends it to the host)
        if ffi::online_is_client(online) && !ffi::online_may_use_editor(online) {
            if hostid == 0i32 {
                let path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let path = path_storage.create(|dst| {
                    ffi::init_basic_string_2(dst);
                });
                // This is backwards, but when we paste, source will be "", which means that we rely on desc_list for the path
                // we therefor have to figure out the path, and deserialize it like this.
                let mut found: bool = false;
                {
                    let mut i: u32 = 0i32 as u32;
                    while ((i as u64) < view::elements::<48>(desc_list).len()) && !found {
                        {
                            {
                                let mut j: u32 = 0i32 as u32;
                                while ((j as u64)
                                    < view::elements::<32>(
                                        (view::elements::<48>(desc_list).get(i as u64))
                                            .add(ENTITY_DESCRIPTION_FIELDS),
                                    )
                                    .len())
                                    && !found
                                {
                                    {
                                        if *((view::elements::<32>(
                                            (view::elements::<48>(desc_list).get(i as u64))
                                                .add(ENTITY_DESCRIPTION_FIELDS),
                                        )
                                        .get(j as u64))
                                        .add(ENTITY_DESCRIPTION_FIELD_TYPE))
                                        .cast::<i32>()
                                            == (EDF_FILE_PATH as i32)
                                        {
                                            ffi::entity_description_field_read_string(
                                                view::elements::<32>(
                                                    (view::elements::<48>(desc_list).get(i as u64))
                                                        .add(ENTITY_DESCRIPTION_FIELDS),
                                                )
                                                .get(j as u64),
                                                path,
                                            );
                                            found = true;
                                        }
                                    }
                                    j = j.wrapping_add(1u32);
                                }
                            }
                        }
                        i = i.wrapping_add(1u32);
                    }
                }
                {
                    let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
                    ffi::online_send(
                        online,
                        tmp.create(|dst| {
                            ffi::init_basic_string_3(dst, path);
                        }),
                        tmp_2.create(|dst| {
                            copy_bytes(spawn_pos, dst, 12);
                        }),
                        0i32,
                    );
                }
                ffi::init_vector(output);
                return output;
            }
        }
        if view::elements::<48>(desc_list).is_empty() {
            ffi::init_vector(output);
            return output;
        }
        // Get bounding box of the centers of all entities
        let mut center_set: bool = false;
        let desc_min_storage = std::pin::pin!(Storage::<12>::new(None));
        let desc_min = desc_min_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let desc_max_storage = std::pin::pin!(Storage::<12>::new(None));
        let desc_max = desc_max_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let vec_storage = std::pin::pin!(Storage::<12>::new(None));
        let vec = vec_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        {
            let mut i_2: u32 = 0i32 as u32;
            while (i_2 as u64) < view::elements::<48>(desc_list).len() {
                {
                    let edf: Ptr = ffi::entity_description_get_field_2(
                        view::elements::<48>(desc_list).get(0i32 as u64),
                        EDF_TRANSLATION,
                    );
                    if !edf.is_null() {
                        ffi::memread(
                            vec.add(VEC3_ENTRIES),
                            4u64,
                            3i32 as u64,
                            edf.add(ENTITY_DESCRIPTION_FIELD_DATA),
                        );
                        if !center_set {
                            view::Components::<3>::load(vec).store(desc_min);
                            view::Components::<3>::load(vec).store(desc_max);
                            center_set = true;
                        } else {
                            {
                                let mut j_2: u32 = 0i32 as u32;
                                while j_2 < (3i32 as u32) {
                                    {
                                        *(desc_min.wrapping_offset(
                                            ((j_2 as i32) as isize).wrapping_mul(4),
                                        ))
                                        .cast::<f32>() = crate::math::scalar::minimum::<f32>(
                                            (desc_min.wrapping_offset(
                                                ((j_2 as i32) as isize).wrapping_mul(4),
                                            ))
                                            .cast::<f32>()
                                            .read(),
                                            (vec.wrapping_offset(
                                                ((j_2 as i32) as isize).wrapping_mul(4),
                                            ))
                                            .cast::<f32>()
                                            .read(),
                                        );
                                        *(desc_max.wrapping_offset(
                                            ((j_2 as i32) as isize).wrapping_mul(4),
                                        ))
                                        .cast::<f32>() = crate::math::scalar::maximum::<f32>(
                                            (desc_max.wrapping_offset(
                                                ((j_2 as i32) as isize).wrapping_mul(4),
                                            ))
                                            .cast::<f32>()
                                            .read(),
                                            (vec.wrapping_offset(
                                                ((j_2 as i32) as isize).wrapping_mul(4),
                                            ))
                                            .cast::<f32>()
                                            .read(),
                                        );
                                    }
                                    j_2 = j_2.wrapping_add(1u32);
                                }
                            }
                        }
                    }
                }
                i_2 = i_2.wrapping_add(1u32);
            }
        }
        // Get midpoint of centers bounding box
        let copied_center_storage = std::pin::pin!(Storage::<12>::new(None));
        let copied_center = {
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            copied_center_storage.create(|dst| {
                ffi::star(
                    dst,
                    tmp_3.create(|dst| {
                        view::Components::<3>::load(desc_min)
                            .add(view::Components::<3>::load(desc_max))
                            .store(dst);
                    }),
                    0.5f32,
                );
            })
        };
        let id_remap_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
        let id_remap = id_remap_storage.create(|dst| {
            ffi::init_map(dst);
        });
        let new_objects_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let new_objects = new_objects_storage.create(|dst| {
            ffi::init_vector(dst);
        });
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
                    let i_3: Ptr = view::cursor(begin1);
                    {
                        if (ffi::get_type_from_desc(i_3) as i32) == (DECAL_OBJECT as i32) {
                            // Check we are not exceeding max decal limit
                            if (view::elements::<8>(scenegraph.add(SCENE_GRAPH_DECAL_OBJECTS))
                                .len())
                            .wrapping_sub(ffi::deque_size(
                                scenegraph.add(SCENE_GRAPH_DYNAMIC_DECALS),
                            )) >= (19000u32 as u64)
                            {
                                ffi::display_error(
                                    c_text(c"Warning"),
                                    c_text(c"Static decal limit exceeded, cannot add new one!"),
                                );
                                ffi::init_vector_6(output, new_objects);
                                return output;
                            }
                        }
                        let mut new_entity: Ptr = ffi::create_object_from_desc(i_3);
                        if !new_entity.is_null() {
                            let offset_storage = std::pin::pin!(Storage::<12>::new(None));
                            let offset = offset_storage.create(|dst| {
                                view::Components::<3>::load(ffi::object_get_translation(
                                    new_entity,
                                ))
                                .sub(view::Components::<3>::load(copied_center))
                                .store(dst);
                            });
                            let pos_storage = std::pin::pin!(Storage::<12>::new(None));
                            let pos = pos_storage.create(|dst| {
                                copy_bytes(spawn_pos, dst, 12);
                            });
                            {
                                let target = pos;
                                view::Components::<3>::load(target)
                                    .add(view::Components::<3>::load(offset))
                                    .store(target)
                            };
                            if ffi::object_is_group_derived(new_entity) {
                                let group: Ptr = new_entity;
                                // generate the relative positioning data before moving group object.
                                ffi::group_init_rel_mats(group);
                            }
                            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                            let dims: Ptr = tmp_4.create(|dst| {
                                ({
                                    let v = view::Components::<3>::load(
                                        new_entity.add(OBJECT_BOX).add(BOX_DIMS),
                                    )
                                    .0;
                                    view::Components::<4>([v[0], v[1], v[2], 1.0])
                                })
                                .store(dst);
                            });
                            // The following compensation will instead occur on the full prefab, it's to offset up from the
                            // collision point.
                            if (in_new_prefab as i32) == (false as i32) {
                                {
                                    crate::logging::Line::new(
                                        INFO,
                                        b"__",
                                        b"actors_editor.cpp",
                                        473,
                                    )
                                    .bytes(b"New entity box: ")
                                    .vector(b"vec4(", (dims).cast::<[f32; 4]>().read())
                                    .newline();
                                }
                                if (ffi::object_get_type(new_entity) as i32)
                                    == (MOVEMENT_OBJECT as i32)
                                {
                                    {
                                        let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                                        {
                                            let target = pos;
                                            view::Components::<3>::load(target)
                                                .add(view::Components::<3>::load(tmp_6.create(
                                                    |dst| {
                                                        (view::Components::<3>([
                                                            0.0f32, 1.0f32, 0.0f32,
                                                        ]))
                                                        .store(dst);
                                                    },
                                                )))
                                                .store(target)
                                        };
                                    }
                                }
                                if (ffi::object_get_type(new_entity) as i32) == (ITEM_OBJECT as i32)
                                {
                                    {
                                        let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
                                        {
                                            let target = pos;
                                            view::Components::<3>::load(target)
                                                .add(view::Components::<3>::load(tmp_7.create(
                                                    |dst| {
                                                        (view::Components::<3>([
                                                            0.0f32,
                                                            ((*(dims.wrapping_offset(
                                                                (1i32 as isize).wrapping_mul(4),
                                                            ))
                                                            .cast::<f32>()
                                                                * 0.5f32)
                                                                + 0.1_f32),
                                                            0.0f32,
                                                        ]))
                                                        .store(dst);
                                                    },
                                                )))
                                                .store(target)
                                        };
                                    }
                                }
                                if (ffi::object_get_type(new_entity) as i32) == (ENV_OBJECT as i32)
                                {
                                    {
                                        let place =
                                            pos.wrapping_offset((1i32 as isize).wrapping_mul(4));
                                        *place.cast::<f32>() = *place.cast::<f32>()
                                            + (*(dims
                                                .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                            .cast::<f32>()
                                                * *((ffi::asset_ref_get(
                                                    new_entity.add(ENV_OBJECT_OFR),
                                                ))
                                                .add(OBJECT_FILE_GROUND_OFFSET))
                                                .cast::<f32>());
                                    };
                                }
                            }
                            ffi::object_set_translation(new_entity, pos);
                            if ffi::object_is_group_derived(new_entity) {
                                let group_2: Ptr = new_entity;
                                ffi::group_propagate_transforms_down(group_2, true);
                            }
                            let mut old_id: i32 = ffi::object_get_id(new_entity);
                            if ffi::actors_editor_add_entity_2(
                                scenegraph, new_entity, id_remap, false,
                            ) {
                                ffi::vector_push_back_6(
                                    new_objects,
                                    (&raw mut new_entity).cast::<u8>(),
                                );
                                *(ffi::map_at(id_remap, (&raw mut old_id).cast::<u8>()))
                                    .cast::<i32>() = ffi::object_get_id(new_entity);
                                // Send of a package if host and in an active mp session
                                if ffi::online_is_active(online) {
                                    *new_entity.add(OBJECT_CREATED_ON_THE_FLY).cast::<bool>() =
                                        true;
                                    if ffi::online_is_hosting(online) {
                                    } else {
                                        // this is hacky, checking if hostid is 0, but there is no other option atm.
                                        // if it's zero, then this function was called with no id supplied, meaning there is no corresponding object
                                        // on host, which means we are problably looking at a decal or something not gameplay related.
                                        if hostid != 0i32 {
                                            ffi::online_register_host_object_id(
                                                online,
                                                hostid,
                                                ffi::object_get_id(new_entity),
                                            );
                                        }
                                    }
                                }
                            } else {
                                {
                                    crate::logging::Line::new(
                                        ERROR,
                                        b"__",
                                        b"actors_editor.cpp",
                                        510,
                                    )
                                    .bytes(b"Failed at adding constructed entity")
                                    .newline();
                                }
                                ffi::delete_object(new_entity);
                            }
                        } else {
                            {
                                crate::logging::Line::new(ERROR, b"__", b"actors_editor.cpp", 514)
                                    .bytes(b"Failed at constructing requested entity for spawn.")
                                    .newline();
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 48);
            }
        }
        {
            let range1_2: Ptr = new_objects;
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let new_object: Ptr = view::cursor(begin1_2);
                    {
                        {
                            let tmp_10 = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
                            ffi::object_remap_references(
                                *new_object.cast::<Ptr>(),
                                tmp_10.create(|dst| {
                                    ffi::init_map_2(dst, id_remap);
                                }),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1_2, 8);
            }
        }
        {
            let range1_3: Ptr = new_objects;
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_3).first);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_3).last);
            });
            while view::cursor(begin1_3) != view::cursor(end1_3) {
                {
                    let new_object_2: Ptr = view::cursor(begin1_3);
                    {
                        ffi::object_receive_object_message(
                            *new_object_2.cast::<Ptr>(),
                            FINALIZE_LOADED_CONNECTIONS,
                        );
                    }
                }
                view::advance_cursor(begin1_3, 8);
            }
        }
        if in_new_prefab {
            let mut prefab: Ptr = ffi::new_prefab();
            if ffi::actors_editor_add_entity_3(scenegraph, prefab) {
                ffi::vector_resize_2(
                    prefab.add(GROUP_CHILDREN),
                    view::elements::<8>(new_objects).len(),
                );
                ffi::path_assign(prefab.add(PREFAB_PREFAB_PATH), source);
                {
                    let mut i_4: u64 = 0i32 as u64;
                    let len: u64 = view::elements::<8>(new_objects).len();
                    while i_4 < len {
                        {
                            *((view::elements::<48>(prefab.add(GROUP_CHILDREN)).get(i_4))
                                .add(CHILD_DIRECT_PTR))
                            .cast::<Ptr>() =
                                *(view::elements::<8>(new_objects).get(i_4)).cast::<Ptr>();
                        }
                        i_4 = i_4.wrapping_add(1u64);
                    }
                }
                {
                    let mut i_5: u64 = 0i32 as u64;
                    let len_2: u64 = view::elements::<8>(new_objects).len();
                    while i_5 < len_2 {
                        {
                            ffi::object_set_parent(
                                *((view::elements::<48>(prefab.add(GROUP_CHILDREN)).get(i_5))
                                    .add(CHILD_DIRECT_PTR))
                                .cast::<Ptr>(),
                                prefab,
                            );
                        }
                        i_5 = i_5.wrapping_add(1u64);
                    }
                }
                ffi::prefab_init_shape(prefab);
                ffi::group_init_rel_mats(prefab);
                let pos_2_storage = std::pin::pin!(Storage::<12>::new(None));
                let pos_2 = pos_2_storage.create(|dst| {
                    copy_bytes(ffi::object_get_translation(prefab), dst, 12);
                });
                {
                    let tmp_11 = std::pin::pin!(Storage::<12>::new(None));
                    {
                        let target = pos_2;
                        view::Components::<3>::load(target)
                            .add(view::Components::<3>::load(tmp_11.create(|dst| {
                                (view::Components::<3>([
                                    0.0f32,
                                    ((*(prefab
                                        .add(OBJECT_BOX)
                                        .add(BOX_DIMS)
                                        .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                                    .cast::<f32>()
                                        * 0.5f32)
                                        + 0.1_f32),
                                    0.0f32,
                                ]))
                                .store(dst);
                            })))
                            .store(target)
                    };
                }
                ffi::object_set_translation(prefab, pos_2);
                ffi::group_propagate_transforms_down(prefab, true);
            } else {
                {
                    crate::logging::Line::new(ERROR, b"__", b"actors_editor.cpp", 546)
                        .bytes(b"Failed at adding a prefab to contain spawned group")
                        .newline();
                }
                ffi::delete_prefab(prefab);
            }
            ffi::vector_clear_3(new_objects);
            ffi::vector_push_back_7(new_objects, (&raw mut prefab).cast::<u8>());
        }
        ffi::scene_graph_update_physics_transforms(scenegraph);
        ffi::init_vector_6(output, new_objects);
        output
    }
}

// ActorsEditor_AddEntitiesIntoPrefab
pub(crate) unsafe extern "C" fn actors_editor_add_entities_into_prefab(
    obj: Ptr,
    scenegraph: Ptr,
    desc_list: Ptr,
) {
    unsafe {
        if view::elements::<48>(desc_list).is_empty() {
            return;
        }
        let prefab: Ptr = obj;
        // Get bounding box of the centers of all entities
        let mut center_set: bool = false;
        let desc_min_storage = std::pin::pin!(Storage::<12>::new(None));
        let desc_min = desc_min_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let desc_max_storage = std::pin::pin!(Storage::<12>::new(None));
        let desc_max = desc_max_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let vec_storage = std::pin::pin!(Storage::<12>::new(None));
        let vec = vec_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        {
            let mut i: u32 = 0i32 as u32;
            while (i as u64) < view::elements::<48>(desc_list).len() {
                {
                    let edf: Ptr = ffi::entity_description_get_field_2(
                        view::elements::<48>(desc_list).get(0i32 as u64),
                        EDF_TRANSLATION,
                    );
                    if !edf.is_null() {
                        ffi::memread(
                            vec.add(VEC3_ENTRIES),
                            4u64,
                            3i32 as u64,
                            edf.add(ENTITY_DESCRIPTION_FIELD_DATA),
                        );
                        if !center_set {
                            view::Components::<3>::load(vec).store(desc_min);
                            view::Components::<3>::load(vec).store(desc_max);
                            center_set = true;
                        } else {
                            {
                                let mut j: u32 = 0i32 as u32;
                                while j < (3i32 as u32) {
                                    {
                                        *(desc_min.wrapping_offset(
                                            ((j as i32) as isize).wrapping_mul(4),
                                        ))
                                        .cast::<f32>() = crate::math::scalar::minimum::<f32>(
                                            (desc_min.wrapping_offset(
                                                ((j as i32) as isize).wrapping_mul(4),
                                            ))
                                            .cast::<f32>()
                                            .read(),
                                            (vec.wrapping_offset(
                                                ((j as i32) as isize).wrapping_mul(4),
                                            ))
                                            .cast::<f32>()
                                            .read(),
                                        );
                                        *(desc_max.wrapping_offset(
                                            ((j as i32) as isize).wrapping_mul(4),
                                        ))
                                        .cast::<f32>() = crate::math::scalar::maximum::<f32>(
                                            (desc_max.wrapping_offset(
                                                ((j as i32) as isize).wrapping_mul(4),
                                            ))
                                            .cast::<f32>()
                                            .read(),
                                            (vec.wrapping_offset(
                                                ((j as i32) as isize).wrapping_mul(4),
                                            ))
                                            .cast::<f32>()
                                            .read(),
                                        );
                                    }
                                    j = j.wrapping_add(1u32);
                                }
                            }
                        }
                    }
                }
                i = i.wrapping_add(1u32);
            }
        }
        // Get midpoint of centers bounding box
        let copied_center_storage = std::pin::pin!(Storage::<12>::new(None));
        let copied_center = {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            copied_center_storage.create(|dst| {
                ffi::star(
                    dst,
                    tmp.create(|dst| {
                        view::Components::<3>::load(desc_min)
                            .add(view::Components::<3>::load(desc_max))
                            .store(dst);
                    }),
                    0.5f32,
                );
            })
        };
        let id_remap_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
        let id_remap = id_remap_storage.create(|dst| {
            ffi::init_map(dst);
        });
        let new_objects_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let new_objects = new_objects_storage.create(|dst| {
            ffi::init_vector(dst);
        });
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
                    let desc: Ptr = view::cursor(begin1);
                    {
                        if (ffi::get_type_from_desc(desc) as i32) == (DECAL_OBJECT as i32) {
                            // Check we are not exceeding max decal limit
                            if (view::elements::<8>(scenegraph.add(SCENE_GRAPH_DECAL_OBJECTS))
                                .len())
                            .wrapping_sub(ffi::deque_size(
                                scenegraph.add(SCENE_GRAPH_DYNAMIC_DECALS),
                            )) >= (19000u32 as u64)
                            {
                                ffi::display_error(
                                    c_text(c"Warning"),
                                    c_text(c"Static decal limit exceeded, cannot add new one!"),
                                );
                                return;
                            }
                        }
                        let mut new_entity: Ptr = ffi::create_object_from_desc(desc);
                        if !new_entity.is_null() {
                            // Position offset from calculated relative origo.
                            let pos_storage = std::pin::pin!(Storage::<12>::new(None));
                            let pos = pos_storage.create(|dst| {
                                view::Components::<3>::load(ffi::object_get_translation(
                                    new_entity,
                                ))
                                .sub(view::Components::<3>::load(copied_center))
                                .store(dst);
                            });
                            if ffi::object_is_group_derived(new_entity) {
                                let group: Ptr = new_entity;
                                // generate the relative positioning data before moving group object.
                                ffi::group_init_rel_mats(group);
                            }
                            if ffi::object_is_group_derived(new_entity) {
                                let group_2: Ptr = new_entity;
                                ffi::group_propagate_transforms_down(group_2, true);
                            }
                            let mut old_id: i32 = ffi::object_get_id(new_entity);
                            if ffi::actors_editor_add_entity_2(
                                scenegraph, new_entity, id_remap, false,
                            ) {
                                // Set translation again in case intialization moved the object for some reason, this appears to happen for item_object
                                ffi::vector_push_back_6(
                                    new_objects,
                                    (&raw mut new_entity).cast::<u8>(),
                                );
                                *(ffi::map_at(id_remap, (&raw mut old_id).cast::<u8>()))
                                    .cast::<i32>() = ffi::object_get_id(new_entity);
                                ffi::object_set_translation(new_entity, pos);
                            } else {
                                {
                                    crate::logging::Line::new(
                                        ERROR,
                                        b"__",
                                        b"actors_editor.cpp",
                                        621,
                                    )
                                    .bytes(b"Failed at adding new entity to scenegraph")
                                    .newline();
                                }
                                ffi::delete_object(new_entity);
                            }
                        } else {
                            {
                                crate::logging::Line::new(ERROR, b"__", b"actors_editor.cpp", 625)
                                    .bytes(b"Failed and constructing entity for spawn")
                                    .newline();
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 48);
            }
        }
        {
            let range1_2: Ptr = new_objects;
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let new_object: Ptr = view::cursor(begin1_2);
                    {
                        {
                            let tmp_4 = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
                            ffi::object_remap_references(
                                *new_object.cast::<Ptr>(),
                                tmp_4.create(|dst| {
                                    ffi::init_map_2(dst, id_remap);
                                }),
                            );
                        }
                    }
                }
                view::advance_cursor(begin1_2, 8);
            }
        }
        {
            let range1_3: Ptr = new_objects;
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_3).first);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_3).last);
            });
            while view::cursor(begin1_3) != view::cursor(end1_3) {
                {
                    let new_object_2: Ptr = view::cursor(begin1_3);
                    {
                        ffi::object_receive_object_message(
                            *new_object_2.cast::<Ptr>(),
                            FINALIZE_LOADED_CONNECTIONS,
                        );
                    }
                }
                view::advance_cursor(begin1_3, 8);
            }
        }
        let orig_trans_storage = std::pin::pin!(Storage::<12>::new(None));
        let orig_trans = orig_trans_storage.create(|dst| {
            copy_bytes(ffi::object_get_translation(prefab), dst, 12);
        });
        let orig_rotation_storage = std::pin::pin!(Storage::<16>::new(None));
        let orig_rotation = orig_rotation_storage.create(|dst| {
            ffi::init_quaternion(dst, ffi::object_get_rotation(prefab));
        });
        let orig_scale_factor_storage = std::pin::pin!(Storage::<12>::new(None));
        let orig_scale_factor = orig_scale_factor_storage.create(|dst| {
            (view::Components::<3>::splat(1.0f32)).store(dst);
        });
        if {
            let tmp_5 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(prefab.add(PREFAB_ORIGINAL_SCALE)).0
                != view::Components::<3>::load(tmp_5.create(|dst| {
                    (view::Components::<3>::splat(0.0f32)).store(dst);
                }))
                .0
        } {
            {
                let tmp_6 = std::pin::pin!(Storage::<12>::new(None));
                view::Components::<3>::load(tmp_6.create(|dst| {
                    view::Components::<3>::load(ffi::object_get_scale(prefab))
                        .div(view::Components::<3>::load(
                            prefab.add(PREFAB_ORIGINAL_SCALE),
                        ))
                        .store(dst);
                }))
                .store(orig_scale_factor);
            }
        }
        {
            let tmp_7 = std::pin::pin!(Storage::<12>::new(None));
            ffi::object_set_translation(
                prefab,
                tmp_7.create(|dst| {
                    (view::Components::<3>::splat(0.0f32)).store(dst);
                }),
            );
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<16>::new(None));
            ffi::object_set_rotation(
                prefab,
                tmp_8.create(|dst| {
                    ffi::init_quaternion_2(dst);
                }),
            );
        }
        {
            let tmp_9 = std::pin::pin!(Storage::<12>::new(None));
            ffi::object_set_scale(
                prefab,
                tmp_9.create(|dst| {
                    (view::Components::<3>::splat(1.0f32)).store(dst);
                }),
            );
        }
        {
            let range1_4: Ptr = new_objects;
            let begin1_4_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_4 = begin1_4_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_4).first);
            });
            let end1_4_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_4 = end1_4_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_4).last);
            });
            while view::cursor(begin1_4) != view::cursor(end1_4) {
                {
                    let new_object_3: Ptr = view::cursor(begin1_4);
                    {
                        let child_storage = std::pin::pin!(Storage::<48>::new(None));
                        let child = child_storage.create(|dst| {
                            ffi::init_child(dst);
                        });
                        *child.add(CHILD_DIRECT_PTR).cast::<Ptr>() = *new_object_3.cast::<Ptr>();
                        ffi::object_set_parent(*child.add(CHILD_DIRECT_PTR).cast::<Ptr>(), prefab);
                        ffi::vector_push_back_8(prefab.add(GROUP_CHILDREN), child);
                    }
                }
                view::advance_cursor(begin1_4, 8);
            }
        }
        ffi::prefab_init_shape(prefab);
        ffi::group_init_rel_mats(prefab);
        ffi::object_set_translation(prefab, orig_trans);
        ffi::object_set_rotation(prefab, orig_rotation);
        {
            let tmp_10 = std::pin::pin!(Storage::<12>::new(None));
            ffi::object_set_scale(
                prefab,
                tmp_10.create(|dst| {
                    view::Components::<3>::load(ffi::object_get_scale(prefab))
                        .mul(view::Components::<3>::load(orig_scale_factor))
                        .store(dst);
                }),
            );
        }
        ffi::group_propagate_transforms_down(prefab, true);
        ffi::scene_graph_update_physics_transforms(scenegraph);
    }
}

// ActorsEditor_LoadEntitiesFromFile
pub(crate) unsafe extern "C" fn actors_editor_load_entities_from_file(
    rel_path: Ptr,
    desc_list: Ptr,
    file_type: Ptr,
    res_path: Ptr,
) -> i32 {
    unsafe {
        if view::characters(rel_path).is_empty() {
            return 1i32.wrapping_neg();
        }
        {
            let tmp = std::pin::pin!(Storage::<4108>::new(None));
            ffi::path_assign_2(
                res_path,
                tmp.create(|dst| {
                    ffi::find_file_path(
                        dst,
                        view::characters(rel_path).first,
                        ((K_MOD_PATHS as i32) | (K_DATA_PATHS as i32)) | (K_ABS_PATH as i32),
                    );
                }),
            );
        }
        ffi::actors_editor_load_entities_from_file(res_path, desc_list, file_type)
    }
}

// ActorsEditor_LoadEntitiesFromFile
pub(crate) unsafe extern "C" fn actors_editor_load_entities_from_file_2(
    path: Ptr,
    desc_list: Ptr,
    file_type: Ptr,
) -> i32 {
    use crate::xml::{Document, nodes};
    use std::ffi::{CStr, CString};

    unsafe {
        let filename = ffi::path_get_full_path(path);
        let fail = |reason: &str| {
            let path = CStr::from_ptr(filename.cast()).to_string_lossy();
            let message = CString::new(format!("{reason} {path}")).unwrap();
            ffi::display_error(c_text(c"Error"), message.as_ptr().cast_mut().cast());
            -1
        };
        if !ffi::path_is_valid(path) {
            return fail("Could not find file");
        }
        let storage = std::pin::pin!(Storage::<{ size_of::<Document>() }>::new(Some(
            ffi::drop_ti_xml_document
        )));
        let doc = storage.create(|dst| nodes::document_named(dst, filename));
        if !ffi::ti_xml_document_load_file(doc) || nodes::first_element(doc).is_null() {
            return fail("Bad XML in");
        }
        match (*doc.cast::<Document>()).version() {
            b"1.0" => append_generic_entity(doc, path, desc_list),
            b"2.0" => {
                let value = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let kind = value.create(|dst| crate::text::empty(dst));
                if !ffi::xml_helper_get_node_value(doc, c_text(c"Type"), kind) {
                    return fail("Missing entity type in");
                }
                if !file_type.is_null() {
                    crate::text::assign(file_type, kind);
                }
                match crate::text::bytes(kind) {
                    b"generic" => append_generic_entity(doc, path, desc_list),
                    b"saved" => ffi::load_saved_entities_desc(doc, desc_list),
                    b"prefab" => ffi::load_saved_prefab(doc, desc_list),
                    _ => return fail("Unknown entity type in"),
                }
            }
            _ => return fail("Unsupported XML version in"),
        }
        0
    }
}

// ActorsEditor_UnlocalizeIDs
pub(crate) unsafe extern "C" fn actors_editor_unlocalize_i_ds(desc_list: Ptr, scenegraph: Ptr) {
    unsafe {
        let flat_desc_list_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
        let flat_desc_list = flat_desc_list_storage.create(|dst| {
            ffi::init_vector_2(dst);
        });
        ffi::get_flattened_desc_list(desc_list, flat_desc_list);
        let scene_ids_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
        let scene_ids = scene_ids_storage.create(|dst| {
            ffi::init_map(dst);
        });
        {
            let range1: Ptr = flat_desc_list;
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
                    let desc: Ptr = *view::cursor(begin1).cast::<Ptr>();
                    {
                        let edf: Ptr = ffi::entity_description_get_field(desc, EDF_ID);
                        if !edf.is_null() {
                            let mut id: i32 = 0i32;
                            ffi::memread(
                                (&raw mut id).cast::<u8>(),
                                4u64,
                                1i32 as u64,
                                edf.add(ENTITY_DESCRIPTION_FIELD_DATA),
                            );
                            let mut new_id: i32 = ffi::scene_graph_get_and_reserve_id(scenegraph);
                            ffi::vector_clear(edf.add(ENTITY_DESCRIPTION_FIELD_DATA));
                            ffi::entity_description_field_write_int(edf, new_id);
                            {
                                let tmp = std::pin::pin!(Storage::<8>::new(None));
                                let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                                tmp_2.create(|dst| {
                                    ffi::map_insert(
                                        dst,
                                        scene_ids,
                                        tmp.create(|dst| {
                                            ffi::init_pair_2(
                                                dst,
                                                (&raw mut id).cast::<u8>(),
                                                (&raw mut new_id).cast::<u8>(),
                                            );
                                        }),
                                    );
                                });
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 8);
            }
        }
        {
            let range1_2: Ptr = flat_desc_list;
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<8>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let desc_2: Ptr = *view::cursor(begin1_2).cast::<Ptr>();
                    {
                        let mut edf_2: Ptr =
                            ffi::entity_description_get_field(desc_2, EDF_CONNECTIONS);
                        if !edf_2.is_null() {
                            let connections_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
                            let connections = connections_storage.create(|dst| {
                                ffi::init_vector_3(dst);
                            });
                            let write_connections_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
                            let write_connections = write_connections_storage.create(|dst| {
                                ffi::init_vector_3(dst);
                            });
                            ffi::entity_description_field_read_int_vec(edf_2, connections);
                            {
                                let range3: Ptr = connections;
                                let begin3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3 = begin3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(range3).first);
                                });
                                let end3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3 = end3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(range3).last);
                                });
                                while view::cursor(begin3) != view::cursor(end3) {
                                    {
                                        let mut id_2: i32 = *view::cursor(begin3).cast::<i32>();
                                        {
                                            let iter_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let iter = iter_storage.create(|dst| {
                                                ffi::map_find(
                                                    dst,
                                                    scene_ids,
                                                    (&raw mut id_2).cast::<u8>(),
                                                );
                                            });
                                            if {
                                                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                                                ffi::std_different(
                                                    iter,
                                                    tmp_3.create(|dst| {
                                                        ffi::map_end(dst, scene_ids);
                                                    }),
                                                )
                                            } {
                                                id_2 = *ffi::rb_tree_iterator_get(iter)
                                                    .add(PAIR_SECOND)
                                                    .cast::<i32>();
                                            }
                                            ffi::vector_push_back_3(
                                                write_connections,
                                                (&raw mut id_2).cast::<u8>(),
                                            );
                                        }
                                    }
                                    view::advance_cursor(begin3, 4);
                                }
                            }
                            ffi::vector_clear(edf_2.add(ENTITY_DESCRIPTION_FIELD_DATA));
                            ffi::entity_description_field_write_int_vec(edf_2, write_connections);
                        }
                        edf_2 = ffi::entity_description_get_field(desc_2, EDF_ITEM_CONNECTIONS);
                        if !edf_2.is_null() {
                            let connections_2_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
                            let connections_2 = connections_2_storage.create(|dst| {
                                ffi::init_vector_4(dst);
                            });
                            let write_connections_2_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
                            let write_connections_2 = write_connections_2_storage.create(|dst| {
                                ffi::init_vector_4(dst);
                            });
                            ffi::entity_description_field_read_item_connection_data_vec(
                                edf_2,
                                connections_2,
                            );
                            {
                                let range3_2: Ptr = connections_2;
                                let begin3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3_2 = begin3_2_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<48>(range3_2).first);
                                });
                                let end3_2_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3_2 = end3_2_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<48>(range3_2).last);
                                });
                                while view::cursor(begin3_2) != view::cursor(end3_2) {
                                    {
                                        let write_data_storage =
                                            std::pin::pin!(Storage::<48>::new(Some(
                                                ffi::drop_item_connection_data,
                                            )));
                                        let write_data = write_data_storage.create(|dst| {
                                            ffi::init_item_connection_data(
                                                dst,
                                                view::cursor(begin3_2),
                                            );
                                        });
                                        {
                                            let iter_2_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let iter_2 = iter_2_storage.create(|dst| {
                                                ffi::map_find(
                                                    dst,
                                                    scene_ids,
                                                    write_data.add(ITEM_CONNECTION_DATA_ID),
                                                );
                                            });
                                            if {
                                                let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
                                                ffi::std_different(
                                                    iter_2,
                                                    tmp_4.create(|dst| {
                                                        ffi::map_end(dst, scene_ids);
                                                    }),
                                                )
                                            } {
                                                *write_data
                                                    .add(ITEM_CONNECTION_DATA_ID)
                                                    .cast::<i32>() =
                                                    *ffi::rb_tree_iterator_get(iter_2)
                                                        .add(PAIR_SECOND)
                                                        .cast::<i32>();
                                            }
                                            ffi::vector_push_back_4(
                                                write_connections_2,
                                                write_data,
                                            );
                                        }
                                    }
                                    view::advance_cursor(begin3_2, 48);
                                }
                            }
                            ffi::vector_clear(edf_2.add(ENTITY_DESCRIPTION_FIELD_DATA));
                            ffi::entity_description_field_write_item_connection_data_vec(
                                edf_2,
                                write_connections_2,
                            );
                        }
                        edf_2 = ffi::entity_description_get_field(desc_2, EDF_NAV_MESH_CONNECTIONS);
                        if !edf_2.is_null() {
                            let connections_3_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
                            let connections_3 = connections_3_storage.create(|dst| {
                                ffi::init_vector_5(dst);
                            });
                            let write_connections_3_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_5)));
                            let write_connections_3 = write_connections_3_storage.create(|dst| {
                                ffi::init_vector_5(dst);
                            });
                            ffi::entity_description_field_read_nav_mesh_connection_data_vec(
                                edf_2,
                                connections_3,
                            );
                            {
                                let range3_3: Ptr = connections_3;
                                let begin3_3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3_3 = begin3_3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<12>(range3_3).first);
                                });
                                let end3_3_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3_3 = end3_3_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<12>(range3_3).last);
                                });
                                while view::cursor(begin3_3) != view::cursor(end3_3) {
                                    {
                                        let write_data_2_storage =
                                            std::pin::pin!(Storage::<12>::new(None));
                                        let write_data_2 = write_data_2_storage.create(|dst| {
                                            copy_bytes(view::cursor(begin3_3), dst, 12);
                                        });
                                        {
                                            let iter_3_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let iter_3 = iter_3_storage.create(|dst| {
                                                ffi::map_find(
                                                    dst,
                                                    scene_ids,
                                                    write_data_2.add(
                                                        NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID,
                                                    ),
                                                );
                                            });
                                            if {
                                                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                                                ffi::std_different(
                                                    iter_3,
                                                    tmp_5.create(|dst| {
                                                        ffi::map_end(dst, scene_ids);
                                                    }),
                                                )
                                            } {
                                                *write_data_2
                                                    .add(NAV_MESH_CONNECTION_DATA_OTHER_OBJECT_ID)
                                                    .cast::<i32>() =
                                                    *ffi::rb_tree_iterator_get(iter_3)
                                                        .add(PAIR_SECOND)
                                                        .cast::<i32>();
                                            }
                                            ffi::vector_push_back_5(
                                                write_connections_3,
                                                write_data_2,
                                            );
                                        }
                                    }
                                    view::advance_cursor(begin3_3, 12);
                                }
                            }
                            ffi::vector_clear(edf_2.add(ENTITY_DESCRIPTION_FIELD_DATA));
                            ffi::entity_description_field_write_nav_mesh_connection_data_vec(
                                edf_2,
                                write_connections_3,
                            );
                        }
                        edf_2 = ffi::entity_description_get_field(desc_2, EDF_CONNECTIONS_FROM);
                        if !edf_2.is_null() {
                            let connections_4_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
                            let connections_4 = connections_4_storage.create(|dst| {
                                ffi::init_vector_3(dst);
                            });
                            let write_connections_4_storage =
                                std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
                            let write_connections_4 = write_connections_4_storage.create(|dst| {
                                ffi::init_vector_3(dst);
                            });
                            ffi::entity_description_field_read_int_vec(edf_2, connections_4);
                            {
                                let range3_4: Ptr = connections_4;
                                let begin3_4_storage = std::pin::pin!(Storage::<8>::new(None));
                                let begin3_4 = begin3_4_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(range3_4).first);
                                });
                                let end3_4_storage = std::pin::pin!(Storage::<8>::new(None));
                                let end3_4 = end3_4_storage.create(|dst| {
                                    view::set_pointer(dst, view::elements::<4>(range3_4).last);
                                });
                                while view::cursor(begin3_4) != view::cursor(end3_4) {
                                    {
                                        let mut id_3: i32 = *view::cursor(begin3_4).cast::<i32>();
                                        {
                                            let iter_4_storage =
                                                std::pin::pin!(Storage::<8>::new(None));
                                            let iter_4 = iter_4_storage.create(|dst| {
                                                ffi::map_find(
                                                    dst,
                                                    scene_ids,
                                                    (&raw mut id_3).cast::<u8>(),
                                                );
                                            });
                                            if {
                                                let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                                                ffi::std_different(
                                                    iter_4,
                                                    tmp_6.create(|dst| {
                                                        ffi::map_end(dst, scene_ids);
                                                    }),
                                                )
                                            } {
                                                id_3 = *ffi::rb_tree_iterator_get(iter_4)
                                                    .add(PAIR_SECOND)
                                                    .cast::<i32>();
                                            }
                                            ffi::vector_push_back_3(
                                                write_connections_4,
                                                (&raw mut id_3).cast::<u8>(),
                                            );
                                        }
                                    }
                                    view::advance_cursor(begin3_4, 4);
                                }
                            }
                            ffi::vector_clear(edf_2.add(ENTITY_DESCRIPTION_FIELD_DATA));
                            ffi::entity_description_field_write_int_vec(edf_2, write_connections_4);
                        }
                    }
                }
                view::advance_cursor(begin1_2, 8);
            }
        }
    }
}

// TypeEnable::TypeEnable
pub(crate) unsafe extern "C" fn initialize_type_enable_type_enable(this: Ptr, config_postfix: Ptr) {
    unsafe {
        ffi::init_map_3(this.add(TYPE_ENABLE_TYPE_ENABLED));
        *this.add(TYPE_ENABLE_UNKNOWN_TYPES_ENABLED).cast::<bool>() = true;
        *this.add(TYPE_ENABLE_CONFIG_POSTFIX).cast::<Ptr>() = config_postfix;
        ffi::type_enable_set_from_config(this);
    }
}

// TypeEnable::SetTypeEnabled
pub(crate) unsafe extern "C" fn type_enable_set_type_enabled(
    this: Ptr,
    mut type_value: u32,
    enabled: bool,
) {
    unsafe {
        *(ffi::map_at_2(
            this.add(TYPE_ENABLE_TYPE_ENABLED),
            (&raw mut type_value).cast::<u8>(),
        ))
        .cast::<bool>() = enabled;
        ffi::type_enable_write_type_string(this, type_value);
    }
}

// TypeEnable::IsTypeEnabled
pub(crate) unsafe extern "C" fn type_enable_is_type_enabled(
    this: Ptr,
    mut type_value: u32,
) -> bool {
    unsafe {
        let it_storage = std::pin::pin!(Storage::<8>::new(None));
        let it = it_storage.create(|dst| {
            ffi::map_find_2(
                dst,
                this.add(TYPE_ENABLE_TYPE_ENABLED),
                (&raw mut type_value).cast::<u8>(),
            );
        });
        if {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_equal_2(
                it,
                tmp.create(|dst| {
                    ffi::map_end_2(dst, this.add(TYPE_ENABLE_TYPE_ENABLED));
                }),
            )
        } {
            *this.add(TYPE_ENABLE_UNKNOWN_TYPES_ENABLED).cast::<bool>()
        } else {
            *ffi::rb_tree_const_iterator_get(it)
                .add(PAIR_SECOND_2)
                .cast::<bool>()
        }
    }
}

// TypeEnable::SetFromConfig
pub(crate) unsafe extern "C" fn type_enable_set_from_config(this: Ptr) {
    unsafe {
        ffi::type_enable_set_type_enabled(
            this,
            CAMERA_TYPE,
            ffi::type_enable_read_type_string(this, CAMERA_TYPE),
        );
        ffi::type_enable_set_type_enabled(
            this,
            TERRAIN_TYPE,
            ffi::type_enable_read_type_string(this, TERRAIN_TYPE),
        );
        ffi::type_enable_set_type_enabled(
            this,
            ENV_OBJECT,
            ffi::type_enable_read_type_string(this, ENV_OBJECT),
        );
        ffi::type_enable_set_type_enabled(
            this,
            MOVEMENT_OBJECT,
            ffi::type_enable_read_type_string(this, MOVEMENT_OBJECT),
        );
        ffi::type_enable_set_type_enabled(
            this,
            SPAWN_POINT,
            ffi::type_enable_read_type_string(this, SPAWN_POINT),
        );
        ffi::type_enable_set_type_enabled(
            this,
            DECAL_OBJECT,
            ffi::type_enable_read_type_string(this, DECAL_OBJECT),
        );
        ffi::type_enable_set_type_enabled(
            this,
            HOTSPOT_OBJECT,
            ffi::type_enable_read_type_string(this, HOTSPOT_OBJECT),
        );
        ffi::type_enable_set_type_enabled(
            this,
            GROUP,
            ffi::type_enable_read_type_string(this, GROUP),
        );
        ffi::type_enable_set_type_enabled(
            this,
            RIGGED_OBJECT,
            ffi::type_enable_read_type_string(this, RIGGED_OBJECT),
        );
        ffi::type_enable_set_type_enabled(
            this,
            ITEM_OBJECT,
            ffi::type_enable_read_type_string(this, ITEM_OBJECT),
        );
        ffi::type_enable_set_type_enabled(
            this,
            PATH_POINT_OBJECT,
            ffi::type_enable_read_type_string(this, PATH_POINT_OBJECT),
        );
        ffi::type_enable_set_type_enabled(
            this,
            AMBIENT_SOUND_OBJECT,
            ffi::type_enable_read_type_string(this, AMBIENT_SOUND_OBJECT),
        );
        ffi::type_enable_set_type_enabled(
            this,
            PLACEHOLDER_OBJECT,
            ffi::type_enable_read_type_string(this, PLACEHOLDER_OBJECT),
        );
        ffi::type_enable_set_type_enabled(
            this,
            LIGHT_PROBE_OBJECT,
            ffi::type_enable_read_type_string(this, LIGHT_PROBE_OBJECT),
        );
        ffi::type_enable_set_type_enabled(
            this,
            DYNAMIC_LIGHT_OBJECT,
            ffi::type_enable_read_type_string(this, DYNAMIC_LIGHT_OBJECT),
        );
        ffi::type_enable_set_type_enabled(
            this,
            NAVMESH_HINT_OBJECT,
            ffi::type_enable_read_type_string(this, NAVMESH_HINT_OBJECT),
        );
        ffi::type_enable_set_type_enabled(
            this,
            NAVMESH_REGION_OBJECT,
            ffi::type_enable_read_type_string(this, NAVMESH_REGION_OBJECT),
        );
        ffi::type_enable_set_type_enabled(
            this,
            NAVMESH_CONNECTION_OBJECT,
            ffi::type_enable_read_type_string(this, NAVMESH_CONNECTION_OBJECT),
        );
        ffi::type_enable_set_type_enabled(
            this,
            REFLECTION_CAPTURE_OBJECT,
            ffi::type_enable_read_type_string(this, REFLECTION_CAPTURE_OBJECT),
        );
        ffi::type_enable_set_type_enabled(
            this,
            LIGHT_VOLUME_OBJECT,
            ffi::type_enable_read_type_string(this, LIGHT_VOLUME_OBJECT),
        );
        ffi::type_enable_set_type_enabled(
            this,
            PREFAB,
            ffi::type_enable_read_type_string(this, PREFAB),
        );
    }
}

// TypeEnable::ReadTypeString
pub(crate) unsafe extern "C" fn type_enable_read_type_string(this: Ptr, type_value: u32) -> bool {
    unsafe {
        let buffer_storage = std::pin::pin!(Storage::<128>::new(None));
        let buffer = buffer_storage.zeroed();
        ffi::format_string_2(
            buffer,
            128i32,
            c_text(c"type_enabled_%s_%s"),
            *this.add(TYPE_ENABLE_CONFIG_POSTFIX).cast::<Ptr>(),
            ffi::c_string_from_entity_type(type_value),
        );
        if ffi::config_has_key(ffi::global_config(), buffer) {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::string_variant_to_bool(ffi::config_at(
                    ffi::global_config(),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, buffer);
                    }),
                ))
            }
        } else {
            *this.add(TYPE_ENABLE_UNKNOWN_TYPES_ENABLED).cast::<bool>()
        }
    }
}

// TypeEnable::WriteTypeString
pub(crate) unsafe extern "C" fn type_enable_write_type_string(this: Ptr, type_value: u32) {
    unsafe {
        let buffer_storage = std::pin::pin!(Storage::<128>::new(None));
        let buffer = buffer_storage.zeroed();
        ffi::format_string_2(
            buffer,
            128i32,
            c_text(c"type_enabled_%s_%s"),
            *this.add(TYPE_ENABLE_CONFIG_POSTFIX).cast::<Ptr>(),
            ffi::c_string_from_entity_type(type_value),
        );
        ffi::string_variant_assign(
            ffi::config_get_ref(ffi::global_config(), buffer),
            ffi::type_enable_is_type_enabled(this, type_value),
        );
    }
}
