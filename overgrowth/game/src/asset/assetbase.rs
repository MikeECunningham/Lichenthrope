//! Asset/assetbase from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: assetbase.cpp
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
#[path = "bindings/assetbase.rs"]
mod ffi;
use crate::Ptr;

const ASSET_ASSET_ID: usize = 8;
const ASSET_OWNER: usize = 48;
const ERROR: u32 = 16u32;

// Assets share one primary base. The name is the ABI name requested by
// typeid(*this).name() for the most derived type, including SDK subclasses.
pub(crate) unsafe extern "C" fn loaded(_: Ptr) {}
pub(crate) unsafe extern "C" fn valid(_: Ptr) -> bool {
    true
}
pub(crate) unsafe extern "C" fn name(asset: Ptr) -> Ptr {
    unsafe {
        let table = asset.cast::<Ptr>().read().cast::<Ptr>();
        let info = table.sub(1).read().cast::<Ptr>();
        let value = info.add(1).read();
        value.add(usize::from(value.read() == b'*'))
    }
}
pub(crate) unsafe fn initialize(p: Ptr, owner: Ptr, id: u32, table: *const (), size: usize) {
    unsafe {
        p.write_bytes(0, size);
        p.cast::<*const ()>().write(table);
        p.add(ASSET_ASSET_ID).cast::<u32>().write(id);
        crate::text::empty(p.add(16));
        p.add(ASSET_OWNER).cast::<Ptr>().write(owner);
    }
}
pub(crate) unsafe fn finish(p: Ptr) {
    unsafe { crate::text::destroy(p.add(16)) }
}

macro_rules! base_lifetime {
    ($id:literal) => {
        #[unsafe(export_name=concat!("_ZN",$id,"C1EP12AssetManagerj"))]
        unsafe extern "C" fn construct(p: crate::Ptr, owner: crate::Ptr, id: u32) {
            unsafe { crate::asset::assetbase::initialize(p, owner, id, VIRTUALS, 56) }
        }
        #[unsafe(export_name=concat!("_ZN",$id,"C2EP12AssetManagerj"))]
        unsafe extern "C" fn construct_base(p: crate::Ptr, owner: crate::Ptr, id: u32) {
            unsafe { construct(p, owner, id) }
        }
        #[unsafe(export_name=concat!("_ZN",$id,"D1Ev"))]
        unsafe extern "C" fn destroy(p: crate::Ptr) {
            unsafe { crate::asset::assetbase::finish(p) }
        }
        #[unsafe(export_name=concat!("_ZN",$id,"D2Ev"))]
        unsafe extern "C" fn destroy_base(p: crate::Ptr) {
            unsafe { destroy(p) }
        }
        #[unsafe(export_name=concat!("_ZN",$id,"D0Ev"))]
        unsafe extern "C" fn delete(p: crate::Ptr) {
            unsafe {
                destroy(p);
                crate::view::allocations::delete_scalar::<56>(p);
            }
        }
    };
}
pub(crate) use base_lifetime;

crate::class::root_class!("5Asset";loaded,valid,name,std::ptr::null::<()>(),std::ptr::null::<()>(),lichenthrope_storage::abstract_method);
base_lifetime!("5Asset");

// Asset::IncrementRefCount
pub(crate) unsafe extern "C" fn asset_increment_ref_count(this: Ptr) {
    unsafe {
        if !(*this.add(ASSET_OWNER).cast::<Ptr>()).is_null() {
            ffi::asset_manager_increment_asset(
                *this.add(ASSET_OWNER).cast::<Ptr>(),
                *this.add(ASSET_ASSET_ID).cast::<i32>() as u32,
            );
        } else {
            {
                crate::logging::Line::new(ERROR, b"__", b"assetbase.cpp", 63)
                    .bytes(b"This asset was orphaned before it was destroyed, someone was holding a reference too long")
                    .newline();
            }
        }
    }
}

// Asset::DecrementRefCount
pub(crate) unsafe extern "C" fn asset_decrement_ref_count(this: Ptr) {
    unsafe {
        if !(*this.add(ASSET_OWNER).cast::<Ptr>()).is_null() {
            ffi::asset_manager_decrement_asset(
                *this.add(ASSET_OWNER).cast::<Ptr>(),
                *this.add(ASSET_ASSET_ID).cast::<i32>() as u32,
            );
        } else {
            {
                crate::logging::Line::new(ERROR, b"__", b"assetbase.cpp", 71)
                    .bytes(b"This asset was orphaned before it was destroyed, someone was holding a reference too long")
                    .newline();
            }
        }
    }
}
