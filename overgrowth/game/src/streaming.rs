// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
//! Send scheduling and remote action timing from Source/Online/online.cpp
//! and network_scheduling.h. The engine supplies a read-only snapshot of
//! the scene and lends each peer's send cursor until the next lookup.

use super::{movement::Vec3, snapshot::Morph};

const MAX_RATE: f64 = 30.0;
const CAPTURE_MS: f64 = 1000.0 / MAX_RATE;
const SNAPSHOT_BUDGET: f64 = 150_000.0;
const HEARTBEAT_MS: f64 = 1000.0;
const SLACK_MS: f64 = 8.0;
const PACKET_BYTES: usize = 1000;
const HIT_LIFETIME: u32 = 1500;
const MAX_EXTRAPOLATE: u32 = 100;

pub(crate) fn capture_due(now: f64, next: &mut f64) -> bool {
    if now < *next {
        return false;
    }
    *next = (*next + CAPTURE_MS).max(now - CAPTURE_MS);
    true
}

/// Compact changed morphs in place. The refresh flag is separate because
/// even an empty set of morphs forces a full capture every 30 samples.
pub(crate) fn morph_changes(
    count: &mut i32,
    morphs: &mut [Morph],
    sent: &mut [[i32; 2]],
) -> (usize, bool) {
    assert_eq!(morphs.len(), sent.len());
    let refresh = *count % 30 == 0;
    *count = count.wrapping_add(1);
    let mut kept = 0;
    for (i, previous) in sent.iter_mut().enumerate() {
        let m = morphs[i];
        let step = [m.display, m.modifier].map(|weight| (weight * 50.0).round() as i32);
        if refresh || *previous != step {
            *previous = step;
            morphs[kept] = m;
            kept += 1;
        }
    }
    (kept, refresh)
}

#[derive(Default, Clone, Copy)]
#[repr(C)]
pub struct Record {
    pub(crate) id: i32,
    pub(crate) source_ms: u32,
    pub(crate) hash: u64,
    pub(crate) full: usize,
    pub(crate) lite: usize,
    pub(crate) position: Vec3,
    pub(crate) owner: u32,
    pub(crate) version: i32,
    pub(crate) target: i32,
    pub(crate) attacker: i32,
    pub(crate) player: bool,
    // Scheduling hint only. Never serialized on the wire.
    pub(crate) urgent: bool,
}

#[derive(Default, Clone, Copy)]
#[repr(C)]
pub struct View {
    pub(crate) position: Vec3,
    pub(crate) eye: Vec3,
    pub(crate) direction: Vec3,
    pub(crate) avatar: i32,
    pub(crate) target: i32,
    pub(crate) attacker: i32,
    pub(crate) camera: bool,
    pub(crate) tracked: bool,
}

#[derive(Default)]
#[repr(C)]
pub struct Cursor {
    pub(crate) source_ms: u32,
    pub(crate) hash: u64,
    pub(crate) sent_ms: f64,
    pub(crate) version: i32,
    pub(crate) repeats: i32,
    pub(crate) vitals_ms: f64,
}

#[derive(Default, Debug, PartialEq, Clone, Copy)]
#[repr(C)]
pub struct Delivery {
    pub(crate) id: i32,
    pub(crate) lite: bool,
    pub(crate) flush_first: bool,
}

#[derive(Debug, PartialEq)]
struct Demand {
    desired: f64,
    minimum: f64,
    bytes: f64,
    critical: bool,
}

impl Demand {
    fn new(priority: f64, bytes: usize, critical: bool) -> Self {
        let desired = MAX_RATE * priority;
        Self {
            desired,
            minimum: desired.min(if critical { 20.0 } else { 1.0 }),
            bytes: bytes as f64,
            critical,
        }
    }
}

impl Record {
    fn demand(&self, host: bool, views: &[View], humans: &[i32]) -> Demand {
        let bytes = if self.lite == 0 { self.full } else { self.lite };
        if !host || views.is_empty() {
            return Demand::new(1.0, bytes, !host);
        }
        let mut critical = false;
        let mut nearest = 1e30f32;
        let mut priority = 0.0f64;
        // A split-screen peer gets the best rate among all its cameras.
        for view in views {
            let delta = self.position - view.position;
            let distance = delta.dot(delta).sqrt();
            nearest = nearest.min(distance);
            let engaged = self.target == view.avatar
                || self.attacker == view.avatar
                || (view.tracked && (view.target == self.id || view.attacker == self.id));
            if engaged {
                return Demand::new(1.0, bytes, true);
            }
            critical |= distance < 12.0 && humans.contains(&self.id);
            let mut weight = if distance < 5.0 {
                1.0
            } else if distance < 12.0 {
                0.6
            } else if distance < 25.0 {
                0.35
            } else if distance < 50.0 {
                0.2
            } else {
                0.08
            };
            let sight = self.position - view.eye;
            let visible = !view.camera
                || sight.dot(sight) < 144.0
                || sight.normalized().dot(view.direction) > 0.0;
            if !visible {
                weight *= 0.5;
            }
            priority = priority.max(weight);
        }
        if self.player || humans.contains(&self.target) || humans.contains(&self.attacker) {
            priority = priority.max(if nearest < 25.0 { 1.0 } else { 0.5 });
        }
        Demand::new(priority, bytes, critical)
    }

    /// A changed health/slot record goes out three times, even if the
    /// connection loses a packet. Unchanged poses still respect heartbeat.
    fn schedule(
        &self,
        cursor: &mut Cursor,
        now: f64,
        rate: f64,
        bundle: &mut usize,
    ) -> Option<Delivery> {
        let elapsed = now - cursor.sent_ms;
        if self.source_ms == cursor.source_ms
            || (!self.urgent && elapsed < 1000.0 / rate.min(MAX_RATE) - SLACK_MS)
            || (self.hash == cursor.hash && elapsed < HEARTBEAT_MS)
        {
            return None;
        }
        let mut lite = self.lite != 0;
        if lite {
            if cursor.version != self.version {
                cursor.version = self.version;
                cursor.repeats = 3;
            }
            if self.urgent || cursor.repeats > 0 || now - cursor.vitals_ms > HEARTBEAT_MS {
                lite = false;
                cursor.repeats = (cursor.repeats - 1).max(0);
                cursor.vitals_ms = now;
            }
        }
        cursor.source_ms = self.source_ms;
        cursor.sent_ms = now;
        cursor.hash = self.hash;
        let size = if lite { self.lite } else { self.full };
        let flush_first = *bundle > 0 && *bundle + size > PACKET_BYTES;
        *bundle = if flush_first { size } else { *bundle + size };
        Some(Delivery {
            id: self.id,
            lite,
            flush_first,
        })
    }
}

/// Reserve combat bandwidth before dividing routine and excess demand.
#[derive(Default)]
struct Budget {
    critical: f64,
    routine: f64,
    extra: f64,
}

impl Budget {
    fn allocate(demands: &[(&Record, Demand)], budget: f64) -> Self {
        let mut cost = Self::default();
        for (_, demand) in demands {
            let bytes = demand.minimum * demand.bytes;
            if demand.critical {
                cost.critical += bytes;
            } else {
                cost.routine += bytes;
            }
            cost.extra += (demand.desired - demand.minimum) * demand.bytes;
        }
        let remaining = (budget - cost.critical).max(0.0);
        let scale = |funds: f64, required: f64, empty: f64| {
            if required > 0.0 {
                (funds / required).clamp(0., 1.)
            } else {
                empty
            }
        };
        Self {
            critical: scale(budget, cost.critical, 1.0),
            routine: scale(remaining, cost.routine, 1.0),
            extra: scale(remaining - cost.routine, cost.extra, 0.0),
        }
    }

    fn rate(&self, d: &Demand) -> f64 {
        let floor = if d.critical {
            self.critical
        } else {
            self.routine
        };
        d.minimum * floor + (d.desired - d.minimum) * self.extra
    }
}

/// Shared, immutable inputs for all connections in one pass. The actor
/// map uses a hash table. Sort once before computing any floating-point
/// reductions or packet boundaries.
pub(crate) struct Batch {
    records: Vec<Record>,
    humans: Vec<i32>,
    budget: f64,
    host: bool,
}

pub(crate) trait Cursors {
    fn get(&mut self, peer: u8, id: i32) -> &mut Cursor;
}

impl Cursor {
    pub(crate) fn fresh() -> Self {
        Self {
            sent_ms: -1e9,
            version: -1,
            vitals_ms: -1e9,
            ..Self::default()
        }
    }
}

impl Batch {
    pub(crate) fn new(
        mut records: Vec<Record>,
        humans: Vec<i32>,
        receivers: usize,
        host: bool,
    ) -> Self {
        records.sort_unstable_by_key(|record| record.id);
        Self {
            records,
            humans,
            budget: SNAPSHOT_BUDGET / receivers.max(1) as f64,
            host,
        }
    }

    pub(crate) fn plan(
        &self,
        peer: u8,
        views: &[View],
        now: f64,
        cursors: &mut impl Cursors,
        out: &mut Vec<Delivery>,
    ) {
        let demands: Vec<_> = self
            .records
            .iter()
            .filter(|record| record.owner != u32::from(peer) && record.full != 0)
            .map(|record| (record, record.demand(self.host, views, &self.humans)))
            .collect();
        let budget = Budget::allocate(&demands, self.budget);
        let mut bytes = 0;
        out.clear();
        for (record, demand) in demands {
            let rate = budget.rate(&demand);
            if rate <= 0. {
                continue;
            }
            let cursor = cursors.get(peer, record.id);
            if let Some(delivery) = record.schedule(cursor, now, rate, &mut bytes) {
                out.push(delivery);
            }
        }
    }
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_item_due(
    transform: &[f32; 16],
    previous: Option<&[f32; 16]>,
    elapsed: f64,
) -> bool {
    elapsed >= HEARTBEAT_MS
        || previous.is_none_or(|old| {
            transform
                .iter()
                .zip(old)
                .any(|(a, b)| (*a - *b).abs() > 0.0005)
        })
}

// An owner's clock is independent of our wall clock. A hit may arrive
// before the pose is visible locally. Hold it briefly, then query the
// immutable owner history rather than the smoothed position on screen.
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_hit_wait(proxy: bool, source: u32, rendered: f64) -> f64 {
    let delta = source as f64 - rendered;
    if proxy && source != 0 && delta > 1.0 {
        delta.min(250.)
    } else {
        0.
    }
}

fn finite(p: Vec3) -> bool {
    p.0.is_finite() && p.1.is_finite() && p.2.is_finite()
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_hit_validate(
    direction: &Vec3,
    position: &Vec3,
    damage: &mut f32,
    knockback: &mut f32,
) -> bool {
    if !finite(*direction) || !finite(*position) || !damage.is_finite() || !knockback.is_finite() {
        return false;
    }
    *damage = damage.clamp(0., 4.);
    *knockback = knockback.clamp(0., 4.);
    true
}

#[derive(Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Impact {
    Miss,
    Reach,
    BlockOnly,
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_hit_resolve(
    attacker: &Vec3,
    target: &Vec3,
    range: f32,
    blocked: bool,
    source: u32,
    oldest: u32,
    newest: u32,
) -> Impact {
    if source != 0
        && (oldest.saturating_sub(source) > MAX_EXTRAPOLATE
            || newest.saturating_sub(source) > HIT_LIFETIME)
    {
        return Impact::Miss;
    }
    let delta = *attacker - *target;
    let distance = delta.dot(delta).sqrt();
    if distance <= 5.5 {
        if range <= 0. || distance <= range + 0.75 {
            return Impact::Reach;
        }
        // A block already predicted may be resolved at full melee reach.
        // The diagnostics still count it as an out-of-range request.
        if blocked {
            return Impact::BlockOnly;
        }
    }
    Impact::Miss
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_hit_answer(pending: u32, echoed: u32, now: u32) -> bool {
    (echoed == 0 || echoed == pending) && now.wrapping_sub(pending) <= HIT_LIFETIME
}

/// A legacy drag has no named holder. Long leases on an awake target
/// also require the awareness and orientation checks used by a rear grab.
#[derive(Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Grab {
    Denied,
    Allowed,
    CheckSight,
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_remote_grab(
    delta: &Vec3,
    rear: bool,
    seconds: f32,
    standing: bool,
    species: i32,
) -> Grab {
    let squared = delta.dot(*delta);
    if !finite(*delta) || squared > 25. {
        return Grab::Denied;
    }
    if !rear && (seconds <= 5. || !standing) {
        return Grab::Allowed;
    }
    if !standing || squared > 9. || delta.1.abs() > 0.75 || matches!(species, 1 | 2) {
        return Grab::Denied;
    }
    Grab::CheckSight
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_handoff_due(
    settled_ms: &mut f64,
    now: f64,
    held_ms: f64,
    max_ms: f64,
    present: bool,
    free: bool,
    state: i32,
    knocked_out: i32,
    velocity: &Vec3,
) -> bool {
    if !present || held_ms > max_ms {
        return true;
    }
    // aschar.as: 0 is normal movement, 4 is a ragdoll. Wait a full second
    // with no tether after the grace period before returning authority.
    let settled =
        state == 0 || knocked_out != 0 || (state == 4 && velocity.dot(*velocity).sqrt() < 1.5);
    if held_ms < 600.0 || !free || !settled {
        *settled_ms = -1.0;
    } else if *settled_ms < 0.0 {
        *settled_ms = now;
    } else {
        return now - *settled_ms > 1000.0;
    }
    false
}

#[doc(hidden)]
pub use tests::CHECKS;
mod tests {
    crate::diagnostics::suite!(
        "Network scheduling",
        network_layout,
        capture_does_not_build_a_backlog_and_item_stream_has_a_heartbeat,
        impact_sends_a_full_frame_early_then_resumes_throttling,
        delta_morphs_keep_original_indices_until_forced_refresh,
        one_connection_respects_both_cameras_and_either_side_of_a_fight,
        overload_protects_critical_minimum_before_routine_and_detail,
        retries_changed_vitals_three_times_and_thins_unchanged_poses,
        delivery_order_is_stable_across_map_layouts_and_excludes_self,
        remote_hits_follow_owner_time_and_expire_at_original_limits,
        remote_grab_and_release_obey_pose_and_settle_windows,
    );
    use super::*;

    fn sender() -> Cursor {
        Cursor::fresh()
    }

    fn record(id: i32) -> Record {
        Record {
            id,
            source_ms: 1,
            full: 500,
            lite: 450,
            target: -1,
            attacker: -1,
            ..Record::default()
        }
    }

    #[cfg_attr(test, test)]
    fn network_layout() {
        assert_eq!(size_of::<Morph>(), 12);
        assert_eq!(size_of::<Record>(), 64);
        assert_eq!(std::mem::offset_of!(Record, urgent), 61);
        assert_eq!(size_of::<View>(), 52);
        assert_eq!(size_of::<Cursor>(), 40);
        assert_eq!(size_of::<Delivery>(), 8);
    }

    #[cfg_attr(test, test)]
    fn capture_does_not_build_a_backlog_and_item_stream_has_a_heartbeat() {
        let mut next = 0.0;
        assert!(capture_due(0., &mut next));
        assert!(!capture_due(33., &mut next));
        assert!(capture_due(5000., &mut next));
        assert_eq!(next, 5000.0 - CAPTURE_MS);
        let mut transform = [0.; 16];
        let old = transform;
        assert!(lich_item_due(&transform, None, 0.));
        assert!(lich_item_due(&transform, Some(&old), 1000.));
        transform[15] = 0.0005;
        assert!(!lich_item_due(&transform, Some(&old), 999.));
        transform[15] = 0.00051;
        assert!(lich_item_due(&transform, Some(&old), 10.));
    }

    #[cfg_attr(test, test)]
    fn impact_sends_a_full_frame_early_then_resumes_throttling() {
        let mut next = 0;
        let mut cursor = sender();
        let mut r = record(17);
        r.hash = 100;
        assert!(r.schedule(&mut cursor, 100., 30., &mut next).is_some());
        r.source_ms += 1;
        r.hash += 1;
        r.version += 1;
        assert!(r.schedule(&mut cursor, 108., 30., &mut next).is_none());
        r.urgent = true;
        assert!(!r.schedule(&mut cursor, 108., 30., &mut next).unwrap().lite);
        assert!(r.schedule(&mut cursor, 109., 30., &mut next).is_none());
        r.urgent = false;
        r.source_ms += 1;
        r.hash += 1;
        assert!(r.schedule(&mut cursor, 130., 30., &mut next).is_none());
        assert!(r.schedule(&mut cursor, 141., 30., &mut next).is_some());
    }

    #[cfg_attr(test, test)]
    fn delta_morphs_keep_original_indices_until_forced_refresh() {
        let mut sent = [[i32::MIN; 2]; 3];
        let mut count = 0;
        let mut send = |changed: f32| {
            let mut m = [0, 1, 2].map(|index| Morph {
                index,
                display: 0.,
                modifier: if index == 2 { changed } else { 0. },
            });
            let (kept, fresh) = morph_changes(&mut count, &mut m, &mut sent);
            (kept, fresh, m[0].index)
        };
        assert_eq!(send(0.), (3, true, 0));
        assert_eq!(send(0.009), (0, false, 0));
        assert_eq!(send(-0.01), (1, false, 2));
        for _ in 3..30 {
            assert_eq!(send(-0.01), (0, false, 0));
        }
        assert_eq!(send(-0.01), (3, true, 0));
    }

    #[cfg_attr(test, test)]
    fn one_connection_respects_both_cameras_and_either_side_of_a_fight() {
        let mut subject = record(12);
        subject.position = Vec3(0., 0., -60.);
        let mut views = [1, 2].map(|avatar| View {
            avatar,
            camera: true,
            direction: Vec3(0., 0., 1.),
            ..View::default()
        });
        assert_eq!(
            subject.demand(true, &views, &[]),
            Demand::new(0.04, 450, false)
        );
        views[1].position = Vec3(0., 0., -58.);
        views[1].eye = views[1].position;
        assert_eq!(
            subject.demand(true, &views, &[12]),
            Demand::new(1., 450, true)
        );
        views[1].position = Vec3::ZERO;
        views[1].tracked = true;
        views[1].attacker = 12;
        assert_eq!(
            subject.demand(true, &views, &[]),
            Demand::new(1., 450, true)
        );
        views[1].attacker = -1;
        subject.target = 1;
        assert_eq!(
            subject.demand(true, &views, &[]),
            Demand::new(1., 450, true)
        );
        subject.target = 20;
        assert_eq!(
            subject.demand(true, &views, &[20]),
            Demand::new(0.5, 450, false)
        );
        assert_eq!(subject.demand(false, &[], &[]), Demand::new(1., 450, true));
        assert_eq!(subject.demand(true, &[], &[]), Demand::new(1., 450, false));
    }

    #[cfg_attr(test, test)]
    fn overload_protects_critical_minimum_before_routine_and_detail() {
        let r = Record::default();
        let demands = [
            (&r, Demand::new(1., 100, true)),
            (&r, Demand::new(0.5, 100, false)),
        ];
        for (budget, expected) in [
            (0., [0., 0.]),
            (1000., [10., 0.]),
            (2000., [20., 0.]),
            (2050., [20., 0.5]),
            (2100., [20., 1.]),
            (3300., [25., 8.]),
            (5000., [30., 15.]),
        ] {
            let b = Budget::allocate(&demands, budget);
            assert_eq!([b.rate(&demands[0].1), b.rate(&demands[1].1)], expected);
        }
    }

    #[cfg_attr(test, test)]
    fn retries_changed_vitals_three_times_and_thins_unchanged_poses() {
        let mut r = record(1);
        let mut cursor = sender();
        let mut bytes = 0;
        for (step, expected_lite) in [false, false, false, true, false, false, false, true]
            .into_iter()
            .enumerate()
        {
            r.source_ms = 1 + step as u32 * 50;
            r.hash = step as u64;
            r.version = (step / 4) as i32;
            let now = r.source_ms as f64;
            let delivery = r.schedule(&mut cursor, now, 30., &mut bytes).unwrap();
            assert_eq!(delivery.lite, expected_lite);
            assert!(
                r.schedule(&mut cursor, now + 1001., 30., &mut bytes)
                    .is_none()
            );
            r.source_ms += 1;
            assert!(
                r.schedule(&mut cursor, now + 999., 30., &mut bytes)
                    .is_none()
            );
        }
        let later = cursor.sent_ms + 1000.0;
        assert!(
            !r.schedule(&mut cursor, later, 30., &mut bytes)
                .unwrap()
                .lite
        );
    }

    #[cfg_attr(test, test)]
    fn delivery_order_is_stable_across_map_layouts_and_excludes_self() {
        struct Local([Cursor; 4]);
        impl Cursors for Local {
            fn get(&mut self, peer: u8, id: i32) -> &mut Cursor {
                assert_eq!(peer, 1);
                &mut self.0[id as usize]
            }
        }
        let mut records = [record(3), record(2), record(1), record(0)];
        records[1].owner = 1;
        for _ in 0..4 {
            let mut cursors = Local(std::array::from_fn(|_| sender()));
            let batch = Batch::new(records.to_vec(), vec![], 1, true);
            let mut out = Vec::new();
            batch.plan(1, &[], 33., &mut cursors, &mut out);
            assert_eq!(out.iter().map(|v| v.id).collect::<Vec<_>>(), [0, 1, 3]);
            assert_eq!(
                out.iter().map(|v| v.flush_first).collect::<Vec<_>>(),
                [false, false, true]
            );
            assert_eq!(cursors.0[2].source_ms, 0);
            batch.plan(1, &[], 66., &mut cursors, &mut out);
            assert!(out.is_empty());
            records.rotate_left(1);
        }
    }

    #[cfg_attr(test, test)]
    fn remote_hits_follow_owner_time_and_expire_at_original_limits() {
        assert_eq!(lich_hit_wait(true, 1000, 999.), 0.);
        assert_eq!(lich_hit_wait(true, 1000, 995.), 5.);
        assert_eq!(lich_hit_wait(true, 1000, 50.), 250.);
        assert_eq!(lich_hit_wait(false, 1000, 50.), 0.);
        let mut damage = -1.;
        let mut knockback = 5.;
        assert!(lich_hit_validate(
            &Vec3::ZERO,
            &Vec3::UP,
            &mut damage,
            &mut knockback
        ));
        assert_eq!((damage, knockback), (0., 4.));
        damage = f32::NAN;
        assert!(!lich_hit_validate(
            &Vec3::ZERO,
            &Vec3::UP,
            &mut damage,
            &mut knockback
        ));
        let check = |d, blocked, oldest, newest| {
            lich_hit_resolve(
                &Vec3::ZERO,
                &Vec3(d, 0., 0.),
                2.,
                blocked,
                500,
                oldest,
                newest,
            )
        };
        assert_eq!(check(2.75, false, 600, 2000), Impact::Reach);
        assert_eq!(check(2.75, false, 601, 2000), Impact::Miss);
        assert_eq!(check(2.75, false, 600, 2001), Impact::Miss);
        assert_eq!(check(2.76, false, 600, 2000), Impact::Miss);
        assert_eq!(check(5.5, true, 600, 2000), Impact::BlockOnly);
        assert_eq!(check(5.51, true, 600, 2000), Impact::Miss);
        assert!(lich_hit_answer(1000, 1000, 2500));
        assert!(!lich_hit_answer(1000, 1000, 2501));
        assert!(!lich_hit_answer(1000, 999, 1000));
        assert!(lich_hit_answer(u32::MAX, 0, 100));
    }

    #[cfg_attr(test, test)]
    fn remote_grab_and_release_obey_pose_and_settle_windows() {
        let delta = Vec3(2., 0.75, 0.);
        assert_eq!(lich_remote_grab(&delta, false, 5., true, 1), Grab::Allowed);
        assert_eq!(lich_remote_grab(&delta, true, 5., true, 1), Grab::Denied);
        assert_eq!(
            lich_remote_grab(&delta, false, 10., true, 0),
            Grab::CheckSight
        );
        assert_eq!(lich_remote_grab(&Vec3::UP, true, 1., true, 0), Grab::Denied);
        let mut settled = -1.;
        let mut due = |t, free, speed| {
            lich_handoff_due(
                &mut settled,
                t,
                t,
                5000.,
                true,
                free,
                4,
                0,
                &Vec3(speed, 0., 0.),
            )
        };
        assert!(!due(600., true, 1.4));
        assert!(!due(1500., true, 1.5));
        assert!(!due(1601., true, 0.));
        assert!(!due(2601., true, 0.));
        assert!(due(2602., true, 0.));
        assert!(!due(5000., false, 0.));
        assert!(due(5001., false, 0.));
    }
}

#[doc(hidden)]
pub use crate::online::stream_values::CHECKS as RECORD_CHECKS;
