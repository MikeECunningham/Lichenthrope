//! Sound/Loader/base_loader from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: base_loader.cpp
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
crate::class::root_class!("10baseLoader";std::ptr::null::<()>(),std::ptr::null::<()>(),
    lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,
    lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method,lichenthrope_storage::abstract_method);

pub(crate) unsafe extern "C" fn complete(this: Ptr) {
    unsafe {
        this.cast::<*const ()>().write(VIRTUALS);
    }
}
