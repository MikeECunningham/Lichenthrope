//! Connection-scoped, reliable replay controls. The ordinary lobby stays
//! alive while each computer mounts a separate local match. The simulator
//! can never broadcast the recording's actors to the audience, or accidentally
//! add a viewing party's bots to the film.
use super::*;
use crate::user_input::input;
use std::{
    cell::Cell,
    collections::{BTreeMap, VecDeque},
    sync::{
        Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
};

// Controls are small JSON messages. A leading 0xff cannot start UTF-8.
// Only a recording block (content ID, offset, bytes) gets the larger limit.
const MAGIC: &[u8; 8] = b"\0LTview1";
const LIMIT: usize = 2048;
pub const BLOCK: u8 = 0xff;
pub const BLOCK_HEADER: usize = 1 + 32 + 8;
pub const BLOCK_BYTES: usize = 128 * 1024;

fn valid(payload: &[u8]) -> bool {
    if payload.first() == Some(&BLOCK) {
        !showing() && (BLOCK_HEADER + 1..=BLOCK_HEADER + BLOCK_BYTES).contains(&payload.len())
    } else {
        (1..=LIMIT).contains(&payload.len())
    }
}

static QUEUE: Mutex<VecDeque<(u8, Vec<u8>)>> = Mutex::new(VecDeque::new());
// Closing a connection normally removes a player's scene objects. While
// watching, that cleanup has to wait for the original lobby to become
// current again. Let the viewer release its load barrier immediately.
static CLOSING: Mutex<Vec<u8>> = Mutex::new(Vec::new());
pub(super) fn closing(connection: u8) {
    let mut closed = CLOSING.lock().unwrap_or_else(|e| e.into_inner());
    if !closed.contains(&connection) {
        closed.push(connection);
    }
}

/// # Safety
/// The playback thread must still own its isolation guard.
pub unsafe fn lost_viewers() -> Vec<u8> {
    let ids = {
        let mut closed = CLOSING.lock().unwrap_or_else(|e| e.into_inner());
        if closed.is_empty() {
            return Vec::new();
        }
        std::mem::take(&mut *closed)
    };
    unsafe {
        let session = *lifetime::lobby().add(ONLINE_ONLINE_SESSION).cast::<Ptr>();
        if session.is_null() {
            return Vec::new();
        }
        connections(session)
            .into_iter()
            .filter_map(|(peer, conn)| ids.contains(&conn).then_some(peer))
            .collect()
    }
}
static GENERATION: AtomicU64 = AtomicU64::new(0);
static ISOLATED: AtomicBool = AtomicBool::new(false);
thread_local! {
    static SOCKET: Cell<bool> = const { Cell::new(false) };
}

pub(super) fn mark_socket() {
    SOCKET.set(true);
}

pub(super) fn showing() -> bool {
    ISOLATED.load(Ordering::Acquire)
}

pub(crate) fn isolated() -> bool {
    ISOLATED.load(Ordering::Acquire) && !SOCKET.try_with(Cell::get).unwrap_or_default()
}

pub(super) fn reset() {
    if !isolated() {
        QUEUE.lock().unwrap_or_else(|e| e.into_inner()).clear();
        GENERATION.fetch_add(1, Ordering::Release);
    }
}

pub(super) fn intercept(sender: u8, data: &[u8]) -> bool {
    if let Some(payload) = data.strip_prefix(MAGIC) {
        if valid(payload) {
            let mut q = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
            // A viewer requests one block at a time. Bound memory even
            // if peers send unsolicited blocks while the menu is idle.
            let room = if payload[0] == BLOCK {
                q.iter().filter(|(_, b)| b[0] == BLOCK).count() < 2
            } else {
                q.iter()
                    .filter(|(p, b)| *p == sender && b[0] != BLOCK)
                    .count()
                    < 32
            };
            if q.len() < 512 && room {
                q.push_back((sender, payload.to_vec()));
            }
        }
        return true;
    }
    // During playback no normal game messages are to be simulated on
    // the waiting screen. The network stack still handles disconnects.
    ISOLATED.load(Ordering::Acquire)
}

pub fn receive() -> VecDeque<(u8, Vec<u8>)> {
    std::mem::take(&mut *QUEUE.lock().unwrap_or_else(|e| e.into_inner()))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seat {
    pub id: u32,
    pub peer: u8,
    pub local: u32,
    pub bot: bool,
}

#[derive(Debug, Clone)]
pub struct Audience {
    pub generation: u64,
    pub host: u32,
    pub local_leader: u32,
    pub is_host: bool,
    pub local_peer: u8,
    pub seats: Vec<Seat>,
    pub peers: Vec<u8>,
}

unsafe fn connections(session: Ptr) -> Vec<(u8, u8)> {
    unsafe {
        let guard = std::pin::pin!(Storage::<8>::new(Some(ffi::drop_lock_guard)));
        guard.create(|dst| {
            ffi::init_lock_guard(dst, session.add(ONLINE_SESSION_CONNECTED_PEERS_LOCK))
        });
        let peers = view::elements::<152>(session.add(ONLINE_SESSION_CONNECTED_PEERS));
        (0..peers.len())
            .map(|i| {
                let p = peers.get(i);
                (*p.add(PEER_PEER_ID), *p.add(PEER_CONN_ID))
            })
            .collect()
    }
}

/// # Safety
/// Menu owner thread, outside mutation of the roster.
pub unsafe fn audience() -> Option<Audience> {
    unsafe {
        let net = lifetime::lobby();
        if !online_is_active(net) || !*net.add(ONLINE_LOBBY_WAITING).cast::<bool>() {
            return None;
        }
        let session = *net.add(ONLINE_ONLINE_SESSION).cast::<Ptr>();
        if session.is_null() {
            return None;
        }
        Some(Audience {
            generation: GENERATION.load(Ordering::Acquire),
            host: ffi::online_lobby_host_player_id(net),
            local_leader: ffi::online_local_lobby_leader_player_id(net),
            is_host: online_is_hosting(net),
            local_peer: crate::online::lobby::online_local_peer_id(net),
            seats: crate::online::roster::seats(session)
                .into_iter()
                .filter(|s| s.connected || s.bot)
                .map(|s| Seat {
                    id: s.id,
                    peer: s.peer,
                    local: s.local,
                    bot: s.bot,
                })
                .collect(),
            peers: connections(session).into_iter().map(|p| p.0).collect(),
        })
    }
}

/// # Safety
/// Call from the menu or playback thread, before disposing the lobby.
/// Peer IDs come from the transport, never from an untrusted packet.
pub unsafe fn send(to: u8, bytes: &[u8]) {
    if !valid(bytes) {
        return;
    }
    unsafe {
        let net = lifetime::lobby();
        if !online_is_active(net) || !*net.add(ONLINE_LOBBY_WAITING).cast::<bool>() {
            return;
        }
        let session = *net.add(ONLINE_ONLINE_SESSION).cast::<Ptr>();
        if session.is_null() {
            return;
        }
        let Some((_, conn)) = connections(session).into_iter().find(|p| p.0 == to) else {
            return;
        };
        let mut frame = Vec::with_capacity(bytes.len() + MAGIC.len());
        frame.extend_from_slice(MAGIC);
        frame.extend_from_slice(bytes);
        ffi::transport_send_message_to_connection(
            net.add(ONLINE_NET),
            conn,
            frame.as_mut_ptr(),
            frame.len() as u32,
            true,
            true,
            0,
        );
        ffi::atomic_base_add_assign(net.add(ONLINE_NET_BYTES_OUT), frame.len() as u64);
        ffi::atomic_base_next(net.add(ONLINE_NET_MSGS_OUT));
    }
}

#[derive(Default)]
pub struct Setup {
    pub devices: BTreeMap<i32, usize>,
    pub count: usize,
}

impl Setup {
    /// # Safety
    /// The main thread must own a waiting lobby and have no loaded level.
    pub unsafe fn enter() -> Result<Self, String> {
        CLOSING.lock().unwrap_or_else(|e| e.into_inner()).clear();
        let room = unsafe { audience() }.ok_or("There is no waiting lobby.")?;
        let count = room
            .seats
            .iter()
            .filter(|s| !s.bot && s.peer == room.local_peer)
            .count();
        if !(1..=32).contains(&count) {
            return Err("Wait for a local player slot.".into());
        }
        let devices = unsafe { input::viewer_devices() };
        if ISOLATED.swap(true, Ordering::AcqRel) {
            return Err("A replay is already open.".into());
        }
        unsafe {
            let net = lifetime::instance();
            crate::online::lobby::online_reset_local_party_for_role(net);
        }
        Ok(Self { devices, count })
    }

    /// # Safety
    /// Restore only after all workers have released the playback scene.
    pub unsafe fn restore(self) {
        unsafe {
            if !isolated() {
                return;
            }
            let net = lifetime::instance();
            if online_is_active(net) || online_is_awaiting_shutdown(net) {
                stop_multiplayer(net, false);
            }
            crate::online::lobby::online_reset_local_party_for_role(net);
            ISOLATED.store(false, Ordering::Release);
            let input = crate::services::input_instance();
            input::input_set_up_for_x_players(input, self.count as u32, true);
            for (device, seat) in self.devices {
                if seat >= self.count {
                    continue;
                }
                if device < 0 {
                    input::input_bind_local_keyboard(input, seat as i32);
                } else {
                    input::input_bind_local_joystick(input, device, seat as i32);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn authenticated_peer_is_kept_and_one_peer_cannot_fill_the_queue() {
        reset();
        assert!(!intercept(1, b"ordinary packet"));
        assert!(intercept(1, MAGIC));
        let mut payload = MAGIC.to_vec();
        payload.extend_from_slice(&[5; LIMIT + 1]);
        assert!(intercept(1, &payload));
        payload.truncate(9);
        for _ in 0..40 {
            assert!(intercept(4, &payload));
        }
        assert!(intercept(2, &payload));
        let q = receive();
        assert_eq!(q.len(), 33);
        assert_eq!(q.back(), Some(&(2, vec![5])));

        let mut block = MAGIC.to_vec();
        block.resize(MAGIC.len() + BLOCK_HEADER, BLOCK);
        assert!(intercept(1, &block));
        block.resize(block.len() + BLOCK_BYTES + 1, 0);
        assert!(intercept(1, &block));
        assert!(receive().is_empty());
        block.pop();
        for peer in 1..10 {
            assert!(intercept(peer, &block));
        }
        assert!(intercept(1, &payload));
        let q = receive();
        assert_eq!(q.len(), 3);
        assert_eq!(q.back(), Some(&(1, vec![5])));
    }
}
