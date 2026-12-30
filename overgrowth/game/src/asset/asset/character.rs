//! Asset/Asset/character from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: character.cpp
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
#[path = "bindings/character.rs"]
mod ffi;
use crate::{Ptr, Storage, array_element, c_text, view};

const ASSET_PATH: usize = 16;
const CHARACTER_OBJ_PATH: usize = 152;
const CHARACTER_SKELETON_PATH: usize = 184;
const CHARACTER_ANIM_PATHS: usize = 296;
const CHARACTER_ATTACK_PATHS: usize = 344;
const CHARACTER_FUR_PATH: usize = 392;
const CHARACTER_MORPH_PATH: usize = 424;
const CHARACTER_MORPH_INFO: usize = 248;
const CHARACTER_TEAM: usize = 456;
const CHARACTER_CHANNELS: usize = 568;
const CHARACTER_TAGS: usize = 104;
const CHARACTER_VOICE_PATH: usize = 536;
const CHARACTER_CLOTHING_PATH: usize = 216;
const CHARACTER_SOUND_MOD: usize = 504;
const MORPH_INFO_LABEL: usize = 0;
const MORPH_INFO_NUM_STEPS: usize = 32;
const CHARACTER_MORPH_META: usize = 272;
const MORPH_META_INFO_LABEL: usize = 0;
const MORPH_META_INFO_START: usize = 32;
const MORPH_META_INFO_END: usize = 44;
const CHARACTER_VIS2MORPH: usize = 56;
const CHARACTER_MODEL_SCALE: usize = 704;
const CHARACTER_DEFAULT_SCALE: usize = 700;
const CHARACTER_VOICE_PITCH: usize = 696;
const OBJECT_FILE_MODEL_NAME: usize = 56;
const PAIR_SECOND: usize = 32;
// Character::Reload
pub(crate) unsafe extern "C" fn character_reload(this: Ptr) {
    unsafe {
        ffi::character_load(this, this.add(ASSET_PATH), 0i32 as u32);
    }
}

// Character::ReportLoad
pub(crate) unsafe extern "C" fn character_report_load(_this: Ptr) {
    {}
}

// Character::Load
pub(crate) unsafe extern "C" fn character_load(this: Ptr, path: Ptr, _load_flags: u32) -> i32 {
    unsafe {
        super::reader::asset(path, c"Character", |root| {
            ffi::basic_string_clear(this.add(CHARACTER_OBJ_PATH));
            ffi::basic_string_clear(this.add(CHARACTER_SKELETON_PATH));
            ffi::map_clear(this.add(CHARACTER_ANIM_PATHS));
            ffi::map_clear(this.add(CHARACTER_ATTACK_PATHS));
            ffi::basic_string_clear(this.add(CHARACTER_FUR_PATH));
            ffi::basic_string_clear(this.add(CHARACTER_MORPH_PATH));
            ffi::vector_clear(this.add(CHARACTER_MORPH_INFO));
            ffi::set_clear(this.add(CHARACTER_TEAM));

            let scales = crate::assets::character(root, |field| assign_field(this, field));
            this.add(CHARACTER_MODEL_SCALE)
                .cast::<f32>()
                .write(scales[0]);
            this.add(CHARACTER_DEFAULT_SCALE)
                .cast::<f32>()
                .write(scales[1]);
            this.add(CHARACTER_VOICE_PITCH)
                .cast::<f32>()
                .write(scales[2]);
            0
        })
        .unwrap_or(2)
    }
}

// The XML reader cannot emit an anchor without its two vectors or a map
// entry without a key. Only the final writes use the engine's asset layout.
unsafe fn assign_field(c: Ptr, field: crate::assets::CharacterField<'_>) {
    use crate::assets::CharacterField::*;
    use crate::view::records::geometry::{MORPH_RANGES, MORPHS};
    use std::ffi::CStr;
    let chars = |s: &CStr| s.as_ptr().cast_mut().cast::<u8>();
    unsafe {
        let set = |offset, value| {
            ffi::basic_string_assign(c.add(offset), chars(value));
        };
        let map = |offset, key, value| {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let key = tmp.create(|dst| ffi::init_basic_string(dst, chars(key)));
            ffi::basic_string_assign(ffi::map_at(c.add(offset), key), chars(value));
        };
        match field {
            Model(v) => set(CHARACTER_OBJ_PATH, v),
            Skeleton(v) => set(CHARACTER_SKELETON_PATH, v),
            Fur(v) => set(CHARACTER_FUR_PATH, v),
            Morph(v) => set(CHARACTER_MORPH_PATH, v),
            Channel(i, v) => set(CHARACTER_CHANNELS + [0, 32, 64, 96][i], v),
            Animation(k, v) => map(CHARACTER_ANIM_PATHS, k, v),
            Attack(k, v) => map(CHARACTER_ATTACK_PATHS, k, v),
            Tag(k, v) => map(CHARACTER_TAGS, k, v),
            Viseme(k, v) => map(CHARACTER_VIS2MORPH, k, v),
            Voice(v) => set(CHARACTER_VOICE_PATH, v),
            Clothing(v) => set(CHARACTER_CLOTHING_PATH, v),
            Sound(v) => set(CHARACTER_SOUND_MOD, v),
            Team(v) => {
                let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
                let value = tmp.create(|dst| ffi::init_basic_string(dst, chars(v)));
                let mut result = std::mem::MaybeUninit::<[usize; 2]>::uninit();
                ffi::set_insert(result.as_mut_ptr().cast(), c.add(CHARACTER_TEAM), value);
            }
            Shape(label, steps) => {
                let owner = c.add(CHARACTER_MORPH_INFO);
                MORPHS.emplace(owner);
                let dst = view::elements::<40>(owner).back();
                ffi::basic_string_assign(dst.add(MORPH_INFO_LABEL), chars(label));
                dst.add(MORPH_INFO_NUM_STEPS).cast::<i32>().write(steps);
            }
            Anchor(label, start, end) => {
                let owner = c.add(CHARACTER_MORPH_META);
                MORPH_RANGES.emplace(owner);
                let dst = view::elements::<56>(owner).back();
                ffi::basic_string_assign(dst.add(MORPH_META_INFO_LABEL), chars(label));
                dst.add(MORPH_META_INFO_START)
                    .cast::<[f32; 3]>()
                    .write(start);
                dst.add(MORPH_META_INFO_END).cast::<[f32; 3]>().write(end);
            }
        }
    }
}

// Character::GetLoadErrorString
pub(crate) unsafe extern "C" fn character_get_load_error_string(_this: Ptr) -> Ptr {
    c_text(c"")
}

// Character::Unload
pub(crate) unsafe extern "C" fn character_unload(_this: Ptr) {
    {}
}

// Character::GetAnimPath
pub(crate) unsafe extern "C" fn character_get_anim_path(this: Ptr, action: Ptr) -> Ptr {
    unsafe { ffi::map_at_2(this.add(CHARACTER_ANIM_PATHS), action) }
}

// Character::GetTag
pub(crate) unsafe extern "C" fn character_get_tag(this: Ptr, action: Ptr) -> Ptr {
    unsafe { ffi::map_at_2(this.add(CHARACTER_TAGS), action) }
}

// Character::GetObjPath
pub(crate) unsafe extern "C" fn character_get_obj_path(this: Ptr) -> Ptr {
    unsafe { this.add(CHARACTER_OBJ_PATH) }
}

// Character::GetClothingPath
pub(crate) unsafe extern "C" fn character_get_clothing_path(this: Ptr) -> Ptr {
    unsafe { this.add(CHARACTER_CLOTHING_PATH) }
}

// Character::GetSkeletonPath
pub(crate) unsafe extern "C" fn character_get_skeleton_path(this: Ptr) -> Ptr {
    unsafe { this.add(CHARACTER_SKELETON_PATH) }
}

// Character::GetAttackPath
pub(crate) unsafe extern "C" fn character_get_attack_path(this: Ptr, action: Ptr) -> Ptr {
    unsafe { ffi::map_at_2(this.add(CHARACTER_ATTACK_PATHS), action) }
}

// Character::GetTeamSet
pub(crate) unsafe extern "C" fn character_get_team_set(this: Ptr) -> Ptr {
    unsafe { this.add(CHARACTER_TEAM) }
}

// Character::GetSoundMod
pub(crate) unsafe extern "C" fn character_get_sound_mod(this: Ptr) -> Ptr {
    unsafe { this.add(CHARACTER_SOUND_MOD) }
}

// Character::GetMorphs
pub(crate) unsafe extern "C" fn character_get_morphs(this: Ptr) -> Ptr {
    unsafe { this.add(CHARACTER_MORPH_INFO) }
}

// Character::GetVisemeMorphs
pub(crate) unsafe extern "C" fn character_get_viseme_morphs(this: Ptr) -> Ptr {
    unsafe { this.add(CHARACTER_VIS2MORPH) }
}

// Character::GetVoicePath
pub(crate) unsafe extern "C" fn character_get_voice_path(this: Ptr) -> Ptr {
    unsafe { this.add(CHARACTER_VOICE_PATH) }
}

// Character::GetVoicePitch
pub(crate) unsafe extern "C" fn character_get_voice_pitch(this: Ptr) -> Ptr {
    unsafe { this.add(CHARACTER_VOICE_PITCH) }
}

// Character::GetHearing
pub(crate) unsafe extern "C" fn character_get_hearing(_this: Ptr) -> f32 {
    0.4_f32
}

// Character::ReturnPaths
pub(crate) unsafe extern "C" fn character_return_paths(this: Ptr, path_set: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_2 = std::pin::pin!(Storage::<16>::new(None));
            tmp_2.create(|dst| {
                ffi::set_insert(
                    dst,
                    path_set,
                    tmp.create(|dst| {
                        ffi::std_add(dst, c_text(c"character "), this.add(ASSET_PATH));
                    }),
                );
            });
        }
        let ofr_storage = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref)));
        let ofr = ofr_storage.create(|dst| {
            ffi::asset_manager_load_sync(
                dst,
                ffi::engine_get_asset_manager(ffi::engine_instance()),
                this.add(CHARACTER_OBJ_PATH),
            );
        });
        ffi::object_file_return_paths(ffi::asset_ref_get(ofr), path_set);
        {
            let tmp_3 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_4 = std::pin::pin!(Storage::<16>::new(None));
            tmp_4.create(|dst| {
                ffi::set_insert(
                    dst,
                    path_set,
                    tmp_3.create(|dst| {
                        ffi::std_add(dst, c_text(c"skeleton "), this.add(CHARACTER_SKELETON_PATH));
                    }),
                );
            });
        }
        if !(view::characters(this.add(CHARACTER_CLOTHING_PATH)).is_empty()) {
            {
                let tmp_5 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_2)));
                ffi::material_return_paths(
                    ffi::asset_ref_get_2(tmp_5.create(|dst| {
                        ffi::asset_manager_load_sync_2(
                            dst,
                            ffi::engine_get_asset_manager(ffi::engine_instance()),
                            this.add(CHARACTER_CLOTHING_PATH),
                        );
                    })),
                    path_set,
                );
            }
        }
        {
            let range1: Ptr = this.add(CHARACTER_MORPH_INFO);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<40>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let info: Ptr = view::cursor(begin1);
                    {
                        if *info.add(MORPH_INFO_NUM_STEPS).cast::<i32>() == 1i32 {
                            {
                                let tmp_6 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(
                                    ffi::drop_basic_string
                                )));
                                let tmp_8 = std::pin::pin!(Storage::<16>::new(None));
                                tmp_8.create(|dst| {
                                    ffi::set_insert(
                                        dst,
                                        path_set,
                                        tmp_7.create(|dst| {
                                            ffi::std_add_2(
                                                dst,
                                                c_text(c"morph "),
                                                tmp_6.create(|dst| {
                                                    ffi::get_morph_path(
                                                        dst,
                                                        ffi::asset_ref_get(ofr)
                                                            .add(OBJECT_FILE_MODEL_NAME),
                                                        info.add(MORPH_INFO_LABEL),
                                                    );
                                                }),
                                            );
                                        }),
                                    );
                                });
                            }
                        } else {
                            {
                                let mut j: i32 = 0i32;
                                while j < *info.add(MORPH_INFO_NUM_STEPS).cast::<i32>() {
                                    {
                                        let oss_storage = std::pin::pin!(Storage::<376>::new(
                                            Some(ffi::drop_basic_ostringstream,)
                                        ));
                                        let oss = oss_storage.create(|dst| {
                                            ffi::init_basic_ostringstream(dst);
                                        });
                                        ffi::basic_ostream_append(
                                            ffi::std_append(oss, info.add(MORPH_INFO_LABEL)),
                                            j,
                                        );
                                        {
                                            let tmp_9 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_10 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_11 = std::pin::pin!(Storage::<32>::new(Some(
                                                ffi::drop_basic_string
                                            )));
                                            let tmp_12 = std::pin::pin!(Storage::<16>::new(None));
                                            tmp_12.create(|dst|{
                                                ffi::set_insert(
                                                    dst,
                                                     path_set,
                                                     tmp_11.create(|dst|{
                                                        ffi::std_add_2(
                                                            dst,
                                                             c_text(c"morph "),
                                                             tmp_10.create(|dst|{
                                                                ffi::get_morph_path(
                                                                    dst,
                                                                     ffi::asset_ref_get(ofr).add(OBJECT_FILE_MODEL_NAME),
                                                                     tmp_9.create(|dst|{ffi::basic_ostringstream_str(dst, oss);})
                                                                );
                                                            })
                                                        );
                                                    })
                                                );
                                            });
                                        }
                                    }
                                    j = j.wrapping_add(1i32);
                                }
                            }
                        }
                    }
                }
                view::advance_cursor(begin1, 40);
            }
        }
        {
            let range1_2: Ptr = this.add(CHARACTER_ANIM_PATHS);
            let begin1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_2 = begin1_2_storage.create(|dst| {
                ffi::map_begin(dst, range1_2);
            });
            let end1_2_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_2 = end1_2_storage.create(|dst| {
                ffi::map_end(dst, range1_2);
            });
            while ffi::std_different_2(begin1_2, end1_2) {
                {
                    let anim_path: Ptr = ffi::rb_tree_iterator_star(begin1_2);
                    {
                        {
                            let tmp_13 =
                                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_3)));
                            ffi::asset_info_return_paths(
                                ffi::asset_ref_get_3(tmp_13.create(|dst| {
                                    ffi::return_animation_asset_ref(
                                        dst,
                                        anim_path.add(PAIR_SECOND),
                                    );
                                })),
                                path_set,
                            );
                        }
                    }
                }
                ffi::rb_tree_iterator_next(begin1_2);
            }
        }
        {
            let range1_3: Ptr = this.add(CHARACTER_ATTACK_PATHS);
            let begin1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1_3 = begin1_3_storage.create(|dst| {
                ffi::map_begin(dst, range1_3);
            });
            let end1_3_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1_3 = end1_3_storage.create(|dst| {
                ffi::map_end(dst, range1_3);
            });
            while ffi::std_different_2(begin1_3, end1_3) {
                {
                    let attack_path: Ptr = ffi::rb_tree_iterator_star(begin1_3);
                    {
                        {
                            let tmp_14 =
                                std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_4)));
                            ffi::attack_return_paths(
                                ffi::asset_ref_get_4(tmp_14.create(|dst| {
                                    ffi::asset_manager_load_sync_3(
                                        dst,
                                        ffi::engine_get_asset_manager(ffi::engine_instance()),
                                        attack_path.add(PAIR_SECOND),
                                    );
                                })),
                                path_set,
                            );
                        }
                    }
                }
                ffi::rb_tree_iterator_next(begin1_3);
            }
        }
        if !(view::characters(this.add(CHARACTER_VOICE_PATH)).is_empty()) {
            {
                let tmp_15 = std::pin::pin!(Storage::<16>::new(Some(ffi::drop_asset_ref_5)));
                ffi::voice_file_return_paths(
                    ffi::asset_ref_get_5(tmp_15.create(|dst| {
                        ffi::asset_manager_load_sync_4(
                            dst,
                            ffi::engine_get_asset_manager(ffi::engine_instance()),
                            this.add(CHARACTER_VOICE_PATH),
                        );
                    })),
                    path_set,
                );
            }
        }
    }
}

// Character::GetFurPath
pub(crate) unsafe extern "C" fn character_get_fur_path(this: Ptr) -> Ptr {
    unsafe { this.add(CHARACTER_FUR_PATH) }
}

// Character::GetPermanentMorphPath
pub(crate) unsafe extern "C" fn character_get_permanent_morph_path(this: Ptr) -> Ptr {
    unsafe { this.add(CHARACTER_MORPH_PATH) }
}

// Character::GetChannel
pub(crate) unsafe extern "C" fn character_get_channel(this: Ptr, which: i32) -> Ptr {
    unsafe {
        if (which < 0i32) || (which > 3i32) {
            ffi::fatal_error(c_text(c"Error"), c_text(c"Can only check channels 0-3"));
        }
        array_element::<32>(this.add(CHARACTER_CHANNELS), which as isize)
    }
}

// Character::GetModelScale
pub(crate) unsafe extern "C" fn character_get_model_scale(this: Ptr) -> f32 {
    unsafe { *this.add(CHARACTER_MODEL_SCALE).cast::<f32>() }
}

// Character::GetDefaultScale
pub(crate) unsafe extern "C" fn character_get_default_scale(this: Ptr) -> f32 {
    unsafe { *this.add(CHARACTER_DEFAULT_SCALE).cast::<f32>() }
}

// Character::GetMorphMeta
pub(crate) unsafe extern "C" fn character_get_morph_meta(
    this: Ptr,
    label: Ptr,
    start: Ptr,
    end: Ptr,
) -> bool {
    unsafe {
        {
            let range1: Ptr = this.add(CHARACTER_MORPH_META);
            let begin1_storage = std::pin::pin!(Storage::<8>::new(None));
            let begin1 = begin1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<56>(range1).first);
            });
            let end1_storage = std::pin::pin!(Storage::<8>::new(None));
            let end1 = end1_storage.create(|dst| {
                view::set_pointer(dst, view::elements::<56>(range1).last);
            });
            while view::cursor(begin1) != view::cursor(end1) {
                {
                    let meta: Ptr = view::cursor(begin1);
                    {
                        if ffi::std_equal(meta.add(MORPH_META_INFO_LABEL), label) {
                            view::Components::<3>::load(meta.add(MORPH_META_INFO_START))
                                .store(start);
                            view::Components::<3>::load(meta.add(MORPH_META_INFO_END)).store(end);
                            return true;
                        }
                    }
                }
                view::advance_cursor(begin1, 56);
            }
        }
        false
    }
}

// Character::NewLoader
pub(crate) unsafe extern "C" fn character_new_loader(_this: Ptr) -> Ptr {
    unsafe { crate::asset::assetloaderbase::character() }
}

crate::asset::lifetime::asset!(
    "9Character", crate::asset::assetinfobase::INFO, 712;
    super::character_report_load, super::character_new_loader, crate::asset::assetbase::loaded, crate::asset::assetbase::loaded, super::character_return_paths;
    members {
        56 => crate::view::nodes::Ordered<crate::view::nodes::Text,crate::view::nodes::Text>,
        104 => crate::view::nodes::Ordered<crate::view::nodes::Text,crate::view::nodes::Text>,
        152 => crate::view::nodes::Text,
        184 => crate::view::nodes::Text,
        216 => crate::view::nodes::Text,
        248 => crate::view::nodes::Entries<crate::view::records::geometry::Morph>,
        272 => crate::view::nodes::Entries<crate::view::records::geometry::MorphRange>,
        296 => crate::view::nodes::Ordered<crate::view::nodes::Text,crate::view::nodes::Text>,
        344 => crate::view::nodes::Ordered<crate::view::nodes::Text,crate::view::nodes::Text>,
        392 => crate::view::nodes::Text,
        424 => crate::view::nodes::Text,
        456 => crate::view::nodes::Ordered<crate::view::nodes::Text>,
        504 => crate::view::nodes::Text,
        536 => crate::view::nodes::Text,
        568 => crate::view::nodes::Text,
        600 => crate::view::nodes::Text,
        632 => crate::view::nodes::Text,
        664 => crate::view::nodes::Text,
    }
);
