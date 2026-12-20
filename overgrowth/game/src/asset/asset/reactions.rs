//! Asset/Asset/reactions from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: reactions.cpp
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
#[path = "bindings/reactions.rs"]
mod ffi;
use crate::{OnceValue, Ptr, Storage, c_text, view};

const REACTION_SUB_ERROR: usize = 84;
const ASSET_PATH: usize = 16;
const REACTION_ANIM_PATHS: usize = 56;
const REACTION_MIRRORED: usize = 80;

// Reaction::Reaction
pub(crate) unsafe extern "C" fn initialize_reaction_reaction(
    this: Ptr,
    _owner: Ptr,
    _asset_id: u32,
) {
    unsafe {
        *this.add(REACTION_SUB_ERROR).cast::<i32>() = 0i32;
    }
}

// Reaction::Reload
pub(crate) unsafe extern "C" fn reaction_reload(this: Ptr) {
    unsafe {
        ffi::reaction_load(this, this.add(ASSET_PATH), 0i32 as u32);
    }
}

// Reaction::ReportLoad
pub(crate) unsafe extern "C" fn reaction_report_load(_this: Ptr) {
    {}
}

// Reaction::Load
pub(crate) unsafe extern "C" fn reaction_load(this: Ptr, path: Ptr, _load_flags: u32) -> i32 {
    unsafe {
        *this.add(REACTION_SUB_ERROR).cast::<i32>() = 0i32;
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
                    ffi::init_basic_string(dst, c_text(c"Reaction"));
                }),
            )
        } {
            ffi::vector_clear(this.add(REACTION_ANIM_PATHS));
            *this.add(REACTION_MIRRORED).cast::<i32>() = 0i32;
            let h_doc_storage = std::pin::pin!(Storage::<8>::new(None));
            let h_doc = h_doc_storage.create(|dst| {
                ffi::init_ti_xml_handle(dst, doc);
            });
            let root: Ptr = {
                let tmp_2 = std::pin::pin!(Storage::<8>::new(None));
                ffi::ti_xml_handle_to_element(tmp_2.create(|dst| {
                    ffi::ti_xml_handle_first_child_element(dst, h_doc);
                }))
            };
            let label_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let label = label_storage.create(|dst| {
                ffi::init_basic_string(dst, ffi::ti_xml_node_value(root));
            });
            if ffi::std_different(label, c_text(c"reaction")) {
                ffi::fatal_error(
                    c_text(c"Error"),
                    c_text(c"Reaction xml has incorrect type: %s"),
                    view::characters(label).first,
                );
            }
            {
                let _tmp_3 = std::pin::pin!(Storage::<1>::new(None));
                *this.add(REACTION_MIRRORED).cast::<i32>() =
                    ffi::lich_reaction(root, this, reaction_load_callback as *const () as Ptr);
            }
        } else {
            return 2i32;
        }
        0i32
    }
}
pub(crate) unsafe extern "C" fn reaction_load_callback(r: Ptr, mut path: Ptr) {
    unsafe {
        {
            ffi::vector_emplace_back(r.add(REACTION_ANIM_PATHS), (&raw mut path).cast::<u8>());
        }
    }
}

// Reaction::GetLoadErrorString
pub(crate) unsafe extern "C" fn reaction_get_load_error_string(this: Ptr) -> Ptr {
    unsafe {
        {
            match *this.add(REACTION_SUB_ERROR).cast::<i32>() {
                0i32 => c_text(c""),
                _ => c_text(c"Undefined error"),
            }
        }
    }
}

// Reaction::Unload
pub(crate) unsafe extern "C" fn reaction_unload(_this: Ptr) {
    {}
}

// Reaction::GetAnimPath
pub(crate) unsafe extern "C" fn reaction_get_anim_path(this: Ptr, severity: f32) -> Ptr {
    unsafe {
        static ONCE_EMPTY: OnceValue<32> = OnceValue::new(Some(ffi::drop_basic_string));
        let empty = ONCE_EMPTY.get(|dst| {
            ffi::init_basic_string_2(dst);
        });
        if view::elements::<32>(this.add(REACTION_ANIM_PATHS)).is_empty() {
            return empty;
        }
        view::elements::<32>(this.add(REACTION_ANIM_PATHS)).get(ffi::lich_reaction_choice(
            severity,
            view::elements::<32>(this.add(REACTION_ANIM_PATHS)).len(),
        ))
    }
}

// Reaction::IsMirrored
pub(crate) unsafe extern "C" fn reaction_is_mirrored(this: Ptr) -> i32 {
    unsafe { *this.add(REACTION_MIRRORED).cast::<i32>() }
}

// Reaction::ReturnPaths
pub(crate) unsafe extern "C" fn reaction_return_paths(this: Ptr, path_set: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            tmp_2.create(|dst| {
                ffi::set_insert(
                    dst,
                    path_set,
                    tmp.create(|dst| {
                        ffi::std_add(dst, c_text(c"reaction "), this.add(ASSET_PATH));
                    }),
                );
            });
        }
        {
            let range1: Ptr = this.add(REACTION_ANIM_PATHS);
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
                    let anim_path: Ptr = view::cursor(begin1);
                    {
                        {
                            let tmp_3 =
                                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                            tmp_3.create(|dst| {
                                ffi::return_animation_asset_ref(dst, anim_path);
                            });
                        }
                    }
                }
                view::advance_cursor(begin1, 32);
            }
        }
    }
}

// Reaction::NewLoader
pub(crate) unsafe extern "C" fn reaction_new_loader(_this: Ptr) -> Ptr {
    unsafe { crate::asset::assetloaderbase::reactions() }
}

crate::asset::lifetime::asset!(
    "8Reaction", "9AssetInfo", 88;
    super::reaction_report_load, super::reaction_new_loader, crate::asset::assetbase::loaded, crate::asset::assetbase::loaded, super::reaction_return_paths;
    members {
        56 => crate::view::nodes::Strings,
    }
    initialize super::initialize_reaction_reaction;
);
