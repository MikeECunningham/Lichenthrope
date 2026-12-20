//! Images/image_export from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: image_export.cpp
//      Developer: Wolfire Games LLC
//         Author: Phillip Isola
//    Description: Wraps up FreeImage library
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
#[path = "bindings/image_export.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text, view};

// ImageExport::FindEmptySequentialFile
pub(crate) unsafe extern "C" fn image_export_find_empty_sequential_file(
    output: Ptr,
    filename: Ptr,
    suffix: Ptr,
) -> Ptr {
    unsafe {
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        {
            let mut i: i32 = 1i32;
            while i < 99999i32 {
                {
                    {
                        let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::format_string(
                            abs_path,
                            2048i32,
                            c_text(c"%s%s%05d%s"),
                            view::characters(tmp.create(|dst| {
                                ffi::get_write_path(dst, ffi::global_core_game_mod_id());
                            }))
                            .first,
                            filename,
                            i,
                            suffix,
                        );
                    }
                    if !ffi::check_file_access(abs_path) {
                        ffi::init_basic_string(output, abs_path);
                        return output;
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        ffi::init_basic_string(output, filename);
        output
    }
}

use super::raster::{self, Capture};

unsafe fn capture(file: Ptr, src: Ptr, w: u64, h: u64, kind: Capture) {
    let channels = match kind {
        Capture::Bgra(_) | Capture::Transparent(_) => 4,
        _ => 3,
    };
    let Some(len) = w
        .checked_mul(h)
        .and_then(|n| n.checked_mul(channels))
        .filter(|&n| n > 0 && n <= isize::MAX as u64)
    else {
        return;
    };
    if src.is_null() || file.is_null() {
        return;
    }
    // The renderer passes a packed readback owned by the calling frame.
    let data = unsafe { std::slice::from_raw_parts(src, len as usize) };
    let path = unsafe { raster::filename(file) };
    if let Err(e) = raster::write(path, data, w, h, kind) {
        eprintln!("Cannot export image {}: {e}", path.display());
        unsafe {
            ffi::display_error(c_text(c"Error"), c_text(c"Problem exporting image file"));
        }
    }
}

pub(crate) unsafe extern "C" fn image_export_save_png(
    file: Ptr,
    data: Ptr,
    w: u64,
    h: u64,
    levels: u16,
) {
    unsafe { capture(file, data, w, h, Capture::Bgra(levels)) }
}
pub(crate) unsafe extern "C" fn image_export_save_screenshot_png(
    file: Ptr,
    bgr: Ptr,
    w: u64,
    h: u64,
) {
    unsafe { capture(file, bgr, w, h, Capture::Screenshot) }
}
pub(crate) unsafe extern "C" fn image_export_save_png_transparent(
    file: Ptr,
    data: Ptr,
    w: u64,
    h: u64,
    levels: u16,
) {
    unsafe { capture(file, data, w, h, Capture::Transparent(levels)) }
}
pub(crate) unsafe extern "C" fn image_export_save_jpeg(file: Ptr, data: Ptr, w: u64, h: u64) {
    unsafe { capture(file, data, w, h, Capture::Jpeg) }
}
