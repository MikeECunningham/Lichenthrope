//! Star topology. Authentication assigns one contiguous range of seats per
//! computer. The host merges a complete input row in seat order, independent
//! of packet arrival order. Only human inputs and heartbeat digests go out.
mod history;
mod live;
use super::super::environment::Environment;
use super::connection::Stream;
use super::pause::Pulse;
use super::*;
use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
    mpsc::SyncSender,
};

const MAX_PLAYERS: u32 = 32;
// Maximum playout delay plus the maximum prediction window and a tick
// in flight. The game cannot legitimately send another row before a read.
const QUEUE: usize = MAX_DELAY as usize + MAX_PREDICTION as usize + 2;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Seats {
    pub base: u32,
    pub count: u32,
}
impl Seats {
    pub(super) fn end(self) -> u32 {
        self.base + self.count
    }
    fn contains(self, id: u32) -> bool {
        (self.base..self.end()).contains(&id)
    }
    fn assignment(self, total: u32) -> [u8; 52] {
        let mut data = [0; 52];
        data[..3].copy_from_slice(&[self.base as u8, self.count as u8, total as u8]);
        data
    }
    fn accept(row: &[u8; 52], local: u8, host: u8) -> Result<(Self, u32), String> {
        let [base, count, total] = row.first_chunk::<3>().copied().unwrap();
        if count != local
            || base < host
            || u32::from(total) > MAX_PLAYERS
            || u32::from(base) + u32::from(count) > u32::from(total)
            || row[3..].iter().any(|&v| v != 0)
        {
            return Err("Invalid command seat assignment".into());
        }
        Ok((
            Self {
                base: base.into(),
                count: count.into(),
            },
            total.into(),
        ))
    }
}

struct Peer {
    stream: Stream,
    tx: Codec,
    rx: Codec,
    seats: Seats,
}

fn join(addr: &str, secret: &str) -> Result<TcpStream, String> {
    let mut last = "No command peer address".to_string();
    for endpoint in addr.to_socket_addrs().map_err(describe)? {
        check(endpoint.ip().is_loopback(), secret)?;
        match TcpStream::connect_timeout(&endpoint, Duration::from_secs(6)) {
            Ok(s) => return Ok(s),
            Err(e) => last = describe(e),
        }
    }
    Err(last)
}
fn check(local: bool, secret: &str) -> Result<(), String> {
    if !local && secret.len() < 16 {
        return Err("Set the same LICHENTHROPE_LINK_KEY (at least 16 bytes) on every computer for a non-loopback command link".into());
    }
    Ok(())
}
fn handshake(
    mut stream: Stream,
    secret: &str,
    ours: &[u8; HELLO],
    host: bool,
    base: u32,
) -> Result<(Peer, [u8; HELLO]), String> {
    if let Stream::Direct(tcp) = &stream {
        tcp.set_nodelay(true).map_err(describe)?;
    }
    stream
        .set_read_timeout(Some(Duration::from_secs(6)))
        .map_err(describe)?;
    stream
        .set_write_timeout(Some(Duration::from_secs(2)))
        .map_err(describe)?;
    let mut theirs = [0; HELLO];
    stream.write_all(ours).map_err(describe)?;
    stream.read_exact(&mut theirs).map_err(describe)?;
    let key = agree(secret, ours, &theirs, host)?;
    let mut tag = [0; 32];
    stream
        .write_all(proof(&key, host).as_bytes())
        .map_err(describe)?;
    stream.read_exact(&mut tag).map_err(describe)?;
    if proof(&key, !host) != tag {
        return Err("Command link keys do not match".into());
    }
    stream.set_read_timeout(Some(TIMEOUT)).map_err(describe)?;
    let seats = Seats {
        base,
        count: theirs[12].into(),
    };
    Ok((
        Peer {
            stream,
            tx: Codec::new(key, host),
            rx: Codec::new(key, !host),
            seats,
        },
        theirs,
    ))
}

// Use one deadline for the whole group. A participant who never joins
// must not keep the host waiting after the admitted guests have timed out.
fn accept_before(
    listener: &TcpListener,
    deadline: Instant,
    attempt: &Attempt,
) -> Result<TcpStream, String> {
    listener.set_nonblocking(true).map_err(describe)?;
    loop {
        attempt.check()?;
        let Some(time) = deadline.checked_duration_since(Instant::now()) else {
            return Err("Timed out waiting for all command participants".into());
        };
        match listener.accept() {
            Ok((stream, _)) => {
                stream.set_nonblocking(false).map_err(describe)?;
                return Ok(stream);
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {}
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(describe(e)),
        }
        let ms = time.as_millis().clamp(1, 125) as i32;
        #[cfg(unix)]
        let ready = {
            use std::os::fd::AsRawFd;
            let mut fd = libc::pollfd {
                fd: listener.as_raw_fd(),
                events: libc::POLLIN,
                revents: 0,
            };
            // SAFETY: listener and the single pollfd live across the call.
            unsafe { libc::poll(&mut fd, 1, ms) }
        };
        #[cfg(windows)]
        let ready = {
            use std::os::windows::io::AsRawSocket;
            use windows_sys::Win32::Networking::WinSock::{POLLIN, WSAPOLLFD, WSAPoll};
            let mut fd = WSAPOLLFD {
                fd: listener.as_raw_socket() as usize,
                events: POLLIN,
                revents: 0,
            };
            // SAFETY: the listener owns the socket for the duration of WSAPoll.
            unsafe { WSAPoll(&mut fd, 1, ms) }
        };
        if ready < 0 {
            #[cfg(unix)]
            let e = std::io::Error::last_os_error();
            #[cfg(windows)]
            let e = std::io::Error::from_raw_os_error(unsafe {
                windows_sys::Win32::Networking::WinSock::WSAGetLastError()
            });
            if e.kind() != std::io::ErrorKind::Interrupted {
                return Err(describe(e));
            }
        }
    }
}

/// Before the game mounts assets each computer must know how many local
/// avatars to create, the global seed and its own range of command seats.
pub(super) struct Group {
    peers: Vec<Peer>,
    pub local: Seats,
    pub total: u32,
    pub challenge: [u8; HELLO],
}

impl Group {
    pub fn open(opts: &Options, header: &Header, end: u64) -> Result<Self, String> {
        let secret = std::env::var("LICHENTHROPE_LINK_KEY").unwrap_or_default();
        let count = opts.seats.unwrap_or(1);
        let ours =
            hello(header, end, count, opts.delay.unwrap_or(DEFAULT_DELAY)).map_err(describe)?;
        Self::connect(opts, &secret, ours, &Attempt::default())
    }

    pub fn connect(
        opts: &Options,
        secret: &str,
        ours: [u8; HELLO],
        attempt: &Attempt,
    ) -> Result<Self, String> {
        attempt.check()?;
        let count = ours[12];
        if let Some(addr) = &opts.host {
            let addr = addr
                .parse::<std::net::SocketAddr>()
                .map_err(|_| "Expected host bind IP:port")?;
            check(addr.ip().is_loopback(), secret)?;
            let listener = TcpListener::bind(addr).map_err(describe)?;
            eprintln!(
                "Command host listening on {}",
                listener.local_addr().map_err(describe)?
            );
            let local = Seats {
                base: 0,
                count: count.into(),
            };
            let mut total = local.end();
            let mut peers = Vec::new();
            let deadline = Instant::now() + TIMEOUT;
            while peers.len() < usize::from(opts.peers.unwrap_or(1)) {
                let stream = accept_before(&listener, deadline, attempt)?;
                let (peer, _) = match attempt.admit(stream, |socket| {
                    handshake(socket, secret, &ours, true, total)
                }) {
                    Ok(pair) => pair,
                    // A mistyped code or an unrelated connection must not
                    // remove admitted players or close an open invitation.
                    Err(_) if ours.starts_with(ROOM_PROTOCOL) => {
                        attempt.check()?;
                        continue;
                    }
                    Err(error) => return Err(error),
                };
                total = peer.seats.end();
                if total > MAX_PLAYERS {
                    return Err("The room exceeds 32 command seats".into());
                }
                eprintln!(
                    "Command participant admitted to seats {}-{}",
                    peer.seats.base + 1,
                    total
                );
                peers.push(peer);
            }
            Self::assign(peers, local, total, ours)
        } else {
            let stream = join(opts.join.as_deref().ok_or("Missing command peer")?, secret)?;
            Self::guest(stream.into(), secret, ours, attempt)
        }
    }

    /// Join the command seats in the host lobby's connection order, never
    /// the order in which people happen to finish loading. A peer cannot
    /// enlarge its range by claiming an extra local split screen here.
    pub fn lobby(
        ours: [u8; HELLO],
        host: bool,
        mut connections: Vec<(u8, lichenthrope_game::screening::Commands)>,
        attempt: &Attempt,
    ) -> Result<Self, String> {
        if !host {
            if connections.len() != 1 {
                return Err("Missing lobby host".into());
            }
            return Self::guest(
                Stream::Lobby(connections.pop().unwrap().1),
                "",
                ours,
                attempt,
            );
        }
        let local = Seats {
            base: 0,
            count: ours[12].into(),
        };
        let mut total = local.end();
        let mut peers = Vec::with_capacity(connections.len());
        for (expected, command) in connections {
            let (peer, _) = attempt.admit(Stream::Lobby(command), |socket| {
                handshake(socket, "", &ours, true, total)
            })?;
            if peer.seats.count != u32::from(expected) || peer.seats.end() > MAX_PLAYERS {
                return Err("A player's split-screen seats changed. Start the match again.".into());
            }
            total = peer.seats.end();
            peers.push(peer);
        }
        Self::assign(peers, local, total, ours)
    }

    fn assign(
        mut peers: Vec<Peer>,
        local: Seats,
        total: u32,
        ours: [u8; HELLO],
    ) -> Result<Self, String> {
        for peer in &mut peers {
            peer.tx
                .send_setup(&mut peer.stream, &peer.seats.assignment(total))
                .map_err(describe)?;
        }
        Ok(Self {
            peers,
            local,
            total,
            challenge: ours,
        })
    }

    fn guest(
        stream: Stream,
        secret: &str,
        ours: [u8; HELLO],
        attempt: &Attempt,
    ) -> Result<Self, String> {
        let count = ours[12];
        let (mut peer, challenge) =
            attempt.admit(stream, |socket| handshake(socket, secret, &ours, false, 0))?;
        let row = peer.rx.receive_setup(&mut peer.stream).map_err(describe)?;
        let (local, total) = Seats::accept(&row, count, challenge[12])?;
        Ok(Self {
            peers: vec![peer],
            local,
            total,
            challenge,
        })
    }

    pub fn manifest(
        &mut self,
        draft: Option<super::super::resume::Offer>,
    ) -> Result<super::super::resume::Offer, String> {
        if let Some(draft) = draft {
            let offer = draft.with_party(self.total)?;
            let message = serde_json::to_vec(&offer).map_err(|e| e.to_string())?;
            for peer in &mut self.peers {
                peer.tx
                    .send_invite(&mut peer.stream, &message)
                    .map_err(describe)?;
            }
            Ok(offer)
        } else {
            let host = &mut self.peers[0];
            let bytes = host.rx.receive_invite(&mut host.stream).map_err(describe)?;
            serde_json::from_slice(&bytes).map_err(|_| "Invalid lobby invitation.".into())
        }
    }

    pub fn start(
        mut self,
        env: &mut Environment,
        end: u64,
        first: u64,
        recorded: bool,
    ) -> Result<Transport, String> {
        let host = self.local.base == 0;
        if host {
            // Fold per-device preferences into the host rules in the same
            // order as the assigned seats. Content must match at every hop.
            for peer in &mut self.peers {
                let data = peer.rx.receive_setup(&mut peer.stream).map_err(describe)?;
                if recorded {
                    // All saved seats already share the initial mask. Guest
                    // additions are recorded on their respective join ticks.
                    if data != env.offer() {
                        return Err("The saved rules differ between players.".into());
                    }
                } else {
                    env.accept(&data, true, peer.seats.base, peer.seats.count)?;
                }
            }
            for peer in &mut self.peers {
                peer.tx
                    .send_setup(&mut peer.stream, &env.offer())
                    .map_err(describe)?;
            }
        } else {
            let p = &mut self.peers[0];
            p.tx.send_setup(&mut p.stream, &env.offer())
                .map_err(describe)?;
            let data = p.rx.receive_setup(&mut p.stream).map_err(describe)?;
            if recorded {
                env.adopt_recorded(&data)?;
            } else {
                env.adopt(&data, self.local.base, self.local.count)?;
            }
        }
        Transport::new(self, end, first)
    }
}

pub(super) struct Transport {
    requests: live::Requests,
    tx: Option<SyncSender<Packet>>,
    pub rx: Receiver<Result<Packet, String>>,
    pub control: Receiver<Pulse>,
    sockets: Vec<Stream>,
    reader: Option<thread::JoinHandle<()>>,
    writer: Option<thread::JoinHandle<()>>,
    sent: Arc<AtomicU64>,
}

// Both ends count wire rows identically. Pause pulses have a separate delivery
// queue and do not consume a simulation tick or heartbeat. A chapter boundary
// keeps the authenticated sequence but resets the tick within that chapter.
fn receive(
    end: u64,
    first: u64,
    output: SyncSender<Result<Packet, String>>,
    signal: SyncSender<Pulse>,
    mut read: impl FnMut(u64) -> Option<Result<Packet, String>>,
) {
    let mut tick = first;
    while tick < end {
        let Some(result) = read(tick) else { return };
        let packet = match result.and_then(|packet| {
            if let Some(pulse) = Pulse::read(&packet)? {
                signal
                    .try_send(pulse)
                    .map_err(|_| "Command control queue stopped or full")?;
                return Ok(None);
            }
            tick = if packet.boundary()?.is_some() {
                0
            } else {
                tick + 1
            };
            Ok(Some(packet))
        }) {
            Ok(Some(p)) => Ok(p),
            Ok(None) => continue,
            Err(e) => Err(e),
        };
        let failed = packet.is_err();
        if output.send(packet).is_err() || failed {
            break;
        }
    }
}

impl Transport {
    fn new(group: Group, end: u64, first: u64) -> Result<Self, String> {
        let delay = u64::from(group.challenge[13]);
        let mut peers = group.peers;
        let mut sockets = Vec::with_capacity(peers.len());
        for p in &mut peers {
            p.stream.set_read_timeout(None).map_err(describe)?;
            sockets.push(p.stream.try_clone().map_err(describe)?);
        }
        let (output, rx) = mpsc::sync_channel(QUEUE);
        let (signal, control) = mpsc::sync_channel(1);
        let (tx, local) = mpsc::sync_channel::<Packet>(QUEUE);
        let sent = Arc::new(AtomicU64::new(0));
        let counter = sent.clone();
        let (requests, inbox) = live::channel();
        let builder = thread::Builder::new().name("command input".into());
        let (reader, writer) = if group.local.base == 0 {
            let reader = builder
                .spawn(move || {
                    // Direct invitations have a fixed roster. Only an open lobby
                    // (including a solo host) needs the handover window.
                    let lobby = peers.iter().all(|p| matches!(p.stream, Stream::Lobby(_)));
                    let mut late = live::Relay::default();
                    receive(end, first, output, signal, |tick| {
                        let mut packet = local.recv().ok()?;
                        let start = if lobby
                            && Pulse::read(&packet).is_ok_and(|v| v.is_none())
                            && packet.boundary().is_ok_and(|v| v.is_none())
                        {
                            late.begin(&inbox, tick, delay, &mut peers)
                        } else {
                            vec![]
                        };
                        let local_count = packet.delta.len();
                        packet.delta.extend_from_slice(&start);
                        let mut row = relay(&mut peers, &packet, &local, tick, end);
                        if lobby && let Ok(value) = &mut row {
                            // Move the original host inputs into the sliding
                            // window. The return row already includes arrivals.
                            packet.delta.truncate(local_count);
                            value.delta.extend(start);
                            late.remember(tick, packet.delta, value);
                        }
                        counter.store(peers.iter().map(|p| p.tx.bytes).sum(), Ordering::Relaxed);
                        Some(row)
                    });
                })
                .map_err(describe)?;
            (reader, None)
        } else {
            let Peer {
                mut stream,
                mut rx,
                mut tx,
                ..
            } = peers.pop().ok_or("No host")?;
            // Reading a complete row can require input that hasn't been sent
            // yet. Keep the guest writer independent of both that blocking
            // read and the simulation. There is one codec per direction and
            // the queue preserves order even across map changes and pauses.
            let mut send = stream.try_clone().map_err(describe)?;
            let writer = thread::Builder::new()
                .name("command output".into())
                .spawn(move || {
                    while let Ok(packet) = local.recv() {
                        if let Err(e) = tx.send(&mut send, &packet.delta, packet.checksum) {
                            eprintln!("Command output stopped: {e}");
                            // Wake the reader immediately instead of waiting for a
                            // full command timeout on an unusable connection.
                            send.shutdown();
                            break;
                        }
                        counter.store(tx.bytes, Ordering::Relaxed);
                    }
                })
                .map_err(describe)?;
            let reader = builder
                .spawn(move || {
                    receive(end, first, output, signal, |tick| {
                        Some(rx.read(&mut stream, heartbeat(tick, end)).map_err(describe))
                    });
                })
                .map_err(describe)?;
            (reader, Some(writer))
        };
        Ok(Self {
            requests,
            tx: Some(tx),
            rx,
            control,
            sockets,
            reader: Some(reader),
            writer,
            sent,
        })
    }
    pub fn publish(&self, delta: &[Change], checksum: Option<Digest>) -> Result<(), String> {
        self.tx
            .as_ref()
            .ok_or("Connection ended")?
            .try_send(Packet {
                delta: delta.to_vec(),
                checksum,
            })
            .map_err(|e| format!("Command relay stopped or backlogged: {e}"))
    }
    /// At the scheduled end the final relay acknowledges every guest
    /// packet. The peer can read the last packet while send() is still
    /// returning, before our writer has published its byte count. Join
    /// that writer before reporting the final total. During early exits
    /// there may be unsent speculative rows. Leave shutdown to Drop so
    /// we never wait here for a peer that has already stopped reading.
    pub fn finish_output(&mut self, complete: bool) -> Result<u64, String> {
        if complete && let Some(writer) = self.writer.take() {
            self.tx.take();
            writer
                .join()
                .map_err(|_| "Command writer panicked".to_owned())?;
        }
        Ok(self.sent.load(Ordering::Relaxed))
    }
}
impl Drop for Transport {
    fn drop(&mut self) {
        self.tx.take();
        self.rx = mpsc::channel().1;
        for s in &self.sockets {
            s.shutdown();
        }
        for w in [self.reader.take(), self.writer.take()]
            .into_iter()
            .flatten()
        {
            let _ = w.join();
        }
    }
}

const DISAGREE: &str = "The group reached different levels or transition ticks.";
fn align(
    id: [u8; 32],
    mut receive: impl FnMut(u64) -> Result<Packet, String>,
) -> Result<(), String> {
    for n in 1..=u64::from(MAX_PREDICTION) {
        if let Some(theirs) = receive(n)?.boundary()? {
            return if theirs == id {
                Ok(())
            } else {
                Err(DISAGREE.into())
            };
        }
    }
    Err(DISAGREE.into())
}

/// Validate the entire row before delivering any peer's changes. Host and
/// guests predict only missing remote holds. No machine receives its own
/// input as a remote correction.
fn relay(
    peers: &mut [Peer],
    host: &Packet,
    local: &Receiver<Packet>,
    tick: u64,
    end: u64,
) -> Result<Packet, String> {
    let checked = heartbeat(tick, end);
    if let Some(authority) = Pulse::read(host)? {
        let mut resume = authority == Pulse::Resume;
        for peer in peers.iter_mut() {
            let row = peer.rx.read(&mut peer.stream, checked).map_err(describe)?;
            match Pulse::read(&row)? {
                Some(Pulse::Resume) => resume |= authority == Pulse::Open,
                Some(Pulse::Stay) => {}
                _ => return Err("Peer disagreed about pause tick".into()),
            }
        }
        let answer = if resume { Pulse::Resume } else { Pulse::Stay }.packet(checked);
        for peer in peers {
            peer.tx
                .send(&mut peer.stream, &answer.delta, answer.checksum)
                .map_err(describe)?;
        }
        return Ok(answer);
    }
    let mut transition = host.boundary()?;
    let host_done = transition.is_some();
    let mut ready = 0u32;
    let mut diverged = 0u32;
    let mut aggregate = Packet {
        delta: vec![],
        checksum: host.checksum,
    };
    for (idx, p) in peers.iter_mut().enumerate() {
        let mut row = p.rx.read(&mut p.stream, checked).map_err(describe)?;
        if Pulse::read(&row)?.is_some() {
            return Err("Premature pause exchange".into());
        }
        if let Some(id) = row.boundary()? {
            if transition
                .replace(id)
                .is_some_and(|previous| previous != id)
            {
                return Err(DISAGREE.into());
            }
            ready |= 1 << idx;
            continue;
        }
        if row
            .delta
            .iter()
            .any(|Change(a, _)| a.1 == RETURN || crate::chronicle::arrivals::tagged(&a.1))
        {
            return Err("Only the host can end a match or add a player.".into());
        }
        place(&mut row.delta, p.seats.count, p.seats.base)?;
        if row.checksum != host.checksum {
            diverged |= 1 << idx;
            aggregate.checksum = row.checksum;
        }
        aggregate.delta.extend(row.delta);
    }
    // Each sender can have a different number of uncommitted speculative
    // rows. The receiver knows that sender's heartbeat position, so consume
    // those rows independently before restarting the common tick counter.
    if let Some(id) = transition {
        if end != u64::MAX {
            return Err("Unexpected map transition".into());
        }
        if !host_done {
            align(id, |_| {
                local
                    .recv_timeout(TIMEOUT)
                    .map_err(|_| "Host did not advance".into())
            })?;
        }
        for (idx, p) in peers.iter_mut().enumerate() {
            if ready & (1 << idx) == 0 {
                align(id, |n| {
                    p.rx.read(&mut p.stream, heartbeat(tick + n, end))
                        .map_err(describe)
                })?;
            }
        }
        let marker = Packet::level(id, checked);
        for peer in peers {
            peer.tx
                .send(&mut peer.stream, &marker.delta, marker.checksum)
                .map_err(describe)?;
        }
        return Ok(marker);
    }
    let mut others = Vec::with_capacity(host.delta.len() + aggregate.delta.len());
    for (idx, p) in peers.iter_mut().enumerate() {
        others.clear();
        others.extend(
            host.delta
                .iter()
                .chain(&aggregate.delta)
                .filter(|v| !p.seats.contains(v.0.0))
                .cloned(),
        );
        // If the group disagrees, give each participant a real differing
        // observation. Sending only the host's digest would let all guests
        // matching the host publish a replay of a divergent session.
        let checksum = if diverged & (1 << idx) == 0 {
            aggregate.checksum
        } else {
            host.checksum
        };
        p.tx.send(&mut p.stream, &others, checksum)
            .map_err(describe)?;
    }
    Ok(aggregate)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pair() -> (TcpStream, TcpStream) {
        let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let stream = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (other, _) = listener.accept().unwrap();
        other
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        (stream, other)
    }
    #[test]
    fn every_peer_observes_a_split_even_if_it_matches_the_host() {
        // Same, lone outlier in either position, both disagree the same
        // way, and three different answers. Check the real codec both ways.
        for guests in [[1, 1], [2, 1], [1, 2], [2, 2], [2, 3]] {
            let mut peers = Vec::new();
            let mut sockets = Vec::new();
            for (index, tag) in guests.iter().enumerate() {
                let (stream, mut socket) = pair();
                Codec::new([5; 32], false)
                    .send(&mut socket, &[], Some([*tag; 16]))
                    .unwrap();
                peers.push(Peer {
                    stream: stream.into(),
                    tx: Codec::new([5; 32], true),
                    rx: Codec::new([5; 32], false),
                    seats: Seats {
                        base: index as u32 + 1,
                        count: 1,
                    },
                });
                sockets.push(socket);
            }
            let host = Packet {
                delta: vec![],
                checksum: Some([1; 16]),
            };
            let (_, local) = std::sync::mpsc::channel();
            let reply = relay(&mut peers, &host, &local, 0, 1).unwrap();
            let split = guests != [1, 1];
            assert_eq!(reply.checksum.unwrap() != [1; 16], split);
            for (mut socket, tag) in sockets.into_iter().zip(guests) {
                let response = Codec::new([5; 32], true).read(&mut socket, true).unwrap();
                assert_eq!(response.checksum.unwrap() != [tag; 16], split);
                assert!(response.delta.is_empty());
            }
        }
    }
    fn guest(end: u64) -> (Transport, TcpStream) {
        let (stream, other) = pair();
        let group = Group {
            peers: vec![Peer {
                stream: stream.into(),
                tx: Codec::new([5; 32], false),
                rx: Codec::new([5; 32], true),
                seats: Seats { base: 0, count: 1 },
            }],
            local: Seats { base: 1, count: 1 },
            total: 2,
            challenge: [0; HELLO],
        };
        (Transport::new(group, end, 0).unwrap(), other)
    }
    #[test]
    fn guest_writer_works_while_input_is_blocked() {
        let (mut guest, mut host) = guest(2);
        let mut incoming = Codec::new([5; 32], false);
        let mut outgoing = Codec::new([5; 32], true);
        // Withhold inbound rows until all outbound commands are delivered.
        for id in [1, 2] {
            guest.publish(&[], Some([id; 16])).unwrap();
        }
        for id in [1, 2] {
            assert_eq!(
                incoming.read(&mut host, true).unwrap().checksum,
                Some([id; 16])
            );
        }
        let pulse = Pulse::Stay.packet(true);
        outgoing
            .send(&mut host, &pulse.delta, pulse.checksum)
            .unwrap();
        for id in [3, 4] {
            outgoing.send(&mut host, &[], Some([id; 16])).unwrap();
        }
        assert_eq!(
            guest.control.recv_timeout(Duration::from_secs(3)).unwrap(),
            Pulse::Stay
        );
        for id in [3, 4] {
            assert_eq!(
                guest
                    .rx
                    .recv_timeout(Duration::from_secs(3))
                    .unwrap()
                    .unwrap()
                    .checksum,
                Some([id; 16])
            );
        }
        assert_eq!(incoming.bytes, guest.finish_output(true).unwrap());
        assert!(guest.writer.is_none());
        assert!(guest.publish(&[], None).is_err());
    }
    #[test]
    fn disconnected_guest_wakes_and_joins_both_workers() {
        let (client, socket) = guest(u64::MAX);
        drop(socket);
        assert!(
            client
                .rx
                .recv_timeout(Duration::from_secs(3))
                .unwrap()
                .is_err()
        );
        drop(client);
        let (guest, mut socket) = guest(u64::MAX);
        drop(guest);
        assert_eq!(socket.read(&mut [0; 1]).unwrap(), 0);
    }
    #[test]
    fn scene_change_accepts_only_a_bounded_tail_and_the_same_manifest() {
        let id = [4; 32];
        let skip = |_| {
            Ok(Packet {
                delta: vec![],
                checksum: None,
            })
        };
        assert!(
            align(id, |n| if n == u64::from(MAX_PREDICTION) {
                Ok(Packet::level(id, true))
            } else {
                skip(n)
            })
            .is_ok()
        );
        assert!(align(id, skip).is_err());
        assert!(align(id, |_| Ok(Packet::level([0; 32], false))).is_err());
        let mut mixed = Packet::level(id, false);
        mixed
            .delta
            .push(Change(Action(1, b"up".to_vec()), State::default()));
        assert!(mixed.boundary().is_err());
    }

    #[test]
    fn ranges_include_every_controller_once() {
        for total in 2..=32 {
            for base in 1..total {
                let count = (total - base).min(16);
                let span = Seats { base, count };
                assert_eq!(
                    Seats::accept(&span.assignment(total), count as u8, 1).unwrap(),
                    (span, total)
                );
                assert_eq!(
                    (0..total).filter(|&n| span.contains(n)).count(),
                    count as usize
                );
            }
        }
        let s = Seats { base: 3, count: 4 }.assignment(7);
        assert!(Seats::accept(&s, 4, 4).is_err());
        assert!(Seats::accept(&s, 3, 1).is_err());
        assert!(Seats::accept(&Seats { base: 25, count: 8 }.assignment(33), 8, 1).is_err());
        assert!(Seats::accept(&Seats { base: 25, count: 8 }.assignment(32), 8, 1).is_err());
    }
}
