//! Internal/returnpathutil from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: returnpathutil.cpp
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
#[path = "bindings/returnpathutil.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text, view};

const ERROR: u32 = 16u32;

// (anonymous namespace)::GetTypeFromXML
unsafe fn anonymous_namespace_get_type_from_xml(output: Ptr, path: Ptr) -> Ptr {
    unsafe {
        let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_storage.create(|dst| {
            ffi::init_ti_xml_document(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::load_xml_retryable(
                doc,
                path,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Unknown"));
                }),
            );
        }
        if ffi::ti_xml_document_error(doc) {
            {
                crate::logging::Line::new(ERROR, b"__", b"returnpathutil.cpp", 49)
                    .bytes(b"Problem loading xml document ")
                    .text(path)
                    .bytes(b" error: ")
                    .c_string(ffi::ti_xml_document_error_desc(doc))
                    .newline();
            }
            ffi::init_basic_string(output, c_text(c"UNKNOWN"));
            return output;
        }
        let h_doc_storage = std::pin::pin!(Storage::<8>::new(None));
        let h_doc = h_doc_storage.create(|dst| {
            ffi::init_ti_xml_handle(dst, doc);
        });
        let mut root: Ptr = {
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            ffi::ti_xml_handle_to_element(tmp_3.create(|dst| {
                ffi::ti_xml_handle_first_child_element(dst, h_doc);
            }))
        };
        while !root.is_null() {
            let type_value_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let type_value = type_value_storage.create(|dst| {
                ffi::init_basic_string(dst, ffi::ti_xml_node_value(root));
            });
            if ffi::std_equal(type_value, c_text(c"Type")) {
                ffi::init_basic_string_2(output, type_value);
                return output;
            }
            root = ffi::ti_xml_node_next_sibling_element(root);
        }
        {
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            root = ffi::ti_xml_handle_to_element(tmp_4.create(|dst| {
                ffi::ti_xml_handle_first_child_element(dst, h_doc);
            }));
        }
        while !root.is_null() {
            let type_value_2_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let type_value_2 = type_value_2_storage.create(|dst| {
                ffi::init_basic_string(dst, ffi::ti_xml_node_value(root));
            });
            {
                match *(view::characters(type_value_2).get(0i32 as u64)).cast::<i8>() as i32 {
                    key if key == (97i8 as i32) => {
                        if ffi::std_equal(type_value_2, c_text(c"attack")) {
                            ffi::init_basic_string(output, c_text(c"attack"));
                            return output;
                        }
                    }
                    key if key == (65i8 as i32) => {
                        if ffi::std_equal(type_value_2, c_text(c"Actor")) {
                            ffi::init_basic_string(output, c_text(c"actor"));
                            return output;
                        }
                    }
                    key if key == (99i8 as i32) => {
                        if ffi::std_equal(type_value_2, c_text(c"character")) {
                            ffi::init_basic_string(output, c_text(c"character"));
                            return output;
                        }
                    }
                    key if key == (68i8 as i32) => {
                        if ffi::std_equal(type_value_2, c_text(c"DecalObject")) {
                            ffi::init_basic_string(output, c_text(c"decal"));
                            return output;
                        }
                    }
                    key if key == (72i8 as i32) => {
                        if ffi::std_equal(type_value_2, c_text(c"Hotspot")) {
                            ffi::init_basic_string(output, c_text(c"hotspot"));
                            return output;
                        }
                    }
                    key if key == (105i8 as i32) => {
                        if ffi::std_equal(type_value_2, c_text(c"item")) {
                            ffi::init_basic_string(output, c_text(c"item"));
                            return output;
                        }
                    }
                    key if key == (76i8 as i32) => {
                        if ffi::std_equal(type_value_2, c_text(c"Level")) {
                            ffi::init_basic_string(output, c_text(c"level"));
                            return output;
                        }
                    }
                    key if key == (109i8 as i32) => {
                        if ffi::std_equal(type_value_2, c_text(c"material")) {
                            ffi::init_basic_string(output, c_text(c"material"));
                            return output;
                        }
                    }
                    key if key == (79i8 as i32) => {
                        if ffi::std_equal(type_value_2, c_text(c"Object")) {
                            ffi::init_basic_string(output, c_text(c"envobject"));
                            return output;
                        }
                    }
                    key if key == (112i8 as i32) => {
                        if ffi::std_equal(type_value_2, c_text(c"particle")) {
                            ffi::init_basic_string(output, c_text(c"particle"));
                            return output;
                        }
                    }
                    key if key == (114i8 as i32) => {
                        match *(view::characters(type_value_2).get(1i32 as u64)).cast::<i8>() as i32
                        {
                            key if key == (101i8 as i32) => {
                                if ffi::std_equal(type_value_2, c_text(c"reaction")) {
                                    ffi::init_basic_string(output, c_text(c"reaction"));
                                    return output;
                                }
                            }
                            key if key == (105i8 as i32) => {
                                if ffi::std_equal(type_value_2, c_text(c"rig")) {
                                    ffi::init_basic_string(output, c_text(c"rig"));
                                    return output;
                                }
                            }
                            _ => {}
                        }
                    }
                    key if key == (115i8 as i32) => {
                        match *(view::characters(type_value_2).get(1i32 as u64)).cast::<i8>() as i32
                        {
                            key if key == (97i8 as i32) => {
                                if ffi::std_equal(type_value_2, c_text(c"saved")) {
                                    ffi::init_basic_string(output, c_text(c"saved"));
                                    return output;
                                }
                            }
                            key if key == (111i8 as i32) => {
                                match *(view::characters(type_value_2).get(2i32 as u64))
                                    .cast::<i8>() as i32
                                {
                                    key if key == (110i8 as i32) => {
                                        if ffi::std_equal(type_value_2, c_text(c"songlist")) {
                                            ffi::init_basic_string(output, c_text(c"songlist"));
                                            return output;
                                        }
                                    }
                                    key if key == (117i8 as i32) => {
                                        if ffi::std_equal(type_value_2, c_text(c"soundgroup")) {
                                            ffi::init_basic_string(output, c_text(c"soundgroup"));
                                            return output;
                                        }
                                    }
                                    _ => {}
                                }
                            }
                            _ => {}
                        }
                    }
                    key if key == (83i8 as i32) => {
                        match *(view::characters(type_value_2).get(1i32 as u64)).cast::<i8>() as i32
                        {
                            key if key == (111i8 as i32) => {
                                if ffi::std_equal(type_value_2, c_text(c"Sound")) {
                                    ffi::init_basic_string(output, c_text(c"ambientsound"));
                                    return output;
                                }
                            }
                            key if key == (121i8 as i32) => {
                                if ffi::std_equal(type_value_2, c_text(c"SyncedAnimationGroup")) {
                                    ffi::init_basic_string(output, c_text(c"synced_animation"));
                                    return output;
                                }
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
            root = ffi::ti_xml_node_next_sibling_element(root);
        }
        {
            crate::logging::Line::new(ERROR, b"__", b"returnpathutil.cpp", 174)
                .bytes(b"Unable to find a type string for ")
                .text(path)
                .newline();
        }
        ffi::init_basic_string(output, c_text(c"UNKONWN"));
        output
    }
}

// ReturnPathUtil::GetTypeFromFilePath
pub(crate) unsafe extern "C" fn return_path_util_get_type_from_file_path(
    output: Ptr,
    path: Ptr,
) -> Ptr {
    unsafe {
        let mut final_dot: u64 = ffi::basic_string_rfind(path, 46i8);
        if final_dot == 18446744073709551615u64 {
            ffi::fatal_error(
                c_text(c"Error"),
                c_text(c"File has no extension: %s"),
                view::characters(path).first,
            );
        }
        final_dot = final_dot.wrapping_add(1u64);
        let suffix_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let suffix = suffix_storage.create(|dst| {
            ffi::basic_string_substr(
                dst,
                path,
                final_dot,
                view::characters(path).len().wrapping_sub(final_dot),
            );
        });
        {
            match *(view::characters(suffix).get(0i32 as u64)).cast::<i8>() as i32 {
                key if key == (97i8 as i32) => {
                    match *(view::characters(suffix).get(1i32 as u64)).cast::<i8>() as i32 {
                        key if key == (110i8 as i32) => {
                            if ffi::std_equal(suffix, c_text(c"anm")) {
                                ffi::init_basic_string(output, c_text(c"animation"));
                                return output;
                            }
                        }
                        key if key == (115i8 as i32) => {
                            if ffi::std_equal(suffix, c_text(c"as")) {
                                ffi::init_basic_string(output, c_text(c"script"));
                                return output;
                            }
                        }
                        _ => {}
                    }
                }
                key if key == (100i8 as i32) => {
                    if ffi::std_equal(suffix, c_text(c"dds")) {
                        ffi::init_basic_string(output, c_text(c"texture"));
                        return output;
                    }
                }
                key if key == (104i8 as i32) => {
                    if ffi::std_equal(suffix, c_text(c"html")) {
                        ffi::init_basic_string(output, c_text(c"webpage"));
                        return output;
                    }
                }
                key if key == (111i8 as i32) => {
                    match *(view::characters(suffix).get(1i32 as u64)).cast::<i8>() as i32 {
                        key if key == (98i8 as i32) => {
                            if ffi::std_equal(suffix, c_text(c"obj")) {
                                ffi::init_basic_string(output, c_text(c"model"));
                                return output;
                            }
                        }
                        key if key == (115i8 as i32) => {
                            if ffi::std_equal(suffix, c_text(c"ogg")) {
                                ffi::init_basic_string(output, c_text(c"song"));
                                return output;
                            }
                        }
                        _ => {}
                    }
                }
                key if key == (112i8 as i32) => {
                    match *(view::characters(suffix).get(1i32 as u64)).cast::<i8>() as i32 {
                        key if key == (104i8 as i32) => {
                            if ffi::std_equal(suffix, c_text(c"png")) {
                                ffi::init_basic_string(output, c_text(c"texture"));
                                return output;
                            }
                        }
                        key if key == (110i8 as i32) => {
                            if ffi::std_equal(suffix, c_text(c"phxbn")) {
                                ffi::init_basic_string(output, c_text(c"skeleton"));
                                return output;
                            }
                        }
                        _ => {}
                    }
                }
                key if key == (116i8 as i32) => {
                    match *(view::characters(suffix).get(1i32 as u64)).cast::<i8>() as i32 {
                        key if key == (103i8 as i32) => {
                            if ffi::std_equal(suffix, c_text(c"tga")) {
                                ffi::init_basic_string(output, c_text(c"texture"));
                                return output;
                            }
                        }
                        key if key == (116i8 as i32) => {
                            if ffi::std_equal(suffix, c_text(c"ttf")) {
                                ffi::init_basic_string(output, c_text(c"font"));
                                return output;
                            }
                        }
                        _ => {}
                    }
                }
                key if key == (119i8 as i32) => {
                    if ffi::std_equal(suffix, c_text(c"wav")) {
                        ffi::init_basic_string(output, c_text(c"sound"));
                        return output;
                    }
                }
                key if key == (120i8 as i32) => {
                    if ffi::std_equal(suffix, c_text(c"xml")) {
                        anonymous_namespace_get_type_from_xml(output, path);
                        return output;
                    }
                }
                _ => {}
            }
        }
        ffi::fatal_error(
            c_text(c"Error"),
            c_text(c"File suffix unknown: %s"),
            view::characters(suffix).first,
        );
        ffi::init_basic_string(output, c_text(c""));
        output
    }
}

// ReturnPathUtil::ReturnPathsFromPath
pub(crate) unsafe extern "C" fn return_path_util_return_paths_from_path(path: Ptr, path_set: Ptr) {
    unsafe {
        let type_value_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let type_value = type_value_storage.create(|dst| {
            ffi::return_path_util_get_type_from_file_path(dst, path);
        });
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                tmp_3.create(|dst| {
                    ffi::set_find(
                        dst,
                        path_set,
                        tmp_2.create(|dst| {
                            ffi::std_add_2(
                                dst,
                                tmp.create(|dst| {
                                    ffi::std_add(dst, type_value, c_text(c" "));
                                }),
                                path,
                            );
                        }),
                    );
                }),
                tmp_4.create(|dst| {
                    ffi::set_end(dst, path_set);
                }),
            )
        } {
            return;
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_7 = std::pin::pin!(Storage::<16>::new(None));
            tmp_7.create(|dst| {
                ffi::set_insert(
                    dst,
                    path_set,
                    tmp_6.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            tmp_5.create(|dst| {
                                ffi::std_add(dst, type_value, c_text(c" "));
                            }),
                            path,
                        );
                    }),
                );
            });
        }
        {
            match *(view::characters(type_value).get(0i32 as u64)).cast::<i8>() as i32 {
                key if key == (97i8 as i32) => {
                    match *(view::characters(type_value).get(1i32 as u64)).cast::<i8>() as i32 {
                        key if key == (99i8 as i32) => {
                            if ffi::std_equal(path, c_text(c"actor")) {
                                let a_storage =
                                    std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                                let a = a_storage.create(|dst| {
                                    ffi::asset_manager_load_sync(
                                        dst,
                                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                                        path,
                                    );
                                });
                                if ffi::asset_ref_valid(a) {
                                    ffi::actor_file_return_paths(ffi::asset_ref_get(a), path_set);
                                } else {
                                    {
                                        crate::logging::Line::new(
                                            ERROR,
                                            b"__",
                                            b"returnpathutil.cpp",
                                            288,
                                        )
                                        .bytes(b"Failed retrieving paths from ActorFile")
                                        .text(path)
                                        .newline();
                                    }
                                }
                            }
                        }
                        key if key == (109i8 as i32) => {
                            if ffi::std_equal(path, c_text(c"ambientsound")) {
                                let a_2_storage =
                                    std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
                                let a_2 = a_2_storage.create(|dst| {
                                    ffi::asset_manager_load_sync_2(
                                        dst,
                                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                                        path,
                                    );
                                });
                                if ffi::asset_ref_valid_2(a_2) {
                                    ffi::ambient_sound_return_paths(
                                        ffi::asset_ref_get_2(a_2),
                                        path_set,
                                    );
                                } else {
                                    {
                                        crate::logging::Line::new(
                                            ERROR,
                                            b"__",
                                            b"returnpathutil.cpp",
                                            291,
                                        )
                                        .bytes(b"Failed retrieving paths from AmbientSound")
                                        .text(path)
                                        .newline();
                                    }
                                }
                            }
                        }
                        key if key == (116i8 as i32) => {
                            if ffi::std_equal(path, c_text(c"attack")) {
                                let a_3_storage =
                                    std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_3)));
                                let a_3 = a_3_storage.create(|dst| {
                                    ffi::asset_manager_load_sync_3(
                                        dst,
                                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                                        path,
                                    );
                                });
                                if ffi::asset_ref_valid_3(a_3) {
                                    ffi::attack_return_paths(ffi::asset_ref_get_3(a_3), path_set);
                                } else {
                                    {
                                        crate::logging::Line::new(
                                            ERROR,
                                            b"__",
                                            b"returnpathutil.cpp",
                                            294,
                                        )
                                        .bytes(b"Failed retrieving paths from Attack")
                                        .text(path)
                                        .newline();
                                    }
                                }
                            }
                        }
                        key if key == (110i8 as i32) => {
                            if ffi::std_equal(path, c_text(c"animation")) {
                                let a_4_storage =
                                    std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_4)));
                                let a_4 = a_4_storage.create(|dst| {
                                    ffi::asset_manager_load_sync_4(
                                        dst,
                                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                                        path,
                                    );
                                });
                                if ffi::asset_ref_valid_4(a_4) {
                                    ffi::animation_return_paths(
                                        ffi::asset_ref_get_4(a_4),
                                        path_set,
                                    );
                                } else {
                                    {
                                        crate::logging::Line::new(
                                            ERROR,
                                            b"__",
                                            b"returnpathutil.cpp",
                                            297,
                                        )
                                        .bytes(b"Failed retrieving paths from Animation")
                                        .text(path)
                                        .newline();
                                    }
                                }
                            }
                        }
                        _ => {
                            crate::logging::Line::new(ERROR, b"__", b"returnpathutil.cpp", 300)
                                .bytes(b"Found no match for the string ")
                                .text(type_value)
                                .newline();
                        }
                    }
                }
                key if key == (99i8 as i32) => {
                    if ffi::std_equal(path, c_text(c"character")) {
                        let a_5_storage =
                            std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_5)));
                        let a_5 = a_5_storage.create(|dst| {
                            ffi::asset_manager_load_sync_5(
                                dst,
                                ffi::engine_get_asset_manager(ffi::engine_instance()),
                                path,
                            );
                        });
                        if ffi::asset_ref_valid_5(a_5) {
                            ffi::character_return_paths(ffi::asset_ref_get_5(a_5), path_set);
                        } else {
                            {
                                crate::logging::Line::new(ERROR, b"__", b"returnpathutil.cpp", 305)
                                    .bytes(b"Failed retrieving paths from Character")
                                    .text(path)
                                    .newline();
                            }
                        }
                    }
                }
                key if key == (100i8 as i32) => {
                    if ffi::std_equal(path, c_text(c"decal")) {
                        let a_6_storage =
                            std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_6)));
                        let a_6 = a_6_storage.create(|dst| {
                            ffi::asset_manager_load_sync_6(
                                dst,
                                ffi::engine_get_asset_manager(ffi::engine_instance()),
                                path,
                            );
                        });
                        if ffi::asset_ref_valid_6(a_6) {
                            ffi::decal_file_return_paths(ffi::asset_ref_get_6(a_6), path_set);
                        } else {
                            {
                                crate::logging::Line::new(ERROR, b"__", b"returnpathutil.cpp", 308)
                                    .bytes(b"Failed retrieving paths from DecalFile")
                                    .text(path)
                                    .newline();
                            }
                        }
                    }
                }
                key if key == (101i8 as i32) => {
                    if ffi::std_equal(path, c_text(c"envobject")) {
                        let a_7_storage =
                            std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_7)));
                        let a_7 = a_7_storage.create(|dst| {
                            ffi::asset_manager_load_sync_7(
                                dst,
                                ffi::engine_get_asset_manager(ffi::engine_instance()),
                                path,
                            );
                        });
                        if ffi::asset_ref_valid_7(a_7) {
                            ffi::object_file_return_paths(ffi::asset_ref_get_7(a_7), path_set);
                        } else {
                            {
                                crate::logging::Line::new(ERROR, b"__", b"returnpathutil.cpp", 311)
                                    .bytes(b"Failed retrieving paths from ObjectFile")
                                    .text(path)
                                    .newline();
                            }
                        }
                    }
                }
                key if key == (104i8 as i32) => {
                    if ffi::std_equal(path, c_text(c"hotspot")) {
                        let a_8_storage =
                            std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_8)));
                        let a_8 = a_8_storage.create(|dst| {
                            ffi::asset_manager_load_sync_8(
                                dst,
                                ffi::engine_get_asset_manager(ffi::engine_instance()),
                                path,
                            );
                        });
                        if ffi::asset_ref_valid_8(a_8) {
                            ffi::hotspot_file_return_paths(ffi::asset_ref_get_8(a_8), path_set);
                        } else {
                            {
                                crate::logging::Line::new(ERROR, b"__", b"returnpathutil.cpp", 314)
                                    .bytes(b"Failed retrieving paths from HotspotFile")
                                    .text(path)
                                    .newline();
                            }
                        }
                    }
                }
                key if key == (105i8 as i32) => {
                    if ffi::std_equal(path, c_text(c"item")) {
                        let a_9_storage =
                            std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_9)));
                        let a_9 = a_9_storage.create(|dst| {
                            ffi::asset_manager_load_sync_9(
                                dst,
                                ffi::engine_get_asset_manager(ffi::engine_instance()),
                                path,
                            );
                        });
                        if ffi::asset_ref_valid_9(a_9) {
                            ffi::item_return_paths(ffi::asset_ref_get_9(a_9), path_set);
                        } else {
                            {
                                crate::logging::Line::new(ERROR, b"__", b"returnpathutil.cpp", 317)
                                    .bytes(b"Failed retrieving paths from Item")
                                    .text(path)
                                    .newline();
                            }
                        }
                    }
                }
                key if key == (109i8 as i32) => {
                    if ffi::std_equal(path, c_text(c"material")) {
                        let a_10_storage =
                            std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_10)));
                        let a_10 = a_10_storage.create(|dst| {
                            ffi::asset_manager_load_sync_10(
                                dst,
                                ffi::engine_get_asset_manager(ffi::engine_instance()),
                                path,
                            );
                        });
                        if ffi::asset_ref_valid_10(a_10) {
                            ffi::material_return_paths(ffi::asset_ref_get_10(a_10), path_set);
                        } else {
                            {
                                crate::logging::Line::new(ERROR, b"__", b"returnpathutil.cpp", 320)
                                    .bytes(b"Failed retrieving paths from Material")
                                    .text(path)
                                    .newline();
                            }
                        }
                    }
                }
                key if key == (112i8 as i32) => {
                    if ffi::std_equal(type_value, c_text(c"particle")) {}
                }
                key if key == (114i8 as i32) => {
                    match *(view::characters(type_value).get(1i32 as u64)).cast::<i8>() as i32 {
                        key if key == (101i8 as i32) => {
                            if ffi::std_equal(path, c_text(c"reaction")) {
                                let a_11_storage = std::pin::pin!(Storage::<16>::new(Some(
                                    ffi::drop_asset_ref_11
                                )));
                                let a_11 = a_11_storage.create(|dst| {
                                    ffi::asset_manager_load_sync_11(
                                        dst,
                                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                                        path,
                                    );
                                });
                                if ffi::asset_ref_valid_11(a_11) {
                                    ffi::reaction_return_paths(
                                        ffi::asset_ref_get_11(a_11),
                                        path_set,
                                    );
                                } else {
                                    {
                                        crate::logging::Line::new(
                                            ERROR,
                                            b"__",
                                            b"returnpathutil.cpp",
                                            329,
                                        )
                                        .bytes(b"Failed retrieving paths from Reaction")
                                        .text(path)
                                        .newline();
                                    }
                                }
                            }
                        }
                        key if key == (105i8 as i32) => {
                            if ffi::std_equal(type_value, c_text(c"rig")) {}
                        }
                        _ => {
                            crate::logging::Line::new(ERROR, b"__", b"returnpathutil.cpp", 336)
                                .bytes(b"Found no match for the string ")
                                .text(type_value)
                                .newline();
                        }
                    }
                }
                key if key == (115i8 as i32) => {
                    match *(view::characters(type_value).get(1i32 as u64)).cast::<i8>() as i32 {
                        key if key == (97i8 as i32) => {
                            if ffi::std_equal(type_value, c_text(c"saved")) {}
                        }
                        key if key == (111i8 as i32) => {
                            match *(view::characters(type_value).get(2i32 as u64)).cast::<i8>()
                                as i32
                            {
                                key if key == (110i8 as i32) => {
                                    if ffi::std_equal(type_value, c_text(c"songlist")) {}
                                }
                                key if key == (117i8 as i32) => {
                                    if ffi::std_equal(path, c_text(c"soundgroup")) {
                                        let a_12_storage = std::pin::pin!(Storage::<16>::new(
                                            Some(ffi::drop_asset_ref_12)
                                        ));
                                        let a_12 = a_12_storage.create(|dst| {
                                            ffi::asset_manager_load_sync_12(
                                                dst,
                                                ffi::engine_get_asset_manager(
                                                    ffi::engine_instance(),
                                                ),
                                                path,
                                            );
                                        });
                                        if ffi::asset_ref_valid_12(a_12) {
                                            ffi::sound_group_info_return_paths(
                                                ffi::asset_ref_get_12(a_12),
                                                path_set,
                                            );
                                        } else {
                                            {
                                                crate::logging::Line::new(
                                                    ERROR,
                                                    b"__",
                                                    b"returnpathutil.cpp",
                                                    353,
                                                )
                                                .bytes(
                                                    b"Failed retrieving paths from SoundGroupInfo",
                                                )
                                                .text(path)
                                                .newline();
                                            }
                                        }
                                    }
                                }
                                _ => {
                                    crate::logging::Line::new(
                                        ERROR,
                                        b"__",
                                        b"returnpathutil.cpp",
                                        356,
                                    )
                                    .bytes(b"Found no match for the string ")
                                    .text(type_value)
                                    .newline();
                                }
                            }
                        }
                        key if key == (121i8 as i32) => {
                            if ffi::std_equal(path, c_text(c"synced_animation")) {
                                let a_13_storage = std::pin::pin!(Storage::<16>::new(Some(
                                    ffi::drop_asset_ref_13
                                )));
                                let a_13 = a_13_storage.create(|dst| {
                                    ffi::asset_manager_load_sync_13(
                                        dst,
                                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                                        path,
                                    );
                                });
                                if ffi::asset_ref_valid_13(a_13) {
                                    ffi::synced_animation_group_return_paths(
                                        ffi::asset_ref_get_13(a_13),
                                        path_set,
                                    );
                                } else {
                                    {
                                        crate::logging::Line::new(
                                            ERROR,
                                            b"__",
                                            b"returnpathutil.cpp",
                                            361,
                                        )
                                        .bytes(b"Failed retrieving paths from SyncedAnimationGroup")
                                        .text(path)
                                        .newline();
                                    }
                                }
                            }
                        }
                        _ => {
                            crate::logging::Line::new(ERROR, b"__", b"returnpathutil.cpp", 364)
                                .bytes(b"Found no match for the string ")
                                .text(type_value)
                                .newline();
                        }
                    }
                }
                key if key == (116i8 as i32) => {
                    if ffi::std_equal(type_value, c_text(c"texture")) {}
                }
                _ => {
                    crate::logging::Line::new(ERROR, b"__", b"returnpathutil.cpp", 373)
                        .bytes(b"Found no match for the string ")
                        .text(type_value)
                        .newline();
                }
            }
        }
    }
}
