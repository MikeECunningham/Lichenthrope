//! XML/Parsers/levelxmlparser from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: levelxmlparser.cpp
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
#[path = "bindings/levelxmlparser.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text, view};

const LEVEL_XML_PARSER_HASH: usize = 8;
const FILE_HASH_ASSET_HASH: usize = 56;
const LEVEL_XML_PARSER_NAME: usize = 40;
const LEVEL_XML_PARSER_DESCRIPTION: usize = 72;
const LEVEL_XML_PARSER_SHADER: usize = 104;
const LEVEL_XML_PARSER_SCRIPT: usize = 136;
const LEVEL_XML_PARSER_PLAYER_SCRIPT: usize = 168;
const LEVEL_XML_PARSER_ENEMY_SCRIPT: usize = 200;
const LEVEL_XML_PARSER_LOADING_SCREEN: usize = 232;
const LOADING_SCREEN_IMAGE: usize = 0;
const INFO: u32 = 4u32;
const ERROR: u32 = 16u32;
const WARNING: u32 = 8u32;

// LevelXMLParser::Load
pub(crate) unsafe extern "C" fn level_xml_parser_load(this: Ptr, path: Ptr) -> u32 {
    unsafe {
        ffi::level_xml_parser_clear(this);
        let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_storage.create(|dst| {
            ffi::init_ti_xml_document(dst, view::characters(path).first);
        });
        ffi::ti_xml_document_load_file(doc);
        if !ffi::ti_xml_document_error(doc) {
            let e_type: Ptr = ffi::ti_xml_node_first_child_element(doc, c_text(c"Type"));
            let mut c_type: Ptr = c_text(c"");
            if !e_type.is_null() {
                c_type = ffi::ti_xml_element_get_text(e_type);
            }
            if ffi::strmtch(c_type, c_text(c"level_info_cache")) {
                let e_version: Ptr = ffi::ti_xml_node_first_child_element(doc, c_text(c"Version"));
                if !e_version.is_null() {
                    let c_version: Ptr = ffi::ti_xml_element_get_text(e_version);
                    if (ffi::strmtch(c_version, c_text(c"1")) as i32) == (false as i32) {
                        {
                            crate::logging::Line::new(INFO, b"__", b"levelxmlparser.cpp", 50)
                                .bytes(b"level info cache file ")
                                .text(path)
                                .bytes(b" is out of date")
                                .newline();
                        }
                        return false as u32;
                    }
                }
                let e_level_hash: Ptr =
                    ffi::ti_xml_node_first_child_element(doc, c_text(c"LevelHash"));
                if !e_level_hash.is_null() {
                    let c_level_hash: Ptr = ffi::ti_xml_element_get_text(e_level_hash);
                    if !c_level_hash.is_null() {
                        ffi::basic_string_assign(this.add(LEVEL_XML_PARSER_HASH), c_level_hash);
                    }
                }
            } else {
                let level_hash_storage =
                    std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                let level_hash = level_hash_storage.create(|dst| {
                    ffi::asset_manager_load_sync(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        path,
                    );
                });
                if ffi::asset_ref_valid(level_hash) {
                    {
                        let tmp_2 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::basic_string_assign_2(
                            this.add(LEVEL_XML_PARSER_HASH),
                            tmp_2.create(|dst| {
                                ffi::murmur_hash_to_string(
                                    dst,
                                    ffi::asset_ref_get(level_hash).add(FILE_HASH_ASSET_HASH),
                                );
                            }),
                        );
                    }
                }
            }
            let e_name: Ptr = ffi::ti_xml_node_first_child_element(doc, c_text(c"Name"));
            if !e_name.is_null() {
                let c_name: Ptr = ffi::ti_xml_element_get_text(e_name);
                if !c_name.is_null() {
                    ffi::basic_string_assign(this.add(LEVEL_XML_PARSER_NAME), c_name);
                } else {
                    {
                        crate::logging::Line::new(ERROR, b"__", b"levelxmlparser.cpp", 75)
                            .bytes(b"Element \x22Name\x22 in ")
                            .text(path)
                            .bytes(b" is null.")
                            .newline();
                    }
                }
            } else {
                {
                    crate::logging::Line::new(ERROR, b"__", b"levelxmlparser.cpp", 78)
                        .bytes(b"Missing element \x22Name\x22 in ")
                        .text(path)
                        .newline();
                }
            }
            let e_description: Ptr =
                ffi::ti_xml_node_first_child_element(doc, c_text(c"Description"));
            if !e_description.is_null() {
                let c_description: Ptr = ffi::ti_xml_element_get_text(e_description);
                if !c_description.is_null() {
                    ffi::basic_string_assign(this.add(LEVEL_XML_PARSER_DESCRIPTION), c_description);
                }
            }
            let e_shader: Ptr = ffi::ti_xml_node_first_child_element(doc, c_text(c"Shader"));
            if !e_shader.is_null() {
                let c_shader: Ptr = ffi::ti_xml_element_get_text(e_shader);
                if !c_shader.is_null() {
                    ffi::basic_string_assign(this.add(LEVEL_XML_PARSER_SHADER), c_shader);
                }
            }
            let mut e_script: Ptr = ffi::ti_xml_node_first_child_element(doc, c_text(c"Script"));
            if !e_script.is_null() {
                let c_script: Ptr = ffi::ti_xml_element_get_text(e_script);
                if !c_script.is_null() {
                    ffi::basic_string_assign(this.add(LEVEL_XML_PARSER_SCRIPT), c_script);
                }
            }
            e_script = ffi::ti_xml_node_first_child_element(doc, c_text(c"PCScript"));
            if !e_script.is_null() {
                let c_script_2: Ptr = ffi::ti_xml_element_get_text(e_script);
                if !c_script_2.is_null() {
                    ffi::basic_string_assign(this.add(LEVEL_XML_PARSER_PLAYER_SCRIPT), c_script_2);
                }
            }
            e_script = ffi::ti_xml_node_first_child_element(doc, c_text(c"NPCScript"));
            if !e_script.is_null() {
                let c_script_3: Ptr = ffi::ti_xml_element_get_text(e_script);
                if !c_script_3.is_null() {
                    ffi::basic_string_assign(this.add(LEVEL_XML_PARSER_ENEMY_SCRIPT), c_script_3);
                }
            }
            let e_loading_screen: Ptr =
                ffi::ti_xml_node_first_child_element(doc, c_text(c"LoadingScreen"));
            if !e_loading_screen.is_null() {
                let e_image: Ptr =
                    ffi::ti_xml_node_first_child_element(e_loading_screen, c_text(c"Image"));
                if !e_image.is_null() {
                    let c_loading_screen_image: Ptr = ffi::ti_xml_element_get_text(e_image);
                    if !c_loading_screen_image.is_null() {
                        ffi::basic_string_assign(
                            this.add(LEVEL_XML_PARSER_LOADING_SCREEN)
                                .add(LOADING_SCREEN_IMAGE),
                            c_loading_screen_image,
                        );
                    } else {
                        {
                            crate::logging::Line::new(INFO, b"__", b"levelxmlparser.cpp", 129)
                                .bytes(b"Image sub element contents for LoadingScreen is null.")
                                .newline();
                        }
                    }
                } else {
                    {
                        crate::logging::Line::new(WARNING, b"__", b"levelxmlparser.cpp", 132)
                            .bytes(b"Missing Image sub element for LoadingScreen in level")
                            .newline();
                    }
                }
            } else {
                {
                    crate::logging::Line::new(WARNING, b"__", b"levelxmlparser.cpp", 135)
                        .bytes(b"Missing LoadingScreen element in level")
                        .newline();
                }
            }
        } else {
            {
                crate::logging::Line::new(ERROR, b"__", b"levelxmlparser.cpp", 138)
                    .bytes(b"Got a doc error ")
                    .c_string(ffi::ti_xml_document_error_desc(doc))
                    .newline();
            }
            return false as u32;
        }
        true as u32
    }
}

// LevelXMLParser::Save
pub(crate) unsafe extern "C" fn level_xml_parser_save(this: Ptr, path: Ptr) -> bool {
    unsafe {
        let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_storage.create(|dst| {
            ffi::init_ti_xml_document_2(dst);
        });
        let decl: Ptr = ffi::new_ti_xml_declaration(c_text(c"2.0"), c_text(c""), c_text(c""));
        ffi::ti_xml_node_link_end_child(doc, decl);
        let mut e: Ptr = NULL;
        let mut e2: Ptr = NULL;
        e = ffi::new_ti_xml_element(c_text(c"Type"));
        ffi::ti_xml_node_link_end_child(e, ffi::new_ti_xml_text(c_text(c"level_info_cache")));
        ffi::ti_xml_node_link_end_child(doc, e);
        e = ffi::new_ti_xml_element(c_text(c"Version"));
        ffi::ti_xml_node_link_end_child(e, ffi::new_ti_xml_text(c_text(c"1")));
        ffi::ti_xml_node_link_end_child(doc, e);
        e = ffi::new_ti_xml_element(c_text(c"LevelHash"));
        ffi::ti_xml_node_link_end_child(e, ffi::new_ti_xml_text_2(this.add(LEVEL_XML_PARSER_HASH)));
        ffi::ti_xml_node_link_end_child(doc, e);
        e = ffi::new_ti_xml_element(c_text(c"Name"));
        ffi::ti_xml_node_link_end_child(e, ffi::new_ti_xml_text_2(this.add(LEVEL_XML_PARSER_NAME)));
        ffi::ti_xml_node_link_end_child(doc, e);
        e = ffi::new_ti_xml_element(c_text(c"Description"));
        ffi::ti_xml_node_link_end_child(
            e,
            ffi::new_ti_xml_text_2(this.add(LEVEL_XML_PARSER_DESCRIPTION)),
        );
        ffi::ti_xml_node_link_end_child(doc, e);
        e = ffi::new_ti_xml_element(c_text(c"Shader"));
        ffi::ti_xml_node_link_end_child(
            e,
            ffi::new_ti_xml_text_2(this.add(LEVEL_XML_PARSER_SHADER)),
        );
        ffi::ti_xml_node_link_end_child(doc, e);
        e = ffi::new_ti_xml_element(c_text(c"Script"));
        ffi::ti_xml_node_link_end_child(
            e,
            ffi::new_ti_xml_text_2(this.add(LEVEL_XML_PARSER_SCRIPT)),
        );
        ffi::ti_xml_node_link_end_child(doc, e);
        e = ffi::new_ti_xml_element(c_text(c"PCScript"));
        ffi::ti_xml_node_link_end_child(
            e,
            ffi::new_ti_xml_text_2(this.add(LEVEL_XML_PARSER_PLAYER_SCRIPT)),
        );
        ffi::ti_xml_node_link_end_child(doc, e);
        e = ffi::new_ti_xml_element(c_text(c"NPCScript"));
        ffi::ti_xml_node_link_end_child(
            e,
            ffi::new_ti_xml_text_2(this.add(LEVEL_XML_PARSER_ENEMY_SCRIPT)),
        );
        ffi::ti_xml_node_link_end_child(doc, e);
        e = ffi::new_ti_xml_element(c_text(c"LoadingScreen"));
        e2 = ffi::new_ti_xml_element(c_text(c"Image"));
        ffi::ti_xml_node_link_end_child(
            e2,
            ffi::new_ti_xml_text_2(
                this.add(LEVEL_XML_PARSER_LOADING_SCREEN)
                    .add(LOADING_SCREEN_IMAGE),
            ),
        );
        ffi::ti_xml_node_link_end_child(e, e2);
        ffi::ti_xml_node_link_end_child(doc, e);
        ffi::create_parent_dirs(path);
        ffi::ti_xml_document_save_file(doc, view::characters(path).first);
        true
    }
}

// LevelXMLParser::Clear
pub(crate) unsafe extern "C" fn level_xml_parser_clear(this: Ptr) {
    unsafe {
        ffi::basic_string_clear(this.add(LEVEL_XML_PARSER_NAME));
        ffi::basic_string_clear(this.add(LEVEL_XML_PARSER_DESCRIPTION));
        ffi::basic_string_clear(this.add(LEVEL_XML_PARSER_SHADER));
        ffi::basic_string_clear(this.add(LEVEL_XML_PARSER_SCRIPT));
        ffi::basic_string_clear(this.add(LEVEL_XML_PARSER_PLAYER_SCRIPT));
        ffi::basic_string_clear(this.add(LEVEL_XML_PARSER_ENEMY_SCRIPT));
    }
}

pub(crate) mod interface {
    use super::{
        level_xml_parser_clear as clear, level_xml_parser_load as load,
        level_xml_parser_save as save,
    };
    crate::class::derived_class!("14LevelXMLParser", crate::xml::parsers::base::INFO;load,save,clear);
}
