//! Transient party membership lives on the game thread. The ready deadline
//! uses wall time only in the lobby, outside simulation and recording.
use super::*;
use crate::json::jsoncpp::Value as Cell;
use crate::online::roster;
use serde_json::{Value, json};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    time::{Duration, Instant},
};

type Peers = BTreeSet<u8>;
const IMMEDIATE: i32 = 0;
const NEXT: i32 = 1;
const WATCH: i32 = 2;
const COUNTDOWN: Duration = Duration::from_secs(5);

#[derive(Default)]
struct Party {
    check: bool,
    arrivals: i32,
    revision: u32,
    watchers: BTreeMap<u32, i32>,
    joined: Vec<arrival::Arrival>,
    players: BTreeMap<u32, u8>,
    peers: Peers,
    ready: Peers,
    selection: Value,
    start: Option<Instant>,
    recap: Value,
    rules: Cell,
    result: String,
}

thread_local! { static ROOM:RefCell<Party> = RefCell::default(); }

fn fields(row: &Value, keys: &[&str]) -> Value {
    Value::Array(keys.iter().map(|&key| row[key].clone()).collect())
}

fn selection(room: &Value) -> Value {
    let slots = &room["slot_definitions"];
    let list = |v: &Value, keys: &[&str]| {
        Value::Array(
            v.as_array()
                .into_iter()
                .flatten()
                .map(|r| fields(r, keys))
                .collect(),
        )
    };
    Value::Array(vec![
        fields(
            room,
            &[
                "save_slot",
                "mode",
                "campaign",
                "map",
                "layout",
                "build",
                "mode_settings",
                "match_settings",
                "decision_host",
                "leaders",
                "allow_all_pause",
                "honour_mode",
                "force_teams",
                "host_controls_teams",
            ],
        ),
        fields(
            slots,
            &[
                "auto_admit",
                "allow_latecomers",
                "ai_style",
                "ready_check",
                "late_join",
            ],
        ),
        list(
            &slots["slots"],
            &[
                "id",
                "uid",
                "kind",
                "bot_ai",
                "bot_difficulty",
                "team",
                "team_reserved",
            ],
        ),
        list(
            &room["players"],
            &["id", "peer", "local_index", "bot", "connected", "team"],
        ),
    ])
}

impl Party {
    fn read_options(&mut self, slots: &Cell) {
        self.check = slots.field_bool(b"ready_check");
        self.arrivals = slots
            .field(b"late_join")
            .int()
            .filter(|v| (IMMEDIATE..=WATCH).contains(v))
            .unwrap_or_default();
    }
    fn reset_votes(&mut self) {
        self.revision = self.revision.wrapping_add(1);
        self.ready.clear();
        self.start = None;
    }
    fn watch(&mut self, id: u32, policy: i32) {
        if policy == IMMEDIATE {
            self.watchers.remove(&id);
        } else {
            self.watchers.insert(id, policy);
        }
        self.reset_votes();
    }
    fn voting(&self) -> bool {
        self.check && self.peers.len() > 1
    }
    fn unanimous(&self) -> bool {
        self.voting() && self.peers == self.ready
    }
    fn can_start(&self, now: Instant) -> bool {
        !self.voting() || self.unanimous() && self.start.is_some_and(|time| now >= time)
    }
    fn vote(&mut self, peer: u8, ready: bool, now: Instant) -> bool {
        if !self.voting() || !self.peers.contains(&peer) || self.ready.contains(&peer) == ready {
            return false;
        }
        if ready {
            self.ready.insert(peer);
        } else {
            self.ready.remove(&peer);
        }
        self.start = self.unanimous().then_some(now + COUNTDOWN);
        true
    }
    fn refresh(&mut self, room: &Cell, migrating: bool) {
        let mut peers = Peers::new();
        self.players.clear();
        let waiting = room.field_bool(b"waiting");
        for row in room.field(b"players").elements().into_iter().flatten() {
            if row.field_bool(b"bot") {
                continue;
            }
            let Some(id) = row.field(b"id").uint() else {
                continue;
            };
            let Some(peer) = row.field(b"peer").uint().and_then(|p| u8::try_from(p).ok()) else {
                continue;
            };
            self.players.insert(id, peer);
            if waiting && row.field_bool(b"connected") && !self.watchers.contains_key(&id) {
                peers.insert(peer);
            }
        }
        if !migrating {
            self.watchers.retain(|id, _| self.players.contains_key(id));
        }
        let selected = if self.check && peers.len() > 1 {
            selection(&room.to_serde().unwrap_or_default())
        } else {
            Value::Null
        };
        if self.peers != peers || self.selection != selected {
            self.reset_votes();
        }
        self.peers = peers;
        self.selection = selected;
    }
    fn snapshot(&self, now: Instant) -> Value {
        let left = self.start.map_or(-1, |end| {
            end.saturating_duration_since(now)
                .as_nanos()
                .div_ceil(1_000_000) as i32
        });
        json!({"generation":self.revision,"ready":self.ready,"parties":self.peers,
            "watching":self.watchers.keys().collect::<Vec<_>>(),
            "next":self.watchers.iter().filter_map(|(&id,&p)|(p==NEXT).then_some(id)).collect::<Vec<_>>(),
            "remaining":left})
    }
    fn receive(&mut self, room: &Cell, now: Instant) {
        self.read_options(room.field(b"slot_definitions"));
        if room.field_bool(b"waiting") {
            self.recap = room.field(b"last_match").to_serde().unwrap_or_default();
        }
        let data = room.field(b"party");
        let ids = |field: &[u8]| {
            data.field(field)
                .elements()
                .into_iter()
                .flatten()
                .filter_map(Cell::uint)
                .collect::<Vec<_>>()
        };
        self.watchers = ids(b"watching").into_iter().map(|id| (id, WATCH)).collect();
        for id in ids(b"next") {
            if let Some(policy) = self.watchers.get_mut(&id) {
                *policy = NEXT;
            }
        }
        if let Some(host) = room.field(b"decision_host").uint() {
            self.watchers.remove(&host);
        }
        self.refresh(room, false);
        self.revision = data.field(b"generation").uint().unwrap_or_default();
        self.ready = ids(b"ready")
            .into_iter()
            .filter_map(|v| u8::try_from(v).ok())
            .filter(|p| self.peers.contains(p))
            .collect();
        self.start = self.unanimous().then(|| {
            now + Duration::from_millis(
                data.field(b"remaining").uint().unwrap_or(5000).min(5000) as u64
            )
        });
    }
    fn view(&self, local: u8) -> Value {
        let mut snapshot = self.snapshot(Instant::now());
        snapshot["check"] = json!(self.check);
        snapshot["arrivals"] = json!(self.arrivals);
        snapshot["voting"] = json!(self.voting());
        snapshot["eligible"] = json!(self.peers.contains(&local));
        snapshot["mine"] = json!(self.ready.contains(&local));
        snapshot["ready_players"] = json!(
            self.players
                .iter()
                .filter_map(
                    |(&id, p)| (self.ready.contains(p) && !self.watchers.contains_key(&id))
                        .then_some(id)
                )
                .collect::<Vec<_>>()
        );
        snapshot
    }
}

// The real party stays in the lobby while a match or replay simulates
// its own seats. Ready votes, observers and last-match data belong to
// the party that created them.
thread_local! {static BACKGROUND:RefCell<Party> = RefCell::default();}
pub(crate) fn swap_rooms() {
    BACKGROUND.with(|other| ROOM.with(|room| room.swap(other)));
}
pub(crate) fn arrival_policy() -> i32 {
    ROOM.with_borrow(|room| room.arrivals)
}

pub(crate) fn reset() {
    ROOM.set(Party::default());
}
pub(super) fn clear_votes() {
    ROOM.with_borrow_mut(Party::reset_votes);
}
pub(super) fn save(slots: &mut Cell) {
    ROOM.with_borrow(|r| {
        if r.check {
            *slots.member(b"ready_check") = Cell::boolean(true);
        }
        if r.arrivals != IMMEDIATE {
            *slots.member(b"late_join") = Cell::integer(r.arrivals);
        }
    })
}
// Watchers follow local controllers across the saved roster swap.
pub(super) type Observers = BTreeMap<(u8, u32), i32>;
pub(super) unsafe fn observers(net: Ptr) -> Observers {
    let seats = unsafe { roster::seats(session(net)) };
    ROOM.with_borrow(|r| {
        seats
            .iter()
            .filter_map(|s| Some(((s.peer, s.local), *r.watchers.get(&s.id)?)))
            .collect()
    })
}

pub(super) unsafe fn restore(net: Ptr, slots: &Cell, observers: Observers) {
    let seats = unsafe { roster::seats(session(net)) };
    let host = slots.field(b"host_slot").uint();
    ROOM.with_borrow_mut(|r| {
        r.reset_votes();
        r.watchers = seats
            .iter()
            .filter(|s| !s.bot && Some(s.id) != host)
            .filter_map(|s| Some((s.id, *observers.get(&(s.peer, s.local))?)))
            .collect();
        r.read_options(slots)
    });
}

pub(super) fn handoff(message: &mut Cell) {
    ROOM.with_borrow(|r| {
        if r.recap.is_object() {
            *message.member(b"rematch_rules") = r.rules.clone();
        }
    })
}

pub(super) unsafe fn take_over(net: Ptr, message: &Cell) {
    let mut rules = message.field(b"rematch_rules").clone();
    let valid =
        rules.is_object() && unsafe { online_validate_game_rules(net, (&raw mut rules).cast()) };
    ROOM.with_borrow_mut(|r| {
        r.rules = if valid { rules } else { Cell::default() };
        r.reset_votes();
    })
}
pub(super) fn receive(room: &Cell) {
    ROOM.with_borrow_mut(|r| r.receive(room, Instant::now()))
}
pub(super) fn publish(room: &mut Cell, migrating: bool) {
    ROOM.with_borrow_mut(|r| {
        r.refresh(room, migrating);
        if room.field_bool(b"waiting") && r.recap.is_object() {
            *room.member(b"last_match") = Cell::from_serde(&r.recap);
        }
        *room.member(b"party") = Cell::from_serde(&r.snapshot(Instant::now()));
    })
}
pub(crate) fn can_start() -> bool {
    ROOM.with_borrow(|r| r.can_start(Instant::now()))
}
pub(crate) fn watching(id: u32) -> bool {
    ROOM.with_borrow(|r| r.watchers.contains_key(&id))
}
pub(super) fn arrival(row: &arrival::Arrival) {
    ROOM.with_borrow_mut(|r| {
        r.joined.push(row.clone());
        r.watch(row.id, row.policy);
    });
}
pub(super) fn joined() -> Vec<arrival::Arrival> {
    ROOM.with_borrow(|r| {
        let mut joined = r.joined.clone();
        for row in &mut joined {
            row.policy = r.watchers.get(&row.id).copied().unwrap_or(IMMEDIATE);
        }
        joined
    })
}
pub(super) fn restore_joined(rows: &[arrival::Arrival]) {
    ROOM.with_borrow_mut(|r| {
        for old in r.joined.drain(..) {
            r.watchers.remove(&old.id);
        }
        for row in rows {
            r.joined.push(row.clone());
            r.watch(row.id, row.policy);
        }
    })
}
pub(super) fn late(id: u32) {
    ROOM.with_borrow_mut(|r| {
        if r.arrivals != IMMEDIATE {
            r.watch(id, r.arrivals)
        }
    })
}
pub(super) fn moved(first: u32, second: u32) {
    ROOM.with_borrow_mut(|r| {
        let a = r.watchers.remove(&first);
        let b = r.watchers.remove(&second);
        if let Some(v) = a {
            r.watchers.insert(second, v);
        }
        if let Some(v) = b {
            r.watchers.insert(first, v);
        }
        r.reset_votes();
    })
}

// Only the adapters below touch the game's session. Never hold a party
// borrow while invoking the engine (spawning and publishing may re-enter).
unsafe fn session(net: Ptr) -> Ptr {
    unsafe { net.add(ONLINE_ONLINE_SESSION).cast::<Ptr>().read() }
}
pub(super) unsafe fn open(net: Ptr, id: u32) -> bool {
    unsafe {
        let slot = online_get_lobby_slot(net, id);
        !slot.is_null()
            && !slot.add(LOBBY_SLOT_IS_BOT).cast::<bool>().read()
            && roster::seats(session(net)).iter().all(|s| s.id != id)
    }
}
unsafe fn spawn(net: Ptr, peer: u8) {
    unsafe {
        if peer == online_local_peer_id(net)
            || ffi::client_connection_manager_is_client_loaded(
                session(net).add(ONLINE_SESSION_CLIENT_CONNECTION_MANAGER),
                peer,
            )
        {
            online_assign_peer_avatars(net, peer);
        }
    }
}

// Apply a validated command from the match host on every simulator. All
// timeline seats are local to the simulated world, regardless of device.
pub(super) unsafe fn admit(net: Ptr, id: u32, policy: u8) -> bool {
    unsafe {
        if !watching(id)
            || policy > WATCH as u8
            || !ffi::online_is_local_only_session(net)
            || ffi::online_lobby_waiting(net)
            || session(net).is_null()
        {
            return false;
        }
        let Some(seat) = roster::seats(session(net))
            .into_iter()
            .find(|s| s.id == id && !s.bot)
        else {
            return false;
        };
        ROOM.with_borrow_mut(|r| r.watch(id, i32::from(policy)));
        if i32::from(policy) == IMMEDIATE {
            spawn(net, seat.peer);
        }
        online_broadcast_lobby(net);
        i32::from(policy) == IMMEDIATE
    }
}

pub(crate) unsafe fn next_round(net: Ptr) -> bool {
    unsafe {
        if !ffi::online_is_hosting(net)
            || ffi::online_lobby_waiting(net)
            || session(net).is_null()
            || ROOM.with_borrow(|r| !r.watchers.values().any(|&v| v == NEXT))
        {
            return false;
        }
        let seats = roster::seats(session(net));
        let mut peers = Peers::new();
        ROOM.with_borrow_mut(|r| {
            for row in seats {
                if r.watchers.get(&row.id) == Some(&NEXT) {
                    peers.insert(row.peer);
                    r.watchers.remove(&row.id);
                }
            }
        });
        if peers.is_empty() {
            return false;
        }
        for peer in peers {
            spawn(net, peer);
        }
        online_broadcast_lobby(net);
        true
    }
}

pub(super) unsafe fn request(net: Ptr, actor: u32, message: &Cell) {
    let (Some(op), Some(id), Some(value)) = (
        message.field(b"op").bytes(),
        message.field(b"id").uint(),
        message.field(b"value").int(),
    ) else {
        return;
    };
    if message.field(b"generation").uint() == Some(ROOM.with_borrow(|r| r.revision)) {
        unsafe {
            action(net, op, id, value, actor);
        }
    }
}

pub(crate) unsafe fn action(net: Ptr, op: &[u8], id: u32, value: i32, actor: u32) -> bool {
    unsafe {
        if session(net).is_null() || ffi::online_lobby_migration_busy(net) {
            return false;
        }
        let actor = online_resolve_lobby_actor(net, actor);
        let players = roster::seats(session(net));
        let Some(source) = players.iter().find(|s| s.id == actor && !s.bot) else {
            return false;
        };
        let peer = source.peer;
        let host = online_is_lobby_host(net, actor);
        let leader = online_is_lobby_leader(net, actor);
        let waiting = ffi::online_lobby_waiting(net);
        if ffi::online_is_client(net) {
            if !host && !leader {
                return false;
            }
            let Ok(name) = str::from_utf8(op) else {
                return false;
            };
            let generation = ROOM.with_borrow(|r| r.revision);
            let payload=json!({"action":"party","actor":actor,"op":name,"id":id,"value":value,"generation":generation}).to_string();
            let buf = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let text = buf.create(|dst| {
                crate::text::from_bytes(dst, payload.as_ptr().cast_mut(), payload.len() as u64)
            });
            online_submit_lobby_request(net, text);
            return true;
        }
        match op {
            b"ready"
                if waiting
                    && leader
                    && !crate::text::bytes(net.add(ONLINE_LOBBY_MAP)).is_empty() =>
            {
                if !ROOM.with_borrow_mut(|r| r.vote(peer, value != 0, Instant::now())) {
                    return false;
                }
            }
            b"check" if host && waiting => ROOM.with_borrow_mut(|r| {
                r.check = value != 0;
                r.reset_votes();
            }),
            b"arrivals" if host && (IMMEDIATE..=WATCH).contains(&value) => {
                ROOM.with_borrow_mut(|r| r.arrivals = value)
            }
            b"admit" if (IMMEDIATE..=WATCH).contains(&value) => {
                let Some(target) = players.iter().find(|s| s.id == id && !s.bot) else {
                    return false;
                };
                if online_is_lobby_host(net, id)
                    || (!host && (!waiting || !leader || peer != target.peer))
                    || (!waiting && !watching(id))
                {
                    return false;
                }
                if !waiting && crate::timeline::events::enabled() {
                    return crate::timeline::events::admit(id, value);
                }
                ROOM.with_borrow_mut(|r| r.watch(id, value));
                if !waiting && value == IMMEDIATE {
                    spawn(net, target.peer);
                }
            }
            _ => return false,
        }
        online_broadcast_lobby(net);
        true
    }
}

pub(crate) unsafe fn view_into(output: Ptr, net: Ptr) -> Ptr {
    unsafe {
        let view = if ffi::online_is_active(net) {
            let peer = online_local_peer_id(net);
            ROOM.with_borrow(|r| r.view(peer))
        } else {
            json!({})
        }
        .to_string();
        crate::text::from_bytes(output, view.as_ptr().cast_mut(), view.len() as u64);
        output
    }
}

pub(crate) unsafe fn result(net: Ptr, summary: &[u8]) {
    if summary.len() <= 256
        && unsafe { ffi::online_is_hosting(net) && !ffi::online_lobby_waiting(net) }
    {
        ROOM.with_borrow_mut(|r| r.result = String::from_utf8_lossy(summary).into_owned());
    }
}

pub(crate) unsafe fn last_into(output: Ptr, net: Ptr) -> Ptr {
    let card = if unsafe { ffi::online_is_active(net) } {
        ROOM.with_borrow(|r| r.recap.is_object().then(|| r.recap.to_string()))
    } else {
        None
    }
    .unwrap_or_default();
    unsafe {
        crate::text::from_bytes(output, card.as_ptr().cast_mut(), card.len() as u64);
    }
    output
}

// A recap contains value data only. Actor IDs never survive the world.
pub(super) unsafe fn finish(net: Ptr) {
    let mut summary = ROOM.with_borrow_mut(|r| std::mem::take(&mut r.result));
    unsafe {
        let text =
            |offset| String::from_utf8_lossy(crate::text::bytes(net.add(offset))).into_owned();
        let map = text(ONLINE_LEVEL_NAME);
        if !*net.add(ONLINE_HOST_STARTED_LEVEL).cast::<bool>()
            || *net.add(ONLINE_LOBBY_BUILD).cast::<bool>()
            || ffi::session_saves_loading()
            || map.is_empty()
        {
            return;
        }
        let mut scores = std::mem::MaybeUninit::<Cell>::uninit();
        crate::online::match_score::match_score_inspect(scores.as_mut_ptr().cast());
        let scores = scores.assume_init().to_serde().unwrap_or_default();
        if let Some(winner) = scores["winner"]
            .as_str()
            .filter(|w| scores["final"] == true && !w.is_empty())
        {
            summary = if winner == "Draw" {
                winner.into()
            } else {
                format!("{winner} wins")
            };
        } else if ffi::online_is_competitive(net) {
            summary = format!("Round {}", scores["round"].as_i64().unwrap_or(1));
        }
        let stats: BTreeMap<_, _> = scores["rows"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|row| Some((row[0].as_u64()?, row)))
            .collect();
        let mut seats = roster::collect(session(net), |seat, row| {
            (
                seat,
                String::from_utf8_lossy(crate::text::bytes(row.add(PLAYER_STATE_PLAYERNAME)))
                    .into_owned(),
            )
        });
        seats.retain(|(s, _)| !watching(s.id));
        seats.sort_by_key(|(s, _)| s.id);
        let count = seats.len();
        let rows: Vec<_> = seats
            .into_iter()
            .take(128)
            .map(|(s, name)| {
                let team = online_assigned_mode_team(net, s.actor);
                let team = if team > 0 { team } else { s.team };
                let stat = |index: usize| {
                    stats
                        .get(&u64::from(s.id))
                        .and_then(|r| r[index].as_i64())
                        .unwrap_or_default()
                };
                json!([name, team, stat(1), stat(2), stat(3), stat(7)])
            })
            .collect();
        let layout = net.add(ONLINE_LOBBY_LAYOUT).cast::<i32>().read();
        let honour = net.add(ONLINE_LOBBY_HONOUR_MODE).cast::<bool>().read();
        let card = json!({"mode":text(ONLINE_LOBBY_MODE),"campaign":text(ONLINE_LOBBY_CAMPAIGN),
            "map":map,"layout":layout,"honour":honour,"summary":summary,"players":count,"rows":rows});
        let rules = online_save_game_rules(net);
        ROOM.with_borrow_mut(|r| {
            r.recap = card;
            r.rules = rules;
        });
    }
}

pub(crate) unsafe fn rematch(net: Ptr, actor: u32) -> bool {
    unsafe {
        if !ffi::online_is_hosting(net)
            || !ffi::online_lobby_waiting(net)
            || !online_is_lobby_host(net, actor)
            || ffi::online_lobby_migration_busy(net)
        {
            return false;
        }
        let (card, mut rules) = ROOM.with_borrow(|r| (r.recap.clone(), r.rules.clone()));
        if !card.is_object() || !rules.is_object() {
            return false;
        }
        let init = |dst, field: &str| {
            let raw = card[field].as_str().unwrap_or_default();
            crate::text::from_bytes(dst, raw.as_ptr().cast_mut(), raw.len() as u64);
        };
        let mode = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let camp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        let map = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
        if !online_set_lobby_selection(
            net,
            mode.create(|d| init(d, "mode")),
            camp.create(|d| init(d, "campaign")),
            map.create(|d| init(d, "map")),
            false,
            actor,
            card["layout"].as_i64().unwrap_or(0) as i32,
        ) {
            return false;
        }
        crate::online::session_saves::session_saves_leave_lobby();
        online_restore_game_rules(net, (&raw mut rules).cast());
        *net.add(ONLINE_LOBBY_HONOUR_MODE).cast::<bool>() = card["honour"] == true;
        clear_votes();
        online_broadcast_lobby(net);
        true
    }
}

pub(crate) unsafe fn input_for(net: Ptr, index: u32) -> i32 {
    if ROOM.with_borrow(|r| r.watchers.is_empty()) {
        return -1;
    }
    unsafe {
        if index >= crate::graphics::camera::active::count() as u32 {
            return -1;
        }
        let peer = online_local_peer_id(net);
        let local = roster::collect(session(net), |s, row| {
            (!s.bot
                && s.peer == peer
                && watching(s.id)
                && row.add(PLAYER_STATE_SCREEN).cast::<i32>().read() == index as i32 + 1)
                .then_some(s.local)
        });
        local.into_iter().flatten().next().map_or(-1, |n| {
            ffi::input_get_local_player_input_id(ffi::input_instance(), n)
        })
    }
}

// The load screen may be about to dispose the entire roster. Compare only
// controller ownership and persistent seat IDs, never live character IDs.
#[derive(PartialEq, Eq, Debug)]
pub(crate) struct Occupants(Vec<(u8, u32, Vec<u8>)>);

impl Occupants {
    pub(crate) fn same_party(&self, other: &Self) -> bool {
        self.0.len() == 1 && other.0.len() == 1 || !self.0.is_empty() && self == other
    }

    pub(crate) fn remember(&self, slots: &mut Cell) {
        let ids: Vec<_> = self
            .0
            .iter()
            .map(|(_, _, id)| String::from_utf8_lossy(id))
            .collect();
        *slots.member(b"occupied") = Cell::from_serde(&json!(ids));
    }

    // Check the actual seats in the save, before automatic admission can
    // allocate seats that make the reshuffled roster look unchanged.
    pub(crate) fn fits(&self, slots: &Cell) -> bool {
        let saved = if let Some(occupied) = slots.field(b"occupied").elements() {
            occupied
                .into_iter()
                .filter_map(Cell::bytes)
                .collect::<Vec<_>>()
        } else if let Some(definitions) = slots.field(b"slots").elements() {
            definitions
                .into_iter()
                .filter(|s| s.field(b"kind").bytes() == Some(b"player"))
                .filter_map(|s| s.field(b"uid").bytes())
                .collect()
        } else {
            return self.0.len() == 1;
        };
        if self.0.len() != saved.len() || self.0.is_empty() {
            return false;
        }
        // A lone host can take the host seat from a different save.
        self.0.len() == 1
            || self
                .0
                .iter()
                .all(|(_, _, id)| saved.contains(&id.as_slice()))
    }

    pub(crate) unsafe fn current(net: Ptr) -> Option<Self> {
        unsafe {
            if !ffi::online_is_active(net) {
                return Some(Self(vec![(255, 0, Vec::new())]));
            }
            let mut seats = Vec::new();
            for row in roster::seats(session(net)) {
                if row.bot {
                    continue;
                }
                if !row.connected || watching(row.id) {
                    return None;
                }
                let slot = online_get_lobby_slot(net, row.id);
                let uid = if slot.is_null() {
                    Vec::new()
                } else {
                    crate::text::bytes(slot.add(LOBBY_SLOT_UID)).to_vec()
                };
                seats.push((row.peer, row.local, uid));
            }
            if seats.len() > 1 && seats.iter().any(|s| s.2.is_empty()) {
                return None;
            }
            Some(Self(seats))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn room() -> Value {
        json!({"waiting":true,"slot_definitions":{"ready_check":true},"decision_host":255,
           "players":[{"id":255,"peer":255,"connected":true},{"id":1,"peer":1,"connected":true},
                      {"id":256,"peer":1,"connected":true},{"id":257,"bot":true,"peer":2,"connected":true}]})
    }
    #[test]
    fn leaders_vote_once_per_peer_and_can_cancel() {
        let now = Instant::now();
        let mut payload = room();
        let mut r = Party {
            check: true,
            ..Party::default()
        };
        r.refresh(&Cell::from_serde(&payload), false);
        assert!(!r.can_start(now));
        assert!(!r.vote(2, true, now));
        assert!(r.vote(1, true, now));
        assert!(!r.vote(1, true, now));
        assert_eq!(r.view(1)["ready_players"], json!([1, 256]));
        assert!(r.vote(255, true, now));
        assert_eq!(r.snapshot(now)["remaining"], 5000);
        assert!(!r.can_start(now + COUNTDOWN - Duration::from_nanos(1)));
        assert!(r.can_start(now + COUNTDOWN));
        assert!(r.vote(1, false, now));
        assert!(!r.can_start(now + COUNTDOWN));
        payload["players"][1]["name"] = json!("Kit");
        r.refresh(&Cell::from_serde(&payload), false);
        assert!(r.ready.contains(&255));
        let old = r.revision;
        payload["players"][1]["team"] = json!(2);
        r.refresh(&Cell::from_serde(&payload), false);
        assert!(r.ready.is_empty());
        assert_ne!(r.revision, old);
    }
    #[test]
    fn observers_do_not_vote_and_survive_a_partial_handoff() {
        let mut payload = room();
        payload["party"] = json!({"watching":[1,256,255,10],"next":[256,23],"ready":[255,99]});
        let mut r = Party::default();
        r.receive(&Cell::from_serde(&payload), Instant::now());
        assert_eq!(r.watchers, BTreeMap::from([(1, WATCH), (256, NEXT)]));
        assert!(!r.voting());
        assert!(r.can_start(Instant::now()));
        payload["players"] = json!([]);
        r.refresh(&Cell::from_serde(&payload), true);
        assert_eq!(r.watchers.len(), 2);
        r.refresh(&Cell::from_serde(&payload), false);
        assert!(r.watchers.is_empty());
    }
    #[test]
    fn resume_needs_the_saved_controllers_in_their_seats() {
        let before = Occupants(vec![
            (255, 0, b"alpha".to_vec()),
            (255, 1, b"beta".to_vec()),
        ]);
        let changed = Occupants(vec![(255, 0, b"alpha".to_vec()), (1, 0, b"beta".to_vec())]);
        let solo = Occupants(vec![(255, 0, b"alpha".to_vec())]);
        let mut saved = Cell::from_serde(
            &json!({"slots":[{"kind":"player","uid":"alpha"},{"kind":"bot","uid":"beta"}]}),
        );
        assert!(solo.fits(&saved));
        assert!(!before.fits(&saved));
        before.remember(&mut saved);
        assert!(!solo.fits(&saved));
        assert!(before.fits(&saved));
        assert!(!before.same_party(&changed));
        assert!(before.same_party(&before));
    }
}
