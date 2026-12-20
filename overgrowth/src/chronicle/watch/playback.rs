//! Host-authoritative transport. A clock carries a position and speed,
//! never input devices or the simulated world. The host arbitrates commands
//! in short windows, using its own stream separate from the match RNG.
use super::*;
use crate::chronicle::viewer::Viewer;
use lichenthrope_game::random::mix_seed;
use std::time::{Duration, Instant};

const WINDOW: Duration = Duration::from_millis(34);
const CLOCK: Duration = Duration::from_secs(1);

#[derive(Default)]
struct Arbitration {
    commands: BTreeMap<u32, Vec<Control>>,
    since: Option<Instant>,
    epoch: u64,
}

impl Arbitration {
    fn queue(&mut self, seat: u32, key: Control, now: Instant) {
        self.since.get_or_insert(now);
        let list = self.commands.entry(seat).or_default();
        if list.len() < 8 {
            list.push(key);
        }
    }
    fn resolve(&mut self, seed: u32, now: Instant, delay: Duration) -> Option<(u32, Vec<Control>)> {
        if now.duration_since(self.since?) < delay {
            return None;
        }
        let seat = *self
            .commands
            .keys()
            .min_by_key(|&&s| (mix_seed(seed, s as usize, self.epoch), s))?;
        self.since = None;
        self.epoch = self.epoch.wrapping_add(1);
        let mut pending = std::mem::take(&mut self.commands);
        Some((seat, pending.remove(&seat)?))
    }
}

pub(in crate::chronicle) struct Playback {
    run: u64,
    seed: u32,
    host: bool,
    controller: BTreeMap<u32, u8>,
    leader: usize,
    local: BTreeMap<usize, u32>,
    peers: BTreeSet<u8>,
    waiting: BTreeSet<u8>,
    pending: Arbitration,
    multi: bool,
    started: bool,
    last: Option<Instant>,
    first: Option<Instant>,
}

fn permitted(key: Control) -> bool {
    use Control::*;
    matches!(
        key,
        Pause | Shift(-600 | -1 | 1 | 600) | Seek(_) | Change(-1 | 1) | Restart | End
    )
}

impl Playback {
    pub(super) fn new(room: &Audience, run: u64, id: [u8; 32], grants: &BTreeSet<u32>) -> Self {
        let mut controller = BTreeMap::new();
        let mut local = BTreeMap::new();
        let mut humans = 0;
        for s in room.seats.iter().filter(|s| !s.bot) {
            humans += 1;
            if s.id == room.host || grants.contains(&s.id) {
                controller.insert(s.id, s.peer);
                if s.peer == room.local_peer {
                    local.insert(s.local as usize, s.id);
                }
            }
        }
        let peers: BTreeSet<_> = room.peers.iter().copied().collect();
        Self {
            host: room.is_host,
            // Leaving affects every viewer on this machine. A remote only
            // grants transport control, never the right to dismiss the room.
            leader: room
                .seats
                .iter()
                .find(|s| {
                    !s.bot
                        && s.peer == room.local_peer
                        && s.id
                            == if room.is_host {
                                room.host
                            } else {
                                room.local_leader
                            }
                })
                .map_or(0, |s| s.local as usize),
            controller,
            local,
            waiting: peers.clone(),
            started: peers.is_empty(),
            multi: humans > 1 || !peers.is_empty(),
            peers,
            pending: Default::default(),
            run,
            seed: u32::from_le_bytes(id[..4].try_into().unwrap()) ^ 0x52504c59,
            last: None,
            first: None,
        }
    }

    pub(in crate::chronicle) fn shared(&self) -> bool {
        self.multi
    }
    pub(in crate::chronicle) fn blocked(&self) -> bool {
        !self.started
    }
    pub(in crate::chronicle) fn can_leave(&self) -> bool {
        self.leader == lichenthrope_game::spectator::local()
    }
    pub(in crate::chronicle) fn has_remote(&self) -> bool {
        self.local
            .contains_key(&lichenthrope_game::spectator::local())
    }
    pub(in crate::chronicle) fn limit_steps(&self, steps: i32, tick: u64, end: u64) -> i32 {
        // The host owns the end edge. A faster viewer holds the final
        // display frame instead of leaving while the host is seeking.
        if !self.host {
            steps.min(end.saturating_sub(tick + 1).min(i32::MAX as u64) as i32)
        } else {
            steps
        }
    }
    fn broadcast(&self, packet: Message) {
        for &peer in &self.peers {
            send(peer, &packet);
        }
    }
    pub(in crate::chronicle) fn close(&self) {
        self.broadcast(Message::Done { run: self.run });
    }
    pub(in crate::chronicle) fn request(&mut self, key: Control) -> bool {
        if !permitted(key) {
            return false;
        }
        let Some(&seat) = self.local.get(&lichenthrope_game::spectator::local()) else {
            return false;
        };
        if self.host {
            self.pending.queue(seat, key, Instant::now());
        } else {
            self.broadcast(Message::Request {
                run: self.run,
                seat,
                key,
            });
        }
        true
    }

    fn accept(
        &mut self,
        from: u8,
        msg: Message,
        now: Instant,
        v: &mut Viewer,
        tick: u64,
        end: u64,
    ) {
        if !self.peers.contains(&from) {
            return;
        }
        match msg {
            Message::Ready { run } if run == self.run && self.host => {
                self.waiting.remove(&from);
            }
            Message::Done { run } if run == self.run => {
                if self.host {
                    self.waiting.remove(&from);
                    self.peers.remove(&from);
                    self.controller.retain(|_, p| *p != from);
                    self.pending
                        .commands
                        .retain(|id, _| self.controller.contains_key(id));
                    if self.pending.commands.is_empty() {
                        self.pending.since = None;
                    }
                } else {
                    v.leaving = true;
                }
            }
            Message::Request { run, seat, key }
                if run == self.run
                    && self.host
                    && self.controller.get(&seat) == Some(&from)
                    && permitted(key) =>
            {
                self.pending.queue(seat, key, now);
            }
            Message::Clock {
                run,
                tick: at,
                paused,
                rate,
                seek,
            } if run == self.run
                && !self.host
                && usize::from(rate) < super::super::viewer::RATES.len()
                && at < end =>
            {
                self.last = Some(now);
                self.started = true;
                v.rate = usize::from(rate);
                v.paused = paused;
                // A drag or pause is exact. Ordinary heartbeats tolerate
                // network and scheduling jitter at the selected speed.
                let tolerance = (super::super::viewer::RATES[v.rate] as u64 * 5).max(8);
                if at != tick && (paused || seek || tick.abs_diff(at) > tolerance) {
                    v.destination = Some(at.max(1));
                    v.phase = 0.;
                }
            }
            _ => (),
        }
    }

    pub(in crate::chronicle) fn poll(&mut self, v: &mut Viewer, tick: u64, end: u64) {
        if !self.multi {
            return;
        }
        let now = Instant::now();
        if self.first.is_none() {
            self.first = Some(now);
            if !self.host {
                self.broadcast(Message::Ready { run: self.run });
            }
        }
        // The real lobby's disconnect queue cannot dispose actors in a
        // running recording. Remove its viewers from this run immediately.
        for peer in unsafe { screening::lost_viewers() } {
            self.accept(peer, Message::Done { run: self.run }, now, v, tick, end);
        }
        for (from, msg) in incoming() {
            self.accept(from, msg, now, v, tick, end);
        }
        if v.leaving {
            return;
        }
        if !self.host {
            let timeout = if self.started {
                Duration::from_secs(30)
            } else {
                Duration::from_secs(120)
            };
            if now.duration_since(self.last.or(self.first).unwrap()) > timeout {
                eprintln!("Replay host did not respond. Returning to lobby.");
                v.leaving = true;
            }
            return;
        }
        if !self.started {
            if !self.waiting.is_empty() {
                if now.duration_since(self.first.unwrap()) > Duration::from_secs(110) {
                    eprintln!("Viewer did not finish loading. Returning to lobby.");
                    v.leaving = true;
                }
                return;
            }
            self.started = true;
        }
        let delay = if self.controller.len() > 1 {
            WINDOW
        } else {
            Duration::ZERO
        };
        let mut changed = false;
        if let Some((seat, keys)) = self.pending.resolve(self.seed, now, delay) {
            for key in keys {
                v.use_control(key, tick, end);
                changed = true;
                eprintln!(
                    "Replay remote {seat} {key:?} at {tick}, paused {}",
                    v.paused
                );
            }
        }
        if changed || self.last.is_none_or(|t| now.duration_since(t) >= CLOCK) {
            self.last = Some(now);
            self.broadcast(Message::Clock {
                run: self.run,
                tick: v.destination.unwrap_or(tick).min(end - 1),
                paused: v.paused,
                rate: v.rate as u8,
                seek: v.destination.is_some(),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Control::*;
    use screening::Seat;
    #[test]
    fn simultaneous_inputs_have_one_stable_winner_independent_of_arrival_order() {
        let t = Instant::now();
        let mut winners = BTreeSet::new();
        for seed in 0..60 {
            let run = |order: [u32; 3]| {
                let mut p = Arbitration::default();
                for id in order {
                    p.queue(id, Pause, t);
                    p.queue(id, Change(-1), t);
                }
                assert!(p.resolve(seed, t, WINDOW).is_none());
                let (id, keys) = p.resolve(seed, t + WINDOW, WINDOW).unwrap();
                assert_eq!(keys, vec![Pause, Change(-1)]);
                assert!(p.resolve(seed, t + WINDOW, WINDOW).is_none());
                id
            };
            let winner = run([44, 9, 10]);
            winners.insert(winner);
            assert_eq!(run([10, 44, 9]), winner);
        }
        assert_eq!(winners.len(), 3);
    }
    #[test]
    fn only_current_show_and_granted_seat_on_the_sending_connection_may_control_transport() {
        let room = Audience {
            generation: 1,
            host: 255,
            local_leader: 255,
            is_host: true,
            local_peer: 255,
            peers: vec![1, 2],
            seats: vec![
                Seat {
                    id: 255,
                    peer: 255,
                    local: 0,
                    bot: false,
                },
                Seat {
                    id: 1,
                    peer: 1,
                    local: 0,
                    bot: false,
                },
                Seat {
                    id: 8,
                    peer: 1,
                    local: 1,
                    bot: false,
                },
                Seat {
                    id: 7,
                    peer: 2,
                    local: 0,
                    bot: true,
                },
            ],
        };
        let mut s = Playback::new(&room, 3, [8; 32], &BTreeSet::from([7, 8]));
        let now = Instant::now();
        let mut v = Viewer::default();
        for (from, run, seat, key) in [
            (2, 3, 8, Pause),
            (1, 3, 255, Pause),
            (1, 3, 1, Pause),
            (2, 3, 7, Pause),
            (1, 1, 8, Pause),
            (1, 3, 8, Leave),
            (1, 3, 8, Change(i32::MAX)),
            (1, 3, 8, Takeover),
        ] {
            s.accept(
                from,
                Message::Request { run, seat, key },
                now,
                &mut v,
                40,
                400,
            );
        }
        assert!(s.pending.commands.is_empty());
        s.accept(
            1,
            Message::Request {
                run: 3,
                seat: 8,
                key: Pause,
            },
            now,
            &mut v,
            40,
            400,
        );
        assert_eq!(s.pending.commands.get(&8), Some(&vec![Pause]));
        s.accept(1, Message::Done { run: 3 }, now, &mut v, 40, 400);
        assert!(!s.waiting.contains(&1));
        assert!(s.pending.commands.is_empty());
        s.accept(
            1,
            Message::Request {
                run: 3,
                seat: 8,
                key: Pause,
            },
            now,
            &mut v,
            40,
            400,
        );
        assert!(s.pending.commands.is_empty());
    }
}
