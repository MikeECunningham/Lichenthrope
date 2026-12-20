//! Game/terraininfo from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: terraininfo.cpp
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
#[path = "bindings/terraininfo.rs"]
mod ffi;
pub(crate) mod storage;
use crate::{Ptr, Storage, c_text, view};

const TERRAIN_INFO_MINIMAL: usize = 0;
const TERRAIN_INFO_HEIGHTMAP: usize = 8;
const TERRAIN_INFO_COLORMAP: usize = 40;
const TERRAIN_INFO_WEIGHTMAP: usize = 72;
const TERRAIN_INFO_MODEL_OVERRIDE: usize = 104;
const TERRAIN_INFO_SHADER_EXTRA: usize = 136;
const TERRAIN_INFO_DETAIL_MAP_INFO: usize = 168;
const TERRAIN_INFO_DETAIL_OBJECT_INFO: usize = 192;

// TerrainInfo::SetDefaults
pub(crate) unsafe extern "C" fn terrain_info_set_defaults(this: Ptr) {
    unsafe {
        *this.add(TERRAIN_INFO_MINIMAL).cast::<bool>() = false;
        ffi::basic_string_clear(this.add(TERRAIN_INFO_COLORMAP));
        ffi::vector_clear(this.add(TERRAIN_INFO_DETAIL_MAP_INFO));
        ffi::vector_clear_2(this.add(TERRAIN_INFO_DETAIL_OBJECT_INFO));
        ffi::basic_string_clear(this.add(TERRAIN_INFO_HEIGHTMAP));
        ffi::basic_string_clear(this.add(TERRAIN_INFO_MODEL_OVERRIDE));
        ffi::basic_string_clear(this.add(TERRAIN_INFO_WEIGHTMAP));
        ffi::basic_string_clear(this.add(TERRAIN_INFO_SHADER_EXTRA));
    }
}

// TerrainInfo::ReturnPaths
pub(crate) unsafe extern "C" fn terrain_info_return_paths(this: Ptr, path_set: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            tmp_2.create(|dst| {
                ffi::set_insert(
                    dst,
                    path_set,
                    tmp.create(|dst| {
                        ffi::std_add(dst, c_text(c"heightmap "), this.add(TERRAIN_INFO_HEIGHTMAP));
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
                        ffi::std_add(dst, c_text(c"texture "), this.add(TERRAIN_INFO_COLORMAP));
                    }),
                );
            });
        }
        if !(view::characters(this.add(TERRAIN_INFO_WEIGHTMAP)).is_empty()) {
            {
                let tmp_5 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_6 = std::pin::pin!(Storage::<16>::new(None));
                tmp_6.create(|dst| {
                    ffi::set_insert(
                        dst,
                        path_set,
                        tmp_5.create(|dst| {
                            ffi::std_add(
                                dst,
                                c_text(c"texture "),
                                this.add(TERRAIN_INFO_WEIGHTMAP),
                            );
                        }),
                    );
                });
            }
            {
                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_8 = std::pin::pin!(Storage::<16>::new(None));
                tmp_8.create(|dst| {
                    ffi::set_insert(
                        dst,
                        path_set,
                        tmp_7.create(|dst| {
                            ffi::std_add(
                                dst,
                                c_text(c"image_sample "),
                                this.add(TERRAIN_INFO_WEIGHTMAP),
                            );
                        }),
                    );
                });
            }
        }
        if !(view::characters(this.add(TERRAIN_INFO_MODEL_OVERRIDE)).is_empty()) {
            {
                let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let tmp_10 = std::pin::pin!(Storage::<16>::new(None));
                tmp_10.create(|dst| {
                    ffi::set_insert(
                        dst,
                        path_set,
                        tmp_9.create(|dst| {
                            ffi::std_add(
                                dst,
                                c_text(c"model "),
                                this.add(TERRAIN_INFO_MODEL_OVERRIDE),
                            );
                        }),
                    );
                });
            }
        }
        {
            let range1: Ptr = this.add(TERRAIN_INFO_DETAIL_MAP_INFO);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<96>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<96>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let i: Ptr = view::cursor(begin1);
                    {
                        ffi::detail_map_info_return_paths(i, path_set);
                    }
                }
                view::advance_cursor(begin1, 96);
            }
        }
        {
            let range1_2: Ptr = this.add(TERRAIN_INFO_DETAIL_OBJECT_INFO);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<112>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<112>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let i_2: Ptr = view::cursor(begin1_2);
                    {
                        ffi::detail_object_layer_return_paths(i_2, path_set);
                    }
                }
                view::advance_cursor(begin1_2, 112);
            }
        }
    }
}
