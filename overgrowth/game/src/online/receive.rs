//! Receive and relay Overdone streams. One receiver and one reusable
//! decoded frame per packet. A script can change the scene or retire the
//! actor, so no reference to either crosses reconciliation or pose updates.
use super::*;
use crate::{
    online::stream_values::Encoded,
    snapshot::{self, Destination, Issue, Receiver, Rig, View, buffer::Buffer, frame},
};

struct Scene {
    online: Ptr,
    graph: Ptr,
    now: f64,
    from: u8,
    actor: Ptr,
    frame: Ptr,
}

fn warning(message: &'static std::ffi::CStr, id: i32) {
    crate::logging::Line::new(WARNING, b"__", b"receive.rs", line!() as i32)
        .bytes(message.to_bytes())
        .number(id)
        .newline();
}

impl Scene {
    fn find(&self, id: i32) -> Ptr {
        unsafe {
            if self.graph != ffi::engine_get_scene_graph(ffi::engine_instance()) {
                return NULL;
            }
            let local = ffi::online_get_object_id(self.online, id);
            let object = ffi::scene_graph_get_object_from_id(self.graph, local);
            if object.is_null()
                || ffi::object_get_type(object) as u32 != MOVEMENT_OBJECT
                || ffi::movement_object_rigged_object(object).is_null()
            {
                return NULL;
            }
            object
        }
    }

    fn display(&self, decoded: &View, reconcile: bool) -> bool {
        let actor = self.actor;
        let root = decoded.root;
        unsafe {
            let buffer = actor.add(MOVEMENT_OBJECT_NET_BUFFER).cast::<Buffer>();
            (*buffer).push(decoded, self.now);
            if reconcile && ffi::movement_object_network_vitals_supported(actor) {
                let vitals = self.frame.add(FRAME_VITALS);
                actor
                    .add(MOVEMENT_OBJECT_NET_SLOTS_SRC_MS)
                    .cast::<u32>()
                    .write(root.src_ms);
                ffi::movement_object_reconcile_network_items(actor, vitals);
                if self.find(root.id) != actor {
                    return false;
                }
                if !*actor.add(OBJECT_ENABLED).cast::<bool>() {
                    // Disabled campaign actors don't advance playback. Keep
                    // only the confirmed state to restore on activation.
                    (*buffer).clear();
                    (*buffer).push(decoded, self.now);
                    ffi::movement_object_apply_network_pose(actor, self.frame);
                    if self.find(root.id) != actor {
                        return false;
                    }
                    ffi::movement_object_apply_network_vitals(actor, vitals);
                    if self.find(root.id) != actor {
                        return false;
                    }
                }
            }
            ffi::atomic_base_next(self.online.add(ONLINE_SNAPSHOT_RECORDS_IN));
            morph_packets::indexed(ffi::movement_object_rigged_object(actor), decoded.morphs);
        }
        true
    }

    fn forward(&self, decoded: &View, wire: &[u8], hash: u64) {
        unsafe {
            let player =
                ffi::online_is_player_character(self.online, ffi::object_get_id(self.actor));
            let record = Encoded::entry(self.online.add(ONLINE_STREAM_LATEST), decoded.root.id);
            record.relay(decoded, wire, hash);
            record.player = player;
            record.owner = u32::from(self.from);
        }
    }
}

impl Receiver for Scene {
    fn lookup(&mut self, id: i32) -> Option<Destination> {
        self.actor = self.find(id);
        if self.actor.is_null() {
            return None;
        }
        unsafe {
            let local = ffi::object_get_id(self.actor);
            let rig = ffi::movement_object_rigged_object(self.actor);
            Some(Destination {
                owner: ffi::online_get_avatar_owner(self.online, local),
                skeleton: *rig.add(RIGGED_OBJECT_NETWORK_SKELETON_ID).cast::<u32>(),
                slots_ms: *self
                    .actor
                    .add(MOVEMENT_OBJECT_NET_SLOTS_SRC_MS)
                    .cast::<u32>(),
                local: ffi::online_is_local_avatar(self.online, local),
                proxy: *self.actor.add(MOVEMENT_OBJECT_NETWORK_PROXY).cast::<bool>(),
            })
        }
    }

    fn links(&self) -> Rig<'_> {
        unsafe {
            frame::rig(ffi::rigged_object_network_rig(
                ffi::movement_object_rigged_object(self.actor),
            ))
        }
    }
    fn issue(&mut self, issue: Issue) {
        unsafe {
            let (offset, text, id) = match issue {
                Issue::OtherSkeleton => (
                    ONLINE_SNAPSHOT_OTHER_SKELETON,
                    c"Alternate skeleton for character ",
                    ffi::object_get_id(self.actor),
                ),
                Issue::Nonfinite => (
                    ONLINE_SNAPSHOT_NON_FINITE,
                    c"Non-finite character pose from peer ",
                    i32::from(self.from),
                ),
            };
            let count = self.online.add(offset).cast::<u64>();
            let n = count.read();
            count.write(n.wrapping_add(1));
            if n.is_multiple_of(100) {
                warning(text, id);
            }
        }
    }
    fn accept(&mut self, decoded: &View, show: bool, reconcile: bool, wire: &[u8], hash: u64) {
        unsafe {
            frame::publish(self.frame, decoded);
        }
        if show && !self.display(decoded, reconcile) {
            return;
        }
        if !wire.is_empty() {
            self.forward(decoded, wire, hash);
        }
    }
}

pub(super) unsafe fn packet(online: Ptr, from: u8, data: Ptr, size: usize) {
    unsafe {
        let graph = ffi::engine_get_scene_graph(ffi::engine_instance());
        if graph.is_null() || !*online.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>() || size == 0 {
            return;
        }
        let dst = std::pin::pin!(Storage::<{ frame::WIDTH }>::new(Some(frame::drop_frame)));
        let mut scene = Scene {
            online,
            graph,
            now: ffi::online_clock_ms(),
            from,
            actor: NULL,
            frame: dst.create(|p| frame::init(p)),
        };
        if data.is_null()
            || !snapshot::receive(
                &mut scene,
                ffi::online_is_hosting(online),
                from,
                std::slice::from_raw_parts(data, size),
            )
        {
            warning(c"Malformed character snapshot from peer ", i32::from(from));
        }
    }
}
