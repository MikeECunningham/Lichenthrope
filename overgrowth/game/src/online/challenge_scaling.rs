//! Online/challenge_scaling from Overdone. Modified and translated to Rust.
//! One event is evaluated against the previously committed encounter. The
//! caller owns the string keys and commits only on success, so a duplicate
//! award or an exhausted table cannot leave a partially credited wipe.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0

mod ledger;
use crate::{Ptr, view::tree};
use tree::lookup::{Key, bytes};

pub(super) const LIMIT: usize = 8192;
pub(super) const MAX_KEY: usize = 1024;
pub(super) const CAP: f64 = 1.5;
pub(super) const RELIEF: f64 = 0.25;
const WIN: i32 = 1;
const LOSS: i32 = 2;
const FORCED: i32 = 3;

#[repr(C)]
pub(super) struct Settings {
    pub(super) five_minute_gain: f64,
    pub(super) completion_gain: f64,
    pub(super) win_gain: f64,
    pub(super) wipe_gain: f64,
    pub(super) forced_win_gain: f64,
    pub(super) retry_relief: f64,
    pub(super) time_rate: i32,
    pub(super) round_rate: i32,
    pub(super) performance_mode: i32,
    pub(super) performance_rate: i32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            five_minute_gain: 0.,
            completion_gain: 0.,
            win_gain: 0.,
            wipe_gain: 0.,
            forced_win_gain: 0.,
            retry_relief: 0.,
            time_rate: 0,
            round_rate: 0,
            performance_mode: 0,
            performance_rate: 2,
        }
    }
}

#[repr(C)]
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub(super) struct Encounter {
    pub(super) wipes: u32,
    pub(super) relief: f64,
    pub(super) won: bool,
    pub(super) award: f64,
}
#[repr(C)]
#[derive(Default)]
pub(super) struct Forecast {
    pub(super) pressure: f64,
    pub(super) general: f64,
    pub(super) relief: f64,
    pub(super) next: f64,
    pub(super) award: f64,
    pub(super) per_second: f64,
    pub(super) completion: f64,
    pub(super) wipe: f64,
    pub(super) wipes: u32,
    pub(super) pending: bool,
}
#[repr(C)]
pub(crate) struct Factors {
    vitality: f32,
    damage: f32,
    armor: f32,
    ai: f32,
}

fn rate_multiplier(level: i32) -> f64 {
    match level {
        1..=4 => f64::from(level) * 0.5,
        _ => 0.,
    }
}

fn bounded(p: f64) -> f64 {
    // std::min(cap, NaN) in the original selects cap.
    if p.is_nan() { CAP } else { p.clamp(0., CAP) }
}
pub(super) fn key(len: usize) -> bool {
    (1..=MAX_KEY).contains(&len)
}
impl Settings {
    fn award(&self) -> f64 {
        let gain = match self.performance_mode {
            WIN => self.win_gain,
            FORCED => self.forced_win_gain,
            _ => 0.,
        };
        gain * rate_multiplier(self.performance_rate)
    }
    fn completion(&self) -> f64 {
        self.completion_gain * rate_multiplier(self.round_rate)
    }
}

pub(super) fn preview(
    s: &Settings,
    p: f64,
    id_len: usize,
    count: usize,
    record: Option<&Encounter>,
) -> Forecast {
    let general = if p.is_finite() { bounded(p) } else { 0. };
    let current = record.copied().unwrap_or_default();
    let pressure = if s.performance_mode == FORCED && !current.won {
        (general - current.relief.min(RELIEF)).max(-RELIEF)
    } else {
        general
    };
    let pending = key(id_len) && !current.won && (record.is_some() || count < LIMIT);
    let award = if pending { s.award() } else { 0. };
    let rate = rate_multiplier(s.performance_rate);
    Forecast {
        general,
        pressure,
        relief: general - pressure,
        next: if pending {
            bounded(general + award)
        } else {
            pressure
        },
        award,
        per_second: (s.five_minute_gain / 300.) * rate_multiplier(s.time_rate),
        completion: s.completion(),
        wipe: match s.performance_mode {
            LOSS => s.wipe_gain * rate,
            FORCED => -s.retry_relief * rate,
            _ => 0.,
        },
        wipes: current.wipes,
        pending,
    }
}

fn party_wipe(latched: &mut bool, since: &mut f64, humans: u32, awake: u32, now: f64) -> bool {
    if humans == 0 || awake > humans || !now.is_finite() || now <= 0. {
        return false;
    }
    if awake == humans {
        if *since == 0. {
            *since = now;
        }
        if now - *since >= 350. {
            *latched = false;
        }
        return false;
    }
    *since = 0.;
    if awake != 0 || *latched {
        return false;
    }
    *latched = true;
    true
}

fn advance(s: &Settings, elapsed: &mut f64, p: &mut f64, dt: f64) -> bool {
    let next = *elapsed + dt;
    if !dt.is_finite() || dt <= 0. || !next.is_finite() {
        return false;
    }
    *elapsed = next;
    *p = bounded(*p + dt * (s.five_minute_gain / 300.) * rate_multiplier(s.time_rate));
    true
}

struct Delivery {
    len: usize,
    prior: usize,
    duplicate: bool,
}

impl Delivery {
    unsafe fn check(set: Ptr, id: Ptr) -> Self {
        unsafe {
            Self {
                len: bytes(id).len(),
                prior: tree::size(set) as usize,
                duplicate: Key::Text.pair(set, id).is_some(),
            }
        }
    }

    fn accepted(self) -> bool {
        key(self.len) && self.prior < LIMIT && !self.duplicate
    }
}

fn complete(s: &Settings, p: &mut f64, event: Delivery) -> bool {
    if !event.accepted() {
        return false;
    }
    *p = bounded(*p + s.completion());
    true
}

fn defeat(
    s: &Settings,
    p: &mut f64,
    event: Delivery,
    id_len: usize,
    new_count: usize,
    current: &mut Encounter,
) -> bool {
    if !event.accepted() || id_len > MAX_KEY || (id_len != 0 && new_count > LIMIT) {
        return false;
    }
    let rate = rate_multiplier(s.performance_rate);
    if id_len != 0 {
        current.wipes = current.wipes.wrapping_add(1);
        if s.performance_mode == FORCED && !current.won {
            current.relief = (current.relief + s.retry_relief * rate).min(RELIEF);
        }
    }
    if s.performance_mode == LOSS {
        *p = bounded(*p + s.wipe_gain * rate);
    }
    true
}

fn victory(
    s: &Settings,
    p: &mut f64,
    len: usize,
    new_count: usize,
    current: &mut Encounter,
) -> bool {
    if !key(len) || current.won || new_count > LIMIT {
        return false;
    }
    current.won = true;
    current.relief = 0.;
    current.award = s.award();
    *p = bounded(*p + current.award);
    true
}

pub(super) fn valid_counts(
    time: f64,
    p: f64,
    completions: usize,
    wipes: usize,
    encounters: usize,
) -> bool {
    time.is_finite()
        && time >= 0.
        && (0.0..=CAP).contains(&p)
        && completions.max(wipes).max(encounters) <= LIMIT
}
pub(super) fn valid_event(
    s: &Settings,
    len: usize,
    record: Option<&Encounter>,
    remaining: &mut u64,
) -> bool {
    if !key(len) {
        return false;
    }
    let Some(r) = record else {
        return true;
    };
    let maximum = if s.forced_win_gain < s.win_gain {
        s.win_gain
    } else {
        s.forced_win_gain
    };
    if !r.award.is_finite()
        || r.award < 0.
        || r.award > maximum * rate_multiplier(4) + 1e-9
        || (!r.won && r.award != 0.)
        || !(0.0..=RELIEF).contains(&r.relief)
        || r.relief > f64::from(r.wipes) * s.retry_relief * rate_multiplier(4) + 1e-9
        || ((r.won || r.wipes == 0) && r.relief != 0.)
        || u64::from(r.wipes) > *remaining
    {
        return false;
    }
    *remaining -= u64::from(r.wipes);
    true
}

// Snapshot storage is also read by the original lobby/save SDK. Borrow only
// its two scalar fields and the individual tree records, never a whole tree
// across an insertion. The companion ABI unit verifies these offsets.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub(super) struct Run {
    pub(super) elapsed: f64,
    pub(super) pressure: f64,
}

#[repr(C)]
struct WipeTracker {
    latched: bool,
    since: f64,
}

const COMPLETIONS: usize = 16;
const WIPES: usize = 64;
const ENCOUNTERS: usize = 112;
const RECORD: usize = 32;
const _: () = {
    assert!(size_of::<Settings>() == 64);
    assert!(size_of::<Encounter>() == 32);
    assert!(size_of::<Forecast>() == 72);
    assert!(size_of::<Factors>() == 16);
    assert!(size_of::<Run>() == COMPLETIONS);
    assert!(size_of::<WipeTracker>() == 16);
};

unsafe fn entry(tree: Ptr, id: Ptr) -> Option<Encounter> {
    unsafe {
        Key::Text
            .pair(tree, id)
            .map(|pair| pair.add(RECORD).cast::<Encounter>().read())
    }
}

pub(super) unsafe fn won(snapshot: Ptr, name: Ptr) -> bool {
    unsafe { entry(snapshot.add(ENCOUNTERS), name).is_some_and(|record| record.won) }
}

/// The caller has validated the entire payload, including its ID tables.
/// No lobby or script callbacks run during replacement.
pub(super) unsafe fn replace(
    snapshot: Ptr,
    run: Run,
    completions: &std::collections::BTreeSet<&[u8]>,
    wipes: &std::collections::BTreeSet<&[u8]>,
    encounters: &std::collections::BTreeMap<&[u8], Encounter>,
) {
    unsafe {
        ledger::clear(snapshot);
        snapshot.cast::<Run>().write(run);
        for (set, names) in [(COMPLETIONS, completions), (WIPES, wipes)] {
            for name in names {
                crate::calls::with_text(name, |id| ledger::insert(snapshot.add(set), id));
            }
        }
        for (name, record) in encounters {
            crate::calls::with_text(name, |id| {
                ledger::store(snapshot.add(ENCOUNTERS), id, *record)
            });
        }
    }
}

pub(super) unsafe fn lookup(snapshot: Ptr, name: &[u8]) -> Option<Encounter> {
    unsafe {
        Key::text_pair(snapshot.add(ENCOUNTERS), name)
            .map(|row| row.add(RECORD).cast::<Encounter>().read())
    }
}

// ChallengeScaling::WipeTracker::Observe
pub(crate) unsafe extern "C" fn wipe_tracker_observe(
    this: Ptr,
    humans: u32,
    awake: u32,
    ms: f64,
) -> bool {
    let tracker = unsafe { &mut *this.cast::<WipeTracker>() };
    party_wipe(&mut tracker.latched, &mut tracker.since, humans, awake, ms)
}

// ChallengeScaling::State::Advance
pub(crate) unsafe extern "C" fn state_advance(this: Ptr, seconds: f64, s: Ptr) -> bool {
    unsafe {
        let run = &mut *this.cast::<Run>();
        advance(&*s.cast(), &mut run.elapsed, &mut run.pressure, seconds)
    }
}

// ChallengeScaling::State::Completion
pub(crate) unsafe extern "C" fn state_completion(this: Ptr, key_value: Ptr, s: Ptr) -> bool {
    unsafe {
        let set = this.add(COMPLETIONS);
        let mut pressure = (*this.cast::<Run>()).pressure;
        if !complete(&*s.cast(), &mut pressure, Delivery::check(set, key_value)) {
            return false;
        }
        ledger::insert(set, key_value);
        (*this.cast::<Run>()).pressure = pressure;
        true
    }
}

// ChallengeScaling::State::Wipe
pub(crate) unsafe extern "C" fn state_wipe(this: Ptr, key_value: Ptr, id: Ptr, s: Ptr) -> bool {
    unsafe {
        let set = this.add(WIPES);
        let table = this.add(ENCOUNTERS);
        let previous = entry(table, id);
        let mut next = previous.unwrap_or_default();
        let mut pressure = (*this.cast::<Run>()).pressure;
        let id_len = bytes(id).len();
        if !defeat(
            &*s.cast(),
            &mut pressure,
            Delivery::check(set, key_value),
            id_len,
            tree::size(table) as usize + usize::from(previous.is_none()),
            &mut next,
        ) {
            return false;
        }
        if id_len != 0 {
            ledger::store(table, id, next);
        }
        ledger::insert(set, key_value);
        (*this.cast::<Run>()).pressure = pressure;
        true
    }
}

// ChallengeScaling::State::Win
pub(crate) unsafe extern "C" fn state_win(this: Ptr, id: Ptr, s: Ptr) -> bool {
    unsafe {
        let table = this.add(ENCOUNTERS);
        let previous = entry(table, id);
        let mut next = previous.unwrap_or_default();
        let mut pressure = (*this.cast::<Run>()).pressure;
        if !victory(
            &*s.cast(),
            &mut pressure,
            bytes(id).len(),
            tree::size(table) as usize + usize::from(previous.is_none()),
            &mut next,
        ) {
            return false;
        }
        ledger::store(table, id, next);
        (*this.cast::<Run>()).pressure = pressure;
        true
    }
}

// ChallengeScaling::State::Clear
pub(crate) unsafe extern "C" fn state_clear(this: Ptr) {
    unsafe { ledger::clear(this) }
}

pub(super) unsafe fn init_empty(progress: Ptr) {
    unsafe {
        progress.cast::<Run>().write(Run::default());
        for offset in [COMPLETIONS, WIPES, ENCOUNTERS] {
            crate::view::owners::tree(progress.add(offset));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings() -> Settings {
        Settings {
            performance_rate: 3,
            performance_mode: FORCED,
            retry_relief: 0.025,
            forced_win_gain: 0.08,
            ..Settings::default()
        }
    }
    #[test]
    fn cap_retries_then_restore_difficulty_on_win() {
        let mut r = Encounter::default();
        let mut p = 0.125;
        let s = settings();
        for prior in 0..10 {
            assert!(defeat(
                &s,
                &mut p,
                Delivery {
                    len: 2,
                    prior,
                    duplicate: false
                },
                4,
                1,
                &mut r
            ));
        }
        let forecast = preview(&s, p, 4, 1, Some(&r));
        assert_eq!(forecast.pressure, -0.125);
        assert_eq!(forecast.wipes, 10);
        assert!(victory(&s, &mut p, 4, 1, &mut r));
        assert_eq!(p, forecast.next);
        let won = r;
        assert!(!victory(&s, &mut p, 4, 1, &mut r));
        assert_eq!(won, r);
        assert_eq!(p, forecast.next);
        assert!(!preview(&s, p, 4, 1, Some(&r)).pending);
    }
    #[test]
    fn rejected_events_do_not_modify_the_run() {
        let s = settings();
        let mut p = 0.5;
        let mut e = Encounter::default();
        for (len, prior, dup, id, count) in [
            (0, 0, false, 2, 1),
            (1, LIMIT, false, 2, 1),
            (1, 0, true, 2, 1),
            (1, 0, false, 1025, 1),
            (1, 0, false, 2, LIMIT + 1),
        ] {
            assert!(!defeat(
                &s,
                &mut p,
                Delivery {
                    len,
                    prior,
                    duplicate: dup
                },
                id,
                count,
                &mut e
            ));
        }
        assert_eq!(p, 0.5);
        assert_eq!(e, Encounter::default());
    }
    #[test]
    fn save_validation_balances_distinct_wipes_against_records() {
        let s = settings();
        let mut budget = 3;
        let mut e = Encounter {
            wipes: 2,
            relief: 0.1,
            ..Encounter::default()
        };
        assert!(valid_event(&s, 2, Some(&e), &mut budget));
        assert_eq!(budget, 1);
        assert!(!valid_event(&s, 2, Some(&e), &mut budget));
        e.wipes = 1;
        assert!(!valid_event(&s, 2, Some(&e), &mut budget));
        e.relief = 0.025;
        assert!(valid_event(&s, 2, Some(&e), &mut budget));
        assert_eq!(budget, 0);
        assert!(!valid_counts(0., f64::NAN, 0, 0, 0));
    }
    #[test]
    fn rearm_requires_the_whole_party() {
        let (mut latched, mut since) = (false, 0.);
        let mut tick = |n, ms| party_wipe(&mut latched, &mut since, 3, n, ms);
        assert!(tick(0, 10.));
        assert!(!tick(3, 20.));
        assert!(!tick(1, 800.));
        assert!(!tick(0, 900.));
        assert!(!tick(3, 1000.));
        assert!(!tick(3, 1350.));
        assert!(tick(0, 1360.));
    }
}
