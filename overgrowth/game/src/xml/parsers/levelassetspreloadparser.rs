//! XML/Parsers/levelassetspreloadparser from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: levelassetpreloadparser.cpp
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
#[path = "bindings/levelassetspreloadparser.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text, view};

const ASSET_PATH: usize = 0;
const ASSET_LEVEL_NAME: usize = 32;
const ASSET_ASSET_TYPE: usize = 68;
const ASSET_ALL_LEVELS: usize = 64;
const ASSET_LOAD_FLAGS: usize = 72;
const LEVEL_ASSET_PRELOAD_PARSER_ASSETS: usize = 8;
const WARNING: u32 = 8u32;
const UNKNOWN: u32 = 0u32;

// LevelAssetPreloadParser::Load
pub(crate) unsafe extern "C" fn level_asset_preload_parser_load(this: Ptr, path: Ptr) -> u32 {
    unsafe {
        let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_storage.create(|dst| {
            ffi::init_ti_xml_document(dst, view::characters(path).first);
        });
        ffi::ti_xml_document_load_file(doc);
        if !ffi::ti_xml_document_error(doc) {
            let p_root: Ptr = ffi::ti_xml_document_root_element(doc);
            if !p_root.is_null() {
                let mut e: Ptr = ffi::ti_xml_node_first_child_element(p_root, c_text(c"Asset"));
                while !e.is_null() {
                    let a_storage = std::pin::pin!(Storage::<80>::new(Some(ffi::drop_asset)));
                    let a = a_storage.create(|dst| {
                        ffi::init_asset(dst);
                    });
                    ffi::basic_string_assign(
                        a.add(ASSET_PATH),
                        ffi::null_as_empty(ffi::ti_xml_element_attribute(e, c_text(c"path"))),
                    );
                    ffi::basic_string_assign(
                        a.add(ASSET_LEVEL_NAME),
                        ffi::null_as_empty(ffi::ti_xml_element_attribute(e, c_text(c"level_name"))),
                    );
                    *a.add(ASSET_ASSET_TYPE).cast::<u32>() = ffi::get_asset_type_value(
                        ffi::null_as_empty(ffi::ti_xml_element_attribute(e, c_text(c"asset_type"))),
                    );
                    let all_levels: i32 =
                        ffi::says_true(ffi::ti_xml_element_attribute(e, c_text(c"all_levels")));
                    if all_levels == 1i32 {
                        *a.add(ASSET_ALL_LEVELS).cast::<bool>() = true;
                    } else {
                        if all_levels == 0i32 {
                            *a.add(ASSET_ALL_LEVELS).cast::<bool>() = false;
                        } else {
                            if all_levels == 1i32.wrapping_neg() {
                                {
                                    crate::logging::Line::new(
                                        WARNING,
                                        b"__",
                                        b"levelassetspreloadparser.cpp",
                                        53,
                                    )
                                    .bytes(b"Unexpected string in all_levels attribute")
                                    .newline();
                                }
                            } else {
                                if all_levels == 2i32.wrapping_neg() {
                                    *a.add(ASSET_ALL_LEVELS).cast::<bool>() = false;
                                }
                            }
                        }
                    }
                    ffi::string_flags_to_uint32(
                        a.add(ASSET_LOAD_FLAGS),
                        ffi::null_as_empty(ffi::ti_xml_element_attribute(e, c_text(c"load_flags"))),
                    );
                    ffi::vector_push_back(this.add(LEVEL_ASSET_PRELOAD_PARSER_ASSETS), a);
                    e = ffi::ti_xml_node_next_sibling_element(e, c_text(c"Asset"));
                }
            }
        }
        0i32 as u32
    }
}

// LevelAssetPreloadParser::Save
pub(crate) unsafe extern "C" fn level_asset_preload_parser_save(_this: Ptr, _path: Ptr) -> bool {
    false
}

// LevelAssetPreloadParser::Clear
pub(crate) unsafe extern "C" fn level_asset_preload_parser_clear(this: Ptr) {
    unsafe {
        ffi::vector_clear(this.add(LEVEL_ASSET_PRELOAD_PARSER_ASSETS));
    }
}

// LevelAssetPreloadParser::Asset::Asset
pub(crate) unsafe extern "C" fn initialize_asset_asset(this: Ptr) {
    unsafe {
        ffi::init_basic_string(this.add(ASSET_PATH));
        ffi::init_basic_string(this.add(ASSET_LEVEL_NAME));
        *this.add(ASSET_LOAD_FLAGS).cast::<u32>() = 0i32 as u32;
        *this.add(ASSET_ASSET_TYPE).cast::<u32>() = UNKNOWN;
    }
}

pub(crate) mod interface {
    use super::{
        level_asset_preload_parser_clear as clear, level_asset_preload_parser_load as load,
        level_asset_preload_parser_save as save,
    };
    crate::class::derived_class!("23LevelAssetPreloadParser","13XMLParserBase";load,save,clear);
}
