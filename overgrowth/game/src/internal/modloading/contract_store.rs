//! Commit validated options to the SDK layout shared by network, script
//! and save callbacks. Field offsets and node widths are checked at build time.
use super::*;
use crate::{
    calls::with_text,
    view::tree::{lookup::Key, mutation::Ops},
};

unsafe extern "C" fn create_rule(dst: Ptr, key: Ptr, value: Ptr) {
    unsafe {
        text::copy(dst, key);
        dst.add(32).cast::<f64>().write(value.cast::<f64>().read());
    }
}
const RULES: Ops = Ops::owned(72, 32, create_rule, text::destroy);

/// The borrowed slot must be an initialized session, never a moved-from
/// vector element. Children are released in C++ declaration-reverse order.
pub(in super::super) unsafe extern "C" fn destroy(dst: Ptr) {
    unsafe {
        RULES.free(dst.add(SESSION_CONTRACT_RULES));
        let settings = dst.add(SESSION_CONTRACT_LOBBY_SETTINGS);
        for setting in view::elements::<280>(settings).iter() {
            view::release::lobby_setting(setting);
        }
        view::owners::free(settings);
        let adapters = dst.add(SESSION_CONTRACT_ADAPTERS);
        for adapter in view::elements::<72>(adapters).iter() {
            view::release::online_adapter(adapter);
        }
        view::owners::free(adapters);
        text::destroy(dst.add(SESSION_CONTRACT_FEATURE));
        text::destroy(dst.add(SESSION_CONTRACT_SAVE_VERSION));
        text::destroy(dst.add(SESSION_CONTRACT_NETWORK_VERSION));
    }
}

pub(in super::super) unsafe fn reset(dst: Ptr) {
    unsafe {
        destroy(dst);
        view::initial::session_contract(dst);
    }
}

unsafe fn set(dst: Ptr, name: &[u8]) {
    unsafe {
        text::assign_n(dst, name.as_ptr().cast_mut(), name.len() as u64);
    }
}

unsafe fn setting(dst: Ptr, val: &Setting<'_>) {
    unsafe {
        view::initial::lobby_setting(dst);
        for (field, bytes) in [
            (LOBBY_SETTING_KEY, val.key),
            (LOBBY_SETTING_LABEL, val.label),
            (LOBBY_SETTING_DESCRIPTION, val.description),
            (LOBBY_SETTING_MODES, val.modes),
            (LOBBY_SETTING_DEPENDS_ON, val.dependency),
            (LOBBY_SETTING_PLACEMENT, val.placement),
            (LOBBY_SETTING_PATH, val.path),
        ] {
            set(dst.add(field), bytes);
        }
        view::vector::collect::<32, _>(
            dst.add(LOBBY_SETTING_CHOICES),
            &val.choices,
            |slot, label| text::from_bytes(slot, label.as_ptr().cast_mut(), label.len() as u64),
        );
        dst.add(LOBBY_SETTING_ALL_MODE_CHOICES)
            .cast::<usize>()
            .write(val.common);
        dst.add(LOBBY_SETTING_DEFAULT_VALUE)
            .cast::<i32>()
            .write(val.default);
        dst.add(LOBBY_SETTING_EVEN_TEAM_DEFAULT)
            .cast::<i32>()
            .write(val.even_default);
        dst.add(LOBBY_SETTING_LIVE).cast::<bool>().write(val.live);
        dst.add(LOBBY_SETTING_TRAIT)
            .cast::<bool>()
            .write(val.is_trait);
    }
}

pub(super) unsafe fn publish(dst: Ptr, contract: &Contract<'_>) {
    unsafe {
        reset(dst);
        set(dst.add(SESSION_CONTRACT_NETWORK_VERSION), contract.network);
        set(dst.add(SESSION_CONTRACT_SAVE_VERSION), contract.save);
        set(dst.add(SESSION_CONTRACT_FEATURE), contract.feature);
        view::vector::collect::<72, _>(
            dst.add(SESSION_CONTRACT_ADAPTERS),
            &contract.adapters,
            |slot, row| {
                view::initial::online_adapter(slot);
                set(slot.add(ONLINE_ADAPTER_MOD_ID), row.id);
                set(slot.add(ONLINE_ADAPTER_VERSION), row.version);
                slot.add(ONLINE_ADAPTER_HOST_LEVEL_HOOKS)
                    .cast::<bool>()
                    .write(row.host_hooks)
            },
        );
        view::vector::collect::<280, _>(
            dst.add(SESSION_CONTRACT_LOBBY_SETTINGS),
            &contract.settings,
            |slot, row| setting(slot, row),
        );
        let rules = dst.add(SESSION_CONTRACT_RULES);
        for (name, value) in &contract.rules {
            with_text(name, |key| {
                RULES.insert(
                    Key::Text,
                    NULL,
                    rules,
                    key,
                    std::ptr::from_ref(value).cast_mut().cast(),
                    false,
                )
            })
        }
    }
}
