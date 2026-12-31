//! Ownership of a live network session. The host recreates this record
//! across handoff and restart. Keep the queue sentinels at their final
//! addresses, and never carry connection or input state into a new run.
use super::*;
use crate::{
    online::{message::ownership, online_client_connection_manager as manager},
    view::{
        nodes::{Byte, Int, Pair, Text},
        owners,
        records::{self, online},
        sync,
    },
};

// The engine-facing fields must remain at the start and at a stable address.
// New Rust state belongs to this allocation, never to a global. A screening
// lobby and the film it is playing can own two different sessions at once.
#[repr(C, align(16))]
struct Session {
    fields: [u8; 1008],
    choose_transport_on_start: bool,
}
const LOCKS: [usize; 5] = [
    ONLINE_SESSION_CONNECTED_PEERS_LOCK,
    ONLINE_SESSION_STATE_PACKAGES_LOCK,
    ONLINE_SESSION_CHAT_MESSAGES_LOCK,
    ONLINE_SESSION_OUTGOING_MESSAGES_LOCK,
    ONLINE_SESSION_INCOMING_MESSAGES_LOCK,
];

pub(crate) unsafe fn new_online_session(choose_transport_on_start: bool) -> Ptr {
    unsafe {
        // Zero also initializes all scalar defaults, empty vectors and ping state.
        let s: Ptr = Box::into_raw(Box::new(Session {
            fields: [0; 1008],
            choose_transport_on_start,
        }))
        .cast();
        online::UPDATES.deque_init(s.add(ONLINE_SESSION_PEER_QUEUED_LEVEL_UPDATES));
        online::UPDATES.deque_init(s.add(ONLINE_SESSION_PEER_QUEUED_SYNC_UPDATES));
        online::CLOSURES.deque_init(s.add(ONLINE_SESSION_CONNECTIONS_WAITING_TO_BE_CLOSED));
        for at in LOCKS {
            sync::init_mutex(s.add(at));
        }
        for at in [
            ONLINE_SESSION_CLIENT_CONNECTION_MANAGER,
            ONLINE_SESSION_STATE_PACKAGES,
            ONLINE_SESSION_PLAYER_STATES,
            ONLINE_SESSION_PLAYER_INPUTS,
        ] {
            owners::chain(s.add(at));
        }
        for at in [
            ONLINE_SESSION_HOST_SESSION_FLAGS,
            ONLINE_SESSION_BINDING_ID_MAP,
            ONLINE_SESSION_BINDING_NAME_MAP,
        ] {
            owners::tree(s.add(at));
        }
        s
    }
}

pub(crate) unsafe fn delete_online_session(s: Ptr) {
    if s.is_null() {
        return;
    }
    unsafe {
        // Each envelope, persistent reference and input list owns its own
        // reference. Walk even the packets the main loop never consumed.
        Pair::<Byte, Text>::COPY.clear(s.add(ONLINE_SESSION_BINDING_NAME_MAP));
        Pair::<Text, Byte>::COPY.clear(s.add(ONLINE_SESSION_BINDING_ID_MAP));
        Pair::<Int, Byte>::COPY.clear(s.add(ONLINE_SESSION_HOST_SESSION_FLAGS));
        records::WORD.free(s.add(ONLINE_SESSION_TAKEN_AVATARS));
        records::WORD.free(s.add(ONLINE_SESSION_FREE_AVATARS));
        online::CLOSURES.deque_release(s.add(ONLINE_SESSION_CONNECTIONS_WAITING_TO_BE_CLOSED));
        ownership::ENVELOPES.free(s.add(ONLINE_SESSION_INCOMING_MESSAGES));
        ownership::REFS.free(s.add(ONLINE_SESSION_PERSISTENT_OUTGOING_MESSAGES));
        ownership::ENVELOPES.free(s.add(ONLINE_SESSION_OUTGOING_MESSAGES));
        Pair::<Int, ownership::Pending>::HASH_COPY.release(s.add(ONLINE_SESSION_PLAYER_INPUTS));
        Pair::<Int, online::Player>::HASH_COPY.release(s.add(ONLINE_SESSION_PLAYER_STATES));
        ownership::CHAT.free(s.add(ONLINE_SESSION_CHAT_MESSAGES));
        Pair::<Int, online::Update>::HASH_COPY.release(s.add(ONLINE_SESSION_STATE_PACKAGES));
        manager::release_connections(s.add(ONLINE_SESSION_CLIENT_CONNECTION_MANAGER));
        records::PEERS.free(s.add(ONLINE_SESSION_CONNECTED_PEERS));
        for at in LOCKS.into_iter().rev() {
            sync::destroy_mutex(s.add(at));
        }
        online::UPDATES.deque_release(s.add(ONLINE_SESSION_PEER_QUEUED_SYNC_UPDATES));
        online::UPDATES.deque_release(s.add(ONLINE_SESSION_PEER_QUEUED_LEVEL_UPDATES));
        drop(Box::from_raw(s.cast::<Session>()));
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Roster {
    Local,
    Waiting,
    Ready,
}

fn roster(assigned: &[bool; 256], peers: impl Iterator<Item = u8>) -> Roster {
    let mut state = Roster::Local;
    for id in peers {
        if !assigned[usize::from(id)] {
            return Roster::Waiting;
        }
        state = Roster::Ready;
    }
    state
}

// Seats are assigned by the main thread. The peer vector may be reallocated
// from a transport callback, so never keep a reference past this lock.
unsafe fn connected(session: Ptr) -> Roster {
    unsafe {
        let _guard = sync::lock(session.add(ONLINE_SESSION_CONNECTED_PEERS_LOCK));
        let peers = view::elements::<152>(session.add(ONLINE_SESSION_CONNECTED_PEERS));
        if peers.is_empty() {
            return Roster::Local;
        }
        let mut assigned = [false; 256];
        view::hash::entries(session.add(ONLINE_SESSION_PLAYER_STATES), |entry| {
            let seat = entry.add(PAIR_SECOND_2);
            if !seat.add(PLAYER_STATE_IS_BOT).cast::<bool>().read() {
                assigned[usize::from(*seat.add(PLAYER_STATE_PEER_ID))] = true;
            }
        });
        roster(&assigned, peers.iter().map(|peer| *peer.add(PEER_PEER_ID)))
    }
}

/// Play can advertise a private lobby without committing a solo match to
/// QUIC. Explicit server lobbies may still start empty to accept late joins.
/// Keep all local seats and script state, including the selected save slot.
pub(crate) unsafe fn prepare_launch(this: Ptr, restoring: bool) -> bool {
    unsafe {
        if !online_is_hosting(this) {
            return false;
        }
        let session = this.add(ONLINE_ONLINE_SESSION).cast::<Ptr>().read();
        if session.is_null() {
            return false;
        }
        match connected(session) {
            Roster::Waiting => return false,
            Roster::Ready => return true,
            Roster::Local => {}
        }
        if online_is_local_only_session(this)
            || crate::timeline::active()
                && this
                    .add(ONLINE_LOBBY_ALLOW_LATECOMERS)
                    .cast::<bool>()
                    .read()
            || (!restoring && !(*session.cast::<Session>()).choose_transport_on_start)
        {
            return true;
        }
        if screening::isolated() {
            return false;
        }
        // Never join under the peers lock. A callback already in progress
        // may still add a guest. In that case preserve the socket and let
        // the host start again once the roster has finished syncing.
        ffi::atomic_assign_2(this.add(ONLINE_MODE), CLEAN_UP);
        let worker = crate::workers::NETWORK.join();
        if connected(session) != Roster::Local {
            ffi::atomic_assign_2(this.add(ONLINE_MODE), HOST);
            if worker {
                online_start_network_worker(this);
            }
            return false;
        }
        online_stop_listening(this);
        ffi::deque_clear(this.add(ONLINE_NET_SIM_QUEUE));
        ffi::transport_dispose(this.add(ONLINE_NET));
        this.add(ONLINE_P2P_SOCKETS_ACTIVE)
            .cast::<bool>()
            .write(false);
        this.add(ONLINE_LOCAL_ONLY_SESSION)
            .cast::<bool>()
            .write(true);
        ffi::atomic_assign_2(this.add(ONLINE_MODE), HOST);
        true
    }
}

#[cfg(test)]
#[test]
fn waiting_peers_block_launch_even_if_other_seats_are_ready() {
    let mut assigned = [false; 256];
    assigned[255] = true;
    assert_eq!(roster(&assigned, std::iter::empty()), Roster::Local);
    assert_eq!(roster(&assigned, [7].into_iter()), Roster::Waiting);
    assigned[7] = true;
    assert_eq!(roster(&assigned, [7].into_iter()), Roster::Ready);
    assert_eq!(roster(&assigned, [7, 1].into_iter()), Roster::Waiting);
    assigned[1] = true;
    assert_eq!(roster(&assigned, [1, 7].into_iter()), Roster::Ready);
}

// Session destruction retains the real packet registry. Test against
// the linked client so the production codec table is always available.
pub(crate) fn restarting_after_an_unconsumed_backlog_resets_all_owners() {
    unsafe {
        for _ in 0..32 {
            let session = new_online_session(true);
            let queue = session.add(ONLINE_SESSION_CONNECTIONS_WAITING_TO_BE_CLOSED);
            assert_eq!(online::CLOSURES.deque_size(queue), 0);
            for mut i in 0..251_u64 {
                online::CLOSURES.deque_push(queue, (&raw mut i).cast(), false, false);
            }
            assert_eq!(online::CLOSURES.deque_size(queue), 251);
            assert_eq!(
                session
                    .add(ONLINE_SESSION_PING_COUNTER)
                    .cast::<u32>()
                    .read(),
                0
            );
            session
                .add(ONLINE_SESSION_PING_COUNTER)
                .cast::<u32>()
                .write(17);
            for offset in LOCKS {
                assert!(sync::try_mutex(session.add(offset)));
                sync::mutex_unlock(session.add(offset));
            }
            delete_online_session(session);
        }
        delete_online_session(NULL);
    }
}
