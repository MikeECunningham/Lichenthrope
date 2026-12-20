// Copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
//! The socket worker is separate from the authoritative tick. Keep pending
//! input in per-player FIFO order, applying only one press edge per tick.
use super::*;

struct Session(Ptr);
impl delivery::Worker for Session {
    fn active(&self) -> bool {
        unsafe { online_is_active(self.0) }
    }
    fn sent(&self) -> u64 {
        unsafe { ffi::atomic_base_load(self.0.add(ONLINE_NET_MSGS_OUT)) }
    }
    fn update(&mut self) {
        unsafe {
            ffi::transport_update(self.0.add(ONLINE_NET));
        }
    }
    fn receive(&mut self) -> i32 {
        unsafe { online_check_new_messages(self.0) }
    }
    fn send(&mut self) {
        unsafe {
            online_send_messages(self.0);
        }
    }
    fn flush(&mut self) {
        unsafe {
            online_flush_delayed_sends(self.0);
        }
    }
    fn collect(&mut self) {
        ffi::global_message_handler().collect();
    }
}

pub(super) unsafe fn pump(online: Ptr) {
    delivery::run(&mut Session(online));
}

pub(super) unsafe fn apply(session: Ptr) {
    unsafe {
        let players = session.add(ONLINE_SESSION_PLAYER_STATES);
        let bindings = session.add(ONLINE_SESSION_BINDING_NAME_MAP);
        view::hash::entries(session.add(ONLINE_SESSION_PLAYER_INPUTS), |entry| {
            let queue = entry.add(PAIR_SECOND_22);
            if view::list::empty(queue) {
                return;
            }
            let Some(owner) = view::hash::Key::Unsigned.pair(players, entry.add(PAIR_FIRST_15))
            else {
                return;
            };
            let controller = ffi::input_get_controller(
                ffi::input_instance(),
                owner
                    .add(PAIR_SECOND_2 + PLAYER_STATE_CONTROLLER_ID)
                    .cast::<i32>()
                    .read(),
            );
            if controller.is_null() {
                return;
            }
            let keys = controller.add(PLAYER_INPUT_KEY_DOWN);
            let mut counts = [-1; 256];
            view::list_ops::retain_messages(queue, |handle| {
                let message = online_message_ref_get_data(handle);
                if message.is_null() {
                    return false;
                }
                let mut command = crate::online::message::player_input_message::read(message);
                let Some(binding) =
                    view::tree::lookup::Key::Byte.pair(bindings, &raw mut command.binding)
                else {
                    return false;
                };
                let key = ffi::map_at_4(keys, binding.add(PAIR_SECOND_23));
                // A deferred edge retains its message handle for the next tick.
                !delivery::key_apply(
                    &mut counts,
                    command.binding,
                    command.count,
                    command.depth_count,
                    command.depth,
                    &mut *key.cast::<delivery::Key>(),
                )
            });
        });
    }
}
