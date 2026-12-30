//! Asset/Asset/ambientsounds from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: ambientsounds.cpp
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
#[path = "bindings/ambientsounds.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, c_text};

const ASSET_PATH: usize = 16;
const AMBIENT_SOUND_SUB_ERROR: usize = 100;
const AMBIENT_SOUND_SOUND_PATH: usize = 56;
const AMBIENT_SOUND_TYPE: usize = 88;
const AMBIENT_SOUND_DELAY_MIN: usize = 92;
const AMBIENT_SOUND_DELAY_MAX: usize = 96;
const CONTINUOUS: u32 = 0u32;
const OCCASIONAL: u32 = 1u32;

// AmbientSound::Unload
pub(crate) unsafe extern "C" fn ambient_sound_unload(_this: Ptr) {
    {}
}

// AmbientSound::AmbientSound
pub(crate) unsafe extern "C" fn initialize_ambient_sound_ambient_sound(
    this: Ptr,
    _owner: Ptr,
    _asset_id: u32,
) {
    unsafe {
        *this.add(AMBIENT_SOUND_SUB_ERROR).cast::<i32>() = 0i32;
    }
}

// AmbientSound::Load
pub(crate) unsafe extern "C" fn ambient_sound_load(this: Ptr, path: Ptr, _load_flags: u32) -> i32 {
    unsafe {
        *this.add(AMBIENT_SOUND_SUB_ERROR).cast::<i32>() = 0i32;
        let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_storage.create(|dst| {
            ffi::init_ti_xml_document(dst);
        });
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::load_xml_retryable(
                doc,
                path,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Ambient sound"));
                }),
            )
        } {
            ffi::basic_string_clear(this.add(AMBIENT_SOUND_SOUND_PATH));
            *this.add(AMBIENT_SOUND_TYPE).cast::<u32>() = CONTINUOUS;
            let h_doc_storage = std::pin::pin!(Storage::<8>::new(None));
            let h_doc = h_doc_storage.create(|dst| {
                ffi::init_ti_xml_handle(dst, doc);
            });
            if ffi::ti_xml_document_error(doc) {
                return 5i32;
            }
            let h_root_storage = std::pin::pin!(Storage::<8>::new(None));
            let h_root = h_root_storage.create(|dst| {
                ffi::ti_xml_handle_first_child_element(dst, h_doc);
            });
            let field: Ptr = ffi::ti_xml_handle_to_element(h_root);
            let mut c_str: Ptr = NULL;
            c_str = ffi::ti_xml_element_attribute(field, c_text(c"path"));
            if !c_str.is_null() {
                ffi::basic_string_assign(this.add(AMBIENT_SOUND_SOUND_PATH), c_str);
            } else {
                *this.add(AMBIENT_SOUND_SUB_ERROR).cast::<i32>() = 1i32;
                return 8i32;
            }
            c_str = ffi::ti_xml_element_attribute(field, c_text(c"type"));
            if !c_str.is_null() {
                if ffi::strcmp(c_str, c_text(c"continuous")) == 0i32 {
                    *this.add(AMBIENT_SOUND_TYPE).cast::<u32>() = CONTINUOUS;
                } else {
                    if ffi::strcmp(c_str, c_text(c"occasional")) == 0i32 {
                        *this.add(AMBIENT_SOUND_TYPE).cast::<u32>() = OCCASIONAL;
                    }
                }
            } else {
                *this.add(AMBIENT_SOUND_SUB_ERROR).cast::<i32>() = 2i32;
                return 8i32;
            }
            ffi::ti_xml_element_query_float_attribute(
                field,
                c_text(c"delay_min"),
                this.add(AMBIENT_SOUND_DELAY_MIN),
            );
            ffi::ti_xml_element_query_float_attribute(
                field,
                c_text(c"delay_max"),
                this.add(AMBIENT_SOUND_DELAY_MAX),
            );
        } else {
            return 2i32;
        }
        0i32
    }
}

// AmbientSound::GetLoadErrorString
pub(crate) unsafe extern "C" fn ambient_sound_get_load_error_string(this: Ptr) -> Ptr {
    unsafe {
        {
            match *this.add(AMBIENT_SOUND_SUB_ERROR).cast::<i32>() {
                0i32 => c_text(c""),
                1i32 => c_text(c"path attribute missing in xml"),
                2i32 => c_text(c"type attribute missing in xml"),
                _ => c_text(c"Undefined error"),
            }
        }
    }
}

// AmbientSound::ReportLoad
pub(crate) unsafe extern "C" fn ambient_sound_report_load(_this: Ptr) {
    {}
}

// AmbientSound::GetPath
pub(crate) unsafe extern "C" fn ambient_sound_get_path(this: Ptr) -> Ptr {
    unsafe { this.add(AMBIENT_SOUND_SOUND_PATH) }
}

// AmbientSound::GetSoundType
pub(crate) unsafe extern "C" fn ambient_sound_get_sound_type(this: Ptr) -> u32 {
    unsafe { *this.add(AMBIENT_SOUND_TYPE).cast::<u32>() }
}

// AmbientSound::GetDelay
pub(crate) unsafe extern "C" fn ambient_sound_get_delay(this: Ptr) -> f32 {
    unsafe {
        ffi::ranged_random_float(
            *this.add(AMBIENT_SOUND_DELAY_MIN).cast::<f32>(),
            *this.add(AMBIENT_SOUND_DELAY_MAX).cast::<f32>(),
        )
    }
}

// AmbientSound::GetDelayNoLower
pub(crate) unsafe extern "C" fn ambient_sound_get_delay_no_lower(this: Ptr) -> f32 {
    unsafe { ffi::ranged_random_float(0.0f32, *this.add(AMBIENT_SOUND_DELAY_MAX).cast::<f32>()) }
}

// AmbientSound::ReturnPaths
pub(crate) unsafe extern "C" fn ambient_sound_return_paths(this: Ptr, path_set: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            tmp_2.create(|dst| {
                ffi::set_insert(
                    dst,
                    path_set,
                    tmp.create(|dst| {
                        ffi::std_add(dst, c_text(c"ambientsound "), this.add(ASSET_PATH));
                    }),
                );
            });
        }
        {
            let tmp_3 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            ffi::sound_group_info_return_paths(
                ffi::asset_ref_get(tmp_3.create(|dst| {
                    ffi::asset_manager_load_sync(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        this.add(AMBIENT_SOUND_SOUND_PATH),
                    );
                })),
                path_set,
            );
        }
    }
}

// AmbientSound::NewLoader
pub(crate) unsafe extern "C" fn ambient_sound_new_loader(_this: Ptr) -> Ptr {
    unsafe { crate::asset::assetloaderbase::ambientsounds() }
}

crate::asset::lifetime::asset!(
    "12AmbientSound", crate::asset::assetinfobase::INFO, 104;
    super::ambient_sound_report_load, super::ambient_sound_new_loader, crate::asset::assetbase::loaded, crate::asset::assetbase::loaded, super::ambient_sound_return_paths;
    members {
        56 => crate::view::nodes::Text,
    }
    initialize super::initialize_ambient_sound_ambient_sound;
);
