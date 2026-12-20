//! Main/altmain from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: altmain.cpp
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
#[path = "bindings/altmain.rs"]
mod ffi;
use crate::{Ptr, Storage, array_element, c_text};

const NICE: u32 = 0u32;

// DDSConvertMain
pub(crate) unsafe extern "C" fn dds_convert_main(
    argc: i32,
    argv: Ptr,
    overloaded_write_dir: Ptr,
    overloaded_working_dir: Ptr,
) -> i32 {
    unsafe {
        ffi::set_up_environment(
            *argv.cast::<Ptr>(),
            overloaded_write_dir,
            overloaded_working_dir,
        );
        ffi::printf(c_text(c"Running DDS converter...\x0a"));
        {
            let mut i: i32 = 2i32;
            while i < argc {
                {
                    ffi::printf_2(
                        c_text(c"Loading path: %s\x0a"),
                        *(array_element::<8>(argv, i as isize)).cast::<Ptr>(),
                    );
                    let src_value_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let src_value = src_value_storage.create(|dst| {
                        ffi::init_basic_string(
                            dst,
                            *(array_element::<8>(argv, i as isize)).cast::<Ptr>(),
                        );
                    });
                    let dst_value_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let dst_value = dst_value_storage.create(|dst| {
                        ffi::std_add_2(dst, src_value, c_text(c"_converted.dds"));
                    });
                    let temp_2_storage =
                        std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    let temp_2 = {
                        let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        temp_2_storage.create(|dst| {
                            ffi::get_temp_dds_path(
                                dst,
                                tmp.create(|dst| {
                                    ffi::init_basic_string_3(dst, dst_value);
                                }),
                                true,
                                0i32,
                            );
                        })
                    };
                    {
                        let tmp_2 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_3 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        let tmp_4 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::convert_image(
                            tmp_2.create(|dst| {
                                ffi::init_basic_string_3(dst, src_value);
                            }),
                            tmp_3.create(|dst| {
                                ffi::init_basic_string_3(dst, dst_value);
                            }),
                            tmp_4.create(|dst| {
                                ffi::init_basic_string_3(dst, temp_2);
                            }),
                            NICE,
                        );
                    }
                    ffi::printf(c_text(c"Converted.\x0a"));
                }
                i = i.wrapping_add(1i32);
            }
        }
        if argc <= 2i32 {
            ffi::printf(c_text(c"No path found.\x0a"));
        }
        ffi::printf(c_text(c"Press any key to exit...\x0a"));
        ffi::getchar();
        ffi::dispose_environment();
        0i32
    }
}
