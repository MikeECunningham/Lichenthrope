//! Math/mat3 from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: mat3.cpp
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

// Three-by-three values have align_of::<f32>(), including in script arrays.
use super::matrix::{self, M3};
use crate::{
    Ptr,
    graphics::transform::{M, V},
    view::Components,
};

pub(crate) unsafe fn initialize_mat3_mat3_3(this: Ptr, val: f32) {
    unsafe { this.cast::<M3>().write(matrix::m3_diagonal(val)) }
}
pub(crate) unsafe fn initialize_mat3_mat3_4(this: Ptr, m: Ptr) {
    unsafe {
        let part = matrix::m3_from(&*m.cast::<M>());
        this.cast::<M3>().write(part);
    }
}
pub(crate) unsafe fn mat3_star(this: Ptr, rhs: Ptr) -> Components<3> {
    unsafe { Components(matrix::m3_vec(&*this.cast::<M3>(), &*rhs.cast::<V>())) }
}
