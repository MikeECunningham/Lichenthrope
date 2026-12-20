//! Graphics/lipsyncsystem from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: lipsyncsystem.cpp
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
#[path = "bindings/lipsyncsystem.rs"]
mod ffi;
use crate::{Ptr, Storage, array_element, c_text, view, zero_bytes};

const LIP_SYNC_SYSTEM_PHN2VIS: usize = 0;
const LIP_SYNC_SYSTEM_VIS2PHN: usize = 24;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;

// LipSyncSystem::LipSyncSystem
pub(crate) unsafe extern "C" fn initialize_lip_sync_system_lip_sync_system(this: Ptr) {
    unsafe {
        crate::view::owners::vector(this.add(LIP_SYNC_SYSTEM_PHN2VIS));
        crate::view::owners::vector(this.add(LIP_SYNC_SYSTEM_VIS2PHN));
        let rel_path: Ptr = c_text(c"Data/Sounds/voice/phonemes.txt");
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        ffi::find_file_path(
            rel_path,
            abs_path,
            2048i32,
            (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
        );
        let file_storage = std::pin::pin!(Storage::<520>::new(Some(ffi::drop_basic_ifstream)));
        let file = file_storage.create(|dst| {
            ffi::init_basic_ifstream(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::my_ifstream_open(
                file,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, abs_path);
                }),
            );
        }
        if ffi::basic_ios_fail(ffi::cast_basic_ios(file)) {
            ffi::fatal_error(
                c_text(c"Error"),
                c_text(c"Could not open phonemes file: %s"),
                rel_path,
            );
        }
        // Create 3 maps that map a phoneme string to a viseme id
        // for 9, 12 or 17 visemes
        ffi::vector_resize(this.add(LIP_SYNC_SYSTEM_PHN2VIS), 3i32 as u64);
        ffi::vector_resize_2(this.add(LIP_SYNC_SYSTEM_VIS2PHN), 3i32 as u64);
        let mut the_char: i8 = 0i8;
        let label_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let label = label_storage.create(|dst| {
            ffi::init_basic_string_2(dst);
        });
        let mut level: i32 = 0i32;
        let group_storage = std::pin::pin!(Storage::<12>::new(None));
        let group = group_storage.create(|dst| {
            {
                zero_bytes(dst, 12);
                *dst.add(0).cast::<i32>() = 1i32.wrapping_neg();
                *dst.add(4).cast::<i32>() = 1i32.wrapping_neg();
                *dst.add(8).cast::<i32>() = 1i32.wrapping_neg();
            };
        });
        while !(ffi::basic_ios_eof(ffi::cast_basic_ios(file))) {
            'body_1: {
                ffi::basic_istream_get(file, (&raw mut the_char).cast::<u8>());
                if ((the_char as i32) == (10i8 as i32)) || ((the_char as i32) == (32i8 as i32)) {
                    break 'body_1;
                }
                if (the_char as i32) == (91i8 as i32) {
                    {
                        let place = array_element::<4>(group, level as isize);
                        *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                    };
                    level = level.wrapping_add(1i32);
                    break 'body_1;
                }
                if ((the_char as i32) == (93i8 as i32)) || ((the_char as i32) == (44i8 as i32)) {
                    if !view::characters(label).is_empty() {
                        {
                            let mut i: i32 = 0i32;
                            while i < 3i32 {
                                {
                                    *(ffi::map_at(
                                        view::elements::<48>(this.add(LIP_SYNC_SYSTEM_PHN2VIS))
                                            .get(i as u64),
                                        label,
                                    ))
                                    .cast::<i32>() =
                                        *(array_element::<4>(group, i as isize)).cast::<i32>();
                                    ffi::basic_string_assign(
                                        ffi::map_at_2(
                                            view::elements::<48>(this.add(LIP_SYNC_SYSTEM_VIS2PHN))
                                                .get(i as u64),
                                            array_element::<4>(group, i as isize),
                                        ),
                                        label,
                                    );
                                }
                                i = i.wrapping_add(1i32);
                            }
                        }
                        ffi::basic_string_clear(label);
                    }
                    if (the_char as i32) == (93i8 as i32) {
                        level = level.wrapping_sub(1i32);
                    }
                    break 'body_1;
                }
                if (the_char as i32) == (13i8 as i32) {
                    break 'body_1;
                }
                ffi::basic_string_push_back(label, the_char);
            }
        }
    }
}

pub(crate) unsafe extern "C" fn release(p: Ptr) {
    unsafe {
        crate::view::records::containers::BY_ID.free(p.add(LIP_SYNC_SYSTEM_VIS2PHN));
        crate::view::records::containers::BY_NAME.free(p.add(LIP_SYNC_SYSTEM_PHN2VIS));
    }
}
