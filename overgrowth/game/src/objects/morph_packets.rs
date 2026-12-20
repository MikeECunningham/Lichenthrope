//! Synchronize remote expressions. The actor consumes only the most recent
//! weights for each target. Repeated packets must retain the target's node.
//! Copyright 2022 Wolfire Games LLC. Apache-2.0.
use super::*;
use crate::{
    objects::movementobject::movement_object_rigged_object,
    text,
    view::hash::{Key, mutation::Ops},
};

unsafe extern "C" fn create(dst: Ptr, key: Ptr, _: Ptr) {
    unsafe {
        text::copy(dst, key);
        let state = dst.add(32);
        state.write_bytes(0, 16);
        text::empty(state.add(MORPH_TARGET_STATE_STORAGE_NAME));
    }
}
unsafe extern "C" fn free(pair: Ptr) {
    unsafe {
        text::destroy(pair.add(32 + MORPH_TARGET_STATE_STORAGE_NAME));
        text::destroy(pair);
    }
}
// 8-byte next pointer, 32-byte key, 48-byte state and cached 8-byte hash.
pub(super) const MORPHS: Ops = Ops::owned(96, 32, create, free);

pub(crate) unsafe fn lich_queue_morph(actor: Ptr, name: Ptr, display: f32, modifier: f32) {
    unsafe {
        let value = std::pin::pin!(Storage::<32>::new(Some(text::destroy)));
        let key = value.create(|p| text::from_c(p, name));
        let rig = movement_object_rigged_object(actor);
        let table = rig.add(RIGGED_OBJECT_INCOMING_NETWORK_MORPHS);
        store(table, key, display, modifier);
    }
}

unsafe fn store(table: Ptr, key: Ptr, display: f32, modifier: f32) {
    unsafe {
        let state = MORPHS.access(Key::Text, table, key);
        state
            .add(MORPH_TARGET_STATE_STORAGE_DISP_WEIGHT)
            .cast::<f32>()
            .write(display);
        state
            .add(MORPH_TARGET_STATE_STORAGE_MOD_WEIGHT)
            .cast::<f32>()
            .write(modifier);
        state.add(MORPH_TARGET_STATE_STORAGE_DIRTY).write(0);
        text::assign(state.add(MORPH_TARGET_STATE_STORAGE_NAME), key);
    }
}

use crate::{
    rig::morph::{self, Morph},
    view::{strings::Record, vector},
};

pub(crate) unsafe fn indexed(rig: Ptr, updates: &[Morph]) {
    unsafe {
        let targets = view::elements::<496>(rig.add(RIGGED_OBJECT_MORPH_TARGETS));
        let table = rig.add(RIGGED_OBJECT_INCOMING_NETWORK_MORPHS);
        for update in updates {
            let i = update.index as u64;
            if i < targets.len() {
                store(
                    table,
                    targets.get(i).add(MORPH_TARGET_NAME),
                    update.display,
                    update.modifier,
                );
            }
        }
    }
}

pub(super) const PACKET: Record = Record::new(48, &[MORPH_TARGET_STATE_STORAGE_NAME]);
unsafe extern "C" fn init_packet(p: Ptr) {
    unsafe {
        p.write_bytes(0, 16);
        text::empty(p.add(MORPH_TARGET_STATE_STORAGE_NAME));
    }
}
unsafe extern "C" fn drop_packet(p: Ptr) {
    unsafe { PACKET.destroy(p) }
}
unsafe extern "C" fn copy_packet(out: Ptr, p: Ptr) {
    unsafe { PACKET.copy(out, p) }
}
unsafe extern "C" fn take_packet(out: Ptr, p: Ptr) {
    unsafe { PACKET.take(out, p) }
}
pub(super) const PACKETS: vector::Ops =
    vector::Ops::owned(48, init_packet, drop_packet, copy_packet, take_packet);
unsafe extern "C" fn dispose(p: Ptr) {
    unsafe { PACKETS.free(p) }
}

/// Keep a private snapshot across send callbacks. The message constructor
/// reads its argument by const reference and owns its copy of the name.
pub(crate) unsafe fn sync(rig: Ptr, mut send: impl FnMut(Ptr)) {
    unsafe {
        let snapshot = std::pin::pin!(Storage::<24>::new(Some(dispose)));
        let owner =
            snapshot.create(|dst| PACKETS.init_copy(dst, rig.add(RIGGED_OBJECT_NETWORK_MORPHS)));
        let packets = view::elements::<48>(owner);
        for i in 0..packets.len() {
            send(packets.get(i));
        }
    }
}

unsafe fn write_weights(p: Ptr, values: [f32; 2]) {
    unsafe {
        p.add(MORPH_TARGET_STATE_STORAGE_DISP_WEIGHT)
            .cast::<[f32; 2]>()
            .write(values);
        p.add(MORPH_TARGET_STATE_STORAGE_DIRTY).write(1);
    }
}

/// Update in target order. A shared base rig often has the exact same order
/// in its stream so try its own slot first. Names are unique in the stream.
pub(super) unsafe fn publish(rig: Ptr) {
    unsafe {
        let targets = view::elements::<496>(rig.add(RIGGED_OBJECT_MORPH_TARGETS));
        let owner = rig.add(RIGGED_OBJECT_NETWORK_MORPHS);
        let extend = targets.len() != view::elements::<48>(owner).len();
        for i in 0..targets.len() {
            let target = targets.get(i);
            let name = target.add(MORPH_TARGET_NAME);
            let values = [
                target.add(MORPH_TARGET_DISP_WEIGHT).cast::<f32>().read(),
                target.add(MORPH_TARGET_MOD_WEIGHT).cast::<f32>().read(),
            ];
            let packets = view::elements::<48>(owner);
            let matching =
                |k: u64| text::equal(name, packets.get(k).add(MORPH_TARGET_STATE_STORAGE_NAME));
            let index = if i < packets.len() && matching(i) {
                Some(i)
            } else {
                (0..packets.len()).find(|&k| matching(k))
            };
            if let Some(k) = index {
                let packet = packets.get(k);
                let previous = packet
                    .add(MORPH_TARGET_STATE_STORAGE_DISP_WEIGHT)
                    .cast::<[f32; 2]>()
                    .read();
                if morph::changed(previous, values) {
                    write_weights(packet, values);
                }
            } else if extend {
                PACKETS.construct(owner, |dst| {
                    write_weights(dst, values);
                    text::copy(dst.add(MORPH_TARGET_STATE_STORAGE_NAME), name);
                });
            }
        }
    }
}
