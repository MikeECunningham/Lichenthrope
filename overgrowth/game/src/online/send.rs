//! Schedule locally captured and relayed poses. Only the peer roster
//! needs the connection lock. Never retain it during a send.
use super::*;
use crate::{
    movement::Vec3,
    online::stream_values::{DeliveryHistory, Encoded},
    streaming::{Batch, Record, View},
};
use std::collections::BTreeSet;

struct Receiver {
    peer: u8,
    connection: u8,
}

unsafe fn receivers(session: Ptr) -> Vec<Receiver> {
    unsafe {
        let guard = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
        guard.create(|dst| {
            ffi::init_lock_guard(dst, session.add(ONLINE_SESSION_CONNECTED_PEERS_LOCK))
        });
        let peers = view::elements::<152>(session.add(ONLINE_SESSION_CONNECTED_PEERS));
        (0..peers.len())
            .map(|i| {
                let p = peers.get(i);
                Receiver {
                    peer: *p.add(PEER_PEER_ID),
                    connection: *p.add(PEER_CONN_ID),
                }
            })
            .collect()
    }
}

unsafe fn records(latest: Ptr, urgent: &BTreeSet<i32>) -> Vec<Record> {
    let mut records = Vec::new();
    unsafe {
        view::hash::entries(latest, |pair| {
            let id = *pair.cast::<i32>();
            let record = &*pair.add(PAIR_SECOND_13).cast::<Encoded>();
            records.push(Record {
                id,
                source_ms: record.stamp,
                hash: record.hash,
                full: record.bytes(false).len(),
                lite: record.bytes(true).len(),
                position: record.position,
                owner: record.owner,
                version: record.version,
                target: record.target,
                attacker: record.attacker,
                player: record.player,
                urgent: urgent.contains(&id),
            });
        });
    }
    records
}

#[derive(Default)]
struct Audience {
    humans: Vec<i32>,
    cameras: Vec<(u8, View)>,
}

impl Audience {
    unsafe fn gather(online: Ptr, graph: Ptr, session: Ptr, host: bool, latest: Ptr) -> Self {
        let mut result = Self::default();
        unsafe {
            view::hash::entries(session.add(ONLINE_SESSION_PLAYER_STATES), |pair| {
                let player = pair.add(PAIR_SECOND_2);
                let local = *player.add(PLAYER_STATE_OBJECT_ID).cast::<i32>();
                if local < 0 {
                    return;
                }
                let avatar = ffi::online_get_original_id(online, local);
                if !*player.add(PLAYER_STATE_IS_BOT).cast::<bool>() {
                    result.humans.push(avatar);
                }
                if !host {
                    return;
                }
                let actor = ffi::scene_graph_get_object_from_id(graph, local);
                if actor.is_null() || ffi::object_get_type(actor) as u32 != MOVEMENT_OBJECT {
                    return;
                }
                let position = actor.add(MOVEMENT_OBJECT_POSITION).cast::<Vec3>().read();
                let camera_id = *player.add(PLAYER_STATE_CAMERA_ID).cast::<i32>();
                let camera = if camera_id >= 0 {
                    ffi::active_cameras_get_camera(camera_id)
                } else {
                    NULL
                };
                let mut eye = position;
                let mut direction = Vec3(0., 0., 1.);
                if !camera.is_null() {
                    ffi::camera_get_pos(camera).store((&raw mut eye).cast());
                    direction = ffi::camera_get_facing(camera).cast::<Vec3>().read();
                }
                let observer = Encoded::find(latest, avatar);
                result.cameras.push((
                    *player.add(PLAYER_STATE_PEER_ID),
                    View {
                        position,
                        eye,
                        direction,
                        avatar,
                        target: observer.map_or(-1, |r| r.target),
                        attacker: observer.map_or(-1, |r| r.attacker),
                        camera: !camera.is_null(),
                        tracked: observer.is_some(),
                    },
                ));
            });
        }
        result
    }
}

unsafe fn flush(online: Ptr, connection: u8, bundle: &mut Vec<u8>, count: &mut u64) {
    if *count == 0 {
        return;
    }
    unsafe {
        ffi::atomic_base_add_assign(online.add(ONLINE_SNAPSHOT_BYTES_OUT), bundle.len() as u64);
        ffi::atomic_base_add_assign(online.add(ONLINE_SNAPSHOT_RECORDS_OUT), *count);
        ffi::online_send_to_4(online, connection, bundle);
    }
    bundle.clear();
    *count = 0;
}

pub(super) unsafe fn characters(online: Ptr, graph: Ptr, urgent: &BTreeSet<i32>, now: f64) {
    unsafe {
        let session = *online.add(ONLINE_ONLINE_SESSION).cast::<Ptr>();
        let receivers = receivers(session);
        if receivers.is_empty() {
            return;
        }
        let latest = online.add(ONLINE_STREAM_LATEST);
        let records = records(latest, urgent);
        if records.is_empty() {
            return;
        }
        let host = ffi::online_is_hosting(online);
        let audience = Audience::gather(online, graph, session, host, latest);
        let batch = Batch::new(records, audience.humans, receivers.len(), host);
        let mut cursors = DeliveryHistory::new(online.add(ONLINE_STREAM_SENT));
        let mut deliveries = Vec::new();
        let mut views = Vec::new();
        let mut bundle = Vec::new();
        for receiver in receivers {
            views.clear();
            views.extend(
                audience
                    .cameras
                    .iter()
                    .filter_map(|(peer, v)| (*peer == receiver.peer).then_some(*v)),
            );
            batch.plan(receiver.peer, &views, now, &mut cursors, &mut deliveries);
            let mut count = 0;
            for delivery in &deliveries {
                if delivery.flush_first {
                    flush(online, receiver.connection, &mut bundle, &mut count);
                }
                // A send may retire an actor. Borrow bytes for one copy only.
                if let Some(record) = Encoded::find(latest, delivery.id) {
                    bundle.extend_from_slice(record.bytes(delivery.lite));
                    count += 1;
                }
            }
            flush(online, receiver.connection, &mut bundle, &mut count);
        }
    }
}
