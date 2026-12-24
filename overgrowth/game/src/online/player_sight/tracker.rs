// SPDX-License-Identifier: Apache-2.0
// Rust port of Overgrowth Online's Source/Online/player_sight.cpp.

//! Host-owned player sightings and per-peer replication. Actor handles in
//! direct and shared records are local. Published rows use common network IDs.
//! Sorted maps preserve the original std::map/std::set wire order.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{LazyLock, Mutex, MutexGuard};

type Id = i32;
type Rows = BTreeMap<Id, BTreeSet<Id>>;
const SCAN_INTERVAL: f32 = 0.1;
const SCRIPT_GRACE: f32 = 0.36;

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Tracker {
    direct: BTreeMap<(Id, Id), Observation>,
    shared_until: BTreeMap<(Id, Id), f32>,
    seen: Rows,
    peers: BTreeMap<Id, PeerView>,
    next_scan: f32,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct PeerView {
    sent: Rows,
    refresh_at: f32,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct Observation {
    first: f32,
    last: f32,
    confirmed: bool,
    bot: bool,
}

impl Observation {
    fn new(now: f32) -> Self {
        Self {
            first: now,
            last: now,
            confirmed: false,
            bot: false,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Seat {
    pub(super) actor: Id,
    pub(super) peer: Id,
    pub(super) bot: bool,
    pub(super) active: bool,
    pub(super) all: bool,
    pub(super) share: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) struct Pair {
    pub(super) viewer: Id,
    pub(super) target: Id,
}

/// Synchronous read-only lookups into the current scene and lobby.
pub(super) trait World {
    fn common(&self, actor: Id) -> Id;
    fn alive(&self, actor: Id) -> bool;
    fn same_team(&self, a: Id, b: Id) -> bool;
    fn duration_ms(&self, viewer: Id, recognition: bool) -> i32;
    fn multiplier(&self, target: Id, recognition: bool) -> i32;

    fn delay(&self, competitive: bool, viewer: Id, target: Id, recognition: bool) -> f32 {
        if !competitive {
            return if recognition { 1.5 } else { 3.0 };
        }
        let ms = self.duration_ms(viewer, recognition);
        let percent = self.multiplier(target, recognition);
        if ms < 0 || percent < 0 {
            f32::INFINITY
        } else {
            ms as f32 * 0.001 * (percent as f32 * 0.01)
        }
    }
}

fn contains(rows: &Rows, viewer: Id, target: Id) -> bool {
    rows.get(&viewer).is_some_and(|row| row.contains(&target))
}

impl Tracker {
    fn scan_due(&mut self, now: f32) -> bool {
        if now < self.next_scan && self.next_scan - now <= 2.0 * SCAN_INTERVAL {
            return false;
        }
        self.next_scan = now + SCAN_INTERVAL;
        true
    }

    fn forget(&mut self, actor: Id, mapped: Option<Id>) {
        self.direct.retain(|&(v, t), _| v != actor && t != actor);
        self.shared_until
            .retain(|&(v, t), _| v != actor && t != actor);
        // Local IDs can be reused before the old network mapping goes away.
        if let Some(common) = mapped {
            self.seen.remove(&common);
            for row in self.seen.values_mut() {
                row.remove(&common);
            }
        }
    }

    fn observe_bot(
        &mut self,
        world: &impl World,
        now: f32,
        competitive: bool,
        viewer: Id,
        target: Id,
    ) {
        let sight = self
            .direct
            .entry((viewer, target))
            .or_insert_with(|| Observation::new(now));
        if !competitive {
            *sight = Observation {
                first: now,
                last: now,
                confirmed: true,
                bot: true,
            };
            return;
        }
        if sight.last < 0.0
            || now < sight.last
            || (!sight.confirmed && now - sight.last > SCRIPT_GRACE)
        {
            *sight = Observation::new(now);
        }
        sight.last = now;
        sight.bot = true;
        if !sight.confirmed && now >= sight.first + world.delay(true, viewer, target, true) {
            sight.confirmed = true;
        }
    }

    fn scan(
        &mut self,
        world: &impl World,
        now: f32,
        competitive: bool,
        seats: &[Seat],
        reports: &[Pair],
    ) {
        let common = |id| world.common(id);
        let team = |a, b| world.same_team(a, b);
        let viewers: BTreeMap<_, _> = seats
            .iter()
            .filter(|seat| seat.active)
            .map(|seat| (seat.actor, seat))
            .collect();

        // Consult the previous tick's complete view before rebuilding it.
        for &Pair { viewer, target } in reports {
            let sight = self
                .direct
                .entry((viewer, target))
                .or_insert_with(|| Observation::new(now));
            if now < sight.last || sight.last < 0.0 {
                *sight = Observation::new(now);
            }
            sight.last = now;
            sight.bot = false;
            if viewers.get(&viewer).is_some_and(|s| s.all)
                || contains(&self.seen, common(viewer), common(target))
                || now >= sight.first + world.delay(competitive, viewer, target, true)
            {
                sight.confirmed = true;
            }
        }

        // Direct sightings are ordered by (viewer, target). Reuse that
        // viewer's recipients for the rest of its reports in this scan.
        let mut sender = None;
        let mut allies = Vec::new();
        self.seen.clear();
        self.direct.retain(|&(viewer, target), sight| {
            let Some(source) = viewers.get(&viewer) else {
                return false;
            };
            let age = now - sight.last;
            let stale = age > if sight.bot { SCRIPT_GRACE } else { 0.0 };
            if !sight.confirmed {
                return !(age < 0.0 || stale);
            }
            if age < 0.0
                || !world.alive(target)
                || team(viewer, target)
                || (stale && age >= world.delay(competitive, viewer, target, false))
            {
                return false;
            }

            let target_id = common(target);
            self.seen
                .entry(common(viewer))
                .or_default()
                .insert(target_id);
            if source.share && !stale {
                let expiry = sight.last + world.delay(competitive, viewer, target, false);
                if sender != Some(viewer) {
                    sender = Some(viewer);
                    allies.clear();
                    allies.extend(
                        viewers
                            .keys()
                            .copied()
                            .filter(|&id| id != viewer && team(viewer, id)),
                    );
                }
                for &ally in &allies {
                    // An actor can belong to more than one team.
                    if team(ally, target) {
                        continue;
                    }
                    self.seen.entry(common(ally)).or_default().insert(target_id);
                    let until = self.shared_until.entry((ally, target)).or_default();
                    if *until < expiry {
                        *until = expiry;
                    }
                }
            }
            true
        });
        // A recipient keeps its own timestamp even when the sender leaves.
        // Received reports never enter the direct observation table.
        self.shared_until.retain(|&(recipient, target), until| {
            if !viewers.contains_key(&recipient)
                || now >= *until
                || !world.alive(target)
                || team(recipient, target)
            {
                return false;
            }
            self.seen
                .entry(common(recipient))
                .or_default()
                .insert(common(target));
            true
        });
    }

    fn peer_update(
        &mut self,
        world: &impl World,
        seats: &[Seat],
        peer: Id,
        now: f32,
        reverse: bool,
    ) -> Option<Vec<Pair>> {
        let mut view = Rows::new();
        for seat in seats.iter().filter(|s| !s.bot && s.peer == peer) {
            let local = world.common(seat.actor);
            if let Some(own) = self.seen.get(&local) {
                view.insert(local, own.clone());
            }
            if reverse {
                // For remote rows the peer receives only references to its own avatars.
                for other in seats.iter().filter(|other| other.peer != peer) {
                    let remote = world.common(other.actor);
                    if contains(&self.seen, remote, local) {
                        view.entry(remote).or_default().insert(local);
                    }
                }
            }
        }
        let last = self.peers.entry(peer).or_default();
        if last.sent == view && now < last.refresh_at {
            return None;
        }
        last.sent = view;
        last.refresh_at = now + 4.0;
        let mut pairs = Vec::new();
        for (&viewer, targets) in &last.sent {
            pairs.extend(targets.iter().map(|&target| Pair { viewer, target }));
        }
        Some(pairs)
    }

    fn receive(&mut self, pairs: &[Pair]) {
        self.seen.clear();
        for &Pair { viewer, target } in pairs {
            self.seen.entry(viewer).or_default().insert(target);
        }
    }
}

static SIGHT: LazyLock<Mutex<Tracker>> = LazyLock::new(Mutex::default);

fn tracker() -> MutexGuard<'static, Tracker> {
    SIGHT
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Serialize only IDs and game-time deadlines. Never run scene callbacks
/// or enter the transport while a checkpoint owns the tracker.
pub fn with_sight<T>(visit: impl FnOnce(&mut Tracker) -> T) -> T {
    visit(&mut tracker())
}

pub(super) fn reset() {
    *tracker() = Tracker::default();
}
pub(super) fn forget(actor: Id, common: Id, still_mapped: bool) {
    tracker().forget(actor, still_mapped.then_some(common));
}
pub(super) fn due(now: f32) -> bool {
    tracker().scan_due(now)
}
pub(super) fn bot(world: &impl World, now: f32, competitive: bool, viewer: Id, target: Id) {
    tracker().observe_bot(world, now, competitive, viewer, target);
}
pub(super) fn seen(viewer: Id, target: Id) -> bool {
    contains(&tracker().seen, viewer, target)
}
pub(super) fn receive(pairs: &[Pair]) {
    tracker().receive(pairs);
}
pub(super) fn scan(
    world: &impl World,
    now: f32,
    competitive: bool,
    seats: &[Seat],
    reports: &[Pair],
) {
    tracker().scan(world, now, competitive, seats, reports);
}
pub(super) fn publish(
    world: &impl World,
    now: f32,
    reverse: bool,
    seats: &[Seat],
    peers: &[Id],
    mut emit: impl FnMut(usize, &[Pair]),
) {
    for (index, &peer) in peers.iter().enumerate() {
        let update = tracker().peer_update(world, seats, peer, now, reverse);
        if let Some(pairs) = update {
            emit(index, &pairs);
        }
    }
    tracker().peers.retain(|id, _| peers.contains(id));
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestWorld;
    const WORLD: TestWorld = TestWorld;
    impl World for TestWorld {
        fn common(&self, id: Id) -> Id {
            id + 1000
        }
        fn alive(&self, id: Id) -> bool {
            id >= 0
        }
        fn same_team(&self, a: Id, b: Id) -> bool {
            // Actor 3 also belongs to the team of actors 10–19.
            a / 10 == b / 10 || (a == 3 && b / 10 == 1) || (b == 3 && a / 10 == 1)
        }
        fn duration_ms(&self, _: Id, recognition: bool) -> i32 {
            if recognition { 500 } else { 2500 }
        }
        fn multiplier(&self, id: Id, _: bool) -> i32 {
            if id == 99 { -1 } else { 100 }
        }
    }
    const VIEWER: Seat = Seat {
        actor: 1,
        peer: 7,
        bot: false,
        active: true,
        all: false,
        share: true,
    };
    const ALLY: Seat = Seat {
        actor: 2,
        peer: 8,
        ..VIEWER
    };
    const REPORT: Pair = Pair {
        viewer: 1,
        target: 11,
    };

    #[test]
    fn scan_schedule_handles_clock_rewind() {
        let mut tracker = Tracker::default();
        assert!(tracker.scan_due(8.0));
        assert!(!tracker.scan_due(8.01));
        assert!(tracker.scan_due(0.0));
        assert!(tracker.scan_due(0.1));
    }

    #[test]
    fn sharing_changes_with_sender_and_filters_each_target_for_multi_team_allies() {
        let mut tracker = Tracker::default();
        let seats = [1, 2, 3, 11, 12].map(|actor| Seat {
            actor,
            all: true,
            ..VIEWER
        });
        let reports = [
            Pair {
                viewer: 11,
                target: 21,
            },
            Pair {
                viewer: 1,
                target: 20,
            },
            REPORT,
        ];
        tracker.scan(&WORLD, 0.0, true, &seats, &reports);
        assert_eq!(tracker.seen[&1002], BTreeSet::from([1011, 1020]));
        assert_eq!(tracker.seen[&1003], BTreeSet::from([1020, 1021]));
        assert_eq!(tracker.seen[&1012], BTreeSet::from([1021]));
    }

    #[test]
    fn campaign_reports_survive_sender_departure_until_expiry() {
        let mut tracker = Tracker::default();
        let seats = [VIEWER, ALLY];
        tracker.scan(&WORLD, 0.0, false, &seats, &[REPORT]);
        assert!(tracker.seen.is_empty());
        tracker.scan(&WORLD, 1.5, false, &seats, &[REPORT]);
        assert!(contains(&tracker.seen, 1002, 1011));
        tracker.forget(1, Some(1001));
        tracker.scan(&WORLD, 3.0, false, &[ALLY], &[]);
        assert!(contains(&tracker.seen, 1002, 1011));
        assert!(tracker.direct.is_empty());
        tracker.scan(&WORLD, 4.5, false, &[ALLY], &[]);
        assert!(tracker.seen.is_empty());
    }

    #[test]
    fn competitive_and_campaign_bot_reports_follow_distinct_rules() {
        let mut tracker = Tracker::default();
        tracker.observe_bot(&WORLD, 0.0, true, 1, 11);
        tracker.observe_bot(&WORLD, 1.0, true, 1, 11);
        assert!(!tracker.direct[&(1, 11)].confirmed);
        tracker.observe_bot(&WORLD, 1.25, true, 1, 11);
        tracker.observe_bot(&WORLD, 1.5, true, 1, 11);
        assert!(tracker.direct[&(1, 11)].confirmed);
        tracker.observe_bot(&WORLD, 2.0, false, 2, 12);
        assert!(tracker.direct[&(2, 12)].confirmed);
        assert!(WORLD.delay(true, 2, 99, false).is_infinite());
    }

    #[test]
    fn network_id_reuse_keeps_unrelated_client_rows() {
        let mut tracker = Tracker::default();
        let received = Pair {
            viewer: 1001,
            target: 1011,
        };
        tracker.receive(&[received, received]);
        tracker.forget(11, None);
        assert_eq!(tracker.seen[&1001].len(), 1);
        tracker.forget(11, Some(1011));
        assert!(!contains(&tracker.seen, 1001, 1011));
        tracker.receive(&[]);
        assert!(tracker.seen.is_empty());
    }

    #[test]
    fn split_screen_peer_receives_sorted_rows_and_only_its_own_reverse_entries() {
        let mut tracker = Tracker::default();
        let seats = [
            VIEWER,
            Seat { actor: 2, ..VIEWER },
            Seat {
                actor: 11,
                peer: 9,
                ..VIEWER
            },
        ];
        let pairs = [
            Pair {
                viewer: 1001,
                target: 1011,
            },
            Pair {
                viewer: 1002,
                target: 1011,
            },
            Pair {
                viewer: 1011,
                target: 1002,
            },
            Pair {
                viewer: 1011,
                target: 1055,
            },
        ];
        tracker.receive(&pairs);
        assert_eq!(
            tracker.peer_update(&WORLD, &seats, 7, 1.0, true).unwrap(),
            &pairs[..3]
        );
        assert!(tracker.peer_update(&WORLD, &seats, 7, 4.9, true).is_none());
        assert!(tracker.peer_update(&WORLD, &seats, 7, 5.0, true).is_some());
        assert_eq!(
            tracker.peer_update(&WORLD, &seats, 7, 5.1, false).unwrap(),
            &pairs[..2]
        );
    }

    #[test]
    fn seat_and_report_order_cannot_change_recognition_or_wire_rows() {
        let run = |reverse: bool| {
            let mut seats = [VIEWER, ALLY];
            let mut reports = [
                REPORT,
                Pair {
                    viewer: 2,
                    target: 12,
                },
                REPORT,
            ];
            if reverse {
                seats.reverse();
                reports.reverse();
            }
            let mut state = Tracker::default();
            state.scan(&WORLD, 0.0, true, &seats, &reports);
            assert!(state.seen.is_empty());
            state.scan(&WORLD, 0.5, true, &seats, &reports);
            let rows = state.peer_update(&WORLD, &seats, 7, 0.5, true).unwrap();
            assert_eq!(rows.len(), 2);
            state.scan(&WORLD, 3.0, true, &seats, &[]);
            assert!(state.seen.is_empty());
            rows
        };
        assert_eq!(run(false), run(true));
    }
}
