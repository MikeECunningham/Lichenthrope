//! Game/levelinfo from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: levelinfo.cpp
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
#[path = "bindings/levelinfo.rs"]
mod ffi;
pub(crate) mod storage;
use crate::{Ptr, Storage, c_text, view};

const LEVEL_INFO_XML_VERSION: usize = 0;
const LEVEL_INFO_LEVEL_NAME: usize = 32;
const LEVEL_INFO_SHADER: usize = 96;
const LEVEL_INFO_SCRIPT: usize = 128;
const LEVEL_INFO_TERRAIN_INFO: usize = 376;
const LEVEL_INFO_AMBIENT_SOUNDS: usize = 288;
const LEVEL_INFO_SKY_INFO: usize = 600;
const LEVEL_INFO_DESC_LIST: usize = 656;
const LEVEL_INFO_OUT_OF_DATE_INFO: usize = 592;
const OUT_OF_DATE_INFO_AO: usize = 1;
const OUT_OF_DATE_INFO_NAV_MESH: usize = 2;
const OUT_OF_DATE_INFO_SHADOW: usize = 0;
const LEVEL_INFO_NAV_MESH_PARAMETERS: usize = 312;
const LEVEL_INFO_SHADOWS: usize = 776;
const LEVEL_INFO_PATH: usize = 64;
const LEVEL_INFO_SCRIPT_PATHS: usize = 728;
const PAIR_FIRST: usize = 0;
const PAIR_SECOND: usize = 32;

// LevelInfo::SetDefaults
pub(crate) unsafe extern "C" fn level_info_set_defaults(this: Ptr) {
    unsafe {
        ffi::basic_string_clear(this.add(LEVEL_INFO_XML_VERSION));
        ffi::basic_string_clear(this.add(LEVEL_INFO_LEVEL_NAME));
        ffi::basic_string_assign(this.add(LEVEL_INFO_SHADER), c_text(c"post"));
        ffi::vector_clear(this.add(LEVEL_INFO_AMBIENT_SOUNDS));
        ffi::terrain_info_set_defaults(this.add(LEVEL_INFO_TERRAIN_INFO));
        *this
            .add(LEVEL_INFO_OUT_OF_DATE_INFO)
            .add(OUT_OF_DATE_INFO_AO)
            .cast::<bool>() = true;
        *this
            .add(LEVEL_INFO_OUT_OF_DATE_INFO)
            .add(OUT_OF_DATE_INFO_NAV_MESH)
            .cast::<bool>() = true;
        *this
            .add(LEVEL_INFO_OUT_OF_DATE_INFO)
            .add(OUT_OF_DATE_INFO_SHADOW)
            .cast::<bool>() = true;
        ffi::sky_info_set_defaults(this.add(LEVEL_INFO_SKY_INFO));
        ffi::vector_clear_2(this.add(LEVEL_INFO_DESC_LIST));
        ffi::basic_string_clear(this.add(LEVEL_INFO_SCRIPT));
        {
            let tmp = std::pin::pin!(Storage::<28>::new(None));
            ffi::nav_mesh_parameters_assign(
                this.add(LEVEL_INFO_NAV_MESH_PARAMETERS),
                tmp.create(|dst| {
                    ffi::init_nav_mesh_parameters(dst);
                }),
            );
        }
        *this.add(LEVEL_INFO_SHADOWS).cast::<bool>() = true;
    }
}

// LevelInfo::ReturnPaths
pub(crate) unsafe extern "C" fn level_info_return_paths(this: Ptr, path_set: Ptr) {
    unsafe {
        static mut k_buf_size: i32 = 256i32;
        let buf_storage = std::pin::pin!(Storage::<256>::new(None));
        let buf = buf_storage.zeroed();
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            tmp_2.create(|dst| {
                ffi::set_insert(
                    dst,
                    path_set,
                    tmp.create(|dst| {
                        ffi::std_add(dst, c_text(c"level "), this.add(LEVEL_INFO_PATH));
                    }),
                );
            });
        }
        {
            let range1: Ptr = this.add(LEVEL_INFO_AMBIENT_SOUNDS);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<32>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let ambient_sound: Ptr = view::cursor(begin1);
                    {
                        {
                            let tmp_3 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_4 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_5 = std::pin::pin!(Storage::<16>::new(None));
                            tmp_5.create(|dst| {
                                ffi::set_insert(
                                    dst,
                                    path_set,
                                    tmp_4.create(|dst| {
                                        ffi::std_add_2(
                                            dst,
                                            tmp_3.create(|dst| {
                                                ffi::std_add(dst, c_text(c"sound "), ambient_sound);
                                            }),
                                            c_text(c"_1.wav"),
                                        );
                                    }),
                                );
                            });
                        }
                        {
                            let tmp_6 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_7 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_8 = std::pin::pin!(Storage::<16>::new(None));
                            tmp_8.create(|dst| {
                                ffi::set_insert(
                                    dst,
                                    path_set,
                                    tmp_7.create(|dst| {
                                        ffi::std_add_2(
                                            dst,
                                            tmp_6.create(|dst| {
                                                ffi::std_add(dst, c_text(c"sound "), ambient_sound);
                                            }),
                                            c_text(c"_2.wav"),
                                        );
                                    }),
                                );
                            });
                        }
                        {
                            let tmp_9 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_10 =
                                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                            let tmp_11 = std::pin::pin!(Storage::<16>::new(None));
                            tmp_11.create(|dst| {
                                ffi::set_insert(
                                    dst,
                                    path_set,
                                    tmp_10.create(|dst| {
                                        ffi::std_add_2(
                                            dst,
                                            tmp_9.create(|dst| {
                                                ffi::std_add(dst, c_text(c"sound "), ambient_sound);
                                            }),
                                            c_text(c"_3.wav"),
                                        );
                                    }),
                                );
                            });
                        }
                    }
                }
                view::advance_cursor(begin1, 32);
            }
        }
        ffi::terrain_info_return_paths(this.add(LEVEL_INFO_TERRAIN_INFO), path_set);
        // SkyInfo::ReturnPaths is empty. Sky assets are gathered by the level loader.
        {
            let range1_2: Ptr = this.add(LEVEL_INFO_SCRIPT_PATHS);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<64>(range1_2).first);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<64>(range1_2).last);
            });
            while view::cursor(begin1_2) != view::cursor(end1_2) {
                {
                    let script_path: Ptr = view::cursor(begin1_2);
                    {
                        ffi::format_string(
                            buf,
                            k_buf_size,
                            c_text(c"Finding script paths: %s"),
                            view::characters(script_path.add(PAIR_FIRST)).first,
                        );
                        let _p85 = crate::graphics::frame_timers::label_zone(buf);
                        ffi::return_path_util_return_paths_from_path(
                            script_path.add(PAIR_SECOND),
                            path_set,
                        );
                    }
                }
                view::advance_cursor(begin1_2, 64);
            }
        }
        {
            let mut i: u32 = 0i32 as u32;
            while (i as u64) < view::elements::<48>(this.add(LEVEL_INFO_DESC_LIST)).len() {
                {
                    ffi::format_string_2(
                        buf,
                        k_buf_size,
                        c_text(c"Finding desc_list paths: %d"),
                        i,
                    );
                    let _p90 = crate::graphics::frame_timers::label_zone(buf);
                    ffi::entity_description_return_paths(
                        view::elements::<48>(this.add(LEVEL_INFO_DESC_LIST)).get(i as u64),
                        path_set,
                    );
                }
                i = i.wrapping_add(1u32);
            }
        }
    }
}
