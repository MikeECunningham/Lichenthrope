//! JSON/jsonhelper from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: jsonhelper.cpp
//      Developer: Wolfire Games LLC
//         Author: Micah J Best
//           Date: 2015-10-09.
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
#[path = "bindings/jsonhelper.rs"]
mod ffi;
#[path = "checkpoint.rs"]
pub(crate) mod checkpoint;
use crate::{Ptr, Storage, view};

const SIMPLE_JSON_WRAPPER_ROOT: usize = 0;
const K_ANY_PATH: u32 = 31u32;
const ERROR: u32 = 16u32;

// SimpleJSONWrapper::parseString
pub(crate) unsafe extern "C" fn simple_json_wrapper_parse_string(
    this: Ptr,
    source_string: Ptr,
) -> bool {
    unsafe { ffi::reader_parse(source_string, this.add(SIMPLE_JSON_WRAPPER_ROOT)) }
}

// SimpleJSONWrapper::parseFile
pub(crate) unsafe extern "C" fn simple_json_wrapper_parse_file(
    this: Ptr,
    source_file: Ptr,
) -> bool {
    unsafe {
        let path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let path = path_storage.zeroed();
        if ffi::find_file_path(
            view::characters(source_file).first,
            path,
            2048i32,
            K_ANY_PATH as i32,
            true,
        ) == 1i32.wrapping_neg()
        {
            false
        } else {
            let err_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let err = err_storage.create(|dst| {
                ffi::init_basic_string_2(dst);
            });
            let f_storage = std::pin::pin!(Storage::<520>::new(Some(ffi::drop_basic_ifstream)));
            let f = f_storage.create(|dst| {
                ffi::init_basic_ifstream(dst);
            });
            {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::my_ifstream_open(
                    f,
                    tmp.create(|dst| {
                        ffi::init_basic_string(dst, path);
                    }),
                    crate::sdk::INPUT | crate::sdk::BINARY,
                );
            }
            if ffi::simple_json_wrapper_parse_istream(this, f, err) {
                true
            } else {
                {
                    crate::logging::Line::new(ERROR, b"__", b"jsonhelper.cpp", 83)
                        .bytes(b"Error parsing json file: ")
                        .c_string(path)
                        .bytes(b" error: ")
                        .text(err)
                        .newline();
                }
                false
            }
        }
    }
}

// SimpleJSONWrapper::parseIstream
pub(crate) unsafe extern "C" fn simple_json_wrapper_parse_istream(
    this: Ptr,
    is: Ptr,
    errs: Ptr,
) -> bool {
    unsafe { ffi::json_parse_from_stream(is, this.add(SIMPLE_JSON_WRAPPER_ROOT), errs) }
}

// SimpleJSONWrapper::writeString
pub(crate) unsafe extern "C" fn simple_json_wrapper_write_string(
    output: Ptr,
    this: Ptr,
    human_friendly: bool,
) -> Ptr {
    unsafe {
        if human_friendly {
            ffi::styled_writer_write(output, this.add(SIMPLE_JSON_WRAPPER_ROOT));
            output
        } else {
            ffi::fast_writer_write(output, this.add(SIMPLE_JSON_WRAPPER_ROOT));
            output
        }
    }
}

pub(crate) unsafe extern "C" fn object(dst: Ptr) {
    unsafe {
        super::jsoncpp::api::new_kind(dst, 7);
    }
}
pub(crate) unsafe fn allocate() -> Ptr {
    unsafe {
        let dst = view::allocations::new_scalar::<24>();
        object(dst);
        dst
    }
}
