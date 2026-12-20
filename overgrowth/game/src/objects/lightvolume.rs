//! Objects/lightvolume from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: lightvolume.cpp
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
#[path = "bindings/lightvolume.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text, view};

const OBJECT_OBJ_FILE: usize = 144;
const LIGHT_VOLUME_OBJECT_DIRTY: usize = 648;
const OBJECT_BOX: usize = 64;
const BOX_DIMS: usize = 12;

// LightVolumeObject::Initialize
pub(crate) unsafe extern "C" fn light_volume_object_initialize(this: Ptr) -> bool {
    unsafe {
        ffi::basic_string_assign(this.add(OBJECT_OBJ_FILE), c_text(c"light_volume_object"));
        true
    }
}

// LightVolumeObject::Moved
pub(crate) unsafe extern "C" fn light_volume_object_moved(this: Ptr, type_value: u32) {
    unsafe {
        ffi::object_moved(this, type_value);
        *this.add(LIGHT_VOLUME_OBJECT_DIRTY).cast::<bool>() = true;
    }
}

// LightVolumeObject::Dispose
pub(crate) unsafe extern "C" fn light_volume_object_dispose(this: Ptr) {
    unsafe {
        ffi::object_dispose(this);
    }
}

// LightVolumeObject::LightVolumeObject
pub(crate) unsafe extern "C" fn initialize_light_volume_object_light_volume_object(this: Ptr) {
    unsafe {
        *this.add(LIGHT_VOLUME_OBJECT_DIRTY).cast::<bool>() = true;
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                (view::Components::<3>::splat(2.0f32)).store(dst);
            }))
            .store(this.add(OBJECT_BOX).add(BOX_DIMS));
        }
    }
}

// LightVolumeObject::Draw
pub(crate) unsafe extern "C" fn light_volume_object_draw(_this: Ptr) {
    {}
}

// LightVolumeObject::GetDesc
pub(crate) unsafe extern "C" fn light_volume_object_get_desc(this: Ptr, desc: Ptr) {
    unsafe {
        ffi::object_get_desc(this, desc);
    }
}

// LightVolumeObject::SetFromDesc
pub(crate) unsafe extern "C" fn light_volume_object_set_from_desc(this: Ptr, desc: Ptr) -> bool {
    unsafe { ffi::object_set_from_desc(this, desc) }
}

pub(in crate::objects) mod lifetime;
