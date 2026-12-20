//! Internal/checksum from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: checksum.cpp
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
#[path = "bindings/checksum.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text, view};

const OK_CANCEL: u32 = 1u32;

// Checksum
pub(crate) unsafe extern "C" fn checksum(abs_path: Ptr) -> u16 {
    unsafe {
        let _p43 = crate::graphics::frame_timers::zone(c"Checksum");
        let mut sum: u16 = 0i32 as u16;
        let mut status: i32 = ffi::lich_file_sum(
            view::characters(abs_path).first,
            (&raw mut sum).cast::<u8>(),
        );
        let msg_storage = std::pin::pin!(Storage::<512>::new(None));
        let msg = msg_storage.zeroed();
        while status == 1i32 {
            ffi::format_string(
                msg,
                512u64 as i32,
                c_text(c"Could not open file: %s. Retry?"),
                view::characters(abs_path).first,
            );
            ffi::display_error(c_text(c"Error"), msg, OK_CANCEL);
            status = ffi::lich_file_sum(
                view::characters(abs_path).first,
                (&raw mut sum).cast::<u8>(),
            );
        }
        if status == 2i32 {
            ffi::format_string(
                msg,
                512u64 as i32,
                c_text(c"Could not read data from file: %s."),
                view::characters(abs_path).first,
            );
            ffi::fatal_error(c_text(c"Error"), msg);
        }
        sum
    }
}
