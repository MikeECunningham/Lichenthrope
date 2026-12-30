//! Asset/Asset/levelinfo from Overdone. Modified and translated to Rust.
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
use crate::{Ptr, Storage, c_text, copy_bytes, view};

const LEVEL_INFO_ASSET_PATH: usize = 320;
const LEVEL_INFO_ASSET_LEVELPARSER: usize = 56;
const LEVEL_XML_PARSER_HASH: usize = 8;
const FILE_HASH_ASSET_HASH: usize = 56;
const LEVEL_XML_PARSER_NAME: usize = 40;
const PAIR_SECOND: usize = 32;
const LEVEL_XML_PARSER_LOADING_SCREEN: usize = 232;
const LOADING_SCREEN_IMAGE: usize = 0;
const INFO: u32 = 4u32;

// LevelInfoAsset::Load
pub(crate) unsafe extern "C" fn level_info_asset_load(
    this: Ptr,
    path: Ptr,
    _load_flags: u32,
) -> i32 {
    unsafe {
        ffi::basic_string_assign(this.add(LEVEL_INFO_ASSET_PATH), path);
        let p_storage = std::pin::pin!(Storage::<4108>::new(None));
        let p = p_storage.create(|dst| {
            ffi::find_file_path(dst, this.add(LEVEL_INFO_ASSET_PATH));
        });
        if ffi::path_is_valid(p) {
            let level_info_cache_path_string_storage =
                std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let level_info_cache_path_string = {
                let tmp = std::pin::pin!(Storage::<4108>::new(None));
                level_info_cache_path_string_storage.create(|dst| {
                    ffi::generate_parallel_path(
                        dst,
                        c_text(c"Data/Levels"),
                        c_text(c"Data/LevelInfo"),
                        c_text(c"_linfo.xml"),
                        tmp.create(|dst| {
                            copy_bytes(p, dst, 4108);
                        }),
                    );
                })
            };
            let level_info_cache_path_storage = std::pin::pin!(Storage::<4108>::new(None));
            let level_info_cache_path = level_info_cache_path_storage.create(|dst| {
                // A missing cache is expected on every new generated map.
                crate::calls::optional_asset(dst, level_info_cache_path_string);
            });
            if ffi::path_is_valid(level_info_cache_path) {
                let level_hash_storage =
                    std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                let level_hash = level_hash_storage.create(|dst| {
                    ffi::asset_manager_load_sync(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        this.add(LEVEL_INFO_ASSET_PATH),
                    );
                });
                if {
                    let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    ffi::level_xml_parser_load(
                        this.add(LEVEL_INFO_ASSET_LEVELPARSER),
                        tmp_2.create(|dst| {
                            ffi::path_get_abs_path_str(dst, level_info_cache_path);
                        }),
                    ) != 0u32
                } {
                    if {
                        let tmp_3 =
                            std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                        ffi::std_equal(
                            this.add(LEVEL_INFO_ASSET_LEVELPARSER)
                                .add(LEVEL_XML_PARSER_HASH),
                            tmp_3.create(|dst| {
                                ffi::murmur_hash_to_string(
                                    dst,
                                    ffi::asset_ref_get(level_hash).add(FILE_HASH_ASSET_HASH),
                                );
                            }),
                        )
                    } {
                        return 0i32;
                    }
                }
            }
            if {
                let tmp_4 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::level_xml_parser_load(
                    this.add(LEVEL_INFO_ASSET_LEVELPARSER),
                    tmp_4.create(|dst| {
                        ffi::path_get_abs_path_str(dst, p);
                    }),
                ) != 0u32
            } {
                let savepath_storage =
                    std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let savepath = {
                    let tmp_5 = std::pin::pin!(Storage::<4>::new(None));
                    let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                    savepath_storage.create(|dst| {
                        ffi::assemble_path(
                            dst,
                            tmp_6.create(|dst| {
                                ffi::get_write_path(
                                    dst,
                                    tmp_5.create(|dst| {
                                        ffi::path_get_modsource(dst, p);
                                    }),
                                );
                            }),
                            level_info_cache_path_string,
                        );
                    })
                };
                {
                    crate::logging::Line::new(INFO, b"__", b"levelinfo.cpp", 54)
                        .bytes(b"Saving a cached version of LevelInfoAsset to ")
                        .text(savepath)
                        .newline();
                }
                ffi::level_xml_parser_save(this.add(LEVEL_INFO_ASSET_LEVELPARSER), savepath);
                0i32
            } else {
                7i32
            }
        } else {
            2i32
        }
    }
}

// LevelInfoAsset::ReportLoad
pub(crate) unsafe extern "C" fn level_info_asset_report_load(_this: Ptr) {
    {}
}

// LevelInfoAsset::NewLoader
pub(crate) unsafe extern "C" fn level_info_asset_new_loader(_this: Ptr) -> Ptr {
    unsafe { crate::asset::assetloaderbase::levelinfo() }
}

// LevelInfoAsset::GetLevelName
pub(crate) unsafe extern "C" fn level_info_asset_get_level_name(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        if (view::characters(
            this.add(LEVEL_INFO_ASSET_LEVELPARSER)
                .add(LEVEL_XML_PARSER_NAME),
        )
        .is_empty() as i32)
            == (true as i32)
        {
            {
                let tmp = std::pin::pin!(Storage::<64>::new(Some(ffi::drop_pair)));
                ffi::init_basic_string(
                    output,
                    (tmp.create(|dst| {
                        ffi::split_path_file_name(dst, this.add(LEVEL_INFO_ASSET_PATH));
                    }))
                    .add(PAIR_SECOND),
                );
                output
            }
        } else {
            ffi::init_basic_string_2(
                output,
                this.add(LEVEL_INFO_ASSET_LEVELPARSER)
                    .add(LEVEL_XML_PARSER_NAME),
            );
            output
        }
    }
}

// LevelInfoAsset::GetLoadingScreenImage
pub(crate) unsafe extern "C" fn level_info_asset_get_loading_screen_image(this: Ptr) -> Ptr {
    unsafe {
        this.add(LEVEL_INFO_ASSET_LEVELPARSER)
            .add(LEVEL_XML_PARSER_LOADING_SCREEN)
            .add(LOADING_SCREEN_IMAGE)
    }
}

// LevelInfoAsset::Unload
pub(crate) unsafe extern "C" fn level_info_asset_unload(this: Ptr) {
    unsafe {
        ffi::level_xml_parser_clear(this.add(LEVEL_INFO_ASSET_LEVELPARSER));
    }
}

unsafe fn start_parser(asset: Ptr, _: Ptr, _: u32) {
    unsafe {
        asset
            .add(56)
            .cast::<*const ()>()
            .write(crate::xml::parsers::levelxmlparser::interface::VIRTUALS)
    }
}

crate::asset::lifetime::asset!(
    "14LevelInfoAsset", crate::asset::assetbase::INFO, 352;
    super::level_info_asset_report_load, super::level_info_asset_new_loader;
    members {
        64 => crate::view::nodes::Text,
        96 => crate::view::nodes::Text,
        128 => crate::view::nodes::Text,
        160 => crate::view::nodes::Text,
        192 => crate::view::nodes::Text,
        224 => crate::view::nodes::Text,
        256 => crate::view::nodes::Text,
        288 => crate::view::nodes::Text,
        320 => crate::view::nodes::Text,
    }
    initialize super::start_parser;
);
