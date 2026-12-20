//! XML/lobby_layouts from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path = "bindings/lobby_layouts.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text, view, zero_bytes};
use crate::{ai::navmesh, spawn};

const ENTITY_DESCRIPTION_FIELD_DATA: usize = 8;
const ENTITY_DESCRIPTION_CHILDREN: usize = 0;
const ITEM_CONNECTION_DATA_ID: usize = 0;
const SCENE_GRAPH_MOVEMENT_OBJECTS: usize = 13336;
const MOVEMENT_OBJECT_IS_PLAYER: usize = 1488;
const SCENE_GRAPH_BULLET_WORLD: usize = 33400;
const LEVEL_INFO_TERRAIN_INFO: usize = 376;
const TERRAIN_INFO_COLORMAP: usize = 40;
const LEVEL_INFO_DESC_LIST: usize = 656;
const LEVEL_INFO_SCRIPT: usize = 128;
const LEVEL_INFO_SCRIPT_PATHS: usize = 728;
const LEVEL_INFO_NPC_SCRIPT: usize = 192;
const LEVEL_INFO_PC_SCRIPT: usize = 160;
const LEVEL_INFO_SPM: usize = 680;
const LEVEL_INFO_AMBIENT_SOUNDS: usize = 288;
const LEVEL_INFO_RECENTLY_CREATED_ITEMS: usize = 752;
const LEVEL_INFO_OUT_OF_DATE_INFO: usize = 592;
const OUT_OF_DATE_INFO_NAV_MESH: usize = 2;
const SCENE_GRAPH_LEVEL_NAME: usize = 4824;
const CATEGORY_SKINS: usize = 112;
const SKIN_PATH: usize = 96;
const EDF_ENTITY_TYPE: u32 = 0u32;
const ITEM_OBJECT: u32 = 32u32;
const HOTSPOT_OBJECT: u32 = 26u32;
const EDF_FILE_PATH: u32 = 9u32;
const WEAPON: u32 = 1u32;
const EDF_SCRIPT_PARAMS: u32 = 21u32;
const GROUP: u32 = 29u32;
const PREFAB: u32 = 43u32;
const EDF_ID: u32 = 8u32;
const EDF_CONNECTIONS: u32 = 12u32;
const EDF_CONNECTIONS_FROM: u32 = 40u32;
const EDF_HOTSPOT_CONNECTED_TO: u32 = 36u32;
const EDF_HOTSPOT_CONNECTED_FROM: u32 = 37u32;
const EDF_ITEM_CONNECTIONS: u32 = 13u32;
const SPAWN_POINT: u32 = 23u32;
const MOVEMENT_OBJECT: u32 = 21u32;
const CAMERA_TYPE: u32 = 2u32;
const K_ANY_PATH: u32 = 31u32;
const EDF_TRANSLATION: u32 = 2u32;

// LobbyLayouts::(anonymous namespace)::Type
pub(crate) unsafe extern "C" fn lobby_layouts_anonymous_namespace_type(desc: Ptr) -> i32 {
    unsafe {
        let mut type_value: i32 = 1i32.wrapping_neg();
        {
            let field: Ptr = ffi::entity_description_get_field(desc, EDF_ENTITY_TYPE);
            if !field.is_null() {
                ffi::entity_description_field_read_int(field, (&raw mut type_value).cast::<u8>());
            }
        }
        type_value
    }
}

// LobbyLayouts::(anonymous namespace)::Strip
pub(crate) unsafe extern "C" fn lobby_layouts_anonymous_namespace_strip(desc: Ptr) -> bool {
    unsafe {
        let type_value: i32 = ffi::lobby_layouts_anonymous_namespace_type(desc);
        if (type_value != (ITEM_OBJECT as i32)) && (type_value != (HOTSPOT_OBJECT as i32)) {
            return false;
        }
        let path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let path = path_storage.create(|dst| {
            ffi::init_basic_string(dst);
        });
        {
            let field: Ptr = ffi::entity_description_get_field(desc, EDF_FILE_PATH);
            if !field.is_null() {
                ffi::entity_description_field_read_string(field, path);
            }
        }
        if type_value == (ITEM_OBJECT as i32) {
            // Modded weapons can live outside the catalog. Preserve collectables
            // and scenery items even when they live alongside weapons.
            if !ffi::weapon_categories_for_item(path).is_null() {
                return true;
            }
            let asset_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            let asset = asset_storage.create(|dst| {
                ffi::asset_manager_load_sync(
                    dst,
                    ffi::engine_get_asset_manager(ffi::engine_instance()),
                    path,
                );
            });
            return ffi::asset_ref_valid(asset)
                && ((ffi::item_get_item_type(ffi::asset_ref_get(asset)) as i32)
                    == (WEAPON as i32));
        }
        let file_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let file = file_storage.create(|dst| {
            ffi::basic_string_substr(
                dst,
                path,
                (ffi::basic_string_find_last_of(path, c_text(c"/\x5c"))).wrapping_add(1i32 as u64),
            );
        });
        let params_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_map)));
        let params = params_storage.create(|dst| {
            ffi::init_map(dst);
        });
        {
            let field_2: Ptr = ffi::entity_description_get_field(desc, EDF_SCRIPT_PARAMS);
            if !field_2.is_null() {
                ffi::read_script_parameters_from_ram(
                    params,
                    field_2.add(ENTITY_DESCRIPTION_FIELD_DATA),
                );
            }
        }
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ((((((ffi::map_count(
                params,
                tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, c_text(c"Level to load"));
                }),
            ) != 0u64)
                || ffi::std_equal(file, c_text(c"portal.xml")))
                || ffi::std_equal(file, c_text(c"portal_manager.xml")))
                || ffi::std_equal(file, c_text(c"loadlevel.xml")))
                || ffi::std_equal(file, c_text(c"loadlevel_f.xml")))
                || ffi::std_equal(file, c_text(c"levelwin.xml")))
                || ffi::std_equal(file, c_text(c"teleport.xml"))
        }
    }
}

// LobbyLayouts::(anonymous namespace)::Filter
pub(crate) unsafe extern "C" fn lobby_layouts_anonymous_namespace_filter(list: Ptr, removed: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
            tmp_8.create(|dst| {
                ffi::vector_erase(
                    dst,
                    list,
                    tmp_5.create(|dst| {
                        ffi::init_normal_iterator(
                            dst,
                            tmp_4.create(|dst| {
                                ffi::std_remove_if(
                                    dst,
                                    tmp.create(|dst| {
                                        view::set_pointer(dst, view::elements::<48>(list).first);
                                    }),
                                    tmp_2.create(|dst| {
                                        view::set_pointer(dst, view::elements::<48>(list).last);
                                    }),
                                    tmp_3.create(|dst| {
                                        {
                                            zero_bytes(dst, 8);
                                            *dst.add(0).cast::<Ptr>() = removed;
                                        };
                                    }),
                                );
                            }),
                        );
                    }),
                    tmp_7.create(|dst| {
                        ffi::init_normal_iterator(
                            dst,
                            tmp_6.create(|dst| {
                                view::set_pointer(dst, view::elements::<48>(list).last);
                            }),
                        );
                    }),
                );
            });
        }
    }
}
pub(crate) unsafe extern "C" fn lobby_layouts_anonymous_namespace_filter_callback(
    environment: Ptr,
    desc: Ptr,
) -> bool {
    unsafe {
        let removed = *environment.add(0).cast::<Ptr>();
        {
            let group: bool =
                !(view::elements::<48>(desc.add(ENTITY_DESCRIPTION_CHILDREN)).is_empty());
            if group {
                ffi::lobby_layouts_anonymous_namespace_filter(
                    desc.add(ENTITY_DESCRIPTION_CHILDREN),
                    removed,
                );
            }
            if !ffi::lobby_layouts_anonymous_namespace_strip(desc)
                && !((group
                    && view::elements::<48>(desc.add(ENTITY_DESCRIPTION_CHILDREN)).is_empty())
                    && ((ffi::lobby_layouts_anonymous_namespace_type(desc) == (GROUP as i32))
                        || (ffi::lobby_layouts_anonymous_namespace_type(desc) == (PREFAB as i32))))
            {
                return false;
            }
            let mut id: i32 = 1i32.wrapping_neg();
            {
                let f: Ptr = ffi::entity_description_get_field_2(desc, EDF_ID);
                if !f.is_null() {
                    ffi::entity_description_field_read_int(f, (&raw mut id).cast::<u8>());
                }
            }
            if id >= 0i32 {
                {
                    let tmp = std::pin::pin!(Storage::<16>::new(None));
                    tmp.create(|dst| {
                        ffi::set_insert(dst, removed, (&raw mut id).cast::<u8>());
                    });
                }
            }
            true
        }
    }
}

// LobbyLayouts::(anonymous namespace)::Disconnect

// Disconnect *before* the allocator can reuse any of the removed IDs. Otherwise
// the first new pickup may silently become an authored character's hip item.
pub(crate) unsafe extern "C" fn lobby_layouts_anonymous_namespace_disconnect(
    list: Ptr,
    removed: Ptr,
) {
    unsafe {
        {
            let range2: Ptr = list;
            let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin2 = begin2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range2).first);
            });
            let end2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end2 = end2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<48>(range2).last);
            });
            while view::cursor(begin2) != view::cursor(end2) {
                {
                    let desc: Ptr = view::cursor(begin2);
                    {
                        {
                            let tmp = std::pin::pin!(Storage::<16>::new(None));
                            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                            let range3: Ptr = tmp_2.create(|dst| {
                                {
                                    let items = tmp.create(|dst| {
                                        {
                                            zero_bytes(dst, 16);
                                            *dst.add(0).cast::<u32>() = EDF_CONNECTIONS;
                                            *dst.add(4).cast::<u32>() = EDF_CONNECTIONS_FROM;
                                            *dst.add(8).cast::<u32>() = EDF_HOTSPOT_CONNECTED_TO;
                                            *dst.add(12).cast::<u32>() = EDF_HOTSPOT_CONNECTED_FROM;
                                        };
                                    });
                                    *dst.cast::<Ptr>() = items;
                                    *dst.add(8).cast::<usize>() = 4;
                                };
                            });
                            let mut begin3: Ptr = ffi::initializer_list_begin(range3);
                            let end3: Ptr = ffi::initializer_list_end(range3);
                            while begin3 != end3 {
                                {
                                    let type_value: u32 = *begin3.cast::<u32>();
                                    {
                                        {
                                            let field: Ptr = ffi::entity_description_get_field_2(
                                                desc, type_value,
                                            );
                                            if !field.is_null() {
                                                let links_storage = std::pin::pin!(
                                                    Storage::<24>::new(Some(ffi::drop_vector))
                                                );
                                                let links = links_storage.create(|dst| {
                                                    ffi::init_vector(dst);
                                                });
                                                ffi::entity_description_field_read_int_vec(
                                                    field, links,
                                                );
                                                {
                                                    let tmp_3 =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    let tmp_4 =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    let tmp_5 =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    let tmp_6 =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    let tmp_7 =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    let tmp_8 =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    let tmp_9 =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    let tmp_10 =
                                                        std::pin::pin!(Storage::<8>::new(None));
                                                    tmp_10.create(|dst|{
                                                        ffi::vector_erase_2(
                                                            dst,
                                                             links,
                                                             tmp_7.create(|dst|{
                                                                ffi::init_normal_iterator_2(
                                                                    dst,
                                                                     tmp_6.create(|dst|{
                                                                        ffi::std_remove_if_2(
                                                                            dst,
                                                                             tmp_3.create(|dst|{view::set_pointer(dst,view::elements::<4>(links).first);}),
                                                                             tmp_4.create(|dst|{view::set_pointer(dst,view::elements::<4>(links).last);}),
                                                                             tmp_5.create(|dst|{{zero_bytes(dst,8);*dst.add(0).cast::<Ptr>() = removed;};})
                                                                        );
                                                                    })
                                                                );
                                                            }),
                                                             tmp_9.create(|dst|{
                                                                ffi::init_normal_iterator_2(
                                                                    dst,
                                                                     tmp_8.create(|dst|{view::set_pointer(dst,view::elements::<4>(links).last);})
                                                                );
                                                            })
                                                        );
                                                    });
                                                }
                                                ffi::vector_clear(
                                                    field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                                );
                                                ffi::entity_description_field_write_int_vec(
                                                    field, links,
                                                );
                                            }
                                        }
                                    }
                                }
                                begin3 = begin3.wrapping_offset((1i32 as isize) * 4);
                            }
                        }
                        {
                            let field_2: Ptr =
                                ffi::entity_description_get_field_2(desc, EDF_ITEM_CONNECTIONS);
                            if !field_2.is_null() {
                                let items_storage =
                                    std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
                                let items = items_storage.create(|dst| {
                                    ffi::init_vector_2(dst);
                                });
                                ffi::entity_description_field_read_item_connection_data_vec(
                                    field_2, items,
                                );
                                {
                                    let tmp_11 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_12 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_13 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_14 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_15 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_16 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_17 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_18 = std::pin::pin!(Storage::<8>::new(None));
                                    tmp_18.create(|dst| {
                                        ffi::vector_erase_3(
                                            dst,
                                            items,
                                            tmp_15.create(|dst| {
                                                ffi::init_normal_iterator_3(
                                                    dst,
                                                    tmp_14.create(|dst| {
                                                        ffi::std_remove_if_3(
                                                            dst,
                                                            tmp_11.create(|dst| {
                                                                view::set_pointer(
                                                                    dst,
                                                                    view::elements::<48>(items)
                                                                        .first,
                                                                );
                                                            }),
                                                            tmp_12.create(|dst| {
                                                                view::set_pointer(
                                                                    dst,
                                                                    view::elements::<48>(items)
                                                                        .last,
                                                                );
                                                            }),
                                                            tmp_13.create(|dst| {
                                                                {
                                                                    zero_bytes(dst, 8);
                                                                    *dst.add(0).cast::<Ptr>() =
                                                                        removed;
                                                                };
                                                            }),
                                                        );
                                                    }),
                                                );
                                            }),
                                            tmp_17.create(|dst| {
                                                ffi::init_normal_iterator_3(
                                                    dst,
                                                    tmp_16.create(|dst| {
                                                        view::set_pointer(
                                                            dst,
                                                            view::elements::<48>(items).last,
                                                        );
                                                    }),
                                                );
                                            }),
                                        );
                                    });
                                }
                                ffi::vector_clear(field_2.add(ENTITY_DESCRIPTION_FIELD_DATA));
                                ffi::entity_description_field_write_item_connection_data_vec(
                                    field_2, items,
                                );
                            }
                        }
                        ffi::lobby_layouts_anonymous_namespace_disconnect(
                            desc.add(ENTITY_DESCRIPTION_CHILDREN),
                            removed,
                        );
                    }
                }
                view::advance_cursor(begin2, 48);
            }
        }
    }
}
pub(crate) unsafe extern "C" fn lobby_layouts_anonymous_namespace_disconnect_callback(
    environment: Ptr,
    mut id: i32,
) -> u64 {
    unsafe {
        let removed = *environment.add(0).cast::<Ptr>();
        ffi::set_count(removed, (&raw mut id).cast::<u8>())
    }
}
pub(crate) unsafe extern "C" fn lobby_layouts_anonymous_namespace_disconnect_callback_2(
    environment: Ptr,
    item: Ptr,
) -> u64 {
    unsafe {
        let removed = *environment.add(0).cast::<Ptr>();
        ffi::set_count(removed, item.add(ITEM_CONNECTION_DATA_ID))
    }
}

// LobbyLayouts::(anonymous namespace)::Entry
pub(crate) unsafe fn lobby_layouts_anonymous_namespace_entry(
    graph: Ptr,
) -> crate::view::Components<3> {
    unsafe {
        {
            let range2: Ptr = graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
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
                    let object: Ptr = *view::cursor(begin2).cast::<Ptr>();
                    {
                        if *object.add(MOVEMENT_OBJECT_IS_PLAYER).cast::<bool>() {
                            return crate::view::Components::<3>::load(
                                ffi::object_get_translation(object),
                            );
                        }
                    }
                }
                view::advance_cursor(begin2, 8);
            }
        }
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            let range2_2: Ptr = tmp_2.create(|dst| {
                {
                    let items = tmp.create(|dst| {
                        {
                            zero_bytes(dst, 12);
                            *dst.add(0).cast::<u32>() = SPAWN_POINT;
                            *dst.add(4).cast::<u32>() = MOVEMENT_OBJECT;
                            *dst.add(8).cast::<u32>() = CAMERA_TYPE;
                        };
                    });
                    *dst.cast::<Ptr>() = items;
                    *dst.add(8).cast::<usize>() = 3;
                };
            });
            let mut begin2_2: Ptr = ffi::initializer_list_begin_2(range2_2);
            let end2_2: Ptr = ffi::initializer_list_end_2(range2_2);
            while begin2_2 != end2_2 {
                {
                    let type_value: u32 = *begin2_2.cast::<u32>();
                    {
                        let objects_storage =
                            std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
                        let objects = objects_storage.create(|dst| {
                            ffi::scene_graph_get_objects_of_type(dst, graph, type_value);
                        });
                        if !(view::elements::<8>(objects).is_empty()) {
                            return crate::view::Components::<3>::load(
                                ffi::object_get_translation(
                                    *(view::elements::<8>(objects).first).cast::<Ptr>(),
                                ),
                            );
                        }
                    }
                }
                begin2_2 = begin2_2.wrapping_offset((1i32 as isize) * 4);
            }
        }
        view::Components::<3>::splat(0.0f32)
    }
}

// LobbyLayouts::(anonymous namespace)::PickupSites
pub(crate) unsafe extern "C" fn lobby_layouts_anonymous_namespace_pickup_sites(
    output: Ptr,
    graph: Ptr,
) -> Ptr {
    unsafe {
        let entry_storage = std::pin::pin!(Storage::<12>::new(None));
        let entry = entry_storage.create(|dst| {
            ffi::lobby_layouts_anonymous_namespace_entry(graph).store(dst);
        });
        let mid_storage = std::pin::pin!(Storage::<12>::new(None));
        let mid = mid_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let extent_storage = std::pin::pin!(Storage::<12>::new(None));
        let extent = extent_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        let edge_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let edge = edge_storage.create(|dst| {
            ffi::competitive_spawn_perimeter(dst, graph, entry, mid, extent);
        });
        let perimeter = view::elements::<12>(edge).read_slice::<spawn::Point>();
        let entry = entry.cast::<spawn::Point>().read();
        let mesh = if perimeter.is_empty() {
            NULL
        } else {
            ffi::scene_graph_get_nav_mesh(graph)
        };
        let anchor = if perimeter.is_empty() {
            None
        } else {
            navmesh::projected(mesh, entry)
        };
        let world = *graph.add(SCENE_GRAPH_BULLET_WORLD).cast::<Ptr>();
        let mut points = spawn::pickup_sites(
            entry,
            mid.cast::<spawn::Point>().read(),
            extent.cast::<spawn::Point>().read(),
            perimeter,
            |mut a, mut b| {
                let mut hit = [0f32; 3];
                let mut normal = [0f32; 3];
                let body = ffi::bullet_world_check_ray_collision(
                    world,
                    a.as_mut_ptr().cast(),
                    b.as_mut_ptr().cast(),
                    hit.as_mut_ptr().cast(),
                    normal.as_mut_ptr().cast(),
                );
                (!body.is_null()).then_some((hit, normal))
            },
            |p| navmesh::projected(mesh, p).is_some_and(|q| spawn::distance_sq(p, q) <= 1.),
            |p| anchor.is_none_or(|from| navmesh::path_gap_sq(mesh, from, *p) <= 4.),
        );
        let mut empty = [0f32; 3];
        let data = if points.is_empty() {
            empty.as_mut_ptr().cast::<u8>()
        } else {
            points.as_mut_ptr().cast()
        };
        ffi::init_vector_3(output, data, data.add(points.len() * 12));
        output
    }
}

// LobbyLayouts::Bare
pub(crate) unsafe extern "C" fn lobby_layouts_bare(level: Ptr) {
    unsafe {
        // Keep the actual heightmap, terrain materials, lighting and sky. A mesh-
        // only map has no terrain, so use the editor's standard empty floor.
        if view::characters(
            level
                .add(LEVEL_INFO_TERRAIN_INFO)
                .add(TERRAIN_INFO_COLORMAP),
        )
        .is_empty()
        {
            let file_storage = std::pin::pin!(Storage::<4108>::new(None));
            let file = file_storage.create(|dst| {
                ffi::find_file_path(
                    dst,
                    c_text(c"Data/Levels/nothing.xml"),
                    K_ANY_PATH as i32,
                    false,
                );
            });
            let empty_storage = std::pin::pin!(Storage::<784>::new(Some(ffi::drop_level_info)));
            let empty = empty_storage.create(|dst| {
                ffi::init_level_info(dst);
            });
            if ffi::path_is_valid(file) {
                {
                    let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::parse_level_xml(
                        tmp.create(|dst| {
                            ffi::init_basic_string_2(dst, ffi::path_get_full_path(file));
                        }),
                        empty,
                    );
                }
            }
            ffi::vector_swap(
                level.add(LEVEL_INFO_DESC_LIST),
                empty.add(LEVEL_INFO_DESC_LIST),
            );
        } else {
            let list: Ptr = level.add(LEVEL_INFO_DESC_LIST);
            {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_4 = std::pin::pin!(Storage::<1>::new(None));
                let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_7 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_8 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                tmp_9.create(|dst| {
                    ffi::vector_erase(
                        dst,
                        list,
                        tmp_6.create(|dst| {
                            ffi::init_normal_iterator(
                                dst,
                                tmp_5.create(|dst| {
                                    ffi::std_remove_if_4(
                                        dst,
                                        tmp_2.create(|dst| {
                                            view::set_pointer(
                                                dst,
                                                view::elements::<48>(list).first,
                                            );
                                        }),
                                        tmp_3.create(|dst| {
                                            view::set_pointer(dst, view::elements::<48>(list).last);
                                        }),
                                        tmp_4.create(|dst| {
                                            {
                                                zero_bytes(dst, 1);
                                            };
                                        }),
                                    );
                                }),
                            );
                        }),
                        tmp_8.create(|dst| {
                            ffi::init_normal_iterator(
                                dst,
                                tmp_7.create(|dst| {
                                    view::set_pointer(dst, view::elements::<48>(list).last);
                                }),
                            );
                        }),
                    );
                });
            }
        }
        ffi::basic_string_clear(level.add(LEVEL_INFO_SCRIPT));
        ffi::vector_clear_2(level.add(LEVEL_INFO_SCRIPT_PATHS));
        ffi::basic_string_clear(level.add(LEVEL_INFO_NPC_SCRIPT));
        ffi::basic_string_clear(level.add(LEVEL_INFO_PC_SCRIPT));
        ffi::map_clear(level.add(LEVEL_INFO_SPM));
        ffi::vector_clear_3(level.add(LEVEL_INFO_AMBIENT_SOUNDS));
        ffi::vector_clear_4(level.add(LEVEL_INFO_RECENTLY_CREATED_ITEMS));
        *level
            .add(LEVEL_INFO_OUT_OF_DATE_INFO)
            .add(OUT_OF_DATE_INFO_NAV_MESH)
            .cast::<bool>() = true;
    }
}
pub(crate) unsafe extern "C" fn lobby_layouts_bare_callback(_environment: Ptr, desc: Ptr) -> bool {
    unsafe { ffi::lobby_layouts_anonymous_namespace_type(desc) != (CAMERA_TYPE as i32) }
}

// LobbyLayouts::StripForPlay
pub(crate) unsafe extern "C" fn lobby_layouts_strip_for_play(level: Ptr) {
    unsafe {
        let removed_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
        let removed = removed_storage.create(|dst| {
            ffi::init_set(dst);
        });
        ffi::lobby_layouts_anonymous_namespace_filter(level.add(LEVEL_INFO_DESC_LIST), removed);
        if !ffi::set_empty(removed) {
            ffi::lobby_layouts_anonymous_namespace_disconnect(
                level.add(LEVEL_INFO_DESC_LIST),
                removed,
            );
        }
    }
}

/// Numeric IDs also occur in saved games and remote lobby commands.
pub(crate) unsafe extern "C" fn available(layout: i32) -> bool {
    match layout {
        0 | 1 => true,
        2 | 3 => unsafe {
            crate::internal::modloading::rules("deathmatch", [b"map_clean", b"map_weapon_sites"])
                .is_some_and(|[clean, sites]| clean == 1. && (layout == 2 || sites >= 1.))
        },
        _ => false,
    }
}

// LobbyLayouts::PlaceWeapons
pub(crate) unsafe extern "C" fn lobby_layouts_place_weapons(graph: Ptr) {
    unsafe {
        // No random state, machine-specific paths or runtime item replication.
        let plan = spawn::PickupPlan::new(&crate::internal::modloading::prefixed_rules(
            "deathmatch",
            b"map_",
        ));
        if plan.sites == 0 {
            return;
        }
        // Stable map items participate in Build saves and normal weapon settings.
        let positions_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_4)));
        let positions = positions_storage.create(|dst| {
            ffi::lobby_layouts_anonymous_namespace_pickup_sites(dst, graph);
        });
        {
            let mut i: u64 = 0i32 as u64;
            while i < view::elements::<12>(positions).len().min(plan.sites as u64) {
                'body_1: {
                    let Some(category_id) = plan.choose(
                        crate::text::bytes(graph.add(SCENE_GRAPH_LEVEL_NAME)),
                        i as usize,
                    ) else {
                        break 'body_1;
                    };
                    let id = category_id.as_ptr().cast_mut().cast();
                    let category: Ptr = {
                        let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::weapon_categories_find(tmp.create(|dst| {
                            ffi::init_basic_string_2(dst, id);
                        }))
                    };
                    if category.is_null()
                        || view::elements::<136>(category.add(CATEGORY_SKINS)).is_empty()
                    {
                        break 'body_1;
                    }
                    let item_storage =
                        std::pin::pin!(Storage::<48>::new(Some(ffi::drop_entity_description)));
                    let item = item_storage.create(|dst| {
                        ffi::init_entity_description(dst);
                    });
                    {
                        let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
                        ffi::entity_description_add_entity_type(
                            item,
                            EDF_ENTITY_TYPE,
                            tmp_2.put(ITEM_OBJECT),
                        );
                    }
                    ffi::entity_description_add_string(
                        item,
                        EDF_FILE_PATH,
                        (view::elements::<136>(category.add(CATEGORY_SKINS)).first).add(SKIN_PATH),
                    );
                    {
                        let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
                        let tmp_4 = std::pin::pin!(Storage::<12>::new(None));
                        ffi::entity_description_add_vec3(
                            item,
                            EDF_TRANSLATION,
                            tmp_4.create(|dst| {
                                view::Components::<3>::load(view::elements::<12>(positions).get(i))
                                    .add(view::Components::<3>::load(tmp_3.create(|dst| {
                                        (view::Components::<3>([
                                            (0i32 as f32),
                                            0.25f32,
                                            (0i32 as f32),
                                        ]))
                                        .store(dst);
                                    })))
                                    .store(dst);
                            }),
                        );
                    }
                    ffi::map_editor_add_entity_from_desc(graph, item, true);
                }
                i = i.wrapping_add(1u64);
            }
        }
    }
}
