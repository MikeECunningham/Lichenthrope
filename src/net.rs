//! Direct peer input protocol. Simulation only sees logical actor IDs, ticks
//! and validated commands. UDP order, clocks and packet loss are not causal.
use crate::{
    model::*,
    timeline::{Hash, Timeline, hex},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    io::ErrorKind,
    net::{SocketAddr, ToSocketAddrs, UdpSocket},
};
pub const HEARTBEAT: u64 = 120;
pub const MAX_ROLLBACK: u64 = 96;
const WIRE: u16 = 7;
type Result<T> = std::result::Result<T, String>;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Policy {
    Crash,
    Warn,
    Log,
}
impl Policy {
    pub fn environment() -> Self {
        match std::env::var("LICHENTHROPE_DESYNC").as_deref() {
            Ok("crash") => Self::Crash,
            Ok("log") => Self::Log,
            _ => Self::Warn,
        }
    }
}
/// Each local machine samples a fixed set of human seats. Other human commands can be late.
/// Prediction holds continuous motion/guard, never repeats a one-shot press.
pub struct Rollback {
    timeline: Timeline,
    local: Vec<Id>,
    remote: Vec<Id>,
    delay: Tick,
    local_frames: BTreeMap<Tick, Commands>,
    remote_frames: BTreeMap<Tick, Commands>,
    contiguous: Tick,
    dirty: Option<Tick>,
    outcome: Option<Tick>,
    pub rollbacks: u64,
    pub resimulated: u64,
    hashes: BTreeMap<Tick, Hash>,
    pub verified: Tick,
    notice: String,
    policy: Policy,
}
fn predicted(input: Input) -> Input {
    let mut out = input;
    if !matches!(input.action, Action::Jump | Action::Guard | Action::Crouch) {
        out.action = Action::Idle
    }
    out
}
impl Rollback {
    pub fn new(state: State, local: Id, remote: Id, delay: u16, policy: Policy) -> Result<Self> {
        Self::with_seats(state, vec![local], vec![remote], delay, policy)
    }
    pub fn with_seats(
        mut state: State,
        local: Vec<Id>,
        remote: Vec<Id>,
        delay: u16,
        policy: Policy,
    ) -> Result<Self> {
        if state.tick != 0 {
            return Err("Expected a new game or a recorded timeline".into());
        }
        for id in local.iter().chain(&remote) {
            state.actors.get_mut(id).ok_or("missing peer seat")?.bot = false;
        }
        Self::resume(Timeline::new(state), local, remote, delay, policy)
    }
    pub fn resume(
        mut timeline: Timeline,
        mut local: Vec<Id>,
        mut remote: Vec<Id>,
        delay: u16,
        policy: Policy,
    ) -> Result<Self> {
        if delay > 12 {
            return Err("Expected input delay of 0–12 ticks".into());
        }
        let state = timeline.state();
        state.rules.validate()?;
        if state.game.winner.is_some() {
            return Err("Finished matches can be watched in replay".into());
        }
        local.sort_unstable();
        remote.sort_unstable();
        for group in [&local, &remote] {
            if group.is_empty() || group.windows(2).any(|w| w[0] == w[1]) {
                return Err("Expected distinct seats on each machine".into());
            }
            for id in group {
                if state.actors.get(id).is_none_or(|a| a.bot) {
                    return Err(format!("Missing human seat {id}"));
                }
            }
        }
        if local.len() > 4
            || local.len() + remote.len() > 32
            || state.actors.values().filter(|a| !a.bot).count() != local.len() + remote.len()
            || local.iter().any(|id| remote.contains(id))
        {
            return Err("Each human needs exactly one owner".into());
        }
        let start = state.tick;
        timeline.branch();
        timeline.enable_prediction();
        let delay = Tick::from(delay);
        let empty: BTreeMap<_, _> = (start..start + delay)
            .map(|t| (t, Commands::new()))
            .collect();
        Ok(Self {
            timeline,
            local,
            remote,
            delay,
            local_frames: empty.clone(),
            remote_frames: empty,
            contiguous: start + delay,
            dirty: None,
            outcome: None,
            rollbacks: 0,
            resimulated: 0,
            hashes: BTreeMap::new(),
            verified: start / HEARTBEAT * HEARTBEAT,
            notice: String::new(),
            policy,
        })
    }
    pub fn timeline(&self) -> &Timeline {
        &self.timeline
    }
    pub fn confirmed(&self) -> Tick {
        self.contiguous
            .min(self.timeline.end())
            .min(self.dirty.unwrap_or(Tick::MAX))
    }
    pub fn notice(&self) -> &str {
        &self.notice
    }
    pub fn receive(&mut self, tick: Tick, input: Input) -> Result<()> {
        self.receive_frame(tick, Commands::from([(self.remote[0], input)]))
    }
    pub fn receive_frame(&mut self, tick: Tick, mut input: Commands) -> Result<()> {
        if input.keys().any(|id| !self.remote.contains(id)) {
            return Err("command for foreign seat".into());
        }
        input.retain(|_, i| *i != Input::default());
        if tick > self.timeline.end() + MAX_ROLLBACK + 24 {
            return Err("command outside prediction window".into());
        }
        if let Some(old) = self.remote_frames.get(&tick) {
            return if old == &input {
                Ok(())
            } else {
                Err(format!("conflicting input {tick}"))
            };
        }
        if tick < self.contiguous {
            return Ok(());
        }
        if tick < self.timeline.end() {
            let mut guessed = self.timeline.inputs_at(tick);
            guessed.retain(|id, _| self.remote.contains(id));
            if input != guessed {
                self.dirty = Some(tick.min(self.dirty.unwrap_or(tick)))
            }
        }
        self.remote_frames.insert(tick, input);
        while self.remote_frames.contains_key(&self.contiguous) {
            self.contiguous += 1;
        }
        Ok(())
    }
    fn simulate(&mut self) {
        let t = self.timeline.end();
        let mut cmds = self.local_frames[&t].clone();
        if let Some(frame) = self.remote_frames.get(&t) {
            cmds.extend(frame)
        } else if let Some((_, last)) = self.remote_frames.range(..t).next_back() {
            cmds.extend(last.iter().map(|(&id, &i)| (id, predicted(i))));
        }
        self.timeline.step(cmds);
        let won = self.outcome.is_none() && self.timeline.state().game.winner.is_some();
        if won {
            self.outcome = Some(t + 1);
        }
        if won || (t + 1).is_multiple_of(HEARTBEAT) {
            self.hashes.insert(t + 1, self.timeline.state().hash());
        }
    }
    pub fn reconcile(&mut self) -> Result<()> {
        if let Some(first) = self.dirty.take() {
            let end = self.timeline.end();
            self.timeline.seek(first)?;
            self.timeline.branch();
            self.hashes.split_off(&(first + 1));
            self.outcome = self.outcome.filter(|&at| at <= first);
            while self.timeline.end() < end {
                self.simulate();
            }
            self.rollbacks += 1;
            self.resimulated += end - first;
        }
        // While a win is speculative the input stream must keep running.
        // Once its last command is confirmed every peer trims the same suffix.
        if let Some(at) = self.finished()
            && at < self.timeline.end()
        {
            self.timeline.seek(at)?;
            self.timeline.branch();
            self.hashes.split_off(&(at + 1));
            self.local_frames.split_off(&(at + self.delay));
        }
        Ok(())
    }
    pub fn finished(&self) -> Option<Tick> {
        self.outcome.filter(|&t| t <= self.confirmed())
    }
    fn next_beat(&self, previous: Tick) -> Tick {
        let periodic = previous + HEARTBEAT;
        self.finished()
            .filter(|&t| t > previous)
            .map_or(periodic, |t| t.min(periodic))
    }
    pub fn advance(&mut self, input: Input) -> Result<bool> {
        self.advance_frame(Commands::from([(self.local[0], input)]))
    }
    pub fn advance_frame(&mut self, input: Commands) -> Result<bool> {
        if input.keys().any(|id| !self.local.contains(id)) {
            return Err("command for foreign seat".into());
        }
        self.reconcile()?;
        let now = self.timeline.end();
        if self.finished().is_some() || now >= self.contiguous + MAX_ROLLBACK {
            return Ok(false);
        }
        self.local_frames.insert(now + self.delay, input);
        self.simulate();
        let oldest = now.saturating_sub(2 * MAX_ROLLBACK + 24);
        self.remote_frames.retain(|t, _| *t >= oldest);
        self.local_frames.retain(|t, _| *t >= oldest);
        Ok(true)
    }
    pub fn heartbeat(&self, t: Tick) -> Option<Hash> {
        if t <= self.confirmed() {
            self.hashes.get(&t).copied()
        } else {
            None
        }
    }
    pub fn check(&mut self, t: Tick, remote: Hash) -> bool {
        if t != self.next_beat(self.verified) || !self.compare(t, remote) {
            return false;
        }
        self.verified = t;
        true
    }
    fn compare(&mut self, t: Tick, remote: Hash) -> bool {
        let Some(local) = self.heartbeat(t) else {
            return false;
        };
        if local != remote {
            let msg = format!(
                "DESYNC at tick {t} local {} peer {}",
                hex(local),
                hex(remote)
            );
            match self.policy {
                Policy::Crash => panic!("{msg}"),
                Policy::Warn => {
                    eprintln!("{msg}");
                    self.notice = format!("DESYNC AT TICK {t}    Game states differ. See log.")
                }
                Policy::Log => eprintln!("{msg}"),
            }
        }
        true
    }
}
#[derive(Serialize, Deserialize)]
struct Packet {
    // Peer-local sequence numbers, never clocks or simulation time.
    ping: u16,
    pong: u16,
    wire: u16,
    session: u64,
    echo: u64,
    node: u8,
    delay: u16,
    hello: Option<Hash>,
    ack: Tick,
    start: Tick,
    inputs: Vec<(u8, Vec<Input>)>,
    verified: Tick,
    beat: Option<(Tick, Hash)>,
}

const MTU: usize = 1200;
impl Packet {
    // Four seats can issue distinct, parameterized orders on every frame.
    // A truncated datagram is unreadable. Keep the oldest unacknowledged
    // input first and let the next cumulative ACK advance the window.
    fn encode(mut self) -> Result<Vec<u8>> {
        loop {
            let bytes = rmp_serde::to_vec(&self).map_err(|e| e.to_string())?;
            if bytes.len() <= MTU {
                return Ok(bytes);
            }
            if self.inputs.len() <= 1 {
                return Err("input exceeds datagram size".into());
            }
            self.inputs.pop();
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Machine {
    pub address: String,
    pub seats: Vec<Id>,
}
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(transparent)]
pub struct Party(pub Vec<Machine>);
impl Party {
    pub fn read(path: &str) -> Result<Self> {
        let party: Self = serde_json::from_slice(&std::fs::read(path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
        party.validate()?;
        Ok(party)
    }
    fn validate(&self) -> Result<()> {
        if !(2..=32).contains(&self.0.len()) {
            return Err("Expected 2–32 machines".into());
        }
        let mut used = std::collections::BTreeSet::new();
        for m in &self.0 {
            if !(1..=4).contains(&m.seats.len())
                || m.seats
                    .iter()
                    .any(|&id| id == 0 || id > 32 || !used.insert(id))
            {
                return Err("Each machine needs 1–4 distinct seats numbered 1–32".into());
            }
        }
        Ok(())
    }
    pub fn pair(
        bind: String,
        peer: String,
        host: bool,
        host_seats: Vec<Id>,
        guest_seats: Vec<Id>,
    ) -> (Self, usize) {
        let (a, b) = if host { (bind, peer) } else { (peer, bind) };
        (
            Self(vec![
                Machine {
                    address: a,
                    seats: host_seats,
                },
                Machine {
                    address: b,
                    seats: guest_seats,
                },
            ]),
            usize::from(!host),
        )
    }
}
struct Peer {
    node: u8,
    ids: Vec<Id>,
    session: Option<u64>,
    ready: bool,
    ack: Tick,
    verified: Tick,
    checked: Tick,
    stale: u32,
    answer: u16,
    probe: Option<(u16, std::time::Instant)>,
    latency: Option<u32>,
}
/// Every endpoint sends only its own local seats. Peers acknowledge a tick
/// once all foreign seats at that tick and earlier are present. The slowest
/// receipt bounds the sender's retained history and heartbeat garbage collection.
pub struct Link {
    socket: UdpSocket,
    game: Rollback,
    node: u8,
    genesis: Hash,
    first: Tick,
    session: u64,
    peers: BTreeMap<SocketAddr, Peer>,
    fragments: BTreeMap<Tick, Commands>,
    polls: u64,
    pub sent: u64,
    pub received: u64,
}
impl Link {
    pub fn open(bind: &str, peer: &str, host: bool, state: State, delay: u16) -> Result<Self> {
        Self::open_seats(bind, peer, host, state, delay, vec![1], vec![3])
    }
    pub fn open_seats(
        bind: &str,
        peer: &str,
        host: bool,
        state: State,
        delay: u16,
        host_ids: Vec<Id>,
        guest_ids: Vec<Id>,
    ) -> Result<Self> {
        let (party, node) = Party::pair(bind.into(), peer.into(), host, host_ids, guest_ids);
        Self::start(party, node, state, delay)
    }
    pub fn start(party: Party, node: usize, mut state: State, delay: u16) -> Result<Self> {
        if state.tick != 0 {
            return Err("Use resume for existing games".into());
        }
        for id in party.0.iter().flat_map(|p| &p.seats) {
            state
                .actors
                .get_mut(id)
                .ok_or_else(|| format!("Missing seat {id}"))?
                .bot = false;
        }
        state.rules.host = party.0.first().and_then(|m| m.seats.first()).copied();
        Self::resume(party, node, Timeline::new(state), delay)
    }
    pub fn resume(party: Party, node: usize, timeline: Timeline, delay: u16) -> Result<Self> {
        party.validate()?;
        let local = party.0.get(node).ok_or("Unknown machine index")?;
        let socket =
            UdpSocket::bind(&local.address).map_err(|e| format!("{}  {e}", local.address))?;
        Self::resume_bound(party, node, timeline, delay, socket)
    }
    /// Keep the port reserved by the lobby across the TCP to UDP handoff.
    pub(crate) fn resume_bound(
        mut party: Party,
        node: usize,
        timeline: Timeline,
        delay: u16,
        socket: UdpSocket,
    ) -> Result<Self> {
        party.validate()?;
        for m in &mut party.0 {
            m.seats.sort_unstable()
        }
        let local = party.0.get(node).ok_or("Unknown machine index")?;
        let own = socket.local_addr().map_err(|e| e.to_string())?;
        socket.set_nonblocking(true).map_err(|e| e.to_string())?;
        let remote = party
            .0
            .iter()
            .enumerate()
            .filter(|(n, _)| *n != node)
            .flat_map(|(_, m)| m.seats.iter().copied())
            .collect();
        let game = Rollback::resume(
            timeline,
            local.seats.clone(),
            remote,
            delay,
            Policy::environment(),
        )?;
        let order: Vec<_> = party.0.iter().map(|m| &m.seats).collect();
        let genesis =
            *blake3::hash(&rmp_serde::to_vec(&(game.timeline.state().hash(), order)).unwrap())
                .as_bytes();
        let first = game.contiguous;
        let mut peers = BTreeMap::new();
        for (n, m) in party.0.into_iter().enumerate() {
            if n == node {
                continue;
            }
            let addr = m
                .address
                .to_socket_addrs()
                .map_err(|e| format!("{}  {e}", m.address))?
                .find(|addr| addr.is_ipv4() == own.is_ipv4())
                .ok_or("Address family mismatch")?;
            if addr == own || peers.contains_key(&addr) {
                return Err("Duplicate peer address".into());
            }
            peers.insert(
                addr,
                Peer {
                    node: n as u8,
                    ids: m.seats,
                    session: None,
                    ready: false,
                    ack: first,
                    verified: game.verified,
                    checked: game.verified,
                    stale: 0,
                    answer: 0,
                    probe: None,
                    latency: None,
                },
            );
        }
        let tag = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;
        Ok(Self {
            socket,
            game,
            node: node as u8,
            genesis,
            first,
            peers,
            session: tag.max(1),
            fragments: BTreeMap::new(),
            polls: 0,
            sent: 0,
            received: 0,
        })
    }
    pub fn timeline(&self) -> &Timeline {
        &self.game.timeline
    }
    pub fn is_host(&self) -> bool {
        self.node == 0
    }
    pub fn interrupted(&self) -> bool {
        self.peers.values().any(|p| p.stale > 120)
    }
    /// Copy only the confirmed prefix. Keep the live link intact until the
    /// replacement lobby is bound, so a failed bind can be retried.
    pub fn recovery(&self) -> Result<(Timeline, Vec<Id>, u16)> {
        if !self.is_host() {
            return Err("Only the host can reopen a match".into());
        }
        if self.game.finished().is_some() {
            return Err("This match is over".into());
        }
        Ok((
            self.timeline().copy_at(self.game.confirmed())?,
            self.game.local.clone(),
            self.game.delay as u16,
        ))
    }
    pub fn ping_ms(&self, actor: Id) -> Option<u32> {
        if self.game.local.contains(&actor) {
            return Some(0);
        }
        self.peers
            .values()
            .find(|p| p.ids.contains(&actor) && p.stale <= 120)?
            .latency
    }
    pub fn save_confirmed(&self, path: &str) -> Result<()> {
        self.timeline().save_at(path, self.game.confirmed())
    }
    pub fn rollback(&self) -> &Rollback {
        &self.game
    }
    pub fn notice(&self) -> &str {
        self.game.notice()
    }
    pub fn status(&self) -> String {
        let waiting = self.peers.values().filter(|p| !p.ready).count();
        if waiting != 0 {
            return format!("Waiting for {waiting} peer(s)");
        }
        if self.interrupted() {
            return "Connection interrupted".into();
        }
        format!(
            "{} predicted   {} rollbacks   sync {}",
            self.timeline().end() - self.game.confirmed(),
            self.game.rollbacks,
            self.game.verified
        )
    }
    fn send(&mut self) -> Result<()> {
        let end = self.timeline().end() + self.game.delay;
        for (&addr, peer) in &mut self.peers {
            let start = peer.ack.min(end.saturating_sub(4)).max(self.first);
            let mut inputs: Vec<(u8, Vec<Input>)> = vec![];
            for (_, frame) in self.game.local_frames.range(start..).take(12) {
                let row: Vec<_> = self
                    .game
                    .local
                    .iter()
                    .map(|id| frame.get(id).copied().unwrap_or_default())
                    .collect();
                if let Some((n, last)) = inputs.last_mut()
                    && last == &row
                {
                    *n += 1
                } else {
                    inputs.push((1, row));
                }
            }
            let t = self.game.next_beat(peer.verified);
            let ping = if self.polls.is_multiple_of(60) && peer.ready {
                let seq = ((self.polls / 60) % 65535 + 1) as u16;
                peer.probe = Some((seq, std::time::Instant::now()));
                seq
            } else {
                0
            };
            let packet = Packet {
                ping,
                pong: std::mem::take(&mut peer.answer),
                wire: WIRE,
                session: self.session,
                echo: peer.session.unwrap_or(0),
                node: self.node,
                delay: self.game.delay as u16,
                hello: (!peer.ready || self.polls.is_multiple_of(30) || end < self.first + 4)
                    .then_some(self.genesis),
                ack: self.game.contiguous,
                start,
                inputs,
                verified: peer.checked,
                beat: self.game.heartbeat(t).map(|h| (t, h)),
            };
            let bytes = packet.encode()?;
            match self.socket.send_to(&bytes, addr) {
                Ok(n) => self.sent += n as u64,
                Err(e)
                    if matches!(
                        e.kind(),
                        ErrorKind::WouldBlock | ErrorKind::ConnectionRefused
                    ) => {}
                Err(e) => return Err(e.to_string()),
            }
        }
        Ok(())
    }
    fn receive(&mut self) -> Result<()> {
        let mut buf = [0; MTU];
        for _ in 0..64 + self.peers.len() * 4 {
            let (n, addr) = match self.socket.recv_from(&mut buf) {
                Ok(n) => n,
                Err(e)
                    if matches!(
                        e.kind(),
                        ErrorKind::WouldBlock | ErrorKind::ConnectionRefused
                    ) =>
                {
                    break;
                }
                Err(e) => return Err(e.to_string()),
            };
            let Some(peer) = self.peers.get_mut(&addr) else {
                continue;
            };
            self.received += n as u64;
            let Ok(p) = rmp_serde::from_slice::<Packet>(&buf[..n]) else {
                continue;
            };
            if peer.session.is_some_and(|tag| tag != p.session)
                || p.echo != 0 && p.echo != self.session
            {
                continue;
            }
            if peer.session.is_none() && p.hello.is_none() {
                continue;
            }
            if p.wire != WIRE
                || p.delay as Tick != self.game.delay
                || p.node != peer.node
                || p.hello.is_some_and(|h| h != self.genesis)
            {
                return Err("Incompatible session. Check seats, version, seed, save tick, input delay, map and mods.".into());
            }
            peer.session = Some(p.session);
            if p.echo != self.session {
                continue;
            }
            peer.ready = true;
            peer.stale = 0;
            if p.ping != 0 {
                peer.answer = p.ping
            }
            if let Some((token, sent)) = peer.probe
                && p.pong == token
            {
                let sample = sent.elapsed().as_millis().min(9999) as u32;
                peer.latency = Some(
                    peer.latency
                        .map_or(sample, |old| (old * 3 + sample + 2) / 4),
                );
                peer.probe = None;
            }
            let now = self.game.timeline.end();
            let span: usize = p.inputs.iter().map(|(n, _)| *n as usize).sum();
            if span > 12
                || p.inputs
                    .iter()
                    .any(|(n, row)| *n == 0 || row.len() != peer.ids.len())
                || p.start.saturating_add(span as Tick) > now + MAX_ROLLBACK + 25
            {
                continue;
            }
            peer.ack = peer.ack.max(p.ack.min(now + self.game.delay));
            let mut at = p.start;
            for (count, input) in p.inputs {
                for _ in 0..count {
                    let tick = at;
                    at += 1;
                    if tick < self.game.contiguous || self.game.remote_frames.contains_key(&tick) {
                        continue;
                    }
                    let frame = self.fragments.entry(tick).or_default();
                    for (&id, &value) in peer.ids.iter().zip(&input) {
                        if frame
                            .insert(id, value)
                            .is_some_and(|previous| previous != value)
                        {
                            return Err(format!("Conflicting input at {tick}"));
                        }
                    }
                    if frame.len() == self.game.remote.len() {
                        self.game
                            .receive_frame(tick, self.fragments.remove(&tick).unwrap())?;
                    }
                }
            }
            if (p.verified.is_multiple_of(HEARTBEAT) || self.game.finished() == Some(p.verified))
                && p.verified <= now
            {
                peer.verified = peer.verified.max(p.verified)
            }
            if let Some((t, h)) = p.beat
                && t == self.game.next_beat(peer.checked)
                && self.game.compare(t, h)
            {
                peer.checked = t;
            }
        }
        self.game.verified = self.peers.values().map(|p| p.checked).min().unwrap();
        let oldest = self
            .peers
            .values()
            .map(|p| p.verified)
            .min()
            .unwrap()
            .min(self.game.verified);
        self.game.hashes.retain(|t, _| *t > oldest);
        Ok(())
    }
    pub fn update(&mut self, input: Input) -> Result<()> {
        self.update_frame(Commands::from([(self.game.local[0], input)]))
    }
    pub fn update_frame(&mut self, input: Commands) -> Result<()> {
        self.polls += 1;
        for peer in self.peers.values_mut() {
            peer.stale = peer.stale.saturating_add(1)
        }
        self.receive()?;
        let ready = self.peers.values().all(|p| p.ready);
        if ready
            && self
                .peers
                .values()
                .all(|p| self.timeline().end() < p.ack + MAX_ROLLBACK)
        {
            self.game.advance_frame(input)?;
        } else {
            self.game.reconcile()?
        }
        if self.polls.is_multiple_of(2) || !ready {
            self.send()?
        }
        Ok(())
    }
}

#[cfg(test)]
mod packet_tests {
    use super::*;
    #[test]
    fn expensive_four_seat_history_keeps_oldest_complete_rows() {
        let frames: Vec<_> = (0..12)
            .map(|k| {
                (
                    1,
                    vec![
                        Input {
                            x: -127,
                            z: -127,
                            aim_x: -127,
                            aim_z: -127,
                            action: Action::Shop(crate::shop::Order::Assign(
                                u32::MAX,
                                0x60ff_ffff - k,
                                2
                            ))
                        };
                        4
                    ],
                )
            })
            .collect();
        let p = Packet {
            ping: 65535,
            pong: 65535,
            wire: WIRE,
            session: u64::MAX,
            echo: u64::MAX,
            node: 30,
            delay: 12,
            hello: Some([255; 32]),
            ack: 81920,
            start: 81920,
            inputs: frames.clone(),
            verified: 81840,
            beat: Some((81840, [255; 32])),
        };
        let encoded = p.encode().unwrap();
        assert!(encoded.len() <= MTU);
        let received: Packet = rmp_serde::from_slice(&encoded).unwrap();
        assert!(!received.inputs.is_empty());
        assert_eq!(received.inputs, frames[..received.inputs.len()]);
    }
}
