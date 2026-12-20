//! Remote command ownership and dispatch for Overdone's ordinary lobbies.
// Copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

#[rustfmt::skip]
#[path="bindings/player_input_message.rs"]
mod ffi;
use super::wire::{self, Command};
use crate::{Ptr, Storage, c_text, online::online::online_get_bind_id, text, view};
use std::mem::offset_of;

const ONLINE_ONLINE_SESSION: usize = 2736;
const ONLINE_SESSION_PLAYER_STATES: usize = 448;
const PAIR_SECOND: usize = 8;
const PLAYER_STATE_PEER_ID: usize = 4;
const ONLINE_SESSION_BINDING_NAME_MAP: usize = 944;
const ONLINE_SESSION_PLAYER_INPUTS: usize = 504;

#[repr(C)]
struct InputMessage {
    reliable: bool,
    category: i32,
    command: Command,
}
const _: () = {
    assert!(size_of::<InputMessage>() == 24);
    assert!(offset_of!(InputMessage, category) == 4);
    assert!(offset_of!(InputMessage, command) == 8);
    assert!(offset_of!(Command, depth) == 0 && offset_of!(Command, depth_count) == 4);
    assert!(offset_of!(Command, count) == 6 && offset_of!(Command, binding) == 8);
    assert!(offset_of!(Command, player) == 12);
};

pub(super) unsafe extern "C" fn init(
    mem: Ptr,
    depth: f32,
    depth_count: u16,
    count: u16,
    binding: u8,
    player: u32,
) {
    unsafe {
        mem.cast::<InputMessage>().write(InputMessage {
            reliable: true,
            category: 1,
            command: Command {
                depth,
                depth_count,
                count,
                binding,
                player,
            },
        });
    }
}

/// Read before releasing the message reference or touching the input table.
pub(crate) unsafe fn read(mem: Ptr) -> Command {
    unsafe { (*mem.cast::<InputMessage>()).command }
}

pub(crate) unsafe fn player_input_message_serialize(object: Ptr) -> wire::Writer {
    unsafe { wire::write_command(&read(object)) }
}

pub(crate) unsafe fn player_input_message_deserialize(object: Ptr, data: wire::Reader<'_>) {
    unsafe {
        let command = &mut (*object.cast::<InputMessage>()).command;
        if let Some(decoded) = wire::command(data) {
            *command = decoded;
        } else {
            // The SDK returns void. Failed decodes must invalidate the entire
            // command even when the pool entry held a valid input before.
            command.depth = f32::NAN;
        }
    }
}

pub(crate) unsafe extern "C" fn player_input_message_execute(
    reference: Ptr,
    object: Ptr,
    from: u8,
) {
    unsafe {
        let online = ffi::online_instance();
        let session = online.add(ONLINE_ONLINE_SESSION).cast::<Ptr>().read();
        if session.is_null() || !ffi::online_is_hosting(online) {
            return;
        }
        let mut command = read(object);
        let player = (&raw mut command.player).cast();
        let Some(owner) =
            view::hash::Key::Unsigned.pair(session.add(ONLINE_SESSION_PLAYER_STATES), player)
        else {
            return;
        };
        let peer = owner.add(PAIR_SECOND + PLAYER_STATE_PEER_ID).read();
        let names = session.add(ONLINE_SESSION_BINDING_NAME_MAP);
        let known = view::tree::lookup::Key::Byte
            .pair(names, &raw mut command.binding)
            .is_some();
        let key = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let quit = online_get_bind_id(
            online,
            key.create(|out| {
                text::from_c(out, c_text(c"quit"));
            }),
        );
        if wire::command_allowed(
            true,
            peer.into(),
            from,
            known,
            command.binding,
            quit,
            command.depth,
        ) {
            let queue = ffi::unordered_map_at(session.add(ONLINE_SESSION_PLAYER_INPUTS), player);
            ffi::list_push_back(queue, reference);
        }
    }
}

pub(crate) unsafe extern "C" fn player_input_message_construct(mem: Ptr) -> Ptr {
    unsafe {
        init(mem, 0., 0, 0, 0, 0);
    }
    mem
}
pub(crate) unsafe extern "C" fn player_input_message_destroy(_: Ptr) {}
