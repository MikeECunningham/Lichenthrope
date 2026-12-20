//! Internal/dialogues from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: dialogues.cpp
//      Developer: Wolfire Games LLC
//    Description: This is a simple wrapper for displaying save/load dialogue boxes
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

use crate::{Ptr, c_text};
use lichenthrope_storage::OsStrExt;
use std::{
    ffi::{CStr, OsStr},
    path::Path,
};

pub(crate) unsafe extern "C" fn dialog_initialize() {
    // Desktop portals are acquired only on interaction with a chooser.
}

fn copy_path(path: &Path, dst: &mut [u8]) -> u32 {
    let bytes = path.as_os_str().as_bytes();
    if bytes.len() >= dst.len() {
        return 3;
    }
    dst[..bytes.len()].copy_from_slice(bytes);
    dst[bytes.len()] = 0;
    0
}

unsafe fn choose(save: bool, initial: Ptr, out: Ptr, size: i32) -> u32 {
    if out.is_null() || size <= 0 {
        return 3;
    }
    let mut dialog = rfd::FileDialog::new();
    if !initial.is_null() {
        let s = unsafe { CStr::from_ptr(initial.cast()) }.to_bytes();
        if !s.is_empty() {
            dialog = dialog.set_directory(Path::new(OsStr::from_bytes(s)))
        }
    }
    let file = if save {
        dialog.set_title("Save File").save_file()
    } else {
        dialog.set_title("Open File").pick_file()
    };
    let Some(file) = file else { return 1 };
    copy_path(&file, unsafe {
        std::slice::from_raw_parts_mut(out, size as usize)
    })
}
pub(crate) unsafe extern "C" fn dialog_read_file(
    _extension: Ptr,
    _count: i32,
    initial: Ptr,
    out: Ptr,
    size: i32,
) -> u32 {
    unsafe { choose(false, initial, out, size) }
}
pub(crate) unsafe extern "C" fn dialog_write_file(
    _extension: Ptr,
    _count: i32,
    initial: Ptr,
    out: Ptr,
    size: i32,
) -> u32 {
    unsafe { choose(true, initial, out, size) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn undersized_path_never_returns_truncated_success() {
        let mut p = [0x7f; 4];
        assert_eq!(copy_path(Path::new("name"), &mut p), 3);
        assert_eq!(p, [0x7f; 4]);
        assert_eq!(copy_path(Path::new("abc"), &mut p), 0);
        assert_eq!(&p, b"abc\0");
    }
}

pub(crate) fn error_name(status: u32) -> Ptr {
    c_text(match status {
        0 => c"NO_ERR",
        1 => c"NO_SELECTION",
        2 => c"INTERNAL_BUFFER_TOO_SMALL",
        3 => c"USER_BUFFER_TOO_SMALL",
        4 => c"GET_CWD_FAILED",
        5 => c"UNKNOWN_ERR",
        _ => c"(no string correspondent)",
    })
}
