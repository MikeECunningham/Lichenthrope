//! Online/time_interpolator from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: time_interpolator.cpp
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
#[path = "bindings/time_interpolator.rs"]
mod ffi;
use crate::{NULL, Ptr};

const TIMESTAMPS_TIMESTAMPS: usize = 0;
const TIMESTAMPS_TIMESTAMP_SIZE: usize = 8;
const TIMESTAMPS_TIMESTAMP_COUNT: usize = 12;

// Timestamps::Timestamps
pub(crate) unsafe extern "C" fn initialize_timestamps_timestamps(this: Ptr) {
    unsafe {
        *this.add(TIMESTAMPS_TIMESTAMPS).cast::<Ptr>() = NULL;
        *this.add(TIMESTAMPS_TIMESTAMP_SIZE).cast::<i32>() = 0i32;
        *this.add(TIMESTAMPS_TIMESTAMP_COUNT).cast::<i32>() = 0i32;
        ffi::timestamps_set_size(this, 16i32);
    }
}

// Timestamps::~Timestamps
pub(crate) unsafe extern "C" fn destroy_timestamps_timestamps(this: Ptr) {
    unsafe {
        ffi::lich_timestamps_release(this);
    }
}

// Timestamps::SetSize
pub(crate) unsafe extern "C" fn timestamps_set_size(this: Ptr, size: i32) {
    unsafe {
        ffi::lich_timestamps_reserve(this, size);
    }
}
