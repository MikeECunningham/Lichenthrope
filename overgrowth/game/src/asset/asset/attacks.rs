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
use crate::{Ptr, Storage, c_text, view};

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
const ATTACK_THROW_ANIM_PATH: usize = 152;
const ATTACK_THROWN_ANIM_PATH: usize = 184;
const ATTACK_THROWN_COUNTER_ANIM_PATH: usize = 216;
const ATTACK_ALTERNATE: usize = 264;
const ATTACK_SPECIAL: usize = 56;
const ATTACK_AS_LAYER: usize = 261;
const ATTACK_CUT_PLANE: usize = 408;
const ATTACK_STAB_DIR: usize = 432;
const ASSET_PATH: usize = 16;
const MEDIUM: u32 = 1u32;
const FRONT: u32 = 1u32;
const HEAVY: u32 = 0u32;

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
        this.add(ATTACK_IMPACT_DIR).cast::<[f32;3]>().write([0.,0.,1.]);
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

// Attack::Load
pub(crate) unsafe extern "C" fn attack_load(this: Ptr, path: Ptr, _load_flags: u32) -> i32 {
    // SAFETY: this is a constructed Attack. Its string fields own their
    // contents and all paths are copied before the document is released.
    unsafe {
        super::reader::asset(path, c"Attack", |root| {
            ffi::attack_clear(this);
            let data = crate::assets::attack(root);
            for (offset, path) in [
                ATTACK_UNBLOCKED_ANIM_PATH,
                ATTACK_BLOCKED_ANIM_PATH,
                ATTACK_THROW_ANIM_PATH,
                ATTACK_THROWN_ANIM_PATH,
                ATTACK_THROWN_COUNTER_ANIM_PATH,
                ATTACK_ALTERNATE,
                ATTACK_SPECIAL,
                ATTACK_REACTION,
                ATTACK_MATERIALEVENT,
            ]
            .into_iter()
            .zip(data.paths)
            {
                if let Some(path) = path {
                    ffi::basic_string_assign(this.add(offset), path.as_ptr().cast_mut().cast());
                }
            }
            this.add(ATTACK_HEIGHT).cast::<i32>().write(data.height);
            this.add(ATTACK_DIRECTION)
                .cast::<i32>()
                .write(data.direction);
            this.add(ATTACK_SWAP_STANCE)
                .cast::<[bool; 6]>()
                .write(data.flags);
            this.add(ATTACK_HAS_CUT_PLANE)
                .cast::<bool>()
                .write(data.has_cut);
            this.add(ATTACK_HAS_STAB_DIR)
                .cast::<bool>()
                .write(data.has_stab);
            this.add(ATTACK_CUT_PLANE_TYPE)
                .cast::<i32>()
                .write(data.cut_type);
            this.add(ATTACK_STAB_TYPE)
                .cast::<i32>()
                .write(data.stab_type);
            this.add(ATTACK_IMPACT_DIR)
                .cast::<[f32; 3]>()
                .write(data.impact);
            this.add(ATTACK_CUT_PLANE)
                .cast::<[f32; 3]>()
                .write(data.cut);
            this.add(ATTACK_STAB_DIR)
                .cast::<[f32; 3]>()
                .write(data.stab);
            for (offset, range) in [
                ATTACK_BLOCK_DAMAGE,
                ATTACK_SHARP_DAMAGE,
                ATTACK_DAMAGE,
                ATTACK_FORCE,
            ]
            .into_iter()
            .zip(data.ranges)
            {
                this.add(offset).cast::<[f32; 2]>().write(range);
            }
            0
        })
        .unwrap_or(2)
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
    "6Attack", crate::asset::assetinfobase::INFO, 448;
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
