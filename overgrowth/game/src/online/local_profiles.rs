//! Read engine-owned mod descriptors and player slots for the profile store.
//! Nothing outside the view conversion holds a pointer into a mutable roster.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
use super::{lobby, online, roster, weapon_categories};
use crate::{
    EngineText, Ptr, Storage, c_text,
    globals::global_core_game_mod_id,
    internal::{filesystem, modloading},
    json::jsoncpp::Value,
    profiles,
    services::online_instance as net,
    text, view,
    xml::nodes,
};
use serde_json::{Value as J, json};
use std::ffi::CStr;

unsafe fn string<'a>(input: Ptr) -> Option<&'a str> {
    std::str::from_utf8(unsafe { text::bytes(input) }).ok()
}

unsafe fn place(out: Ptr, value: Option<String>) -> Ptr {
    unsafe {
        EngineText::create(out.cast(), value.as_deref().unwrap_or_default().as_bytes());
    }
    out
}

// These two old API vectors are transient. Only read them while the
// storage that owns their nested strings is alive.
crate::view::vector::bind!(
    crate::online::friendly_progression::state::DEFINITIONS,
    drop_definitions,
    free(object: Ptr)
);
crate::view::vector::bind!(
    crate::view::records::online::SLOTS,
    drop_slots,
    free(object: Ptr)
);

/// Each active mod has a numeric key for the current loading pass and a
/// permanent public identifier. Only the latter is saved across restarts.
pub(super) unsafe fn context(cosmetics: bool, upgrades: bool) -> Option<J> {
    unsafe {
        let path = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let root = path.create(|p| {
            filesystem::get_write_path(p, global_core_game_mod_id());
        });
        let mut a = json!({"file": format!("{}Data/player_profiles.json", string(root)?)});
        let mut mods = Vec::new();
        let table = modloading::mod_loading_get_mods(modloading::mod_loading_instance());
        for &m in view::elements::<8>(table).read_slice::<Ptr>() {
            if !modloading::mod_instance_is_active(m) {
                continue;
            }
            let (id, label) = modloading::profile_identity(m)?;
            mods.push(json!({"sid":modloading::mod_instance_get_sid(m),"id":id,"label":label}));
        }
        a["mods"] = J::Array(mods);
        if cosmetics {
            a["weapons"] = weapon_categories::profile_catalog()?;
        }
        if upgrades {
            let catalog = std::pin::pin!(Storage::<24>::new(Some(drop_definitions)));
            let items = catalog.create(|p| {
                super::friendly_progression::friendly_progression_upgrade_catalog(p);
            });
            let mut rows = Vec::new();
            for item in view::elements::<136>(items).iter() {
                rows.push(json!({
                    "id": string(item)?, "label": string(item.add(32))?,
                    "image": string(item.add(64))?, "requires": string(item.add(96))?,
                    "rarity": item.add(128).cast::<i32>().read()
                }));
            }
            a["upgrades"] = J::Array(rows);
        }
        Some(a)
    }
}

pub(super) unsafe fn tracks_unlocks() -> bool {
    unsafe { context(false, false) }
        .as_ref()
        .is_some_and(profiles::tracks_unlocks)
}

unsafe fn session(owner: Ptr) -> Ptr {
    unsafe {
        owner
            .add(online::ONLINE_ONLINE_SESSION)
            .cast::<Ptr>()
            .read()
    }
}

unsafe fn player(owner: Ptr, id: u32, row: Ptr) -> Option<J> {
    unsafe {
        Some(json!({
            "id": id,
            "bot": row.add(online::PLAYER_STATE_IS_BOT).cast::<bool>().read(),
            "name": string(row.add(online::PLAYER_STATE_PLAYERNAME))?,
            "peer": row.add(online::PLAYER_STATE_PEER_ID).read(),
            "object": row.add(online::PLAYER_STATE_OBJECT_ID).cast::<i32>().read(),
            "connected": row.add(online::PLAYER_STATE_CONNECTED).cast::<bool>().read(),
            "host": lobby::online_is_lobby_host(owner, id)
        }))
    }
}

unsafe fn members(owner: Ptr) -> Option<J> {
    unsafe {
        if !online::online_is_active(owner) {
            return Some(J::Array(Vec::new()));
        }
        let people = roster::project(session(owner), |seat, row| player(owner, seat.id, row));
        Some(J::Array(people.into_iter().collect::<Option<_>>()?))
    }
}

unsafe fn permission(owner: Ptr, id: u32, actor: u32) -> Option<J> {
    unsafe {
        let mut a = json!({
            "id":id, "hosting":online::online_is_hosting(owner),
            "active":online::online_is_active(owner), "waiting":view::fields::online_lobby_waiting(owner),
            "migrating":super::lobby_migration::online_lobby_migration_busy(owner)
        });
        let s = session(owner);
        if !s.is_null() {
            let table = s.add(online::ONLINE_SESSION_PLAYER_STATES);
            for (field, mut slot) in [("target", id), ("actor", actor)] {
                if let Some(pair) = view::hash::Key::Unsigned.pair(table, (&raw mut slot).cast()) {
                    a[field] = player(owner, slot, pair.add(online::PAIR_SECOND_2))?;
                }
            }
            a["leader"] = J::Bool(lobby::online_is_lobby_leader(owner, actor));
        }
        Some(a)
    }
}

unsafe fn occupied(owner: Ptr, args: &mut J) {
    unsafe {
        args["waiting"] = J::Bool(view::fields::online_lobby_waiting(owner));
        let s = session(owner);
        if !s.is_null() {
            let mut ids = Vec::new();
            view::hash::entries(s.add(online::ONLINE_SESSION_PLAYER_STATES), |p| {
                ids.push(J::from(p.cast::<u32>().read()));
            });
            args["occupied"] = J::Array(ids);
        }
    }
}

unsafe fn publish(op: &str, args: &J) -> bool {
    let ok = profiles::dispatch(op, args).is_some();
    unsafe {
        if ok && online::online_is_hosting(net()) {
            lobby::online_broadcast_lobby(net());
        }
    }
    ok
}

unsafe fn mod_args(module: Ptr, key: Ptr) -> Option<J> {
    unsafe {
        let mut a = context(false, false)?;
        a["mod"] = J::from(string(module)?);
        a["key"] = J::from(string(key)?);
        Some(a)
    }
}

unsafe fn edit_args(action: Ptr, key: Ptr, value: Ptr) -> Option<J> {
    unsafe {
        let action = string(action)?;
        let mut a = context(matches!(action, "set" | "roll"), action == "roll_upgrade")?;
        a["action"] = J::from(action);
        a["key"] = J::from(string(key)?);
        a["value"] = J::from(string(value)?);
        Some(a)
    }
}

pub(crate) extern "C" fn local_profiles_revision() -> u32 {
    profiles::revision()
}

pub(crate) extern "C" fn local_profiles_mods_changed() {
    profiles::dispatch("mods_changed", &J::Null);
}

pub(crate) unsafe extern "C" fn local_profiles_new_id(output: Ptr) -> Ptr {
    unsafe { place(output, profiles::dispatch("id", &J::Null)) }
}

pub(crate) unsafe extern "C" fn local_profiles_has_primary() -> bool {
    unsafe { context(false, false) }
        .and_then(|a| profiles::dispatch("primary", &a))
        .is_some()
}

pub(crate) unsafe extern "C" fn local_profiles_use_primary(id: u32) {
    if let Some(mut a) = unsafe { context(false, false) } {
        a["id"] = J::from(id);
        profiles::dispatch("use_primary", &a);
    }
}

// The manifest is owned by the mod loader. Keep the borrow inside this
// function and pass only owned records to the profile store.
unsafe fn declaration(sid: i32, settings: Ptr, profiles: Ptr) -> Option<J> {
    unsafe fn attribute(element: Ptr, key: &'static CStr) -> Option<String> {
        unsafe {
            let p = nodes::attribute(element, c_text(key));
            if p.is_null() {
                Some(String::new())
            } else {
                Some(CStr::from_ptr(p.cast()).to_str().ok()?.to_owned())
            }
        }
    }
    unsafe {
        let mut valid = true;
        let mut options = Vec::new();
        let mut subs = Vec::new();
        if !settings.is_null() {
            let mut s = nodes::first_named(settings, c_text(c"Setting"));
            while !s.is_null() {
                let mut default = 0i32;
                if !nodes::attribute(s, c_text(c"default")).is_null()
                    && nodes::query_int(s, c_text(c"default"), (&raw mut default).cast()) != 0
                {
                    valid = false;
                }
                let mut choices = Vec::new();
                let mut c = nodes::first_named(s, c_text(c"Choice"));
                while !c.is_null() {
                    let p = nodes::first_text(c);
                    if p.is_null() {
                        valid = false;
                    } else {
                        choices.push(CStr::from_ptr(p.cast()).to_str().ok()?.to_owned());
                    }
                    c = nodes::sibling(c, c_text(c"Choice"));
                }
                options.push(
                    json!({"id":attribute(s,c"key")?, "type":attribute(s,c"type")?,
                    "label":attribute(s,c"label")?, "default":default, "options":choices}),
                );
                s = nodes::sibling(s, c_text(c"Setting"));
            }
        }
        if !profiles.is_null() {
            let mut p = nodes::first_named(profiles, c_text(c"SubProfile"));
            while !p.is_null() {
                subs.push(json!({"id":attribute(p,c"id")?, "toggle":attribute(p,c"active_when")?}));
                p = nodes::sibling(p, c_text(c"SubProfile"));
            }
        }
        Some(json!({"sid":sid, "settings":options, "subs":subs, "invalid":!valid}))
    }
}

pub(crate) unsafe extern "C" fn local_profiles_register_mod(
    sid: i32,
    settings: Ptr,
    subs: Ptr,
) -> bool {
    let args = unsafe { declaration(sid, settings, subs) }
        .unwrap_or_else(|| json!({"sid":sid,"invalid":true}));
    profiles::dispatch("register", &args).is_some()
}

pub(crate) unsafe extern "C" fn local_profiles_get_mod_setting(module: Ptr, key: Ptr) -> i32 {
    unsafe { mod_args(module, key) }
        .and_then(|args| profiles::dispatch("setting", &args))
        .and_then(|v| v.parse().ok())
        .unwrap_or(0)
}

pub(crate) unsafe extern "C" fn local_profiles_set_mod_setting(
    module: Ptr,
    key: Ptr,
    value: i32,
) -> bool {
    unsafe {
        let Some(mut args) = mod_args(module, key) else {
            return false;
        };
        args["value"] = J::from(value);
        publish("set_setting", &args)
    }
}

pub(crate) unsafe extern "C" fn local_profiles_get_data(
    out: Ptr,
    name: Ptr,
    module: Ptr,
    sub: Ptr,
) -> Ptr {
    unsafe {
        let result = mod_args(module, sub).and_then(|mut args| {
            args["name"] = J::from(string(name)?);
            profiles::dispatch("data", &args)
        });
        place(out, result)
    }
}

pub(crate) unsafe extern "C" fn local_profiles_set_data(
    name: Ptr,
    module: Ptr,
    sub: Ptr,
    data: Ptr,
) -> bool {
    unsafe {
        let (Some(mut args), Some(name), Some(value)) =
            (mod_args(module, sub), string(name), string(data))
        else {
            return false;
        };
        args["name"] = J::from(name);
        args["value"] = J::from(value);
        profiles::dispatch("set_data", &args).is_some()
    }
}

pub(crate) unsafe extern "C" fn local_profiles_settings_view(out: Ptr) -> Ptr {
    unsafe {
        place(
            out,
            context(true, false).and_then(|args| profiles::dispatch("settings", &args)),
        )
    }
}

pub(crate) unsafe extern "C" fn local_profiles_view(out: Ptr, name: Ptr) -> Ptr {
    unsafe {
        let result = context(true, true).and_then(|mut args| {
            args["name"] = J::from(string(name)?);
            profiles::dispatch("view", &args)
        });
        place(out, result)
    }
}

pub(crate) unsafe extern "C" fn local_profiles_edit(
    action: Ptr,
    name: Ptr,
    key: Ptr,
    value: Ptr,
) -> bool {
    unsafe {
        let (Some(mut args), Some(name)) = (edit_args(action, key, value), string(name)) else {
            return false;
        };
        args["name"] = J::from(name);
        if args["action"] == "primary" {
            profiles::dispatch("edit", &args).is_some()
        } else {
            publish("edit", &args)
        }
    }
}

pub(crate) extern "C" fn local_profiles_reset_lobby() {
    profiles::dispatch("reset", &J::Null);
}

pub(crate) unsafe extern "C" fn local_profiles_sync_roster() {
    unsafe {
        let owner = net();
        let s = session(owner);
        if s.is_null() {
            return;
        }
        let Some(mut args) = context(false, false) else {
            return;
        };
        // Preserve the roster's original iteration order for assigning the
        // first local profile. Do not borrow name storage across dispatch.
        let Some(people) = roster::collect(s, |seat, row| player(owner, seat.id, row))
            .into_iter()
            .collect::<Option<Vec<_>>>()
        else {
            return;
        };
        args["players"] = J::Array(people);
        let slots = std::pin::pin!(Storage::<24>::new(Some(drop_slots)));
        let ids = slots.create(|p| {
            lobby::online_get_lobby_slots(p, owner);
        });
        args["slots"] = J::Array(
            view::elements::<104>(ids)
                .iter()
                .map(|p| J::from(p.cast::<u32>().read()))
                .collect(),
        );
        let names = profiles::sync(&args);
        view::hash::entries(s.add(online::ONLINE_SESSION_PLAYER_STATES), |e| {
            let id = e.cast::<u32>().read().to_string();
            if let Some(name) = names[id].as_str() {
                let place = e.add(online::PAIR_SECOND_2 + online::PLAYER_STATE_PLAYERNAME);
                (*place.cast::<EngineText>()).set(name.as_bytes());
            }
        });
    }
}

pub(crate) unsafe extern "C" fn local_profiles_set_guest_name(id: u32, name: Ptr) {
    if let Some(name) = unsafe { string(name) } {
        profiles::dispatch("guest", &json!({"id":id,"name":name}));
    }
}
pub(crate) extern "C" fn local_profiles_swap(first: u32, second: u32) {
    profiles::dispatch("swap", &json!({"id":first,"other":second}));
}

pub(crate) unsafe extern "C" fn local_profiles_save_slots(slots: Ptr) {
    let bindings = profiles::bindings();
    let list = unsafe { &mut *slots.cast::<Value>() }.member(b"slots");
    for row in list.elements_mut().into_iter().flatten() {
        if let Some(id) = row.field(b"id").uint()
            && let Some(profile) = bindings[id.to_string()].as_str()
        {
            *row.member(b"profile") = Value::string(profile.as_bytes());
        }
    }
}
pub(crate) unsafe extern "C" fn local_profiles_load_slots(slots: Ptr) {
    if let Some(list) = unsafe { &*slots.cast::<Value>() }
        .field(b"slots")
        .to_serde()
    {
        profiles::dispatch("load", &json!({"slots":list}));
    }
}
pub(crate) unsafe extern "C" fn local_profiles_public_state(out: Ptr) -> Ptr {
    unsafe {
        let owner = net();
        let waiting = view::fields::online_lobby_waiting(owner);
        let state = context(waiting, waiting)
            .map(|mut args| {
                occupied(owner, &mut args);
                profiles::publish(&args)
            })
            .unwrap_or_default();
        out.cast::<Value>().write(state);
        out
    }
}
pub(crate) extern "C" fn local_profiles_rejected(id: u32) {
    profiles::dispatch("reject", &json!({"id":id}));
}
pub(crate) unsafe extern "C" fn local_profiles_receive(state: Ptr) {
    if let Some(state) = unsafe { &*state.cast::<Value>() }.to_serde() {
        profiles::receive(state);
    }
}
pub(crate) unsafe extern "C" fn local_profiles_can_edit(id: u32, actor: u32) -> bool {
    unsafe { permission(net(), id, actor) }
        .and_then(|p| profiles::dispatch("can_edit", &p))
        .is_some()
}
pub(crate) unsafe extern "C" fn local_profiles_can_assign_guest(id: u32, actor: u32) -> bool {
    unsafe { permission(net(), id, actor) }
        .and_then(|p| profiles::dispatch("can_assign", &p))
        .is_some()
}
pub(crate) unsafe extern "C" fn local_profiles_lobby_view(out: Ptr, id: u32, actor: u32) -> Ptr {
    unsafe {
        let result = context(true, false).and_then(|mut args| {
            args["permission"] = permission(net(), id, actor)?;
            args["id"] = J::from(id);
            profiles::dispatch("lobby", &args)
        });
        place(out, result)
    }
}
pub(crate) unsafe extern "C" fn local_profiles_change(
    id: u32,
    action: Ptr,
    key: Ptr,
    value: Ptr,
) -> bool {
    unsafe {
        let owner = net();
        if !online::online_is_hosting(owner) || session(owner).is_null() {
            return false;
        }
        let Some(mut args) = edit_args(action, key, value) else {
            return false;
        };
        args["id"] = J::from(id);
        occupied(owner, &mut args);
        publish("change", &args)
    }
}

// Use exactly the same pool for a fresh map, a local recording and an
// online invite. Only the resulting upgrade IDs leave this machine.
unsafe fn upgrade_pool(owner: Ptr) -> Option<J> {
    let mut args = unsafe { context(false, false) }?;
    if unsafe { online::online_is_hosting(owner) } {
        args["players"] = unsafe { members(owner) }?;
    }
    Some(profiles::pool(&args))
}

pub(super) unsafe fn match_upgrades(owner: Ptr) -> Result<profiles::UpgradePool, String> {
    // SAFETY: the game thread owns the roster through this snapshot.
    let state = unsafe { upgrade_pool(owner) }.ok_or("No active profile catalog.")?;
    serde_json::from_value(state).map_err(|e| e.to_string())
}

pub(crate) unsafe extern "C" fn local_profiles_upgrade_pool(out: Ptr, enabled: Ptr) -> Ptr {
    unsafe {
        let state = upgrade_pool(net());
        enabled
            .cast::<bool>()
            .write(state.as_ref().is_some_and(|s| s["enabled"] == true));
        view::owners::tree(out);
        if let Some(pool) = state.as_ref().and_then(|p| p["pool"].as_array()) {
            for key in pool.iter().filter_map(J::as_str) {
                let placed = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
                let key = placed.create(|p| {
                    EngineText::create(p.cast(), key.as_bytes());
                });
                let mut result = [0usize; 2];
                view::tree_ops::sdk_set_insert(result.as_mut_ptr().cast(), out, key);
            }
        }
        out
    }
}

pub(crate) unsafe extern "C" fn local_profiles_weapon_skin(
    out: Ptr,
    slot: u32,
    category: Ptr,
) -> Ptr {
    unsafe {
        let value = string(category)
            .and_then(|key| profiles::dispatch("skin", &json!({"id":slot,"key":key})));
        place(out, value)
    }
}

pub(crate) unsafe extern "C" fn local_profiles_outfit(out: Ptr, slot: u32, species: Ptr) -> Ptr {
    unsafe {
        let owner = net();
        let solo =
            view::fields::online_single_player_run(owner) && !online::online_is_active(owner);
        let value = string(species).and_then(|key| {
            let mut args = if solo {
                context(false, false)?
            } else {
                J::Null
            };
            args["id"] = J::from(slot);
            args["key"] = J::from(key);
            args["solo"] = J::Bool(solo);
            profiles::dispatch("outfit", &args)
        });
        place(out, value)
    }
}

pub(crate) unsafe extern "C" fn local_profiles_award(
    kind: i32,
    run: Ptr,
    completion: u32,
    winners: Ptr,
) {
    unsafe {
        let owner = net();
        if !online::online_is_hosting(owner) {
            return;
        }
        let (Some(mut args), Some(players), Some(run)) =
            (context(false, false), members(owner), string(run))
        else {
            return;
        };
        args["players"] = players;
        args["kind"] = J::from(kind);
        args["run"] = J::from(run);
        args["completion"] = J::from(completion);
        // No filter means everyone. An explicitly empty filter means no
        // winners, which must never award all the team's profiles.
        if !winners.is_null() {
            args["winners"] = J::from(view::elements::<4>(winners).read_slice::<i32>());
        }
        profiles::dispatch("award", &args);
    }
}
