// SPDX-License-Identifier: Apache-2.0
//! Opt-in counts at submission, after culling and device batch limits.
//! With LICH_TRACE_BATCHES=N report one frame in N across all local views.
use std::cell::{Cell, RefCell};

#[derive(Clone, Copy)]
pub(crate) enum Pass {
    Opaque,
    Alpha,
    Depth,
    Detail,
    DetailDepth,
    Body,
    Fur,
    Item,
}

const NAMES: [&str; 8] = [
    "opaque",
    "alpha",
    "depth",
    "detail",
    "grass_depth",
    "body",
    "fur",
    "item",
];

#[derive(Default, Clone, Copy)]
struct Counts {
    groups: u64,
    draws: u64,
    instances: u64,
    singles: u64,
    largest: u64,
    indices: u64,
}

thread_local! {
    static INTERVAL: u64 = std::env::var("LICH_TRACE_BATCHES").ok()
        .and_then(|s| s.parse().ok()).unwrap_or_default();
    static FRAME: Cell<u64> = const { Cell::new(0) };
    static ACTIVE: Cell<bool> = const { Cell::new(false) };
    static PACKED: Cell<usize> = const { Cell::new(0) };
    static REUSED: Cell<usize> = const { Cell::new(0) };
    static COUNTS: RefCell<[Counts; NAMES.len()]> = RefCell::default();
}

pub(crate) fn reuse_upload(instances: usize) {
    if ACTIVE.get() {
        PACKED.set(PACKED.get() + instances);
    }
}

pub(crate) fn reuse(instances: usize) {
    if ACTIVE.get() {
        REUSED.set(REUSED.get() + instances);
    }
}

#[inline]
pub(crate) fn submit(pass: Pass, first: bool, n: usize, indices: u32) {
    if !ACTIVE.get() || n == 0 {
        return;
    }
    COUNTS.with_borrow_mut(|counts| {
        let c = &mut counts[pass as usize];
        c.groups += u64::from(first);
        c.draws += 1;
        c.instances += n as u64;
        c.singles += u64::from(n == 1);
        c.largest = c.largest.max(n as u64);
        c.indices += n as u64 * u64::from(indices);
    });
}

pub(super) fn begin_frame() {
    let interval = INTERVAL.with(|i| *i);
    if interval == 0 {
        return;
    }
    let frame = FRAME.get();
    if ACTIVE.get() {
        use std::fmt::Write;
        let mut line = format!("Mesh batches {frame}");
        for (name, c) in NAMES.into_iter().zip(COUNTS.take()) {
            let _ = write!(
                line,
                " {name}={},{},{},{},{},{}",
                c.groups, c.draws, c.instances, c.singles, c.largest, c.indices
            );
        }
        eprintln!("{line} reused={} packed={}", REUSED.take(), PACKED.take());
    }
    FRAME.set(frame + 1);
    ACTIVE.set((frame + 1).is_multiple_of(interval));
}
