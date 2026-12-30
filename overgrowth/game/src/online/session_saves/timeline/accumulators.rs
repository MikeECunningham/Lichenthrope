//! Deterministic script services, scoped to the current level. Only the
//! thread running the fixed simulation can submit work. The entire tick,
//! including script destructors, reads the same committed snapshot.
#![forbid(unsafe_code)]
use crate::text::ScriptText;
use bevy_platform::collections::HashMap;
use serde::{Deserialize, Serialize};
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};

const KEY_LIMIT: usize = 96;
const SLOT_LIMIT: usize = 4096;

fn valid(key: &str) -> bool {
    (1..=KEY_LIMIT).contains(&key.len())
        && key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-./:".contains(&b))
}

fn draw(seed: u32, tick: u64, key: &str, actor: u32, lane: u32) -> u32 {
    // Encoding v1 uses fixed-width little-endian words and a terminal key.
    // Nothing here consumes the ordered rand() stream or a sibling's draw.
    let digest = blake3::Hasher::new()
        .update(b"Lichenthrope script draw v1\0")
        .update(&seed.to_le_bytes())
        .update(&tick.to_le_bytes())
        .update(&actor.to_le_bytes())
        .update(&lane.to_le_bytes())
        .update(key.as_bytes())
        .finalize();
    u32::from_le_bytes(digest.as_bytes()[..4].try_into().unwrap())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Balance {
    initial: i64,
    value: i64,
}

#[derive(Default)]
struct Delta {
    initial: Option<i64>,
    sum: i128,
}

#[derive(Default)]
struct Ledger {
    clock: Option<(u32, u64)>,
    // The committed table is both the archive and witness order. Only
    // the working set can be unordered. Each key is reduced independently
    // and validated before any change is published.
    values: BTreeMap<Rc<str>, Balance>,
    // Reuse both the table storage and the names of registered accounts.
    pending: HashMap<Rc<str>, Delta>,
    fault: Option<&'static str>,
}

impl Ledger {
    fn start(&mut self, seed: u32, tick: u64) {
        self.pending.clear();
        self.fault = None;
        self.clock = Some((seed, tick));
    }

    fn submit(&mut self, key: &str, initial: Option<i64>, amount: i64) -> bool {
        if self.clock.is_none() || !valid(key) || self.fault.is_some() {
            return false;
        }
        let existing = self.values.get_key_value(key);
        if let (Some((_, slot)), Some(start)) = (existing, initial) {
            if slot.initial != start {
                return false;
            }
            if amount == 0 {
                return true;
            }
        }
        let delta = if let Some(entry) = self.pending.get_mut(key) {
            entry
        } else {
            if self.pending.len() >= SLOT_LIMIT {
                self.fault = Some("too many script accumulators");
                return false;
            }
            let name = existing.map_or_else(|| Rc::from(key), |(name, _)| Rc::clone(name));
            self.pending.entry(name).or_default()
        };
        if let Some(start) = initial {
            if delta.initial.is_some_and(|i| i != start) {
                // First-writer-wins would make the result schedule dependent.
                self.fault = Some("conflicting script accumulator declarations");
                return false;
            }
            delta.initial = Some(start);
        }
        let Some(sum) = delta.sum.checked_add(i128::from(amount)) else {
            self.fault = Some("script accumulator overflow");
            return false;
        };
        delta.sum = sum;
        true
    }

    fn finish(&mut self) -> Result<(), &'static str> {
        self.clock = None;
        if let Some(why) = self.fault.take() {
            self.pending.clear();
            return Err(why);
        }
        if self.values.len() + self.pending.len() > SLOT_LIMIT
            && self.values.len()
                + self
                    .pending
                    .keys()
                    .filter(|k| !self.values.contains_key(*k))
                    .count()
                > SLOT_LIMIT
        {
            self.pending.clear();
            return Err("too many script accumulators");
        }
        for (key, change) in self.pending.drain() {
            let initial = change.initial.unwrap_or(0);
            let slot = self.values.entry(key).or_insert(Balance {
                initial,
                value: initial,
            });
            // Clamp once after cancellation, including values crossing zero.
            slot.value = i128::from(slot.value)
                .saturating_add(change.sum)
                .clamp(i64::MIN as i128, i64::MAX as i128) as i64;
        }
        Ok(())
    }

    fn witness(&self, bytes: &mut Vec<u8>) {
        // Unused services contribute no bytes to existing recording formats.
        if self.values.is_empty() {
            return;
        }
        bytes.extend_from_slice(b"Lichenthrope accumulators v1\0");
        bytes.extend_from_slice(&(self.values.len() as u32).to_le_bytes());
        for (key, slot) in &self.values {
            bytes.push(key.len() as u8);
            bytes.extend_from_slice(key.as_bytes());
            bytes.extend_from_slice(&slot.initial.to_le_bytes());
            bytes.extend_from_slice(&slot.value.to_le_bytes());
        }
    }
}

thread_local! { static MODS: RefCell<Ledger> = RefCell::default(); }

pub fn reset() {
    MODS.replace(Ledger::default());
}
pub fn begin(seed: u32, tick: u64) {
    MODS.with_borrow_mut(|ledger| ledger.start(seed, tick));
}
pub fn commit() -> Result<(), &'static str> {
    MODS.with_borrow_mut(Ledger::finish)
}
pub fn witness(bytes: &mut Vec<u8>) {
    MODS.with_borrow(|ledger| ledger.witness(bytes));
}

pub fn checkpoint(
    loading: bool,
    visit: impl FnOnce(&mut BTreeMap<Rc<str>, Balance>) -> Result<(), &'static str>,
) -> Result<(), &'static str> {
    MODS.with_borrow_mut(|ledger| {
        if loading {
            let mut values: BTreeMap<Rc<str>, Balance> = BTreeMap::new();
            visit(&mut values)?;
            if values.len() > SLOT_LIMIT || values.keys().any(|k| !valid(k)) {
                return Err("invalid script accumulator table");
            }
            *ledger = Ledger {
                values,
                ..Default::default()
            };
        } else {
            visit(&mut ledger.values)?;
        }
        Ok(())
    })
}

fn name(s: &ScriptText) -> &str {
    let b = s.bytes();
    if b.len() > KEY_LIMIT {
        return "";
    }
    std::str::from_utf8(b).unwrap_or("")
}

pub(crate) extern "C" fn lich_in_tick() -> bool {
    MODS.with_borrow(|m| m.clock.is_some())
}
pub(crate) extern "C" fn lich_tick() -> u64 {
    MODS.with_borrow(|m| m.clock.map_or(0, |(_, tick)| tick))
}
pub(crate) extern "C" fn lich_keyed_random(input: &ScriptText, actor: u32, lane: u32) -> u32 {
    let key = name(input);
    if !valid(key) {
        return 0;
    }
    MODS.with_borrow(|m| {
        m.clock
            .map_or(0, |(seed, tick)| draw(seed, tick, key, actor, lane))
    })
}
pub(crate) extern "C" fn lich_register_accumulator(input: &ScriptText, initial: i64) -> bool {
    MODS.with_borrow_mut(|m| m.submit(name(input), Some(initial), 0))
}
pub(crate) extern "C" fn lich_accumulate(input: &ScriptText, amount: i64) -> bool {
    MODS.with_borrow_mut(|m| m.submit(name(input), None, amount))
}
pub(crate) extern "C" fn lich_accumulator(input: &ScriptText) -> i64 {
    MODS.with_borrow(|m| m.values.get(name(input)).map_or(0, |v| v.value))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn random_draws_are_addressable_and_ignore_unrelated_work() {
        let sample = draw(255, 72, "my.mod/action", 12, 5);
        for other in [
            draw(257, 72, "my.mod/action", 12, 5),
            draw(255, 73, "my.mod/action", 12, 5),
            draw(255, 72, "my.mod/actions", 12, 5),
            draw(255, 72, "my.mod/action", 11, 5),
            draw(255, 72, "my.mod/action", 12, 4),
        ] {
            assert_ne!(sample, other);
        }
        assert_eq!(sample, draw(255, 72, "my.mod/action", 12, 5));
    }
    #[test]
    fn signed_totals_are_atomic_and_sorted_across_order_and_saturation() {
        let reduce = |rev: bool| {
            let mut m = Ledger::default();
            assert!(!m.submit("mod/energy", None, 19));
            m.start(1, 1);
            let mut entries = [
                ("mod/energy", Some(91), 0),
                ("mod/energy", None, i64::MAX),
                ("mod/energy", None, i64::MAX),
                ("mod/energy", None, -i64::MAX),
                ("mod/energy", None, i64::MIN),
                ("other", None, 9),
            ];
            if rev {
                entries.reverse()
            }
            for (k, i, v) in entries {
                assert!(m.submit(k, i, v));
                assert!(m.values.is_empty());
            }
            m.finish().unwrap();
            assert_eq!(m.values["mod/energy"].value, 90);
            m.start(1, 2);
            assert!(m.submit("mod/energy", Some(91), 0));
            assert!(m.submit("other", None, i64::MAX));
            assert_eq!(m.values["other"].value, 9);
            m.finish().unwrap();
            assert_eq!(m.values["other"].value, i64::MAX);
            assert_eq!(m.values["mod/energy"].value, 90);
            let mut bytes = Vec::new();
            m.witness(&mut bytes);
            bytes
        };
        assert_eq!(reduce(false), reduce(true));
    }
    #[test]
    fn conflicting_declarations_never_publish_partial_results() {
        let mut m = Ledger::default();
        m.start(1, 1);
        assert!(!m.submit("invalid key", None, 3));
        assert!(m.submit("mod/early", None, 5));
        assert!(m.submit("mod/delta", Some(2), 0));
        assert!(!m.submit("mod/delta", Some(-1), 0));
        assert!(m.finish().is_err());
        assert!(m.values.is_empty());
    }

    #[test]
    fn established_keys_reuse_storage_and_an_aborted_tick_is_invisible() {
        let mut m = Ledger::default();
        m.start(1, 1);
        assert!(m.submit("stamina", Some(10), 0));
        m.finish().unwrap();
        let name = m.values.first_key_value().unwrap().0.clone();
        let capacity = m.pending.capacity();
        m.start(1, 2);
        assert!(m.submit("stamina", None, 19));
        assert!(Rc::ptr_eq(
            m.pending.get_key_value("stamina").unwrap().0,
            &name
        ));
        assert!(m.submit("conflict", Some(7), 0));
        assert!(!m.submit("conflict", Some(4), 0));
        assert!(m.finish().is_err());
        assert_eq!(m.values["stamina"].value, 10);
        assert!(!m.values.contains_key("conflict"));
        m.start(1, 2);
        assert!(m.submit("stamina", None, -2));
        m.finish().unwrap();
        assert_eq!(m.values["stamina"].value, 8);
        assert_eq!(m.pending.capacity(), capacity);
    }

    #[test]
    fn checkpoint_retains_the_string_key_format_and_refuses_invalid_state() {
        reset();
        begin(12, 1);
        MODS.with_borrow_mut(|m| assert!(m.submit("test/1", Some(10), -7)));
        commit().unwrap();
        let bytes = rmp_serde::to_vec(&BTreeMap::from([("test/1", (10_i64, 3_i64))])).unwrap();
        checkpoint(true, |values| {
            *values = rmp_serde::from_slice(&bytes).unwrap();
            Ok(())
        })
        .unwrap();
        assert!(
            checkpoint(true, |values| {
                values.insert(
                    Rc::from("bad key"),
                    Balance {
                        initial: 1,
                        value: 1,
                    },
                );
                Ok(())
            })
            .is_err()
        );
        checkpoint(false, |values| {
            assert_eq!(rmp_serde::to_vec(values).unwrap(), bytes);
            Ok(())
        })
        .unwrap();
        reset();
    }
}
