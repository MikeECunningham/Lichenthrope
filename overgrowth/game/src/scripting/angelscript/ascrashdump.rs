//! Scripting/angelscript/ascrashdump from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: ascrashdump.cpp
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
#[path = "bindings/ascrashdump.rs"]
mod ffi;
use crate::{Ptr, Storage};

const ANGEL_SCRIPT_CONTEXT_ALLOCATED: usize = 0;
const ANGEL_SCRIPT_CONTEXT_NAME: usize = 1;
const ANGEL_SCRIPT_CONTEXT_CONTEXT: usize = 72;
const INFO: u32 = 4u32;
const ERROR: u32 = 16u32;

// RegisterAngelscriptContext
pub(crate) unsafe extern "C" fn register_angelscript_context(name: Ptr, ascontext: Ptr) {
    unsafe {
        {
            let range1: Ptr = ffi::global_contexts();
            let mut begin1: Ptr = range1;
            let end1: Ptr = range1.wrapping_offset((16i64 as isize) * 80);
            while begin1 != end1 {
                {
                    let context: Ptr = begin1;
                    {
                        if (*context.add(ANGEL_SCRIPT_CONTEXT_ALLOCATED).cast::<bool>() as i32)
                            == (false as i32)
                        {
                            ffi::strncpy(
                                context.add(ANGEL_SCRIPT_CONTEXT_NAME),
                                name,
                                64i32 as u64,
                            );
                            *context
                                .add(ANGEL_SCRIPT_CONTEXT_NAME)
                                .wrapping_add(63)
                                .cast::<i8>() = 0i8;
                            *context.add(ANGEL_SCRIPT_CONTEXT_ALLOCATED).cast::<bool>() = true;
                            *context.add(ANGEL_SCRIPT_CONTEXT_CONTEXT).cast::<Ptr>() = ascontext;
                            return;
                        }
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 80);
            }
        }
    }
}

// DeregisterAngelscriptContext
pub(crate) unsafe extern "C" fn deregister_angelscript_context(ascontext: Ptr) {
    unsafe {
        {
            let range1: Ptr = ffi::global_contexts();
            let mut begin1: Ptr = range1;
            let end1: Ptr = range1.wrapping_offset((16i64 as isize) * 80);
            while begin1 != end1 {
                {
                    let context: Ptr = begin1;
                    {
                        if *context.add(ANGEL_SCRIPT_CONTEXT_CONTEXT).cast::<Ptr>() == ascontext {
                            *context.add(ANGEL_SCRIPT_CONTEXT_ALLOCATED).cast::<bool>() = false;
                        }
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 80);
            }
        }
    }
}

// DumpAngelscriptStates
pub(crate) unsafe extern "C" fn dump_angelscript_states() {
    unsafe {
        let output_2_storage = std::pin::pin!(Storage::<512>::new(Some(ffi::drop_basic_ofstream)));
        let output_2 = output_2_storage.create(|dst| {
            ffi::init_basic_ofstream(dst);
        });
        let dump_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let dump_path = dump_path_storage.zeroed();
        ffi::get_as_dump_path(dump_path, 2048i32 as u64);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::my_ofstream_open(
                output_2,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, dump_path);
                }),
            );
        }
        if ffi::basic_ofstream_is_open(output_2) {
            {
                crate::logging::Line::new(INFO, b"__", b"ascrashdump.cpp", 71)
                    .bytes(b"Dumping angelscript states to: ")
                    .c_string(dump_path)
                    .newline();
            }
            {
                let range2: Ptr = ffi::global_contexts();
                let mut begin2: Ptr = range2;
                let end2: Ptr = range2.wrapping_offset((16i64 as isize) * 80);
                while begin2 != end2 {
                    {
                        let context: Ptr = begin2;
                        {
                            if *context.add(ANGEL_SCRIPT_CONTEXT_ALLOCATED).cast::<bool>() {
                                {
                                    crate::logging::Line::new(INFO, b"__", b"ascrashdump.cpp", 74)
                                        .bytes(b"Dumping angelscript state for: ")
                                        .c_string(context.add(ANGEL_SCRIPT_CONTEXT_NAME))
                                        .newline();
                                }
                                if ffi::basic_ios_good(ffi::cast_basic_ios(output_2)) {
                                    ffi::as_context_dump_callstack(
                                        *context.add(ANGEL_SCRIPT_CONTEXT_CONTEXT).cast::<Ptr>(),
                                        output_2,
                                    );
                                }
                            }
                        }
                    }
                    begin2 = begin2.wrapping_offset((1i32 as isize) * 80);
                }
            }
        } else {
            {
                crate::logging::Line::new(ERROR, b"__", b"ascrashdump.cpp", 81)
                    .bytes(b"Unable to dump angelscript states to: ")
                    .c_string(dump_path)
                    .newline();
            }
        }
    }
}
