//! Asset/Asset/texture from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: texture.cpp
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
#[path = "bindings/texture.rs"]
mod ffi;
use crate::{Ptr, c_text};

const TEXTURE_ASSET_ID: usize = 56;

/// A cached asset can outlive a failed decode, with no allocated texture.
pub(crate) unsafe fn has_texture(asset: Ptr) -> bool {
    !asset.is_null() && unsafe { asset.add(TEXTURE_ASSET_ID).cast::<u32>().read() != u32::MAX }
}

// TextureAsset::GetTextureRef
pub(crate) unsafe extern "C" fn texture_asset_get_texture_ref(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::init_texture_ref(output, *this.add(TEXTURE_ASSET_ID).cast::<u32>() as i32);
        output
    }
}

// TextureAsset::TextureAsset
pub(crate) unsafe extern "C" fn initialize_texture_asset_texture_asset(
    this: Ptr,
    _owner: Ptr,
    _asset_id: u32,
) {
    unsafe {
        *this.add(TEXTURE_ASSET_ID).cast::<u32>() = 4294967295u32;
    }
}

// TextureAsset::~TextureAsset
pub(crate) unsafe extern "C" fn destroy_texture_asset_texture_asset(this: Ptr) {
    unsafe {
        let id = this.add(TEXTURE_ASSET_ID).cast::<u32>().read();
        // An unloaded asset never acquired a texture. Don't instantiate
        // the texture manager (or its workers) solely to ignore this ID.
        if id != u32::MAX {
            ffi::textures_decrement_ref_count(ffi::textures_instance(), id);
        }
    }
}

// TextureAsset::Load
pub(crate) unsafe extern "C" fn texture_asset_load(this: Ptr, path: Ptr, load_flags: u32) -> i32 {
    unsafe {
        *this.add(TEXTURE_ASSET_ID).cast::<u32>() =
            ffi::textures_allocate_free_slot(ffi::textures_instance()) as u32;
        let load_texture_value: i32 = ffi::textures_load_texture(
            ffi::textures_instance(),
            path,
            *this.add(TEXTURE_ASSET_ID).cast::<u32>(),
            load_flags as u8,
        );
        if load_texture_value != 0i32 {
            ffi::textures_decrement_ref_count(
                ffi::textures_instance(),
                *this.add(TEXTURE_ASSET_ID).cast::<u32>(),
            );
            *this.add(TEXTURE_ASSET_ID).cast::<u32>() = 4294967295u32;
        }
        load_texture_value
    }
}

// TextureAsset::GetLoadErrorString
pub(crate) unsafe extern "C" fn texture_asset_get_load_error_string(_this: Ptr) -> Ptr {
    c_text(c"")
}

// TextureAsset::Unload
pub(crate) unsafe extern "C" fn texture_asset_unload(_this: Ptr) {
    {}
}

// TextureAsset::NewLoader
pub(crate) unsafe extern "C" fn texture_asset_new_loader(_this: Ptr) -> Ptr {
    unsafe { crate::asset::assetloaderbase::texture() }
}

crate::asset::lifetime::asset!(
    "12TextureAsset", crate::asset::assetbase::INFO, 64;
    crate::asset::assetbase::loaded, super::texture_asset_new_loader;
    members {
        }
    initialize super::initialize_texture_asset_texture_asset;
    finish super::destroy_texture_asset_texture_asset;
);
