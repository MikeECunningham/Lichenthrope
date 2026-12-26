// SPDX-License-Identifier: Apache-2.0
//! A landscape contains tens of thousands of static plants. Keep the exact
//! ID-ordered checksum stream in the observation that owns it. Only the
//! scene thread reads objects. Cross-thread notifications contain no pointers.
use super::*;
use std::{collections::HashMap, ops::Range, sync::OnceLock};

#[derive(Default)]
struct Journal {
    generation: u64,
    changes: Vec<usize>,
    // Observation and checkpoint capture run on independent schedules.
    pages: std::collections::BTreeSet<usize>,
    owner: u64,
}

static ACTIVE: AtomicBool = AtomicBool::new(false);
static RECORDING: AtomicBool = AtomicBool::new(false);
// Rebuilding the index must not lose a transient edit to an authored prop
// just because a mod added or removed a different object in the same tick.
static REINDEX: AtomicBool = AtomicBool::new(true);
static JOURNAL: Mutex<Journal> = Mutex::new(Journal {
    generation: 0,
    changes: Vec::new(),
    pages: std::collections::BTreeSet::new(),
    owner: 0,
});

pub(super) fn invalidate() {
    super::collisions_changed();
    ACTIVE.store(false, Ordering::Release);
    REINDEX.store(true, Ordering::Release);
}

pub(super) fn reset() {
    invalidate();
    RECORDING.store(false, Ordering::Release);
}

pub(super) fn current(owner: u64) -> bool {
    RECORDING.load(Ordering::Acquire)
        && !REINDEX.load(Ordering::Acquire)
        && JOURNAL.lock().unwrap_or_else(|e| e.into_inner()).owner == owner
}

pub(super) fn capture<T>(
    owner: &mut u64,
    read: impl FnOnce(Option<&std::collections::BTreeSet<usize>>, bool) -> Option<T>,
) -> Option<T> {
    let mut j = JOURNAL.lock().unwrap_or_else(|e| e.into_inner());
    let same = RECORDING.swap(true, Ordering::AcqRel) && j.owner == *owner;
    let rebuild = REINDEX.swap(false, Ordering::AcqRel);
    let result = read(same.then_some(&j.pages), rebuild);
    j.pages.clear();
    j.owner = j.owner.wrapping_add(1);
    *owner = j.owner;
    if result.is_none() {
        RECORDING.store(false, Ordering::Release);
    }
    result
}

pub(crate) fn touched(object: Ptr) {
    if ACTIVE.load(Ordering::Acquire) || RECORDING.load(Ordering::Acquire) {
        let mut journal = JOURNAL.lock().unwrap_or_else(|e| e.into_inner());
        if ACTIVE.load(Ordering::Relaxed) {
            // A user may turn checks off for an arbitrary length of time.
            // Bound the observer backlog and rebuild on the next sample.
            // The independent checkpoint page set must still see every edit.
            if journal.changes.len() >= 65_536 {
                journal.changes.clear();
                ACTIVE.store(false, Ordering::Release);
            } else {
                journal.changes.push(object.addr());
            }
        }
        if RECORDING.load(Ordering::Relaxed) {
            journal.pages.insert(object.addr());
        }
    }
}

#[derive(Default)]
pub(crate) struct PlacementRows {
    scene: usize,
    generation: u64,
    length: usize,
    // Last real edit in each coarse block of checksum words. The global
    // journal generation advances across scene changes and other observers.
    versions: Vec<u64>,
    // Addresses are identity keys only. Resolve each changed object again
    // by scene ID before reading it, even when the allocator reuses a slot.
    slots: HashMap<usize, (i32, Range<usize>)>,
    triggers: Vec<usize>,
    scratch: Vec<u32>,
}

impl PlacementRows {
    const WORDS: usize = 4096;

    pub(crate) fn versions(&self, length: usize) -> Option<impl Fn(Range<usize>) -> u64 + '_> {
        if self.versions.is_empty() || length != self.length {
            return None;
        }
        Some(|span: Range<usize>| {
            let bytes = Self::WORDS * size_of::<u32>();
            self.versions[span.start / bytes..span.end.div_ceil(bytes)]
                .iter()
                .copied()
                .max()
                .unwrap_or(0)
        })
    }

    unsafe fn patch(
        &mut self,
        graph: Ptr,
        out: &mut [u32],
        dirty: &mut [usize],
        next: u64,
    ) -> bool {
        dirty.sort_unstable();
        let mut last = None;
        for &key in dirty.iter() {
            if last == Some(key) {
                continue;
            }
            last = Some(key);
            let Some(&(id, ref span)) = self.slots.get(&key) else {
                continue;
            };
            let ptr = unsafe { object(graph, id) };
            if ptr.is_null() || ptr.addr() != key {
                return false;
            }
            let kind = unsafe { ffi::object_get_type(ptr) };
            if !matches!(kind, ENV_OBJECT | HOTSPOT_OBJECT) {
                return false;
            }
            self.scratch.clear();
            let node = Node {
                id,
                object: ptr,
                kind,
            };
            unsafe { node.append(&mut self.scratch) };
            if self.scratch.len() != span.len() {
                return false;
            }
            if out[span.clone()] != self.scratch {
                out[span.clone()].copy_from_slice(&self.scratch);
                self.versions[span.start / Self::WORDS..span.end.div_ceil(Self::WORDS)].fill(next);
            }
        }
        true
    }

    unsafe fn rebuild(&mut self, graph: Ptr, out: &mut Vec<u32>, mut eligible: bool) -> bool {
        out.clear();
        self.versions.clear();
        out.push(0);
        self.slots.clear();
        self.triggers.clear();
        unsafe {
            gather(graph, true, |walk| {
                // A group can gain children outside the mesh notification
                // paths. Choose the full walk before constructing any index.
                eligible = eligible
                    && walk
                        .nodes
                        .iter()
                        .all(|n| matches!(n.kind, ENV_OBJECT | HOTSPOT_OBJECT));
                if eligible {
                    self.slots.reserve(walk.nodes.len());
                }
                walk.ordered(|node| {
                    let start = out.len();
                    node.append(out);
                    out[0] += 1;
                    if eligible {
                        let key = node.object.addr();
                        self.slots.insert(key, (node.id, start..out.len()));
                        if node.kind == HOTSPOT_OBJECT {
                            self.triggers.push(key);
                        }
                    }
                });
            });
        }
        self.scene = graph.addr();
        self.length = out.len();
        eligible && self.slots.len() == out[0] as usize
    }

    pub(crate) unsafe fn observe(&mut self, graph: Ptr, out: &mut Vec<u32>) {
        if !controlled() {
            reset();
            self.versions.clear();
            out.clear();
            return;
        }
        let large = unsafe { view::elements::<8>(graph.add(SCENE_GRAPH_OBJECTS)).len() >= 1024 };
        if !large {
            // Small levels still do a full walk on each observation. Leave
            // the independent checkpoint journal active for an explicitly
            // declared prop that can move and return between captures.
            ACTIVE.store(false, Ordering::Release);
            unsafe { self.rebuild(graph, out, false) };
            return;
        }
        // Never retain a cursor into a world across a load, a checkpoint
        // restore, a membership change or a different observation owner.
        let mut journal = JOURNAL.lock().unwrap_or_else(|e| e.into_inner());
        // Enable journaling before reading the scene. Writers arriving during
        // capture queue behind this lock. A concurrent invalidation wins.
        let valid = ACTIVE.swap(true, Ordering::AcqRel)
            && self.generation == journal.generation
            && self.scene == graph.addr()
            && self.length == out.len();
        // Triggers lack mesh dirty notifications. Read them on every sample.
        journal.changes.extend_from_slice(&self.triggers);
        let next = journal.generation.wrapping_add(1);
        let reused = valid
            && !self.versions.is_empty()
            && unsafe { self.patch(graph, out, &mut journal.changes, next) };
        journal.changes.clear();
        if !reused {
            if !unsafe { self.rebuild(graph, out, true) } {
                invalidate();
                return;
            }
            self.versions.resize(out.len().div_ceil(Self::WORDS), next);
        }
        journal.generation = next;
        self.generation = journal.generation;
        drop(journal);

        static VERIFY: OnceLock<bool> = OnceLock::new();
        if reused && *VERIFY.get_or_init(|| std::env::var_os("LICH_CHECK_PLACEMENTS").is_some()) {
            static INFO: std::sync::Once = std::sync::Once::new();
            INFO.call_once(|| {
                eprintln!(
                    "Checking incremental scenery against a full walk ({} rows)",
                    out[0]
                )
            });
            let mut expected = Vec::new();
            unsafe { Self::default().rebuild(graph, &mut expected, false) };
            if expected != *out {
                let first = expected.iter().zip(&*out).position(|(a, b)| a != b);
                panic!("Scenery observation differs at word {first:?}");
            }
        }
    }
}
