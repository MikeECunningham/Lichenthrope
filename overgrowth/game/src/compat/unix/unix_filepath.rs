//! Compat/UNIX/unix_filepath from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: unix_filepath.cpp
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
#[path = "bindings/unix_filepath.rs"]
mod ffi;
use crate::{Ptr, Storage};

// AbsPathFromRel
pub(crate) unsafe extern "C" fn abs_path_from_rel(output: Ptr, path: Ptr) -> Ptr {
    unsafe {
        let max: i32 = 512i32;
        let curr_storage = std::pin::pin!(Storage::<512>::new(None));
        let curr = curr_storage.zeroed();
        ffi::getcwd(curr, max as u64);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::std_add(
                output,
                tmp.create(|dst| {
                    ffi::init_basic_string_2(dst, curr);
                }),
                path,
            );
            output
        }
    }
}
