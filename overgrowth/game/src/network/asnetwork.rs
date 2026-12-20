//! Network/asnetwork from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: asnetwork.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

use crate::{Ptr, dispatch::network::as_network_callback_incoming_tcp_data, text};
use std::{
    collections::BTreeMap,
    io::{self, Read, Write},
    net::{TcpStream, ToSocketAddrs},
    time::Duration,
};

const INVALID: u32 = u32::MAX;
const LIMIT: usize = 16;
const CHUNK: usize = 128;

/// Owned by the engine from Initialize through Dispose. Only the engine
/// thread and its script callbacks touch this. The last word of ASNetwork
/// was the socket-set handle. Its surrounding storage is never traversed.
#[derive(Default)]
struct Connections {
    sockets: BTreeMap<u32, TcpStream>,
    callbacks: Vec<Ptr>,
    last_id: u32,
}

#[derive(Default)]
struct Batch {
    pending: Vec<(u32, Vec<u8>)>,
}

impl Connections {
    fn open(&mut self, host: &str, port: u16) -> io::Result<u32> {
        if self.sockets.len() >= LIMIT {
            return Err(io::Error::other("too many script sockets"));
        }
        let mut result = Err(io::Error::other("no addresses for script host"));
        for addr in (host, port).to_socket_addrs()?.take(8) {
            result = TcpStream::connect_timeout(&addr, Duration::from_secs(2));
            if result.is_ok() {
                break;
            }
        }
        let stream = result?;
        stream.set_nonblocking(true)?;
        let _ = stream.set_nodelay(true);
        loop {
            self.last_id = self.last_id.wrapping_add(1);
            if !matches!(self.last_id, INVALID | 0) && !self.sockets.contains_key(&self.last_id) {
                self.sockets.insert(self.last_id, stream);
                return Ok(self.last_id);
            }
        }
    }

    fn receive(&mut self) -> Batch {
        let mut batch = Batch::default();
        let mut data = [0; CHUNK];
        self.sockets.retain(|&id, stream| {
            // One bounded read instead of re-polling all sockets per byte.
            match stream.read(&mut data) {
                Ok(0) => false,
                Ok(n) => {
                    batch.pending.push((id, data[..n].to_vec()));
                    true
                }
                Err(e) => matches!(
                    e.kind(),
                    io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                ),
            }
        });
        batch
    }
    fn send(&mut self, id: u32, bytes: &[u8]) -> i32 {
        let Some(stream) = self.sockets.get_mut(&id) else {
            return -1;
        };
        let n = stream.write(bytes);
        if n.as_ref().ok() != Some(&bytes.len()) {
            self.sockets.remove(&id);
        }
        n.map_or(-1, |n| n as i32)
    }
}

unsafe fn slot(this: Ptr) -> *mut *mut Connections {
    unsafe { this.add(80).cast() }
}
unsafe fn connections<'a>(this: Ptr) -> Option<&'a mut Connections> {
    unsafe { (*slot(this)).as_mut() }
}

pub(crate) unsafe extern "C" fn as_network_initialize(this: Ptr) {
    unsafe { slot(this).write(Box::into_raw(Box::<Connections>::default())) }
}
pub(crate) unsafe extern "C" fn as_network_dispose(this: Ptr) {
    let previous = unsafe { slot(this).replace(std::ptr::null_mut()) };
    if !previous.is_null() {
        drop(unsafe { Box::from_raw(previous) })
    }
}

pub(crate) unsafe extern "C" fn as_network_update(this: Ptr) {
    let Some(network) = (unsafe { connections(this) }) else {
        return;
    };
    if network.sockets.is_empty() {
        return;
    }
    for (id, mut data) in network.receive().pending {
        // Scripts may close any socket or unsubscribe from inside a callback.
        // Keep packet bytes independent and end all borrows before re-entry.
        let Some(conn) = (unsafe { connections(this) }) else {
            break;
        };
        let callbacks = conn.callbacks.clone();
        for cb in callbacks {
            let Some(conn) = (unsafe { connections(this) }) else {
                return;
            };
            if !conn.sockets.contains_key(&id) {
                break;
            }
            if conn.callbacks.contains(&cb) {
                unsafe {
                    as_network_callback_incoming_tcp_data(
                        cb,
                        id,
                        data.as_mut_ptr(),
                        data.len() as u64,
                    )
                }
            }
        }
    }
}
pub(crate) unsafe extern "C" fn as_network_create_socket_tcp(
    this: Ptr,
    host: Ptr,
    port: u16,
) -> u32 {
    let Some(network) = (unsafe { connections(this) }) else {
        return INVALID;
    };
    let Ok(name) = std::str::from_utf8(unsafe { text::bytes(host) }) else {
        return INVALID;
    };
    network.open(name, port).unwrap_or_else(|e| {
        eprintln!("Script socket to {name}:{port} failed ({e})");
        INVALID
    })
}
pub(crate) unsafe extern "C" fn as_network_destroy_socket_tcp(this: Ptr, sock: u32) {
    if let Some(n) = unsafe { connections(this) } {
        n.sockets.remove(&sock);
    }
}
pub(crate) unsafe extern "C" fn as_network_socket_tcp_send(
    this: Ptr,
    socket: u32,
    buf: Ptr,
    len: u64,
) -> i32 {
    if len > i32::MAX as u64 || len > 0 && buf.is_null() {
        return -1;
    }
    let bytes = if len == 0 {
        &[]
    } else {
        unsafe { std::slice::from_raw_parts(buf, len as usize) }
    };
    unsafe { connections(this) }.map_or(-1, |n| n.send(socket, bytes))
}
pub(crate) unsafe extern "C" fn as_network_is_valid_socket_tcp(this: Ptr, socket: u32) -> bool {
    unsafe { connections(this) }.is_some_and(|n| n.sockets.contains_key(&socket))
}
pub(crate) unsafe extern "C" fn as_network_register_as_network_callback(this: Ptr, cb: Ptr) {
    if let Some(n) = unsafe { connections(this) }
        && !cb.is_null()
    {
        n.callbacks.push(cb)
    }
}
pub(crate) unsafe extern "C" fn as_network_de_register_as_network_callback(this: Ptr, cb: Ptr) {
    if let Some(n) = unsafe { connections(this) }
        && let Some(i) = n.callbacks.iter().position(|&p| p == cb)
    {
        n.callbacks.remove(i);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn script_tcp_receives_bounded_chunks_and_closes_once() {
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let mut connections = Connections::default();
        let id = connections
            .open("localhost", listener.local_addr().unwrap().port())
            .unwrap();
        let (mut peer, _) = listener.accept().unwrap();
        assert_eq!(id, 1);
        assert!(connections.receive().pending.is_empty());
        assert_eq!(connections.send(id, b"hi"), 2);
        let mut reply = [0; 2];
        peer.read_exact(&mut reply).unwrap();
        assert_eq!(&reply, b"hi");
        peer.write_all(&[7; CHUNK + 1]).unwrap();
        drop(peer);
        let mut data = vec![];
        let deadline = std::time::Instant::now() + Duration::from_secs(2);
        while !connections.sockets.is_empty() && std::time::Instant::now() < deadline {
            for (got, chunk) in connections.receive().pending {
                assert!(chunk.len() <= CHUNK);
                assert_eq!(got, id);
                data.extend(chunk);
            }
            std::thread::yield_now();
        }
        assert_eq!(data, [7; CHUNK + 1]);
        assert!(connections.sockets.is_empty());
        assert_eq!(connections.send(id, b"x"), -1);
    }
}
