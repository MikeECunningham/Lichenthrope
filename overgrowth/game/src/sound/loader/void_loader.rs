//! Sound/Loader/void_loader from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: void_loader.cpp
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
#[path = "bindings/void_loader.rs"]
mod ffi;
use crate::Ptr;

// voidLoader::stream_buffer_int16
pub(crate) unsafe extern "C" fn void_loader_stream_buffer_int16(
    _this: Ptr,
    buffer: Ptr,
    size: i32,
) -> i32 {
    unsafe {
        ffi::memset(buffer, 0i32, size as u64);
        size
    }
}

// voidLoader::get_sample_count
pub(crate) unsafe extern "C" fn void_loader_get_sample_count(_this: Ptr) -> u64 {
    22000i32 as u64
}

// voidLoader::get_channels
pub(crate) unsafe extern "C" fn void_loader_get_channels(_this: Ptr) -> u64 {
    2i32 as u64
}

// voidLoader::get_sample_rate
pub(crate) unsafe extern "C" fn void_loader_get_sample_rate(_this: Ptr) -> i32 {
    44100i32
}

// voidLoader::rewind
pub(crate) unsafe extern "C" fn void_loader_rewind(_this: Ptr) -> i32 {
    0i32
}

// voidLoader::is_at_end
pub(crate) unsafe extern "C" fn void_loader_is_at_end(_this: Ptr) -> bool {
    true
}

// voidLoader::get_pcm_pos
pub(crate) unsafe extern "C" fn void_loader_get_pcm_pos(_this: Ptr) -> i64 {
    0i32 as i64
}

// voidLoader::set_pcm_pos
pub(crate) unsafe extern "C" fn void_loader_set_pcm_pos(_this: Ptr, _pos: i64) {
    {}
}

crate::class::derived_class!("10voidLoader","10baseLoader";complete,delete,void_loader_stream_buffer_int16,void_loader_get_sample_count,void_loader_get_channels,void_loader_get_sample_rate,void_loader_rewind,void_loader_is_at_end,void_loader_get_pcm_pos,void_loader_set_pcm_pos);
pub(crate) unsafe extern "C" fn init(this: Ptr) {
    unsafe { this.cast::<*const ()>().write(VIRTUALS) }
}
pub(crate) unsafe extern "C" fn complete(this: Ptr) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);

        super::base_loader::complete(this);
    }
}
unsafe extern "C" fn delete(this: Ptr) {
    unsafe {
        complete(this);
        crate::view::allocations::delete_scalar::<8>(this);
    }
}
