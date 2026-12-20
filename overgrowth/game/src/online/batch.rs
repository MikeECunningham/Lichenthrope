// Copyright 2022 Wolfire Games LLC. Adapted from Overgrowth Online.
// SPDX-License-Identifier: Apache-2.0
//! The session owns each queued message until delivery completes. Snapshot
//! peer readiness once and compress at most once per delivered message.

use super::*;
use crate::online::{
    message::{handler, ownership},
    online_client_connection_manager as manager,
};
use crate::view::sync;
use smallvec::SmallVec;

#[repr(C)]
struct Envelope {
    broadcast: u8,
    target: u8,
    _padding: std::mem::MaybeUninit<[u8; 2]>,
    id: u32,
}

const _: () = assert!(std::mem::offset_of!(Envelope, id) == 4 && size_of::<Envelope>() == 8);

pub(super) unsafe fn enqueue(online: Ptr, target: Option<u8>, reference: Ptr) {
    unsafe {
        if !online_is_active(online) {
            return;
        }
        let session = online.add(ONLINE_ONLINE_SESSION).cast::<Ptr>().read();
        let _out = sync::lock(session.add(ONLINE_SESSION_OUTGOING_MESSAGES_LOCK));
        // A borrowed envelope. The queue's copy acquires its own count.
        let mut entry = Envelope {
            broadcast: target.is_none().into(),
            target: target.unwrap_or(0),
            _padding: std::mem::MaybeUninit::new([0; 2]),
            id: reference.cast::<u32>().read(),
        };
        ownership::ENVELOPES.push(
            session.add(ONLINE_SESSION_OUTGOING_MESSAGES),
            (&raw mut entry).cast(),
        );
    }
}

struct Peer {
    id: u8,
    connection: u8,
    ready: bool,
    joining: bool,
}

fn invalid_message() {
    crate::logging::Line::new(ERROR, b"__", b"batch.rs", line!() as _)
        .bytes(b"Missing outbound message in the session queue.")
        .newline();
}

/// Never enter a codec without a recipient. The packet and compression
/// buffer are borrowed only until the final transport copy completes.
unsafe fn deliver(
    online: Ptr,
    msg: &handler::Outbound<'_>,
    route: delivery::Route,
    mut receivers: impl Iterator<Item = u8>,
) {
    let Some(first) = receivers.next() else {
        return;
    };
    unsafe {
        let buffer = online.add(ONLINE_COMPRESSED_SERIALIZATION_BUFFER);
        let size = online_compress_data(online, buffer, msg.packet().bytes());
        if size == 0 {
            return;
        }
        let data = view::elements::<1>(buffer).first;
        for connection in std::iter::once(first).chain(receivers) {
            online_send_message_to_connection(
                online,
                connection,
                data,
                size as u32,
                route.reliable,
                route.flush,
                route.lane,
            );
        }
    }
}

pub(super) unsafe fn flush(online: Ptr) {
    unsafe {
        let session = online.add(ONLINE_ONLINE_SESSION).cast::<Ptr>().read();
        // Same order as connection setup and level transitions. Neither
        // the vector storage nor a referenced connection may change below.
        let _peers = sync::lock(session.add(ONLINE_SESSION_CONNECTED_PEERS_LOCK));
        let _out = sync::lock(session.add(ONLINE_SESSION_OUTGOING_MESSAGES_LOCK));
        let queue = session.add(ONLINE_SESSION_OUTGOING_MESSAGES);
        let retained = session.add(ONLINE_SESSION_PERSISTENT_OUTGOING_MESSAGES);
        let manager = session.add(ONLINE_SESSION_CLIENT_CONNECTION_MANAGER);
        let host = online_is_hosting(online);
        let started = host && online.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>().read();
        let batch = view::elements::<8>(queue).read_slice::<Envelope>();
        if batch.is_empty() && !started {
            return;
        }

        let mut peers = SmallVec::<[Peer; 16]>::new();
        for p in view::elements::<152>(session.add(ONLINE_SESSION_CONNECTED_PEERS)).iter() {
            let id = *p.add(PEER_PEER_ID);
            let (loaded, ready) = if host {
                manager::delivery_state(manager, id)
            } else {
                (true, true)
            };
            peers.push(Peer {
                id,
                connection: *p.add(PEER_CONN_ID),
                ready,
                joining: started && loaded && !ready,
            });
        }
        if peers.iter().any(|p| p.joining) {
            // Send the retained prefix before this tick's updates. A group
            // loading together shares one encoding, preserving per-peer order.
            for id in view::elements::<4>(retained).read_slice::<u32>() {
                let Some(msg) = handler::service().outbound(id) else {
                    invalid_message();
                    continue;
                };
                deliver(
                    online,
                    &msg,
                    delivery::Route {
                        lane: 0,
                        reliable: true,
                        flush: false,
                    },
                    peers.iter().filter(|p| p.joining).map(|p| p.connection),
                );
            }
            for peer in peers.iter_mut().filter(|p| p.joining) {
                manager::client_connection_manager_set_client_gotten_persistent_queue(
                    manager, peer.id,
                );
                peer.ready = true;
            }
        }
        for (i, entry) in batch.iter().enumerate() {
            let Some(msg) = handler::service().outbound(&entry.id) else {
                invalid_message();
                continue;
            };
            let category = msg.category();
            let targets = peers
                .iter()
                .filter(|p| {
                    delivery::audience(
                        entry.broadcast != 0,
                        entry.target,
                        p.connection,
                        p.ready || category == TRANSIENT,
                    )
                })
                .map(|p| p.connection);
            deliver(online, &msg, msg.route(i + 1 == batch.len()), targets);
            if host
                && category == LEVEL_PERSISTENT
                && !msg.replace_prior(view::elements::<4>(retained).write_slice::<u32>())
            {
                let mut id = entry.id;
                ownership::REFS.push(retained, (&raw mut id).cast());
            }
        }
        ownership::ENVELOPES.clear(queue);
    }
}
