//! Capture each local character at most once, independent of peer count.
use super::*;
use crate::{
    movement::Vec3,
    online::stream_values::{Encoded, History},
    snapshot::frame,
    streaming,
};
use std::collections::BTreeSet;

pub(super) unsafe fn records(online: Ptr, graph: Ptr, me: u32, now: f64) -> BTreeSet<i32> {
    unsafe {
        // Early health updates do not move the regular 30 Hz deadline. A
        // dirty character borrows its own next send, not a full scene pass.
        let dirty = super::super::impacts::take();
        let regular =
            streaming::capture_due(now, &mut *online.add(ONLINE_STREAM_NEXT_CAPTURE_MS).cast());
        let mut urgent = BTreeSet::new();
        if !regular && dirty.is_empty() {
            return urgent;
        }
        let owned = online.add(ONLINE_STREAM_OWNED);
        let latest = online.add(ONLINE_STREAM_LATEST);
        let actors = graph.add(SCENE_GRAPH_MOVEMENT_OBJECTS);
        let count = view::elements::<8>(actors).len();
        let host = ffi::online_is_hosting(online);
        for i in 0..count {
            let live = view::elements::<8>(actors);
            if i >= live.len() {
                break;
            }
            let actor = *live.get(i).cast::<Ptr>();
            let local = ffi::object_get_id(actor);
            let hit = dirty.contains(&local);
            if !regular && !hit {
                continue;
            }
            let id = ffi::online_get_original_id(online, local);
            if *actor.add(MOVEMENT_OBJECT_NETWORK_PROXY).cast::<bool>() {
                History::disown(owned, id);
                continue;
            }
            if hit {
                urgent.insert(id);
            }
            let tmp = std::pin::pin!(Storage::<{ frame::WIDTH }>::new(Some(frame::drop_frame)));
            let f = tmp.create(|dst| frame::init(dst));
            ffi::movement_object_capture_network_pose(actor, f, true);
            let mut root = frame::root(f);
            root.src_ms = now as u32;
            if now < *online.add(ONLINE_TEST_NAN_STREAM_UNTIL_MS).cast::<f64>() {
                root.position = Vec3(f32::NAN, f32::NAN, f32::NAN);
            }
            frame::apply(f, root);
            let history = History::entry(owned, id);
            if !history.changed(f) {
                ffi::atomic_base_next(online.add(ONLINE_SNAPSHOT_IDLE_SKIPS));
                continue;
            }
            let version = history.version;
            let rig = ffi::rigged_object_network_rig(ffi::movement_object_rigged_object(actor));
            let player = ffi::online_is_player_character(online, local);
            let record = Encoded::entry(latest, id);
            let positions = record.encode(f, rig, host);
            record.version = version;
            record.owner = me;
            record.player = player;
            record.position = actor.add(MOVEMENT_OBJECT_POSITION).cast::<Vec3>().read();
            ffi::atomic_base_add_assign(
                online.add(ONLINE_SNAPSHOT_POSITIONS_SENT),
                positions as u64,
            );
            ffi::atomic_base_add_assign(
                online.add(ONLINE_SNAPSHOT_BONES_CAPTURED),
                frame::BONES.len(f.add(frame::BONES_AT)) as u64,
            );
        }
        urgent
    }
}
