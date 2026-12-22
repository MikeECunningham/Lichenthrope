//! A normal lobby can watch a local recording together. The wire protocol
//! names a tape by its verified content ID, never by a path or an index.
//! Only the menu thread owns this state. Simulation, hardware inputs and
//! camera transforms do not go over this channel.
use super::{library, viewer::Control};
use lichenthrope_game::screening::{self, Audience};
use serde::{Deserialize, Serialize};
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
};

mod playback;
pub(super) use playback::Playback;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub(super) struct Film {
    pub id: [u8; 32],
    pub name: String,
    pub map: String,
    pub ticks: u64,
}

#[derive(Serialize, Deserialize)]
enum Message {
    Menu {
        active: bool,
        film: Option<Film>,
        remotes: BTreeSet<u32>,
    },
    Have {
        id: [u8; 32],
        found: bool,
    },
    Start {
        run: u64,
        id: [u8; 32],
    },
    Ready {
        run: u64,
    },
    Request {
        run: u64,
        seat: u32,
        key: Control,
    },
    Clock {
        run: u64,
        tick: u64,
        paused: bool,
        rate: u8,
        seek: bool,
    },
    Done {
        run: u64,
    },
}

fn send(peer: u8, packet: &Message) {
    if let Ok(data) = serde_json::to_vec(packet) {
        // The sender and all menu actions run on the engine owner thread.
        unsafe { screening::send(peer, &data) };
    }
}

fn incoming() -> impl Iterator<Item = (u8, Message)> {
    screening::receive()
        .into_iter()
        .filter_map(|(peer, bytes)| serde_json::from_slice(&bytes).ok().map(|msg| (peer, msg)))
}

#[derive(Default)]
struct Lobby {
    room: Option<Audience>,
    film: Option<Film>,
    active: bool,
    remotes: BTreeSet<u32>,
    present: BTreeSet<u8>,
    checked: Option<([u8; 32], bool)>,
    dirty: bool,
    launch: bool,
    serial: u64,
    error: String,
}

thread_local! {
    static LOBBY: RefCell<Lobby> = RefCell::default();
}

pub(super) fn returned() {
    LOBBY.with_borrow_mut(|s| {
        s.dirty = true;
        s.checked = None;
        s.launch = false;
    })
}

fn flag(value: bool) -> String {
    if value { "1".into() } else { String::new() }
}

pub(super) fn action(operation: &str, value: &str) -> String {
    LOBBY.with_borrow_mut(|s| {
        if operation == "poll" {
            return s.poll();
        }
        let Some(room) = s.room.as_ref() else {
            return String::new();
        };
        let host = room.is_host;
        let seat = value.parse::<u32>().ok();
        match operation {
            "mode" if host && matches!(value, "on" | "off") => {
                s.active = value == "on";
                s.dirty = true;
                s.error.clear();
                s.launch = false;
                if !s.active {
                    s.remotes.clear();
                    s.present.clear();
                    s.film = None;
                }
                return flag(s.active);
            }
            "mode" => return flag(s.active),
            "recent" if host => return flag(library::recent(value).is_some()),
            "recent_index" if host => {
                return library::recent(value)
                    .and_then(|id| library::find_film(&id, false))
                    .map(|index| index.to_string())
                    .unwrap_or_default();
            }
            _ if !s.active => (),
            "select" if host => {
                if let Some(f) = value.parse().ok().and_then(library::film) {
                    if s.film.as_ref().is_none_or(|prior| prior.id != f.id) {
                        s.present.clear();
                    }
                    s.film = Some(f);
                    s.error.clear();
                    s.dirty = true;
                } else {
                    s.error = "Choose a complete recording with at least two frames.".into();
                }
            }
            "selected" => {
                return flag(s.film.as_ref().is_some_and(|f| {
                    value
                        .parse()
                        .ok()
                        .and_then(library::film)
                        .is_some_and(|l| l.id == f.id)
                }));
            }
            "title" => {
                return s
                    .film
                    .as_ref()
                    .map(|f| f.name.clone())
                    .unwrap_or_else(|| "Choose replay".into());
            }
            "map" => {
                return s
                    .film
                    .as_ref()
                    .map(|f| f.map.clone())
                    .unwrap_or_else(|| "Recorded map".into());
            }
            "time" => {
                return s
                    .film
                    .as_ref()
                    .map(|f| super::viewer::time(f.ticks))
                    .unwrap_or_default();
            }
            "remote" => {
                return flag(seat.is_some_and(|p| p == room.host || s.remotes.contains(&p)));
            }
            "toggle" if host => {
                if let Some(id) = seat
                    && id != room.host
                    && room.seats.iter().any(|x| x.id == id && !x.bot)
                {
                    if !s.remotes.remove(&id) {
                        s.remotes.insert(id);
                    }
                    s.dirty = true;
                }
            }
            "status" => return s.status(room),
            "ready" => return flag(host && s.ready(room)),
            "start" if host && s.ready(room) => s.launch = true,
            "refresh" => {
                s.error.clear();
                s.checked = None;
                if let Some(f) = &s.film {
                    if host && library::find_film(&f.id, false).is_none() {
                        s.film = None;
                        s.present.clear();
                    }
                    s.dirty = true;
                }
            }
            _ => (),
        }
        String::new()
    })
}

impl Lobby {
    fn ready(&self, room: &Audience) -> bool {
        // An incoming socket must finish its seat handshake first. One
        // machine can serve several viewers from the same local copy.
        self.film.is_some()
            && room.peers.iter().all(|p| {
                self.present.contains(p) && room.seats.iter().any(|s| s.peer == *p && !s.bot)
            })
            && room
                .seats
                .iter()
                .filter(|x| !x.bot && x.peer != room.local_peer)
                .all(|x| self.present.contains(&x.peer))
    }

    fn status(&self, room: &Audience) -> String {
        if !self.error.is_empty() {
            return self.error.clone();
        }
        if room.is_host {
            if self.film.is_none() {
                return "Choose a recording. Each computer needs a matching copy in Replays."
                    .into();
            }
            if self.ready(room) {
                return "Ready to watch. Grant playback controls in Remotes. Cameras stay local."
                    .into();
            }
            format!(
                "{} of {} other computers ready. Each needs the same .lct file in Replays.",
                self.present.len(),
                room.peers.len()
            )
        } else if self.checked.is_some_and(|(_, ok)| ok) {
            "Recording found. Waiting for the host to start.".into()
        } else if self.film.is_some() {
            "Missing recording. Copy the matching .lct file into Replays, then refresh.".into()
        } else {
            "The host is choosing a recording.".into()
        }
    }

    fn poll(&mut self) -> String {
        // Snapshot peers once per menu update, never once per button.
        let Some(room) = (unsafe { screening::audience() }) else {
            *self = Self::default();
            return String::new();
        };
        if let Some(old) = &self.room {
            if old.generation != room.generation || old.is_host != room.is_host {
                *self = Self::default();
            } else if old.seats != room.seats || old.peers != room.peers || old.host != room.host {
                // A grant belongs to its physical player and logical seat.
                // Do not let a new arrival inherit a departed viewer's remote.
                if room.is_host {
                    self.remotes.retain(|id| {
                        room.seats
                            .iter()
                            .any(|x| x.id == *id && !x.bot && old.seats.contains(x))
                    });
                    self.present
                        .retain(|p| room.peers.contains(p) && old.peers.contains(p));
                    self.dirty = self.active;
                }
            }
        }
        let mut start = None;
        let mut confirm = false;
        for (from, msg) in incoming() {
            if !room.peers.contains(&from) {
                continue;
            }
            match msg {
                Message::Menu {
                    active,
                    film,
                    remotes,
                } if !room.is_host => {
                    if let Some(f) = &film
                        && (f.name.len() > 160
                            || f.map.len() > 180
                            || f.name.chars().chain(f.map.chars()).any(char::is_control))
                    {
                        continue;
                    }
                    if film != self.film || active != self.active {
                        self.checked = None;
                        self.error.clear();
                    }
                    confirm = true;
                    self.active = active;
                    self.film = film;
                    self.remotes = remotes;
                }
                Message::Have { id, found }
                    if room.is_host && self.film.as_ref().is_some_and(|f| f.id == id) =>
                {
                    if found {
                        self.present.insert(from);
                    } else {
                        self.present.remove(&from);
                    }
                }
                Message::Start { run, id }
                    if !room.is_host
                        && self.active
                        && self.checked == Some((id, true))
                        && self.film.as_ref().is_some_and(|f| f.id == id)
                        && run > self.serial =>
                {
                    self.serial = run;
                    start = Some((run, id));
                }
                _ => (),
            }
        }
        if room.is_host {
            if std::mem::take(&mut self.dirty) {
                let message = Message::Menu {
                    active: self.active,
                    film: self.film.clone(),
                    remotes: self.remotes.clone(),
                };
                for &peer in &room.peers {
                    send(peer, &message);
                }
            }
            if std::mem::take(&mut self.launch)
                && self.ready(&room)
                && let Some(f) = &self.film
            {
                self.serial = self.serial.wrapping_add(1);
                start = Some((self.serial, f.id));
            }
        } else if self.active
            && let Some(f) = &self.film
            && (confirm || self.checked.is_none())
        {
            // A viewer can return to the lobby before the host. Re-ack the
            // next menu snapshot even when the chosen recording is unchanged.
            let found = self
                .checked
                .filter(|(id, _)| *id == f.id)
                .map(|(_, ok)| ok)
                .unwrap_or_else(|| library::find_film(&f.id, true).is_some());
            self.checked = Some((f.id, found));
            for &peer in &room.peers {
                send(peer, &Message::Have { id: f.id, found });
            }
        }
        self.room = Some(room.clone());
        if let Some((run, id)) = start {
            let party = Playback::new(&room, run, id, &self.remotes);
            match library::screen(id, party) {
                Ok(level) => {
                    self.error.clear();
                    if room.is_host {
                        for &peer in &room.peers {
                            send(peer, &Message::Start { run, id });
                        }
                    }
                    return level;
                }
                Err(reason) => {
                    eprintln!("Cannot start a replay: {reason}");
                    self.error = reason;
                    if !room.is_host {
                        for &peer in &room.peers {
                            send(peer, &Message::Done { run });
                        }
                    }
                }
            }
        }
        String::new()
    }
}
