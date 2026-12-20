//! Asset/assetloaderbase from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: assetloaderbase.cpp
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

//! The single synchronous step used by the stock Asset loaders, translated
//! from Wolfire's Asset/AssetLoader/fallbackassetloader.h. The SDK supplies
//! a virtual interface and a stable, aligned address. Construction, step
//! ordering, flags, paths, error ownership and the load callbacks live here.
mod step;
use crate::{Ptr, c_text, dispatch::resources};
use step::{Kind, create};
unsafe extern "C" fn empty_message(_: Ptr) -> Ptr {
    c_text(c"")
}
unsafe extern "C" fn dummy_load(_: Ptr, _: Ptr, _: u32) -> i32 {
    0
}
unsafe extern "C" fn dummy_unload(_: Ptr) {}

// One descriptor per concrete asset. ReportLoad remains a virtual call,
// including for assets inheriting an empty implementation.
macro_rules! loader {
    ($unit:ident, $name:literal, $load:expr, $unload:expr, $error:expr, $detail:expr) => {
        pub(crate) unsafe fn $unit() -> Ptr {
            static KIND: Kind = Kind {
                name: $name,
                load: $load,
                unload: $unload,
                report: resources::asset_report_load,
                error: $error,
                detail: $detail,
            };
            unsafe { create(&KIND) }
        }
    };
}

loader!(
    actorfile,
    c"ACTOR_FILE_ASSET",
    super::asset::actorfile::actor_file_load,
    super::asset::actorfile::actor_file_unload,
    super::asset::actorfile::actor_file_get_load_error_string,
    empty_message
);
loader!(
    ambientsounds,
    c"AMBIENT_SOUND_ASSET",
    super::asset::ambientsounds::ambient_sound_load,
    super::asset::ambientsounds::ambient_sound_unload,
    super::asset::ambientsounds::ambient_sound_get_load_error_string,
    empty_message
);
loader!(
    animation,
    c"ANIMATION_ASSET",
    super::asset::animation::animation_load,
    super::asset::animation::animation_unload,
    super::asset::animation::animation_get_load_error_string,
    empty_message
);
loader!(
    animationeffect,
    c"ANIMATION_EFFECT_ASSET",
    super::asset::animationeffect::animation_effect_load,
    super::asset::animationeffect::animation_effect_unload,
    super::asset::animationeffect::animation_effect_get_load_error_string,
    empty_message
);
loader!(
    attachmentasset,
    c"ATTACHMENT_ASSET",
    super::asset::attachmentasset::attachment_load,
    super::asset::attachmentasset::attachment_unload,
    super::asset::attachmentasset::attachment_get_load_error_string,
    empty_message
);
loader!(
    attacks,
    c"ATTACK_ASSET",
    super::asset::attacks::attack_load,
    super::asset::attacks::attack_unload,
    super::asset::attacks::attack_get_load_error_string,
    empty_message
);
loader!(
    averagecolorasset,
    c"AVERAGE_COLOR_ASSET",
    super::asset::averagecolorasset::average_color_load,
    super::asset::averagecolorasset::average_color_unload,
    super::asset::averagecolorasset::average_color_get_load_error_string,
    empty_message
);
loader!(
    character,
    c"CHARACTER_ASSET",
    super::asset::character::character_load,
    super::asset::character::character_unload,
    super::asset::character::character_get_load_error_string,
    empty_message
);
loader!(
    decalfile,
    c"DECAL_FILE_ASSET",
    super::asset::decalfile::decal_file_load,
    super::asset::decalfile::decal_file_unload,
    super::asset::decalfile::decal_file_get_load_error_string,
    empty_message
);
loader!(
    filehash,
    c"FILE_HASH_ASSET",
    super::asset::filehash::file_hash_asset_load,
    super::asset::filehash::file_hash_asset_unload,
    super::asset::filehash::file_hash_asset_get_load_error_string,
    empty_message
);
loader!(
    fzx_file,
    c"FZX_ASSET",
    super::asset::fzx_file::fzx_asset_load,
    super::asset::fzx_file::fzx_asset_unload,
    super::asset::fzx_file::fzx_asset_get_load_error_string,
    empty_message
);
loader!(
    hotspotfile,
    c"HOTSPOT_FILE_ASSET",
    super::asset::hotspotfile::hotspot_file_load,
    super::asset::hotspotfile::hotspot_file_unload,
    super::asset::hotspotfile::hotspot_file_get_load_error_string,
    empty_message
);
loader!(
    image_sampler,
    c"IMAGE_SAMPLER_ASSET",
    super::asset::image_sampler::image_sampler_load,
    super::asset::image_sampler::image_sampler_unload,
    super::asset::image_sampler::image_sampler_get_load_error_string,
    empty_message
);
loader!(
    item,
    c"ITEM_ASSET",
    super::asset::item::item_load,
    super::asset::item::item_unload,
    super::asset::item::item_get_load_error_string,
    empty_message
);
loader!(
    levelinfo,
    c"LEVEL_INFO_ASSET",
    super::asset::levelinfo::level_info_asset_load,
    super::asset::levelinfo::level_info_asset_unload,
    empty_message,
    empty_message
);
loader!(
    levelset,
    c"LEVEL_SET_ASSET",
    super::asset::levelset::level_set_load,
    super::asset::levelset::level_set_unload,
    super::asset::levelset::level_set_get_load_error_string,
    empty_message
);
loader!(
    lipsyncfile,
    c"LIP_SYNC_FILE_ASSET",
    super::asset::lipsyncfile::lip_sync_file_load,
    super::asset::lipsyncfile::lip_sync_file_unload,
    super::asset::lipsyncfile::lip_sync_file_get_load_error_string,
    empty_message
);
loader!(
    material,
    c"MATERIAL_ASSET",
    super::asset::material::material_load,
    super::asset::material::material_unload,
    super::asset::material::material_get_load_error_string,
    empty_message
);
loader!(
    objectfile,
    c"OBJECT_FILE_ASSET",
    super::asset::objectfile::object_file_load,
    super::asset::objectfile::object_file_unload,
    super::asset::objectfile::object_file_get_load_error_string,
    empty_message
);
loader!(
    particletype,
    c"PARTICLE_TYPE_ASSET",
    super::asset::particletype::particle_type_load,
    super::asset::particletype::particle_type_unload,
    super::asset::particletype::particle_type_get_load_error_string,
    empty_message
);
loader!(
    reactions,
    c"REACTION_ASSET",
    super::asset::reactions::reaction_load,
    super::asset::reactions::reaction_unload,
    super::asset::reactions::reaction_get_load_error_string,
    empty_message
);
loader!(
    skeletonasset,
    c"SKELETON_ASSET",
    super::asset::skeletonasset::skeleton_asset_load,
    super::asset::skeletonasset::skeleton_asset_unload,
    super::asset::skeletonasset::skeleton_asset_get_load_error_string,
    super::asset::skeletonasset::skeleton_asset_get_load_error_string_extended
);
loader!(
    songlistfile,
    c"SONG_LIST_ASSET",
    super::asset::songlistfile::song_list_file_load,
    super::asset::songlistfile::song_list_file_unload,
    super::asset::songlistfile::song_list_file_get_load_error_string,
    empty_message
);
loader!(
    soundgroup,
    c"SOUND_GROUP_ASSET",
    super::asset::soundgroup::sound_group_load,
    super::asset::soundgroup::sound_group_unload,
    super::asset::soundgroup::sound_group_get_load_error_string,
    empty_message
);
loader!(
    soundgroupinfo,
    c"SOUND_GROUP_INFO_ASSET",
    super::asset::soundgroupinfo::sound_group_info_load,
    super::asset::soundgroupinfo::sound_group_info_unload,
    super::asset::soundgroupinfo::sound_group_info_get_load_error_string,
    empty_message
);
loader!(
    syncedanimation,
    c"SYNCED_ANIMATION_GROUP_ASSET",
    super::asset::syncedanimation::synced_animation_group_load,
    super::asset::syncedanimation::synced_animation_group_unload,
    super::asset::syncedanimation::synced_animation_group_get_load_error_string,
    empty_message
);
loader!(
    texture,
    c"TEXTURE_ASSET",
    super::asset::texture::texture_asset_load,
    super::asset::texture::texture_asset_unload,
    super::asset::texture::texture_asset_get_load_error_string,
    empty_message
);
loader!(
    texturedummy,
    c"TEXTURE_DUMMY_ASSET",
    dummy_load,
    dummy_unload,
    empty_message,
    empty_message
);
loader!(
    voicefile,
    c"VOICE_FILE_ASSET",
    super::asset::voicefile::voice_file_load,
    super::asset::voicefile::voice_file_unload,
    super::asset::voicefile::voice_file_get_load_error_string,
    empty_message
);
