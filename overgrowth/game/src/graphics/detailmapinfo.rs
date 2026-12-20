//! Graphics/detailmapinfo from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: detailmapinfo.cpp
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
#[path = "bindings/detailmapinfo.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text};

const DETAIL_MAP_INFO_COLORPATH: usize = 0;
const DETAIL_MAP_INFO_NORMALPATH: usize = 32;
const DETAIL_MAP_INFO_MATERIALPATH: usize = 64;

// DetailMapInfo::ReturnPaths
pub(crate) unsafe extern "C" fn detail_map_info_return_paths(this: Ptr, path_set: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            tmp_2.create(|dst| {
                ffi::set_insert(
                    dst,
                    path_set,
                    tmp.create(|dst| {
                        ffi::std_add(
                            dst,
                            c_text(c"texture "),
                            this.add(DETAIL_MAP_INFO_COLORPATH),
                        );
                    }),
                );
            });
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
            tmp_4.create(|dst| {
                ffi::set_insert(
                    dst,
                    path_set,
                    tmp_3.create(|dst| {
                        ffi::std_add(
                            dst,
                            c_text(c"texture "),
                            this.add(DETAIL_MAP_INFO_NORMALPATH),
                        );
                    }),
                );
            });
        }
        {
            let tmp_5 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            ffi::material_return_paths(
                ffi::asset_ref_get(tmp_5.create(|dst| {
                    ffi::asset_manager_load_sync(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        this.add(DETAIL_MAP_INFO_MATERIALPATH),
                    );
                })),
                path_set,
            );
        }
    }
}
