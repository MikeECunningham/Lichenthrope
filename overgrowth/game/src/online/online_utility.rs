//! Online/online_utility from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: online_utility.cpp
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
#[path = "bindings/online_utility.rs"]
mod ffi;
use crate::{Ptr, Storage, c_text, text, view};

const MOD_INSTANCE_ID: usize = 296;
const MOD_INSTANCE_NAME: usize = 361;
const K_ANY_PATH: u32 = 31u32;

// OnlineUtility::GetDefaultPlayerName
pub(crate) unsafe extern "C" fn online_utility_get_default_player_name(output: Ptr) -> Ptr {
    unsafe {
        // Steam name isn't valid, use fallback
        ffi::init_basic_string(output, c_text(c"Unknown Rabbit"));
        output
    }
}

// OnlineUtility::GetPlayerName
pub(crate) unsafe extern "C" fn online_utility_get_player_name(output: Ptr) -> Ptr {
    unsafe {
        let name_storage = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let name = name_storage.create(|dst| {
            ffi::string_variant_str(
                dst,
                ffi::config_get_ref(ffi::global_config(), c_text(c"playername")),
            );
        });
        ffi::init_basic_string_2(output, name);
        output
    }
}

// OnlineUtility::GetOvergrowthOnlineVersion
pub(crate) unsafe extern "C" fn online_utility_get_overgrowth_online_version(output: Ptr) -> Ptr {
    unsafe {
        ffi::init_basic_string(output, ffi::get_fork_version());
        output
    }
}

// OnlineUtility::CompareVersions
pub(crate) unsafe extern "C" fn online_utility_compare_versions(a: Ptr, b: Ptr) -> i32 {
    unsafe { ffi::compare_semantic_versions(a, b) }
}

pub mod discovery;
use discovery::Entry;

unsafe fn string<'a>(value: Ptr) -> &'a str {
    unsafe { std::str::from_utf8(text::bytes(value)).unwrap_or_default() }
}
unsafe fn write(output: Ptr, value: &str) -> Ptr {
    unsafe {
        text::from_bytes(output, value.as_ptr().cast_mut(), value.len() as u64);
    }
    output
}

/// SessionVersion can refer to an adapter, not the mod's own manifest.
/// Copy its value before releasing the list returned by ModLoading.
unsafe fn installed() -> Vec<Entry> {
    unsafe {
        let storage = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector)));
        let all = storage.create(|dst| {
            ffi::mod_loading_get_all_mods(dst, ffi::mod_loading_instance());
        });
        let mods = view::elements::<8>(all);
        let mut entries = Vec::with_capacity(mods.len() as usize);
        for i in 0..mods.len() {
            let item = *mods.get(i).cast::<Ptr>();
            if ffi::mod_instance_is_core(item) {
                continue;
            }
            let fixed = |offset| {
                std::ffi::CStr::from_ptr(item.add(offset).cast())
                    .to_str()
                    .unwrap_or_default()
                    .to_owned()
            };
            let id = fixed(MOD_INSTANCE_ID);
            if id == "com-wolfire-machine-translations" {
                continue;
            }
            // When there is no network schema or adapter, use the mod's
            // release to match guests trying an unadvertised game mode.
            let supported = ffi::mod_instance_supports_online(item);
            let schema = string(ffi::mod_instance_session_version(item, true));
            entries.push(Entry {
                id,
                name: fixed(MOD_INSTANCE_NAME),
                version: if !supported && schema.is_empty() {
                    fixed(crate::internal::modloading::MOD_INSTANCE_VERSION)
                } else {
                    schema.to_owned()
                },
                active: ffi::mod_instance_is_active(item),
                supported,
            });
        }
        entries
    }
}

// OnlineUtility::IsSafeAssetPath
pub(crate) unsafe extern "C" fn online_utility_is_safe_asset_path(p: Ptr) -> bool {
    unsafe { discovery::asset(text::bytes(p)) }
}

// OnlineUtility::IsSafeCharacterPath
pub(crate) unsafe extern "C" fn online_utility_is_safe_character_path(p: Ptr) -> bool {
    unsafe { discovery::character(text::bytes(p)) && ffi::file_exists(p, K_ANY_PATH as i32) }
}

// OnlineUtility::IsValidPlayerName
pub(crate) unsafe extern "C" fn online_utility_is_valid_player_name(p: Ptr) -> bool {
    unsafe { discovery::player(text::bytes(p)) }
}

// OnlineUtility::IsCommand
pub(crate) unsafe extern "C" fn online_utility_is_command(message: Ptr) -> bool {
    unsafe { discovery::command(text::bytes(message)) }
}

// OnlineUtility::GetActiveModsString
pub(crate) unsafe extern "C" fn online_utility_get_active_mods_string(output: Ptr) -> Ptr {
    unsafe { write(output, &discovery::identity(&installed())) }
}

// OnlineUtility::GetActiveIncompatibleModsString
pub(crate) unsafe extern "C" fn online_utility_get_active_incompatible_mods_string(
    output: Ptr,
) -> Ptr {
    unsafe { write(output, &discovery::incompatible(&installed())) }
}

// OnlineUtility::HasActiveIncompatibleMods
pub(crate) unsafe extern "C" fn online_utility_has_active_incompatible_mods() -> bool {
    unsafe { installed().iter().any(|m| m.active && !m.supported) }
}

// OnlineUtility::CommandFromString
pub(crate) unsafe extern "C" fn online_utility_command_from_string(output: Ptr, text: Ptr) -> Ptr {
    unsafe {
        let tokens: Vec<_> = discovery::tokens(string(text)).collect();
        view::vector::collect::<32, _>(output, &tokens, |dst, s| {
            write(dst, s);
        });
        output
    }
}
// OnlineUtility::HandleCommand
pub(crate) unsafe extern "C" fn online_utility_handle_command(_n: u32, message: Ptr) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_3)));
            tmp.create(|dst| {
                ffi::online_utility_command_from_string(dst, message);
            });
        }
    }
}
