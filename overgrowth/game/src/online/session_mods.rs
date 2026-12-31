//! Online/session_mods from Overdone. Modified and translated to Rust.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

//! The host supplies their active mods and the game supplies two runtime
//! providers. The registry owns negotiation, publication, transfer and restore.
pub mod registry;

use crate::{
    Ptr, Storage,
    internal::modloading::session_contracts,
    json::jsoncpp::{Value, reader, writer},
    online::{
        challenge_runtime::{
            online_mode_challenge_payload, online_receive_mode_challenge,
            online_reset_mode_challenge,
        },
        friendly_progression::{
            friendly_progression_new_session, friendly_progression_restore,
            friendly_progression_set_saved_profile_run, friendly_progression_snapshot,
        },
        lobby::online_can_adopt_local_session,
        message::outgoing::send_lobby_control,
        online::{online_is_ctf, online_is_hosting, online_is_survival_mode},
    },
    services::online_instance,
    text,
};
use registry::{Engine, Runtime};
use std::mem::MaybeUninit;

use super::host_values::with_string;

// Only used from the engine thread. No raw pointers are kept across calls.
struct Game;
impl Engine for Game {
    fn snapshot(&mut self, feature: Runtime, network: bool) -> Value {
        unsafe {
            match feature {
                Runtime::Progression => {
                    let mut state = MaybeUninit::<Value>::uninit();
                    friendly_progression_snapshot(state.as_mut_ptr().cast(), network);
                    state.assume_init()
                }
                Runtime::Scaling => {
                    let payload = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
                    let data =
                        payload.create(|dst| online_mode_challenge_payload(dst, online_instance()));
                    let mut state = Value::default();
                    let _ = reader::decode(text::bytes(data), &mut state, false);
                    state
                }
            }
        }
    }
    fn apply(&mut self, feature: Runtime, section: &Value, validate: bool) -> bool {
        unsafe {
            match feature {
                Runtime::Progression => friendly_progression_restore(
                    std::ptr::from_ref(section).cast_mut().cast(),
                    validate,
                ),
                Runtime::Scaling => with_string(&writer::encode(section, false), |s| {
                    online_receive_mode_challenge(online_instance(), s, validate)
                }),
            }
        }
    }
    fn reset(&mut self, feature: Runtime) {
        unsafe {
            match feature {
                Runtime::Progression => friendly_progression_new_session(false),
                Runtime::Scaling => online_reset_mode_challenge(online_instance()),
            }
        }
    }
    fn resume(&mut self, run: &str) {
        unsafe {
            with_string(run.as_bytes(), |s| {
                friendly_progression_set_saved_profile_run(s)
            });
        }
    }
    fn send(&mut self, bytes: &[u8]) {
        unsafe {
            with_string(bytes, |s| send_lobby_control(online_instance(), s));
        }
    }
}

pub(crate) unsafe fn session_mods_snapshot(scope: i32) -> Value {
    // SAFETY: session snapshots run synchronously on the game thread.
    // No references to the registry or world escape in the returned tree.
    unsafe {
        let net = online_instance();
        session_contracts(None).snapshot(
            scope,
            online_is_survival_mode(net),
            online_is_ctf(net),
            &mut Game,
        )
    }
}

/// Validate the saved contract before binding the successor's listener.
pub(super) unsafe fn accept_handoff(saved: &serde_json::Value) -> bool {
    let mut doc = Value::default();
    reader::decode(saved.to_string().as_bytes(), &mut doc, false).is_ok()
        && unsafe { session_contracts(None) }
            .validate(&doc, registry::HANDOFF, false, &mut Game)
            .is_ok()
}

pub(crate) unsafe extern "C" fn session_mods_validate(mods: Ptr, scope: i32, error: Ptr) -> bool {
    unsafe {
        match session_contracts(None).validate(&*mods.cast(), scope, false, &mut Game) {
            Ok(()) => true,
            Err(mut e) => {
                text::assign_n(error, e.as_mut_ptr(), e.len() as u64);
                false
            }
        }
    }
}

pub(crate) unsafe extern "C" fn session_mods_restore(mods: Ptr, scope: i32) {
    unsafe { session_contracts(None).restore(&*mods.cast(), scope, &mut Game) }
}

pub(crate) unsafe extern "C" fn session_mods_restore_gameplay(save: Ptr) {
    unsafe { session_contracts(None).restore_gameplay(&*save.cast(), &mut Game) }
}

pub(crate) unsafe extern "C" fn session_mods_receive_update(mods: Ptr) -> bool {
    unsafe { session_contracts(None).update(&*mods.cast(), &mut Game) }
}

pub(crate) unsafe extern "C" fn session_mods_publish_feature(feature: Ptr) {
    unsafe {
        if online_is_hosting(online_instance()) {
            session_contracts(None).publish(text::bytes(feature), &mut Game);
        }
    }
}

pub(crate) unsafe extern "C" fn session_mods_clear() {
    registry::clear();
}

pub(crate) unsafe extern "C" fn session_mods_get_data(output: Ptr, id: Ptr) -> Ptr {
    unsafe {
        let id = text::bytes(id);
        let mut data = session_contracts(Some(id)).get(id);
        text::from_bytes(output, data.as_mut_ptr(), data.len() as u64);
        output
    }
}

unsafe fn authority() -> (bool, bool) {
    unsafe {
        let net = online_instance();
        let hosting = online_is_hosting(net);
        let local = !hosting
            && online_can_adopt_local_session(net)
            && crate::view::fields::engine_is_level_loaded(crate::main::engine::engine_instance());
        (hosting, local)
    }
}

pub(crate) unsafe extern "C" fn session_mods_set_data(id: Ptr, json: Ptr) -> bool {
    unsafe {
        let (hosting, local) = authority();
        if !hosting && !local {
            return false;
        }
        let id = text::bytes(id);
        session_contracts(Some(id)).set(id, text::bytes(json), hosting, local, &mut Game)
    }
}

pub(crate) unsafe extern "C" fn set_stat_modifier(
    id: Ptr,
    slot: u32,
    stat: Ptr,
    ranks: i32,
) -> bool {
    unsafe {
        let id = text::bytes(id);
        session_contracts(Some(id)).set_modifier(
            id,
            slot,
            text::bytes(stat),
            ranks,
            authority(),
            &mut Game,
        )
    }
}

pub(crate) unsafe extern "C" fn stat_modifier(id: Ptr, slot: u32, stat: Ptr) -> i32 {
    unsafe { registry::modifiers::adjustment(text::bytes(id), slot, text::bytes(stat)) }
}

pub(crate) unsafe extern "C" fn stat_rank(slot: u32, stat: Ptr) -> i32 {
    unsafe {
        let Some(index) = registry::modifiers::index(text::bytes(stat)) else {
            return -1;
        };
        if slot == u32::MAX {
            return -1;
        }
        super::friendly_progression::effective_ranks(slot)[index]
    }
}

pub(crate) unsafe extern "C" fn wallet_balance(
    id: Ptr,
    currency: Ptr,
    owner: Ptr,
    pending: bool,
) -> f64 {
    unsafe {
        let account = [id, currency, owner].map(|v| text::bytes(v));
        session_contracts(Some(account[0])).balance(account, pending)
    }
}

unsafe fn transaction(id: Ptr, currency: Ptr, owner: Ptr, action: registry::Action) -> bool {
    unsafe {
        let (hosting, local) = authority();
        let account = [id, currency, owner].map(|v| text::bytes(v));
        session_contracts(Some(account[0])).transact(account, action, hosting, local, &mut Game)
    }
}

pub(super) unsafe fn credit_income(id: &[u8], currency: &[u8], slot: u32, amount: f64) -> bool {
    unsafe {
        let (hosting, local) = authority();
        session_contracts(Some(id)).transact(
            [id, currency, slot.to_string().as_bytes()],
            registry::Action::Credit(amount, false),
            hosting,
            local,
            &mut Game,
        )
    }
}

pub(crate) unsafe extern "C" fn wallet_credit(
    id: Ptr,
    currency: Ptr,
    owner: Ptr,
    amount: f64,
    pending: bool,
) -> bool {
    unsafe {
        transaction(
            id,
            currency,
            owner,
            registry::Action::Credit(amount, pending),
        )
    }
}

pub(crate) unsafe extern "C" fn wallet_spend(
    id: Ptr,
    currency: Ptr,
    owner: Ptr,
    amount: f64,
) -> bool {
    unsafe { transaction(id, currency, owner, registry::Action::Spend(amount)) }
}

pub(crate) unsafe extern "C" fn wallet_lose(
    id: Ptr,
    currency: Ptr,
    owner: Ptr,
    amount: f64,
    use_held: bool,
) -> bool {
    unsafe {
        transaction(
            id,
            currency,
            owner,
            registry::Action::Lose(amount, use_held),
        )
    }
}

pub(crate) unsafe extern "C" fn wallet_commit(id: Ptr, currency: Ptr, owner: Ptr) -> bool {
    unsafe { transaction(id, currency, owner, registry::Action::Commit) }
}

pub(crate) unsafe extern "C" fn wallet_discard(id: Ptr, currency: Ptr, owner: Ptr) -> bool {
    unsafe { transaction(id, currency, owner, registry::Action::Discard) }
}

pub(crate) unsafe extern "C" fn session_mods_keep_lobby_edits(mods: Ptr) {
    unsafe { session_contracts(None).shop(&mut *mods.cast(), false, &mut Game) }
}

pub(crate) unsafe extern "C" fn session_mods_close_legacy_round_shop(mods: Ptr) {
    unsafe { session_contracts(None).shop(&mut *mods.cast(), true, &mut Game) }
}

pub(crate) unsafe extern "C" fn session_mods_migrate_save(save: Ptr) {
    unsafe {
        use super::session_saves::archive::{LegacyMods, migrate_card};
        let save = &mut *save.cast::<Value>();
        let mut legacy = LegacyMods::default();
        if save.field_int(b"version") == 1 {
            let mut challenge = save.member(b"rules").member(b"challenge").clone();
            challenge.remove_key(b"modes");
            let providers = session_contracts(None);
            legacy.scaling = providers.0.iter().any(|p| p.id == "og-online-scaling");
            legacy.progression = providers.0.iter().any(|p| p.id == "og-online-progression");
            legacy.challenge_valid = Game.apply(Runtime::Scaling, &challenge, true);
            legacy.ledger_valid =
                Game.apply(Runtime::Progression, save.member(b"progression"), true);
        }
        // Preserve exact numeric representations in world and roster. The
        // provider migrations only transform metadata and mod payloads.
        let world = save.remove_key(b"world").unwrap_or_default();
        let slots = save.remove_key(b"slots").unwrap_or_default();
        let mut migrated = Value::default();
        if migrate_card(&writer::encode(save, false), legacy)
            .is_some_and(|b| reader::decode(&b, &mut migrated, false).is_ok())
        {
            *save = migrated;
        } else {
            *save.member(b"session_mods") = Value::default();
        }
        *save.member(b"world") = world;
        *save.member(b"slots") = slots;
    }
}
