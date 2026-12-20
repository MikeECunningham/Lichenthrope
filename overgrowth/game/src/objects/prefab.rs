//! Objects/prefab from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: prefab.cpp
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
#[path = "bindings/prefab.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text, view};

const PREFAB_PREFAB_LOCKED: usize = 674;
const GROUP_CHILDREN: usize = 648;
const PREFAB_PREFAB_PATH: usize = 676;
const PREFAB_ORIGINAL_SCALE: usize = 4784;
const VEC3_ENTRIES: usize = 0;
const ENTITY_DESCRIPTION_FIELD_DATA: usize = 8;
const OBJECT_BOX_COLOR: usize = 48;
const OBJECT_SCALE: usize = 544;
const EDF_PREFAB_LOCKED: u32 = 32u32;
const EDF_PREFAB_PATH: u32 = 33u32;
const EDF_ORIGINAL_SCALE: u32 = 34u32;
const PREFAB: u32 = 43u32;

// Prefab::Prefab
pub(crate) unsafe extern "C" fn initialize_prefab_prefab(this: Ptr) {
    unsafe {
        *this.add(PREFAB_PREFAB_LOCKED).cast::<bool>() = true;
    }
}

// Prefab::Initialize
pub(crate) unsafe extern "C" fn prefab_initialize(_this: Ptr) -> bool {
    true
}

// Prefab::GetDisplayName
pub(crate) unsafe extern "C" fn prefab_get_display_name(this: Ptr, buf: Ptr, buf_size: i32) {
    unsafe {
        if {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            view::characters(tmp.create(|dst| {
                ffi::object_get_name(dst, this);
            }))
            .is_empty()
        } {
            ffi::format_string(
                buf,
                buf_size,
                c_text(c"%d, Prefab with %d children"),
                ffi::object_get_id(this),
                view::elements::<48>(this.add(GROUP_CHILDREN)).len(),
            );
        } else {
            {
                let tmp_2 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                ffi::format_string_2(
                    buf,
                    buf_size,
                    c_text(c"%s, Prefab with %d children"),
                    view::characters(tmp_2.create(|dst| {
                        ffi::object_get_name(dst, this);
                    }))
                    .first,
                    view::elements::<48>(this.add(GROUP_CHILDREN)).len(),
                );
            }
        }
    }
}

// Prefab::SetFromDesc
pub(crate) unsafe extern "C" fn prefab_set_from_desc(this: Ptr, desc: Ptr) -> bool {
    unsafe {
        let ret: bool = ffi::group_set_from_desc(this, desc);
        if ret {
            let l_prefab_locked: Ptr = ffi::entity_description_get_field(desc, EDF_PREFAB_LOCKED);
            if !l_prefab_locked.is_null() {
                ffi::entity_description_field_read_bool(
                    l_prefab_locked,
                    this.add(PREFAB_PREFAB_LOCKED),
                );
            }
            let l_prefab_path: Ptr = ffi::entity_description_get_field(desc, EDF_PREFAB_PATH);
            if !l_prefab_path.is_null() {
                ffi::entity_description_field_read_path(
                    l_prefab_path,
                    this.add(PREFAB_PREFAB_PATH),
                );
            }
            let l_original_scale: Ptr = ffi::entity_description_get_field(desc, EDF_ORIGINAL_SCALE);
            if !l_original_scale.is_null() {
                ffi::memread(
                    this.add(PREFAB_ORIGINAL_SCALE).add(VEC3_ENTRIES),
                    4u64,
                    3i32 as u64,
                    l_original_scale.add(ENTITY_DESCRIPTION_FIELD_DATA),
                );
            }
            ffi::group_init_rel_mats(this);
        }
        ret
    }
}

// Prefab::GetDesc
pub(crate) unsafe extern "C" fn prefab_get_desc(this: Ptr, desc: Ptr) {
    unsafe {
        ffi::group_get_desc(this, desc);
        ffi::entity_description_add_bool(desc, EDF_PREFAB_LOCKED, this.add(PREFAB_PREFAB_LOCKED));
        ffi::entity_description_add_path(desc, EDF_PREFAB_PATH, this.add(PREFAB_PREFAB_PATH));
        ffi::entity_description_add_vec3(desc, EDF_ORIGINAL_SCALE, this.add(PREFAB_ORIGINAL_SCALE));
    }
}

// Prefab::InfrequentUpdate
pub(crate) unsafe extern "C" fn prefab_infrequent_update(this: Ptr) {
    unsafe {
        ffi::object_infrequent_update(this);
        if *this.add(PREFAB_PREFAB_LOCKED).cast::<bool>() {
            {
                let tmp = std::pin::pin!(Storage::<16>::new(None));
                view::Components::<4>::load(tmp.create(|dst| {
                    (view::Components::<4>([
                        (22_f32 / 255.0f32),
                        (183_f32 / 255.0f32),
                        (204_f32 / 255.0f32),
                        1.0f32,
                    ]))
                    .store(dst);
                }))
                .store(this.add(OBJECT_BOX_COLOR));
            }
        } else {
            {
                let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
                view::Components::<4>::load(tmp_2.create(|dst| {
                    (view::Components::<4>([
                        (53_f32 / 255.0f32),
                        (253_f32 / 255.0f32),
                        (104_f32 / 255.0f32),
                        1.0f32,
                    ]))
                    .store(dst);
                }))
                .store(this.add(OBJECT_BOX_COLOR));
            }
        }
    }
}

// Prefab::InitShape
pub(crate) unsafe extern "C" fn prefab_init_shape(this: Ptr) {
    unsafe {
        ffi::group_init_shape(this);
        view::Components::<3>::load(this.add(OBJECT_SCALE)).store(this.add(PREFAB_ORIGINAL_SCALE));
    }
}

// Prefab::LockedChildren
pub(crate) unsafe extern "C" fn prefab_locked_children(this: Ptr) -> bool {
    unsafe { *this.add(PREFAB_PREFAB_LOCKED).cast::<bool>() || ffi::object_locked_children(this) }
}

// Prefab::GetSanity
pub(crate) unsafe extern "C" fn prefab_get_sanity(this: Ptr) -> crate::dispatch::values::Sanity {
    let mut state = unsafe { ffi::group_get_sanity(this) };
    state.entity_type = PREFAB;
    state
}

pub(in crate::objects) mod lifetime;
