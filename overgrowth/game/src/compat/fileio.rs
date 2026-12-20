//! Compat/fileio from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: fileio.cpp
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
#[path = "bindings/fileio.rs"]
mod ffi;
use crate::{NULL, Ptr, view};

// my_fopen
pub(crate) unsafe extern "C" fn my_fopen(abs_path: Ptr, mode: Ptr) -> Ptr {
    unsafe {
        let mut file: Ptr = ffi::fopen(abs_path, mode);
        if file.is_null() {
            // If writing, make sure the necessary directories exist
            if (*mode.cast::<i8>() as i32) == (119i8 as i32) {
                ffi::create_parent_dirs(abs_path);
                file = ffi::fopen(abs_path, mode);
            } else {
                return NULL;
            }
        }
        if file.is_null() {
            return NULL;
        }
        file
    }
}

// my_ifstream_open
pub(crate) unsafe extern "C" fn my_ifstream_open(file: Ptr, path: Ptr, mode: i32) {
    unsafe {
        ffi::basic_ifstream_open(file, view::characters(path).first, mode);
    }
}

// my_ofstream_open
pub(crate) unsafe extern "C" fn my_ofstream_open(file: Ptr, path: Ptr, mode: i32) {
    unsafe {
        ffi::basic_ofstream_open(file, view::characters(path).first, mode);
    }
}
