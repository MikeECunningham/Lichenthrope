//! Trusted-LAN matchmaking. TCP carries only the roster and the initial
//! recording. After everyone confirms the same starting point the simulation
//! switches to the existing command-only UDP mesh.
use super::{Preset, Seat};
use crate::{
    SIMULATION_VERSION, Timeline,
    model::{Id, Race, Team, Tick},
    modes::Mode,
    net::{Link, Machine, Party},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    io::{ErrorKind, Read, Write},
    net::{SocketAddr, TcpListener, TcpStream, ToSocketAddrs, UdpSocket},
    sync::Arc,
    time::{Duration, Instant},
};

type Result<T> = std::result::Result<T, String>;
type Node = u32;
const VERSION: (u16, u32) = (3, SIMULATION_VERSION);
pub const DEFAULT_PORT: u16 = 32570;
const CONTROL_LIMIT: usize = 64 << 10;
const SAVE_LIMIT: usize = 256 << 20;
const TIMEOUT: Duration = Duration::from_secs(5);
const LAUNCH_TIMEOUT: Duration = Duration::from_secs(120);

/// The guest shares just their active choices and upgrade names. Currency,
/// profile files and the reward history stay on the local machine.
#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct Identity {
    pub name: String,
    pub tint: Option<[u8; 3]>,
    pub unlocks: BTreeSet<String>,
    #[serde(default)]
    pub wardrobe: Option<crate::cosmetics::Wardrobe>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Slot {
    pub id: Id,
    pub seat: Seat,
    /// Machine zero is the host. None indicates a bot or a vacant human slot.
    pub owner: Option<Node>,
    #[serde(skip)]
    pub visitor: Option<Identity>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Room {
    pub mode: Mode,
    pub map: String,
    pub seed: u64,
    pub limit: i32,
    pub rounds: u16,
    pub resume: Option<Tick>,
    pub auto: bool,
    pub delay: u16,
    pub slots: Vec<Slot>,
    pub ready: BTreeSet<Node>,
    revision: u64,
}
#[derive(Clone, Copy, Debug)]
pub enum Edit {
    Auto(bool),
    Delay(u16),
    Add { bot: bool },
    Remove(usize),
    ToggleBot(usize),
    Race(usize, Race),
    Handicap(usize),
    Tactics(usize, super::Tactics),
    Difficulty(usize, super::Difficulty),
    Team(usize, Team),
    Swap(usize, usize),
}
impl Room {
    pub fn fresh(p: &Preset, map: String) -> Result<Self> {
        p.validate()?;
        if p.mode == Mode::Sandbox {
            return Err("Sandbox is single player".into());
        }
        let mut local = 0;
        let mut slots: Vec<_> = p
            .seats
            .iter()
            .enumerate()
            .map(|(i, seat)| {
                let owner = if seat.human && local < 2 {
                    local += 1;
                    Some(0)
                } else {
                    None
                };
                Slot {
                    id: i as Id + 1,
                    seat: seat.clone(),
                    owner,
                    visitor: None,
                }
            })
            .collect();
        if p.mode == Mode::Campaign && p.map.is_none() {
            for slot in &mut slots {
                slot.seat.team = 1;
            }
        }
        Ok(Self {
            mode: p.mode,
            map: map.chars().take(80).collect(),
            seed: p.seed,
            limit: p.limit,
            rounds: p.rounds,
            resume: None,
            auto: true,
            delay: 2,
            slots,
            ready: BTreeSet::new(),
            revision: 1,
        })
    }
    /// Bring the original player and bot seats back with their recorded IDs.
    /// New wave enemies and map NPCs never become available lobby slots.
    pub fn saved(t: &Timeline, local: usize) -> Result<Self> {
        let state = t.state();
        let mut slots: Vec<_> = state
            .actors
            .iter()
            .filter(|(id, _)| t.playable(**id))
            .enumerate()
            .map(|(i, (&id, a))| Slot {
                id,
                seat: Seat {
                    human: !a.bot,
                    team: a.team,
                    race: a.race,
                    profile: t.profile(id).to_owned(),
                    handicap: Some(state.rules.economy.handicaps.contains(&id)),
                    ..Default::default()
                },
                owner: (i < local).then_some(0),
                visitor: None,
            })
            .collect();
        // A solo story can recruit a guest without replacing a scripted
        // character. Materialize that slot only when the guest actually joins.
        if slots.len() == local
            && let Some(id) = t.free_story_seat()
        {
            slots.push(Slot {
                id,
                seat: Seat {
                    human: true,
                    race: state.actors[&1].race,
                    team: 1,
                    ..Default::default()
                },
                owner: None,
                visitor: None,
            });
        }
        // The recorded authority owns its XP and is the first local controller
        // by default, even if that actor was moved to a high-numbered slot.
        slots.sort_by_key(|s| (state.rules.host != Some(s.id), !s.seat.human, s.id));
        for (index, slot) in slots.iter_mut().enumerate() {
            slot.owner = (index < local).then_some(0);
            if index < local {
                slot.seat.human = true;
            }
        }
        if !(1..=2).contains(&local)
            || local >= slots.len()
            || slots.iter().any(|s| !(1..=32).contains(&s.id))
        {
            return Err("Need an extra saved player or bot slot for a guest".into());
        }
        if state.game.winner.is_some() {
            return Err("Finished games are replay only".into());
        }
        Ok(Self {
            mode: state.mode,
            map: state.arena.name.chars().take(80).collect(),
            seed: state.seed,
            limit: state.game.options.limit,
            rounds: state.game.options.rounds,
            resume: Some(state.tick),
            auto: false,
            delay: 2,
            slots,
            ready: BTreeSet::new(),
            revision: 1,
        })
    }
    pub fn recover(link: &Link) -> Result<(Self, Timeline)> {
        let (t, local, delay) = link.recovery()?;
        let mut room = Self::saved(&t, local.len())?;
        room.delay = delay;
        for slot in &mut room.slots {
            slot.owner = local.contains(&slot.id).then_some(0);
        }
        Ok((room, t))
    }
    pub fn revision(&self) -> u64 {
        self.revision
    }
    pub fn seats(&self) -> Vec<Seat> {
        self.slots.iter().map(|s| s.seat.clone()).collect()
    }
    fn actors(&self, node: Node) -> Vec<Id> {
        self.slots
            .iter()
            .filter_map(|s| (s.owner == Some(node)).then_some(s.id))
            .collect()
    }
    pub fn fixed(&self) -> bool {
        self.resume.is_some()
    }
    pub fn players(&self) -> usize {
        self.slots.iter().filter(|s| s.owner.is_some()).count()
    }
    pub fn open(&self) -> usize {
        self.slots
            .iter()
            .filter(|s| s.seat.human && s.owner.is_none())
            .count()
    }
    pub fn can_start(&self) -> bool {
        self.open() == 0
            && !self.ready.is_empty()
            && self
                .slots
                .iter()
                .filter_map(|s| s.owner)
                .all(|n| n == 0 || self.ready.contains(&n))
    }
    fn changed(&mut self) {
        self.ready.clear();
        self.revision += 1;
    }
    fn add(&mut self, bot: bool) -> Result<()> {
        if self.slots.len() >= 32 {
            return Err("No slots left".into());
        }
        let team = if matches!(self.mode, Mode::Survival | Mode::Campaign) {
            1
        } else {
            let members = |team| self.slots.iter().filter(|s| s.seat.team == team).count();
            if members(1) < members(2) { 1 } else { 2 }
        };
        self.slots.push(Slot {
            id: self.slots.len() as Id + 1,
            seat: Seat {
                team,
                human: !bot,
                ..Seat::default()
            },
            owner: None,
            visitor: None,
        });
        Ok(())
    }
    fn edit(&mut self, edit: Edit) -> Result<()> {
        use Edit::*;
        let n = self.slots.len();
        match edit {
            Delay(v) if v <= 12 => self.delay = v,
            Swap(i, j)
                if i < n && j < n && self.slots[i].seat.human && self.slots[j].seat.human =>
            {
                let other = self.slots[j].owner;
                self.slots[j].owner = self.slots[i].owner;
                self.slots[i].owner = other;
            }
            Handicap(i) if i < n && self.resume.is_none() => {
                self.slots[i].seat.handicap = Some(!self.slots[i].seat.handicap.unwrap_or(false));
            }
            ToggleBot(i) if self.fixed() && i > 0 && i < n && self.slots[i].owner.is_none() => {
                self.slots[i].seat.human ^= true;
            }
            _ if self.fixed() => return Err("The saved roster is fixed".into()),
            Auto(v) => self.auto = v,
            Add { bot } => self.add(bot)?,
            Remove(i) if i < n && self.slots[i].owner.is_none() && i > 0 => {
                self.slots.remove(i);
                for (i, s) in self.slots.iter_mut().enumerate() {
                    s.id = i as Id + 1;
                }
            }
            ToggleBot(i) if i < n && self.slots[i].owner.is_none() && i > 0 => {
                self.slots[i].seat.human ^= true;
            }
            Tactics(i, value) if i < n && !self.slots[i].seat.human => {
                self.slots[i].seat.tactics = value
            }
            Difficulty(i, value) if i < n && !self.slots[i].seat.human => {
                self.slots[i].seat.difficulty = value
            }
            Race(i, race) if i < n => self.slots[i].seat.race = race,
            Team(i, team) if i < n && self.mode != Mode::Campaign && (1..=32).contains(&team) => {
                self.slots[i].seat.team = team
            }
            _ => return Err("Choose an unoccupied slot".into()),
        }
        self.changed();
        Ok(())
    }
    fn join(&mut self, node: Node, names: Vec<Identity>) -> Result<()> {
        if !(1..=2).contains(&names.len())
            || names.iter().any(|s| {
                s.name.len() > 96
                    || s.name.chars().any(char::is_control)
                    || s.wardrobe.as_ref().is_some_and(|w| !w.valid())
                    || s.unlocks
                        .iter()
                        .any(|u| !crate::shop::unlocks().iter().any(|(n, _)| n == u))
            })
        {
            return Err("Expected one or two player names".into());
        }
        let needed = names.len().saturating_sub(self.open());
        if needed > 0 && (!self.auto || self.slots.len() + needed > 32) {
            return Err("Not enough open human slots".into());
        }
        for _ in 0..needed {
            self.add(false)?;
        }
        for (s, name) in self
            .slots
            .iter_mut()
            .filter(|s| s.owner.is_none() && s.seat.human)
            .zip(names)
        {
            s.owner = Some(node);
            if self.resume.is_none() && s.seat.profile.is_empty() {
                s.seat.profile = name.name.clone();
            }
            s.visitor = Some(name);
        }
        self.changed();
        Ok(())
    }
    fn leave(&mut self, node: Node) {
        for s in self.slots.iter_mut().filter(|s| s.owner == Some(node)) {
            s.owner = None;
            s.visitor = None;
            if self.resume.is_none() {
                s.seat.profile.clear();
            }
        }
        self.changed();
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Status {
    pub mode: Mode,
    pub players: usize,
    pub open: usize,
    pub auto: bool,
}
#[derive(Serialize, Deserialize)]
enum Request {
    Probe((u16, u32)),
    Join((u16, u32), Vec<Identity>, u16),
    Ready(u64, bool),
    Loaded([u8; 32]),
}
#[derive(Serialize, Deserialize)]
enum Response {
    Status(Status),
    Denied(String),
    Roster(Node, Room),
    Prepare(Party, usize, [u8; 32]),
    Begin,
}

pub fn endpoint(input: &str) -> Result<String> {
    let s = input.trim();
    if s.is_empty() || s.len() > 255 || s.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err("Enter a hostname or IP address".into());
    }
    if let Ok(ip) = s.parse::<std::net::IpAddr>() {
        return Ok(SocketAddr::new(ip, DEFAULT_PORT).to_string());
    }
    if !s.contains(':') {
        return Ok(format!("{s}:{DEFAULT_PORT}"));
    }
    let (name, port) = s.rsplit_once(':').unwrap();
    if name.is_empty()
        || port.parse::<u16>().unwrap_or_default() == 0
        || (name.contains(':') && s.parse::<SocketAddr>().is_err())
    {
        return Err("Use host:port or [IPv6]:port".into());
    }
    Ok(s.into())
}
fn connect(address: &str) -> Result<TcpStream> {
    let addr = endpoint(address)?;
    let mut reason = "No addresses found".to_string();
    for ip in addr.to_socket_addrs().map_err(|e| e.to_string())?.take(6) {
        match TcpStream::connect_timeout(&ip, Duration::from_secs(2)) {
            Ok(socket) => return Ok(socket),
            Err(e) => reason = e.to_string(),
        }
    }
    Err(reason)
}
/// Run this on a worker. Probes never reserve a seat or change readiness.
pub fn probe(address: &str) -> Result<(Status, Duration)> {
    let start = Instant::now();
    let mut socket = connect(address)?;
    socket.set_read_timeout(Some(TIMEOUT)).map_err(err)?;
    socket.set_write_timeout(Some(TIMEOUT)).map_err(err)?;
    let data = rmp_serde::to_vec(&Request::Probe(VERSION)).map_err(err)?;
    socket
        .write_all(&(data.len() as u32).to_be_bytes())
        .map_err(err)?;
    socket.write_all(&data).map_err(err)?;
    let mut header = [0; 4];
    socket.read_exact(&mut header).map_err(err)?;
    let len = u32::from_be_bytes(header) as usize;
    if len > CONTROL_LIMIT {
        return Err("Invalid status reply".into());
    }
    let mut data = vec![0; len];
    socket.read_exact(&mut data).map_err(err)?;
    match rmp_serde::from_slice(&data).map_err(err)? {
        Response::Status(s) => Ok((s, start.elapsed())),
        Response::Denied(e) => Err(e),
        _ => Err("Invalid status reply".into()),
    }
}
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

// Length framing handles partial headers and EWOULDBLOCK without blocking Bevy.
// The timeline buffer is shared across all outgoing connections.
struct Pipe {
    tcp: TcpStream,
    output: VecDeque<Arc<[u8]>>,
    offset: usize,
    incoming: Vec<u8>,
}
impl Pipe {
    fn new(tcp: TcpStream) -> Result<Self> {
        tcp.set_nonblocking(true).map_err(err)?;
        tcp.set_nodelay(true).map_err(err)?;
        Ok(Self {
            tcp,
            output: VecDeque::new(),
            offset: 0,
            incoming: Vec::new(),
        })
    }
    fn send(&mut self, packet: impl Serialize) -> Result<()> {
        let bytes = rmp_serde::to_vec(&packet).map_err(err)?;
        if bytes.len() > CONTROL_LIMIT {
            return Err("Lobby message too large".into());
        }
        self.queue(bytes.into())
    }
    fn queue(&mut self, bytes: Arc<[u8]>) -> Result<()> {
        if self.output.len() > 128 {
            return Err("Lobby connection stalled".into());
        }
        self.output
            .push_back(Arc::new((bytes.len() as u32).to_be_bytes()));
        self.output.push_back(bytes);
        Ok(())
    }
    fn flush(&mut self) -> Result<()> {
        while let Some(packet) = self.output.front() {
            match self.tcp.write(&packet[self.offset..]) {
                Ok(0) => return Err("Connection closed".into()),
                Ok(n) => self.offset += n,
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(e) => return Err(err(e)),
            }
            if self.offset == packet.len() {
                self.offset = 0;
                self.output.pop_front();
            }
        }
        Ok(())
    }
    fn recv(&mut self, limit: usize) -> Result<Option<Vec<u8>>> {
        let mut scratch = [0; 32768];
        loop {
            let len = self.incoming.len();
            let required = if len < 4 {
                4
            } else {
                let size = u32::from_be_bytes(self.incoming[..4].try_into().unwrap()) as usize;
                if size == 0 || size > limit {
                    return Err("Invalid lobby frame".into());
                }
                if len == size + 4 {
                    let mut packet = std::mem::take(&mut self.incoming);
                    packet.drain(..4);
                    return Ok(Some(packet));
                }
                size + 4
            };
            match self.tcp.read(&mut scratch[..(required - len).min(32768)]) {
                Ok(0) => return Err("Connection closed".into()),
                Ok(n) => self.incoming.extend_from_slice(&scratch[..n]),
                Err(e) if e.kind() == ErrorKind::WouldBlock => return Ok(None),
                Err(e) => return Err(err(e)),
            }
        }
    }
}

pub struct Launch {
    pub link: Box<Link>,
    pub seats: Vec<Id>,
}
struct Peer {
    pipe: Pipe,
    since: Instant,
    udp: Option<SocketAddr>,
    loaded: bool,
    closing: bool,
}
struct Starting {
    game: Launch,
    hash: [u8; 32],
    since: Instant,
    committed: bool,
}
pub struct Host {
    listener: TcpListener,
    udp: UdpSocket,
    room: Room,
    peers: BTreeMap<Node, Peer>,
    serial: Node,
    dirty: bool,
    starting: Option<Starting>,
}
impl Host {
    pub fn bind(address: &str, room: Room) -> Result<Self> {
        let listener = TcpListener::bind(address).map_err(err)?;
        listener.set_nonblocking(true).map_err(err)?;
        let udp = UdpSocket::bind((listener.local_addr().map_err(err)?.ip(), 0)).map_err(err)?;
        Ok(Self {
            listener,
            udp,
            room,
            peers: BTreeMap::new(),
            serial: 0,
            dirty: false,
            starting: None,
        })
    }
    pub fn address(&self) -> Result<SocketAddr> {
        self.listener.local_addr().map_err(err)
    }
    pub fn room(&self) -> &Room {
        &self.room
    }
    pub fn starting(&self) -> bool {
        self.starting.is_some()
    }
    pub fn edit(&mut self, op: Edit) -> Result<()> {
        if self.starting() {
            return Err("Already starting".into());
        }
        self.room.edit(op)?;
        self.dirty = true;
        Ok(())
    }
    pub fn kick(&mut self, node: Node) -> Result<()> {
        if self.starting() || node == 0 {
            return Err("Cannot remove this machine".into());
        }
        if self.peers.remove(&node).is_some() {
            self.room.leave(node);
            self.dirty = true;
        }
        Ok(())
    }
    fn handle(&mut self, id: Node, request: Request) -> Result<()> {
        let peer = self.peers.get_mut(&id).unwrap();
        if peer.udp.is_none() {
            let reply = match request {
                Request::Probe(VERSION) => Response::Status(Status {
                    mode: self.room.mode,
                    players: self.room.players(),
                    open: self.room.open(),
                    auto: self.room.auto && self.room.slots.len() < 32,
                }),
                Request::Join(VERSION, names, port) if port > 0 => {
                    let addr = SocketAddr::new(peer.pipe.tcp.peer_addr().map_err(err)?.ip(), port);
                    if self.peers.values().any(|p| p.udp == Some(addr)) {
                        Response::Denied("Duplicate endpoint".into())
                    } else if let Err(e) = self.room.join(id, names) {
                        Response::Denied(e)
                    } else {
                        self.peers.get_mut(&id).unwrap().udp = Some(addr);
                        self.dirty = true;
                        return Ok(());
                    }
                }
                _ => Response::Denied("Incompatible lobby or simulation version".into()),
            };
            let peer = self.peers.get_mut(&id).unwrap();
            peer.closing = true;
            peer.pipe.send(reply)?;
        } else {
            match request {
                Request::Ready(rev, value) if !self.starting() => {
                    if rev == self.room.revision {
                        self.dirty |= if value {
                            self.room.ready.insert(id)
                        } else {
                            self.room.ready.remove(&id)
                        };
                    }
                }
                Request::Loaded(hash) if self.starting.as_ref().is_some_and(|s| s.hash == hash) => {
                    self.peers.get_mut(&id).unwrap().loaded = true;
                }
                // A final ready click may cross the start packet.
                Request::Ready(..) => {}
                _ => return Err("Unexpected lobby request".into()),
            }
        }
        Ok(())
    }
    fn service(&mut self, id: Node) -> Result<()> {
        let peer = self.peers.get_mut(&id).unwrap();
        peer.pipe.flush()?;
        if peer.udp.is_none() && peer.since.elapsed() >= TIMEOUT {
            return Err("Join timed out".into());
        }
        if peer.closing {
            return if peer.pipe.output.is_empty() {
                Err("Done".into())
            } else {
                Ok(())
            };
        }
        if let Some(bytes) = peer.pipe.recv(CONTROL_LIMIT)? {
            self.handle(id, rmp_serde::from_slice(&bytes).map_err(err)?)?;
        }
        Ok(())
    }
    pub fn poll(&mut self) -> Result<Option<Launch>> {
        if !self.starting() {
            for _ in 0..16 {
                match self.listener.accept() {
                    Ok((tcp, _)) if self.peers.len() < 64 => {
                        self.serial = self.serial.checked_add(1).ok_or("Restart the lobby")?;
                        self.peers.insert(
                            self.serial,
                            Peer {
                                pipe: Pipe::new(tcp)?,
                                since: Instant::now(),
                                udp: None,
                                loaded: false,
                                closing: false,
                            },
                        );
                    }
                    Ok(_) => {}
                    Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                    Err(e) => return Err(err(e)),
                }
            }
        }
        for id in self.peers.keys().copied().collect::<Vec<_>>() {
            if let Err(e) = self.service(id)
                && self.peers.remove(&id).unwrap().udp.is_some()
            {
                if self.starting() {
                    return Err(format!("Guest left during launch. {e}"));
                }
                self.room.leave(id);
                self.dirty = true;
            }
        }
        if self.dirty {
            for (&id, p) in self.peers.iter_mut().filter(|(_, p)| p.udp.is_some()) {
                p.pipe.send(Response::Roster(id, self.room.clone()))?;
                p.pipe.flush()?;
            }
            self.dirty = false;
        }
        if let Some(start) = &mut self.starting {
            if start.since.elapsed() > LAUNCH_TIMEOUT {
                return Err("Guests took too long to load".into());
            }
            if !start.committed && self.peers.values().all(|p| p.loaded) {
                for p in self.peers.values_mut() {
                    p.pipe.send(Response::Begin)?;
                    p.pipe.flush()?;
                }
                start.committed = true;
            }
            if start.committed && self.peers.values().all(|p| p.pipe.output.is_empty()) {
                return Ok(self.starting.take().map(|s| s.game));
            }
        }
        Ok(None)
    }
    pub fn start(&mut self, mut t: Timeline) -> Result<()> {
        if self.starting() || !self.room.can_start() {
            return Err("Fill all human slots and wait for guests to ready".into());
        }
        if t.state().mode != self.room.mode
            || t.state().seed != self.room.seed
            || self.room.resume.unwrap_or(0) != t.state().tick
        {
            return Err("Lobby and timeline disagree".into());
        }
        if self.room.fixed() {
            let ids = self
                .room
                .slots
                .iter()
                .filter(|s| s.seat.human)
                .map(|s| s.id)
                .collect::<Vec<_>>();
            t.assign_humans(&ids)?;
        }
        let seats = self.room.actors(0);
        let mut party = Party(vec![Machine {
            address: self.udp.local_addr().map_err(err)?.to_string(),
            seats: seats.clone(),
        }]);
        self.peers.retain(|_, p| p.udp.is_some());
        for (&id, p) in &self.peers {
            party.0.push(Machine {
                address: p.udp.unwrap().to_string(),
                seats: self.room.actors(id),
            });
        }
        let bytes: Arc<[u8]> = t.freeze()?.into();
        let hash = t.state().hash();
        let game = Launch {
            link: Box::new(Link::resume_bound(
                party.clone(),
                0,
                t,
                self.room.delay,
                self.udp.try_clone().map_err(err)?,
            )?),
            seats,
        };
        for (i, p) in self.peers.values_mut().enumerate() {
            // A wildcard host bind has no routable address. Use the address by
            // which each guest reached the host on this connection instead.
            let port = self.udp.local_addr().map_err(err)?.port();
            party.0[0].address =
                SocketAddr::new(p.pipe.tcp.local_addr().map_err(err)?.ip(), port).to_string();
            p.pipe.send(Response::Prepare(party.clone(), i + 1, hash))?;
            p.pipe.queue(bytes.clone())?;
        }
        self.starting = Some(Starting {
            game,
            hash,
            since: Instant::now(),
            committed: false,
        });
        Ok(())
    }
}

pub struct Guest {
    pipe: Pipe,
    udp: UdpSocket,
    room: Option<Room>,
    node: Node,
    clock: Instant,
    expected: Option<(Party, usize, [u8; 32])>,
    pending: Option<Launch>,
}
impl Guest {
    /// Resolve and connect on a worker thread. All subsequent I/O is polled.
    pub fn connect(address: &str, names: Vec<String>) -> Result<Self> {
        Self::connect_profiles(
            address,
            names
                .into_iter()
                .map(|name| Identity {
                    name,
                    ..Identity::default()
                })
                .collect(),
        )
    }
    pub fn connect_profiles(address: &str, names: Vec<Identity>) -> Result<Self> {
        let tcp = connect(address)?;
        let udp = UdpSocket::bind((tcp.local_addr().map_err(err)?.ip(), 0)).map_err(err)?;
        let mut pipe = Pipe::new(tcp)?;
        pipe.send(Request::Join(
            VERSION,
            names,
            udp.local_addr().map_err(err)?.port(),
        ))?;
        pipe.flush()?;
        Ok(Self {
            pipe,
            udp,
            room: None,
            node: 0,
            clock: Instant::now(),
            expected: None,
            pending: None,
        })
    }
    pub fn node(&self) -> Node {
        self.node
    }
    pub fn room(&self) -> Option<&Room> {
        self.room.as_ref()
    }
    pub fn starting(&self) -> bool {
        self.expected.is_some() || self.pending.is_some()
    }
    pub fn ready(&mut self, value: bool) -> Result<()> {
        let room = self.room.as_ref().ok_or("Waiting for lobby")?;
        if self.starting() {
            return Err("Already starting".into());
        }
        self.pipe.send(Request::Ready(room.revision, value))?;
        self.pipe.flush()
    }
    pub fn poll(&mut self) -> Result<Option<Launch>> {
        self.pipe.flush()?;
        if self.room.is_none() && self.clock.elapsed() > TIMEOUT {
            return Err("Join timed out".into());
        }
        if self.starting() && self.clock.elapsed() > LAUNCH_TIMEOUT {
            return Err("Launch timed out".into());
        }
        if let Some((party, node, hash)) = &self.expected {
            let Some(data) = self.pipe.recv(SAVE_LIMIT)? else {
                return Ok(None);
            };
            let timeline = Timeline::thaw(&data)?;
            let room = self.room.as_ref().unwrap();
            let seats = room.actors(self.node);
            if timeline.state().hash() != *hash
                || timeline.state().mode != room.mode
                || timeline.state().seed != room.seed
                || timeline.state().tick != room.resume.unwrap_or(0)
                || party.0.get(*node).is_none_or(|p| p.seats != seats)
            {
                return Err("Host sent a mismatched timeline or seat assignment".into());
            }
            self.pending = Some(Launch {
                seats,
                link: Box::new(Link::resume_bound(
                    party.clone(),
                    *node,
                    timeline,
                    room.delay,
                    self.udp.try_clone().map_err(err)?,
                )?),
            });
            self.pipe.send(Request::Loaded(*hash))?;
            self.expected = None;
            return Ok(None);
        }
        let Some(data) = self.pipe.recv(CONTROL_LIMIT)? else {
            return Ok(None);
        };
        match rmp_serde::from_slice(&data).map_err(err)? {
            Response::Roster(id, room)
                if !self.starting()
                    && id != 0
                    && room.slots.len() <= 32
                    && (1..=2).contains(&room.actors(id).len()) =>
            {
                self.room = Some(room);
                self.node = id;
            }
            Response::Denied(e) => return Err(e),
            Response::Prepare(party, node, hash)
                if !self.starting()
                    && self.room.as_ref().is_some_and(Room::can_start)
                    && (2..=32).contains(&party.0.len())
                    && (1..party.0.len()).contains(&node)
                    && party
                        .0
                        .iter()
                        .all(|p| p.address.parse::<SocketAddr>().is_ok()) =>
            {
                self.expected = Some((party, node, hash));
                self.clock = Instant::now();
            }
            Response::Begin if self.pending.is_some() => return Ok(self.pending.take()),
            _ => return Err("Unexpected lobby response".into()),
        }
        Ok(None)
    }
}
