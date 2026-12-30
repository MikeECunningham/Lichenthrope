//! Asset/Asset/songlistfile from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: songlistfile.cpp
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
#[path = "bindings/songlistfile.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text};

const ASSET_PATH: usize = 16;
const SONG_LIST_FILE_SONG_PATHS: usize = 56;
const INFO: u32 = 4u32;
const ERROR: u32 = 16u32;

// SongListFile::Load
pub(crate) unsafe extern "C" fn song_list_file_load(this: Ptr, path: Ptr, _load_flags: u32) -> i32 {
    unsafe {
        ffi::map_clear(this.add(SONG_LIST_FILE_SONG_PATHS));
        ffi::basic_string_assign(this.add(ASSET_PATH), c_text(c""));
        let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_storage.create(|dst| {
            ffi::init_ti_xml_document(dst);
        });
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::load_xml_retryable(
                doc,
                this.add(ASSET_PATH),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Song list"));
                }),
            )
        } {
            ffi::basic_string_assign_2(this.add(ASSET_PATH), path);
            if ffi::ti_xml_document_error(doc) {
                5i32
            } else {
                let h_doc_storage = std::pin::pin!(Storage::<8>::new(None));
                let h_doc = h_doc_storage.create(|dst| {
                    ffi::init_ti_xml_handle(dst, doc);
                });
                let h_root_storage = std::pin::pin!(Storage::<8>::new(None));
                let h_root = h_root_storage.create(|dst| {
                    ffi::ti_xml_handle_first_child_element(dst, h_doc);
                });
                let mut field: Ptr =
                    ffi::ti_xml_node_first_child_element(ffi::ti_xml_handle_to_element(h_root));
                while !field.is_null() {
                    {
                        let field_str_storage =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let field_str = field_str_storage.create(|dst| {
                            ffi::init_basic_string(dst, ffi::ti_xml_node_value(field));
                        });
                        ffi::basic_string_assign(
                            ffi::map_at(this.add(SONG_LIST_FILE_SONG_PATHS), field_str),
                            ffi::ti_xml_element_attribute(field, c_text(c"path")),
                        );
                        {
                            crate::logging::Line::new(INFO, b"__", b"songlistfile.cpp", 55)
                                .bytes(b"Loaded song ")
                                .text(field_str)
                                .bytes(b" -> ")
                                .text(ffi::map_at(this.add(SONG_LIST_FILE_SONG_PATHS), field_str))
                                .newline();
                        }
                    }
                    field = ffi::ti_xml_node_next_sibling_element(field);
                }
                0i32
            }
        } else {
            {
                crate::logging::Line::new(ERROR, b"__", b"songlistfile.cpp", 60)
                    .bytes(b"Unable to load SongListFile ")
                    .text(path)
                    .newline();
            }
            2i32
        }
    }
}

// SongListFile::GetLoadErrorString
pub(crate) unsafe extern "C" fn song_list_file_get_load_error_string(_this: Ptr) -> Ptr {
    c_text(c"")
}

// SongListFile::Unload
pub(crate) unsafe extern "C" fn song_list_file_unload(_this: Ptr) {
    {}
}

// SongListFile::NewLoader
pub(crate) unsafe extern "C" fn song_list_file_new_loader(_this: Ptr) -> Ptr {
    unsafe { crate::asset::assetloaderbase::songlistfile() }
}

crate::asset::lifetime::asset!(
    "12SongListFile", crate::asset::assetbase::INFO, 136;
    crate::asset::assetbase::loaded, super::song_list_file_new_loader;
    members {
        56 => crate::view::nodes::Ordered<crate::view::nodes::Text,crate::view::nodes::Text>,
        104 => crate::view::nodes::Text,
    }
);
