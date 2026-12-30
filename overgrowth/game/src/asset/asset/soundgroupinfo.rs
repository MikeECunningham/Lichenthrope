//! Asset/Asset/soundgroupinfo from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: soundgroupinfo.cpp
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
#[path = "bindings/soundgroupinfo.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text, view};

const SOUND_GROUP_INFO_NUM_VARIANTS: usize = 56;
const ASSET_PATH: usize = 16;
const SOUND_GROUP_INFO_DELAY: usize = 60;
const SOUND_GROUP_INFO_VOLUME: usize = 64;
const SOUND_GROUP_INFO_MAX_DISTANCE: usize = 68;
const TIXML_SUCCESS: u32 = 0u32;
const WARNING: u32 = 8u32;
const ERROR: u32 = 16u32;

// SoundGroupInfo::ParseXML
pub(crate) unsafe extern "C" fn sound_group_info_parse_xml(this: Ptr, data: Ptr) -> bool {
    unsafe {
        let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_storage.create(|dst| {
            ffi::init_ti_xml_document(dst);
        });
        ffi::ti_xml_document_parse(doc, data);
        let mut ret_value: bool = false;
        if !ffi::ti_xml_document_error(doc) {
            let h_doc_storage = std::pin::pin!(Storage::<8>::new(None));
            let h_doc = h_doc_storage.create(|dst| {
                ffi::init_ti_xml_handle(dst, doc);
            });
            let h_root_storage = std::pin::pin!(Storage::<8>::new(None));
            let h_root = h_root_storage.create(|dst| {
                ffi::ti_xml_handle_first_child_element(dst, h_doc);
            });
            let root: Ptr = ffi::ti_xml_handle_to_element(h_root);
            if !root.is_null() {
                if ffi::ti_xml_element_query_int_attribute(
                    root,
                    c_text(c"variants"),
                    this.add(SOUND_GROUP_INFO_NUM_VARIANTS),
                ) != (TIXML_SUCCESS as i32)
                {
                    *this.add(SOUND_GROUP_INFO_NUM_VARIANTS).cast::<i32>() = 1i32;
                    {
                        crate::logging::Line::new(WARNING, b"__", b"soundgroupinfo.cpp", 54)
                            .bytes(b"Missing element \x22variants\x22 in SoundGroupInfo asset: ")
                            .text(this.add(ASSET_PATH))
                            .newline();
                    }
                }
                if ffi::ti_xml_element_query_float_attribute(
                    root,
                    c_text(c"delay"),
                    this.add(SOUND_GROUP_INFO_DELAY),
                ) != (TIXML_SUCCESS as i32)
                {
                    *this.add(SOUND_GROUP_INFO_DELAY).cast::<f32>() = 0.0f32;
                    {
                        crate::logging::Line::new(WARNING, b"__", b"soundgroupinfo.cpp", 59)
                            .bytes(b"Missing element \x22delay\x22 in SoundGroupInfo asset: ")
                            .text(this.add(ASSET_PATH))
                            .newline();
                    }
                }
                if ffi::ti_xml_element_query_float_attribute(
                    root,
                    c_text(c"volume"),
                    this.add(SOUND_GROUP_INFO_VOLUME),
                ) != (TIXML_SUCCESS as i32)
                {
                    *this.add(SOUND_GROUP_INFO_VOLUME).cast::<f32>() = 1.0f32;
                    {
                        crate::logging::Line::new(WARNING, b"__", b"soundgroupinfo.cpp", 64)
                            .bytes(b"Missing element \x22volume\x22 in SoundGroupInfo asset: ")
                            .text(this.add(ASSET_PATH))
                            .newline();
                    }
                }
                if ffi::ti_xml_element_query_float_attribute(
                    root,
                    c_text(c"max_distance"),
                    this.add(SOUND_GROUP_INFO_MAX_DISTANCE),
                ) != (TIXML_SUCCESS as i32)
                {
                    *this.add(SOUND_GROUP_INFO_MAX_DISTANCE).cast::<f32>() = 30.0f32;
                }
                ret_value = true;
            } else {
                {
                    crate::logging::Line::new(ERROR, b"__", b"soundgroupinfo.cpp", 74)
                        .bytes(b"root node was null in SoundGroupInfo ParseXML")
                        .newline();
                }
            }
        } else {
            {
                crate::logging::Line::new(ERROR, b"__", b"soundgroupinfo.cpp", 77)
                    .bytes(b"Unable to parse soundgroupinfo from given data")
                    .newline();
            }
        }
        ret_value
    }
}

// SoundGroupInfo::Load
pub(crate) unsafe extern "C" fn sound_group_info_load(
    this: Ptr,
    path: Ptr,
    _load_flags: u32,
) -> i32 {
    unsafe {
        ffi::basic_string_assign(this.add(ASSET_PATH), path);
        if view::characters(this.add(ASSET_PATH)).len() < (4i32 as u64) {
            return 2i32;
        }
        let suffix: Ptr = view::characters(this.add(ASSET_PATH))
            .get((view::characters(this.add(ASSET_PATH)).len()).wrapping_sub(4i32 as u64));
        if ffi::strmtch(suffix, c_text(c".xml")) {
            const ASSET_OR_ABSOLUTE: i32 = 1 | 4 | 8;
            let filename = crate::text::bytes(this.add(ASSET_PATH));
            let xml = crate::internal::filesystem::resolve_file(filename, ASSET_OR_ABSOLUTE)
                .and_then(|path| std::fs::read(path).ok())
                .filter(|data| !data.is_empty());
            if let Some(mut xml) = xml {
                xml.push(0);
                if !ffi::sound_group_info_parse_xml(this, xml.as_mut_ptr()) {
                    {
                        crate::logging::Line::new(ERROR, b"__", b"soundgroupinfo.cpp", 95)
                            .bytes(b"Failed to parse xml contents from file: ")
                            .text(this.add(ASSET_PATH))
                            .newline();
                    }
                }
            } else {
                {
                    crate::logging::Line::new(ERROR, b"__", b"soundgroupinfo.cpp", 99)
                        .bytes(b"LoadText on ")
                        .text(path)
                        .bytes(b" failed, will not parse")
                        .newline();
                }
                return 2i32;
            }
        } else {
            return 11i32;
        }
        0i32
    }
}

// SoundGroupInfo::GetLoadErrorString
pub(crate) unsafe extern "C" fn sound_group_info_get_load_error_string(_this: Ptr) -> Ptr {
    c_text(c"")
}

// SoundGroupInfo::Unload
pub(crate) unsafe extern "C" fn sound_group_info_unload(_this: Ptr) {
    {}
}

// SoundGroupInfo::ReportLoad
pub(crate) unsafe extern "C" fn sound_group_info_report_load(_this: Ptr) {
    {}
}

// SoundGroupInfo::ReturnPaths
pub(crate) unsafe extern "C" fn sound_group_info_return_paths(this: Ptr, path_set: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            tmp_2.create(|dst| {
                ffi::set_insert(
                    dst,
                    path_set,
                    tmp.create(|dst| {
                        ffi::std_add(dst, c_text(c"soundgroup "), this.add(ASSET_PATH));
                    }),
                );
            });
        }
        {
            let mut i: i32 = 0i32;
            while i < *this.add(SOUND_GROUP_INFO_NUM_VARIANTS).cast::<i32>() {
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
                                        c_text(c"sound "),
                                        tmp_3.create(|dst| {
                                            ffi::sound_group_info_get_sound_path(dst, this, i);
                                        }),
                                    );
                                }),
                            );
                        });
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
    }
}

// SoundGroupInfo::GetSoundPath
pub(crate) unsafe extern "C" fn sound_group_info_get_sound_path(
    output: Ptr,
    this: Ptr,
    choice: i32,
) -> Ptr {
    unsafe {
        let oss_storage = std::pin::pin!(Storage::<376>::new(Some(ffi::drop_basic_ostringstream)));
        let oss = oss_storage.create(|dst| {
            ffi::init_basic_ostringstream(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::std_append_2(
                ffi::basic_ostream_append(
                    ffi::std_append_2(
                        ffi::std_append(
                            oss,
                            tmp.create(|dst| {
                                ffi::basic_string_substr(
                                    dst,
                                    this.add(ASSET_PATH),
                                    0i32 as u64,
                                    (view::characters(this.add(ASSET_PATH)).len())
                                        .wrapping_sub(4i32 as u64),
                                );
                            }),
                        ),
                        c_text(c"_"),
                    ),
                    choice.wrapping_add(1i32),
                ),
                c_text(c".wav"),
            );
        }
        ffi::basic_ostringstream_str(output, oss);
        output
    }
}

// SoundGroupInfo::NewLoader
pub(crate) unsafe extern "C" fn sound_group_info_new_loader(_this: Ptr) -> Ptr {
    unsafe { crate::asset::assetloaderbase::soundgroupinfo() }
}

crate::asset::lifetime::asset!(
    "14SoundGroupInfo", crate::asset::assetinfobase::INFO, 72;
    super::sound_group_info_report_load, super::sound_group_info_new_loader, crate::asset::assetbase::loaded, crate::asset::assetbase::loaded, super::sound_group_info_return_paths;
    members {
        }
);
