//! Objects/envobjectattach from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: envobjectattach.cpp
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
#[path = "bindings/envobjectattach.rs"]
mod ffi;
use crate::{Ptr, view};

const ATTACHED_ENV_OBJECT_DIRECT_PTR: usize = 8;
const ATTACHED_ENV_OBJECT_LEGACY_OBJ_ID: usize = 16;
const ATTACHED_ENV_OBJECT_BONE_CONNECTS: usize = 20;
const BONE_CONNECT_BONE_ID: usize = 0;
const BONE_CONNECT_NUM_CONNECTIONS: usize = 4;
const BONE_CONNECT_REL_MAT: usize = 8;
const ATTACHED_ENV_OBJECT_BONE_CONNECTION_DIRTY: usize = 0;

// Serialize
pub(crate) unsafe extern "C" fn serialize(aeo: Ptr, data: Ptr) {
    unsafe {
        ffi::vector_clear(data);
        let mut num_attach: i32 = view::elements::<312>(aeo).len() as i32;
        ffi::memwrite((&raw mut num_attach).cast::<u8>(), 4u64, 1i32 as u64, data);
        {
            let mut i: i32 = 0i32;
            while i < num_attach {
                {
                    let attached_env_object: Ptr = view::elements::<312>(aeo).get(i as u64);
                    ffi::memwrite(
                        attached_env_object.add(ATTACHED_ENV_OBJECT_DIRECT_PTR),
                        8u64,
                        1i32 as u64,
                        data,
                    );
                    ffi::memwrite(
                        attached_env_object.add(ATTACHED_ENV_OBJECT_LEGACY_OBJ_ID),
                        4u64,
                        1i32 as u64,
                        data,
                    );
                    {
                        let range2: Ptr =
                            attached_env_object.add(ATTACHED_ENV_OBJECT_BONE_CONNECTS);
                        let mut begin2: Ptr = range2;
                        let end2: Ptr = range2.wrapping_offset((4i64 as isize) * 72);
                        while begin2 != end2 {
                            {
                                let bone_connect: Ptr = begin2;
                                {
                                    ffi::memwrite(
                                        bone_connect.add(BONE_CONNECT_BONE_ID),
                                        4u64,
                                        1i32 as u64,
                                        data,
                                    );
                                    ffi::memwrite(
                                        bone_connect.add(BONE_CONNECT_NUM_CONNECTIONS),
                                        4u64,
                                        1i32 as u64,
                                        data,
                                    );
                                    ffi::memwrite(
                                        bone_connect.add(BONE_CONNECT_REL_MAT),
                                        64u64,
                                        1i32 as u64,
                                        data,
                                    );
                                }
                            }
                            begin2 = begin2.wrapping_offset((1i32 as isize) * 72);
                        }
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
    }
}

// Deserialize
pub(crate) unsafe extern "C" fn deserialize(data: Ptr, aeo: Ptr) {
    unsafe {
        let mut index: i32 = 0i32;
        let mut num_attach: i32 = 0i32;
        ffi::memread(
            (&raw mut num_attach).cast::<u8>(),
            4u64,
            1i32 as u64,
            data,
            (&raw mut index).cast::<u8>(),
        );
        ffi::vector_resize(aeo, num_attach as u64);
        {
            let mut i: i32 = 0i32;
            while i < num_attach {
                {
                    let attached_env_object: Ptr = view::elements::<312>(aeo).get(i as u64);
                    *attached_env_object
                        .add(ATTACHED_ENV_OBJECT_BONE_CONNECTION_DIRTY)
                        .cast::<bool>() = false;
                    ffi::memread(
                        attached_env_object.add(ATTACHED_ENV_OBJECT_DIRECT_PTR),
                        8u64,
                        1i32 as u64,
                        data,
                        (&raw mut index).cast::<u8>(),
                    );
                    ffi::memread(
                        attached_env_object.add(ATTACHED_ENV_OBJECT_LEGACY_OBJ_ID),
                        4u64,
                        1i32 as u64,
                        data,
                        (&raw mut index).cast::<u8>(),
                    );
                    {
                        let range2: Ptr =
                            attached_env_object.add(ATTACHED_ENV_OBJECT_BONE_CONNECTS);
                        let mut begin2: Ptr = range2;
                        let end2: Ptr = range2.wrapping_offset((4i64 as isize) * 72);
                        while begin2 != end2 {
                            {
                                let bone_connect: Ptr = begin2;
                                {
                                    ffi::memread(
                                        bone_connect.add(BONE_CONNECT_BONE_ID),
                                        4u64,
                                        1i32 as u64,
                                        data,
                                        (&raw mut index).cast::<u8>(),
                                    );
                                    ffi::memread(
                                        bone_connect.add(BONE_CONNECT_NUM_CONNECTIONS),
                                        4u64,
                                        1i32 as u64,
                                        data,
                                        (&raw mut index).cast::<u8>(),
                                    );
                                    ffi::memread(
                                        bone_connect.add(BONE_CONNECT_REL_MAT),
                                        64u64,
                                        1i32 as u64,
                                        data,
                                        (&raw mut index).cast::<u8>(),
                                    );
                                }
                            }
                            begin2 = begin2.wrapping_offset((1i32 as isize) * 72);
                        }
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
    }
}
