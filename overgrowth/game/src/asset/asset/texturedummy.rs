//! Asset/Asset/texturedummy from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: texturedummy.cpp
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
#[path = "bindings/texturedummy.rs"]
mod ffi;
use crate::Ptr;

// TextureDummy::NewLoader
pub(crate) unsafe extern "C" fn texture_dummy_new_loader(_this: Ptr) -> Ptr {
    unsafe { crate::asset::assetloaderbase::texturedummy() }
}

crate::asset::lifetime::asset!(
    "12TextureDummy", crate::asset::assetbase::INFO, 56;
    crate::asset::assetbase::loaded, super::texture_dummy_new_loader;
    members {
        }
);
