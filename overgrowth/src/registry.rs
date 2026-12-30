// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
//! Stable numbers used by level files, editor flags and asset manifests.
//! Names are case-sensitive and may be read before main().
use std::ffi::{CStr, c_char};
use crate::asset_kinds::{self, TYPES};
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
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z21CStringFromEntityType10EntityType"))]
pub(crate) extern "C" fn entity(n: u32) -> *mut u8 {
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
    .as_ptr().cast_mut().cast()
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z18GetLoadErrorStringRi"))]
pub(crate) extern "C" fn load_error(n: &i32) -> *mut u8 {
    ERRORS
        .get(*n as usize)
        .copied()
        .unwrap_or(c"Unknown/Undefined error code")
        .as_ptr().cast_mut().cast()
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z18GetAssetTypeString9AssetType"))]
pub(crate) extern "C" fn type_name(n: u32) -> *mut u8 {
    TYPES.get(n as usize).copied().unwrap_or(TYPES[0]).as_ptr().cast_mut().cast()
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z17GetAssetTypeValuePKc"))]
pub(crate) unsafe extern "C" fn lookup(s: *const c_char) -> u32 {
    if s.is_null() {
        return 0;
    }
    let name = unsafe { CStr::from_ptr(s) };
    asset_kinds::lookup(name.to_bytes()) as u32
}
#[test]
fn registry_roundtrip() {
    for idx in 0..29 {
        assert_eq!(unsafe { lookup(type_name(idx).cast()) }, idx);
    }
    assert_eq!(unsafe { lookup(type_name(29).cast()) }, 0);
    assert_eq!(
        unsafe { CStr::from_ptr(entity(29).cast()) },
        c"_editable_entity_group"
    );
    assert_eq!(unsafe { CStr::from_ptr(entity(10).cast()) }, c"unknown type");
}
