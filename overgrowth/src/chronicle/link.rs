//! Human command transport for local multi-avatar levels. The engine stays
//! offline on each computer. Its normal split-screen controller array sees
//! the same confirmed commands. Missing commands may be speculated on for
//! a bounded window. Each side simulates its own AI.
mod connection;
mod pause;
pub(super) use connection::Attempt;
mod transport;
mod wire;
use super::{
    Digest, Header,
    inputs::{self, Action, Change, Keys, State},
};
use std::{
    collections::{BTreeSet, VecDeque},
    io::{Read, Write},
    net::{TcpListener, TcpStream, ToSocketAddrs},
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
    time::{Duration, Instant},
};
use wire::{Codec, HELLO, NONCE, Packet};

pub(super) const PERIOD: u64 = 120;
const LOAD_INTERVAL: u64 = PERIOD * 5;
// Resume transfers now carry an explicit observation flag on each row.
const ROOM_PROTOCOL: &[u8; 8] = b"LCHROOM8";
const DEFAULT_DELAY: u8 = 6;
const MAX_DELAY: u8 = 32;
const MAX_PREDICTION: u8 = 24;
const LEVEL: &[u8] = b"\0L-next";

/// Transport-only marker. No stop key is injected into the world, the
/// controller state, or the tape. Its position in the stream is its tick.
const RETURN: &[u8] = b"\0L-return";
const TIMEOUT: Duration = Duration::from_secs(90);

#[derive(Default)]
pub struct Options {
    pub host: Option<String>,
    pub join: Option<String>,
    pub delay: Option<u8>,
    pub seats: Option<u8>,
    pub peers: Option<u8>,
    pub prediction: Option<u8>,
}
impl Options {
    pub fn enabled(&self) -> bool {
        self.host.is_some() || self.join.is_some()
    }
    pub fn validate(&self) -> Result<(), String> {
        if self.host.is_some() && self.join.is_some() {
            return Err("Choose --command-host or --command-join".into());
        }
        if self
            .prediction
            .is_some_and(|n| n > MAX_PREDICTION || !self.enabled())
        {
            return Err("Use --prediction 0..=24 with a command link".into());
        }
        if self.delay.is_some() && self.host.is_none() {
            return Err("The command host sets --command-delay".into());
        }
        if self.delay.is_some_and(|n| !(1..=MAX_DELAY).contains(&n)) {
            return Err(format!("Expected 1..={MAX_DELAY} ticks of input delay"));
        }
        if self.peers.is_some_and(|k| {
            self.host.is_none() || k == 0 || u32::from(k) + u32::from(self.seats.unwrap_or(1)) > 32
        }) {
            return Err(
                "Use --command-peers N on the host with room for every guest in 32 seats".into(),
            );
        }
        if self.seats.is_some() && (!self.enabled() || !matches!(self.seats, Some(1..=16))) {
            return Err("Use --local-seats 1..=16 with a command link".into());
        }
        Ok(())
    }
}
pub(super) fn heartbeat(tick: u64, end: u64) -> bool {
    tick == 0 || (tick + 1).is_multiple_of(PERIOD) || tick + 1 == end
}

/// A takeover continues the absolute timeline, but each connection starts
/// with wire row zero. A heartbeat must never describe an unconfirmed tick.
pub(super) fn check_row(frame: u64, origin: u64, end: u64) -> Result<bool, String> {
    let row = frame.checked_sub(origin).ok_or("Command before takeover")?;
    Ok(heartbeat(row, end))
}

fn hello(header: &Header, until: u64, seats: u8, delay: u8) -> std::io::Result<[u8; HELLO]> {
    let mut out = [0; HELLO];
    out[..8].copy_from_slice(b"LCHCMD07");
    out[8..12].copy_from_slice(&header.seed.to_le_bytes());
    out[12] = seats;
    out[13] = delay;
    out[14..22].copy_from_slice(&until.to_le_bytes());
    let mut hash = blake3::Hasher::new();
    hash.update(header.level.as_bytes())
        .update(&[u8::from(header.no_dialogues), header.witness]);
    if let Some(entry) = &header.entry {
        hash.update(&serde_json::to_vec(entry)?);
    }
    out[22..54].copy_from_slice(hash.finalize().as_bytes());
    getrandom::fill(&mut out[54..54 + NONCE]).map_err(|e| std::io::Error::other(e.to_string()))?;
    out[86..].copy_from_slice(&crate::portable::build_tag()?);
    Ok(out)
}
fn agree(
    secret: &str,
    us: &[u8; HELLO],
    them: &[u8; HELLO],
    is_host: bool,
) -> Result<[u8; 32], String> {
    let (host, client) = if is_host { (us, them) } else { (them, us) };
    if host[86..] != client[86..] {
        return Err("Command peers disagree on the game build or simulation arithmetic".into());
    }
    if host[..8] != client[..8]
        || host[14..54] != client[14..54]
        || !matches!(client[12], 1..=16)
        || !matches!(host[12], 1..=16)
        || !(1..=MAX_DELAY).contains(&host[13])
    {
        return Err(
            "Command peers need the same protocol, level, dialogue setting and tick limit".into(),
        );
    }
    let k = blake3::derive_key("Lichenthrope command link version 5", secret.as_bytes());
    let mut h = blake3::Hasher::new_keyed(&k);
    h.update(host).update(client);
    Ok(*h.finalize().as_bytes())
}
fn proof(key: &[u8; 32], host: bool) -> blake3::Hash {
    blake3::keyed_hash(
        key,
        if host {
            b"host accepted"
        } else {
            b"client accepted"
        },
    )
}
fn describe(e: std::io::Error) -> String {
    format!("Command connection: {e}")
}

struct Pending {
    delta: Vec<Change>,
    checksum: Option<Digest>,
    tick: u64,
}
// A completion belongs to one playthrough, even if its seed is reused.
// Use the public host challenge, never the secret or the traffic key.
fn run_id(host: &[u8; HELLO]) -> String {
    let mut hash = blake3::Hasher::new();
    hash.update(b"Lichenthrope profile awards v1")
        .update(&host[54..54 + NONCE]);
    format!("commands-{}", hash.finalize().to_hex())
}
/// The engine interns persistent input names. A full party must have the
/// same binding allowance per controller as a two-machine session.
#[derive(Default)]
struct Bindings([BTreeSet<Vec<u8>>; 32]);
impl Bindings {
    fn additions<'a>(&self, row: impl Iterator<Item = &'a Change>) -> Result<Vec<Action>, String> {
        let mut staged = BTreeSet::new();
        let mut added = [0; 32];
        for Change(a, _) in row {
            if super::orders::reserved(&a.1) {
                continue;
            }
            let seat = a.0 as usize;
            let known = self.0.get(seat).ok_or("Invalid command seat")?;
            if !known.contains(&a.1) && staged.insert(a) {
                added[seat] += 1;
                if known.len() + added[seat] > 512 {
                    return Err("Command link binding limit exceeded for one controller".into());
                }
            }
        }
        Ok(staged.into_iter().cloned().collect())
    }

    fn add(&mut self, names: Vec<Action>) {
        for Action(seat, name) in names {
            self.0[seat as usize].insert(name);
        }
    }
}

pub(super) struct Link {
    pub(super) profile_run: String,
    pub(super) resume: Option<super::resume::Resolved>,
    // The wire starts from zero after a takeover, while local tick
    // timestamps (and the new recording) retain their absolute values.
    origin: u64,
    group: Option<transport::Group>,
    channel: Option<transport::Transport>,
    pub(super) local_base: u32,
    pub(super) local_count: u32,
    remote_count: u32,
    catching_up: bool,
    party: Option<Party>,
    delay: usize,
    end: u64,
    sent: u64,
    pending: VecDeque<Pending>,
    pub sampled: Keys,
    // Device-only state. Input counters must survive the swap to a
    // predicted row, but a remote controller must not operate a menu.
    pub private: Keys,
    pub stall: super::stall::Buffer,
    committed: Keys,
    proposed: Keys,
    names: Bindings,
    verified: u64,
    wait_since: Option<Instant>,
    mismatch: Option<u64>,
    return_sent: Option<u64>,
    pause: pause::Pause,
    pub(super) return_at: Option<u64>,
}
#[derive(Default)]
struct Party {
    known: BTreeSet<u8>,
    // Only transitions reached through this fresh match can share
    // campaign progress. Bind that grant to the agreed next header.
    started_here: bool,
    chapter: Option<[u8; 32]>,
    waiting_for: u32,
    admission: Option<(u8, u32, thread::JoinHandle<Result<(), String>>)>,
}
impl Link {
    pub fn start(options: &Options, header: &mut Header, end: u64) -> Result<Self, String> {
        let group = transport::Group::open(options, header, end)?;
        header.seed = u32::from_le_bytes(group.challenge[8..12].try_into().unwrap());
        Ok(Self::connected(group, end, header))
    }

    pub fn invite(
        options: Options,
        secret: &str,
        draft: Option<super::resume::Offer>,
        root: &std::path::Path,
        attempt: &Attempt,
    ) -> Result<(Self, Header), String> {
        options.validate()?;
        if secret.len() < 16 || secret.len() > 128 || secret.chars().any(char::is_control) {
            return Err("Enter the invitation code provided by your host.".into());
        }
        if draft.is_some() != options.host.is_some() {
            return Err("Only the command host can announce a match.".into());
        }
        let hello = Self::room_hello(
            options.seats.unwrap_or(1),
            options.delay.unwrap_or(DEFAULT_DELAY),
        )?;
        let group = transport::Group::connect(&options, secret, hello, attempt)?;
        Self::negotiate(group, draft, root, attempt)
    }

    fn room_hello(seats: u8, delay: u8) -> Result<[u8; HELLO], String> {
        let mut random = [0u8; 4];
        getrandom::fill(&mut random).map_err(|e| e.to_string())?;
        let identity = Header {
            level: String::new(),
            seed: u32::from_le_bytes(random),
            no_dialogues: false,
            entry: None,
            environment: None,
            level_history: Default::default(),
            witness: super::tape::WITNESS,
        };
        let mut hello = hello(&identity, u64::MAX, seats, delay).map_err(describe)?;
        hello[..8].copy_from_slice(ROOM_PROTOCOL);
        Ok(hello)
    }

    pub fn lobby(
        local: u8,
        peers: Vec<(u8, lichenthrope_game::screening::Commands)>,
        draft: Option<super::resume::Offer>,
        root: &std::path::Path,
        attempt: &Attempt,
    ) -> Result<(Self, Header), String> {
        let hello = Self::room_hello(local, DEFAULT_DELAY)?;
        let group = transport::Group::lobby(hello, draft.is_some(), peers, attempt)?;
        Self::negotiate(group, draft, root, attempt)
    }

    fn negotiate(
        mut group: transport::Group,
        draft: Option<super::resume::Offer>,
        root: &std::path::Path,
        attempt: &Attempt,
    ) -> Result<(Self, Header), String> {
        let offer = group.manifest(draft)?;
        let seed = u32::from_le_bytes(group.challenge[8..12].try_into().unwrap());
        let mut live = None;
        let (resume, header) = match offer {
            super::resume::Offer::Join { point, origin } => {
                let delay = u64::from(group.challenge[13]);
                if group.local.base == 0
                    || group.local.end() != group.total
                    || group.local.base != point.players
                    || point.ticks <= origin.saturating_add(delay)
                    || (point.ticks - origin) % PERIOD < delay
                {
                    return Err("Invalid live party boundary.".into());
                }
                group.total = point.players;
                let (staged, header) =
                    group.resume(point, super::resume::Transfer::Live, root, attempt)?;
                group.total = group.local.end();
                live = Some(origin);
                (Some(staged), header)
            }
            super::resume::Offer::Start(offer) => (None, offer.header(group.total, seed)?),
            super::resume::Offer::Continue(point) => {
                let (local, header) =
                    group.resume(point, super::resume::Transfer::Initial, root, attempt)?;
                (Some(local), header)
            }
        };
        attempt.check()?;
        let mut link = Self::connected(group, u64::MAX, &header);
        link.origin = resume.as_ref().map_or(0, |r| r.ticks);
        link.sent = link.origin;
        if let Some(origin) = live {
            link.catching_up = true;
            link.origin = origin;
            // These inputs were sampled before the prefix ends but take
            // effect after it. They precede the guest's first output row.
            for tick in link.sent - link.delay as u64..link.sent {
                link.pending.push_back(Pending {
                    tick,
                    delta: Vec::new(),
                    checksum: None,
                });
            }
        }
        link.resume = resume;
        Ok((link, header))
    }

    fn connected(group: transport::Group, end: u64, header: &Header) -> Self {
        let local_base = group.local.base;
        let local_count = group.local.count;
        let remote_count = group.total - local_count;
        let delay = usize::from(group.challenge[13]);
        eprintln!(
            "Command link ready, seats {}-{} of {}, delay {delay}",
            local_base + 1,
            local_base + local_count,
            group.total
        );
        Self {
            profile_run: run_id(&group.challenge),
            origin: 0,
            resume: None,
            group: Some(group),
            channel: None,
            local_base,
            local_count,
            remote_count,
            catching_up: false,
            party: None,
            delay,
            end,
            sent: 0,
            pending: VecDeque::new(),
            sampled: Keys::new(),
            private: Keys::new(),
            stall: super::stall::Buffer::default(),
            committed: Keys::new(),
            proposed: Keys::new(),
            names: Default::default(),
            verified: 0,
            wait_since: None,
            mismatch: None,
            return_sent: None,
            pause: pause::Pause::new(header),
            return_at: None,
        }
    }
    pub fn environment(&mut self, env: &mut super::environment::Environment) -> Result<(), String> {
        let group = self
            .group
            .take()
            .ok_or("Command environment already bound")?;
        let first = if self.catching_up {
            self.sent - self.origin - self.delay as u64
        } else {
            0
        };
        self.channel = Some(group.start(env, self.end, first, self.resume.is_some())?);
        Ok(())
    }
    fn channel(&self) -> Result<&transport::Transport, String> {
        self.channel
            .as_ref()
            .ok_or_else(|| "Command stream is not ready".into())
    }
    pub fn required(&self) -> u32 {
        self.remote_count
            + if self.catching_up {
                0
            } else {
                self.local_count
            }
    }
    pub(super) fn catching_up(&self) -> bool {
        self.catching_up
    }
    pub(super) fn admission(
        &mut self,
        room: &lichenthrope_game::screening::Audience,
        roster: &[lichenthrope_game::timeline::Arrival],
        writer: &mut super::reduce::Recording,
    ) -> Result<(), String> {
        let required = self.required();
        let Some(party) = &mut self.party else {
            return Ok(());
        };
        // A connection that left before passing verification never owned
        // a seat. Its transport ID can be returned to the lobby pool.
        party.known.retain(|id| room.peers.contains(id));
        if let Some((_, _, thread)) = &party.admission {
            if !thread.is_finished() {
                return Ok(());
            }
            let (peer, total, job) = party.admission.take().unwrap();
            if let Err(e) = job
                .join()
                .unwrap_or_else(|_| Err("Connection task stopped.".into()))
            {
                // SAFETY: between frames, still in the same real lobby.
                unsafe {
                    lichenthrope_game::screening::reject(room, peer);
                }
                return Err(e);
            }
            party.waiting_for = total;
        }
        if required < party.waiting_for {
            return Ok(());
        }
        let Some(peer) = room
            .peers
            .iter()
            .copied()
            .find(|p| !party.known.contains(p))
        else {
            return Ok(());
        };
        // Reject failures on both sides of thread creation. Otherwise the
        // guest is left waiting in the suspended lobby with no active stream.
        let start = (|| -> Result<(), String> {
            let writer = writer.ready().map_err(describe)?;
            let Some(ticks) = writer.confirmed() else {
                return Ok(());
            };
            if ticks <= self.origin + self.delay as u64
                || (ticks - self.origin) % PERIOD < self.delay as u64
            {
                return Ok(());
            }
            let mut additions = roster
                .iter()
                .filter(|r| {
                    room.seats
                        .iter()
                        .any(|s| s.id == r.id && s.peer == peer && !s.bot)
                })
                .cloned()
                .collect::<Vec<_>>();
            if additions.is_empty() {
                return Ok(());
            }
            additions.sort_by_key(|s| s.index);
            for (i, seat) in additions.iter_mut().enumerate() {
                seat.index = required + i as u32;
                if !seat.valid() {
                    return Err("Invalid new controller.".into());
                }
            }
            // SAFETY: the session owner is at the between-frames barrier.
            let Some(commands) = (unsafe { lichenthrope_game::screening::commands(room, peer) })?
            else {
                return Ok(());
            };
            party.known.insert(peer);
            let reader = writer.live().map_err(describe)?;
            let hello = Self::room_hello(self.local_count as u8, self.delay as u8)?;
            let total = required + additions.len() as u32;
            let channel = self.channel.as_mut().ok_or("Missing command relay")?;
            party.admission = Some((
                peer,
                total,
                channel.catch_up(
                    commands,
                    reader,
                    additions,
                    self.origin,
                    hello,
                    party.chapter,
                )?,
            ));
            lichenthrope_game::timeline::log(
                false,
                &format!("New party joining from confirmed tick {ticks}"),
            );
            Ok(())
        })();
        if start.is_err() {
            party.known.insert(peer);
            // SAFETY: the host still owns this lobby between frames.
            unsafe {
                lichenthrope_game::screening::reject(room, peer);
            }
        }
        start
    }
    pub(super) fn view(&self) -> (u32, u32) {
        if self.catching_up {
            (0, 1)
        } else {
            (self.local_base, self.local_count)
        }
    }
    pub(super) fn loading(&self, tick: u64) -> Result<(), String> {
        if self.catching_up && tick < self.sent && tick.is_multiple_of(LOAD_INTERVAL) {
            self.channel()?.publish(&[], Some(Packet::loading(tick)))?;
        }
        Ok(())
    }
    pub(super) fn prime(&mut self, keys: &Keys) -> Result<(), String> {
        if self.catching_up {
            self.committed.clone_from(keys);
            self.channel()?
                .publish(&[], Some(Packet::loading(self.sent)))?;
        }
        Ok(())
    }
    pub(super) fn joined(&mut self, count: u32) {
        if self.catching_up {
            self.catching_up = false;
            lichenthrope_game::timeline::views::allocate(Some(self.view()));
            lichenthrope_game::timeline::views::pause_policy(self.all_pause());
            lichenthrope_game::timeline::seek_complete();
        } else {
            self.remote_count += count;
        }
    }
    pub(super) fn party(&mut self, peers: Vec<u8>, opened: Option<[u8; 32]>) {
        self.party = Some(Party {
            known: peers.into_iter().collect(),
            started_here: self.local_base == 0 && (self.resume.is_none() || opened.is_some()),
            chapter: opened,
            ..Default::default()
        });
    }
    fn accept(&mut self, packet: Packet) -> Result<(), String> {
        if packet.boundary()?.is_some() {
            return Err("Command peers did not change maps at the same tick.".into());
        }
        let mut remote = packet.delta;
        let own = self.local_base..self.local_base + self.local_count;
        if remote.iter().any(|Change(a, _)| {
            a.0 >= self.required() || own.contains(&a.0) && !super::arrivals::tagged(&a.1)
        }) {
            return Err("Command outside a remote seat".into());
        }
        let frame = self
            .pending
            .front_mut()
            .ok_or("Command arrived without local tick")?;
        if self.return_sent == Some(frame.tick)
            || remote.iter().any(|Change(a, _)| a.0 == 0 && a.1 == RETURN)
        {
            self.return_at = Some(frame.tick + self.delay as u64);
        } else {
            // Validate all seats before committing input, pause state, binding
            // allowance, heartbeat or the position in the local delay queue.
            let mut pause = self.pause.clone();
            pause.consume(&mut remote, frame.tick, self.delay, self.end);
            let new = self.names.additions(frame.delta.iter().chain(&remote))?;
            inputs::merge(&mut self.committed, &mut frame.delta, remote)?;
            self.names.add(new);
            self.pause = pause;
        }
        if frame.checksum != packet.checksum {
            if self.mismatch.is_none() {
                self.mismatch = Some(frame.tick);
                let hex = |d: Option<[u8; 16]>| {
                    d.map_or_else(
                        || "missing".to_string(),
                        |v| format!("{:032x}", u128::from_be_bytes(v)),
                    )
                };
                lichenthrope_game::timeline::log(
                    true,
                    &format!(
                        "MULTIPLAYER DESYNC at simulation tick {} (first seat {}, local {}, peer {})",
                        frame.tick,
                        self.local_base + 1,
                        hex(frame.checksum),
                        hex(packet.checksum),
                    ),
                );
            }
        } else if packet.checksum.is_some() {
            self.verified += 1;
            if self.verified == 1 || self.verified.is_multiple_of(30) {
                lichenthrope_game::timeline::log(
                    false,
                    &format!(
                        "Matched {} multiplayer checksums through tick {}",
                        self.verified, frame.tick
                    ),
                );
            }
        }
        self.pending.pop_front();
        Ok(())
    }
    pub(super) fn needs_confirmation(&self, frame: u64) -> Result<bool, String> {
        check_row(frame, self.origin, self.end)
    }

    pub fn mismatch(&self) -> Option<u64> {
        self.mismatch
    }
    /// Consume only messages whose playout tick has arrived. A packet is
    /// always the correction for the oldest missing remote input, even if
    /// later local commands have already been sampled and sent.
    pub fn prepare(
        &mut self,
        tick: u64,
        leaving: bool,
        mut update: impl FnMut(u64, &Keys) -> Result<(), String>,
    ) -> Result<bool, String> {
        if self.return_at.is_some() {
            return Ok(true);
        }
        while self.pending.len() >= self.delay
            && (!leaving || self.pending[0].tick + (self.delay as u64) < tick)
        {
            let packet = match self.channel()?.rx.try_recv() {
                Ok(packet) => packet?,
                Err(TryRecvError::Empty)
                    if self.wait_since.get_or_insert_with(Instant::now).elapsed() < TIMEOUT =>
                {
                    break;
                }
                Err(TryRecvError::Empty) => {
                    return Err("Timed out waiting for peer commands".into());
                }
                Err(TryRecvError::Disconnected) => return Err("Command link closed".into()),
            };
            let at = self.pending[0].tick + self.delay as u64;
            self.wait_since = None;
            self.accept(packet)?;
            if self.return_at.is_some() {
                return Ok(true);
            }
            if at < tick {
                update(at, &self.committed)?;
            }
        }
        if leaving {
            // Only commands consumed by the finished scene are required.
            return Ok(self
                .pending
                .front()
                .is_none_or(|v| v.tick + self.delay as u64 >= tick));
        }
        self.proposed.clone_from(&self.committed);
        let due = (self.pending.len() + 1).saturating_sub(self.delay);
        for sample in self.pending.iter().take(due) {
            // Local changes are exact. Only the remote holds are guessed.
            inputs::patch(&mut self.proposed, sample.delta.clone())?;
            let at = sample.tick + self.delay as u64;
            if at < tick {
                update(at, &self.proposed)?;
            }
        }
        Ok(due == 0)
    }
    // Capture only this machine's actual devices. Restore them before the next
    // hardware poll so that hold counters never include the delayed commands.
    pub fn stage(&mut self, keys: &mut Keys) -> Vec<Change> {
        if self.catching_up {
            keys.clone_from(&self.proposed);
            return Vec::new();
        }
        keys.retain(|a, _| a.0 < self.local_count);
        self.stall.apply(keys);
        inputs::predict(&mut self.sampled);
        let delta = inputs::difference(keys, &self.sampled);
        std::mem::swap(keys, &mut self.sampled);
        keys.clone_from(&self.proposed);
        delta
    }
    pub fn publish(
        &mut self,
        tick: u64,
        mut delta: Vec<Change>,
        checksum: Option<Digest>,
    ) -> Result<(), String> {
        if self.needs_confirmation(tick)? != checksum.is_some() {
            return Err(format!(
                "Incorrect multiplayer checksum cadence at tick {tick}"
            ));
        }
        let stop = self.local_base == 0
            && self.return_sent.is_none()
            && lichenthrope_game::timeline::views::take_end();
        let pause = self
            .pause
            .capture(self.local_base, tick, self.delay, self.end);
        let gameplay = delta.len();
        if let Some(request) = pause
            && !stop
        {
            delta.push(request);
        }
        if stop {
            self.return_sent = Some(tick);
            delta.push(Change(Action(0, RETURN.to_owned()), State::default()));
        }
        self.channel
            .as_mut()
            .ok_or("Missing command stream")?
            .publish(&delta, checksum)?;
        self.sent = tick + 1;
        delta.truncate(gameplay);
        place(&mut delta, self.local_count, self.local_base)?;
        self.pending.push_back(Pending {
            delta,
            checksum,
            tick,
        });
        Ok(())
    }
    /// Complete a scene without tearing down the authenticated connection.
    /// Playout delay and prediction can leave sampled (never applied) rows
    /// after the final tick. Drop only that tail, even across a heartbeat.
    pub fn next_level(&mut self, tick: u64, manifest: [u8; 32]) -> Result<(), String> {
        if self.end != u64::MAX
            || self.return_at.is_some()
            || self.sent < tick
            || self.sent - tick > u64::from(MAX_PREDICTION)
        {
            return Err("Cannot advance this command session".into());
        }
        let mut h = blake3::Hasher::new();
        h.update(&tick.to_le_bytes()).update(&manifest);
        let id = *h.finalize().as_bytes();
        let marker = Packet::level(id, self.needs_confirmation(self.sent)?);
        self.channel
            .as_mut()
            .ok_or("No map stream")?
            .publish(&marker.delta, marker.checksum)?;
        let deadline = Instant::now() + TIMEOUT;
        loop {
            let row = self
                .channel()?
                .rx
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .map_err(|_| "Waiting for the next map timed out.")??;
            if let Some(check) = row.boundary()? {
                if check != id || self.pending.front().is_some_and(|v| v.tick < tick) {
                    return Err("Command peers disagree on the next level.".into());
                }
                break;
            }
            if self.pending.front().is_some_and(|v| v.tick < tick) {
                self.accept(row)?;
            } else {
                self.pending
                    .pop_front()
                    .ok_or("Extra commands at the end of the level")?;
            }
        }
        if self.mismatch.is_some() {
            return Err("Cannot advance a desynchronized campaign".into());
        }
        if let Some(party) = self.party.as_mut() {
            party.chapter = party.started_here.then_some(manifest);
        }
        self.pause.clear();
        self.return_sent = None;
        self.wait_since = None;
        self.sent = 0;
        self.origin = 0;
        self.resume = None;
        self.pending.clear();
        self.names = Bindings::default();
        self.proposed.clear();
        self.sampled.clear();
        self.private.clear();
        self.stall = super::stall::Buffer::default();
        self.committed.clear();
        self.verified = 0;
        Ok(())
    }

    pub fn finish(&mut self, tick: u64) -> Result<(), String> {
        if tick == self.end || self.return_at == Some(tick) {
            // Return is itself a delayed command. Receiving the request does
            // not mean a slower peer has sent the frames between sampling it
            // and playing it. Dropping the socket here used to turn a clean
            // exit into a broken pipe and leave a shortened guest replay.
            // Never wait for speculative packets beyond the agreed cut.
            while self.pending.front().is_some_and(|row| row.tick < tick) {
                let packet = self
                    .channel()?
                    .rx
                    .recv_timeout(Duration::from_secs(12))
                    .map_err(|e| format!("Last command check failed: {e}"))??;
                self.accept(packet)?;
            }
        }
        eprintln!(
            "Command link: {} bytes sent in {tick} ticks, {} matching heartbeats",
            self.channel
                .as_mut()
                .ok_or("Command stream is not ready")?
                .finish_output(tick == self.end)?,
            self.verified
        );
        Ok(())
    }
}
fn place(delta: &mut [Change], n: u32, base: u32) -> Result<(), String> {
    if delta.iter().any(|Change(a, _)| a.0 >= n) {
        return Err("Controller outside assigned seats".into());
    }
    for Change(action, _) in delta {
        action.0 += base;
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn full_room_can_change_32_bindings_each_in_a_single_authenticated_row() {
        let mut book = Bindings::default();
        let pressed = super::super::orders::PULSE;
        let full: Vec<_> = (0..32)
            .flat_map(|seat| {
                (0..32).map(move |key| {
                    Change(Action(seat, format!("button_{key}").into_bytes()), pressed)
                })
            })
            .collect();
        let mut bytes = Vec::new();
        Codec::new([9; 32], true)
            .send(&mut bytes, &full, Some([1; 16]))
            .unwrap();
        let packet = Codec::new([9; 32], true)
            .read(&mut bytes.as_slice(), true)
            .unwrap();
        assert_eq!(packet.delta, full);
        book.add(book.additions(packet.delta.iter()).unwrap());
        assert!(book.additions(packet.delta.iter()).unwrap().is_empty());
        let mut keys = Keys::new();
        inputs::patch(&mut keys, packet.delta).unwrap();
        assert_eq!(keys.len(), 1024);
        let mut excess: Vec<_> = (32..=512)
            .map(|key| Change(Action(0, format!("button_{key}").into_bytes()), pressed))
            .collect();
        assert!(book.additions(excess.iter()).is_err());
        excess.last_mut().unwrap().0.0 = 1;
        assert_eq!(book.additions(excess.iter()).unwrap().len(), excess.len());
    }

    #[test]
    fn incompatible_maps_and_session_lengths_never_start() {
        let mut header = Header {
            level: "Data/Levels/one.xml".into(),
            no_dialogues: true,
            seed: 157,
            environment: None,
            entry: None,
            level_history: Default::default(),
            witness: crate::chronicle::tape::WITNESS,
        };
        let a = hello(&header, 700, 1, 4).unwrap();
        header.seed = 182;
        let b = hello(&header, 700, 2, 4).unwrap();
        assert_eq!(agree("pass", &a, &b, true), agree("pass", &b, &a, false));
        assert_ne!(agree("pass", &a, &b, true), agree("word", &b, &a, false));
        assert!(agree("pass", &a, &hello(&header, 699, 2, 3).unwrap(), true).is_err());
        let mut incompatible = b;
        incompatible[86] ^= 1;
        for host in [true, false] {
            assert!(
                agree("pass", &a, &incompatible, host)
                    .unwrap_err()
                    .contains("arithmetic")
            );
        }
        header.no_dialogues = false;
        assert!(agree("pass", &a, &hello(&header, 700, 2, 3).unwrap(), true).is_err());
        header.no_dialogues = true;
        header.level = "Data/Levels/two.xml".into();
        assert!(agree("pass", &a, &hello(&header, 700, 2, 3).unwrap(), true).is_err());
    }
    #[test]
    fn assigning_seats_is_atomic() {
        let mut delta = vec![
            Change(Action(0, b"up".to_vec()), State::default()),
            Change(Action(2, b"up".to_vec()), State::default()),
        ];
        let original = delta.clone();
        assert!(place(&mut delta, 2, 3).is_err());
        assert_eq!(delta, original);
        place(&mut delta, 3, 3).unwrap();
        let Change(action, _) = &delta[1];
        assert_eq!(action.0, 5)
    }
}
