// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
//! Stable numbers used by level files, editor flags and asset manifests.
//! Names are case-sensitive and may be read before main().
use std::ffi::{CStr, c_char};
use lichenthrope_game::asset_kinds::{self, TYPES};
const ERRORS: &[&CStr] = &[
    c"Load ok",
    c"Path value is empty",
    c"File doesn't exist on disk",
    c"Could not open file",
    c"Could not read from opened file",
    c"File read has unexpected/corrupt data",
    c"Could not open file as XML",
    c"File data error",
    c"Incomplete data, missing XML elements.",
    c"File appears to be of an unsupported format version.",
    c"Missing file that top file requires.",
    c"Loader demands that the file has a specific file-ending in the path",
];
#[unsafe(export_name = "_Z21CStringFromEntityType10EntityType")]
extern "C" fn entity(n: i32) -> *const c_char {
    match n {
        0 => c"_any_type",
        1 => c"_no_type",
        2 => c"_camera_type",
        11 => c"_terrain_type",
        20 => c"_env_object",
        21 => c"_movement_object",
        23 => c"_spawn_point",
        24 => c"_decal_object",
        26 => c"_hotspot_object",
        29 => c"_editable_entity_group",
        43 => c"_prefab",
        30 => c"_rigged_object",
        32 => c"_item_object",
        33 => c"_path_point_object",
        34 => c"_ambient_sound_object",
        35 => c"_placeholder_object",
        36 => c"_light_probe_object",
        37 => c"_dynamic_light_object",
        38 => c"_navmesh_hint_object",
        39 => c"_navmesh_region_object",
        40 => c"_navmesh_connection_object",
        41 => c"_reflection_capture_object",
        42 => c"_light_volume_object",
        _ => c"unknown type",
    }
    .as_ptr()
}
#[unsafe(export_name = "_Z18GetLoadErrorStringRi")]
extern "C" fn load_error(n: &i32) -> *const c_char {
    ERRORS
        .get(*n as usize)
        .copied()
        .unwrap_or(c"Unknown/Undefined error code")
        .as_ptr()
}
#[unsafe(export_name = "_Z18GetAssetTypeString9AssetType")]
extern "C" fn type_name(n: i32) -> *const c_char {
    TYPES.get(n as usize).copied().unwrap_or(TYPES[0]).as_ptr()
}
#[unsafe(export_name = "_Z17GetAssetTypeValuePKc")]
unsafe extern "C" fn lookup(s: *const c_char) -> i32 {
    if s.is_null() {
        return 0;
    }
    let name = unsafe { CStr::from_ptr(s) };
    asset_kinds::lookup(name.to_bytes()) as i32
}
#[test]
fn registry_roundtrip() {
    for idx in 0..29 {
        assert_eq!(unsafe { lookup(type_name(idx)) }, idx);
    }
    assert_eq!(unsafe { lookup(type_name(29)) }, 0);
    assert_eq!(
        unsafe { CStr::from_ptr(entity(29)) },
        c"_editable_entity_group"
    );
    assert_eq!(unsafe { CStr::from_ptr(entity(10)) }, c"unknown type");
}
