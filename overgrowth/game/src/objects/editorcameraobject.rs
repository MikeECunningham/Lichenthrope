//! Objects/editorcameraobject from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: editorcameraobject.h
//      Developer: Wolfire Games LLC
//         Author: Phillip Isola
//    Description: Camera object for the editors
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
#[path = "bindings/editorcameraobject.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text, view};

const CAMERA_OBJECT_FROZEN: usize = 692;
const CAMERA_OBJECT_IGNORE_MOUSE_INPUT: usize = 712;

// EditorCameraObject::IgnoreInput
pub(crate) unsafe extern "C" fn editor_camera_object_ignore_input(this: Ptr, val: bool) {
    unsafe {
        *this.add(CAMERA_OBJECT_FROZEN).cast::<bool>() = val;
    }
}

// EditorCameraObject::IgnoreMouseInput
pub(crate) unsafe extern "C" fn editor_camera_object_ignore_mouse_input(this: Ptr, val: bool) {
    unsafe {
        *this.add(CAMERA_OBJECT_IGNORE_MOUSE_INPUT).cast::<bool>() = val;
    }
}

// EditorCameraObject::GetDisplayName
pub(crate) unsafe extern "C" fn editor_camera_object_get_display_name(
    this: Ptr,
    buf: Ptr,
    buf_size: i32,
) {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            view::characters(tmp.create(|dst| {
                ffi::object_get_name(dst, this);
            }))
            .is_empty()
        } {
            ffi::format_string(
                buf,
                buf_size,
                c_text(c"%d, Editor Camera"),
                ffi::object_get_id(this),
            );
        } else {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::format_string_2(
                    buf,
                    buf_size,
                    c_text(c"%s, Editor Camera"),
                    view::characters(tmp_2.create(|dst| {
                        ffi::object_get_name(dst, this);
                    }))
                    .first,
                );
            }
        }
    }
}

pub(in crate::objects) mod lifetime;

// Script editor and XML import both take ownership of the same camera type.
pub(crate) unsafe fn create() -> crate::Ptr {
    unsafe {
        let p = crate::view::allocations::new_scalar::<728>();
        lifetime::init(p, crate::NULL);
        p
    }
}
