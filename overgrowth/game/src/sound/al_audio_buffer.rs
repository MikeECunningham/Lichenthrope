//! Sound/al_audio_buffer from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: al_audio_buffer.cpp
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

use super::mixer;
use crate::Ptr;
pub(crate) unsafe extern "C" fn initialize_al_audio_buffer_al_audio_buffer(this: Ptr) {
    unsafe {
        this.cast::<u32>().write(u32::MAX);
    }
}
pub(crate) unsafe extern "C" fn al_audio_buffer_allocate(this: Ptr) {
    unsafe {
        if !al_audio_buffer_is_valid(this) {
            this.cast::<u32>().write(mixer::create_buffer())
        }
    }
}
pub(crate) unsafe extern "C" fn destroy_al_audio_buffer_al_audio_buffer(this: Ptr) {
    unsafe {
        mixer::destroy_buffer(this.cast::<u32>().replace(u32::MAX));
    }
}
pub(crate) unsafe extern "C" fn al_audio_buffer_buffer_data(
    this: Ptr,
    format: i32,
    data: Ptr,
    size: i32,
    freq: i32,
) {
    unsafe {
        if data.is_null() || size <= 0 {
            return;
        }
        al_audio_buffer_allocate(this);
        mixer::upload(
            this.cast::<u32>().read(),
            format,
            std::slice::from_raw_parts(data, size as usize),
            freq,
        );
    }
}
pub(crate) unsafe extern "C" fn al_audio_buffer_is_valid(this: Ptr) -> bool {
    unsafe { mixer::has_buffer(this.cast::<u32>().read()) }
}
