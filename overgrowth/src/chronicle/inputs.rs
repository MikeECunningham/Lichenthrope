//! Controller state after binding resolution. Count and depth_count have
//! different thresholds. Deltas preserve both, including analog excursions
//! which never cross the pressed threshold and rebindings mid-hold.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
#[repr(C)]
#[derive(Debug, Copy, Clone, Default, Deserialize, Serialize, Eq, PartialEq)]
pub(super) struct State {
    pub count: i32,
    pub deep: i32,
    pub bits: u32,
}
#[derive(Debug, Clone, Deserialize, Serialize, Eq, PartialEq, PartialOrd, Ord)]
pub(super) struct Action(pub u32, pub Vec<u8>);
#[derive(Debug, Clone, Deserialize, Serialize, Eq, PartialEq)]
pub(super) struct Change(pub Action, pub State);

pub(super) type Keys = BTreeMap<Action, State>;

pub(super) fn predict(keys: &mut Keys) {
    keys.retain(|a, _| !super::orders::reserved(&a.1));
    for state in keys.values_mut() {
        if state.count > 0 {
            state.count = state.count.saturating_add(1)
        }
        if state.deep > 0 {
            state.deep = state.deep.saturating_add(1)
        }
    }
}

pub(super) fn difference(actual: &Keys, predicted: &Keys) -> Vec<Change> {
    let mut changes = vec![];
    for (key, &state) in actual {
        if predicted.get(key) != Some(&state) {
            changes.push(Change(key.clone(), state));
        }
    }
    for key in predicted.keys() {
        if !actual.contains_key(key) {
            changes.push(Change(key.clone(), State::default()))
        }
    }
    changes
}

const MAX_ACTIVE: usize = 4096;

/// Advance one recorded tick. The prediction (including forgetting one-shot
/// orders) and both sides of a replacement are one transaction.
pub(super) fn patch(keys: &mut Keys, changes: Vec<Change>) -> Result<(), String> {
    merge(keys, &mut Vec::new(), changes)
}

/// Leave both the previous state and the queued local row intact on failure.
pub(super) fn merge(
    keys: &mut Keys,
    local: &mut Vec<Change>,
    remote: Vec<Change>,
) -> Result<(), String> {
    let row = local.iter().chain(&remote);
    for Change(action, value) in row.clone() {
        let state = *value;
        if (super::orders::reserved(&action.1) && !super::orders::valid(action.0, &action.1, state))
            || action.0 >= 64
            || action.1.is_empty()
            || action.1.len() > 4096
            || !f32::from_bits(state.bits).is_finite()
            || state.count < 0
            || state.deep < 0
            || state.count == i32::MAX
            || state.deep == i32::MAX
        {
            return Err("Invalid recorded action".into());
        }
    }
    // The common case needs no scratch map. Near capacity count the final
    // set, since a tape writes new presses before it writes releases.
    if keys.len() + local.len() + remote.len() > MAX_ACTIVE {
        let mut active: std::collections::BTreeSet<_> = keys
            .keys()
            .filter(|a| !super::orders::reserved(&a.1))
            .collect();
        for Change(a, state) in row {
            if *state == State::default() {
                active.remove(a);
            } else {
                active.insert(a);
            }
        }
        if active.len() > MAX_ACTIVE {
            return Err("Too many actions in one tick".into());
        }
    }
    predict(keys);
    for Change(action, state) in local.drain(..).chain(remote) {
        if state == State::default() {
            keys.remove(&action);
        } else {
            keys.insert(action, state);
        }
    }
    Ok(())
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Binding {
    pub tick: u64,
    pub steps: u32,
    #[serde(default)]
    pub player: u32,
    pub key: String,
    #[serde(default = "full")]
    pub depth: f32,
}
fn full() -> f32 {
    1.0
}
impl Binding {
    pub fn valid(&self) -> bool {
        self.player < 64
            && !self.key.is_empty()
            && !self.key.contains('\0')
            && self.key.len() <= 4096
            && self.steps > 0
            && self.steps < (i32::MAX as u32)
            && self.depth.is_finite()
            && self.tick.checked_add(self.steps.into()).is_some()
    }
    pub fn apply(&self, now: u64, input: &mut Keys) {
        let Some(age) = now
            .checked_sub(self.tick)
            .filter(|&t| t < u64::from(self.steps))
        else {
            return;
        };
        let count = age as i32 + 1;
        input.insert(
            Action(self.player, self.key.as_bytes().to_vec()),
            State {
                count,
                deep: if self.depth >= 0.5 { count } else { 0 },
                bits: self.depth.to_bits(),
            },
        );
    }
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub(super) enum Hold {
    Button(Binding),
    Order(super::orders::Gesture),
    Event(super::events::Gesture),
    Team(super::events::TeamGesture),
}
impl Hold {
    pub fn valid(&self) -> bool {
        match self {
            Self::Button(v) => v.valid(),
            Self::Order(v) => v.valid(),
            Self::Event(v) => v.valid(),
            Self::Team(v) => v.valid(),
        }
    }
    pub fn apply(&self, tick: u64, keys: &mut Keys) {
        match self {
            Self::Button(v) => v.apply(tick, keys),
            Self::Order(v) => v.apply(tick, keys),
            Self::Event(v) => v.apply(tick, keys),
            Self::Team(v) => v.apply(tick, keys),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejected_row_neither_advances_the_clock_nor_consumes_local_input() {
        let button = |n| Action(0, format!("k{n}").into_bytes());
        let pressed = super::super::orders::PULSE;
        let mut keys = Keys::from([(button(0), pressed)]);
        let mut local = vec![Change(button(1), pressed)];
        let prior = (keys.clone(), local.clone());
        let mut bad = pressed;
        bad.bits = f32::INFINITY.to_bits();
        assert!(merge(&mut keys, &mut local, vec![Change(button(2), bad)]).is_err());
        assert_eq!((keys.clone(), local.clone()), prior);
        merge(&mut keys, &mut local, vec![]).unwrap();
        assert!(local.is_empty());
        assert_eq!(keys[&button(0)].count, 2);
        assert_eq!(keys[&button(1)].count, 1);
    }

    #[test]
    fn capacity_is_measured_after_simultaneous_presses_and_releases() {
        let key = |n| Action(0, format!("k{n}").into_bytes());
        let pressed = super::super::orders::PULSE;
        let mut keys: Keys = (0..MAX_ACTIVE).map(|i| (key(i), pressed)).collect();
        let new = Change(key(MAX_ACTIVE), pressed);
        assert!(patch(&mut keys, vec![new.clone()]).is_err());
        assert!(!keys.contains_key(&new.0));
        assert_eq!(keys[&key(0)], pressed);
        patch(
            &mut keys,
            vec![new.clone(), Change(key(0), State::default())],
        )
        .unwrap();
        assert_eq!(keys.len(), MAX_ACTIVE);
        assert_eq!(keys[&new.0], pressed);
    }

    #[test]
    fn sparse_tape_round_trips_multiple_players_releases_and_pressure() {
        let mut previous = Keys::new();
        let mut replay = Keys::new();
        let spans:Vec<Hold>=serde_json::from_str(r#"[{"tick":4,"steps":700,"key":"jump"},{"player":1,"tick":5,"steps":500,"key":"up","depth":0.13}]"#).unwrap();
        let mut written = 0;
        for tick in 0..800 {
            let mut keys = Keys::new();
            for hold in &spans {
                hold.apply(tick, &mut keys)
            }
            predict(&mut previous);
            let delta = difference(&keys, &previous);
            written += delta.len();
            patch(&mut replay, delta).unwrap();
            assert_eq!(keys, replay);
            previous = keys;
        }
        assert_eq!(written, 4);
    }
}
