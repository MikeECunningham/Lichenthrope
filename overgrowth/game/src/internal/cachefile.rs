//! Internal/cachefile from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: cachefile.cpp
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
#[path = "bindings/cachefile.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, array_element, view, zero_bytes};

const K_ANY_PATH: u32 = 31u32;

// The cache reader transfers ownership only after a successful open.
// Storage calls close on every exit, including a bad cache header.
pub(crate) unsafe fn hold(dst: Ptr, file: Ptr) {
    unsafe { dst.cast::<Ptr>().write(file) }
}

pub(crate) unsafe extern "C" fn close(dst: Ptr) {
    unsafe extern "C" {
        fn fclose(file: Ptr) -> i32;
    }
    unsafe {
        fclose(dst.cast::<Ptr>().read());
    }
}

// CacheFile::CheckForCache
pub(crate) unsafe extern "C" fn cache_file_check_for_cache_2(
    path: Ptr,
    suffix: Ptr,
    load_path: Ptr,
    load_modsource: Ptr,
    checksum: Ptr,
) -> bool {
    unsafe {
        let cache_str_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let cache_str = cache_str_storage.create(|dst| {
            ffi::std_add(dst, path, suffix);
        });
        let k_max_paths: i32 = 5i32;
        let abs_cache_paths_storage = std::pin::pin!(Storage::<10240>::new(None));
        let abs_cache_paths = abs_cache_paths_storage.zeroed();
        let cache_modsources_storage = std::pin::pin!(Storage::<20>::new(None));
        let cache_modsources = cache_modsources_storage.create(|dst| ffi::init_array_mod_id(dst));
        let abs_base_paths_storage = std::pin::pin!(Storage::<10240>::new(None));
        let abs_base_paths = abs_base_paths_storage.zeroed();
        let num_cache_paths_found: i32 = ffi::find_file_paths(
            view::characters(cache_str).first,
            abs_cache_paths,
            2048i32,
            k_max_paths,
            K_ANY_PATH as i32,
            false,
            NULL,
            cache_modsources,
        );
        let num_base_paths_found: i32 = ffi::find_file_paths(
            view::characters(path).first,
            abs_base_paths,
            2048i32,
            k_max_paths,
            K_ANY_PATH as i32,
            false,
            NULL,
            NULL,
        );
        let latest_storage = std::pin::pin!(Storage::<1>::new(None));
        let latest = latest_storage.create(|dst| {
            {
                zero_bytes(dst, 1);
            };
        });
        let cache: i32 =
            cache_file_check_for_cache_latest(latest, abs_cache_paths, num_cache_paths_found);
        let base: i32 =
            cache_file_check_for_cache_latest(latest, abs_base_paths, num_base_paths_found);
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            *checksum.cast::<u16>() = (if base < 0i32 {
                0i32
            } else {
                ffi::checksum(tmp.create(|dst| {
                    ffi::init_basic_string(
                        dst,
                        abs_base_paths.wrapping_offset(2048i32.wrapping_mul(base) as isize),
                    );
                })) as i32
            }) as u16;
        }
        if cache < 0i32 {
            return false;
        }
        ffi::basic_string_assign(
            load_path,
            abs_cache_paths.wrapping_offset(2048i32.wrapping_mul(cache) as isize),
        );
        ffi::mod_id_assign(
            load_modsource,
            array_element::<4>(cache_modsources, cache as isize),
        );
        true
    }
}
pub(crate) unsafe extern "C" fn cache_file_check_for_cache_latest(
    _environment: Ptr,
    paths: Ptr,
    count: i32,
) -> i32 {
    unsafe {
        {
            let dates_storage = std::pin::pin!(Storage::<40>::new(None));
            let dates = dates_storage.zeroed();
            {
                let mut i: i32 = 0i32;
                while i < count {
                    {
                        *(array_element::<8>(dates, i as isize)).cast::<i64>() =
                            ffi::get_date_modified_int64(
                                paths.wrapping_offset(2048i32.wrapping_mul(i) as isize),
                            );
                    }
                    i = i.wrapping_add(1i32);
                }
            }
            ffi::lich_latest_cache(dates.cast(), count)
        }
    }
}
