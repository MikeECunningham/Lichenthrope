//! XML/level_loader from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: level_loader.cpp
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
#[path = "bindings/level_loader.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text, copy_bytes, view, zero_bytes};

const SCENE_GRAPH_TERRAIN_OBJECT: usize = 264;
const CAMERA_OBJECT_CONTROLLED: usize = 648;
const CAMERA_OBJECT_HAS_POSITION_INITIALIZED: usize = 713;
const ID_AND_TYPE_ID: usize = 0;
const ID_AND_TYPE_TYPE: usize = 4;
const ID_AND_TYPE_COUNTER: usize = 16;
const ID_AND_TYPE_DESC: usize = 8;
const ENTITY_DESCRIPTION_CHILDREN: usize = 0;
const ENTITY_DESCRIPTION_FIELD_DATA: usize = 8;
const GRAPHICS_WINDOW_DIMS: usize = 1748;
const TEXT_METRICS_BOUNDS: usize = 8;
const LEVEL_INFO_SHADOWS: usize = 776;
const LEVEL_INFO_SPM: usize = 680;
const ENGINE_LOAD_SCREEN_TIP: usize = 4600;
const LEVEL_INFO_SCRIPT: usize = 128;
const PAIR_FIRST: usize = 0;
const PAIR_SECOND: usize = 32;
const LEVEL_INFO_SCRIPT_PATHS: usize = 728;
const SCENE_GRAPH_LEVEL_PATH: usize = 712;
const SCENE_GRAPH_LEVEL_HAS_BEEN_PREVIOUSLY_SAVED: usize = 4820;
const SCENE_GRAPH_LEVEL_NAME: usize = 4824;
const LEVEL_INFO_LEVEL_NAME: usize = 32;
const SCENE_GRAPH_LEVEL_VISIBLE_NAME: usize = 4856;
const LEVEL_INFO_VISIBLE_NAME: usize = 224;
const SCENE_GRAPH_LEVEL_VISIBLE_DESCRIPTION: usize = 4888;
const LEVEL_INFO_VISIBLE_DESCRIPTION: usize = 256;
const GRAPHICS_POST_SHADER_NAME: usize = 1464;
const LEVEL_INFO_SHADER: usize = 96;
const LEVEL_INFO_TERRAIN_INFO: usize = 376;
const TERRAIN_INFO_MINIMAL: usize = 0;
const TERRAIN_INFO_COLORMAP: usize = 40;
const LEVEL_INFO_DESC_LIST: usize = 656;
const SCENE_GRAPH_MAP_EDITOR: usize = 32;
const LEVEL_INFO_SKY_INFO: usize = 600;
const CAMERA_M_CAMERA_OBJECT: usize = 1240;
const SCENE_GRAPH_LEVEL: usize = 40;
const LEVEL_INFO_OUT_OF_DATE_INFO: usize = 592;
const OUT_OF_DATE_INFO_NAV_MESH: usize = 2;
const GRAPHICS_NAV_MESH_OUT_OF_DATE: usize = 1720;
const GRAPHICS_NAV_MESH_OUT_OF_DATE_CHUNK: usize = 1724;
const LEVEL_INFO_NAV_MESH_PARAMETERS: usize = 312;
const NAV_MESH_PARAMETERS_GENERATE: usize = 0;
const SCENE_GRAPH_ITEM_OBJECTS: usize = 13408;
const OBJECT_CREATED_ON_THE_FLY: usize = 225;
const LEVEL_INFO_AMBIENT_SOUNDS: usize = 288;
const TERRAIN_INFO_HEIGHTMAP: usize = 8;
const TERRAIN_INFO_SHADER_EXTRA: usize = 136;
const TERRAIN_INFO_WEIGHTMAP: usize = 72;
const TERRAIN_INFO_MODEL_OVERRIDE: usize = 104;
const TERRAIN_INFO_DETAIL_MAP_INFO: usize = 168;
const DETAIL_MAP_INFO_COLORPATH: usize = 0;
const DETAIL_MAP_INFO_NORMALPATH: usize = 32;
const DETAIL_MAP_INFO_MATERIALPATH: usize = 64;
const TERRAIN_INFO_DETAIL_OBJECT_INFO: usize = 192;
const DETAIL_OBJECT_LAYER_OBJ_PATH: usize = 0;
const DETAIL_OBJECT_LAYER_WEIGHT_PATH: usize = 32;
const DETAIL_OBJECT_LAYER_NORMAL_CONFORM: usize = 68;
const DETAIL_OBJECT_LAYER_DENSITY: usize = 64;
const DETAIL_OBJECT_LAYER_MIN_EMBED: usize = 72;
const DETAIL_OBJECT_LAYER_MAX_EMBED: usize = 76;
const DETAIL_OBJECT_LAYER_MIN_SCALE: usize = 80;
const DETAIL_OBJECT_LAYER_MAX_SCALE: usize = 84;
const DETAIL_OBJECT_LAYER_VIEW_DIST: usize = 88;
const DETAIL_OBJECT_LAYER_JITTER_DEGREES: usize = 92;
const DETAIL_OBJECT_LAYER_OVERBRIGHT: usize = 96;
const DETAIL_OBJECT_LAYER_TINT_WEIGHT: usize = 100;
const DETAIL_OBJECT_LAYER_COLLISION_TYPE: usize = 104;
const PATH_SOURCE: usize = 4100;
const LEVEL_LOADING_SCREEN: usize = 80;
const LOADING_SCREEN_IMAGE: usize = 0;
const LEVEL_NAV_MESH_PARAMETERS: usize = 52;
const AMBIENT_TRIANGLE_PATH: usize = 0;
const SPAWNER_ITEM_DISPLAY_NAME: usize = 32;
const SPAWNER_ITEM_PATH: usize = 64;
const SPAWNER_ITEM_THUMBNAIL_PATH: usize = 96;
const K_EDITOR_CAMERA: u32 = 1u32;
const INFO: u32 = 4u32;
const GROUP: u32 = 29u32;
const PREFAB: u32 = 43u32;
const MOVEMENT_OBJECT: u32 = 21u32;
const EDF_ENTITY_TYPE: u32 = 0u32;
const EDF_ID: u32 = 8u32;
const ERROR: u32 = 16u32;
const TERRAIN_TYPE: u32 = 11u32;
const WARNING: u32 = 8u32;
const ORIGINAL: u32 = 0u32;
const BARE: u32 = 1u32;
const PV_P: u32 = 2u32;
const PV_P_WEAPONS: u32 = 3u32;
const K_ANY_PATH: u32 = 31u32;
const EDF_FILE_PATH: u32 = 9u32;
const FINALIZE_LOADED_CONNECTIONS: u32 = 6u32;
const STATIC_VALUE: u32 = 1u32;
const PLANT: u32 = 2u32;
const K_MOD_PATHS: u32 = 4u32;
const K_DATA_PATHS: u32 = 1u32;
const K_SAVE_IN_PLACE: u32 = 0u32;
const K_SAVE_AS: u32 = 1u32;
const ENV_OBJECT: u32 = 20u32;
const AMBIENT_SOUND_OBJECT: u32 = 34u32;
const ITEM_OBJECT: u32 = 32u32;
const DECAL_OBJECT: u32 = 24u32;
const HOTSPOT_OBJECT: u32 = 26u32;
const NO_TYPE: u32 = 1u32;

// Missing definitions would leave unresolved attachments and incomplete
// actors in the scene. Inspect the descriptions after applying the variant.
unsafe fn check_placements(descriptions: Ptr) -> Result<(), String> {
    use crate::internal::{filesystem::locate, modloading::missing_map_asset};
    let mut checked = std::collections::HashSet::new();
    let mut lists = vec![descriptions];
    unsafe {
        while let Some(list) = lists.pop() {
            let entries = view::elements::<48>(list);
            for i in 0..entries.len() {
                let entry = entries.get(i);
                let children = entry.add(ENTITY_DESCRIPTION_CHILDREN);
                if !view::elements::<48>(children).is_empty() {
                    lists.push(children);
                }
                let field = ffi::entity_description_get_field(entry, EDF_ENTITY_TYPE);
                if field.is_null() {
                    continue;
                }
                let mut kind = 0u32;
                ffi::entity_description_field_read_int(field, (&raw mut kind).cast());
                if !matches!(kind, MOVEMENT_OBJECT | ITEM_OBJECT | DECAL_OBJECT) {
                    continue;
                }
                let file = ffi::entity_description_get_field(entry, EDF_FILE_PATH);
                if file.is_null() {
                    continue;
                }
                let path =
                    view::elements::<1>(file.add(ENTITY_DESCRIPTION_FIELD_DATA)).read_slice::<u8>();
                if path.is_empty() || !checked.insert(path) {
                    continue;
                }
                let name = std::ffi::CString::new(path).map_err(|_| "Invalid object path")?;
                if !locate(&name, K_ANY_PATH as i32, false).valid() {
                    return Err(missing_map_asset("object definition", path, false));
                }
            }
        }
        Ok(())
    }
}

unsafe fn check_terrain_layers(terrain: Ptr) -> Result<(), String> {
    // A missing terrain array slice is fatal after allocation. Use the
    // renderer's resolver, including DDS/CRN-only Workshop packages.
    use crate::internal::filesystem::{image_available, locate};
    use crate::internal::modloading::missing_map_asset;
    use std::ffi::CString;
    unsafe {
        let check_image = |path| {
            let name = view::characters(path);
            if name.is_empty() || !image_available(std::ffi::CStr::from_ptr(name.first.cast())) {
                return Err(missing_map_asset(
                    "terrain texture",
                    crate::text::bytes(path),
                    true,
                ));
            }
            Ok(())
        };
        check_image(terrain.add(TERRAIN_INFO_COLORMAP))?;
        let minimal = terrain.add(TERRAIN_INFO_MINIMAL).cast::<bool>().read();
        let height = crate::text::bytes(terrain.add(TERRAIN_INFO_HEIGHTMAP));
        let found = |suffix: &[u8], paths: u32| {
            CString::new([height, suffix].concat())
                .is_ok_and(|name| locate(&name, paths as i32, false).valid())
        };
        // Full terrain needs both resolutions if only the caches were bundled.
        if !found(b"", K_DATA_PATHS | K_MOD_PATHS)
            && (height.is_empty()
                || !found(b"_hmcache_scaled", K_ANY_PATH)
                || (!minimal && !found(b"_hmcache", K_ANY_PATH)))
        {
            return Err(missing_map_asset("heightmap", height, false));
        }
        if minimal {
            return Ok(());
        }
        let layers = view::elements::<96>(terrain.add(TERRAIN_INFO_DETAIL_MAP_INFO));
        if layers.len() < 4 {
            return Err("This map needs at least four terrain detail layers.".into());
        }
        for i in 0..layers.len() {
            for field in [DETAIL_MAP_INFO_COLORPATH, DETAIL_MAP_INFO_NORMALPATH] {
                check_image(layers.get(i).add(field))?;
            }
        }
        Ok(())
    }
}

// LoadTerrain
pub(crate) unsafe extern "C" fn load_terrain(s: Ptr, ti: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::add_loading_text(tmp.create(|dst| {
                ffi::init_basic_string(dst, c_text(c"Loading terrain object..."));
            }));
        }
        let mut terrain_object: Ptr = NULL;
        {
            let _p86 = crate::graphics::frame_timers::zone(c"Creating terrain object");
            terrain_object = ffi::new_terrain_object(ti);
        }
        ffi::object_set_id(terrain_object, 0i32);
        {
            let _p91 = crate::graphics::frame_timers::zone(c"Adding terrain object to scenegraph");
            ffi::scene_graph_add_object(s, terrain_object);
        }
        *s.add(SCENE_GRAPH_TERRAIN_OBJECT).cast::<Ptr>() = terrain_object;
        {
            let _p96 = crate::graphics::frame_timers::zone(c"Preparing terrain physics");
            ffi::terrain_object_prepare_physics_mesh(terrain_object);
        }
    }
}

// AddCamera
pub(crate) unsafe extern "C" fn add_camera(s: Ptr) {
    unsafe {
        let new_object: Ptr = ffi::new_editor_camera_object();
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            ffi::object_set_translation(
                new_object,
                tmp.create(|dst| {
                    (view::Components::<3>([(0i32 as f32), (0i32 as f32), (0i32 as f32)]))
                        .store(dst);
                }),
            );
        }
        *new_object.add(CAMERA_OBJECT_CONTROLLED).cast::<bool>() = true;
        *new_object
            .add(CAMERA_OBJECT_HAS_POSITION_INITIALIZED)
            .cast::<bool>() = false;
        ffi::scene_graph_add_object(s, new_object);
        ffi::camera_set_camera_object(ffi::active_cameras_get(), new_object);
        ffi::camera_set_flags(ffi::active_cameras_get(), K_EDITOR_CAMERA as i32);
    }
}

// LoadAll
pub(crate) unsafe extern "C" fn load_all(path_set: Ptr, sound: Ptr) {
    unsafe {
        let skeleton_paths_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_list)));
        let skeleton_paths = skeleton_paths_storage.create(|dst| {
            ffi::init_list(dst);
        });
        {
            let range1: Ptr = path_set;
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::set_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::set_end(dst, range1);
            });
            while ffi::std_different(begin1, end1) {
                {
                    let entry: Ptr = ffi::rb_tree_const_iterator_star(begin1);
                    {
                        let space_pos: i32 = ffi::basic_string_find(entry, 32i8) as i32;
                        let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let type_value: Ptr = tmp.create(|dst| {
                            ffi::basic_string_substr(dst, entry, 0i32 as u64, space_pos as u64);
                        });
                        let tmp_2 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let path: Ptr = tmp_2.create(|dst| {
                            ffi::basic_string_substr(
                                dst,
                                entry,
                                space_pos.wrapping_add(1i32) as u64,
                                view::characters(entry)
                                    .len()
                                    .wrapping_sub(space_pos.wrapping_add(1i32) as u64),
                            );
                        });
                        let k_buf_size: i32 = 1024i32;
                        let buf_storage = std::pin::pin!(Storage::<1024>::new(None));
                        let buf = buf_storage.zeroed();
                        ffi::format_string(
                            buf,
                            k_buf_size,
                            c_text(c"Loading %s from %s"),
                            view::characters(type_value).first,
                            view::characters(path).first,
                        );
                        let _p120 = crate::graphics::frame_timers::label_zone(buf);
                        {
                            match *(view::characters(type_value).get(0i32 as u64)).cast::<i8>()
                                as i32
                            {
                                key if key == (97i8 as i32) => {
                                    match *(view::characters(type_value).get(1i32 as u64))
                                        .cast::<i8>()
                                        as i32
                                    {
                                        key if key == (109i8 as i32) => {
                                            if ffi::std_equal(type_value, c_text(c"ambient_sound"))
                                            {
                                                {
                                                    let tmp_3 = std::pin::pin!(Storage::<16>::new(
                                                        Some(ffi::drop_asset_ref,)
                                                    ));
                                                    tmp_3.create(|dst| {
                                                        ffi::asset_manager_load_sync(
                                                            dst,
                                                            ffi::engine_get_asset_manager(
                                                                ffi::engine_instance(),
                                                            ),
                                                            path,
                                                        );
                                                    });
                                                }
                                            }
                                        }
                                        key if key == (110i8 as i32) => {
                                            if ffi::std_equal(type_value, c_text(c"animation")) {
                                                {
                                                    let tmp_4 = std::pin::pin!(Storage::<16>::new(
                                                        Some(ffi::drop_asset_ref_2,)
                                                    ));
                                                    tmp_4.create(|dst| {
                                                        ffi::asset_manager_load_sync_2(
                                                            dst,
                                                            ffi::engine_get_asset_manager(
                                                                ffi::engine_instance(),
                                                            ),
                                                            path,
                                                        );
                                                    });
                                                }
                                            }
                                        }
                                        key if key == (116i8 as i32) => {
                                            if ffi::std_equal(type_value, c_text(c"attack")) {
                                                {
                                                    let tmp_5 = std::pin::pin!(Storage::<16>::new(
                                                        Some(ffi::drop_asset_ref_3,)
                                                    ));
                                                    tmp_5.create(|dst| {
                                                        ffi::asset_manager_load_sync_3(
                                                            dst,
                                                            ffi::engine_get_asset_manager(
                                                                ffi::engine_instance(),
                                                            ),
                                                            path,
                                                        );
                                                    });
                                                }
                                            }
                                        }
                                        _ => {}
                                    }
                                }
                                key if key == (99i8 as i32) => {
                                    if ffi::std_equal(type_value, c_text(c"character")) {
                                        {
                                            let tmp_6 = std::pin::pin!(Storage::<16>::new(Some(
                                                ffi::drop_asset_ref_4
                                            )));
                                            tmp_6.create(|dst| {
                                                ffi::asset_manager_load_sync_4(
                                                    dst,
                                                    ffi::engine_get_asset_manager(
                                                        ffi::engine_instance(),
                                                    ),
                                                    path,
                                                );
                                            });
                                        }
                                    }
                                }
                                key if key == (100i8 as i32) => {
                                    if ffi::std_equal(type_value, c_text(c"decal")) {
                                        {
                                            let tmp_7 = std::pin::pin!(Storage::<16>::new(Some(
                                                ffi::drop_asset_ref_5
                                            )));
                                            tmp_7.create(|dst| {
                                                ffi::asset_manager_load_sync_5(
                                                    dst,
                                                    ffi::engine_get_asset_manager(
                                                        ffi::engine_instance(),
                                                    ),
                                                    path,
                                                );
                                            });
                                        }
                                    }
                                }
                                key if key == (102i8 as i32) => {
                                    if ffi::std_equal(type_value, c_text(c"font")) {
                                        ffi::font_renderer_pre_load_font(
                                            ffi::font_renderer_instance(),
                                            path,
                                        );
                                    }
                                }
                                key if key == (104i8 as i32) => {}
                                key if key == (105i8 as i32) => {
                                    if ffi::std_equal(type_value, c_text(c"image_sample")) {
                                        {
                                            let tmp_8 = std::pin::pin!(Storage::<16>::new(Some(
                                                ffi::drop_asset_ref_6
                                            )));
                                            tmp_8.create(|dst| {
                                                ffi::asset_manager_load_sync_6(
                                                    dst,
                                                    ffi::engine_get_asset_manager(
                                                        ffi::engine_instance(),
                                                    ),
                                                    path,
                                                );
                                            });
                                        }
                                    }
                                }
                                key if key == (108i8 as i32) => {}
                                key if key == (109i8 as i32) => {
                                    match *(view::characters(type_value).get(1i32 as u64))
                                        .cast::<i8>()
                                        as i32
                                    {
                                        key if key == (97i8 as i32) => {
                                            if ffi::std_equal(type_value, c_text(c"material")) {
                                                {
                                                    let tmp_9 = std::pin::pin!(Storage::<16>::new(
                                                        Some(ffi::drop_asset_ref_7,)
                                                    ));
                                                    tmp_9.create(|dst| {
                                                        ffi::asset_manager_load_sync_7(
                                                            dst,
                                                            ffi::engine_get_asset_manager(
                                                                ffi::engine_instance(),
                                                            ),
                                                            path,
                                                        );
                                                    });
                                                }
                                            }
                                        }
                                        key if key == (111i8 as i32) => {}
                                        _ => {}
                                    }
                                }
                                key if key == (111i8 as i32) => {}
                                key if key == (112i8 as i32) => {
                                    if ffi::std_equal(type_value, c_text(c"particle")) {
                                        {
                                            let tmp_10 = std::pin::pin!(Storage::<16>::new(Some(
                                                ffi::drop_asset_ref_8
                                            )));
                                            tmp_10.create(|dst| {
                                                ffi::asset_manager_load_sync_8(
                                                    dst,
                                                    ffi::engine_get_asset_manager(
                                                        ffi::engine_instance(),
                                                    ),
                                                    path,
                                                );
                                            });
                                        }
                                    }
                                }
                                key if key == (115i8 as i32) => {
                                    match *(view::characters(type_value).get(1i32 as u64))
                                        .cast::<i8>()
                                        as i32
                                    {
                                        key if key == (99i8 as i32) => {}
                                        key if key == (104i8 as i32) => {}
                                        key if key == (107i8 as i32) => {
                                            if ffi::std_equal(type_value, c_text(c"skeleton")) {
                                                {
                                                    let tmp_11 =
                                                        std::pin::pin!(Storage::<16>::new(Some(
                                                            ffi::drop_asset_ref_9,
                                                        )));
                                                    tmp_11.create(|dst| {
                                                        ffi::asset_manager_load_sync_9(
                                                            dst,
                                                            ffi::engine_get_asset_manager(
                                                                ffi::engine_instance(),
                                                            ),
                                                            path,
                                                        );
                                                    });
                                                }
                                                ffi::list_push_back(skeleton_paths, path);
                                            }
                                        }
                                        key if key == (111i8 as i32) => {
                                            if ffi::std_equal(type_value, c_text(c"sound")) {
                                                ffi::threaded_sound_load_sound_file(sound, path);
                                            } else {
                                                if ffi::std_equal(type_value, c_text(c"soundgroup"))
                                                {
                                                    {
                                                        let tmp_12 =
                                                            std::pin::pin!(Storage::<16>::new(
                                                                Some(ffi::drop_asset_ref_10,)
                                                            ));
                                                        tmp_12.create(|dst| {
                                                            ffi::asset_manager_load_sync_10(
                                                                dst,
                                                                ffi::engine_get_asset_manager(
                                                                    ffi::engine_instance(),
                                                                ),
                                                                path,
                                                            );
                                                        });
                                                    }
                                                }
                                            }
                                        }
                                        key if key == (121i8 as i32) => {
                                            if ffi::std_equal(
                                                type_value,
                                                c_text(c"synced_animation"),
                                            ) {
                                                {
                                                    let tmp_13 =
                                                        std::pin::pin!(Storage::<16>::new(Some(
                                                            ffi::drop_asset_ref_11,
                                                        )));
                                                    tmp_13.create(|dst| {
                                                        ffi::asset_manager_load_sync_11(
                                                            dst,
                                                            ffi::engine_get_asset_manager(
                                                                ffi::engine_instance(),
                                                            ),
                                                            path,
                                                        );
                                                    });
                                                }
                                            }
                                        }
                                        _ => {}
                                    }
                                }
                                key if key == (116i8 as i32) => {}
                                key if key == (118i8 as i32) => {
                                    if ffi::std_equal(type_value, c_text(c"voice")) {
                                        {
                                            let tmp_14 = std::pin::pin!(Storage::<16>::new(Some(
                                                ffi::drop_asset_ref_12
                                            )));
                                            tmp_14.create(|dst| {
                                                ffi::asset_manager_load_sync_12(
                                                    dst,
                                                    ffi::engine_get_asset_manager(
                                                        ffi::engine_instance(),
                                                    ),
                                                    path,
                                                );
                                            });
                                        }
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                }
                ffi::rb_tree_const_iterator_next(begin1);
            }
        }
        {
            crate::logging::Line::new(INFO, b"__", b"level_loader.cpp", 221)
                .bytes(b"Finished loading path set")
                .newline();
        }
    }
}

// IDAndType_CompareID
pub(crate) unsafe extern "C" fn id_and_type_compare_id(a: Ptr, b: Ptr) -> i32 {
    unsafe {
        let a_ptr: Ptr = a;
        let b_ptr: Ptr = b;
        let mut cmp: i32 = (*a_ptr.add(ID_AND_TYPE_ID).cast::<i32>())
            .wrapping_sub(*b_ptr.add(ID_AND_TYPE_ID).cast::<i32>());
        if cmp == 0i32 {
            // We add to the type value, so that we have space to prioritize special types
            let mut a_val: i32 =
                (*a_ptr.add(ID_AND_TYPE_TYPE).cast::<u32>() as i32).wrapping_add(3i32);
            let mut b_val: i32 =
                (*b_ptr.add(ID_AND_TYPE_TYPE).cast::<u32>() as i32).wrapping_add(3i32);
            // We override group and prefab to be prioritized first, unknown why.
            if (*a_ptr.add(ID_AND_TYPE_TYPE).cast::<u32>() as i32) == (GROUP as i32) {
                a_val = 0i32;
            }
            if (*b_ptr.add(ID_AND_TYPE_TYPE).cast::<u32>() as i32) == (GROUP as i32) {
                b_val = 0i32;
            }
            if (*a_ptr.add(ID_AND_TYPE_TYPE).cast::<u32>() as i32) == (PREFAB as i32) {
                a_val = 1i32;
            }
            if (*b_ptr.add(ID_AND_TYPE_TYPE).cast::<u32>() as i32) == (PREFAB as i32) {
                b_val = 1i32;
            }
            // We prioritize movement_object, because there have been cases where it loses its id, breaking dialogues
            if (*a_ptr.add(ID_AND_TYPE_TYPE).cast::<u32>() as i32) == (MOVEMENT_OBJECT as i32) {
                a_val = 2i32;
            }
            if (*b_ptr.add(ID_AND_TYPE_TYPE).cast::<u32>() as i32) == (MOVEMENT_OBJECT as i32) {
                b_val = 2i32;
            }
            cmp = a_val.wrapping_sub(b_val);
            if cmp == 0i32 {
                return (*a_ptr.add(ID_AND_TYPE_COUNTER).cast::<u32>())
                    .wrapping_sub(*b_ptr.add(ID_AND_TYPE_COUNTER).cast::<u32>())
                    as i32;
            }
        }
        cmp
    }
}

// ExtractFlatList

// Finds entity IDs that are used more than once, and replaces repeats with -1 so they will be automatically reassigned
pub(crate) unsafe extern "C" fn extract_flat_list(desc_list: Ptr, id_used: Ptr) {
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
                    let it: Ptr = view::cursor(begin1);
                    {
                        ffi::vector_resize(
                            id_used,
                            (view::elements::<24>(id_used).len()).wrapping_add(1i32 as u64),
                        );
                        let id_and_type: Ptr = view::elements::<24>(id_used).back();
                        *id_and_type.add(ID_AND_TYPE_DESC).cast::<Ptr>() = it;
                        ffi::entity_description_field_read_int(
                            ffi::entity_description_get_editable_field(
                                *id_and_type.add(ID_AND_TYPE_DESC).cast::<Ptr>(),
                                EDF_ENTITY_TYPE,
                            ),
                            id_and_type.add(ID_AND_TYPE_TYPE),
                        );
                        ffi::entity_description_field_read_int(
                            ffi::entity_description_get_editable_field(
                                *id_and_type.add(ID_AND_TYPE_DESC).cast::<Ptr>(),
                                EDF_ID,
                            ),
                            id_and_type.add(ID_AND_TYPE_ID),
                        );
                        *id_and_type.add(ID_AND_TYPE_COUNTER).cast::<u32>() =
                            view::elements::<24>(id_used).len() as u32;
                        if !(view::elements::<48>(
                            (*id_and_type.add(ID_AND_TYPE_DESC).cast::<Ptr>())
                                .add(ENTITY_DESCRIPTION_CHILDREN),
                        )
                        .is_empty())
                        {
                            ffi::extract_flat_list(
                                (*id_and_type.add(ID_AND_TYPE_DESC).cast::<Ptr>())
                                    .add(ENTITY_DESCRIPTION_CHILDREN),
                                id_used,
                            );
                        }
                    }
                }
                view::advance_cursor(begin1, 48);
            }
        }
    }
}

// SetDescID
pub(crate) unsafe extern "C" fn set_desc_id(desc: Ptr, id: i32) {
    unsafe {
        let edf: Ptr = ffi::entity_description_get_editable_field(desc, EDF_ID);
        if !edf.is_null() {
            ffi::vector_clear(edf.add(ENTITY_DESCRIPTION_FIELD_DATA));
            ffi::entity_description_field_write_int(edf, id);
        } else {
            {
                crate::logging::Line::new(ERROR, b"__", b"level_loader.cpp", 294)
                    .bytes(b"EDF_ID object returned is NULL, unexpected behaviour")
                    .newline();
            }
        }
    }
}

// FixDuplicateIDs
pub(crate) unsafe extern "C" fn fix_duplicate_i_ds(desc_list: Ptr, has_terrain: bool) {
    unsafe {
        let id_used_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let id_used = id_used_storage.create(|dst| {
            ffi::init_vector(dst);
        });
        ffi::extract_flat_list(desc_list, id_used);
        if !(view::elements::<24>(id_used).is_empty()) {
            let terrain_desc_storage =
                std::pin::pin!(Storage::<48>::new(Some(ffi::drop_entity_description)));
            let terrain_desc = terrain_desc_storage.create(|dst| {
                ffi::init_entity_description(dst);
            });
            if has_terrain {
                let terrain_id_and_type_storage = std::pin::pin!(Storage::<24>::new(None));
                let terrain_id_and_type = terrain_id_and_type_storage.create(|dst| {
                    zero_bytes(dst, 24);
                });
                *terrain_id_and_type.add(ID_AND_TYPE_ID).cast::<i32>() = 0i32;
                *terrain_id_and_type.add(ID_AND_TYPE_COUNTER).cast::<u32>() = 0i32 as u32;
                *terrain_id_and_type.add(ID_AND_TYPE_TYPE).cast::<u32>() = TERRAIN_TYPE;
                *terrain_id_and_type.add(ID_AND_TYPE_DESC).cast::<Ptr>() = terrain_desc;
                ffi::vector_push_back(id_used, terrain_id_and_type);
            }
            // Reserve authored IDs across all nested groups before an
            // unnumbered camera or placeholder can claim a later actor's ID.
            let entries = view::elements::<24>(id_used);
            let id = |i| entries.get(i).add(ID_AND_TYPE_ID).cast::<i32>();
            if (0..entries.len()).any(|i| id(i).read() == -1) {
                let reserved: std::collections::HashSet<_> =
                    (0..entries.len()).map(|i| id(i).read()).collect();
                let mut next = 0;
                for i in 0..entries.len() {
                    if id(i).read() != -1 {
                        continue;
                    }
                    while reserved.contains(&next) {
                        next += 1;
                    }
                    let desc = entries.get(i).add(ID_AND_TYPE_DESC).cast::<Ptr>().read();
                    ffi::set_desc_id(desc, next);
                    id(i).write(next);
                    next += 1;
                }
            }
            ffi::qsort(
                view::elements::<24>(id_used).get(0i32 as u64),
                view::elements::<24>(id_used).len(),
                24u64,
                crate::xml::level_loader::id_and_type_compare_id as *const () as Ptr,
            );
            let mut free_index: i32 = 1i32;
            let mut free_id: i32 = 1i32.wrapping_neg();
            {
                let mut i: i32 = 1i32;
                let len: i32 = view::elements::<24>(id_used).len() as i32;
                while i < len {
                    {
                        if *((view::elements::<24>(id_used).get(i.wrapping_sub(1i32) as u64))
                            .add(ID_AND_TYPE_ID))
                        .cast::<i32>()
                            == *((view::elements::<24>(id_used).get(i as u64)).add(ID_AND_TYPE_ID))
                                .cast::<i32>()
                        {
                            while (free_index != len)
                                && ((*((view::elements::<24>(id_used).get(free_index as u64))
                                    .add(ID_AND_TYPE_ID))
                                .cast::<i32>()
                                    < (*((view::elements::<24>(id_used)
                                        .get(free_index.wrapping_sub(1i32) as u64))
                                    .add(ID_AND_TYPE_ID))
                                    .cast::<i32>())
                                    .wrapping_add(2i32))
                                    || (*((view::elements::<24>(id_used).get(free_index as u64))
                                        .add(ID_AND_TYPE_ID))
                                    .cast::<i32>()
                                        < free_id.wrapping_add(2i32)))
                            {
                                free_id = *((view::elements::<24>(id_used).get(free_index as u64))
                                    .add(ID_AND_TYPE_ID))
                                .cast::<i32>();
                                free_index = free_index.wrapping_add(1i32);
                            }
                            free_id = free_id.wrapping_add(1i32);
                            if ((*((view::elements::<24>(id_used).get(i.wrapping_sub(1i32) as u64))
                                .add(ID_AND_TYPE_TYPE))
                            .cast::<u32>() as i32)
                                == (GROUP as i32))
                                || ((*((view::elements::<24>(id_used)
                                    .get(i.wrapping_sub(1i32) as u64))
                                .add(ID_AND_TYPE_TYPE))
                                .cast::<u32>() as i32)
                                    == (PREFAB as i32))
                            {
                                {
                                    crate::logging::Line::new(
                                        WARNING,
                                        b"__",
                                        b"level_loader.cpp",
                                        322,
                                    )
                                    .bytes(b"Object loaded of type ")
                                    .number(
                                        ((view::elements::<24>(id_used)
                                            .get(i.wrapping_sub(1i32) as u64))
                                        .add(ID_AND_TYPE_TYPE))
                                        .cast::<i32>()
                                        .read(),
                                    )
                                    .bytes(b" is changing id from ")
                                    .number(
                                        ((view::elements::<24>(id_used)
                                            .get(i.wrapping_sub(1i32) as u64))
                                        .add(ID_AND_TYPE_ID))
                                        .cast::<i32>()
                                        .read(),
                                    )
                                    .bytes(b" to ")
                                    .number((free_id) as i32)
                                    .bytes(b" due to collision.")
                                    .newline();
                                }
                                ffi::set_desc_id(
                                    *((view::elements::<24>(id_used)
                                        .get(i.wrapping_sub(1i32) as u64))
                                    .add(ID_AND_TYPE_DESC))
                                    .cast::<Ptr>(),
                                    free_id,
                                );
                            } else {
                                {
                                    crate::logging::Line::new(
                                        WARNING,
                                        b"__",
                                        b"level_loader.cpp",
                                        325,
                                    )
                                    .bytes(b"Object loaded of type ")
                                    .number(
                                        ((view::elements::<24>(id_used).get(i as u64))
                                            .add(ID_AND_TYPE_TYPE))
                                        .cast::<i32>()
                                        .read(),
                                    )
                                    .bytes(b" is changing id from ")
                                    .number(
                                        ((view::elements::<24>(id_used).get(i as u64))
                                            .add(ID_AND_TYPE_ID))
                                        .cast::<i32>()
                                        .read(),
                                    )
                                    .bytes(b" to ")
                                    .number((free_id) as i32)
                                    .bytes(b" due to collision.")
                                    .newline();
                                }
                                ffi::set_desc_id(
                                    *((view::elements::<24>(id_used).get(i as u64))
                                        .add(ID_AND_TYPE_DESC))
                                    .cast::<Ptr>(),
                                    free_id,
                                );
                            }
                        }
                    }
                    i = i.wrapping_add(1i32);
                }
            }
        }
    }
}

// AnalyzeForLineBreaks
pub(crate) unsafe extern "C" fn analyze_for_line_breaks(str_value: Ptr, len: i32) {
    unsafe {
        let _font_renderer: Ptr = ffi::font_renderer_instance();
        let font_size: i32 = {
            crate::math::scalar::maximum::<i32>(
                18i32,
                crate::math::scalar::minimum::<i32>(
                    (*ffi::graphics_instance()
                        .add(GRAPHICS_WINDOW_DIMS)
                        .wrapping_add(4)
                        .cast::<i32>())
                    .wrapping_div(30i32),
                    (*ffi::graphics_instance()
                        .add(GRAPHICS_WINDOW_DIMS)
                        .cast::<i32>())
                    .wrapping_div(50i32),
                ),
            )
        };
        let metrics_storage = std::pin::pin!(Storage::<28>::new(None));
        let metrics = {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            metrics_storage.create(|dst| {
                ffi::as_text_context_as_get_text_atlas_metrics(
                    dst,
                    ffi::global_g_as_text_context(),
                    tmp_4.create(|dst| {
                        ffi::init_basic_string(dst, crate::c_text(crate::globals::FONT_PATH));
                    }),
                    font_size,
                    0i32,
                    tmp_5.create(|dst| {
                        ffi::init_basic_string(dst, str_value);
                    }),
                );
            })
        };
        let threshold: f32 = {
            crate::math::scalar::minimum::<i32>(
                font_size.wrapping_mul(40i32),
                (*ffi::graphics_instance()
                    .add(GRAPHICS_WINDOW_DIMS)
                    .cast::<i32>())
                .wrapping_sub(100i32),
            ) as f32
        };
        let final_value_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let final_value = final_value_storage.create(|dst| {
            ffi::init_basic_string_2(dst);
        });
        let first_line_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let first_line = first_line_storage.create(|dst| {
            ffi::init_basic_string(dst, str_value);
        });
        let second_line_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let second_line = second_line_storage.create(|dst| {
            ffi::init_basic_string_2(dst);
        });
        while view::characters(first_line).len() > (0i32 as u64) {
            while (*metrics
                .add(TEXT_METRICS_BOUNDS)
                .wrapping_add(8)
                .cast::<i32>() as f32)
                > threshold
            {
                let last_space: i32 = ffi::basic_string_find_last_of(first_line, 32i8) as i32;
                {
                    let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_insert(
                        second_line,
                        0i32 as u64,
                        tmp_8.create(|dst| {
                            ffi::basic_string_substr_2(dst, first_line, last_space as u64);
                        }),
                    );
                }
                ffi::basic_string_resize(first_line, last_space as u64);
                {
                    let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_11 = std::pin::pin!(Storage::<28>::new(None));
                    ffi::text_metrics_assign(
                        metrics,
                        tmp_11.create(|dst| {
                            ffi::as_text_context_as_get_text_atlas_metrics(
                                dst,
                                ffi::global_g_as_text_context(),
                                tmp_9.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        crate::c_text(crate::globals::FONT_PATH),
                                    );
                                }),
                                font_size,
                                0i32,
                                tmp_10.create(|dst| {
                                    ffi::init_basic_string(dst, view::characters(first_line).first);
                                }),
                            );
                        }),
                    );
                }
            }
            {
                let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::basic_string_add_assign(
                    final_value,
                    tmp_12.create(|dst| {
                        ffi::std_add(dst, first_line, c_text(c"\x0a"));
                    }),
                );
            }
            if !view::characters(second_line).is_empty() {
                {
                    let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_assign(
                        first_line,
                        tmp_13.create(|dst| {
                            ffi::basic_string_substr_2(dst, second_line, 1i32 as u64);
                        }),
                    );
                }
                ffi::basic_string_assign_2(second_line, c_text(c""));
            } else {
                ffi::basic_string_clear(first_line);
            }
            {
                let tmp_14 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_16 = std::pin::pin!(Storage::<28>::new(None));
                ffi::text_metrics_assign(
                    metrics,
                    tmp_16.create(|dst| {
                        ffi::as_text_context_as_get_text_atlas_metrics(
                            dst,
                            ffi::global_g_as_text_context(),
                            tmp_14.create(|dst| {
                                ffi::init_basic_string(dst, crate::c_text(crate::globals::FONT_PATH));
                            }),
                            font_size,
                            0i32,
                            tmp_15.create(|dst| {
                                ffi::init_basic_string(dst, view::characters(first_line).first);
                            }),
                        );
                    }),
                );
            }
        }
        ffi::format_string_2(
            str_value,
            len,
            c_text(c"%s"),
            view::characters(final_value).first,
        );
    }
}

// LevelLoader::LoadLevel
pub(crate) unsafe extern "C" fn level_loader_load_level(level_path: Ptr, s: Ptr) -> bool {
    unsafe {
        let gi: Ptr = ffi::graphics_instance();
        if (ffi::path_is_valid(level_path) as i32) == (false as i32) {
            ffi::fatal_error(
                c_text(c"Error"),
                c_text(c"Could not find level file: %s"),
                ffi::path_get_full_path(level_path),
            );
        }
        let session: Ptr = ffi::online_instance();
        let layout: u32 =
            if ffi::online_is_active(session) || ffi::online_single_player_run(session) {
                ffi::online_lobby_layout(session)
            } else {
                ORIGINAL
            };
        let layout = if crate::xml::lobby_layouts::available(layout as i32) {
            layout
        } else {
            ORIGINAL
        };
        let li_storage = std::pin::pin!(Storage::<784>::new(Some(ffi::drop_level_info)));
        let li = li_storage.create(|dst| {
            ffi::init_level_info(dst);
        });
        {
            let _p376 = crate::graphics::frame_timers::zone(c"Parsing level xml");
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::parse_level_xml(
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, ffi::path_get_full_path(level_path));
                    }),
                    li,
                );
            }
            if (layout as i32) == (BARE as i32) {
                ffi::lobby_layouts_bare(li);
            }
            if ((layout as i32) == (PV_P as i32)) || ((layout as i32) == (PV_P_WEAPONS as i32)) {
                ffi::lobby_layouts_strip_for_play(li);
            }
            crate::globals::LEVEL_SHADOWS.set(*li.add(LEVEL_INFO_SHADOWS).cast::<bool>());
            let localized_load_tip: Ptr = {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::get_level_tip(
                    view::characters(tmp_3.create(|dst| {
                        ffi::string_variant_str(
                            dst,
                            crate::internal::config::lookup::global_value("language"),
                        );
                    }))
                    .first,
                    view::characters(tmp_5.create(|dst| {
                        ffi::find_shortest_path(
                            dst,
                            tmp_4.create(|dst| {
                                ffi::init_basic_string(dst, ffi::path_get_full_path(level_path));
                            }),
                        );
                    }))
                    .first,
                )
            };
            let temp_load_screen_tip_storage = std::pin::pin!(Storage::<2048>::new(None));
            let temp_load_screen_tip = temp_load_screen_tip_storage.create(|dst| {
                {
                    zero_bytes(dst, 2048);
                    *dst.add(0).cast::<i8>() = 0i8;
                };
            });
            if !localized_load_tip.is_null() {
                ffi::format_string_2(
                    temp_load_screen_tip,
                    2048i32,
                    c_text(c"%s"),
                    localized_load_tip,
                );
            } else {
                // Simple fallback to en_us in case there is one available
                let localized_load_tip_2: Ptr = {
                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::get_level_tip(
                        c_text(c"en_us"),
                        view::characters(tmp_7.create(|dst| {
                            ffi::find_shortest_path(
                                dst,
                                tmp_6.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        ffi::path_get_full_path(level_path),
                                    );
                                }),
                            );
                        }))
                        .first,
                    )
                };
                if !localized_load_tip_2.is_null() {
                    ffi::format_string_2(
                        temp_load_screen_tip,
                        2048i32,
                        c_text(c"%s"),
                        localized_load_tip_2,
                    );
                } else {
                    if {
                        let tmp_8 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_9 = std::pin::pin!(Storage::<8>::new(None));
                        let tmp_10 = std::pin::pin!(Storage::<8>::new(None));
                        ffi::std_different_2(
                            tmp_9.create(|dst| {
                                ffi::map_find(
                                    dst,
                                    li.add(LEVEL_INFO_SPM),
                                    tmp_8.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"Load Tip"));
                                    }),
                                );
                            }),
                            tmp_10.create(|dst| {
                                ffi::map_end(dst, li.add(LEVEL_INFO_SPM));
                            }),
                        )
                    } {
                        {
                            let tmp_11 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            ffi::format_string_3(
                                temp_load_screen_tip,
                                2048i32,
                                view::characters(ffi::script_param_get_string(ffi::map_at(
                                    li.add(LEVEL_INFO_SPM),
                                    tmp_11.create(|dst| {
                                        ffi::init_basic_string(dst, c_text(c"Load Tip"));
                                    }),
                                )))
                                .first,
                            );
                        }
                    }
                }
            }
            ffi::analyze_for_line_breaks(temp_load_screen_tip, 2048i32);
            ffi::format_string_4(
                ffi::engine_instance().add(ENGINE_LOAD_SCREEN_TIP),
                2048i32,
                c_text(c"%s"),
                temp_load_screen_tip,
            );
            if !(view::characters(li.add(LEVEL_INFO_SCRIPT)).is_empty()) {
                let path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let path = {
                    let tmp_12 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    path_storage.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_12.create(|dst| {
                                ffi::basic_string_substr(
                                    dst,
                                    li.add(LEVEL_INFO_SCRIPT),
                                    0i32 as u64,
                                    (view::characters(li.add(LEVEL_INFO_SCRIPT)).len())
                                        .wrapping_sub(3i32 as u64),
                                );
                            }),
                            c_text(c"_paths.xml"),
                        );
                    })
                };
                if !(ffi::file_exists(view::characters(path).first, K_ANY_PATH as i32)) {
                    {
                        let tmp_13 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::basic_string_assign(
                            path,
                            tmp_13.create(|dst| {
                                ffi::std_add_3(dst, ffi::global_script_dir_path(), path);
                            }),
                        );
                    }
                }
                let level_script_path_storage = std::pin::pin!(Storage::<4108>::new(None));
                let level_script_path = level_script_path_storage.create(|dst| {
                    ffi::init_path(dst);
                });
                {
                    let tmp_14 = std::pin::pin!(Storage::<4108>::new(None));
                    ffi::path_assign(
                        level_script_path,
                        tmp_14.create(|dst| {
                            ffi::find_file_path(
                                dst,
                                view::characters(path).first,
                                K_ANY_PATH as i32,
                                false,
                            );
                        }),
                    );
                }
                if ffi::path_is_valid(level_script_path) {
                    let doc_storage =
                        std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
                    let doc = doc_storage.create(|dst| {
                        ffi::init_ti_xml_document(dst);
                    });
                    if !(ffi::ti_xml_document_load_file(
                        doc,
                        ffi::path_get_full_path(level_script_path),
                    )) {
                        ffi::fatal_error(
                            c_text(c"Error"),
                            c_text(c"Bad xml data in level script path file: %s"),
                            view::characters(path).first,
                        );
                    }
                    let root: Ptr = ffi::ti_xml_document_root_element(doc);
                    let script_path_storage =
                        std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                    let script_path = script_path_storage.create(|dst| {
                        ffi::init_pair(dst);
                    });
                    {
                        let mut field: Ptr = root;
                        while !field.is_null() {
                            {
                                let val: Ptr = ffi::ti_xml_node_value(field);
                                if ffi::strcmp(val, c_text(c"path")) == 0i32 {
                                    ffi::basic_string_clear(script_path.add(PAIR_FIRST));
                                    ffi::basic_string_clear(script_path.add(PAIR_SECOND));
                                    let mut attrib: Ptr =
                                        ffi::ti_xml_element_first_attribute(field);
                                    while !attrib.is_null() {
                                        let name: Ptr = ffi::ti_xml_attribute_name(attrib);
                                        if ffi::strcmp(name, c_text(c"path")) == 0i32 {
                                            ffi::basic_string_assign_2(
                                                script_path.add(PAIR_SECOND),
                                                ffi::ti_xml_attribute_value(attrib),
                                            );
                                        } else {
                                            if ffi::strcmp(name, c_text(c"key")) == 0i32 {
                                                ffi::basic_string_assign_2(
                                                    script_path.add(PAIR_FIRST),
                                                    ffi::ti_xml_attribute_value(attrib),
                                                );
                                            }
                                        }
                                        attrib = ffi::ti_xml_attribute_next(attrib);
                                    }
                                    ffi::vector_push_back_2(
                                        li.add(LEVEL_INFO_SCRIPT_PATHS),
                                        script_path,
                                    );
                                }
                            }
                            field = ffi::ti_xml_node_next_sibling_element(field);
                        }
                    }
                }
            }
        }
        {
            let tmp_15 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_16 = std::pin::pin!(Storage::<4108>::new(None));
            ffi::path_assign(
                s.add(SCENE_GRAPH_LEVEL_PATH),
                tmp_16.create(|dst| {
                    ffi::find_shortest_path2(
                        dst,
                        tmp_15.create(|dst| {
                            ffi::init_basic_string(dst, ffi::path_get_full_path(level_path));
                        }),
                    );
                }),
            );
        }
        *s.add(SCENE_GRAPH_LEVEL_HAS_BEEN_PREVIOUSLY_SAVED)
            .cast::<bool>() = false;
        ffi::basic_string_assign_3(s.add(SCENE_GRAPH_LEVEL_NAME), li.add(LEVEL_INFO_LEVEL_NAME));
        ffi::basic_string_assign_3(
            s.add(SCENE_GRAPH_LEVEL_VISIBLE_NAME),
            li.add(LEVEL_INFO_VISIBLE_NAME),
        );
        ffi::basic_string_assign_3(
            s.add(SCENE_GRAPH_LEVEL_VISIBLE_DESCRIPTION),
            li.add(LEVEL_INFO_VISIBLE_DESCRIPTION),
        );
        ffi::basic_string_assign_3(gi.add(GRAPHICS_POST_SHADER_NAME), li.add(LEVEL_INFO_SHADER));
        let has_terrain: bool =
            !(view::characters(li.add(LEVEL_INFO_TERRAIN_INFO).add(TERRAIN_INFO_COLORMAP))
                .is_empty());
        let requirements = check_placements(li.add(LEVEL_INFO_DESC_LIST)).and_then(|()| {
            if has_terrain {
                check_terrain_layers(li.add(LEVEL_INFO_TERRAIN_INFO))
            } else {
                Ok(())
            }
        });
        if let Err(message) = requirements {
            eprintln!("Map could not load. {message}");
            crate::calls::with_text(b"Map could not load", |title| {
                crate::calls::with_text(message.as_bytes(), |description| {
                    crate::main::engine::engine_queue_error_message(
                        ffi::engine_instance(),
                        title,
                        description,
                    );
                });
            });
            return false;
        }
        if has_terrain {
            let _p442 = crate::graphics::frame_timers::zone(c"Loading terrain");
            ffi::load_terrain(s, li.add(LEVEL_INFO_TERRAIN_INFO));
        }
        ffi::fix_duplicate_i_ds(li.add(LEVEL_INFO_DESC_LIST), has_terrain);
        {
            let tmp_17 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::add_loading_text(tmp_17.create(|dst| {
                ffi::init_basic_string(dst, c_text(c"Adding loaded objects to scene..."));
            }));
        }
        {
            let _p449 = crate::graphics::frame_timers::zone(c"Adding objects");
            let generated = crate::main::scenegraph::generated_scenery(s);
            let k_buf_size: i32 = 256i32;
            let buf_storage = std::pin::pin!(Storage::<256>::new(None));
            let buf = buf_storage.zeroed();
            {
                let range1: Ptr = li.add(LEVEL_INFO_DESC_LIST);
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
                            *buf.cast::<i8>() = 0i8;
                            let path_field: Ptr =
                                ffi::entity_description_get_field(i, EDF_FILE_PATH);
                            if !path_field.is_null()
                                && !(view::elements::<1>(
                                    path_field.add(ENTITY_DESCRIPTION_FIELD_DATA),
                                )
                                .is_empty())
                            {
                                {
                                    let tmp_18 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_19 = std::pin::pin!(Storage::<8>::new(None));
                                    let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(
                                        ffi::drop_basic_string
                                    )));
                                    ffi::format_string_2(
                                        buf,
                                        k_buf_size,
                                        c_text(c"Adding object: %s"),
                                        view::characters(tmp_20.create(|dst| {
                                            ffi::init_basic_string_3(
                                                dst,
                                                tmp_18.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<1>(
                                                            path_field
                                                                .add(ENTITY_DESCRIPTION_FIELD_DATA),
                                                        )
                                                        .first,
                                                    );
                                                }),
                                                tmp_19.create(|dst| {
                                                    view::set_pointer(
                                                        dst,
                                                        view::elements::<1>(
                                                            path_field
                                                                .add(ENTITY_DESCRIPTION_FIELD_DATA),
                                                        )
                                                        .last,
                                                    );
                                                }),
                                            );
                                        }))
                                        .first,
                                    );
                                }
                            }
                            let obj: Ptr = ffi::map_editor_add_entity_from_desc(s, i, true);
                            if obj == NULL {
                                {
                                    crate::logging::Line::new(
                                        ERROR,
                                        b"__",
                                        b"level_loader.cpp",
                                        464,
                                    )
                                    .bytes(b"Failed to construct object \x22")
                                    .c_string(buf)
                                    .bytes(b"\x22 for level load")
                                    .newline();
                                }
                            } else if generated
                                && crate::dispatch::object::get_type(obj) == ENV_OBJECT
                            {
                                crate::objects::envobject::share_generated_pose(obj);
                            }
                            if ffi::engine_requested_interrupt_loading(ffi::engine_instance()) {
                                return false;
                            }
                        }
                    }
                    view::advance_cursor(begin1, 48);
                }
            }
        }
        ffi::map_editor_set_up_sky(
            *s.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(),
            li.add(LEVEL_INFO_SKY_INFO),
        );
        if *ffi::active_cameras_get()
            .add(CAMERA_M_CAMERA_OBJECT)
            .cast::<Ptr>()
            == NULL
        {
            ffi::add_camera(s);
        }
        {
            let _p479 = crate::graphics::frame_timers::zone(c"Setting up level info");
            ffi::level_set_from_level_info(*s.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(), li);
        }
        {
            *gi.add(GRAPHICS_NAV_MESH_OUT_OF_DATE).cast::<bool>() = *li
                .add(LEVEL_INFO_OUT_OF_DATE_INFO)
                .add(OUT_OF_DATE_INFO_NAV_MESH)
                .cast::<bool>();
            *gi.add(GRAPHICS_NAV_MESH_OUT_OF_DATE_CHUNK).cast::<i32>() = 1i32.wrapping_neg();
        }
        {
            let _p487 = crate::graphics::frame_timers::zone(c"Loading nav mesh");
            {
                let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::add_loading_text(tmp_22.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Loading nav mesh..."));
                }));
            }
            use crate::{
                ai::navmesh::Store,
                main::scenegraph::{load_navigation, save_navigation},
            };
            let terrain = layout == BARE;
            let generate = *li
                .add(LEVEL_INFO_NAV_MESH_PARAMETERS)
                .add(NAV_MESH_PARAMETERS_GENERATE)
                .cast::<bool>()
                && !crate::internal::config::lookup::boolean("no_auto_nav_mesh")
                && !(terrain && ffi::online_lobby_build(session));
            let authored = !terrain
                && !crate::main::scenegraph::generated_scenery(s)
                && load_navigation(s, Store::Authored);
            let cache = (!authored && generate)
                .then(|| crate::main::scenegraph::navigation::cache(s, terrain));
            if authored || cache.is_some_and(|store| load_navigation(s, store)) {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::add_loading_text(tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Nav mesh loaded!"));
                }));
            } else if let Some(store) = cache {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::add_loading_text(tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Generating new nav mesh..."));
                }));
                ffi::scene_graph_create_nav_mesh(s);
                save_navigation(s, store);
            }
        }
        if (layout as i32) == (PV_P_WEAPONS as i32) {
            ffi::lobby_layouts_place_weapons(s);
        }
        // Only items instantiated from this map have IDs a later load can reuse.
        {
            let range1_2: Ptr = s.add(SCENE_GRAPH_ITEM_OBJECTS);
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
                    let item: Ptr = *view::cursor(begin1_2).cast::<Ptr>();
                    {
                        *item.add(OBJECT_CREATED_ON_THE_FLY).cast::<bool>() = false;
                    }
                }
                view::advance_cursor(begin1_2, 8);
            }
        }
        ffi::scene_graph_send_message_to_all_objects(s, FINALIZE_LOADED_CONNECTIONS);
        {
            let tmp_28 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::add_loading_text(tmp_28.create(|dst| {
                ffi::init_basic_string(dst, c_text(c"Loading ambient sounds and music..."));
            }));
        }
        {
            let range1_3: Ptr = li.add(LEVEL_INFO_AMBIENT_SOUNDS);
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1_3).first);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1_3).last);
            });
            while view::cursor(begin1_3) != view::cursor(end1_3) {
                {
                    let ambient_sound: Ptr = view::cursor(begin1_3);
                    {
                        ffi::threaded_sound_add_ambient_triangle(
                            ffi::engine_get_sound(ffi::engine_instance()),
                            ambient_sound,
                        );
                    }
                }
                view::advance_cursor(begin1_3, 32);
            }
        }
        {
            let tmp_29 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::add_loading_text(tmp_29.create(|dst| {
                ffi::init_basic_string(dst, c_text(c"Getting path set..."));
            }));
        }
        let path_set_storage = std::pin::pin!(Storage::<48>::new(Some(ffi::drop_set)));
        let path_set = path_set_storage.create(|dst| {
            ffi::init_set(dst);
        });
        {
            let _p517 = crate::graphics::frame_timers::zone(c"Returning paths to path set");
            ffi::level_info_return_paths(li, path_set);
        }
        {
            let tmp_30 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::add_loading_text(tmp_30.create(|dst| {
                ffi::init_basic_string(dst, c_text(c"Loading all data in advance..."));
            }));
        }
        {
            let _p522 = crate::graphics::frame_timers::zone(c"Preloading all paths");
            ffi::load_all(path_set, ffi::engine_get_sound(ffi::engine_instance()));
        }
        let _p526 = crate::graphics::frame_timers::zone(c"Applying level script params");
        // Add defaults if needed
        let sp_storage = std::pin::pin!(Storage::<56>::new(Some(ffi::drop_script_params)));
        let sp = sp_storage.create(|dst| {
            ffi::init_script_params(dst);
        });
        ffi::script_params_set_parameter_map(sp, li.add(LEVEL_INFO_SPM));
        {
            let tmp_31 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_32 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_as_add_string(
                sp,
                tmp_31.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Objectives"));
                }),
                tmp_32.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"destroy_all"));
                }),
            );
        }
        {
            let tmp_33 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_34 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_as_add_string(
                sp,
                tmp_33.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Achievements"));
                }),
                tmp_34.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"flawless, no_injuries, no_kills"));
                }),
            );
        }
        {
            let tmp_35 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_as_add_int(
                sp,
                tmp_35.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Level Boundaries"));
                }),
                1i32,
            );
        }
        {
            let tmp_36 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_as_add_int(
                sp,
                tmp_36.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Shared Camera"));
                }),
                0i32,
            );
        }
        {
            let tmp_37 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_as_add_float(
                sp,
                tmp_37.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"HDR White point"));
                }),
                0.7_f32,
            );
        }
        {
            let tmp_38 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_as_add_float(
                sp,
                tmp_38.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"HDR Black point"));
                }),
                0.005_f32,
            );
        }
        {
            let tmp_39 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::script_params_as_add_float(
                sp,
                tmp_39.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"HDR Bloom multiplier"));
                }),
                1.0f32,
            );
        }
        ffi::scene_graph_apply_script_params(s, ffi::script_params_get_parameter_map(sp));
        true
    }
}

// LevelLoader::SaveTerrain
pub(crate) unsafe extern "C" fn level_loader_save_terrain(root: Ptr, s: Ptr) {
    unsafe {
        let to: Ptr = *s.add(SCENE_GRAPH_TERRAIN_OBJECT).cast::<Ptr>();
        if !to.is_null() {
            let ti: Ptr = ffi::terrain_object_terrain_info(to);
            let terrain_el: Ptr = ffi::new_ti_xml_element(c_text(c"Terrain"));
            ffi::ti_xml_node_link_end_child(root, terrain_el);
            let mut terrain_sub_el: Ptr = NULL;
            terrain_sub_el = ffi::new_ti_xml_element(c_text(c"Heightmap"));
            ffi::ti_xml_node_link_end_child(
                terrain_sub_el,
                ffi::new_ti_xml_text(view::characters(ti.add(TERRAIN_INFO_HEIGHTMAP)).first),
            );
            ffi::ti_xml_node_link_end_child(terrain_el, terrain_sub_el);
            terrain_sub_el = ffi::new_ti_xml_element(c_text(c"ShaderExtra"));
            ffi::ti_xml_node_link_end_child(
                terrain_sub_el,
                ffi::new_ti_xml_text(view::characters(ti.add(TERRAIN_INFO_SHADER_EXTRA)).first),
            );
            ffi::ti_xml_node_link_end_child(terrain_el, terrain_sub_el);
            terrain_sub_el = ffi::new_ti_xml_element(c_text(c"DetailMap"));
            ffi::ti_xml_node_link_end_child(terrain_sub_el, ffi::new_ti_xml_text(c_text(c"")));
            ffi::ti_xml_node_link_end_child(terrain_el, terrain_sub_el);
            terrain_sub_el = ffi::new_ti_xml_element(c_text(c"ColorMap"));
            ffi::ti_xml_node_link_end_child(
                terrain_sub_el,
                ffi::new_ti_xml_text(view::characters(ti.add(TERRAIN_INFO_COLORMAP)).first),
            );
            ffi::ti_xml_node_link_end_child(terrain_el, terrain_sub_el);
            if !(view::characters(ti.add(TERRAIN_INFO_WEIGHTMAP)).is_empty()) {
                terrain_sub_el = ffi::new_ti_xml_element(c_text(c"WeightMap"));
                ffi::ti_xml_node_link_end_child(
                    terrain_sub_el,
                    ffi::new_ti_xml_text(view::characters(ti.add(TERRAIN_INFO_WEIGHTMAP)).first),
                );
                ffi::ti_xml_node_link_end_child(terrain_el, terrain_sub_el);
            }
            if !(view::characters(ti.add(TERRAIN_INFO_MODEL_OVERRIDE)).is_empty()) {
                terrain_sub_el = ffi::new_ti_xml_element(c_text(c"ModelOverride"));
                ffi::ti_xml_node_link_end_child(
                    terrain_sub_el,
                    ffi::new_ti_xml_text(
                        view::characters(ti.add(TERRAIN_INFO_MODEL_OVERRIDE)).first,
                    ),
                );
                ffi::ti_xml_node_link_end_child(terrain_el, terrain_sub_el);
            }
            terrain_sub_el = ffi::new_ti_xml_element(c_text(c"DetailMaps"));
            {
                let mut i: u32 = 0i32 as u32;
                while i < (4i32 as u32) {
                    {
                        let detail_map_el: Ptr = ffi::new_ti_xml_element(c_text(c"DetailMap"));
                        ffi::ti_xml_element_set_attribute(
                            detail_map_el,
                            c_text(c"colorpath"),
                            view::characters(
                                (view::elements::<96>(ti.add(TERRAIN_INFO_DETAIL_MAP_INFO))
                                    .get(i as u64))
                                .add(DETAIL_MAP_INFO_COLORPATH),
                            )
                            .first,
                        );
                        ffi::ti_xml_element_set_attribute(
                            detail_map_el,
                            c_text(c"normalpath"),
                            view::characters(
                                (view::elements::<96>(ti.add(TERRAIN_INFO_DETAIL_MAP_INFO))
                                    .get(i as u64))
                                .add(DETAIL_MAP_INFO_NORMALPATH),
                            )
                            .first,
                        );
                        ffi::ti_xml_element_set_attribute(
                            detail_map_el,
                            c_text(c"materialpath"),
                            view::characters(
                                (view::elements::<96>(ti.add(TERRAIN_INFO_DETAIL_MAP_INFO))
                                    .get(i as u64))
                                .add(DETAIL_MAP_INFO_MATERIALPATH),
                            )
                            .first,
                        );
                        ffi::ti_xml_node_link_end_child(terrain_sub_el, detail_map_el);
                    }
                    i = i.wrapping_add(1u32);
                }
            }
            ffi::ti_xml_node_link_end_child(terrain_el, terrain_sub_el);
            let does: Ptr = ffi::new_ti_xml_element(c_text(c"DetailObjects"));
            {
                let range2: Ptr = ti.add(TERRAIN_INFO_DETAIL_OBJECT_INFO);
                let begin2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin2 = begin2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<112>(range2).first);
                });
                let end2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end2 = end2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<112>(range2).last);
                });
                while view::cursor(begin2) != view::cursor(end2) {
                    {
                        let dol: Ptr = view::cursor(begin2);
                        {
                            let doe: Ptr = ffi::new_ti_xml_element(c_text(c"DetailObject"));
                            ffi::ti_xml_element_set_attribute(
                                doe,
                                c_text(c"obj_path"),
                                view::characters(dol.add(DETAIL_OBJECT_LAYER_OBJ_PATH)).first,
                            );
                            ffi::ti_xml_element_set_attribute(
                                doe,
                                c_text(c"weight_path"),
                                view::characters(dol.add(DETAIL_OBJECT_LAYER_WEIGHT_PATH)).first,
                            );
                            ffi::ti_xml_element_set_double_attribute(
                                doe,
                                c_text(c"normal_conform"),
                                *dol.add(DETAIL_OBJECT_LAYER_NORMAL_CONFORM).cast::<f32>() as f64,
                            );
                            ffi::ti_xml_element_set_double_attribute(
                                doe,
                                c_text(c"density"),
                                *dol.add(DETAIL_OBJECT_LAYER_DENSITY).cast::<f32>() as f64,
                            );
                            ffi::ti_xml_element_set_double_attribute(
                                doe,
                                c_text(c"min_embed"),
                                *dol.add(DETAIL_OBJECT_LAYER_MIN_EMBED).cast::<f32>() as f64,
                            );
                            ffi::ti_xml_element_set_double_attribute(
                                doe,
                                c_text(c"max_embed"),
                                *dol.add(DETAIL_OBJECT_LAYER_MAX_EMBED).cast::<f32>() as f64,
                            );
                            ffi::ti_xml_element_set_double_attribute(
                                doe,
                                c_text(c"min_scale"),
                                *dol.add(DETAIL_OBJECT_LAYER_MIN_SCALE).cast::<f32>() as f64,
                            );
                            ffi::ti_xml_element_set_double_attribute(
                                doe,
                                c_text(c"max_scale"),
                                *dol.add(DETAIL_OBJECT_LAYER_MAX_SCALE).cast::<f32>() as f64,
                            );
                            ffi::ti_xml_element_set_double_attribute(
                                doe,
                                c_text(c"view_distance"),
                                *dol.add(DETAIL_OBJECT_LAYER_VIEW_DIST).cast::<f32>() as f64,
                            );
                            ffi::ti_xml_element_set_double_attribute(
                                doe,
                                c_text(c"jitter_degrees"),
                                *dol.add(DETAIL_OBJECT_LAYER_JITTER_DEGREES).cast::<f32>() as f64,
                            );
                            ffi::ti_xml_element_set_double_attribute(
                                doe,
                                c_text(c"overbright"),
                                *dol.add(DETAIL_OBJECT_LAYER_OVERBRIGHT).cast::<f32>() as f64,
                            );
                            ffi::ti_xml_element_set_double_attribute(
                                doe,
                                c_text(c"tint_weight"),
                                *dol.add(DETAIL_OBJECT_LAYER_TINT_WEIGHT).cast::<f32>() as f64,
                            );
                            if (*dol.add(DETAIL_OBJECT_LAYER_COLLISION_TYPE).cast::<u32>() as i32)
                                == (STATIC_VALUE as i32)
                            {
                                ffi::ti_xml_element_set_attribute(
                                    doe,
                                    c_text(c"collision_type"),
                                    c_text(c"static"),
                                );
                            } else {
                                if (*dol.add(DETAIL_OBJECT_LAYER_COLLISION_TYPE).cast::<u32>()
                                    as i32)
                                    == (PLANT as i32)
                                {
                                    ffi::ti_xml_element_set_attribute(
                                        doe,
                                        c_text(c"collision_type"),
                                        c_text(c"plant"),
                                    );
                                }
                            }
                            ffi::ti_xml_node_link_end_child(does, doe);
                        }
                    }
                    view::advance_cursor(begin2, 112);
                }
            }
            ffi::ti_xml_node_link_end_child(terrain_el, does);
        }
    }
}

// LevelLoader::SaveNeedsDialog
pub(crate) unsafe extern "C" fn level_loader_save_needs_dialog(s: Ptr) -> bool {
    unsafe {
        {
            ((ffi::path_is_valid(s.add(SCENE_GRAPH_LEVEL_PATH)) as i32) == (false as i32))
                || (((((*s.add(SCENE_GRAPH_LEVEL_PATH).add(PATH_SOURCE).cast::<u32>() as i32)
                    & (K_MOD_PATHS as i32))
                    != 0i32)
                    || (((*s.add(SCENE_GRAPH_LEVEL_PATH).add(PATH_SOURCE).cast::<u32>() as i32)
                        & (K_DATA_PATHS as i32))
                        != 0i32))
                    && (!(*s
                        .add(SCENE_GRAPH_LEVEL_HAS_BEEN_PREVIOUSLY_SAVED)
                        .cast::<bool>())
                        && ((crate::internal::config::lookup::boolean("allow_game_dir_save")
                            as i32)
                            == (false as i32))))
        }
    }
}

// LevelLoader::PointLevelAt
pub(crate) unsafe extern "C" fn level_loader_point_level_at(s: Ptr, abs_path: Ptr) -> bool {
    unsafe {
        ffi::create_parent_dirs(abs_path);
        if ffi::fileexists(view::characters(abs_path).first) != 0i32 {
            ffi::createfile(view::characters(abs_path).first);
        }
        let path_storage = std::pin::pin!(Storage::<4108>::new(None));
        let path = path_storage.create(|dst| {
            ffi::find_shortest_path2(dst, abs_path);
        });
        if !ffi::path_is_valid(path) {
            {
                crate::logging::Line::new(ERROR, b"__", b"level_loader.cpp", 621)
                    .bytes(b"Couldn't point the level at ")
                    .text(abs_path)
                    .newline();
            }
            return false;
        }
        ffi::path_assign_2(s.add(SCENE_GRAPH_LEVEL_PATH), path);
        *s.add(SCENE_GRAPH_LEVEL_HAS_BEEN_PREVIOUSLY_SAVED)
            .cast::<bool>() = true;
        true
    }
}

// LevelLoader::SaveLevelCopy
pub(crate) unsafe extern "C" fn level_loader_save_level_copy(s: Ptr, abs_path: Ptr) {
    unsafe {
        let path_storage = std::pin::pin!(Storage::<4108>::new(None));
        let path = path_storage.create(|dst| {
            copy_bytes(s.add(SCENE_GRAPH_LEVEL_PATH), dst, 4108);
        });
        let saved: bool = *s
            .add(SCENE_GRAPH_LEVEL_HAS_BEEN_PREVIOUSLY_SAVED)
            .cast::<bool>();
        let name_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let name = name_storage.create(|dst| {
            ffi::init_basic_string_4(dst, s.add(SCENE_GRAPH_LEVEL_NAME));
        });
        let visible_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let visible = visible_storage.create(|dst| {
            ffi::init_basic_string_4(dst, s.add(SCENE_GRAPH_LEVEL_VISIBLE_NAME));
        });
        if !ffi::level_loader_point_level_at(s, abs_path) {
            return;
        }
        ffi::level_loader_save_level(s, K_SAVE_IN_PLACE);
        ffi::path_assign_2(s.add(SCENE_GRAPH_LEVEL_PATH), path);
        *s.add(SCENE_GRAPH_LEVEL_HAS_BEEN_PREVIOUSLY_SAVED)
            .cast::<bool>() = saved;
        ffi::basic_string_assign_3(s.add(SCENE_GRAPH_LEVEL_NAME), name);
        ffi::basic_string_assign_3(s.add(SCENE_GRAPH_LEVEL_VISIBLE_NAME), visible);
    }
}

// LevelLoader::SaveLevel
pub(crate) unsafe extern "C" fn level_loader_save_level(s: Ptr, type_value: u32) {
    unsafe {
        let save_path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let save_path = save_path_storage.create(|dst| {
            ffi::init_basic_string_2(dst);
        });
        let old_path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let old_path = old_path_storage.create(|dst| {
            ffi::init_basic_string_2(dst);
        });
        if ffi::path_is_valid(s.add(SCENE_GRAPH_LEVEL_PATH)) {
            ffi::basic_string_assign_2(
                save_path,
                ffi::path_get_full_path(s.add(SCENE_GRAPH_LEVEL_PATH)),
            );
            ffi::basic_string_assign_3(old_path, save_path);
        }
        if ((type_value as i32) == (K_SAVE_AS as i32)) || ffi::level_loader_save_needs_dialog(s) {
            let start_dir_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let start_dir = start_dir_storage.create(|dst| {
                ffi::init_basic_string_2(dst);
            });
            if crate::internal::config::lookup::boolean("allow_game_dir_save") {
                if view::characters(save_path).is_empty() {
                    {
                        let tmp_2 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_3 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::basic_string_assign(
                            start_dir,
                            tmp_3.create(|dst| {
                                ffi::std_add_2(
                                    dst,
                                    tmp_2.create(|dst| {
                                        let roots = crate::internal::filesystem::mounts();
                                        let first = roots
                                            .data
                                            .first()
                                            .map_or(&[][..], |r| r.path.to_bytes());
                                        crate::EngineText::create(dst.cast(), first);
                                    }),
                                    c_text(c"/Data/"),
                                );
                            }),
                        );
                    }
                } else {
                    {
                        let tmp_4 = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                        ffi::basic_string_assign(
                            start_dir,
                            (tmp_4.create(|dst| {
                                ffi::split_path_file_name(dst, save_path);
                            }))
                            .add(PAIR_FIRST),
                        );
                    }
                }
            } else {
                {
                    let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_assign(
                        start_dir,
                        tmp_7.create(|dst| {
                            ffi::std_add_2(
                                dst,
                                tmp_6.create(|dst| {
                                    ffi::init_basic_string(
                                        dst,
                                        view::characters(tmp_5.create(|dst| {
                                            ffi::get_write_path(
                                                dst,
                                                ffi::global_core_game_mod_id(),
                                            );
                                        }))
                                        .first,
                                    );
                                }),
                                c_text(c"/Data/"),
                            );
                        }),
                    );
                }
            }
            let mut valid: bool = false;
            while !valid {
                let buf_size: i32 = 512i32;
                let buf_storage = std::pin::pin!(Storage::<512>::new(None));
                let buf = buf_storage.zeroed();
                let err: u32 = ffi::dialog_write_file(
                    c_text(c"xml"),
                    1i32,
                    view::characters(start_dir).first,
                    buf,
                    buf_size,
                );
                if err != 0u32 {
                    {
                        crate::logging::Line::new(ERROR, b"__", b"level_loader.cpp", 693)
                            .bytes(b"Cancelling level save due to dialog close")
                            .newline();
                    }
                    return;
                } else {
                    ffi::basic_string_assign_2(save_path, buf);
                    ffi::basic_string_assign_3(old_path, save_path);
                    let temp_2_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let temp_2 = temp_2_storage.create(|dst| {
                        ffi::basic_string_substr(
                            dst,
                            save_path,
                            0i32 as u64,
                            ffi::basic_string_find_last_of_2(save_path, c_text(c"\x5c/")),
                        );
                    });
                    if ffi::check_write_permissions(view::characters(temp_2).first) != 0i32 {
                        {
                            crate::logging::Line::new(WARNING, b"__", b"level_loader.cpp", 701)
                                .bytes(b"Couldn't write to directory at ")
                                .text(temp_2)
                                .newline();
                        }
                    } else {
                        valid = true;
                    }
                }
            }
        }
        if ffi::fileexists(view::characters(old_path).first) == 0i32 {
            {
                ffi::create_backup(
                    view::characters(old_path).first,
                    crate::internal::config::lookup::integer("level_backup_count"),
                );
            }
        }
        let variant_parent_storage =
            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let variant_parent = variant_parent_storage.create(|dst| {
            ffi::init_basic_string_2(dst);
        });
        if ffi::online_build_session(ffi::online_instance())
            || (ffi::online_single_player_run(ffi::online_instance())
                && ffi::online_lobby_build(ffi::online_instance()))
        {
            let original: Ptr = ffi::online_lobby_map(ffi::online_instance());
            if ffi::basic_string_compare(
                original,
                0i32 as u64,
                12i32 as u64,
                c_text(c"Data/Levels/"),
            ) == 0i32
            {
                {
                    let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::basic_string_assign(
                        variant_parent,
                        tmp_11.create(|dst| {
                            ffi::pv_p_rules_map_parent(dst, original);
                        }),
                    );
                }
                if view::characters(variant_parent).is_empty() {
                    ffi::basic_string_assign_3(variant_parent, original);
                }
            }
        }
        ffi::createfile(view::characters(save_path).first);
        let slash_position: i32 = (ffi::basic_string_find_last_of_2(save_path, c_text(c"\x5c/")))
            .wrapping_add(1i32 as u64) as i32;
        let dot_position: i32 = ffi::basic_string_rfind(save_path, 46i8) as i32;
        {
            let tmp_12 = std::pin::pin!(Storage::<4108>::new(None));
            ffi::path_assign(
                s.add(SCENE_GRAPH_LEVEL_PATH),
                tmp_12.create(|dst| {
                    ffi::find_shortest_path2(dst, save_path);
                }),
            );
        }
        *s.add(SCENE_GRAPH_LEVEL_HAS_BEEN_PREVIOUSLY_SAVED)
            .cast::<bool>() = true;
        {
            let tmp_13 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::basic_string_assign(
                s.add(SCENE_GRAPH_LEVEL_NAME),
                tmp_13.create(|dst| {
                    ffi::basic_string_substr(
                        dst,
                        save_path,
                        slash_position as u64,
                        dot_position.wrapping_sub(slash_position) as u64,
                    );
                }),
            );
        }
        ffi::basic_string_assign_3(
            s.add(SCENE_GRAPH_LEVEL_VISIBLE_NAME),
            s.add(SCENE_GRAPH_LEVEL_NAME),
        );
        let graphics: Ptr = ffi::graphics_instance();
        {
            crate::logging::Line::new(INFO, b"__", b"level_loader.cpp", 731)
                .bytes(b"Saving level: ")
                .text(s.add(SCENE_GRAPH_LEVEL_NAME))
                .newline();
        }
        let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_storage.create(|dst| {
            ffi::init_ti_xml_document(dst);
        });
        let decl: Ptr = ffi::new_ti_xml_declaration(c_text(c"2.0"), c_text(c""), c_text(c""));
        ffi::ti_xml_node_link_end_child(doc, decl);
        let e_root: Ptr = doc;
        // write file type
        let version: Ptr = ffi::new_ti_xml_element(c_text(c"Type"));
        ffi::ti_xml_node_link_end_child(e_root, version);
        ffi::ti_xml_node_link_end_child(version, ffi::new_ti_xml_text(c_text(c"saved")));
        if !view::characters(variant_parent).is_empty() {
            let variant: Ptr = ffi::new_ti_xml_element(c_text(c"VariantOf"));
            ffi::ti_xml_node_link_end_child(
                variant,
                ffi::new_ti_xml_text(view::characters(variant_parent).first),
            );
            ffi::ti_xml_node_link_end_child(e_root, variant);
        }
        let name_el: Ptr = ffi::new_ti_xml_element(c_text(c"Name"));
        ffi::ti_xml_node_link_end_child(e_root, name_el);
        ffi::ti_xml_node_link_end_child(
            name_el,
            ffi::new_ti_xml_text(view::characters(s.add(SCENE_GRAPH_LEVEL_VISIBLE_NAME)).first),
        );
        let desc_el: Ptr = ffi::new_ti_xml_element(c_text(c"Description"));
        ffi::ti_xml_node_link_end_child(e_root, desc_el);
        ffi::ti_xml_node_link_end_child(
            desc_el,
            ffi::new_ti_xml_text(
                view::characters(s.add(SCENE_GRAPH_LEVEL_VISIBLE_DESCRIPTION)).first,
            ),
        );
        let mut shader_el: Ptr = NULL;
        shader_el = ffi::new_ti_xml_element(c_text(c"Shader"));
        ffi::ti_xml_node_link_end_child(
            shader_el,
            ffi::new_ti_xml_text(view::characters(graphics.add(GRAPHICS_POST_SHADER_NAME)).first),
        );
        ffi::ti_xml_node_link_end_child(e_root, shader_el);
        let mut shadow_el: Ptr = NULL;
        shadow_el = ffi::new_ti_xml_element(c_text(c"Shadows"));
        ffi::ti_xml_node_link_end_child(
            shadow_el,
            ffi::new_ti_xml_text(if crate::globals::LEVEL_SHADOWS.get() {
                c_text(c"true")
            } else {
                c_text(c"false")
            }),
        );
        ffi::ti_xml_node_link_end_child(e_root, shadow_el);
        let mut loading_screen_el: Ptr = NULL;
        loading_screen_el = ffi::new_ti_xml_element(c_text(c"LoadingScreen"));
        let loading_screen_image_el: Ptr = ffi::new_ti_xml_element(c_text(c"Image"));
        ffi::ti_xml_node_link_end_child(
            loading_screen_image_el,
            ffi::new_ti_xml_text(
                view::characters(
                    ((*s.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()).add(LEVEL_LOADING_SCREEN))
                        .add(LOADING_SCREEN_IMAGE),
                )
                .first,
            ),
        );
        ffi::ti_xml_node_link_end_child(loading_screen_el, loading_screen_image_el);
        ffi::ti_xml_node_link_end_child(e_root, loading_screen_el);
        {
            crate::logging::Line::new(INFO, b"__", b"level_loader.cpp", 781)
                .bytes(b"Saving terrain and sky...")
                .newline();
        }
        ffi::level_loader_save_terrain(e_root, s);
        {
            let element: Ptr = ffi::new_ti_xml_element(c_text(c"OutOfDate"));
            ffi::ti_xml_node_link_end_child(e_root, element);
            ffi::ti_xml_element_set_attribute(
                element,
                c_text(c"NavMesh"),
                if *graphics.add(GRAPHICS_NAV_MESH_OUT_OF_DATE).cast::<bool>() {
                    c_text(c"true")
                } else {
                    c_text(c"false")
                },
            );
            ffi::ti_xml_element_set_attribute_2(
                element,
                c_text(c"NavMeshParamHash"),
                ffi::hash_nav_mesh_parameters(
                    (*s.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()).add(LEVEL_NAV_MESH_PARAMETERS),
                ) as i32,
            );
        }
        {
            crate::logging::Line::new(INFO, b"__", b"level_loader.cpp", 791)
                .bytes(b"Saving script and spawn points...")
                .newline();
        }
        {
            let ambient_sound_element: Ptr = ffi::new_ti_xml_element(c_text(c"AmbientSounds"));
            ffi::ti_xml_node_link_end_child(e_root, ambient_sound_element);
            let tmp_17 = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_2)));
            let ambient_triangles: Ptr = tmp_17.create(|dst| {
                ffi::threaded_sound_get_ambient_triangles(
                    dst,
                    ffi::engine_get_sound(ffi::engine_instance()),
                );
            });
            {
                let range1: Ptr = ambient_triangles;
                let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin1 = begin1_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<104>(range1).first);
                });
                let end1_storage = std::pin::pin!(Storage::<8>::new(None));
                let end1 = end1_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<104>(range1).last);
                });
                while view::cursor(begin1) != view::cursor(end1) {
                    {
                        let ambient_triangle: Ptr = view::cursor(begin1);
                        {
                            let mut ambient: Ptr = NULL;
                            ambient = ffi::new_ti_xml_element(c_text(c"Ambient"));
                            ffi::ti_xml_node_link_end_child(ambient_sound_element, ambient);
                            ffi::ti_xml_element_set_attribute(
                                ambient,
                                c_text(c"path"),
                                view::characters(ambient_triangle.add(AMBIENT_TRIANGLE_PATH)).first,
                            );
                        }
                    }
                    view::advance_cursor(begin1, 104);
                }
            }
        }
        {
            let element_2: Ptr = ffi::new_ti_xml_element(c_text(c"Script"));
            {
                let tmp_18 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::ti_xml_node_link_end_child(
                    element_2,
                    ffi::new_ti_xml_text(
                        view::characters(tmp_18.create(|dst| {
                            ffi::level_get_level_specific_script(
                                dst,
                                *s.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                            );
                        }))
                        .first,
                    ),
                );
            }
            ffi::ti_xml_node_link_end_child(e_root, element_2);
        }
        {
            if {
                let tmp_19 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::std_different_3(
                    tmp_19.create(|dst| {
                        ffi::level_get_pc_script(
                            dst,
                            *s.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                            NULL,
                        );
                    }),
                    crate::c_text(crate::globals::DEFAULT_PLAYER_SCRIPT),
                )
            } {
                let element_3: Ptr = ffi::new_ti_xml_element(c_text(c"PCScript"));
                {
                    let tmp_20 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::ti_xml_node_link_end_child(
                        element_3,
                        ffi::new_ti_xml_text(
                            view::characters(tmp_20.create(|dst| {
                                ffi::level_get_pc_script(
                                    dst,
                                    *s.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                    NULL,
                                );
                            }))
                            .first,
                        ),
                    );
                }
                ffi::ti_xml_node_link_end_child(e_root, element_3);
            }
        }
        {
            if {
                let tmp_21 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::std_different_3(
                    tmp_21.create(|dst| {
                        ffi::level_get_npc_script(
                            dst,
                            *s.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                            NULL,
                        );
                    }),
                    crate::c_text(crate::globals::DEFAULT_ENEMY_SCRIPT),
                )
            } {
                let element_4: Ptr = ffi::new_ti_xml_element(c_text(c"NPCScript"));
                {
                    let tmp_22 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::ti_xml_node_link_end_child(
                        element_4,
                        ffi::new_ti_xml_text(
                            view::characters(tmp_22.create(|dst| {
                                ffi::level_get_npc_script(
                                    dst,
                                    *s.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                                    NULL,
                                );
                            }))
                            .first,
                        ),
                    );
                }
                ffi::ti_xml_node_link_end_child(e_root, element_4);
            }
        }
        {
            let element_5: Ptr = ffi::new_ti_xml_element(c_text(c"LevelScriptParameters"));
            ffi::ti_xml_node_link_end_child(e_root, element_5);
            ffi::write_script_params_to_xml(
                ffi::script_params_get_parameter_map(ffi::level_script_params(
                    *s.add(SCENE_GRAPH_LEVEL).cast::<Ptr>(),
                )),
                element_5,
            );
        }
        {
            let element_6: Ptr = ffi::new_ti_xml_element(c_text(c"NavMeshParameters"));
            ffi::ti_xml_node_link_end_child(e_root, element_6);
            ffi::write_nav_mesh_parameters_to_xml(
                (*s.add(SCENE_GRAPH_LEVEL).cast::<Ptr>()).add(LEVEL_NAV_MESH_PARAMETERS),
                element_6,
            );
        }
        {
            crate::logging::Line::new(INFO, b"__", b"level_loader.cpp", 836)
                .bytes(b"Saving entities...")
                .newline();
        }
        ffi::map_editor_save_entities(*s.add(SCENE_GRAPH_MAP_EDITOR).cast::<Ptr>(), e_root);
        {
            {
                crate::logging::Line::new(INFO, b"__", b"level_loader.cpp", 840)
                    .bytes(b"Saving recent spawner item list")
                    .newline();
            }
            let elements: Ptr = ffi::new_ti_xml_element(c_text(c"RecentItems"));
            let recent_items_storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
            let recent_items = recent_items_storage.create(|dst| {
                ffi::level_get_recently_created_items(dst, *s.add(SCENE_GRAPH_LEVEL).cast::<Ptr>());
            });
            {
                let range1_2: Ptr = recent_items;
                let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let begin1_2 = begin1_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<128>(range1_2).first);
                });
                let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
                let end1_2 = end1_2_storage.create(|dst| {
                    view::set_pointer(dst, view::elements::<128>(range1_2).last);
                });
                while view::cursor(begin1_2) != view::cursor(end1_2) {
                    {
                        let recent_item: Ptr = view::cursor(begin1_2);
                        {
                            let si: Ptr = recent_item;
                            let element_7: Ptr = ffi::new_ti_xml_element(c_text(c"SpawnerItem"));
                            ffi::ti_xml_element_set_attribute(
                                element_7,
                                c_text(c"display_name"),
                                view::characters(si.add(SPAWNER_ITEM_DISPLAY_NAME)).first,
                            );
                            ffi::ti_xml_element_set_attribute(
                                element_7,
                                c_text(c"path"),
                                view::characters(si.add(SPAWNER_ITEM_PATH)).first,
                            );
                            ffi::ti_xml_element_set_attribute(
                                element_7,
                                c_text(c"thumbnail_path"),
                                view::characters(si.add(SPAWNER_ITEM_THUMBNAIL_PATH)).first,
                            );
                            ffi::ti_xml_node_link_end_child(elements, element_7);
                        }
                    }
                    view::advance_cursor(begin1_2, 128);
                }
            }
            ffi::ti_xml_node_link_end_child(e_root, elements);
        }
        {
            crate::logging::Line::new(INFO, b"__", b"level_loader.cpp", 858)
                .bytes(b"Full Level Save Path: ")
                .text(save_path)
                .newline();
        }
        ffi::ti_xml_document_save_file(doc, save_path);
        {
            crate::logging::Line::new(INFO, b"__", b"level_loader.cpp", 860)
                .bytes(b"Short Level Save Path: ")
                .path(&*(s.add(SCENE_GRAPH_LEVEL_PATH)).cast::<crate::AssetPath>())
                .newline();
        }
    }
}

// CheckGenericType
pub(crate) unsafe extern "C" fn check_generic_type(doc: Ptr) -> u32 {
    unsafe {
        let h_doc_storage = std::pin::pin!(Storage::<8>::new(None));
        let h_doc = h_doc_storage.create(|dst| {
            ffi::init_ti_xml_handle(dst, doc);
        });
        let mut p_node: Ptr = NULL;
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            p_node = ffi::ti_xml_handle_to_node(tmp.create(|dst| {
                ffi::ti_xml_handle_first_child(dst, h_doc, c_text(c"Object"));
            }));
        }
        if p_node != NULL {
            return ENV_OBJECT;
        }
        {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            p_node = ffi::ti_xml_handle_to_node(tmp_2.create(|dst| {
                ffi::ti_xml_handle_first_child(dst, h_doc, c_text(c"Actor"));
            }));
        }
        if p_node != NULL {
            return MOVEMENT_OBJECT;
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            p_node = ffi::ti_xml_handle_to_node(tmp_3.create(|dst| {
                ffi::ti_xml_handle_first_child(dst, h_doc, c_text(c"Sound"));
            }));
        }
        if p_node != NULL {
            return AMBIENT_SOUND_OBJECT;
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            p_node = ffi::ti_xml_handle_to_node(tmp_4.create(|dst| {
                ffi::ti_xml_handle_first_child(dst, h_doc, c_text(c"item"));
            }));
        }
        if p_node != NULL {
            return ITEM_OBJECT;
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<8>::new(None));
            p_node = ffi::ti_xml_handle_to_node(tmp_5.create(|dst| {
                ffi::ti_xml_handle_first_child(dst, h_doc, c_text(c"DecalObject"));
            }));
        }
        if p_node != NULL {
            return DECAL_OBJECT;
        }
        {
            let tmp_6 = std::pin::pin!(Storage::<8>::new(None));
            p_node = ffi::ti_xml_handle_to_node(tmp_6.create(|dst| {
                ffi::ti_xml_handle_first_child(dst, h_doc, c_text(c"Hotspot"));
            }));
        }
        if p_node != NULL {
            return HOTSPOT_OBJECT;
        }
        NO_TYPE
    }
}
