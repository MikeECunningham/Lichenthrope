//! Connection-scoped, reliable replay controls. The ordinary lobby stays
//! alive while each computer mounts a separate local match. The simulator
//! can never broadcast the recording's actors to the audience, or accidentally
//! add a viewing party's bots to the film.
use super::*;
use crate::user_input::input;
pub use lichenthrope_transport::Commands;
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
static PLAYING: AtomicBool = AtomicBool::new(false);
static ADMIT: AtomicBool = AtomicBool::new(false);
static ISOLATED: AtomicBool = AtomicBool::new(false);
thread_local! {
    static SOCKET: Cell<bool> = const { Cell::new(false) };
    static LAST_ADMISSION: Cell<Option<std::time::Instant>> = const {Cell::new(None)};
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
    // During a live match admit only the handshake packets filtered by
    // lobby_packet below. A screening has no admission lane at all.
    showing() && !playing()
}

pub fn playing() -> bool {
    PLAYING.load(Ordering::Acquire)
}

/// The open lobby owns admission policy. It must not be read from the
/// simulated room, whose controllers are all local by construction.
///
/// # Safety
/// The driver must own the waiting room on its main thread.
pub unsafe fn admission(change: Option<bool>) -> Option<bool> {
    if !playing() || !isolated() {
        return None;
    }
    let room = unsafe { lifetime::lobby() };
    if !unsafe { online_is_hosting(room) }
        || unsafe { room.add(ONLINE_LOBBY_HONOUR_MODE).cast::<bool>().read() }
    {
        return None;
    }
    if let Some(value) = change {
        unsafe {
            room.add(ONLINE_LOBBY_ALLOW_LATECOMERS)
                .cast::<bool>()
                .write(value);
        }
        ADMIT.store(value, Ordering::Release);
    }
    Some(ADMIT.load(Ordering::Acquire))
}

/// A mismatched match no longer has a verified input history to serve.
pub fn stop_arrivals() {
    ADMIT.store(false, Ordering::Release);
}

pub(super) fn reject_late() -> bool {
    showing() && (!playing() || !ADMIT.load(Ordering::Acquire))
}

pub(super) fn lobby_packet(tag: u16) -> bool {
    use crate::online::message::kind::PacketKind;
    matches!(
        PacketKind::decode(tag),
        Some(PacketKind::PCSBuildVersionMessage | PacketKind::PCSClientParametersMessage)
    )
}

// Access the suspended roster only on the game thread. No reference to
// that roster may be retained by the simulation or a worker.
pub(crate) unsafe fn with_party<R>(apply: impl FnOnce(Ptr) -> R) -> R {
    use crate::online::lobby::party;
    debug_assert!(isolated());
    struct Resume;
    impl Drop for Resume {
        fn drop(&mut self) {
            crate::profiles::swap_bindings();
            party::swap_rooms();
            SOCKET.set(false);
        }
    }
    SOCKET.set(true);
    party::swap_rooms();
    crate::profiles::swap_bindings();
    let _resume = Resume;
    apply(unsafe { lifetime::lobby() })
}

/// Drive only membership on the real lobby. The gameplay world is advanced
/// exclusively by commands, including the tick on which a new seat appears.
///
/// # Safety
/// The session owner must call between frames, outside the virtual world.
pub unsafe fn arrivals() -> Option<(Audience, Vec<crate::timeline::Arrival>)> {
    // Closing to new connections does not interrupt one already admitted
    // to the waiting room and still loading.
    if !playing() || !isolated() {
        return None;
    }
    use crate::online::lobby::party;
    let net = unsafe { lifetime::lobby() };
    if !unsafe { online_is_hosting(net) } {
        return None;
    }
    // Waiting-room traffic runs on a separate clock. No roster walks or
    // player-name copies in the 120 Hz command loop.
    if LAST_ADMISSION
        .get()
        .is_some_and(|t| t.elapsed() < std::time::Duration::from_millis(100))
    {
        return None;
    }
    LAST_ADMISSION.set(Some(std::time::Instant::now()));
    unsafe {
        with_party(|net| {
            let session = net.add(ONLINE_ONLINE_SESSION).cast::<Ptr>().read();
            if session.is_null() {
                return None;
            }
            ffi::online_handle_connections_to_be_closed(net);
            online_check_pending_messages(net);
            {
                let _peers = view::sync::lock(session.add(ONLINE_SESSION_CONNECTED_PEERS_LOCK));
                ffi::client_connection_manager_update(
                    session.add(ONLINE_SESSION_CLIENT_CONNECTION_MANAGER),
                );
            }
            let room = audience()?;
            let roster = crate::online::roster::collect(session, |s, state| {
                let name = crate::text::bytes(state.add(PLAYER_STATE_PLAYERNAME));
                crate::timeline::Arrival {
                    id: s.id,
                    index: s.local,
                    team: s.team,
                    policy: party::arrival_policy(),
                    ledge_assist: false,
                    name: String::from_utf8_lossy(name).into_owned(),
                }
            });
            Some((room, roster))
        })
    }
}

/// Reject a failed admission without ending a match for the existing players.
///
/// # Safety
/// Called by the session driver between frames with the current lobby.
pub unsafe fn reject(room: &Audience, peer: u8) {
    if !isolated() || !room.is_host || room.generation != GENERATION.load(Ordering::Acquire) {
        return;
    }
    unsafe {
        let net = lifetime::lobby();
        let session = net.add(ONLINE_ONLINE_SESSION).cast::<Ptr>().read();
        if !session.is_null()
            && let Some((_, conn)) = connections(session).into_iter().find(|p| p.0 == peer)
        {
            ffi::online_close_connection(net, conn, 2012);
        }
    }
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

#[derive(Debug, Clone, PartialEq, Eq)]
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

/// Dropping an interrupted transition releases the unopened port. It can
/// only be promoted on the original lobby, after its commands are ready.
pub struct Reservation {
    generation: u64,
    listener: lichenthrope_transport::Listener,
}
impl Reservation {
    pub(crate) unsafe fn bind(net: Ptr) -> Result<Self, &'static str> {
        let listener =
            unsafe { crate::network::lobby::reserve(net.add(ONLINE_NET)) }.map_err(|e| {
                crate::timeline::log(true, &format!("Could not reserve lobby port: {e}"));
                "Could not open the game port."
            })?;
        Ok(Self {
            generation: GENERATION.load(Ordering::Acquire),
            listener,
        })
    }

    /// # Safety
    /// The driver owns the waiting room and has verified the local roster.
    pub unsafe fn activate(self, room: &Audience) -> bool {
        unsafe {
            let net = lifetime::lobby();
            self.generation == room.generation
                && self.generation == GENERATION.load(Ordering::Acquire)
                && online_is_local_only_session(net)
                && room.is_host
                && room.peers.is_empty()
                && online_is_hosting(net)
                && net.add(ONLINE_LOBBY_WAITING).cast::<bool>().read()
                && crate::network::lobby::stage(net.add(ONLINE_NET), self.listener)
                && crate::online::lobby::online_open_lobby_to_network(net, room.host)
        }
    }
}

/// # Safety
/// Called only by the exclusive game driver, before updating the menu.
pub unsafe fn waiting_party() -> Option<Audience> {
    unsafe {
        let net = lifetime::lobby();
        if isolated() || !online_is_active(net) || online_is_local_only_session(net) {
            return None;
        }
        audience()
    }
}

/// Only the menu owner may open a game stream, using the authenticated
/// lobby peer ID. A guest can only accept the stream opened by its host.
///
/// # Safety
/// The caller must own the waiting lobby on the main thread.
pub unsafe fn commands(room: &Audience, peer: u8) -> Result<Option<Commands>, String> {
    unsafe {
        let net = lifetime::lobby();
        if !room.peers.contains(&peer)
            || room.generation != GENERATION.load(Ordering::Acquire)
            || room.is_host != online_is_hosting(net)
            || !*net.add(ONLINE_LOBBY_WAITING).cast::<bool>()
        {
            return Err("The lobby changed before the match started.".into());
        }
        let session = *net.add(ONLINE_ONLINE_SESSION).cast::<Ptr>();
        if session.is_null() {
            return Err("The lobby closed.".into());
        }
        let (_, conn) = connections(session)
            .into_iter()
            .find(|p| p.0 == peer)
            .ok_or("A player left the lobby.")?;
        crate::network::lobby::commands(net.add(ONLINE_NET), conn, room.is_host)
            .map_err(|e| format!("Could not open the match connection: {e}"))
    }
}

/// Exiting directly from a film or live match skips the normal return to
/// the menu. Retire the suspended transport while the runtime is still
/// available, before static destruction starts.
pub(super) unsafe fn shutdown() {
    if !isolated() {
        return;
    }
    PLAYING.store(false, Ordering::Release);
    ADMIT.store(false, Ordering::Release);
    ISOLATED.store(false, Ordering::Release);
    crate::online::lobby::party::swap_rooms();
    unsafe {
        let net = lifetime::lobby();
        ffi::online_close_host_browser(net);
        stop_multiplayer(net, false);
    }
}

#[derive(Default)]
pub struct Setup {
    pub devices: BTreeMap<i32, usize>,
    pub count: usize,
}

/// # Safety
/// The game driver has restored the party and its profiles on the owner thread.
pub unsafe fn refresh_party() {
    unsafe {
        let room = lifetime::lobby();
        if isolated() || !online_is_active(room) || !*room.add(ONLINE_LOBBY_WAITING).cast::<bool>()
        {
            return;
        }
        // The first computer back may send while others still filter out
        // lobby traffic. Cover both orders. A host publishes its current
        // roster, and guests ask for it after their own scene is retired.
        if online_is_hosting(room) {
            crate::online::lobby::online_broadcast_lobby(room);
        } else {
            let request = br#"{"action":"return_to_lobby"}"#;
            crate::online::host_values::with_string(request, |payload| {
                crate::online::lobby::online_submit_lobby_request(room, payload)
            });
        }
    }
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
            crate::online::lobby::party::swap_rooms();
            let net = lifetime::instance();
            crate::online::lobby::online_reset_local_party_for_role(net);
        }
        Ok(Self { devices, count })
    }

    pub fn play(&self) {
        // SAFETY: the setup owns the suspended lobby until restore.
        let allow = unsafe {
            let room = lifetime::lobby();
            room.add(ONLINE_LOBBY_ALLOW_LATECOMERS)
                .cast::<bool>()
                .read()
                && !room.add(ONLINE_LOBBY_HONOUR_MODE).cast::<bool>().read()
        };
        ADMIT.store(allow, Ordering::Release);
        PLAYING.store(true, Ordering::Release);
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
            PLAYING.store(false, Ordering::Release);
            ADMIT.store(false, Ordering::Release);
            crate::online::lobby::party::reset();
            crate::online::lobby::party::swap_rooms();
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
