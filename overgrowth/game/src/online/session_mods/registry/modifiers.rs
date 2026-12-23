//! Each provider owns one signed rank adjustment per slot and stat. The sum
//! is derived from publications only, never written into a purchased build.
// SPDX-License-Identifier: Apache-2.0
use super::*;

pub(super) const PREFIX: &str = "\0modifiers:";
pub(super) fn key(id: &str) -> String {
    format!("{PREFIX}{id}")
}

// First ten words of the Build record in friendly_progression/checkpoint.rs.
pub(crate) type Ranks = [i32; 10];
pub(crate) const NAMES: [&[u8]; 10] = [
    b"bone_health",
    b"flesh_health",
    b"damage",
    b"speed",
    b"fall_resistance",
    b"throw_distance",
    b"throw_speed",
    b"stealth_passive",
    b"stealth_active",
    b"luck",
];
const LIMIT: i32 = 50;

pub(crate) fn index(stat: &[u8]) -> Option<usize> {
    NAMES.iter().position(|&key| key == stat)
}
fn player(id: &[u8]) -> Option<u32> {
    let n = std::str::from_utf8(id).ok()?.parse::<u32>().ok()?;
    (n != u32::MAX && n.to_string().as_bytes() == id).then_some(n)
}
pub(super) fn valid_rows(rows: &Value) -> bool {
    rows.is_object()
        && rows.entries().all(|(id, row)| {
            player(id).is_some()
                && row.is_object()
                && row.size() > 0
                && row.entries().all(|(name, rank)| {
                    index(name).is_some()
                        && rank
                            .int()
                            .is_some_and(|v| v != 0 && (-LIMIT..=LIMIT).contains(&v))
                })
        })
}

impl Scripts {
    pub(super) fn refresh_modifiers(&mut self) {
        self.1.clear();
        for (name, data) in &self.0 {
            if !name.starts_with(PREFIX) {
                continue;
            }
            let Some(rows) = parse(data) else {
                continue;
            };
            for (id, row) in rows.entries() {
                let Some(slot) = player(id) else {
                    continue;
                };
                let sum = self.1.entry(slot).or_default();
                for (key, value) in row.entries() {
                    if let Some(i) = index(key) {
                        sum[i] += value.int().unwrap_or_default();
                    }
                }
            }
        }
    }
}

pub(crate) fn apply(slot: u32, ranks: &mut Ranks) -> bool {
    let state = scripts();
    let Some(deltas) = state.1.get(&slot) else {
        return false;
    };
    for (rank, &add) in ranks.iter_mut().zip(deltas) {
        if add != 0 {
            *rank = rank.saturating_add(add).clamp(0, LIMIT);
        }
    }
    true
}

pub(crate) fn adjustment(id: &[u8], slot: u32, stat: &[u8]) -> i32 {
    let Ok(id) = std::str::from_utf8(id) else {
        return 0;
    };
    parse(scripts().get(&key(id))).map_or(0, |rows| {
        rows.field(slot.to_string().as_bytes()).field_int(stat)
    })
}

impl Registry {
    pub(in crate::online::session_mods) fn set_modifier(
        &self,
        id: &[u8],
        slot: u32,
        stat: &[u8],
        ranks: i32,
        authority: (bool, bool),
        engine: &mut impl Engine,
    ) -> bool {
        let (hosting, local) = authority;
        if (!hosting && !local)
            || slot == u32::MAX
            || index(stat).is_none()
            || !(-LIMIT..=LIMIT).contains(&ranks)
        {
            return false;
        }
        let Some(p) = self.find(id).filter(|p| p.sends) else {
            return false;
        };
        let name = key(&p.id);
        let id = slot.to_string();
        let slot = id.as_bytes();
        let change = {
            let mut state = scripts();
            let Some(mut rows) = parse(state.get(&name)) else {
                return false;
            };
            if rows.field(slot).field_int(stat) == ranks {
                return true;
            }
            if ranks == 0 {
                let row = rows.member(slot);
                row.remove_key(stat);
                if row.size() == 0 {
                    rows.remove_key(slot);
                }
            } else {
                *rows.member(slot).member(stat) = Value::integer(ranks);
            }
            state.write(&name, writer::encode(&rows, false))
        };
        if change == Change::Published && hosting {
            p.publish(engine);
        }
        change != Change::Rejected
    }
}
