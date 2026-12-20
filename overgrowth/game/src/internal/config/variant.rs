// SPDX-License-Identifier: Apache-2.0
//! SDK StringVariant owns one text object, with no tag or other payload.
//! Only ownership and allocation cross the SDK boundary.
pub(crate) mod number;
use super::{CONFIG_HAS_CHANGED_SINCE_SAVE, CONFIG_MAP, CONFIG_VAL_DATA, STRING_VARIANT_DATA, ffi};
use crate::{Ptr, Storage, text};

const _: () = assert!(STRING_VARIANT_DATA == 0);

pub(crate) unsafe extern "C" fn raw(value: Ptr) -> Ptr {
    value
}
pub(crate) unsafe extern "C" fn integer(value: Ptr) -> i32 {
    number::integer(unsafe { text::bytes(value) })
}
pub(crate) unsafe extern "C" fn boolean(value: Ptr) -> bool {
    unsafe { integer(value) == 1 }
}
pub(crate) unsafe extern "C" fn float(value: Ptr) -> f32 {
    number::float(unsafe { text::bytes(value) })
}
pub(crate) unsafe extern "C" fn double(value: Ptr) -> f64 {
    number::double(unsafe { text::bytes(value) })
}
pub(crate) unsafe fn create(dst: Ptr, value: &str) {
    unsafe { text::from_bytes(dst, value.as_ptr().cast_mut(), value.len() as u64) }
}
unsafe fn write(dst: Ptr, value: &str) -> Ptr {
    unsafe { text::assign_n(dst, value.as_ptr().cast_mut(), value.len() as u64) }
}
pub(crate) unsafe extern "C" fn init_bool(dst: Ptr, value: bool) {
    unsafe { create(dst, if value { "1" } else { "0" }) }
}
pub(crate) unsafe extern "C" fn assign_bool(dst: Ptr, value: bool) -> Ptr {
    unsafe { write(dst, if value { "1" } else { "0" }) }
}
pub(crate) unsafe extern "C" fn assign_int(dst: Ptr, value: i32) -> Ptr {
    unsafe { write(dst, &value.to_string()) }
}
pub(crate) unsafe extern "C" fn init_float(dst: Ptr, value: f32) {
    unsafe { create(dst, &number::display(value)) }
}
pub(crate) unsafe extern "C" fn assign_float(dst: Ptr, value: f32) -> Ptr {
    unsafe { write(dst, &number::display(value)) }
}

unsafe fn entry(config: Ptr, owned_key: Ptr) -> Ptr {
    unsafe {
        *config.add(CONFIG_HAS_CHANGED_SINCE_SAVE).cast::<bool>() = true;
        ffi::map_at(config.add(CONFIG_MAP), owned_key).add(CONFIG_VAL_DATA)
    }
}

// The map can move from the key on insertion. GetRef takes its key by
// value even when the caller passes a reference to an existing setting.
pub(crate) unsafe extern "C" fn get_ref(config: Ptr, key: Ptr) -> Ptr {
    let key_copy = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
    unsafe { entry(config, key_copy.create(|out| text::copy(out, key))) }
}
pub(crate) unsafe extern "C" fn get_ref_c(config: Ptr, key: Ptr) -> Ptr {
    let key_copy = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
    unsafe { entry(config, key_copy.create(|out| text::from_c(out, key))) }
}

// Called during startup, before a scene or a replay timeline exists. Match
// HasKey's handling of persisted settings while reading the effective value
// through operator[] (which can see hidden overrides).
unsafe fn setting(key: Ptr, fallback: Option<i32>) -> i32 {
    unsafe {
        let config = ffi::global_config();
        let storage = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let name = storage.create(|out| text::from_c(out, key));
        if let Some(default) = fallback
            && !super::config_has_key_2(config, name)
        {
            return default;
        }
        integer(super::config_at(config, name))
    }
}

/// Read on the owner after loading the configuration and before spawning
/// workers. Jobs never borrow the runtime's mutable configuration table.
pub(crate) unsafe fn worker_settings(fallback: i32) -> (i32, bool) {
    unsafe {
        (
            setting(crate::c_text(c"jobs"), Some(fallback)),
            setting(crate::c_text(c"physics_jobs"), Some(1)) == 1,
        )
    }
}

// Optional integrations still read flags via C. An absent setting should
// be an opt-in for diagnostics and an opt-out for the server listing.
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_config_flag(key: Ptr, default_on: bool) -> bool {
    unsafe { setting(key, default_on.then_some(1)) == 1 }
}
