//! Asset/Asset/voicefile from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: voicefile.cpp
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
#[path = "bindings/voicefile.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text};

const ASSET_PATH: usize = 16;
const VOICE_FILE_VOICE_PATHS: usize = 56;
const PAIR_SECOND: usize = 32;
const VOICE_FILE_NULL_STRING: usize = 104;
const ERROR: u32 = 16u32;

// VoiceFile::ReportLoad
pub(crate) unsafe extern "C" fn voice_file_report_load(_this: Ptr) {
    {}
}

// VoiceFile::Load
pub(crate) unsafe extern "C" fn voice_file_load(this: Ptr, path: Ptr, _load_flags: u32) -> i32 {
    unsafe {
        let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_storage.create(|dst| {
            ffi::init_ti_xml_document(dst);
        });
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::load_xml(
                doc,
                path,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Voice"));
                }),
            )
        } {
            if (ffi::ti_xml_document_error(doc) as i32) == (false as i32) {
                ffi::map_clear(this.add(VOICE_FILE_VOICE_PATHS));
                let h_doc_storage = std::pin::pin!(Storage::<8>::new(None));
                let h_doc = h_doc_storage.create(|dst| {
                    ffi::init_ti_xml_handle(dst, doc);
                });
                let h_root_storage = std::pin::pin!(Storage::<8>::new(None));
                let h_root = h_root_storage.create(|dst| {
                    ffi::ti_xml_handle_first_child_element(dst, h_doc);
                });
                if !ffi::ti_xml_handle_to_element(h_root).is_null() {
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
                                ffi::map_at(this.add(VOICE_FILE_VOICE_PATHS), field_str),
                                ffi::ti_xml_element_attribute(field, c_text(c"path")),
                            );
                        }
                        field = ffi::ti_xml_node_next_sibling_element(field);
                    }
                } else {
                    {
                        crate::logging::Line::new(ERROR, b"__", b"voicefile.cpp", 59)
                            .bytes(
                                b"Error reading data out of XML state, missing root element in: ",
                            )
                            .text(path)
                            .newline();
                    }
                    return 5i32;
                }
            } else {
                {
                    crate::logging::Line::new(ERROR, b"__", b"voicefile.cpp", 63)
                        .bytes(b"Error parsing VoiceFile: ")
                        .text(path)
                        .bytes(b". Parser error: ")
                        .c_string(ffi::ti_xml_document_error_desc(doc))
                        .newline();
                }
                return 6i32;
            }
        } else {
            return 2i32;
        }
        0i32
    }
}

// VoiceFile::GetLoadErrorString
pub(crate) unsafe extern "C" fn voice_file_get_load_error_string(_this: Ptr) -> Ptr {
    c_text(c"")
}

// VoiceFile::Unload
pub(crate) unsafe extern "C" fn voice_file_unload(_this: Ptr) {
    {}
}

// VoiceFile::GetVoicePath
pub(crate) unsafe extern "C" fn voice_file_get_voice_path(this: Ptr, voice: Ptr) -> Ptr {
    unsafe {
        let iter_storage = std::pin::pin!(Storage::<8>::new(None));
        let iter = iter_storage.create(|dst| {
            ffi::init_rb_tree_iterator(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<8>::new(None));
            ffi::rb_tree_iterator_assign(
                iter,
                tmp.create(|dst| {
                    ffi::map_find(dst, this.add(VOICE_FILE_VOICE_PATHS), voice);
                }),
            );
        }
        if {
            let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
            ffi::std_different(
                iter,
                tmp_2.create(|dst| {
                    ffi::map_end(dst, this.add(VOICE_FILE_VOICE_PATHS));
                }),
            )
        } {
            ffi::rb_tree_iterator_get(iter).add(PAIR_SECOND)
        } else {
            this.add(VOICE_FILE_NULL_STRING)
        }
    }
}

// VoiceFile::ReturnPaths
pub(crate) unsafe extern "C" fn voice_file_return_paths(this: Ptr, path_set: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            tmp_2.create(|dst| {
                ffi::set_insert(
                    dst,
                    path_set,
                    tmp.create(|dst| {
                        ffi::std_add(dst, c_text(c"voice "), this.add(ASSET_PATH));
                    }),
                );
            });
        }
        {
            let range1: Ptr = this.add(VOICE_FILE_VOICE_PATHS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::map_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::map_end(dst, range1);
            });
            while ffi::std_different(begin1, end1) {
                {
                    let voice_path: Ptr = ffi::rb_tree_iterator_star(begin1);
                    {
                        {
                            let tmp_3 =
                                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                            ffi::sound_group_info_return_paths(
                                ffi::asset_ref_get(tmp_3.create(|dst| {
                                    ffi::asset_manager_load_sync(
                                        dst,
                                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                                        voice_path.add(PAIR_SECOND),
                                    );
                                })),
                                path_set,
                            );
                        }
                    }
                }
                ffi::rb_tree_iterator_next(begin1);
            }
        }
    }
}

// VoiceFile::NewLoader
pub(crate) unsafe extern "C" fn voice_file_new_loader(_this: Ptr) -> Ptr {
    unsafe { crate::asset::assetloaderbase::voicefile() }
}

crate::asset::lifetime::asset!(
    "9VoiceFile", crate::asset::assetinfobase::INFO, 136;
    super::voice_file_report_load, super::voice_file_new_loader, crate::asset::assetbase::loaded, crate::asset::assetbase::loaded, super::voice_file_return_paths;
    members {
        56 => crate::view::nodes::Ordered<crate::view::nodes::Text,crate::view::nodes::Text>,
        104 => crate::view::nodes::Text,
    }
);
