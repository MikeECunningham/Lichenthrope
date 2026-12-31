// SPDX-License-Identifier: Apache-2.0
//! The online session owns small stable IDs. Do not recycle them until the
//! game acknowledges a disconnect, even after Quinn has retired its socket.
use lichenthrope_transport::{Bytes, Dial, Listener, Network, Peer, Purpose};
use std::{
    collections::BTreeMap,
    io,
    net::{IpAddr, SocketAddr},
    time::Duration,
};

const DISCONNECTED: i32 = 1001;
const OPEN: Duration = Duration::from_secs(12);

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Change {
    Connected { greeted: bool },
    Disconnected { reason: i32, remote: bool },
}

pub(super) fn endpoint(input: &str, default: u16) -> Option<SocketAddr> {
    let mut addr = if let Ok(v) = input.parse::<SocketAddr>() {
        v
    } else if let Some(port) = input.strip_prefix(':').filter(|p| !p.contains(':')) {
        SocketAddr::new("::".parse().unwrap(), port.parse().ok()?)
    } else {
        SocketAddr::new(
            input
                .trim_start_matches('[')
                .trim_end_matches(']')
                .parse::<IpAddr>()
                .ok()?,
            default,
        )
    };
    if addr.port() == 0 {
        addr.set_port(default);
    }
    Some(addr)
}

enum Connection {
    Dialing(Dial),
    Open(Box<Peer>),
    /// Reserved until Online removes the peer under the game's lock.
    Retired,
}
impl Connection {
    fn poll(&mut self) -> Option<Change> {
        match self {
            Self::Dialing(dial) => match dial.poll()? {
                Ok(peer) => {
                    *self = Self::Open(Box::new(peer));
                    Some(Change::Connected { greeted: false })
                }
                Err(error) => {
                    *self = Self::Retired;
                    eprintln!("Lobby connection failed ({error})");
                    Some(Change::Disconnected {
                        reason: 2011,
                        remote: false,
                    })
                }
            },
            Self::Open(peer) => {
                let (remote, reason) = peer.reason()?;
                *self = Self::Retired;
                Some(Change::Disconnected { reason, remote })
            }
            Self::Retired => None,
        }
    }
    fn peer(&mut self) -> Option<&mut Peer> {
        match self {
            Self::Open(p) => Some(p),
            _ => None,
        }
    }
    fn receive(&mut self) -> Result<Option<(Bytes, i32)>, ()> {
        self.poll();
        match self {
            Self::Retired => Err(()),
            Self::Dialing(_) => Ok(None),
            Self::Open(peer) => Ok(peer.receive().map(|msg| (msg, peer.ping_ms()))),
        }
    }
}

fn greeting() -> Vec<u8> {
    crate::online::message::wire::host_greeting::with_bytes(|bytes| bytes.to_vec())
}

fn free<T>(map: &BTreeMap<u8, T>) -> Option<u8> {
    (1..255).find(|id| !map.contains_key(id))
}

#[derive(Default)]
pub(super) struct Sockets {
    listeners: BTreeMap<u8, Listener>,
    connections: BTreeMap<u8, Connection>,
    probes: BTreeMap<u32, Connection>,
    next_probe: u32,
    staging: Option<Listener>,
    migration: Option<Connection>,
    pub(super) reply: Vec<u8>,
    network: Option<Network>,
}

impl Sockets {
    /// Drop every gameplay socket at the end of a session. A prepared
    /// listener and authenticated probes belong to the handoff instead.
    /// They need the same I/O runtime and peer identity across the switch.
    pub(super) fn retire_session(&mut self) -> Self {
        let mut old = std::mem::take(self);
        if old.staging.is_some() || old.migration.is_some() {
            self.network = old.network.take();
            self.staging = old.staging.take();
            self.migration = old.migration.take();
            self.reply = std::mem::take(&mut old.reply);
        }
        old
    }
    fn network(&mut self) -> io::Result<&mut Network> {
        if self.network.is_none() {
            self.network = Some(Network::new()?);
        }
        Ok(self.network.as_mut().unwrap())
    }
    pub(super) fn reserve(&mut self, addr: SocketAddr) -> io::Result<Listener> {
        self.network()?.reserve(addr)
    }
    pub(super) fn stage(&mut self, socket: Listener, addr: SocketAddr) -> bool {
        if self.staging.is_some() || socket.local_addr().ok() != Some(addr) {
            return false;
        }
        self.staging = Some(socket);
        true
    }
    pub(super) fn listen(&mut self, addr: SocketAddr) -> io::Result<u8> {
        let id = free(&self.listeners).ok_or_else(|| io::Error::other("no listener slots"))?;
        let listener = if self
            .staging
            .as_ref()
            .and_then(|s| s.local_addr().ok())
            .is_some_and(|a| a.port() == addr.port())
        {
            let mut listener = self.staging.take().unwrap();
            listener.promote(greeting);
            listener
        } else {
            self.network()?.listen(addr, greeting)?
        };
        self.listeners.insert(id, listener);
        Ok(id)
    }
    pub(super) fn stop_listening(&mut self, id: u8) {
        self.listeners.remove(&id);
    }
    pub(super) fn dial(&mut self, addr: SocketAddr, timeout_ms: i32) -> io::Result<u8> {
        let id =
            free(&self.connections).ok_or_else(|| io::Error::other("no available connections"))?;
        let duration = if timeout_ms > 0 {
            Duration::from_millis(timeout_ms as u64)
        } else {
            OPEN
        };
        let dial = self.network()?.connect(addr, Purpose::Game, duration)?;
        self.connections.insert(id, Connection::Dialing(dial));
        Ok(id)
    }
    pub(super) fn close(&mut self, id: u8, reason: i32) {
        if let Some(Connection::Open(peer)) = self.connections.remove(&id) {
            peer.close(reason.try_into().unwrap_or(DISCONNECTED as u32))
        }
    }
    pub(super) fn peer(&mut self, id: u8) -> Option<&mut Peer> {
        self.connections.get_mut(&id)?.peer()
    }
    pub(super) fn update(&mut self) -> Vec<(u8, Change)> {
        let mut changes = vec![];
        for (&id, channel) in &mut self.connections {
            if let Some(change) = channel.poll() {
                changes.push((id, change));
            }
        }
        for listener in self.listeners.values_mut() {
            while let Some(peer) = listener.accept() {
                let Some(id) = free(&self.connections) else {
                    peer.close(1001);
                    continue;
                };
                self.connections
                    .insert(id, Connection::Open(Box::new(peer)));
                changes.push((id, Change::Connected { greeted: true }));
            }
        }
        if let Some(probe) = &mut self.migration {
            for _ in 0..8 {
                let Ok(Some((bytes, _))) = probe.receive() else {
                    break;
                };
                if bytes.len() <= 4096 {
                    self.reply = bytes.to_vec();
                }
            }
        }
        changes
    }
    pub(super) fn begin_probe(&mut self, addr: SocketAddr) -> io::Result<u32> {
        let probe = self
            .network()?
            .connect(addr, Purpose::Probe, Duration::from_secs(4))?;
        loop {
            self.next_probe = self.next_probe.wrapping_add(1).max(1);
            if !self.probes.contains_key(&self.next_probe) {
                break;
            }
        }
        self.probes
            .insert(self.next_probe, Connection::Dialing(probe));
        Ok(self.next_probe)
    }
    pub(super) fn status(&mut self, id: u32) -> Result<Option<(Bytes, i32)>, ()> {
        self.probes.get_mut(&id).ok_or(())?.receive()
    }
    pub(super) fn close_probe(&mut self, id: u32) {
        self.probes.remove(&id);
    }
    pub(super) fn prepare(&mut self, addr: SocketAddr, token: &[u8]) -> io::Result<()> {
        self.clear_handoff();
        self.staging = Some(self.network()?.prepare(addr, token)?);
        Ok(())
    }
    pub(super) fn handoff(&mut self, addr: SocketAddr, token: &[u8]) -> io::Result<()> {
        self.clear_handoff();
        self.migration = Some(Connection::Dialing(self.network()?.connect(
            addr,
            Purpose::Handoff(token.to_vec()),
            OPEN,
        )?));
        Ok(())
    }
    pub(super) fn reply(&self, reply: &[u8]) {
        for listener in self.staging.iter().chain(self.listeners.values()) {
            listener.set_reply(reply);
        }
    }
    pub(super) fn clear_handoff(&mut self) {
        for listener in self.listeners.values_mut() {
            listener.finish_handoff();
        }
        self.staging = None;
        self.migration = None;
        self.reply.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numeric_endpoints_use_configured_port_when_omitted() {
        for (input, expected) in [
            ("::1", "[::1]:25744"),
            ("[::1]", "[::1]:25744"),
            ("1.2.3.4:0", "1.2.3.4:25744"),
            ("1.2.3.4:88", "1.2.3.4:88"),
            (":8000", "[::]:8000"),
        ] {
            assert_eq!(endpoint(input, 25744).unwrap().to_string(), expected);
        }
        assert_eq!(endpoint("invalid", 25744), None);
    }
    #[test]
    fn authenticated_probe_continues_across_the_gameplay_restart() {
        fn expect(sockets: &mut Sockets, expected: &[u8]) {
            let start = std::time::Instant::now();
            while sockets.reply != expected {
                assert!(
                    start.elapsed() < Duration::from_secs(5),
                    "missing handoff state"
                );
                assert!(
                    sockets.update().is_empty(),
                    "probes must not claim a player slot"
                );
                std::thread::sleep(Duration::from_millis(1));
            }
        }

        let mut candidate = Sockets::default();
        let mut host = Sockets::default();
        candidate
            .prepare(([127, 0, 0, 1], 0).into(), b"ticket")
            .unwrap();
        let target = candidate.staging.as_ref().unwrap().local_addr().unwrap();
        host.handoff(target, b"ticket").unwrap();
        expect(&mut host, b"ready");

        candidate.connections.insert(7, Connection::Retired);
        drop(candidate.retire_session());
        assert!(candidate.connections.is_empty());
        let id = candidate.listen(target).unwrap();
        assert!(candidate.staging.is_none());
        candidate.reply(b"hosting");
        expect(&mut host, b"hosting");
        candidate.reply(b"joined");
        expect(&mut host, b"joined");
        host.clear_handoff();
        candidate.clear_handoff();
        assert!(host.reply.is_empty());
        assert_eq!(candidate.listeners[&id].local_addr().unwrap(), target);
    }

    #[test]
    fn retired_id_is_reserved_until_forgotten() {
        let mut sockets = Sockets::default();
        sockets.connections.insert(1, Connection::Retired);
        assert_eq!(free(&sockets.connections), Some(2));
        assert!(sockets.update().is_empty());
        sockets.close(1, 1001);
        assert_eq!(free(&sockets.connections), Some(1));
    }
}
