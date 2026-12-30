//! Asset/Asset/averagecolorasset from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: averagecolorasset.cpp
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
#[path = "bindings/averagecolorasset.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text, view};

const ASSET_PATH: usize = 16;
const AVERAGE_COLOR_MODSOURCE: usize = 56;
const AVERAGE_COLOR_COLOR: usize = 60;
const K_DATA_PATHS: u32 = 1u32;
const K_MOD_PATHS: u32 = 4u32;

// AverageColor::Load
pub(crate) unsafe extern "C" fn average_color_load(
    this: Ptr,
    rel_path: Ptr,
    _load_flags: u32,
) -> i32 {
    unsafe {
        let load_path_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let load_path = load_path_storage.create(|dst| {
            ffi::init_basic_string(dst);
        });
        let suffix_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let suffix = suffix_storage.create(|dst| {
            ffi::init_basic_string_2(dst, c_text(c"_avg_color_cache"));
        });
        let mut checksum: u16 = 0u16;
        let cached_modsource_storage = std::pin::pin!(Storage::<4>::new(None));
        let cached_modsource = cached_modsource_storage.create(|dst| {
            ffi::init_mod_id(dst);
        });
        if ffi::cache_file_check_for_cache(
            this.add(ASSET_PATH),
            suffix,
            load_path,
            cached_modsource,
            (&raw mut checksum).cast::<u8>(),
        ) {
            if ffi::average_color_read_cache_file(this, load_path, checksum) {
                ffi::mod_id_assign(this.add(AVERAGE_COLOR_MODSOURCE), cached_modsource);
                return 0i32;
            }
        }
        let abs_path_storage = std::pin::pin!(Storage::<2048>::new(None));
        let abs_path = abs_path_storage.zeroed();
        let modsource_storage = std::pin::pin!(Storage::<4>::new(None));
        let modsource = modsource_storage.create(|dst| {
            ffi::init_mod_id(dst);
        });
        if ffi::find_image_path(
            view::characters(rel_path).first,
            abs_path,
            2048i32,
            (K_DATA_PATHS as i32) | (K_MOD_PATHS as i32),
            true,
            NULL,
            true,
            true,
            modsource,
        ) == 1i32.wrapping_neg()
        {
            return 2i32;
        }
        ffi::mod_id_assign(this.add(AVERAGE_COLOR_MODSOURCE), modsource);
        let byte_color_storage = std::pin::pin!(Storage::<16>::new(None));
        let byte_color = byte_color_storage.create(|dst| {
            ffi::get_average_color(abs_path).store(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<16>::new(None));
            view::Components::<4>::load(tmp.create(|dst| {
                (view::Components::<4>([
                    (*(byte_color.wrapping_offset((2i32 as isize).wrapping_mul(4))).cast::<f32>()
                        / 255.0f32),
                    (*(byte_color.wrapping_offset((1i32 as isize).wrapping_mul(4))).cast::<f32>()
                        / 255.0f32),
                    (*(byte_color.wrapping_offset((0i32 as isize).wrapping_mul(4))).cast::<f32>()
                        / 255.0f32),
                    (*(byte_color.wrapping_offset((3i32 as isize).wrapping_mul(4))).cast::<f32>()
                        / 255.0f32),
                ]))
                .store(dst);
            }))
            .store(this.add(AVERAGE_COLOR_COLOR));
        }
        // TODO: this checksum is never set, calculate it!
        {
            let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::average_color_write_cache_file(
                this,
                tmp_4.create(|dst| {
                    ffi::std_add(
                        dst,
                        tmp_3.create(|dst| {
                            ffi::std_add(
                                dst,
                                tmp_2.create(|dst| {
                                    ffi::get_write_path(dst, modsource);
                                }),
                                rel_path,
                            );
                        }),
                        suffix,
                    );
                }),
                checksum,
            );
        }
        0i32
    }
}

// AverageColor::GetLoadErrorString
pub(crate) unsafe extern "C" fn average_color_get_load_error_string(_this: Ptr) -> Ptr {
    c_text(c"")
}

// AverageColor::Unload
pub(crate) unsafe extern "C" fn average_color_unload(_this: Ptr) {
    {}
}

// AverageColor::ReportLoad
pub(crate) unsafe extern "C" fn average_color_report_load(_this: Ptr) {
    {}
}

// AverageColor::ReadCacheFile
pub(crate) unsafe extern "C" fn average_color_read_cache_file(
    this: Ptr,
    path: Ptr,
    checksum: u16,
) -> bool {
    unsafe {
        let file: Ptr = ffi::my_fopen(view::characters(path).first, c_text(c"rb"));
        if file.is_null() {
            return false;
        }
        let file_closer_storage =
            std::pin::pin!(Storage::<8>::new(Some(ffi::drop_scoped_file_closer)));
        let _file_closer = file_closer_storage.create(|dst| {
            ffi::init_scoped_file_closer(dst, file);
        });
        let mut version: u8 = 0u8;
        ffi::fread((&raw mut version).cast::<u8>(), 1u64, 1i32 as u64, file);
        if (version as i32) != 2i32 {
            return false;
        }
        let mut file_checksum: u16 = 0u16;
        ffi::fread(
            (&raw mut file_checksum).cast::<u8>(),
            2u64,
            1i32 as u64,
            file,
        );
        if ((checksum as i32) != 0i32) && ((checksum as i32) != (file_checksum as i32)) {
            return false;
        }
        ffi::fread(this.add(AVERAGE_COLOR_COLOR), 16u64, 1i32 as u64, file);
        true
    }
}

// AverageColor::WriteCacheFile
pub(crate) unsafe extern "C" fn average_color_write_cache_file(
    this: Ptr,
    path: Ptr,
    mut checksum: u16,
) {
    unsafe {
        let file: Ptr = ffi::my_fopen(view::characters(path).first, c_text(c"wb"));
        let file_closer_storage =
            std::pin::pin!(Storage::<8>::new(Some(ffi::drop_scoped_file_closer)));
        let _file_closer = file_closer_storage.create(|dst| {
            ffi::init_scoped_file_closer(dst, file);
        });
        let mut version: u8 = 2i32 as u8;
        ffi::fwrite((&raw mut version).cast::<u8>(), 1u64, 1i32 as u64, file);
        ffi::fwrite((&raw mut checksum).cast::<u8>(), 2u64, 1i32 as u64, file);
        ffi::fwrite(this.add(AVERAGE_COLOR_COLOR), 16u64, 1i32 as u64, file);
    }
}

// AverageColor::NewLoader
pub(crate) unsafe extern "C" fn average_color_new_loader(_this: Ptr) -> Ptr {
    unsafe { crate::asset::assetloaderbase::averagecolorasset() }
}

crate::asset::lifetime::asset!(
    "12AverageColor", crate::asset::assetbase::INFO, 80;
    super::average_color_report_load, super::average_color_new_loader;
    members {
        56 => crate::view::nodes::Unassigned, 60 => crate::asset::lifetime::Color,
    }
);
