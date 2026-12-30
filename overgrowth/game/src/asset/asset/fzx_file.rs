//! Asset/Asset/fzx_file from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: fzx_file.cpp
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

mod format;
use crate::{EngineText, Ptr, c_text, view};
use format::Error;

const FZX_ASSET_SUB_ERROR: usize = 80;
const FZX_ASSET_OBJECTS: usize = 56;
const K_DATA_PATHS: i32 = 1;
const K_MOD_PATHS: i32 = 4;

// view::records::geometry::EFFECTS initializes the embedded strings in place.
#[repr(C)]
struct Object {
    label: EngineText,
    location: [f32; 3],
    scale: [f32; 3],
    rotation: [f32; 4],
}
const _: () = assert!(size_of::<Object>() == 72);

// FZXAsset::FZXAsset
pub(crate) unsafe extern "C" fn initialize_fzx_asset_fzx_asset(
    this: Ptr,
    _owner: Ptr,
    _asset_id: u32,
) {
    unsafe {
        *this.add(FZX_ASSET_SUB_ERROR).cast::<i32>() = 0i32;
    }
}

// FZXAsset::Load
pub(crate) unsafe extern "C" fn fzx_asset_load(this: Ptr, path: Ptr, _load_flags: u32) -> i32 {
    // SAFETY: the loader has exclusive access until it publishes the asset.
    // Resolve the name before changing any storage it might refer to.
    let name = unsafe { crate::text::bytes(path) };
    let error = unsafe { this.add(FZX_ASSET_SUB_ERROR).cast::<i32>() };
    unsafe { error.write(0) };
    let Some(file) = crate::internal::filesystem::resolve_file(name, K_DATA_PATHS | K_MOD_PATHS)
    else {
        return 2;
    };
    let data = match std::fs::read(file) {
        Ok(data) => data,
        Err(e)
            if matches!(
                e.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::PermissionDenied
            ) =>
        {
            return 3;
        }
        Err(_) => {
            unsafe { error.write(Error::Read as i32) };
            return 4;
        }
    };
    let parts = match format::parse(&data) {
        Ok(parts) => parts,
        Err(kind) => {
            unsafe { error.write(kind as i32) };
            return if kind == Error::Version { 9 } else { 5 };
        }
    };
    // SAFETY: resize constructs exactly one 72-byte in-place record per
    // validated part, and the vector cannot move during this loop.
    unsafe {
        let objects = this.add(FZX_ASSET_OBJECTS);
        view::records::geometry::EFFECTS.resize(objects, parts.len() as u64);
        let rows = view::elements::<72>(objects);
        for (i, part) in parts.into_iter().enumerate() {
            let obj = &mut *rows.get(i as u64).cast::<Object>();
            obj.label.set(part.label);
            obj.rotation = part.rotation;
            obj.location = part.location;
            obj.scale = part.scale;
        }
    }
    0
}

// FZXAsset::GetLoadErrorString
pub(crate) unsafe extern "C" fn fzx_asset_get_load_error_string(this: Ptr) -> Ptr {
    unsafe {
        {
            match *this.add(FZX_ASSET_SUB_ERROR).cast::<i32>() {
                0i32 => c_text(c""),
                1i32 => c_text(c"Failed to read FZX file into buffer"),
                2i32 => c_text(c"FZX file too small for header"),
                3i32 => c_text(c"FZX header is incorrect"),
                4i32 => c_text(c"FZX version incorrect"),
                5i32 => c_text(c"FZX footer incorrect"),
                6i32 => c_text(c"FZX file has unexpected file size"),
                7i32 => c_text(c"String is too long in FZX file"),
                _ => c_text(c"Undefined error"),
            }
        }
    }
}

// FZXAsset::Unload
pub(crate) unsafe extern "C" fn fzx_asset_unload(_this: Ptr) {
    {}
}

// FZXAsset::NewLoader
pub(crate) unsafe extern "C" fn fzx_asset_new_loader(_this: Ptr) -> Ptr {
    unsafe { crate::asset::assetloaderbase::fzx_file() }
}

crate::asset::lifetime::asset!(
    "8FZXAsset", crate::asset::assetbase::INFO, 88;
    crate::asset::assetbase::loaded, super::fzx_asset_new_loader;
    members {
        56 => crate::view::nodes::Entries<crate::view::records::geometry::Effect>,
    }
    initialize super::initialize_fzx_asset_fzx_asset;
);
