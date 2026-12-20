//! Asset/Asset/soundgroup from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: soundgroup.cpp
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
#[path = "bindings/soundgroup.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text, view};

const SOUND_GROUP_SUB_ERROR: usize = 104;
const ASSET_PATH: usize = 16;
const SOUND_GROUP_SOUND_GROUP_INFO: usize = 56;
const SOUND_GROUP_HISTORY_SIZE: usize = 100;
const SOUND_GROUP_HISTORY: usize = 72;
const SOUND_GROUP_HISTORY_INDEX: usize = 96;

// SoundGroup::SoundGroup
pub(crate) unsafe extern "C" fn initialize_sound_group_sound_group(
    this: Ptr,
    _owner: Ptr,
    _asset_id: u32,
) {
    unsafe {
        *this.add(SOUND_GROUP_SUB_ERROR).cast::<i32>() = 0i32;
    }
}

// SoundGroup::Reload
pub(crate) unsafe extern "C" fn sound_group_reload(this: Ptr) {
    unsafe {
        ffi::sound_group_load(this, this.add(ASSET_PATH), 0i32 as u32);
    }
}

// SoundGroup::Load
pub(crate) unsafe extern "C" fn sound_group_load(this: Ptr, path: Ptr, _load_flags: u32) -> i32 {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
            ffi::asset_ref_assign(
                this.add(SOUND_GROUP_SOUND_GROUP_INFO),
                tmp.create(|dst| {
                    ffi::asset_manager_load_sync(
                        dst,
                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                        path,
                    );
                }),
            );
        }
        *this.add(SOUND_GROUP_HISTORY_SIZE).cast::<i32>() = ((ffi::sound_group_info_get_num_variants(
            ffi::asset_ref_get(this.add(SOUND_GROUP_SOUND_GROUP_INFO)),
        ) as f32)
            / 2.0f32) as i32;
        ffi::vector_clear(this.add(SOUND_GROUP_HISTORY));
        {
            let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
            ffi::vector_resize(
                this.add(SOUND_GROUP_HISTORY),
                *this.add(SOUND_GROUP_HISTORY_SIZE).cast::<i32>() as u64,
                tmp_2.put(1i32.wrapping_neg()),
            );
        }
        *this.add(SOUND_GROUP_HISTORY_INDEX).cast::<i32>() = 0i32;
        0i32
    }
}

// SoundGroup::GetLoadErrorString
pub(crate) unsafe extern "C" fn sound_group_get_load_error_string(this: Ptr) -> Ptr {
    unsafe {
        {
            match *this.add(SOUND_GROUP_SUB_ERROR).cast::<i32>() {
                0i32 => c_text(c""),
                _ => c_text(c"Undefined Errors"),
            }
        }
    }
}

// SoundGroup::Unload
pub(crate) unsafe extern "C" fn sound_group_unload(_this: Ptr) {
    {}
}

// SoundGroup::GetSoundPath
pub(crate) unsafe extern "C" fn sound_group_get_sound_path(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let mut bad_choice: bool = true;
        let mut choice: i32 = 0i32;
        while bad_choice {
            choice = crate::random::draw().wrapping_rem(ffi::sound_group_info_get_num_variants(
                ffi::asset_ref_get(this.add(SOUND_GROUP_SOUND_GROUP_INFO)),
            ));
            bad_choice = false;
            {
                let mut i: i32 = 0i32;
                'cycle_2: while i < *this.add(SOUND_GROUP_HISTORY_SIZE).cast::<i32>() {
                    {
                        if choice
                            == *(view::elements::<4>(this.add(SOUND_GROUP_HISTORY)).get(i as u64))
                                .cast::<i32>()
                        {
                            bad_choice = true;
                            break 'cycle_2;
                        }
                    }
                    i = i.wrapping_add(1i32);
                }
            }
        }
        if *this.add(SOUND_GROUP_HISTORY_SIZE).cast::<i32>() != 0i32 {
            *(view::elements::<4>(this.add(SOUND_GROUP_HISTORY)).get(
                ({
                    let place = this.add(SOUND_GROUP_HISTORY_INDEX);
                    let previous = *place.cast::<i32>();
                    *place.cast::<i32>() = (*place.cast::<i32>()).wrapping_add(1i32);
                    previous
                } as u64),
            ))
            .cast::<i32>() = choice;
            *this.add(SOUND_GROUP_HISTORY_INDEX).cast::<i32>() =
                (*this.add(SOUND_GROUP_HISTORY_INDEX).cast::<i32>())
                    .wrapping_rem(*this.add(SOUND_GROUP_HISTORY_SIZE).cast::<i32>());
        }
        ffi::sound_group_info_get_sound_path(
            output,
            ffi::asset_ref_get(this.add(SOUND_GROUP_SOUND_GROUP_INFO)),
            choice,
        );
        output
    }
}

// SoundGroup::GetPath
#[unsafe(export_name = "_ZNK10SoundGroup7GetPathB5cxx11Ev")]
pub(crate) unsafe extern "C" fn sound_group_get_path(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string(output, this.add(ASSET_PATH));
        output
    }
}

// SoundGroup::GetNumVariants
#[unsafe(export_name = "_ZNK10SoundGroup14GetNumVariantsEv")]
pub(crate) unsafe extern "C" fn sound_group_get_num_variants(this: Ptr) -> i32 {
    unsafe {
        ffi::sound_group_info_get_num_variants(ffi::asset_ref_get(
            this.add(SOUND_GROUP_SOUND_GROUP_INFO),
        ))
    }
}

// SoundGroup::GetVolume
#[unsafe(export_name = "_ZNK10SoundGroup9GetVolumeEv")]
pub(crate) unsafe extern "C" fn sound_group_get_volume(this: Ptr) -> f32 {
    unsafe {
        ffi::sound_group_info_get_volume(ffi::asset_ref_get(this.add(SOUND_GROUP_SOUND_GROUP_INFO)))
    }
}

// SoundGroup::GetDelay
#[unsafe(export_name = "_ZNK10SoundGroup8GetDelayEv")]
pub(crate) unsafe extern "C" fn sound_group_get_delay(this: Ptr) -> f32 {
    unsafe {
        ffi::sound_group_info_get_delay(ffi::asset_ref_get(this.add(SOUND_GROUP_SOUND_GROUP_INFO)))
    }
}

// SoundGroup::GetMaxDistance
#[unsafe(export_name = "_ZNK10SoundGroup14GetMaxDistanceEv")]
pub(crate) unsafe extern "C" fn sound_group_get_max_distance(this: Ptr) -> f32 {
    unsafe {
        ffi::sound_group_info_get_max_distance(ffi::asset_ref_get(
            this.add(SOUND_GROUP_SOUND_GROUP_INFO),
        ))
    }
}

// SoundGroup::NewLoader
pub(crate) unsafe extern "C" fn sound_group_new_loader(_this: Ptr) -> Ptr {
    unsafe { crate::asset::assetloaderbase::soundgroup() }
}

crate::asset::lifetime::asset!(
    "10SoundGroup", "5Asset", 112;
    crate::asset::assetbase::loaded, super::sound_group_new_loader;
    members {
        56 => crate::asset::assetref::SoundGroupInfo,
        72 => crate::view::nodes::Array<4>,
    }
    initialize super::initialize_sound_group_sound_group;
);
