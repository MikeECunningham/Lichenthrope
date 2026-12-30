//! Asset/Asset/filehash from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: filehash.cpp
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
#[path = "bindings/filehash.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text, view};

const FILE_HASH_ASSET_SUB_ERROR: usize = 72;
const FILE_HASH_ASSET_HASH: usize = 56;
const K_ANY_PATH: u32 = 31u32;

// FileHashAsset::FileHashAsset
pub(crate) unsafe extern "C" fn initialize_file_hash_asset_file_hash_asset(
    this: Ptr,
    _owner: Ptr,
    _asset_id: u32,
) {
    unsafe {
        *this.add(FILE_HASH_ASSET_SUB_ERROR).cast::<i32>() = 0i32;
    }
}

// FileHashAsset::Load
pub(crate) unsafe extern "C" fn file_hash_asset_load(
    this: Ptr,
    path: Ptr,
    _load_flags: u32,
) -> i32 {
    unsafe {
        let file_storage = std::pin::pin!(Storage::<4108>::new(None));
        let file = file_storage.create(|dst| {
            ffi::find_file_path(dst, path, K_ANY_PATH as i32);
        });
        if ffi::path_is_valid(file) {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let absolute = tmp.create(|dst| {
                    ffi::path_get_abs_path_str(dst, file);
                });
                let hash = ffi::get_file_hash(view::characters(absolute).first);
                this.add(FILE_HASH_ASSET_HASH)
                    .cast::<crate::utility::hash::FileHash>()
                    .write_unaligned(hash);
            }
            0i32
        } else {
            2i32
        }
    }
}

// FileHashAsset::GetLoadErrorString
pub(crate) unsafe extern "C" fn file_hash_asset_get_load_error_string(_this: Ptr) -> Ptr {
    c_text(c"no error known")
}

// FileHashAsset::Unload
pub(crate) unsafe extern "C" fn file_hash_asset_unload(_this: Ptr) {
    {}
}

// FileHashAsset::NewLoader
pub(crate) unsafe extern "C" fn file_hash_asset_new_loader(_this: Ptr) -> Ptr {
    unsafe { crate::asset::assetloaderbase::filehash() }
}

crate::asset::lifetime::asset!(
    "13FileHashAsset", crate::asset::assetbase::INFO, 80;
    crate::asset::assetbase::loaded, super::file_hash_asset_new_loader;
    members {
        }
    initialize super::initialize_file_hash_asset_file_hash_asset;
);
