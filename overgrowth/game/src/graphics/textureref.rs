//! Graphics/textureref from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: textureref.cpp
//      Developer: Wolfire Games LLC
//    Description: TextureRef is used for generated textures. TextureAssetRef
//                 for data-related loaded textures.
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
#[path = "bindings/textureref.rs"]
mod ffi;
use crate::Ptr;

const TEXTURE_REF_ID: usize = 0;

// TextureRef::clear
pub(crate) unsafe extern "C" fn texture_ref_clear(this: Ptr) {
    unsafe {
        ffi::textures_decrement_ref_count(
            ffi::textures_instance(),
            *this.add(TEXTURE_REF_ID).cast::<i32>() as u32,
        );
        *this.add(TEXTURE_REF_ID).cast::<i32>() = 4294967295u32 as i32;
    }
}

// TextureRef::valid
pub(crate) unsafe extern "C" fn texture_ref_valid(this: Ptr) -> bool {
    unsafe { *this.add(TEXTURE_REF_ID).cast::<i32>() != (4294967295u32 as i32) }
}

// TextureRef::TextureRef
pub(crate) unsafe extern "C" fn initialize_texture_ref_texture_ref(this: Ptr) {
    unsafe {
        *this.add(TEXTURE_REF_ID).cast::<i32>() = 4294967295u32 as i32;
    }
}

// TextureRef::TextureRef
pub(crate) unsafe extern "C" fn initialize_texture_ref_texture_ref_2(this: Ptr, id: i32) {
    unsafe {
        *this.add(TEXTURE_REF_ID).cast::<i32>() = id;
        ffi::textures_increment_ref_count(
            ffi::textures_instance(),
            *this.add(TEXTURE_REF_ID).cast::<i32>() as u32,
        );
    }
}

// TextureRef::TextureRef
pub(crate) unsafe extern "C" fn initialize_texture_ref_texture_ref_3(this: Ptr, id: Ptr) {
    unsafe {
        *this.add(TEXTURE_REF_ID).cast::<i32>() = *id.add(TEXTURE_REF_ID).cast::<i32>();
        ffi::textures_increment_ref_count(
            ffi::textures_instance(),
            *this.add(TEXTURE_REF_ID).cast::<i32>() as u32,
        );
    }
}

// TextureRef::~TextureRef
pub(crate) unsafe extern "C" fn destroy_texture_ref_texture_ref(this: Ptr) {
    unsafe {
        if *this.add(TEXTURE_REF_ID).cast::<i32>() != (4294967295u32 as i32) {
            ffi::textures_decrement_ref_count(
                ffi::textures_instance(),
                *this.add(TEXTURE_REF_ID).cast::<i32>() as u32,
            );
        }
    }
}

// TextureRef::operator=
pub(crate) unsafe extern "C" fn texture_ref_assign(this: Ptr, other: Ptr) -> Ptr {
    unsafe {
        ffi::texture_ref_clear(this);
        *this.add(TEXTURE_REF_ID).cast::<i32>() = *other.add(TEXTURE_REF_ID).cast::<i32>();
        ffi::textures_increment_ref_count(
            ffi::textures_instance(),
            *this.add(TEXTURE_REF_ID).cast::<i32>() as u32,
        );
        this
    }
}

// TextureRef::operator!=
pub(crate) unsafe extern "C" fn texture_ref_different(this: Ptr, other: Ptr) -> bool {
    unsafe { *this.add(TEXTURE_REF_ID).cast::<i32>() != *other.add(TEXTURE_REF_ID).cast::<i32>() }
}

// TextureRef::operator<

pub(crate) const REFS: crate::view::element::Ops = crate::view::element::Ops::copying(
    4,
    initialize_texture_ref_texture_ref,
    destroy_texture_ref_texture_ref,
    initialize_texture_ref_texture_ref_3,
)
.assignments(assign_element, assign_element);
unsafe extern "C" fn assign_element(dst: Ptr, src: Ptr) {
    if dst != src {
        unsafe {
            texture_ref_assign(dst, src);
        }
    }
}
