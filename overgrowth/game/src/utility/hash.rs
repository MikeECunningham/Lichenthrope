//! Utility/hash from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: hash.cpp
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
#[path = "bindings/hash.rs"]
mod ffi;
use crate::Ptr;

const MURMUR_HASH_HASH: usize = 0;

#[repr(C)]
pub(crate) struct FileHash([u64; 2]);

pub(crate) unsafe extern "C" fn get_file_hash(path: Ptr) -> FileHash {
    let mut result = FileHash([0; 2]);
    unsafe { ffi::lich_file_hash(path.cast(), &mut result.0) };
    result
}

// MurmurHash::ToString
pub(crate) unsafe extern "C" fn murmur_hash_to_string(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let mut text = [0;32];
        let n = ffi::lich_hash_text(&*this.add(MURMUR_HASH_HASH).cast(), &mut text);
        ffi::init_basic_string(output, text.as_mut_ptr(), n as u64);
        output
    }
}

impl FileHash {
    pub(crate) fn text(self) -> Option<String> {
        (self.0 != [0; 2]).then(|| format!("{:x}{:x}", self.0[0], self.0[1]))
    }
}
