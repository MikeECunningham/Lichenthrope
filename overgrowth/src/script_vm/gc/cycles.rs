//! Incremental cycle detection. Altered from AngelScript 2.32 as_gc.cpp,
//! Copyright (c) 2003–2017 Andreas Jonsson. See ../LICENSE.
//!
//! The original cursor walked a tree keyed by address. That changes the
//! order of user destructors under ASLR. Use registration sequence for
//! every pass, including releasing temporary references after a full scan.
use super::*;
use std::collections::BTreeMap;

#[derive(Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Clear,
    Build(usize),
    Count,
    Roots,
    Mark,
    Verify,
    Break(bool),
}

struct Candidate {
    entry: Entry,
    external: i32,
}

#[derive(Default)]
pub(super) struct Walk {
    phase: Phase,
    candidates: BTreeMap<u64, Candidate>,
    references: BTreeMap<usize, u64>,
    cursor: u64,
    live: Vec<u64>,
}

// One step performs at most one callback group. Advance any empty states
// before returning. No lock or cursor into a container escapes this step.
enum Step {
    Release(Entry),
    Consider(Entry),
    Count(Entry),
    Root(Entry, i32),
    Trace(Entry),
    Check(Entry),
    Unlink(Entry),
    Done(bool),
}

impl Walk {
    pub fn restart(&mut self) {
        // Clear will drop the actual references in the next steps.
        self.phase = Phase::Clear;
        self.live.clear();
        self.cursor = 0;
    }
    fn insert(&mut self, entry: Entry, external: i32) -> bool {
        // A duplicate registration is not a second graph node.
        let std::collections::btree_map::Entry::Vacant(slot) =
            self.references.entry(entry.object.addr())
        else {
            return false;
        };
        slot.insert(entry.order);
        self.candidates
            .insert(entry.order, Candidate { entry, external });
        true
    }
    fn remove(&mut self, sequence: u64) -> Option<Entry> {
        let entry = self.candidates.remove(&sequence)?.entry;
        self.references.remove(&entry.object.addr());
        Some(entry)
    }
    fn next(&mut self) -> Option<&Candidate> {
        let (&sequence, item) = self.candidates.range(self.cursor..).next()?;
        self.cursor = sequence + 1;
        Some(item)
    }
    fn reference(&mut self, address: usize) {
        let Some(&sequence) = self.references.get(&address) else {
            return;
        };
        match self.phase {
            Phase::Count => {
                let item = self.candidates.get_mut(&sequence).unwrap();
                item.external = item.external.saturating_sub(1);
            }
            Phase::Mark => self.live.push(sequence),
            _ => {}
        }
    }

    fn roots(&mut self) {
        self.cursor = 0;
        self.live.clear();
        self.phase = Phase::Roots;
    }

    fn advance(&mut self, old: &[Entry]) -> Step {
        loop {
            match self.phase {
                Phase::Clear => {
                    if let Some((&key, _)) = self.candidates.first_key_value() {
                        return Step::Release(self.remove(key).unwrap());
                    }
                    self.phase = Phase::Build(0);
                }
                Phase::Build(index) => {
                    if let Some(&entry) = old.get(index) {
                        self.phase = Phase::Build(index + 1);
                        return Step::Consider(entry);
                    }
                    self.cursor = 0;
                    self.phase = Phase::Count;
                }
                Phase::Count => {
                    if let Some(item) = self.next() {
                        return Step::Count(item.entry);
                    }
                    self.roots();
                }
                Phase::Roots => {
                    if let Some(item) = self.next() {
                        return Step::Root(item.entry, item.external);
                    }
                    self.phase = Phase::Mark;
                }
                Phase::Mark => {
                    if let Some(sequence) = self.live.pop() {
                        // Each edge consumes one step even if another root
                        // has already reached the same live object.
                        return self.remove(sequence).map_or(Step::Done(true), Step::Trace);
                    }
                    self.cursor = 0;
                    self.phase = Phase::Verify;
                }
                Phase::Verify => {
                    if let Some(item) = self.next() {
                        return Step::Check(item.entry);
                    }
                    self.cursor = 0;
                    self.phase = Phase::Break(false);
                }
                Phase::Break(had_garbage) => {
                    if let Some(item) = self.next() {
                        let entry = item.entry;
                        self.phase = Phase::Break(true);
                        return Step::Unlink(entry);
                    }
                    self.restart();
                    return Step::Done(had_garbage);
                }
            }
        }
    }
}

impl Collector {
    pub(super) fn detect(&self, engine: Ptr) -> bool {
        let step = {
            let mut heap = self.state();
            let Heap { cycles, old, .. } = &mut *heap;
            cycles.advance(&old.entries)
        };
        match step {
            Step::Release(item) => item.call(engine, RELEASE),
            Step::Consider(item) => {
                if let Some(count) = item.count(engine)
                    && count > 1
                    && self.state().cycles.insert(item, count - 1)
                {
                    item.call(engine, ADDREF);
                    item.call(engine, GC_MARK);
                }
            }
            Step::Count(item) => {
                if item.marked(engine) {
                    item.edges(engine);
                }
            }
            Step::Root(item, external) => {
                if !item.marked(engine) || external > 0 {
                    self.state().cycles.live.push(item.order);
                }
            }
            Step::Trace(item) => {
                item.call(engine, RELEASE);
                item.edges(engine);
            }
            Step::Check(item) => {
                // An application touched a candidate between visits.
                // Recompute reachability before breaking any edge.
                if !item.marked(engine) {
                    self.state().cycles.roots();
                }
            }
            Step::Unlink(item) => {
                {
                    let mut heap = self.state();
                    heap.detected = heap.detected.wrapping_add(1);
                }
                item.unlink(engine);
            }
            Step::Done(more) => return more,
        }
        true
    }
}

#[unsafe(export_name = "_ZN19asCGarbageCollector14GCEnumCallbackEPv")]
unsafe extern "C" fn edge(gc: Ptr, target: Ptr) {
    unsafe { Collector::from_owner(gc) }
        .state()
        .cycles
        .reference(target.addr());
}
