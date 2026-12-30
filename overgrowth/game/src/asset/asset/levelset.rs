//! Asset/Asset/levelset from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: levelset.cpp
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
#[path = "bindings/levelset.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text};

const LEVEL_SET_SUB_ERROR: usize = 80;
const LEVEL_SET_LEVEL_PATHS: usize = 56;

// LevelSet::LevelSet
pub(crate) unsafe extern "C" fn initialize_level_set_level_set(
    this: Ptr,
    _owner: Ptr,
    _asset_id: u32,
) {
    unsafe {
        *this.add(LEVEL_SET_SUB_ERROR).cast::<i32>() = 0i32;
    }
}

// LevelSet::clear
pub(crate) unsafe extern "C" fn level_set_clear(this: Ptr) {
    unsafe {
        ffi::list_clear(this.add(LEVEL_SET_LEVEL_PATHS));
    }
}

// LevelSet::Load
pub(crate) unsafe extern "C" fn level_set_load(this: Ptr, path: Ptr, _load_flags: u32) -> i32 {
    unsafe {
        *this.add(LEVEL_SET_SUB_ERROR).cast::<i32>() = 0i32;
        let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_storage.create(|dst| {
            ffi::init_ti_xml_document(dst);
        });
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::load_xml_retryable(
                doc,
                path,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"LevelSet"));
                }),
            )
        } {
            ffi::level_set_clear(this);
            let h_doc_storage = std::pin::pin!(Storage::<8>::new(None));
            let h_doc = h_doc_storage.create(|dst| {
                ffi::init_ti_xml_handle(dst, doc);
            });
            let h_root_storage = std::pin::pin!(Storage::<8>::new(None));
            let h_root = {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                let tmp_3 = std::pin::pin!(Storage::<8>::new(None));
                h_root_storage.create(|dst| {
                    ffi::ti_xml_handle_first_child_element(
                        dst,
                        tmp_3.create(|dst| {
                            ffi::ti_xml_handle_first_child_element(
                                dst,
                                tmp_2.create(|dst| {
                                    ffi::ti_xml_handle_first_child_element(
                                        dst,
                                        h_doc,
                                        c_text(c"LevelSet"),
                                    );
                                }),
                                c_text(c"Levels"),
                            );
                        }),
                        c_text(c"Level"),
                    );
                })
            };
            let mut field: Ptr = ffi::ti_xml_handle_to_element(h_root);
            while !field.is_null() {
                {
                    let field_str_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let field_str = field_str_storage.create(|dst| {
                        ffi::init_basic_string(dst, ffi::ti_xml_node_value(field));
                    });
                    if ffi::std_equal(field_str, c_text(c"Level")) {
                        let mut path_2: Ptr = NULL;
                        path_2 = ffi::ti_xml_element_attribute(field, c_text(c"path"));
                        if !path_2.is_null() {
                            {
                                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                ffi::list_push_back(
                                    this.add(LEVEL_SET_LEVEL_PATHS),
                                    tmp_4.create(|dst| {
                                        ffi::init_basic_string(dst, path_2);
                                    }),
                                );
                            }
                        }
                    }
                }
                field = ffi::ti_xml_node_next_sibling_element(field);
            }
        } else {
            return 2i32;
        }
        0i32
    }
}

// LevelSet::GetLoadErrorString
pub(crate) unsafe extern "C" fn level_set_get_load_error_string(this: Ptr) -> Ptr {
    unsafe {
        {
            match *this.add(LEVEL_SET_SUB_ERROR).cast::<i32>() {
                0i32 => c_text(c""),
                _ => c_text(c"Undefined error"),
            }
        }
    }
}

// LevelSet::Unload
pub(crate) unsafe extern "C" fn level_set_unload(_this: Ptr) {
    {}
}

// LevelSet::ReportLoad
pub(crate) unsafe extern "C" fn level_set_report_load(_this: Ptr) {
    {}
}

// LevelSet::ReturnPaths
pub(crate) unsafe extern "C" fn level_set_return_paths(this: Ptr, path_set: Ptr) {
    unsafe {
        {
            let range1: Ptr = this.add(LEVEL_SET_LEVEL_PATHS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                ffi::list_begin(dst, range1);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                ffi::list_end(dst, range1);
            });
            while ffi::std_different(begin1, end1) {
                {
                    let level_path: Ptr = ffi::list_iterator_star(begin1);
                    {
                        {
                            let tmp =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                            tmp_2.create(|dst| {
                                ffi::set_insert(
                                    dst,
                                    path_set,
                                    tmp.create(|dst| {
                                        ffi::std_add(dst, c_text(c"level "), level_path);
                                    }),
                                );
                            });
                        }
                    }
                }
                ffi::list_iterator_next(begin1);
            }
        }
    }
}

// LevelSet::NewLoader
pub(crate) unsafe extern "C" fn level_set_new_loader(_this: Ptr) -> Ptr {
    unsafe { crate::asset::assetloaderbase::levelset() }
}

crate::asset::lifetime::asset!(
    "8LevelSet", crate::asset::assetinfobase::INFO, 88;
    super::level_set_report_load, super::level_set_new_loader, crate::asset::assetbase::loaded, crate::asset::assetbase::loaded, super::level_set_return_paths;
    members {
        56 => crate::asset::lifetime::TextList,
    }
    initialize super::initialize_level_set_level_set;
);
