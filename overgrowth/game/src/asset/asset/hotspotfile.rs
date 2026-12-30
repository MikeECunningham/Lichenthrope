//! Asset/Asset/hotspotfile from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: hotspotfile.cpp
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
#[path = "bindings/hotspotfile.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text, view};

const HOTSPOT_FILE_SUB_ERROR: usize = 120;
const ASSET_PATH: usize = 16;
const HOTSPOT_FILE_BILLBOARD_COLOR_MAP: usize = 56;
const HOTSPOT_FILE_SCRIPT: usize = 88;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;
const K_ABS_PATH: u32 = 8u32;

// HotspotFile::HotspotFile
pub(crate) unsafe extern "C" fn initialize_hotspot_file_hotspot_file(
    this: Ptr,
    _owner: Ptr,
    _asset_id: u32,
) {
    unsafe {
        *this.add(HOTSPOT_FILE_SUB_ERROR).cast::<i32>() = 0i32;
    }
}

// HotspotFile::ReturnPaths
pub(crate) unsafe extern "C" fn hotspot_file_return_paths(this: Ptr, path_set: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            tmp_2.create(|dst| {
                ffi::set_insert(
                    dst,
                    path_set,
                    tmp.create(|dst| {
                        ffi::std_add(dst, c_text(c"hotspot "), this.add(ASSET_PATH));
                    }),
                );
            });
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
            tmp_4.create(|dst| {
                ffi::set_insert(
                    dst,
                    path_set,
                    tmp_3.create(|dst| {
                        ffi::std_add(
                            dst,
                            c_text(c"texture "),
                            this.add(HOTSPOT_FILE_BILLBOARD_COLOR_MAP),
                        );
                    }),
                );
            });
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_6 = std::pin::pin!(Storage::<16>::new(None));
            tmp_6.create(|dst| {
                ffi::set_insert(
                    dst,
                    path_set,
                    tmp_5.create(|dst| {
                        ffi::std_add(dst, c_text(c"script "), this.add(HOTSPOT_FILE_SCRIPT));
                    }),
                );
            });
        }
    }
}

// HotspotFile::Load
pub(crate) unsafe extern "C" fn hotspot_file_load(
    this: Ptr,
    rel_path: Ptr,
    _load_flags: u32,
) -> i32 {
    unsafe {
        *this.add(HOTSPOT_FILE_SUB_ERROR).cast::<i32>() = 0i32;
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        if ffi::find_file_path(
            view::characters(rel_path).first,
            abs_path,
            2048i32,
            ((K_DATA_PATHS as i32) | (K_MOD_PATHS as i32)) | (K_ABS_PATH as i32),
        ) == 1i32.wrapping_neg()
        {
            return 2i32;
        }
        let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_storage.create(|dst| {
            ffi::init_ti_xml_document(dst, abs_path);
        });
        ffi::ti_xml_document_load_file(doc);
        if !(ffi::xml_helper_get_node_value(
            doc,
            c_text(c"Hotspot/BillboardColorMap"),
            this.add(HOTSPOT_FILE_BILLBOARD_COLOR_MAP),
        )) {
            *this.add(HOTSPOT_FILE_SUB_ERROR).cast::<i32>() = 1i32;
            return 10i32;
        }
        if !(ffi::xml_helper_get_node_value(
            doc,
            c_text(c"Hotspot/Script"),
            this.add(HOTSPOT_FILE_SCRIPT),
        )) {
            *this.add(HOTSPOT_FILE_SUB_ERROR).cast::<i32>() = 2i32;
            return 10i32;
        }
        0i32
    }
}

// HotspotFile::GetLoadErrorString
pub(crate) unsafe extern "C" fn hotspot_file_get_load_error_string(this: Ptr) -> Ptr {
    unsafe {
        {
            match *this.add(HOTSPOT_FILE_SUB_ERROR).cast::<i32>() {
                0i32 => c_text(c""),
                1i32 => c_text(c"BillboardColorMap not found. Aborting hotspot load."),
                2i32 => c_text(c"Script not found. Aborting hotspot load."),
                _ => c_text(c"Undefined error"),
            }
        }
    }
}

// HotspotFile::Unload
pub(crate) unsafe extern "C" fn hotspot_file_unload(_this: Ptr) {
    {}
}

// HotspotFile::ReportLoad
pub(crate) unsafe extern "C" fn hotspot_file_report_load(_this: Ptr) {
    {}
}

// HotspotFile::NewLoader
pub(crate) unsafe extern "C" fn hotspot_file_new_loader(_this: Ptr) -> Ptr {
    unsafe { crate::asset::assetloaderbase::hotspotfile() }
}

crate::asset::lifetime::asset!(
    "11HotspotFile", crate::asset::assetinfobase::INFO, 128;
    super::hotspot_file_report_load, super::hotspot_file_new_loader, crate::asset::assetbase::loaded, crate::asset::assetbase::loaded, super::hotspot_file_return_paths;
    members {
        56 => crate::view::nodes::Text,
        88 => crate::view::nodes::Text,
    }
    initialize super::initialize_hotspot_file_hotspot_file;
);
