//! Internal/common from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: common.cpp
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
#[path = "bindings/common.rs"]
mod ffi;
use crate::Ptr;

// FormatString
crate::variadic::entry!("_Z12FormatStringPciPKcz", format_string, 3);
pub(crate) unsafe extern "C" fn format_string(
    buf: Ptr,
    buf_size: i32,
    fmt: Ptr,
    variadic_args: Ptr,
) {
    unsafe { ffi::v_format_string(buf, buf_size, fmt, variadic_args) }
}

// MoveTowards
pub(crate) unsafe extern "C" fn move_towards(value: f32, target: f32, amount: f32) -> f32 {
    unsafe { ffi::lich_move_towards(value, target, amount) }
}
