//! Game/skyinfo from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: skyinfo.cpp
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
#[path = "bindings/skyinfo.rs"]
mod ffi;
use crate::Ptr;

const SKY_INFO_DOME_TEXTURE_PATH: usize = 0;

// SkyInfo::SetDefaults
pub(crate) unsafe extern "C" fn sky_info_set_defaults(this: Ptr) {
    unsafe {
        ffi::basic_string_clear(this.add(SKY_INFO_DOME_TEXTURE_PATH));
    }
}
