//! Online/lobby_variants from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

//! The local library holds private presets. Only the selection and resolved
//! mode settings become part of the signed lobby state and timeline.
mod library;
mod presets;
use super::{
    host_values::{output_bytes, with_string, write_path},
    lobby::{
        ONLINE_LOBBY_VARIANTS, ONLINE_MODE_SETTINGS, SELECTED_VARIANT_DESCRIPTION,
        SELECTED_VARIANT_NAME, online_broadcast_lobby, online_is_lobby_host,
        online_local_lobby_leader_player_id, pv_p_rules_capture_match_options,
        pv_p_rules_restore_match_options,
    },
    lobby_migration::online_lobby_migration_busy,
    lobby_settings::{
        self, REROLL_WAVES, online_initialize_lobby_seeds, online_mode_settings_key,
        online_receive_lobby_mode_settings,
    },
    online::online_is_hosting,
    pvp_settings::{choice_index, is_mode},
    weapon_categories::{CATEGORY_ID, weapon_categories_catalog},
};
use crate::{
    Ptr, Storage,
    internal::config,
    json::jsoncpp::{Value, reader, writer},
    services::online_instance,
    text,
    view::{
        self,
        tree::{self, lookup::Key},
        tree_ops,
    },
};
pub(super) use library::mounted_parent;
use library::{Library, alias};
use serde_json::{Value as J, json};
use std::{
    mem::MaybeUninit,
    sync::{Mutex, MutexGuard, OnceLock},
};

unsafe fn library() -> MutexGuard<'static, Library> {
    static LIB: OnceLock<Mutex<Library>> = OnceLock::new();
    LIB.get_or_init(|| Mutex::new(Library::open(&unsafe { write_path() })))
        .lock()
        .unwrap_or_else(|e| e.into_inner())
}

unsafe fn string<'a>(p: Ptr) -> &'a str {
    unsafe { std::str::from_utf8(text::bytes(p)).unwrap_or_default() }
}
unsafe fn current_mode() -> String {
    unsafe {
        let mode = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        string(mode.create(|p| online_mode_settings_key(p, online_instance()))).to_owned()
    }
}
unsafe fn resolve(id: Ptr) -> String {
    unsafe {
        if text::bytes(id).is_empty() {
            current_mode()
        } else {
            string(id).to_owned()
        }
    }
}
unsafe fn host() -> bool {
    unsafe {
        let net = online_instance();
        online_is_hosting(net) || view::fields::online_single_player_setup(net)
    }
}
unsafe fn editable(mode: &str) -> bool {
    unsafe {
        let net = online_instance();
        !mode.is_empty()
            && (view::fields::online_single_player_setup(net)
                || online_is_hosting(net) && view::fields::online_lobby_waiting(net))
            && !online_lobby_migration_busy(net)
            && online_is_lobby_host(net, online_local_lobby_leader_player_id(net))
    }
}

// Pair payloads start after the libstdc++ string key. Copy both strings
// before any lobby callback can replace the selection.
const PAIR_SECOND: usize = 32;
unsafe fn selected(mode: &str) -> Option<(String, String)> {
    unsafe {
        let pair = Key::text_pair(
            online_instance().add(ONLINE_LOBBY_VARIANTS),
            mode.as_bytes(),
        )?;
        let variant = pair.add(PAIR_SECOND);
        Some((
            string(variant.add(SELECTED_VARIANT_NAME)).to_owned(),
            string(variant.add(SELECTED_VARIANT_DESCRIPTION)).to_owned(),
        ))
    }
}
unsafe fn description(mode: &str, requested: &str) -> String {
    unsafe {
        let (name, remote) = selected(mode).unwrap_or_default();
        let local = host();
        library()
            .description(mode, requested, local, &name, &remote)
            .to_owned()
    }
}
unsafe fn select(mode: &str, name: &str) {
    unsafe {
        let desc = {
            let library = library();
            if library.custom(mode, name) {
                library.description(mode, name, true, "", "").to_owned()
            } else {
                String::new()
            }
        };
        let net = online_instance();
        with_string(mode.as_bytes(), |key| {
            let variant = tree_ops::online_lobby_map_at_10(net.add(ONLINE_LOBBY_VARIANTS), key);
            text::assign_n(
                variant.add(SELECTED_VARIANT_NAME),
                name.as_ptr().cast_mut(),
                name.len() as u64,
            );
            text::assign_n(
                variant.add(SELECTED_VARIANT_DESCRIPTION),
                desc.as_ptr().cast_mut(),
                desc.len() as u64,
            );
        });
        online_broadcast_lobby(net);
    }
}

unsafe fn category(id: &str) -> i32 {
    unsafe {
        let categories = view::elements::<136>(weapon_categories_catalog());
        (0..categories.len())
            .find(|&i| text::bytes(categories.get(i).add(CATEGORY_ID)) == id.as_bytes())
            .map_or(0, |i| i as i32 + 1)
    }
}

fn document(json: &J) -> Option<Value> {
    let mut v = Value::default();
    reader::decode(&serde_json::to_vec(json).ok()?, &mut v, false).ok()?;
    Some(v)
}

/// Keep individual overrides on top of the named baseline. Older variants
/// predate Insane and must not pick it up from the current lobby.
fn resolve_difficulty(settings: &mut J) -> Option<bool> {
    let fields = settings.as_object_mut()?;
    if let Some(name) = fields.get("difficulty_preset") {
        let name = name.as_str()?.to_owned();
        config::rules::preset_number(&name)?;
        config::rules::assign(name.as_bytes(), false, |key, value| {
            if key != "campaign_mp_nightmare" {
                fields.entry(key).or_insert_with(|| json!(value));
            }
        });
    } else if fields.contains_key("game_difficulty") {
        fields.entry("insane_ai").or_insert_with(|| json!("0"));
    }
    Some(fields.contains_key("game_difficulty"))
}

unsafe fn apply(mode: &str, name: &str) -> Option<()> {
    unsafe {
        let net = online_instance();
        let saved = {
            let library = library();
            if library.custom(mode, name) {
                Some(library.settings(mode, name)?)
            } else {
                None
            }
        };
        let (choices, config) = match saved {
            Some((options, config)) => (options, Some(config)),
            None => (
                library::builtins(
                    mode,
                    name,
                    |k, v| choice_index(mode, k, v),
                    |id| category(id),
                )?,
                None,
            ),
        };
        // Build a replacement map off to the side. No part of the old rules
        // changes on an unknown key, invalid value or rejected match option.
        let temporary = std::pin::pin!(Storage::<48>::new(Some(tree_ops::sdk_drop_map_v2)));
        let next = temporary.create(|p| view::owners::tree(p));
        for (key, v) in choices.as_object()? {
            let value = i32::try_from(v.as_i64()?).ok()?;
            with_string(key.as_bytes(), |k| {
                tree_ops::sdk_map_at_v3(next, k).cast::<i32>().write(value)
            });
        }
        if let Some(mut match_settings) = config {
            let mut group = Value::object();
            *group.member(mode.as_bytes()) = document(&choices)?;
            if !online_receive_lobby_mode_settings(net, (&raw mut group).cast(), true) {
                return None;
            }
            if !is_mode(mode) {
                let has_difficulty = resolve_difficulty(&mut match_settings)?;
                let mut snapshot = document(&match_settings)?;
                if !pv_p_rules_restore_match_options((&raw mut snapshot).cast()) {
                    return None;
                }
                if has_difficulty {
                    config::sync_lobby_difficulty();
                }
            }
        }
        with_string(mode.as_bytes(), |mode_key| {
            let current = tree_ops::sdk_map_at_v16(net.add(ONLINE_MODE_SETTINGS), mode_key);
            tree::balance::swap(current, next);
        });
        online_initialize_lobby_seeds(net);
        select(mode, name);
        Some(())
    }
}

unsafe fn save(mode: &str, name: &str, desc: &str) -> Option<()> {
    unsafe {
        if !editable(mode) {
            return None;
        }
        let mut options = json!({});
        if let Some(pair) =
            Key::text_pair(online_instance().add(ONLINE_MODE_SETTINGS), mode.as_bytes())
        {
            let settings = pair.add(PAIR_SECOND);
            tree::visit(settings, |row| {
                let key = string(row);
                options[key] = json!(row.add(PAIR_SECOND).cast::<i32>().read());
            });
        }
        if matches!(mode, "survival" | "wolfire_survivors") {
            options[REROLL_WAVES] = json!(lobby_settings::get(
                online_instance(),
                REROLL_WAVES.as_bytes()
            ));
        }
        if !is_mode(mode) {
            let mut value = MaybeUninit::<Value>::uninit();
            pv_p_rules_capture_match_options(value.as_mut_ptr().cast());
            options["@match"] =
                serde_json::from_slice(&writer::encode(&value.assume_init(), false)).ok()?;
            let preset = config::lobby_difficulty();
            if preset != "Custom" {
                options["@match"]["difficulty_preset"] = json!(preset);
            }
        }
        if !library().save(mode, name, desc, options) {
            return None;
        }
        select(mode, name);
        Some(())
    }
}

pub(crate) unsafe extern "C" fn pv_p_rules_builtin_count(mode: Ptr) -> i32 {
    unsafe { presets::defaults(&resolve(mode)).len() as i32 }
}

pub(crate) unsafe extern "C" fn pv_p_rules_variants(output: Ptr, mode: Ptr) -> Ptr {
    unsafe {
        let mode = resolve(mode);
        let local = host();
        let names = library()
            .names(&mode, local)
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>();
        view::owners::vector(output);
        for name in names {
            with_string(name.as_bytes(), |s| {
                crate::sdk::vector_push_back_v2(output, s)
            });
        }
        output
    }
}

pub(crate) unsafe extern "C" fn pv_p_rules_description(
    output: Ptr,
    id: Ptr,
    requested: Ptr,
) -> Ptr {
    unsafe {
        let desc = description(&resolve(id), string(requested));
        output_bytes(output, desc.as_bytes())
    }
}

pub(crate) unsafe extern "C" fn pv_p_rules_selected(output: Ptr) -> Ptr {
    unsafe {
        let mode = current_mode();
        let row = selected(&mode);
        let name = row.as_ref().map_or_else(
            || presets::defaults(&mode)[0].name,
            |(name, _)| alias(&mode, name),
        );
        output_bytes(output, name.as_bytes())
    }
}

pub(crate) unsafe extern "C" fn pv_p_rules_is_custom(name: Ptr) -> bool {
    unsafe {
        let mode = current_mode();
        library().custom(&mode, string(name))
    }
}

pub(crate) unsafe extern "C" fn pv_p_rules_apply(requested: Ptr) -> bool {
    unsafe {
        let mode = current_mode();
        if !editable(&mode) {
            return false;
        }
        let name = alias(&mode, string(requested)).to_owned();
        apply(&mode, &name).is_some()
    }
}

pub(crate) unsafe extern "C" fn pv_p_rules_save(name: Ptr) -> bool {
    unsafe {
        let mode = current_mode();
        let name = string(name).to_owned();
        save(&mode, &name, &description(&mode, &name)).is_some()
    }
}

pub(crate) unsafe extern "C" fn pv_p_rules_save_with_description(
    name: Ptr,
    description: Ptr,
) -> bool {
    unsafe {
        let mode = current_mode();
        let Ok(desc) = std::str::from_utf8(text::bytes(description)) else {
            return false;
        };
        // Selecting the new variant can replace the row backing both arguments.
        let name = string(name).to_owned();
        let description = desc.to_owned();
        save(&mode, &name, &description).is_some()
    }
}

unsafe fn delete_variant(mode: &str, name: &str) -> bool {
    unsafe {
        if !editable(mode) || !library().delete(mode, name) {
            return false;
        }
        if selected(mode).is_some_and(|(n, _)| alias(mode, &n) == name) {
            select(mode, "Custom");
        }
        true
    }
}

pub(crate) unsafe extern "C" fn pv_p_rules_delete(name: Ptr) -> bool {
    unsafe { delete_variant(&current_mode(), &string(name).to_owned()) }
}

pub(crate) unsafe extern "C" fn delete_mode_variant(mode: Ptr, name: Ptr) -> bool {
    unsafe { delete_variant(&string(mode).to_owned(), &string(name).to_owned()) }
}

pub(crate) unsafe extern "C" fn delete_map_variant(path: Ptr) -> bool {
    unsafe {
        if !editable(&current_mode()) || !library::delete_map(&write_path(), string(path)) {
            return false;
        }
        crate::internal::filesystem::clear_file_lookups();
        true
    }
}

pub(crate) unsafe extern "C" fn pv_p_rules_map_name(output: Ptr, path: Ptr) -> Ptr {
    unsafe {
        output_bytes(
            output,
            library::map_name(string(path))
                .unwrap_or_default()
                .as_bytes(),
        )
    }
}

pub(crate) unsafe extern "C" fn pv_p_rules_map_parent(output: Ptr, path: Ptr) -> Ptr {
    unsafe {
        let parent = library::parent(&write_path(), string(path)).unwrap_or_default();
        output_bytes(output, parent.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn named_difficulty_resolves_without_personal_assists() {
        for (name, index, insane) in [("Expert", 3, "0"), ("Insane", 4, "1")] {
            let mut settings = json!({"difficulty_preset":name,"global_time_scale_mult":"0.95"});
            assert_eq!(resolve_difficulty(&mut settings), Some(true));
            assert_eq!(config::rules::preset_number(name), Some(index));
            assert_eq!(settings["insane_ai"], insane);
            assert_eq!(settings["global_time_scale_mult"], "0.95");
            assert!(settings.get("auto_ledge_grab").is_none());
        }
    }

    #[test]
    fn old_variants_and_invalid_presets() {
        let mut legacy = json!({"game_difficulty":"1"});
        assert_eq!(resolve_difficulty(&mut legacy), Some(true));
        assert_eq!(legacy["insane_ai"], "0");
        let mut saved = json!({"game_difficulty":"1","insane_ai":"1"});
        assert_eq!(resolve_difficulty(&mut saved), Some(true));
        assert_eq!(saved["insane_ai"], "1");
        assert_eq!(resolve_difficulty(&mut json!({})), Some(false));
        assert_eq!(
            resolve_difficulty(&mut json!({"difficulty_preset":"unknown"})),
            None
        );
    }
}
