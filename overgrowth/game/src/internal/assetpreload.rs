//! Internal/assetpreload from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: assetpreload.cpp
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
#[path = "bindings/assetpreload.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text};

const ASSET_PRELOAD_AMP: usize = 48;
const LEVEL_ASSET_PRELOAD_PARSER_ASSETS: usize = 8;
const K_DATA_PATHS: u32 = 1u32;

// AssetPreload::GetPreloadFiles
pub(crate) unsafe extern "C" fn asset_preload_get_preload_files(this: Ptr) -> Ptr {
    unsafe {
        this.add(ASSET_PRELOAD_AMP)
            .add(LEVEL_ASSET_PRELOAD_PARSER_ASSETS)
    }
}

// AssetPreload::Instance
pub(crate) unsafe extern "C" fn asset_preload_instance() -> Ptr {
    unsafe { ffi::global_asset_manifest() }
}

// AssetPreload::Initialize
pub(crate) unsafe extern "C" fn asset_preload_initialize(this: Ptr) {
    unsafe {
        // Before we load any assets (in preload or otherwise):
        // Decode bottom-up textures to load them how Overgrowth expects (positive Y)
        crate::images::raster::set_flip(true);
        // Now we can finish preloading
        ffi::asset_preload_reload(this);
    }
}

// AssetPreload::Reload
pub(crate) unsafe extern "C" fn asset_preload_reload(this: Ptr) {
    unsafe {
        let p_storage = std::pin::pin!(Storage::<4108>::new(None));
        let p = p_storage.create(|dst| {
            ffi::find_file_path(dst, c_text(c"Data/preload.xml"), K_DATA_PATHS as i32, true);
        });
        if ffi::path_is_valid(p) {
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::level_asset_preload_parser_load(
                    this.add(ASSET_PRELOAD_AMP),
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, ffi::path_get_full_path(p));
                    }),
                );
            }
        }
    }
}

// AssetPreload::Dispose
pub(crate) unsafe extern "C" fn asset_preload_dispose(_this: Ptr) {
    {}
}
