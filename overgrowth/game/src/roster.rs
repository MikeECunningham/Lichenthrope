// SPDX-License-Identifier: Apache-2.0
//! Host roster operations from Online/lobby.cpp and Online/lobby_authority.h.
//! A seat is a transient device binding. Its slot owns the persistent unit,
//! team, and mod data. Admission and restore build plans before publishing
//! any seat, so a rejected split-screen party cannot partly change the room.
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::c_void,
    marker::PhantomData,
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

mod controls;
pub(crate) mod engine;
mod slots;
pub(crate) mod snapshot;
pub use slots::{command_slots, occupied_slots, timeline_slots};

const INVALID: u32 = u32::MAX;
const SERVER: u8 = 255;
const MAX_SLOTS: usize = 4096;
type Raw = *mut c_void;

#[derive(Clone, Copy)]
#[repr(C)]
struct Span<'a, T> {
    ptr: *const T,
    len: usize,
    borrow: PhantomData<&'a [T]>,
}
impl<'a, T> From<&'a [T]> for Span<'a, T> {
    fn from(s: &'a [T]) -> Self {
        Self {
            ptr: s.as_ptr(),
            len: s.len(),
            borrow: PhantomData,
        }
    }
}
impl<'a, T> Span<'a, T> {
    fn slice(&self) -> &'a [T] {
        if self.len == 0 {
            return &[];
        }
        // SAFETY: Native spans reference live vectors or strings. Each call
        // completes before the corresponding native snapshot is released.
        unsafe { std::slice::from_raw_parts(self.ptr, self.len) }
    }
}
type Text<'a> = Span<'a, u8>;
impl<'a> Text<'a> {
    fn read(&self) -> &'a str {
        std::str::from_utf8(self.slice()).unwrap_or("")
    }
}
impl<'a> From<&'a str> for Text<'a> {
    fn from(s: &'a str) -> Self {
        s.as_bytes().into()
    }
}
#[repr(C)]
struct Sink {
    ctx: Raw,
    emit: extern "C" fn(Raw, Text),
}
impl Sink {
    fn put(&self, s: &str) {
        (self.emit)(self.ctx, s.into())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Seat<'a> {
    id: u32,
    local: u32,
    team: i32,
    object: i32,
    screen: i32,
    peer: u8,
    bot: bool,
    connected: bool,
    leader: bool,
    name: Text<'a>,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct SlotView<'a> {
    id: u32,
    order: u32,
    team: i32,
    next_team: i32,
    difficulty: i32,
    style: i32,
    reserved: bool,
    bot: bool,
    uid: Text<'a>,
    name: Text<'a>,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Roster<'a> {
    slots: Span<'a, SlotView<'a>>,
    players: Span<'a, Seat<'a>>,
}

#[repr(C)]
#[derive(Clone)]
struct Authority {
    host: u32,
    leaders: [u32; 256],
}
impl Authority {
    fn new(host: u32) -> Self {
        Self {
            host,
            leaders: [INVALID; 256],
        }
    }
    fn refresh(&mut self, mut humans: Vec<(u32, u8, u32)>) {
        // A host machine precedes remote peers. A valid, promoted leader
        // survives a refresh even when another device joined first.
        humans.sort_unstable_by_key(|&(id, peer, local)| (peer != SERVER, peer, local, id));
        let mut next = Self::new(self.host);
        for &(id, peer, _) in &humans {
            let slot = &mut next.leaders[peer as usize];
            if *slot == INVALID || self.leaders[peer as usize] == id {
                *slot = id;
            }
        }
        if !humans.iter().any(|&(id, _, _)| id == self.host) {
            next.host = humans
                .first()
                .map_or(INVALID, |&(_, peer, _)| next.leaders[peer as usize]);
        }
        *self = next;
    }
}

pub(crate) fn valid_name(name: &str) -> bool {
    (3..=24).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b' ')
}

fn name_or_default(name: &str, index: u32) -> String {
    if valid_name(name) {
        name.into()
    } else if index == 0 {
        "Unknown Rabbit".into()
    } else {
        format!("Local player {}", index + 1)
    }
}

fn uid(id: u32) -> String {
    // This receipt identifier is a persistence input owned by the host,
    // separate from the simulation's seeded gameplay streams.
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);
    let serial = SEQUENCE.fetch_add(1, Ordering::Relaxed).wrapping_add(1);
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!("{stamp}-{serial}-{id}")
}

fn allocate(used: &BTreeSet<u32>, peer: u8, local: u32, next: &mut u32) -> Option<u32> {
    let preferred = u32::from(peer);
    if local == 0 && !used.contains(&preferred) {
        return Some(preferred);
    }
    while *next < INVALID - 1 && used.contains(next) {
        *next += 1;
    }
    if *next >= INVALID - 1 {
        return None;
    }
    let id = *next;
    *next += 1;
    Some(id)
}

#[repr(C)]
struct Admission<'a> {
    names: Span<'a, Text<'a>>,
    screens: Span<'a, i32>,
    peer: u8,
    waiting: bool,
    late: bool,
    automatic: bool,
    arena: bool,
    default_team: i32,
}
#[derive(Debug, PartialEq)]
struct Join {
    id: u32,
    index: u32,
    team: i32,
    screen: i32,
    name: String,
}

fn admit(roster: Roster, request: &Admission, mut next: u32) -> Option<(Vec<Join>, u32)> {
    let slots = roster.slots.slice();
    let players = roster.players.slice();
    let count = request.names.len.max(1);
    if count > MAX_SLOTS || slots.len() > MAX_SLOTS {
        return None;
    }
    let locals = players
        .iter()
        .filter(|p| !p.bot && p.peer == request.peer)
        .collect::<Vec<_>>();
    let existing = locals.iter().map(|p| p.local).collect::<BTreeSet<_>>();
    let missing = (0..count as u32)
        .filter(|i| !existing.contains(i))
        .collect::<Vec<_>>();
    if !missing.is_empty() && !request.waiting && !request.late {
        return None;
    }
    let mut occupied = players.iter().map(|p| p.id).collect::<BTreeSet<_>>();
    let mut available = slots
        .iter()
        .filter(|s| !s.bot && !occupied.contains(&s.id))
        .collect::<Vec<_>>();
    available.sort_unstable_by_key(|s| (s.order, s.id));
    occupied.extend(slots.iter().map(|s| s.id));
    let extra = missing.len().saturating_sub(available.len());
    if extra > 0 && (!request.automatic || occupied.len() + extra > MAX_SLOTS) {
        return None;
    }
    let screens = request.screens.slice();
    let valid = screens.len() == count
        && screens
            .iter()
            .copied()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .eq(1..=count as i32);
    let primary = locals
        .into_iter()
        .min_by_key(|p| (!p.leader, p.local, p.id))
        .map_or(request.default_team, |p| p.team);
    let mut planned = Vec::with_capacity(missing.len());
    let mut free = available.into_iter();
    for index in missing {
        let (id, team) = if let Some(slot) = free.next() {
            (slot.id, slot.team)
        } else {
            let id = allocate(&occupied, request.peer, index, &mut next)?;
            occupied.insert(id);
            // The original Arena chooses a team from the persisted slot
            // count at party admission, before publishing new members.
            (
                id,
                if request.arena {
                    slots.len() as i32 + 1
                } else {
                    primary
                },
            )
        };
        let screen = if valid {
            screens[index as usize]
        } else {
            index as i32 + 1
        };
        let name = request
            .names
            .slice()
            .get(index as usize)
            .map_or("", Text::read);
        planned.push(Join {
            id,
            index,
            team,
            screen,
            name: name_or_default(name, index),
        });
    }
    Some((planned, next))
}

fn join(
    roster: Roster,
    request: &Admission,
    next: &mut u32,
    ctx: Raw,
    emit: extern "C" fn(Raw, u32, u32, i32, i32, Text),
) -> i32 {
    let Some((plan, cursor)) = admit(roster, request, *next) else {
        return 0;
    };
    *next = cursor;
    for p in plan {
        emit(ctx, p.id, p.index, p.team, p.screen, p.name.as_str().into());
    }
    1
}

fn name(name: Text, index: u32, out: Sink) {
    out.put(&name_or_default(name.read(), index));
}

fn emit_uid(id: u32, out: Sink) {
    out.put(&uid(id));
}

fn new_slot(roster: Roster, next: &mut u32) -> u32 {
    let mut occupied = roster
        .slots
        .slice()
        .iter()
        .map(|s| s.id)
        .collect::<BTreeSet<_>>();
    occupied.extend(roster.players.slice().iter().map(|p| p.id));
    if occupied.len() >= MAX_SLOTS {
        return INVALID;
    }
    allocate(&occupied, SERVER, 1, next).unwrap_or(INVALID)
}
fn bot_name(players: Span<Seat>, out: Sink) {
    let used = players
        .slice()
        .iter()
        .map(|p| p.name.read())
        .collect::<BTreeSet<_>>();
    for i in 1..=used.len() + 1 {
        let name = format!("Bot {i}");
        if !used.contains(name.as_str()) {
            out.put(&name);
            break;
        }
    }
}

fn authority(
    players: Span<Seat>,
    authority: &mut Authority,
    main: &mut u32,
    avatar: &mut i32,
    reserved: bool,
    affiliation: bool,
    team: i32,
) {
    let players = players.slice();
    authority.refresh(
        players
            .iter()
            .filter(|p| !p.bot)
            .map(|p| (p.id, p.peer, p.local))
            .collect(),
    );
    let eligible = |p: &Seat| {
        !p.bot && !crate::online::lobby::party::watching(p.id) && (!affiliation || p.team == team)
    };
    if reserved || players.iter().any(|p| p.id == *main && eligible(p)) {
        return;
    }
    // Deterministic final tie break between remote peers. The local server
    // and then the first local input on the same machine take precedence.
    let replacement = players
        .iter()
        .filter(|p| eligible(p))
        .min_by_key(|p| (p.peer != SERVER, p.peer, p.local, p.id));
    *main = replacement.map_or(INVALID, |p| p.id);
    *avatar = replacement.map_or(-1, |p| p.object);
}

fn avatar_order(players: Span<Seat>, peer: u8, main: u32, ctx: Raw, emit: extern "C" fn(Raw, u32)) {
    let mut rows = players
        .slice()
        .iter()
        .filter(|p| !p.bot && p.peer == peer)
        .collect::<Vec<_>>();
    rows.sort_unstable_by_key(|p| (p.id != main, p.local, p.id));
    for player in rows {
        emit(ctx, player.id);
    }
}
fn choose_avatar(available: Span<i32>, is_main: bool, main_avatar: i32) -> i32 {
    let ids = available.slice();
    ids.iter()
        .position(|&id| (id == main_avatar) == is_main)
        .map_or(if is_main && !ids.is_empty() { 0 } else { -1 }, |n| {
            n as i32
        })
}

fn counts(roster: Roster, humans: &mut u32, openings: &mut u32) {
    let players = roster
        .players
        .slice()
        .iter()
        .map(|p| (p.id, p.connected))
        .collect::<BTreeMap<_, _>>();
    *humans = 0;
    *openings = 0;
    for slot in roster.slots.slice().iter().filter(|s| !s.bot) {
        match players.get(&slot.id) {
            Some(true) => *humans += 1,
            None => *openings += 1,
            _ => {}
        }
    }
}

fn seat(id: u32, peer: u8, local: u32) -> Seat<'static> {
    Seat {
        id,
        peer,
        local,
        team: 3,
        object: 10 + id as i32,
        screen: local as i32 + 1,
        bot: false,
        leader: false,
        connected: true,
        name: "Rabbit".into(),
    }
}
fn slot(id: u32, uid: &'static str) -> SlotView<'static> {
    SlotView {
        id,
        order: id,
        team: 6,
        next_team: 0,
        difficulty: 0,
        style: 0,
        reserved: true,
        bot: false,
        uid: uid.into(),
        name: "Open slot".into(),
    }
}

#[doc(hidden)]
pub use tests::CHECKS;
mod tests {
    crate::diagnostics::suite!(
        "LobbyAuthority",
        party_admission_is_atomic_and_uses_open_slots_by_order,
        additional_controllers_follow_promoted_couch_leader,
        authority_and_campaign_avatar_can_belong_to_different_teams,
        handles_never_reuse_a_migrated_id_or_the_sentinel,
    );
    use super::*;

    #[cfg_attr(test, test)]
    fn party_admission_is_atomic_and_uses_open_slots_by_order() {
        let defs = [
            slot(303, "a"),
            SlotView {
                bot: true,
                ..slot(302, "b")
            },
            slot(301, "c"),
        ];
        let room = Roster {
            slots: defs.as_slice().into(),
            players: (&[][..]).into(),
        };
        let names = [Text::from("Hare"), Text::from("Bad!"), Text::from("Fox")];
        let mut req = Admission {
            names: names.as_slice().into(),
            screens: (&[3, 1, 2][..]).into(),
            peer: 4,
            waiting: true,
            late: false,
            automatic: false,
            arena: false,
            default_team: 2,
        };
        assert!(admit(room, &req, 301).is_none());
        req.automatic = true;
        let (players, next) = admit(room, &req, 301).unwrap();
        assert_eq!(next, 305);
        assert_eq!(
            players
                .iter()
                .map(|p| (p.id, p.team, p.screen))
                .collect::<Vec<_>>(),
            [(301, 6, 3), (303, 6, 1), (304, 2, 2)]
        );
        assert_eq!(players[1].name, "Local player 2");
        req.waiting = false;
        assert!(admit(room, &req, 301).is_none());
    }
    #[cfg_attr(test, test)]
    fn additional_controllers_follow_promoted_couch_leader() {
        let members = [
            seat(255, 255, 0),
            Seat {
                leader: true,
                team: 7,
                ..seat(356, 255, 1)
            },
        ];
        let room = Roster {
            slots: (&[][..]).into(),
            players: members.as_slice().into(),
        };
        let names = [Text::from("Rabbit"); 3];
        let req = Admission {
            names: names.as_slice().into(),
            screens: (&[1, 1, 1][..]).into(),
            peer: 255,
            waiting: false,
            late: true,
            automatic: true,
            arena: false,
            default_team: 1,
        };
        let (plan, next) = admit(room, &req, 356).unwrap();
        assert_eq!(next, 358);
        assert_eq!(plan.len(), 1);
        assert_eq!((plan[0].team, plan[0].screen), (7, 3));
    }
    #[cfg_attr(test, test)]
    fn authority_and_campaign_avatar_can_belong_to_different_teams() {
        let mut roles = Authority::new(7);
        roles.leaders[255] = 301;
        let players = [
            seat(301, 255, 1),
            seat(255, 255, 0),
            Seat {
                team: 2,
                ..seat(12, 12, 0)
            },
        ];
        let (mut main, mut avatar) = (255, 18);
        authority(
            players.as_slice().into(),
            &mut roles,
            &mut main,
            &mut avatar,
            false,
            true,
            2,
        );
        assert_eq!(roles.host, 301);
        assert_eq!((main, avatar), (12, 22));
        assert_eq!(choose_avatar((&[22][..]).into(), false, avatar), -1);
        assert_eq!(choose_avatar((&[17, 22][..]).into(), true, avatar), 1);
        authority(
            (&[][..]).into(),
            &mut roles,
            &mut main,
            &mut avatar,
            true,
            true,
            2,
        );
        assert_eq!(roles.host, INVALID);
        assert_eq!((main, avatar), (12, 22));
    }
    #[cfg_attr(test, test)]
    fn handles_never_reuse_a_migrated_id_or_the_sentinel() {
        let used = BTreeSet::from([5, 256, 257]);
        let mut next = 256;
        assert_eq!(allocate(&used, 5, 0, &mut next), Some(258));
        assert_eq!(allocate(&used, 6, 0, &mut next), Some(6));
        assert_eq!(next, 259);
        next = INVALID - 1;
        assert!(allocate(&used, 5, 0, &mut next).is_none());
    }
}
