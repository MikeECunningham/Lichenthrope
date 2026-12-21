//! Memory/allocation from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: allocation.cpp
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

use crate::Ptr;

// og_malloc
#[unsafe(export_name = "_Z9og_mallocmh")]
pub(crate) unsafe extern "C" fn og_malloc(size: u64, _source_id: u8) -> Ptr {
    unsafe { crate::runtime::allocation(size) }
}

// og_free
#[unsafe(export_name = "_Z7og_freePv")]
pub(crate) unsafe extern "C" fn og_free(ptr_2: Ptr) {
    unsafe {
        crate::runtime::release(ptr_2);
    }
}
