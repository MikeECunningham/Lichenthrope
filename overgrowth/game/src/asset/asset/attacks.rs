//! Asset/Asset/attacks from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: attacks.cpp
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
#[path = "bindings/attacks.rs"]
mod ffi;
use crate::{NULL, Ptr, Storage, array_element, c_text, view, zero_bytes};

const ATTACK_UNBLOCKED_ANIM_PATH: usize = 88;
const ATTACK_BLOCKED_ANIM_PATH: usize = 120;
const ATTACK_HEIGHT: usize = 248;
const ATTACK_DIRECTION: usize = 252;
const ATTACK_SWAP_STANCE: usize = 256;
const ATTACK_SWAP_STANCE_BLOCKED: usize = 257;
const ATTACK_REACTION: usize = 296;
const ATTACK_IMPACT_DIR: usize = 328;
const ATTACK_HAS_CUT_PLANE: usize = 420;
const ATTACK_HAS_STAB_DIR: usize = 428;
const ATTACK_CUT_PLANE_TYPE: usize = 424;
const ATTACK_STAB_TYPE: usize = 444;
const ATTACK_SHARP_DAMAGE: usize = 340;
const ATTACK_BLOCK_DAMAGE: usize = 348;
const ATTACK_DAMAGE: usize = 356;
const ATTACK_FORCE: usize = 364;
const ATTACK_UNBLOCKABLE: usize = 258;
const ATTACK_FLESH_UNBLOCKABLE: usize = 259;
const ATTACK_MOBILE: usize = 260;
const ATTACK_MATERIALEVENT: usize = 376;
const LICH_ATTACK_PATHS: usize = 0;
const ATTACK_THROW_ANIM_PATH: usize = 152;
const ATTACK_THROWN_ANIM_PATH: usize = 184;
const ATTACK_THROWN_COUNTER_ANIM_PATH: usize = 216;
const ATTACK_ALTERNATE: usize = 264;
const ATTACK_SPECIAL: usize = 56;
const LICH_ATTACK_HEIGHT: usize = 72;
const LICH_ATTACK_DIRECTION: usize = 76;
const LICH_ATTACK_FLAGS: usize = 80;
const ATTACK_AS_LAYER: usize = 261;
const LICH_ATTACK_HAS_CUT: usize = 86;
const LICH_ATTACK_HAS_STAB: usize = 87;
const LICH_ATTACK_CUT_TYPE: usize = 88;
const LICH_ATTACK_STAB_TYPE: usize = 92;
const LICH_ATTACK_IMPACT: usize = 96;
const LICH_ATTACK_CUT: usize = 108;
const ATTACK_CUT_PLANE: usize = 408;
const LICH_ATTACK_STAB: usize = 120;
const ATTACK_STAB_DIR: usize = 432;
const LICH_ATTACK_RANGES: usize = 132;
const ASSET_PATH: usize = 16;
const MEDIUM: u32 = 1u32;
const FRONT: u32 = 1u32;
const HEAVY: u32 = 0u32;
const TIXML_SUCCESS: u32 = 0u32;

// Attack::clear
pub(crate) unsafe extern "C" fn attack_clear(this: Ptr) {
    unsafe {
        ffi::basic_string_clear(this.add(ATTACK_UNBLOCKED_ANIM_PATH));
        ffi::basic_string_clear(this.add(ATTACK_BLOCKED_ANIM_PATH));
        *this.add(ATTACK_HEIGHT).cast::<u32>() = MEDIUM;
        *this.add(ATTACK_DIRECTION).cast::<u32>() = FRONT;
        *this.add(ATTACK_SWAP_STANCE).cast::<bool>() = false;
        *this.add(ATTACK_SWAP_STANCE_BLOCKED).cast::<bool>() = false;
        ffi::basic_string_clear(this.add(ATTACK_REACTION));
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp.create(|dst| {
                (view::Components::<3>([0.0f32, 0.0f32, 1.0f32])).store(dst);
            }))
            .store(this.add(ATTACK_IMPACT_DIR));
        }
        *this.add(ATTACK_HAS_CUT_PLANE).cast::<bool>() = false;
        *this.add(ATTACK_HAS_STAB_DIR).cast::<bool>() = false;
        *this.add(ATTACK_CUT_PLANE_TYPE).cast::<u32>() = HEAVY;
        *this.add(ATTACK_STAB_TYPE).cast::<u32>() = HEAVY;
        *this.add(ATTACK_SHARP_DAMAGE).cast::<f32>() = 0.0f32;
        *this.add(ATTACK_SHARP_DAMAGE).wrapping_add(4).cast::<f32>() = 0.0f32;
        *this.add(ATTACK_BLOCK_DAMAGE).cast::<f32>() = 0.0f32;
        *this.add(ATTACK_BLOCK_DAMAGE).wrapping_add(4).cast::<f32>() = 0.0f32;
        *this.add(ATTACK_DAMAGE).cast::<f32>() = 0.0f32;
        *this.add(ATTACK_DAMAGE).wrapping_add(4).cast::<f32>() = 0.0f32;
        *this.add(ATTACK_FORCE).cast::<f32>() = 0.0f32;
        *this.add(ATTACK_FORCE).wrapping_add(4).cast::<f32>() = 0.0f32;
        *this.add(ATTACK_UNBLOCKABLE).cast::<bool>() = false;
        *this.add(ATTACK_FLESH_UNBLOCKABLE).cast::<bool>() = false;
        *this.add(ATTACK_MOBILE).cast::<bool>() = false;
        ffi::basic_string_clear(this.add(ATTACK_MATERIALEVENT));
    }
}

// lich_xml_child
#[unsafe(export_name = "lich_xml_child")]
pub(crate) unsafe extern "C" fn lich_xml_child(e: Ptr) -> Ptr {
    unsafe { ffi::ti_xml_node_first_child_element(e) }
}

// lich_xml_next
#[unsafe(export_name = "lich_xml_next")]
pub(crate) unsafe extern "C" fn lich_xml_next(e: Ptr) -> Ptr {
    unsafe { ffi::ti_xml_node_next_sibling_element(e) }
}

// lich_xml_key
#[unsafe(export_name = "lich_xml_key")]
pub(crate) unsafe extern "C" fn lich_xml_key(e: Ptr) -> Ptr {
    unsafe { ffi::ti_xml_node_value(e) }
}

// lich_xml_text
#[unsafe(export_name = "lich_xml_text")]
pub(crate) unsafe extern "C" fn lich_xml_text(e: Ptr) -> Ptr {
    unsafe { ffi::ti_xml_element_get_text(e) }
}

// lich_xml_get
#[unsafe(export_name = "lich_xml_get")]
pub(crate) unsafe extern "C" fn lich_xml_get(e: Ptr, k: Ptr) -> Ptr {
    unsafe { ffi::ti_xml_element_attribute(e, k) }
}

// lich_xml_float
#[unsafe(export_name = "lich_xml_float")]
pub(crate) unsafe extern "C" fn lich_xml_float(e: Ptr, k: Ptr, v: Ptr) -> i32 {
    unsafe { (ffi::ti_xml_element_query_float_attribute(e, k, v) == (TIXML_SUCCESS as i32)) as i32 }
}

// lich_xml_int
#[unsafe(export_name = "lich_xml_int")]
pub(crate) unsafe extern "C" fn lich_xml_int(e: Ptr, k: Ptr, v: Ptr) -> i32 {
    unsafe { (ffi::ti_xml_element_query_int_attribute(e, k, v) == (TIXML_SUCCESS as i32)) as i32 }
}

// lich_xml_first_attr
#[unsafe(export_name = "lich_xml_first_attr")]
pub(crate) unsafe extern "C" fn lich_xml_first_attr(e: Ptr) -> Ptr {
    unsafe { ffi::ti_xml_element_first_attribute(e) }
}

// lich_xml_next_attr
#[unsafe(export_name = "lich_xml_next_attr")]
pub(crate) unsafe extern "C" fn lich_xml_next_attr(a: Ptr) -> Ptr {
    unsafe { ffi::ti_xml_attribute_next(a) }
}

// lich_xml_attr_key
#[unsafe(export_name = "lich_xml_attr_key")]
pub(crate) unsafe extern "C" fn lich_xml_attr_key(a: Ptr) -> Ptr {
    unsafe { ffi::ti_xml_attribute_name(a) }
}

// lich_xml_attr_val
#[unsafe(export_name = "lich_xml_attr_val")]
pub(crate) unsafe extern "C" fn lich_xml_attr_val(a: Ptr) -> Ptr {
    unsafe { ffi::ti_xml_attribute_value(a) }
}

// lich_xml_attack_test
#[unsafe(export_name = "lich_xml_attack_test")]
pub(crate) unsafe extern "C" fn lich_xml_attack_test(text: Ptr, out_value: Ptr) -> bool {
    unsafe {
        let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_storage.create(|dst| {
            ffi::init_ti_xml_document(dst);
        });
        ffi::ti_xml_document_parse(doc, text);
        if ffi::ti_xml_document_root_element(doc).is_null() {
            return false;
        }
        ffi::lich_attack(ffi::ti_xml_document_root_element(doc), out_value);
        {
            let range1: Ptr = out_value.add(LICH_ATTACK_PATHS);
            let mut begin1: Ptr = range1;
            let end1: Ptr = range1.wrapping_offset((9i64 as isize) * 8);
            while begin1 != end1 {
                {
                    let path: Ptr = begin1;
                    {
                        *path.cast::<Ptr>() = NULL;
                    }
                }
                begin1 = begin1.wrapping_offset((1i32 as isize) * 8);
            }
        }
        true
    }
}

// Attack::Load
pub(crate) unsafe extern "C" fn attack_load(this: Ptr, path: Ptr, _load_flags: u32) -> i32 {
    unsafe {
        let doc_storage = std::pin::pin!(Storage::<160>::new(Some(ffi::drop_ti_xml_document)));
        let doc = doc_storage.create(|dst| {
            ffi::init_ti_xml_document(dst);
        });
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            !(ffi::load_xml_retryable(
                doc,
                path,
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"Attack"));
                }),
            )) || ffi::ti_xml_document_root_element(doc).is_null()
        } {
            return 2i32;
        }
        ffi::attack_clear(this);
        let a_storage = std::pin::pin!(Storage::<168>::new(None));
        let a = a_storage.create(|dst| {
            zero_bytes(dst, 168);
        });
        ffi::lich_attack(ffi::ti_xml_document_root_element(doc), a);
        let fields_storage = std::pin::pin!(Storage::<72>::new(None));
        let fields = fields_storage.create(|dst| {
            {
                zero_bytes(dst, 72);
                *dst.add(0).cast::<Ptr>() = this.add(ATTACK_UNBLOCKED_ANIM_PATH);
                *dst.add(8).cast::<Ptr>() = this.add(ATTACK_BLOCKED_ANIM_PATH);
                *dst.add(16).cast::<Ptr>() = this.add(ATTACK_THROW_ANIM_PATH);
                *dst.add(24).cast::<Ptr>() = this.add(ATTACK_THROWN_ANIM_PATH);
                *dst.add(32).cast::<Ptr>() = this.add(ATTACK_THROWN_COUNTER_ANIM_PATH);
                *dst.add(40).cast::<Ptr>() = this.add(ATTACK_ALTERNATE);
                *dst.add(48).cast::<Ptr>() = this.add(ATTACK_SPECIAL);
                *dst.add(56).cast::<Ptr>() = this.add(ATTACK_REACTION);
                *dst.add(64).cast::<Ptr>() = this.add(ATTACK_MATERIALEVENT);
            };
        });
        {
            let mut i: i32 = 0i32;
            while i < 9i32 {
                {
                    if !(*(array_element::<8>(a.add(LICH_ATTACK_PATHS), i as isize)).cast::<Ptr>())
                        .is_null()
                    {
                        ffi::basic_string_assign(
                            *(array_element::<8>(fields, i as isize)).cast::<Ptr>(),
                            *(array_element::<8>(a.add(LICH_ATTACK_PATHS), i as isize))
                                .cast::<Ptr>(),
                        );
                    }
                }
                i = i.wrapping_add(1i32);
            }
        }
        *this.add(ATTACK_HEIGHT).cast::<u32>() = *a.add(LICH_ATTACK_HEIGHT).cast::<i32>() as u32;
        *this.add(ATTACK_DIRECTION).cast::<u32>() =
            *a.add(LICH_ATTACK_DIRECTION).cast::<i32>() as u32;
        *this.add(ATTACK_SWAP_STANCE).cast::<bool>() = *a.add(LICH_ATTACK_FLAGS).cast::<bool>();
        *this.add(ATTACK_SWAP_STANCE_BLOCKED).cast::<bool>() =
            *a.add(LICH_ATTACK_FLAGS).wrapping_add(1).cast::<bool>();
        *this.add(ATTACK_UNBLOCKABLE).cast::<bool>() =
            *a.add(LICH_ATTACK_FLAGS).wrapping_add(2).cast::<bool>();
        *this.add(ATTACK_FLESH_UNBLOCKABLE).cast::<bool>() =
            *a.add(LICH_ATTACK_FLAGS).wrapping_add(3).cast::<bool>();
        *this.add(ATTACK_MOBILE).cast::<bool>() =
            *a.add(LICH_ATTACK_FLAGS).wrapping_add(4).cast::<bool>();
        *this.add(ATTACK_AS_LAYER).cast::<bool>() =
            *a.add(LICH_ATTACK_FLAGS).wrapping_add(5).cast::<bool>();
        *this.add(ATTACK_HAS_CUT_PLANE).cast::<bool>() = *a.add(LICH_ATTACK_HAS_CUT).cast::<bool>();
        *this.add(ATTACK_HAS_STAB_DIR).cast::<bool>() = *a.add(LICH_ATTACK_HAS_STAB).cast::<bool>();
        *this.add(ATTACK_CUT_PLANE_TYPE).cast::<u32>() =
            *a.add(LICH_ATTACK_CUT_TYPE).cast::<i32>() as u32;
        *this.add(ATTACK_STAB_TYPE).cast::<u32>() =
            *a.add(LICH_ATTACK_STAB_TYPE).cast::<i32>() as u32;
        {
            let mut i_2: i32 = 0i32;
            while i_2 < 3i32 {
                {
                    *(this
                        .add(ATTACK_IMPACT_DIR)
                        .wrapping_offset((i_2 as isize).wrapping_mul(4)))
                    .cast::<f32>() = *(array_element::<4>(a.add(LICH_ATTACK_IMPACT), i_2 as isize))
                        .cast::<f32>();
                    *(this
                        .add(ATTACK_CUT_PLANE)
                        .wrapping_offset((i_2 as isize).wrapping_mul(4)))
                    .cast::<f32>() =
                        *(array_element::<4>(a.add(LICH_ATTACK_CUT), i_2 as isize)).cast::<f32>();
                    *(this
                        .add(ATTACK_STAB_DIR)
                        .wrapping_offset((i_2 as isize).wrapping_mul(4)))
                    .cast::<f32>() =
                        *(array_element::<4>(a.add(LICH_ATTACK_STAB), i_2 as isize)).cast::<f32>();
                }
                i_2 = i_2.wrapping_add(1i32);
            }
        }
        {
            let mut i_3: i32 = 0i32;
            while i_3 < 2i32 {
                {
                    *(array_element::<4>(this.add(ATTACK_BLOCK_DAMAGE), i_3 as isize))
                        .cast::<f32>() =
                        *(array_element::<4>(a.add(LICH_ATTACK_RANGES), i_3 as isize))
                            .cast::<f32>();
                    *(array_element::<4>(this.add(ATTACK_SHARP_DAMAGE), i_3 as isize))
                        .cast::<f32>() = *(array_element::<4>(
                        a.add(LICH_ATTACK_RANGES).wrapping_add(8),
                        i_3 as isize,
                    ))
                    .cast::<f32>();
                    *(array_element::<4>(this.add(ATTACK_DAMAGE), i_3 as isize)).cast::<f32>() =
                        *(array_element::<4>(
                            a.add(LICH_ATTACK_RANGES).wrapping_add(16),
                            i_3 as isize,
                        ))
                        .cast::<f32>();
                    *(array_element::<4>(this.add(ATTACK_FORCE), i_3 as isize)).cast::<f32>() =
                        *(array_element::<4>(
                            a.add(LICH_ATTACK_RANGES).wrapping_add(24),
                            i_3 as isize,
                        ))
                        .cast::<f32>();
                }
                i_3 = i_3.wrapping_add(1i32);
            }
        }
        0i32
    }
}

// Attack::GetLoadErrorString
pub(crate) unsafe extern "C" fn attack_get_load_error_string(_this: Ptr) -> Ptr {
    c_text(c"")
}

// Attack::Unload
pub(crate) unsafe extern "C" fn attack_unload(_this: Ptr) {
    {}
}

// Attack::Reload
pub(crate) unsafe extern "C" fn attack_reload(this: Ptr) {
    unsafe {
        ffi::attack_load(this, this.add(ASSET_PATH), 0i32 as u32);
    }
}

// Attack::ReportLoad
pub(crate) unsafe extern "C" fn attack_report_load(_this: Ptr) {
    {}
}

// Attack::ReturnPaths
pub(crate) unsafe extern "C" fn attack_return_paths(this: Ptr, path_set: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            tmp_2.create(|dst| {
                ffi::set_insert(
                    dst,
                    path_set,
                    tmp.create(|dst| {
                        ffi::std_add(dst, c_text(c"attack "), this.add(ASSET_PATH));
                    }),
                );
            });
        }
        if !(view::characters(this.add(ATTACK_UNBLOCKED_ANIM_PATH)).is_empty()) {
            {
                let tmp_3 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                ffi::asset_info_return_paths(
                    ffi::asset_ref_get(tmp_3.create(|dst| {
                        ffi::return_animation_asset_ref(dst, this.add(ATTACK_UNBLOCKED_ANIM_PATH));
                    })),
                    path_set,
                );
            }
        }
        if !(view::characters(this.add(ATTACK_BLOCKED_ANIM_PATH)).is_empty()) {
            {
                let tmp_4 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                ffi::asset_info_return_paths(
                    ffi::asset_ref_get(tmp_4.create(|dst| {
                        ffi::return_animation_asset_ref(dst, this.add(ATTACK_BLOCKED_ANIM_PATH));
                    })),
                    path_set,
                );
            }
        }
        if !(view::characters(this.add(ATTACK_THROW_ANIM_PATH)).is_empty()) {
            {
                let tmp_5 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                ffi::asset_info_return_paths(
                    ffi::asset_ref_get(tmp_5.create(|dst| {
                        ffi::return_animation_asset_ref(dst, this.add(ATTACK_THROW_ANIM_PATH));
                    })),
                    path_set,
                );
            }
        }
        if !(view::characters(this.add(ATTACK_THROWN_ANIM_PATH)).is_empty()) {
            {
                let tmp_6 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                ffi::asset_info_return_paths(
                    ffi::asset_ref_get(tmp_6.create(|dst| {
                        ffi::return_animation_asset_ref(dst, this.add(ATTACK_THROWN_ANIM_PATH));
                    })),
                    path_set,
                );
            }
        }
        if !(view::characters(this.add(ATTACK_THROWN_COUNTER_ANIM_PATH)).is_empty()) {
            {
                let tmp_7 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
                ffi::asset_info_return_paths(
                    ffi::asset_ref_get(tmp_7.create(|dst| {
                        ffi::return_animation_asset_ref(
                            dst,
                            this.add(ATTACK_THROWN_COUNTER_ANIM_PATH),
                        );
                    })),
                    path_set,
                );
            }
        }
        if !(view::characters(this.add(ATTACK_REACTION)).is_empty()) {
            {
                let tmp_8 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
                ffi::reaction_return_paths(
                    ffi::asset_ref_get_2(tmp_8.create(|dst| {
                        ffi::asset_manager_load_sync(
                            dst,
                            ffi::engine_get_asset_manager(ffi::engine_instance()),
                            this.add(ATTACK_REACTION),
                        );
                    })),
                    path_set,
                );
            }
        }
    }
}

// Attack::NewLoader
pub(crate) unsafe extern "C" fn attack_new_loader(_this: Ptr) -> Ptr {
    unsafe { crate::asset::assetloaderbase::attacks() }
}

crate::asset::lifetime::asset!(
    "6Attack", "9AssetInfo", 448;
    super::attack_report_load, super::attack_new_loader, crate::asset::assetbase::loaded, crate::asset::assetbase::loaded, super::attack_return_paths;
    members {
        56 => crate::view::nodes::Text,
        88 => crate::view::nodes::Text,
        120 => crate::view::nodes::Text,
        152 => crate::view::nodes::Text,
        184 => crate::view::nodes::Text,
        216 => crate::view::nodes::Text,
        264 => crate::view::nodes::Text,
        296 => crate::view::nodes::Text,
        376 => crate::view::nodes::Text,
    }
);
