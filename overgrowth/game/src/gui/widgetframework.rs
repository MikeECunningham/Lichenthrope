//! GUI/widgetframework from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: widgetframework.cpp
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
#[path = "bindings/widgetframework.rs"]
mod ffi;
use crate::{Ptr, array_element, c_text, view};

const NATIVE_LOADING_TEXT_BUF_MUTEX: usize = 0;
const NATIVE_LOADING_TEXT_BUF: usize = 40;
const INFO: u32 = 4u32;

// AddLoadingText
pub(crate) unsafe extern "C" fn add_loading_text(text: Ptr) {
    unsafe {
        ffi::native_loading_text_add_line(
            ffi::global_native_loading_text(),
            view::characters(text).first,
        );
        {
            crate::logging::Line::new(INFO, b"__", b"widgetframework.cpp", 36)
                .c_string(view::characters(text).first)
                .newline();
        }
    }
}

// NativeLoadingText::AddLine
pub(crate) unsafe extern "C" fn native_loading_text_add_line(this: Ptr, msg: Ptr) {
    unsafe {
        ffi::mutex_lock(this.add(NATIVE_LOADING_TEXT_BUF_MUTEX));
        // Shift all lines up
        {
            let mut i: i32 = 20i32.wrapping_mul(256i32).wrapping_sub(1i32);
            let mut index: i32 = 20i32
                .wrapping_sub(1i32)
                .wrapping_mul(256i32)
                .wrapping_sub(1i32);
            while i >= 256i32 {
                *(array_element::<1>(this.add(NATIVE_LOADING_TEXT_BUF), {
                    let previous = i;
                    i = i.wrapping_sub(1i32);
                    previous
                }
                    as isize))
                .cast::<i8>() = *(array_element::<1>(this.add(NATIVE_LOADING_TEXT_BUF), {
                    let previous = index;
                    index = index.wrapping_sub(1i32);
                    previous
                }
                    as isize))
                .cast::<i8>();
            }
        }
        // Add new line
        ffi::snprintf(
            this.add(NATIVE_LOADING_TEXT_BUF),
            256i32 as u64,
            c_text(c"%s"),
            msg,
        );
        ffi::mutex_unlock(this.add(NATIVE_LOADING_TEXT_BUF_MUTEX));
    }
}

// NativeLoadingText::Clear
pub(crate) unsafe extern "C" fn native_loading_text_clear(this: Ptr) {
    unsafe {
        ffi::mutex_lock(this.add(NATIVE_LOADING_TEXT_BUF_MUTEX));
        ffi::memset(this.add(NATIVE_LOADING_TEXT_BUF), 0i32, 5120u64);
        ffi::mutex_unlock(this.add(NATIVE_LOADING_TEXT_BUF_MUTEX));
    }
}
