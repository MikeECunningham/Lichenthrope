//! Editors/object_sanity_state from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: object_sanity_state.cpp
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
#[path = "bindings/object_sanity_state.rs"]
mod ffi;
use crate::{Ptr, c_text};

const OBJECT_SANITY_STATE_TYPE: usize = 0;
const OBJECT_SANITY_STATE_ID: usize = 4;
const OBJECT_SANITY_STATE_STATE_FLAGS: usize = 8;
const NO_TYPE: u32 = 1u32;
const PLACEHOLDER_OBJECT: u32 = 35u32;
const GROUP: u32 = 29u32;
const PREFAB: u32 = 43u32;

// ObjectSanityState::ObjectSanityState
pub(crate) unsafe extern "C" fn initialize_object_sanity_state_object_sanity_state(this: Ptr) {
    unsafe {
        *this.add(OBJECT_SANITY_STATE_TYPE).cast::<u32>() = NO_TYPE;
        *this.add(OBJECT_SANITY_STATE_ID).cast::<i32>() = 1i32.wrapping_neg();
        *this.add(OBJECT_SANITY_STATE_STATE_FLAGS).cast::<u32>() = !0u64 as u32;
    }
}

// ObjectSanityState::Valid
pub(crate) unsafe extern "C" fn object_sanity_state_valid(this: Ptr) -> bool {
    unsafe { *this.add(OBJECT_SANITY_STATE_ID).cast::<i32>() >= 0i32 }
}

// ObjectSanityState::Ok
pub(crate) unsafe extern "C" fn object_sanity_state_ok(this: Ptr) -> bool {
    unsafe { *this.add(OBJECT_SANITY_STATE_STATE_FLAGS).cast::<u32>() == (0i32 as u32) }
}

// ObjectSanityState::GetID
pub(crate) unsafe extern "C" fn object_sanity_state_get_id(this: Ptr) -> i32 {
    unsafe { *this.add(OBJECT_SANITY_STATE_ID).cast::<i32>() }
}

// ObjectSanityState::GetErrorCount
pub(crate) unsafe extern "C" fn object_sanity_state_get_error_count(this: Ptr) -> u32 {
    unsafe {
        let mut count: i32 = 0i32;
        {
            let mut i: i32 = 0i32;
            while i < 32i32 {
                {
                    if ((*this.add(OBJECT_SANITY_STATE_STATE_FLAGS).cast::<u32>() as u64)
                        & 1u64.wrapping_shl(i as u32))
                        != 0u64
                    {
                        count = count.wrapping_add(1i32);
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        count as u32
    }
}

// ObjectSanityState::GetError
pub(crate) unsafe extern "C" fn object_sanity_state_get_error(
    this: Ptr,
    errindex: u32,
    outbuf: Ptr,
    size: u32,
) {
    unsafe {
        let mut index_count: i32 = 1i32.wrapping_neg();
        let mut curr_flag: u32 = 0i32 as u32;
        {
            let mut i: i32 = 0i32;
            while i < 32i32 {
                {
                    if ((*this.add(OBJECT_SANITY_STATE_STATE_FLAGS).cast::<u32>() as u64)
                        & 1u64.wrapping_shl(i as u32))
                        != 0u64
                    {
                        index_count = index_count.wrapping_add(1i32);
                        if (index_count as u32) == errindex {
                            curr_flag = 1u64.wrapping_shl(i as u32) as u32;
                        }
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        if curr_flag == (0i32 as u32) {
            ffi::format_string(
                outbuf,
                size as i32,
                c_text(c"Out of bounds error index %d\x0a"),
                errindex,
            );
        } else {
            if (*this.add(OBJECT_SANITY_STATE_TYPE).cast::<u32>() as i32)
                == (PLACEHOLDER_OBJECT as i32)
            {
                if curr_flag == (1i32 as u32) {
                    ffi::format_string_2(
                        outbuf,
                        size as i32,
                        c_text(c"Connect ID is unset (no character tied to dialogue?)"),
                    );
                } else {
                    ffi::format_string(
                        outbuf,
                        size as i32,
                        c_text(c"Unknown error flag for _placeholder_object %x\x0a"),
                        curr_flag,
                    );
                }
            } else {
                if (*this.add(OBJECT_SANITY_STATE_TYPE).cast::<u32>() as i32) == (GROUP as i32) {
                    {
                        match curr_flag {
                            key if key == (1i32 as u32) => {
                                ffi::format_string_2(
                                    outbuf,
                                    size as i32,
                                    c_text(c"There is a child object which is a NULL pointer"),
                                );
                            }
                            key if key == (2i32 as u32) => {
                                ffi::format_string_2(
                                    outbuf,
                                    size as i32,
                                    c_text(c"Some object in the group fails a sanity check"),
                                );
                            }
                            key if key == (4i32 as u32) => {
                                ffi::format_string_2(
                                    outbuf,
                                    size as i32,
                                    c_text(c"Group is empty"),
                                );
                            }
                            key if key == (8i32 as u32) => {
                                ffi::format_string_2(
                                outbuf,
                                 size as i32,
                                 c_text(c"There is a connection from inside the group to the outside world")
                            );
                            }
                            _ => {
                                ffi::format_string(
                                    outbuf,
                                    size as i32,
                                    c_text(c"Unknown error flag for _group %x\x0a"),
                                    curr_flag,
                                );
                            }
                        }
                    }
                } else {
                    if (*this.add(OBJECT_SANITY_STATE_TYPE).cast::<u32>() as i32) == (PREFAB as i32)
                    {
                        {
                            match curr_flag {
                                key if key == (1i32 as u32) => {
                                    ffi::format_string_2(
                                        outbuf,
                                        size as i32,
                                        c_text(c"There is a child object which is a NULL pointer"),
                                    );
                                }
                                key if key == (2i32 as u32) => {
                                    ffi::format_string_2(
                                        outbuf,
                                        size as i32,
                                        c_text(c"Some object in the prefab fails a sanity check"),
                                    );
                                }
                                key if key == (4i32 as u32) => {
                                    ffi::format_string_2(
                                        outbuf,
                                        size as i32,
                                        c_text(c"Prefab is empty"),
                                    );
                                }
                                key if key == (8i32 as u32) => {
                                    ffi::format_string_2(
                                    outbuf,
                                     size as i32,
                                     c_text(c"There is a connection from inside the prefab to the outside world")
                                );
                                }
                                _ => {
                                    ffi::format_string(
                                        outbuf,
                                        size as i32,
                                        c_text(c"Unknown error flag for _prefab %x\x0a"),
                                        curr_flag,
                                    );
                                }
                            }
                        }
                    } else {
                        if curr_flag != 0u32 {
                            ffi::format_string(
                                outbuf,
                                size as i32,
                                c_text(c"Unknown error flag %x\x0a"),
                                curr_flag,
                            );
                        }
                    }
                }
            }
        }
    }
}
