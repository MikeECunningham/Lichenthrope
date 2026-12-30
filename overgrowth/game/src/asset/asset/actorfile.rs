//! Asset/Asset/actorfile from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: actorfile.cpp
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
#[path = "bindings/actorfile.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text, view};

const ACTOR_FILE_LOAD_ERROR: usize = 120;
const ACTOR_FILE_CHARACTER: usize = 88;
const ACTOR_FILE_SCRIPT: usize = 56;
const ASSET_PATH: usize = 16;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;
const K_ABS_PATH: u32 = 8u32;
const OK_CANCEL: u32 = 1u32;

// ActorFile::ActorFile
pub(crate) unsafe extern "C" fn initialize_actor_file_actor_file(
    this: Ptr,
    _owner: Ptr,
    _asset_id: u32,
) {
    unsafe {
        *this.add(ACTOR_FILE_LOAD_ERROR).cast::<i32>() = 0i32;
    }
}

// ActorFile::Load
pub(crate) unsafe extern "C" fn actor_file_load(this: Ptr, rel_path: Ptr, _load_flags: u32) -> i32 {
    unsafe {
        *this.add(ACTOR_FILE_LOAD_ERROR).cast::<i32>() = 0i32;
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        if ffi::find_file_path(
            view::characters(rel_path).first,
            abs_path,
            2048i32,
            ((K_DATA_PATHS as i32) | (K_MOD_PATHS as i32)) | (K_ABS_PATH as i32),
        ) == 1i32.wrapping_neg()
        {
            ffi::display_format_error(
                OK_CANCEL,
                true,
                c_text(c"Error"),
                c_text(c"Actor file %s not found"),
                view::characters(rel_path).first,
            );
            return 1i32;
        }
        let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_storage.create(|dst| {
            ffi::init_ti_xml_document(dst, abs_path);
        });
        ffi::ti_xml_document_load_file(doc);
        if ffi::ti_xml_document_error(doc) {
            return 5i32;
        }
        if !(ffi::xml_helper_get_node_value(
            doc,
            c_text(c"Actor/Character"),
            this.add(ACTOR_FILE_CHARACTER),
        )) {
            ffi::display_error(
                c_text(c"Error"),
                c_text(c"Character name not found. Aborting actor load."),
            );
            *this.add(ACTOR_FILE_LOAD_ERROR).cast::<i32>() = 1i32;
            return 8i32;
        }
        if !(ffi::xml_helper_get_node_value(
            doc,
            c_text(c"Actor/ControlScript"),
            this.add(ACTOR_FILE_SCRIPT),
        )) {
            ffi::display_error(
                c_text(c"Error"),
                c_text(c"Control script not found. Aborting actor load."),
            );
            *this.add(ACTOR_FILE_LOAD_ERROR).cast::<i32>() = 2i32;
            return 8i32;
        }
        0i32
    }
}

// ActorFile::GetLoadErrorString
pub(crate) unsafe extern "C" fn actor_file_get_load_error_string(this: Ptr) -> Ptr {
    unsafe {
        {
            match *this.add(ACTOR_FILE_LOAD_ERROR).cast::<i32>() {
                0i32 => c_text(c""),
                1i32 => c_text(c"Character name not found"),
                2i32 => c_text(c"Control script not found"),
                _ => c_text(c"undefined error code"),
            }
        }
    }
}

// ActorFile::Unload
pub(crate) unsafe extern "C" fn actor_file_unload(_this: Ptr) {
    {}
}

// ActorFile::ReportLoad
pub(crate) unsafe extern "C" fn actor_file_report_load(_this: Ptr) {
    {}
}

// ActorFile::ReturnPaths
pub(crate) unsafe extern "C" fn actor_file_return_paths(this: Ptr, path_set: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            tmp_2.create(|dst| {
                ffi::set_insert(
                    dst,
                    path_set,
                    tmp.create(|dst| {
                        ffi::std_add(dst, c_text(c"actor "), this.add(ASSET_PATH));
                    }),
                );
            });
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            ffi::character_return_paths(
                ffi::asset_ref_get(tmp_3.create(|dst| {
                    ffi::asset_manager_load_sync(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        this.add(ACTOR_FILE_CHARACTER),
                    );
                })),
                path_set,
            );
        }
        let script_path_storage = std::pin::pin!(Storage::<4108>::new(None));
        let script_path = {
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            script_path_storage.create(|dst| {
                ffi::find_file_path_2(
                    dst,
                    tmp_4.create(|dst| {
                        ffi::std_add_2(
                            dst,
                            ffi::global_script_dir_path(),
                            this.add(ACTOR_FILE_SCRIPT),
                        );
                    }),
                    (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
                );
            })
        };
        ffi::script_file_util_return_paths(script_path, path_set);
    }
}

// ActorFile::NewLoader
pub(crate) unsafe extern "C" fn actor_file_new_loader(_this: Ptr) -> Ptr {
    unsafe { crate::asset::assetloaderbase::actorfile() }
}

crate::asset::lifetime::asset!(
    "9ActorFile", crate::asset::assetinfobase::INFO, 128;
    super::actor_file_report_load, super::actor_file_new_loader, crate::asset::assetbase::loaded, crate::asset::assetbase::loaded, super::actor_file_return_paths;
    members {
        56 => crate::view::nodes::Text,
        88 => crate::view::nodes::Text,
    }
    initialize super::initialize_actor_file_actor_file;
);
