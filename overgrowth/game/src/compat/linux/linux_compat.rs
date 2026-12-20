//! Compat/Linux/linux_compat from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: linux_compat.cpp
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
#[path = "bindings/linux_compat.rs"]
mod ffi;
use crate::{Ptr, Storage, zero_bytes};

const STAT_ST_DEV: usize = 0;
const STAT_ST_ATIM: usize = 72;
const STAT_ST_MTIM: usize = 88;
const STAT_ST_CTIM: usize = 104;
const STAT_ST_SIZE: usize = 48;

// os_copyfile
pub(crate) unsafe extern "C" fn os_copyfile(source: Ptr, dest: Ptr) -> i32 {
    unsafe {
        let mut input: i32 = 0i32;
        let mut output_2: i32 = 0i32;
        if ({
            input = ffi::open(source, 0i32);
            input
        } == 1i32.wrapping_neg())
        {
            return 2i32.wrapping_neg();
        }
        if ({
            output_2 = ffi::open_2(
                dest,
                (2i32 | 64i32) | 512i32,
                (256i32 | 128i32) | 256i32.wrapping_shr(3i32 as u32),
            );
            output_2
        } == 1i32.wrapping_neg())
        {
            ffi::close(input);
            return 3i32.wrapping_neg();
        }
        // Here we use kernel-space copying for performance reasons
        // sendfile will work with non-socket output (i.e. regular file) on Linux 2.6.33+
        let mut bytes_copied: i64 = 0i32 as i64;
        let fileinfo_storage = std::pin::pin!(Storage::<144>::new(None));
        let fileinfo = fileinfo_storage.create(|dst| {
            {
                zero_bytes(dst, 144);
                *dst.add(STAT_ST_DEV).cast::<u64>() = 0i32 as u64;
                zero_bytes(dst.add(STAT_ST_ATIM), 16);
                zero_bytes(dst.add(STAT_ST_MTIM), 16);
                zero_bytes(dst.add(STAT_ST_CTIM), 16);
            };
        });
        ffi::fstat(input, fileinfo);
        let result_2: i32 = ffi::sendfile(
            output_2,
            input,
            (&raw mut bytes_copied).cast::<u8>(),
            *fileinfo.add(STAT_ST_SIZE).cast::<i64>() as u64,
        ) as i32;
        ffi::close(input);
        ffi::close(output_2);
        result_2
    }
}

unsafe extern "C" {
    #[link_name = "__open_2"]
    pub(crate) fn open_file(path: Ptr, flags: i32) -> i32;
    #[link_name = "open"]
    fn open_mode(path: *const std::ffi::c_char, flags: i32, ...) -> i32;
    pub(crate) fn pthread_mutex_unlock(lock: Ptr) -> i32;
    #[link_name = "exit"]
    pub(crate) fn exit_process(status: i32) -> !;
}

pub(crate) unsafe fn create_file(path: Ptr, flags: i32, mode: i32) -> i32 {
    unsafe { open_mode(path.cast(), flags, mode) }
}
