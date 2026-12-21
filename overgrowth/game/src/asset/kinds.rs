// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
//! The manifest and the script/editor ABI use the same asset type IDs.
#![forbid(unsafe_code)]
use std::ffi::CStr;

pub const TYPES: &[&CStr] = &[
    c"UNKNOWN",
    c"SKELETON_ASSET",
    c"SYNCED_ANIMATION_GROUP_ASSET",
    c"ANIMATION_ASSET",
    c"OBJECT_FILE_ASSET",
    c"MATERIAL_ASSET",
    c"ATTACK_ASSET",
    c"VOICE_FILE_ASSET",
    c"ANIMATION_EFFECT_ASSET",
    c"SOUND_GROUP_INFO_ASSET",
    c"CHARACTER_ASSET",
    c"REACTION_ASSET",
    c"DECAL_FILE_ASSET",
    c"HOTSPOT_FILE_ASSET",
    c"AMBIENT_SOUND_ASSET",
    c"ACTOR_FILE_ASSET",
    c"ITEM_ASSET",
    c"LEVEL_SET_ASSET",
    c"IMAGE_SAMPLER_ASSET",
    c"SOUND_GROUP_ASSET",
    c"PARTICLE_TYPE_ASSET",
    c"AVERAGE_COLOR_ASSET",
    c"FZX_ASSET",
    c"ATTACHMENT_ASSET",
    c"LIP_SYNC_FILE_ASSET",
    c"TEXTURE_DUMMY_ASSET",
    c"TEXTURE_ASSET",
    c"LEVEL_INFO_ASSET",
    c"FILE_HASH_ASSET",
    c"ASSET_TYPE_FINAL",
];

pub fn lookup(name: &[u8]) -> u32 {
    // ASSET_TYPE_FINAL is a diagnostic sentinel, never a loadable type.
    TYPES[..TYPES.len() - 1]
        .iter()
        .position(|t| t.to_bytes() == name)
        .unwrap_or(0) as u32
}

pub fn digit(c: u8) -> u8 {
    match c {
        b'0'..=b'9' => c - b'0',
        b'A'..=b'F' => c - b'A' + 10,
        _ => 0,
    }
}

pub fn mask(bytes: &[u8]) -> Option<u32> {
    let first = bytes.get(..8)?;
    (!first.contains(&0)).then(|| {
        first
            .iter()
            .fold(0, |mask, &c| (mask << 4) | u32::from(digit(c)))
    })
}
