// SPDX-License-Identifier: Apache-2.0
//! A typed bridge from the session's small connection IDs to QUIC.
//! Only the owner touches the game callback. No mutex is held across it.
mod sockets;
use crate::{Ptr, online::online::online_on_connection_change, text};
use lichenthrope_transport::{Bytes, Channel, Listener, Traffic};
pub(crate) use sockets::Change;
use sockets::{Sockets, endpoint};
use std::{
    net::SocketAddr,
    sync::{Mutex, MutexGuard},
};

#[repr(C)]
struct Driver {
    sockets: Box<Mutex<Sockets>>,
    online: Ptr,
}

/// Replaces transport-owned containers in the engine's reserved region.
/// Releasing the engine follows joining both online and browser workers.
pub(crate) unsafe fn construct(this: Ptr, callback: Ptr) {
    const { assert!(size_of::<Driver>() <= 544 && align_of::<Driver>() <= 8) }
    unsafe {
        this.cast::<Driver>().write(Driver {
            sockets: Box::default(),
            online: callback,
        });
    }
}
pub(crate) unsafe fn release_framework(this: Ptr) {
    unsafe {
        this.cast::<Driver>().drop_in_place();
    }
}
unsafe fn lock<'a>(this: Ptr) -> MutexGuard<'a, Sockets> {
    // SAFETY: Online owns storage from construct through release_framework.
    let guard = unsafe { &*this.cast::<Driver>() };
    guard.sockets.lock().unwrap_or_else(|e| e.into_inner())
}
pub(crate) unsafe fn initialize(_this: Ptr) {
    // The I/O worker starts on the first request to listen or connect.
}
pub(crate) unsafe fn dispose(this: Ptr) {
    let old = unsafe { lock(this) }.retire_session();
    drop(old);
}
pub(crate) unsafe fn default_port() -> u16 {
    u16::try_from(unsafe { crate::internal::config::lookup::integer("mp_port") })
        .ok()
        .filter(|p| *p != 0)
        .unwrap_or(25744)
}
unsafe fn address(s: Ptr) -> Option<SocketAddr> {
    endpoint(
        std::str::from_utf8(unsafe { text::bytes(s) }).ok()?,
        unsafe { default_port() },
    )
}
pub(crate) unsafe fn update(this: Ptr) {
    let changes = unsafe { lock(this) }.update();
    for (id, change) in changes {
        let online = unsafe { (*this.cast::<Driver>()).online };
        if !online.is_null() {
            unsafe { online_on_connection_change(online, id, change) };
        }
    }
}
unsafe fn host_address() -> SocketAddr {
    SocketAddr::new(std::net::Ipv6Addr::UNSPECIFIED.into(), unsafe {
        default_port()
    })
}
pub(crate) unsafe fn reserve(this: Ptr) -> std::io::Result<Listener> {
    unsafe { lock(this).reserve(host_address()) }
}
pub(crate) unsafe fn stage(this: Ptr, socket: Listener) -> bool {
    unsafe { lock(this).stage(socket, host_address()) }
}
pub(crate) unsafe fn create_listen_socket_ip(this: Ptr, local: Ptr) -> u8 {
    let address = unsafe { address(local).unwrap_or_else(|| host_address()) };
    match unsafe { lock(this) }.listen(address) {
        Ok(id) => {
            eprintln!("QUIC listening on port {}", address.port());
            id
        }
        Err(e) => {
            eprintln!("Could not start lobby on {address} ({e})");
            0
        }
    }
}
pub(crate) unsafe fn close_listen_socket(this: Ptr, id: u8) {
    unsafe { lock(this) }.stop_listening(id);
}
pub(crate) unsafe fn connect_by_ip_address(this: Ptr, host: Ptr, id: Ptr, timeout: i32) -> bool {
    let Some(addr) = (unsafe { address(host) }) else {
        return false;
    };
    match unsafe { lock(this) }.dial(addr, timeout) {
        Ok(conn) => {
            unsafe { id.write(conn) };
            true
        }
        Err(e) => {
            eprintln!("Could not dial {addr} ({e})");
            false
        }
    }
}
pub(crate) unsafe fn close_connection(this: Ptr, conn: u8, reason: i32) {
    unsafe { lock(this) }.close(conn, reason);
}
pub(crate) unsafe fn receive(this: Ptr, id: u8) -> Option<Bytes> {
    unsafe { lock(this) }.peer(id)?.receive()
}
/// Obtain an owned, independent stream. No pointer into the live session
/// or the socket table escapes the lobby mutex.
pub(crate) unsafe fn commands(
    this: Ptr,
    id: u8,
    host: bool,
) -> std::io::Result<Option<lichenthrope_transport::Commands>> {
    unsafe { lock(this) }
        .peer(id)
        .ok_or(std::io::ErrorKind::NotConnected)?
        .commands(host)
}
pub(crate) unsafe fn send_message_to_connection(
    this: Ptr,
    id: u8,
    buffer: Ptr,
    size: u32,
    reliable: bool,
    _flush: bool,
    lane: i32,
) {
    if buffer.is_null() || size == 0 {
        return;
    }
    let bytes = unsafe { std::slice::from_raw_parts(buffer, size as usize) };
    if let Some(peer) = unsafe { lock(this) }.peer(id) {
        let channel = match (reliable, lane) {
            (true, _) => Channel::Reliable,
            (false, 2) => Channel::Sound,
            _ => Channel::Realtime,
        };
        peer.send_on(bytes, channel);
    }
}

#[repr(C)]
#[derive(Default)]
struct Status {
    ping: i32,
    quality_local: f32,
    quality_remote: f32,
    tx_packets: f32,
    tx_bytes: f32,
    rx_packets: f32,
    rx_bytes: f32,
    send_rate: i32,
    unreliable: i32,
    reliable: i32,
    unacknowledged: i32,
    queue: i64,
}
impl From<Traffic> for Status {
    fn from(s: Traffic) -> Self {
        Self {
            ping: s.ping_ms,
            quality_local: s.quality,
            quality_remote: s.quality,
            tx_packets: s.outgoing_packets,
            tx_bytes: s.outgoing_bytes,
            rx_packets: s.incoming_packets,
            rx_bytes: s.incoming_bytes,
            send_rate: s.send_rate,
            unreliable: s.pending_unreliable,
            reliable: s.pending_reliable,
            unacknowledged: 0,
            queue: s.queue_micros,
        }
    }
}
pub(crate) unsafe fn get_connection_status(this: Ptr, id: u8, status: Ptr) {
    const { assert!(size_of::<Status>() == 56) }
    let s = unsafe { lock(this) }
        .peer(id)
        .map_or_else(Status::default, |p| p.traffic().into());
    unsafe {
        status.cast::<Status>().write(s);
    }
}

pub(crate) unsafe fn begin_host_probe(this: Ptr, input: &str) -> u32 {
    let Some(addr) = endpoint(input, unsafe { default_port() }) else {
        return 0;
    };
    unsafe { lock(this) }.begin_probe(addr).unwrap_or_default()
}
pub(crate) unsafe fn poll_host_probe(this: Ptr, id: u32) -> Result<Option<(Bytes, i32)>, ()> {
    unsafe { lock(this) }.status(id)
}
pub(crate) unsafe fn close_host_probe(this: Ptr, id: u32) {
    unsafe { lock(this) }.close_probe(id);
}
pub(crate) unsafe fn remote_address(this: Ptr, id: u8, ip: Ptr, steam_id: Ptr) -> bool {
    let mut sockets = unsafe { lock(this) };
    let Some(peer) = sockets.peer(id) else {
        return false;
    };
    let remote = peer.address();
    let addr = SocketAddr::new(remote.ip().to_canonical(), remote.port()).to_string();
    unsafe {
        text::assign_n(ip, addr.as_ptr().cast_mut(), addr.len() as u64);
        steam_id.cast::<u64>().write(0);
    }
    true
}
pub(crate) unsafe fn begin_migration_listener(this: Ptr, secret: Ptr) -> bool {
    unsafe {
        lock(this)
            .prepare(host_address(), text::bytes(secret))
            .is_ok()
    }
}
pub(crate) unsafe fn begin_migration_probe(this: Ptr, ip: Ptr, _steam: u64, secret: Ptr) -> bool {
    let Some(addr) = (unsafe { address(ip) }) else {
        return false;
    };
    unsafe { lock(this).handoff(addr, text::bytes(secret)).is_ok() }
}
pub(crate) unsafe fn set_migration_reply(this: Ptr, reply: Ptr) {
    unsafe { lock(this).reply(text::bytes(reply)) }
}
pub(crate) unsafe extern "C" fn migration_reply(output: Ptr, this: Ptr) -> Ptr {
    let sockets = unsafe { lock(this) };
    unsafe {
        text::from_bytes(
            output,
            sockets.reply.as_ptr().cast_mut(),
            sockets.reply.len() as u64,
        )
    };
    output
}
pub(crate) unsafe fn stop_migration_probes(this: Ptr) {
    unsafe { lock(this) }.clear_handoff()
}

// This direct-IP build does not ship an account or platform relay SDK.
pub(crate) unsafe fn has_friend_invite_overlay(_: Ptr) -> bool {
    false
}
pub(crate) fn connect_p2_p(_: Ptr, _steam: u64, _id: Ptr) -> bool {
    false
}
