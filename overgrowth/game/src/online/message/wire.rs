// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
//! Control, view and bundle messages used by the native transport.
//! Writers own their buffers. Borrowed message fields never outlive
//! message dispatch. Field names, integer widths and order are wire ABI.

#[path = "wire/host_greeting.rs"]
pub(crate) mod host_greeting;
#[path = "wire/messages.rs"]
pub(super) mod messages;
use crate::movement::Vec3;
use std::{
    ffi::CStr,
    ptr::{from_mut, from_ref},
};

type Raw = *mut u8;
#[path = "wire/document.rs"]
pub(crate) mod document;
pub(crate) use document::{Builder as Writer, Group as Reader, Packet};
use document::{Field, MAX_BYTES, Value};

#[derive(Clone, Copy, Default, Debug, PartialEq)]
#[repr(C)]
pub struct Command {
    pub(crate) depth: f32,
    pub(crate) depth_count: u16,
    pub(crate) count: u16,
    pub(crate) binding: u8,
    pub(crate) player: u32,
}

pub(super) fn write_command(c: &Command) -> Writer {
    let mut object = Writer::object();
    object.set(c"depth", c.depth);
    object.set(c"depth_count", c.depth_count);
    object.set(c"count", c.count);
    object.set(c"id", c.binding);
    object.set(c"player_id", c.player);
    object
}

pub(super) fn command(object: Reader<'_>) -> Option<Command> {
    let depth = object.get::<f32>(c"depth")?;
    if !depth.is_finite() {
        return None;
    }
    Some(Command {
        depth,
        depth_count: object.get(c"depth_count")?,
        count: object.get(c"count")?,
        binding: object.get(c"id")?,
        player: object.get(c"player_id")?,
    })
}

pub(super) fn command_allowed(
    host: bool,
    owner: i32,
    peer: u8,
    known: bool,
    binding: u8,
    quit: u8,
    depth: f32,
) -> bool {
    host && owner == peer as i32 && known && binding != quit && depth.is_finite()
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
#[repr(C)]
pub struct Camera {
    pub(crate) position: Vec3,
    pub(crate) flat: Vec3,
    pub(crate) facing: Vec3,
    pub(crate) up: Vec3,
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) player: u32,
}

const AXES: [&CStr; 4] = [c"position", c"flat_facing", c"facing", c"up"];

pub(super) fn write_view(view: &Camera, compact: bool) -> Writer {
    let mut object = Writer::object();
    let vectors = [view.position, view.flat, view.facing, view.up];
    if compact {
        let mut values = [0.; 14];
        for (out, v) in values.as_chunks_mut::<3>().0.iter_mut().zip(vectors) {
            out.copy_from_slice(&[v.0, v.1, v.2]);
        }
        values[12] = view.x;
        values[13] = view.y;
        object.set(c"player_id", view.player);
        object.floats(c"p", &values);
    } else {
        for (name, v) in AXES.into_iter().zip(vectors) {
            object.floats(name, &[v.0, v.1, v.2]);
        }
        object.set(c"x_rotation", view.x);
        object.set(c"y_rotation", view.y);
        object.set(c"player_id", view.player);
    }
    object
}

pub(super) fn camera(object: Reader<'_>) -> Option<Camera> {
    let player = object.get(c"player_id")?;
    let mut v = [0.; 14];
    if let Some(pose) = object.list(c"p") {
        if pose.count != 14 {
            return None;
        }
        v = pose.floats()?;
    } else {
        for (name, dst) in AXES.into_iter().zip(v.as_chunks_mut::<3>().0) {
            dst.copy_from_slice(&object.list(name)?.floats::<3>()?);
        }
        v[12] = object.get(c"x_rotation")?;
        v[13] = object.get(c"y_rotation")?;
    }
    if v.iter().any(|f| !f.is_finite()) {
        return None;
    }
    let vec = |i: usize| Vec3(v[i], v[i + 1], v[i + 2]);
    Some(Camera {
        position: vec(0),
        flat: vec(3),
        facing: vec(6),
        up: vec(9),
        x: v[12],
        y: v[13],
        player,
    })
}

// Each worker reuses its own scratch space. Nothing native lives in the
// Online singleton or in the replay/checkpoint graph.
#[path = "wire/compression.rs"]
pub(crate) mod compression;

pub(crate) mod checks {
    use super::super::delivery::{
        self, Key, Route, audience, host_only, key_apply, key_changed, route,
    };
    use super::super::kind::PacketKind;
    pub(crate) fn greeting_round_trip_and_bounds() {
        super::host_greeting::greeting_round_trip_and_bounds()
    }
    use super::*;

    fn packet() -> Packet {
        let cmd = Command {
            depth: 0.5,
            depth_count: 0xaffe,
            count: 3,
            binding: 120,
            player: 1001,
        };
        write_command(&cmd).packet(PacketKind::PlayerInputMessage as i8)
    }

    pub(crate) fn attachment_fields_match_the_original_nested_packet() {
        // Generated with the SDK's inline binn 3.0 setters. Test signed
        // compression, full-width bone IDs, both boolean tags, nested
        // containers, one-based indexes and copies of temporary buffers.
        let expected: &[u8] = &[
            0xe0, 0x5b, 0x01, 0xe2, 0x58, 0x06, 0x09, 0x70, 0x61, 0x72, 0x65, 0x6e, 0x74, 0x5f,
            0x69, 0x64, 0x41, 0xfb, 0xee, 0x07, 0x62, 0x6f, 0x6e, 0x65, 0x5f, 0x69, 0x64, 0x60,
            0xff, 0x33, 0x44, 0x55, 0x06, 0x61, 0x74, 0x74, 0x61, 0x63, 0x68, 0x01, 0x08, 0x6d,
            0x69, 0x72, 0x72, 0x6f, 0x72, 0x65, 0x64, 0x02, 0x04, 0x70, 0x61, 0x74, 0x68, 0xa0,
            0x05, 0x41, 0x72, 0x6d, 0x6f, 0x72, 0x00, 0x07, 0x64, 0x65, 0x74, 0x61, 0x69, 0x6c,
            0x73, 0xe0, 0x14, 0x04, 0x21, 0xc0, 0x40, 0x04, 0x46, 0x62, 0x3f, 0xa0, 0x00, 0x00,
            0xa0, 0x04, 0x69, 0x74, 0x65, 0x6d, 0x00,
        ];
        let mut bundle = Writer::list();
        {
            let mut message = Writer::object();
            message.set(c"parent_id", -1042);
            message.set(c"bone_id", 0xff334455u32);
            message.set(c"attach", true);
            message.set(c"mirrored", false);
            message.text(c"path", b"Armor");
            let mut details = Writer::list();
            details.push(-64);
            details.push(1094);
            details.push(1.25f32);
            details.push_text(b"item");
            message.group(c"details", &details);
            bundle.push_object(&message);
        }
        assert_eq!(bundle.bytes(), expected);
        let Some(Value::Group(obj)) = bundle.reader().values().next() else {
            panic!()
        };
        assert_eq!(obj.get(c"parent_id"), Some(-1042));
        assert_eq!(obj.get(c"bone_id"), Some(0xff334455u32));
        assert_eq!(obj.get(c"attach"), Some(true));
        assert_eq!(obj.get(c"mirrored"), Some(false));
        assert_eq!(obj.text(c"path"), Some(b"Armor".as_slice()));
        let mut fields = obj.list(c"details").unwrap().values();
        assert_eq!(fields.nth(2).and_then(f32::decode), Some(1.25));
        assert!(matches!(fields.next(), Some(Value::Text(b"item"))));
        assert!(fields.next().is_none());
    }

    pub(crate) fn input_matches_the_original_binn_message_byte_for_byte() {
        let wire = packet();
        let bytes = wire.bytes();
        // The C++ PlayerInputMessage and PackageHeader writers for this action.
        let hex = bytes
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        assert_eq!(
            hex,
            "e03e032100210fe23705056465707468623f0000000b64657074685f636f756e7440affe05636f756e742003026964207809706c617965725f69644003e9"
        );
        assert!(document::packet(&bytes[..bytes.len() - 1], 64).is_none());
        assert!(document::packet(bytes, 15).is_none());
        let (tag, body) = document::packet(bytes, 64).unwrap();
        assert_eq!(tag, 15);
        assert_eq!(
            command(body),
            Some(Command {
                depth: 0.5,
                depth_count: 0xaffe,
                count: 3,
                binding: 120,
                player: 1001,
            })
        );
        let mut object = Writer::object();
        object.set(c"depth", 0.75_f32);
        object.set(c"id", 23_u8);
        assert!(command(object.reader()).is_none());
        let object = write_command(&Command {
            depth: f32::NAN,
            ..Default::default()
        });
        assert!(command(object.reader()).is_none());
    }

    pub(crate) fn compressed_packet_roundtrip_rejects_truncation_and_oversize_before_resizing() {
        let wire = packet();
        let input = wire.bytes();
        let packed = compression::pack(input, 10).unwrap();
        assert_eq!(compression::unpack(&packed, MAX_BYTES).unwrap(), input);
        assert!(compression::unpack(&packed[..packed.len() - 1], MAX_BYTES).is_none());
        let oversize = compression::pack(&vec![0; MAX_BYTES + 1], 1).unwrap();
        assert!(compression::length(&oversize, MAX_BYTES).is_none());
    }

    pub(crate) fn compact_and_legacy_cameras_and_record_payloads() {
        let mut view = Camera {
            position: Vec3(1., -2., 3.),
            flat: Vec3(4., 5., 6.),
            facing: Vec3(7., 8., 9.),
            up: Vec3(10., 11., 12.),
            x: 13.,
            y: 14.,
            player: 0x12345678,
        };
        for compact in [false, true] {
            let object = write_view(&view, compact);
            assert_eq!(camera(object.reader()).unwrap(), view);
        }
        view.position.1 = f32::INFINITY;
        let invalid = write_view(&view, true);
        assert!(camera(invalid.reader()).is_none());
        let mut short = Writer::object();
        short.set(c"player_id", 123_u32);
        short.floats(c"p", &[1.; 13]);
        assert!(camera(short.reader()).is_none());
        let bytes = [1u8, 0, 255, 4, 5];
        let mut payload = Writer::object();
        payload.blob(c"r", &bytes);
        assert_eq!(payload.reader().blob(c"r"), Some(bytes.as_slice()));
        assert_eq!(invalid.reader().blob(c"r"), None);
    }

    pub(crate) fn controls_stay_with_the_remote_owner_and_preserve_press_edges() {
        assert!(command_allowed(true, 2, 2, true, 4, 7, 1.));
        assert!(!command_allowed(false, 2, 2, true, 4, 7, 1.));
        assert!(!command_allowed(true, -1, 255, true, 4, 7, 1.));
        assert!(!command_allowed(true, 1, 2, true, 4, 7, 1.));
        assert!(!command_allowed(true, 2, 2, true, 7, 7, 1.));
        assert!(!command_allowed(true, 2, 2, true, 4, 7, f32::NAN));
        assert!(!command_allowed(true, 2, 2, false, 4, 7, 1.));
        let mut counts = [-1; 256];
        let mut key = Key {
            count: 0,
            depth_count: 0,
            depth: 0.,
        };
        assert!(key_apply(&mut counts, 255, 1, 1, 1., &mut key));
        assert!(!key_apply(&mut counts, 255, 2, 2, 1., &mut key));
        assert!(!key_apply(&mut counts, 255, 0, 0, 0., &mut key));
        assert_eq!(key.count, 1);
        assert!(key_apply(&mut counts, 1, 3, 3, 0.8, &mut key));
        assert!(!key_apply(&mut counts, 1, 0, 0, 0., &mut key));
        let next = Key {
            count: 4,
            depth_count: 4,
            depth: 0.82,
        };
        assert!(!key_changed(&key, &next));
        assert!(key_apply(&mut [-1; 256], 255, 0, 0, 0., &mut key));
        assert!(key_changed(&key, &next));
    }

    pub(crate) fn route_separates_state_audio_and_urgent_actions() {
        use PacketKind::*;
        assert_eq!(
            route(CharacterSnapshots as u16, false, false),
            Route {
                lane: 1,
                reliable: false,
                flush: false
            }
        );
        assert_eq!(
            route(AudioPlaySoundMessage as u16, true, true),
            Route {
                lane: 2,
                reliable: false,
                flush: true
            }
        );
        assert_eq!(
            route(HitRequest as u16, true, false),
            Route {
                lane: 0,
                reliable: true,
                flush: true
            }
        );
        assert!(host_only(SetPlayerState as u16));
        assert!(host_only(0xffff));
        assert!(!host_only(PlayerInputMessage as u16));
        for kind in [PCSBuildVersionMessage, Ping, Pong] {
            assert!(!host_only(kind as u16));
        }
        assert!(audience(false, 2, 2, true));
        assert!(!audience(false, 2, 3, true));
        assert!(!audience(true, 2, 3, false));
    }

    pub(crate) fn worker_exits_before_reusing_a_disconnected_socket() {
        struct State {
            calls: Vec<u8>,
            stop_after: usize,
        }

        impl delivery::Worker for State {
            fn active(&self) -> bool {
                self.calls.len() < self.stop_after
            }
            fn sent(&self) -> u64 {
                0
            }
            fn update(&mut self) {
                self.calls.push(1)
            }
            fn receive(&mut self) -> i32 {
                self.calls.push(2);
                1
            }
            fn send(&mut self) {
                self.calls.push(3)
            }
            fn flush(&mut self) {
                self.calls.push(4)
            }
            fn collect(&mut self) {}
        }
        for stop_after in 0..=4 {
            let mut state = State {
                calls: Vec::new(),
                stop_after,
            };
            delivery::run(&mut state);
            assert_eq!(state.calls, &[1, 2, 3, 4][..stop_after]);
        }
    }
}
