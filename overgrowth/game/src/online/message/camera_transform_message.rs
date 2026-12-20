//! Compact and legacy camera packets for the state-sync transport.
// Copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

use super::wire::{self, Camera};
use crate::{Ptr, graphics::camera, movement::Vec3, online::online, services, view};
use std::mem::offset_of;

const SESSION: usize = 2736;
const PLAYERS: usize = 448;
const PLAYER_VALUE: usize = 8;
const PEER_ID: usize = 4;
const CAMERA_ID: usize = 68;

#[repr(C)]
struct View {
    reliable: bool,
    category: i32,
    pose: Camera,
    compact: bool,
    valid: bool,
}
const _: () = {
    assert!(size_of::<View>() == 72 && size_of::<Camera>() == 60);
    assert!(offset_of!(View, category) == 4 && offset_of!(View, pose) == 8);
    assert!(offset_of!(View, compact) == 68 && offset_of!(View, valid) == 69);
    assert!(offset_of!(Camera, position) == 0 && offset_of!(Camera, flat) == 12);
    assert!(offset_of!(Camera, facing) == 24 && offset_of!(Camera, up) == 36);
    assert!(
        offset_of!(Camera, x) == 48
            && offset_of!(Camera, y) == 52
            && offset_of!(Camera, player) == 56
    );
};

pub(super) unsafe extern "C" fn init(
    out: Ptr,
    position: Vec3,
    flat: Vec3,
    facing: Vec3,
    up: Vec3,
    x: f32,
    y: f32,
    player: u32,
    compact: bool,
) {
    unsafe {
        out.cast::<View>().write(View {
            reliable: false,
            category: 1,
            pose: Camera {
                position,
                flat,
                facing,
                up,
                x,
                y,
                player,
            },
            compact,
            valid: true,
        });
    }
}

pub(crate) unsafe fn camera_transform_message_serialize(object: Ptr) -> wire::Writer {
    let view = unsafe { &*object.cast::<View>() };
    wire::write_view(&view.pose, view.compact)
}

pub(crate) unsafe fn camera_transform_message_deserialize(object: Ptr, data: wire::Reader<'_>) {
    unsafe {
        let view = &mut *object.cast::<View>();
        let camera = wire::camera(data);
        view.valid = camera.is_some();
        if let Some(pose) = camera {
            view.pose = pose;
        }
    }
}

fn warn(message: &std::ffi::CStr) {
    crate::logging::Line::new(8, b"on", b"camera_transform_message.rs", line!() as i32)
        .bytes(message.to_bytes())
        .newline();
}

pub(crate) unsafe extern "C" fn camera_transform_message_execute(_: Ptr, object: Ptr, from: u8) {
    unsafe {
        let view = &*object.cast::<View>();
        let online = services::online_instance();
        if !view.valid || !online::online_is_hosting(online) {
            return;
        }
        let session = online.add(SESSION).cast::<Ptr>().read();
        if session.is_null() {
            return;
        }
        // Resolve the player again at execution. A seat can move between
        // peers while the receive queue is in flight.
        let mut pose = view.pose;
        let player = view::hash::Key::Unsigned
            .pair(session.add(PLAYERS), (&raw mut pose.player).cast())
            .map(|pair| pair.add(PLAYER_VALUE))
            .filter(|state| state.add(PEER_ID).read() == from);
        let Some(player) = player else {
            warn(c"Ignoring camera from a peer that no longer owns the player");
            return;
        };
        let id = player.add(CAMERA_ID).cast::<i32>().read();
        let target = camera::active::get(id);
        if target.is_null() {
            let message = std::ffi::CString::new(format!(
                "Ignoring unavailable camera {id} from peer {from}"
            ))
            .unwrap();
            warn(&message);
            return;
        }
        camera::camera_set_pos(target, (&raw mut pose.position).cast());
        camera::camera_set_flat_facing(target, (&raw mut pose.flat).cast());
        camera::camera_set_facing(target, (&raw mut pose.facing).cast());
        camera::camera_set_up(target, (&raw mut pose.up).cast());
        camera::camera_set_x_rotation(target, pose.x);
        camera::camera_set_y_rotation(target, pose.y);
    }
}

pub(crate) unsafe extern "C" fn camera_transform_message_construct(out: Ptr) -> Ptr {
    unsafe {
        init(
            out,
            Vec3::ZERO,
            Vec3::ZERO,
            Vec3::ZERO,
            Vec3::ZERO,
            0.,
            0.,
            0,
            false,
        );
    }
    out
}
pub(crate) unsafe extern "C" fn camera_transform_message_destroy(_: Ptr) {}
