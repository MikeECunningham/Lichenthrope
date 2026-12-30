//! Asset/Asset/decalfile from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: decalfile.cpp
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
#[path = "bindings/decalfile.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text, view};

const DECAL_FILE_SUB_ERROR: usize = 156;
const DECAL_FILE_SPECIAL_TYPE: usize = 152;
const DECAL_FILE_COLOR_MAP: usize = 56;
const DECAL_FILE_NORMAL_MAP: usize = 88;
const DECAL_FILE_SHADER_NAME: usize = 120;
const ASSET_PATH: usize = 16;
const SHADERS_SHADER_DIR_PATH: usize = 56;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;
const VERTEX: u32 = 0u32;
const FRAGMENT: u32 = 1u32;

// DecalFile::DecalFile
pub(crate) unsafe extern "C" fn initialize_decal_file_decal_file(
    this: Ptr,
    _owner: Ptr,
    _asset_id: u32,
) {
    unsafe {
        *this.add(DECAL_FILE_SUB_ERROR).cast::<i32>() = 0i32;
    }
}

// DecalFile::Load
pub(crate) unsafe extern "C" fn decal_file_load(this: Ptr, path: Ptr, _load_flags: u32) -> i32 {
    unsafe {
        *this.add(DECAL_FILE_SUB_ERROR).cast::<i32>() = 0i32;
        let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_storage.create(|dst| {
            ffi::init_ti_xml_document(dst);
        });
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        if ffi::find_file_path(
            view::characters(path).first,
            abs_path,
            2048i32,
            (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
        ) == 1i32.wrapping_neg()
        {
            ffi::fatal_error(
                c_text(c"Error"),
                c_text(c"Could not find decal file: %s"),
                view::characters(path).first,
            );
        }
        {
            let tmp = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
            ffi::ti_xml_document_assign(
                doc,
                tmp.create(|dst| {
                    ffi::init_ti_xml_document_2(dst, abs_path);
                }),
            );
        }
        ffi::ti_xml_document_load_file(doc);
        *this.add(DECAL_FILE_SPECIAL_TYPE).cast::<i32>() = 0i32;
        if !(ffi::xml_helper_get_node_value(
            doc,
            c_text(c"DecalObject/ColorMap"),
            this.add(DECAL_FILE_COLOR_MAP),
        )) {
            *this.add(DECAL_FILE_SUB_ERROR).cast::<i32>() = 1i32;
            return 10i32;
        }
        if !(ffi::xml_helper_get_node_value(
            doc,
            c_text(c"DecalObject/NormalMap"),
            this.add(DECAL_FILE_NORMAL_MAP),
        )) {
            *this.add(DECAL_FILE_SUB_ERROR).cast::<i32>() = 2i32;
            return 10i32;
        }
        if !(ffi::xml_helper_get_node_value(
            doc,
            c_text(c"DecalObject/ShaderName"),
            this.add(DECAL_FILE_SHADER_NAME),
        )) {
            *this.add(DECAL_FILE_SUB_ERROR).cast::<i32>() = 3i32;
            return 10i32;
        }
        let mut val: f32 = 0.0f32;
        if ffi::xml_helper_get_node_value_2(
            doc,
            c_text(c"DecalObject/SpecialType"),
            (&raw mut val).cast::<u8>(),
        ) {
            *this.add(DECAL_FILE_SPECIAL_TYPE).cast::<i32>() = (val + 0.5f32) as i32;
        }
        0i32
    }
}

// DecalFile::GetLoadErrorString
pub(crate) unsafe extern "C" fn decal_file_get_load_error_string(this: Ptr) -> Ptr {
    unsafe {
        {
            match *this.add(DECAL_FILE_SUB_ERROR).cast::<i32>() {
                0i32 => c_text(c""),
                1i32 => c_text(c"Color map not found"),
                2i32 => c_text(c"Normal map not found"),
                3i32 => c_text(c"Shader file not found"),
                _ => c_text(c"Undefined error"),
            }
        }
    }
}

// DecalFile::Unload
pub(crate) unsafe extern "C" fn decal_file_unload(_this: Ptr) {
    {}
}

// DecalFile::ReportLoad
pub(crate) unsafe extern "C" fn decal_file_report_load(_this: Ptr) {
    {}
}

// DecalFile::ReturnPaths
pub(crate) unsafe extern "C" fn decal_file_return_paths(this: Ptr, path_set: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            tmp_2.create(|dst| {
                ffi::set_insert(
                    dst,
                    path_set,
                    tmp.create(|dst| {
                        ffi::std_add(dst, c_text(c"decal "), this.add(ASSET_PATH));
                    }),
                );
            });
        }
        if !(view::characters(this.add(DECAL_FILE_COLOR_MAP)).is_empty()) {
            {
                let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
                tmp_4.create(|dst| {
                    ffi::set_insert(
                        dst,
                        path_set,
                        tmp_3.create(|dst| {
                            ffi::std_add(dst, c_text(c"texture "), this.add(DECAL_FILE_COLOR_MAP));
                        }),
                    );
                });
            }
        }
        if !(view::characters(this.add(DECAL_FILE_NORMAL_MAP)).is_empty()) {
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_6 = std::pin::pin!(Storage::<16>::new(None));
                tmp_6.create(|dst| {
                    ffi::set_insert(
                        dst,
                        path_set,
                        tmp_5.create(|dst| {
                            ffi::std_add(dst, c_text(c"texture "), this.add(DECAL_FILE_NORMAL_MAP));
                        }),
                    );
                });
            }
        }
        if !(view::characters(this.add(DECAL_FILE_SHADER_NAME)).is_empty()) {
            {
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_9 = std::pin::pin!(Storage::<16>::new(None));
                tmp_9.create(|dst| {
                    ffi::set_insert(
                        dst,
                        path_set,
                        tmp_8.create(|dst| {
                            ffi::std_add_2(
                                dst,
                                c_text(c"shader "),
                                tmp_7.create(|dst| {
                                    ffi::get_shader_path(
                                        dst,
                                        this.add(DECAL_FILE_SHADER_NAME),
                                        ffi::shaders_instance().add(SHADERS_SHADER_DIR_PATH),
                                        VERTEX,
                                    );
                                }),
                            );
                        }),
                    );
                });
            }
            {
                let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_12 = std::pin::pin!(Storage::<16>::new(None));
                tmp_12.create(|dst| {
                    ffi::set_insert(
                        dst,
                        path_set,
                        tmp_11.create(|dst| {
                            ffi::std_add_2(
                                dst,
                                c_text(c"shader "),
                                tmp_10.create(|dst| {
                                    ffi::get_shader_path(
                                        dst,
                                        this.add(DECAL_FILE_SHADER_NAME),
                                        ffi::shaders_instance().add(SHADERS_SHADER_DIR_PATH),
                                        FRAGMENT,
                                    );
                                }),
                            );
                        }),
                    );
                });
            }
        }
    }
}

// DecalFile::NewLoader
pub(crate) unsafe extern "C" fn decal_file_new_loader(_this: Ptr) -> Ptr {
    unsafe { crate::asset::assetloaderbase::decalfile() }
}

crate::asset::lifetime::asset!(
    "9DecalFile", crate::asset::assetinfobase::INFO, 160;
    super::decal_file_report_load, super::decal_file_new_loader, crate::asset::assetbase::loaded, crate::asset::assetbase::loaded, super::decal_file_return_paths;
    members {
        56 => crate::view::nodes::Text,
        88 => crate::view::nodes::Text,
        120 => crate::view::nodes::Text,
    }
    initialize super::initialize_decal_file_decal_file;
);
