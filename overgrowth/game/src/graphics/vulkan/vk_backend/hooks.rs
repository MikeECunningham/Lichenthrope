//! Ordered, per-device render hooks. Modules register at first use. Reopening
//! a device must not inherit the previous device's "already registered" flags.
// SPDX-License-Identifier: Apache-2.0
// Only stores typed entry points. Invocation requires a live device.
use std::cell::Cell;

#[derive(Clone, Copy)]
pub(crate) enum Owner {
    Textures,
    Drawing,
    Programs,
    Queries,
    Tracing,
    Denoising,
}
const COUNT: usize = Owner::Denoising as usize + 1;
#[derive(Default, Copy, Clone)]
struct Hooks {
    owners: u8,
    len: usize,
    actions: [Option<Callbacks>; COUNT],
}
#[derive(Clone, Copy)]
struct Callbacks {
    stop: Callback,
    begin: Option<Callback>,
}
pub(crate) type Callback = unsafe extern "C" fn();
thread_local! {
    static HOOKS:Cell<Hooks>=Cell::new(Hooks::default());
    static RECOVER:Cell<Option<Callback>>=const{Cell::new(None)};
}

pub(crate) fn register(owner: Owner, stop: Callback, begin: Option<Callback>) {
    HOOKS.with(|slot| {
        let mut hooks = slot.get();
        let bit = 1u8 << (owner as u8);
        if hooks.owners & bit == 0 {
            hooks.owners |= bit;
            hooks.actions[hooks.len] = Some(Callbacks { stop, begin });
            hooks.len += 1;
            slot.set(hooks);
        }
    });
}

pub(crate) fn on_fatal(restore: Callback) {
    RECOVER.set(Some(restore));
}
pub(super) fn take_recovery() -> Option<Callback> {
    RECOVER.take()
}
pub(super) fn begin() -> impl Iterator<Item = Callback> {
    HOOKS
        .get()
        .actions
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.begin)
}
pub(super) fn shutdown() -> impl Iterator<Item = Callback> {
    RECOVER.set(None);
    HOOKS
        .take()
        .actions
        .into_iter()
        .flatten()
        .map(|entry| entry.stop)
}

#[cfg(test)]
mod tests {
    use super::*;
    extern "C" fn action() {}
    #[test]
    fn scopes_registration_to_one_device() {
        for _ in 0..2 {
            on_fatal(action);
            register(Owner::Textures, action, Some(action));
            register(Owner::Textures, action, Some(action));
            register(Owner::Tracing, action, None);
            assert_eq!(begin().count(), 1);
            assert_eq!(shutdown().count(), 2);
            assert!(take_recovery().is_none());
            assert_eq!(begin().count(), 0);
        }
    }
}
