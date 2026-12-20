//! Direct sight reports published at a fixed tick. Own every read. A bot
//! deciding first cannot write the information a later bot receives.
use std::{cell::RefCell, ops::Range};

#[derive(Default)]
pub struct Reports {
    rows: Vec<Report>,
    contacts: Vec<i32>,
    fingerprint: Vec<u8>,
    reads: u64,
    shares: u64,
    plan: bool,
    choices: i32,
    contenders: u64,
}

#[derive(Debug, Default)]
pub(crate) struct Report {
    pub id: i32,
    pub generation: usize,
    pub assignment: i32,
    pub escort: i32,
    pub focus: i32,
    pub age: f32,
    pub(super) seen: Range<usize>,
}

impl Reports {
    pub fn clear(&mut self) {
        self.rows.clear();
        self.contacts.clear();
        self.fingerprint.clear();
        self.reads = 0;
        self.shares = 0;
        self.plan = false;
        self.choices = 0;
        self.contenders = 0;
    }
    pub fn set_focus(&mut self, enabled: bool) {
        self.plan = enabled;
    }
    pub fn focus_activity(&self) -> (i32, u64) {
        (self.choices, self.contenders)
    }
    pub(crate) fn add(&mut self, mut row: Report, ids: impl Iterator<Item = i32>) {
        let start = self.contacts.len();
        if (0.0..0.75).contains(&row.age) {
            self.contacts.extend(ids);
        }
        row.seen = start..self.contacts.len();
        self.rows.push(row);
    }
    /// No VM handles, game objects or global state are touched here.
    pub fn index(&mut self) {
        self.rows.sort_unstable_by_key(|r| r.id);
        // The owner checks these bytes before emitting a heartbeat. Do not
        // include array offsets, allocation identities or diagnostic counters.
        self.fingerprint.clear();
        if self.rows.is_empty() {
            return;
        }
        self.fingerprint.extend_from_slice(b"squad1");
        self.fingerprint
            .extend_from_slice(&(self.rows.len() as u32).to_le_bytes());
        for r in &self.rows {
            for n in [r.id, r.assignment, r.escort, r.focus, r.seen.len() as i32]
                .into_iter()
                .chain(self.contacts[r.seen.clone()].iter().copied())
            {
                self.fingerprint.extend_from_slice(&n.to_le_bytes());
            }
        }
    }

    pub fn checksum_bytes(&self) -> &[u8] {
        &self.fingerprint
    }

    pub fn activity(&self) -> [(i32, u64); 2] {
        [
            (self.rows.len() as i32, self.reads),
            (self.contacts.len() as i32, self.shares),
        ]
    }
    fn find(&self, id: i32, generation: usize) -> Option<(&Report, &[i32])> {
        let at = self.rows.binary_search_by_key(&id, |r| r.id).ok()?;
        let r = &self.rows[at];
        if r.generation != generation {
            return None;
        }
        Some((r, &self.contacts[r.seen.clone()]))
    }
    pub fn during<T>(&mut self, run: impl FnOnce() -> T) -> T {
        ACTIVE.with_borrow_mut(|view| std::mem::swap(view, self));
        let _guard = Published(self);
        run()
    }
}

thread_local! {
    static ACTIVE: RefCell<Reports> = RefCell::new(Reports::default());
}

struct Published<'a>(&'a mut Reports);
impl Drop for Published<'_> {
    fn drop(&mut self) {
        ACTIVE.with_borrow_mut(|view| std::mem::swap(view, self.0));
    }
}

// Keep the original byte fingerprint of the pre-step reports. Only
// the portion available to observers during this scene update changes.
// Contacts are stored in disjoint ranges. Compact each range in place
// so an erased target cannot change the meaning of a neighbour's offset.
pub(super) fn retire(id: i32) {
    ACTIVE.with_borrow_mut(|view| {
        view.rows.retain(|r| r.id != id);
        for r in &mut view.rows {
            if r.focus == id {
                r.focus = -1;
            }
            if r.escort == id {
                r.escort = -1;
            }
            let mut write = r.seen.start;
            for read in r.seen.clone() {
                let target = view.contacts[read];
                if target != id {
                    view.contacts[write] = target;
                    write += 1;
                }
            }
            r.seen.end = write;
        }
    });
}

pub(crate) extern "C" fn planning() -> bool {
    ACTIVE.with_borrow(|r| r.plan)
}

/// Diagnostics are excluded from the fingerprint. The target itself lives
/// in the actor's script and is sampled along with the rest of its intent.
pub(crate) fn considered(won: bool) {
    ACTIVE.with_borrow_mut(|r| {
        r.contenders += 1;
        r.choices += i32::from(won);
    });
}

pub(crate) fn summary(id: i32, generation: usize) -> Option<[i32; 4]> {
    ACTIVE.with_borrow_mut(|view| {
        let (r, contacts) = view.find(id, generation)?;
        let report = [r.assignment, r.escort, r.focus, contacts.len() as i32];
        view.reads += 1;
        Some(report)
    })
}
pub(crate) fn contact(id: i32, generation: usize, index: i32) -> i32 {
    ACTIVE.with_borrow_mut(|view| {
        let result = view
            .find(id, generation)
            .and_then(|(_, contacts)| contacts.get(index as usize))
            .copied();
        view.shares += u64::from(result.is_some());
        result.unwrap_or(-1)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn reports(order: &[i32]) -> Reports {
        let mut result = Reports::default();
        for &id in order {
            result.add(
                Report {
                    id,
                    generation: id as usize + 100,
                    assignment: 7,
                    escort: 19,
                    focus: 3 * id,
                    age: 0.7,
                    ..Default::default()
                },
                [5 * id, 17 * id].into_iter(),
            );
        }
        result.index();
        result
    }
    #[test]
    fn checksums_exclude_addresses_and_change_with_target() {
        let mut a = reports(&[7, 2]);
        let mut b = reports(&[2, 7]);
        b.rows[0].generation = 0x8888;
        b.index();
        assert_eq!(a.checksum_bytes(), b.checksum_bytes());
        a.rows[0].focus = 99;
        a.index();
        assert_ne!(a.checksum_bytes(), b.checksum_bytes());
        a.clear();
        assert!(a.checksum_bytes().is_empty());
    }
    #[test]
    fn scene_order_and_recycled_ids_cannot_mix_squad_targets() {
        for order in [[4, 8, 12], [8, 12, 4], [12, 4, 8]] {
            reports(&order).during(|| {
                assert_eq!(summary(8, 108), Some([7, 19, 24, 2]));
                assert_eq!(contact(12, 112, 0), 60);
                assert_eq!(contact(4, 104, 1), 68);
                assert_eq!(contact(4, 104, 2), -1);
                assert_eq!(contact(4, 104, -1), -1);
                assert_eq!(summary(8, 208), None);
                Reports::default().during(|| assert_eq!(summary(4, 104), None));
                assert_eq!(contact(4, 104, 1), 68);
            });
            assert_eq!(summary(4, 104), None);
        }
    }
    #[test]
    fn stale_reports_keep_orders_but_do_not_refresh_sight() {
        for age in [-1.0, 0.75, 7.0, f32::NAN] {
            let mut rows = Reports::default();
            rows.add(
                Report {
                    age,
                    focus: 9,
                    ..Default::default()
                },
                [25].into_iter(),
            );
            rows.during(|| assert_eq!(summary(0, 0), Some([0, 0, 9, 0])));
        }
    }
}
