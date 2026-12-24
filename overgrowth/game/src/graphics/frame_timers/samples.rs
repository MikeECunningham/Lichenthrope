// SPDX-License-Identifier: Apache-2.0
//! FrameTimers from Overdone and Overgrowth Online. The render thread owns
//! four sets of timestamps. Reusing a set never waits for the GPU.
#![forbid(unsafe_code)]

use std::{
    collections::HashMap,
    rc::Rc,
    time::{Duration, Instant},
};

const IN_FLIGHT: usize = 4;

pub(super) trait Device {
    fn query(&mut self) -> u32;
    fn delete(&mut self, query: u32);
    fn write(&mut self, query: u32);
    fn available(&mut self, query: u32) -> bool;
    fn result(&mut self, query: u32) -> u64;
    fn push(&mut self, label: &[u8]);
    fn pop(&mut self);
}

#[derive(Default)]
struct Slot {
    records: Vec<Record>,
    queries: Vec<u32>,
    used: usize,
}
struct Record {
    zone: usize,
    begin: u32,
    end: u32,
    elapsed: Duration,
}

impl Slot {
    fn stamp(&mut self, device: &mut impl Device) -> u32 {
        if self.used == self.queries.len() {
            self.queries.push(device.query());
        }
        let id = self.queries[self.used];
        self.used += 1;
        device.write(id);
        id
    }

    fn collect(&mut self, device: &mut impl Device, zones: &mut [Zone]) -> bool {
        self.used = 0;
        // The last timestamp follows all earlier ones in this command buffer.
        // If it's late, drop this frame, leaving the next frame's budget intact.
        if !self.records.last().is_some_and(|r| device.available(r.end)) {
            self.records.clear();
            return false;
        }
        for r in self.records.drain(..) {
            let first = device.result(r.begin);
            let last = device.result(r.end);
            let acc = &mut zones[r.zone].totals;
            acc.gpu_ns += last.saturating_sub(first) as f64;
            acc.cpu += r.elapsed;
            acc.calls += 1;
        }
        true
    }
}

#[derive(Default)]
struct Accumulator {
    gpu_ns: f64,
    cpu: Duration,
    calls: u64,
    cpu_only: Duration,
    cpu_only_calls: u64,
}

struct Zone {
    path: Rc<[u8]>,
    depth: usize,
    totals: Accumulator,
}

#[derive(Default)]
struct Window {
    start: Option<Instant>,
    previous: Option<Instant>,
    frames: Vec<f32>,
    wall: Duration,
    slowest: Duration,
    begun: u32,
    collected: u32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct FrameMetrics {
    pub window_s: f64,
    pub frames: u32,
    pub frame_ms: f64,
    pub frame_ms_max: f64,
    pub frame_ms_p99: f64,
    pub worker_busy_ms: f64,
}

#[derive(Default)]
pub(super) struct Snapshot {
    pub metrics: FrameMetrics,
    pub frame_list: Vec<f32>,
    pub zones: Vec<Row>,
}

pub(super) struct Row {
    pub path: Rc<[u8]>,
    pub depth: usize,
    pub gpu_ms: f64,
    pub cpu_ms: f64,
    pub calls: f64,
    pub cpu_only: bool,
}

impl Row {
    pub fn leaf(&self) -> std::borrow::Cow<'_, str> {
        String::from_utf8_lossy(self.path.rsplit(|&c| c == b'/').next().unwrap_or_default())
    }
}

impl Window {
    fn advance(&mut self, now: Instant) -> Option<Duration> {
        if let Some(last) = self.previous.replace(now) {
            let duration = now.saturating_duration_since(last);
            self.wall += duration;
            self.slowest = self.slowest.max(duration);
            self.frames.push(duration.as_secs_f32() * 1000.);
        }
        let elapsed = now.saturating_duration_since(*self.start.get_or_insert(now));
        (self.collected > 0 && elapsed >= Duration::from_secs(1)).then_some(elapsed)
    }

    fn finish(&mut self, zones: &mut [Zone], elapsed: Duration, busy_ms: f64) -> Snapshot {
        let mut ordered = self.frames.clone();
        let at = (ordered.len() * 99) / 100;
        let percentile = if ordered.is_empty() {
            0.
        } else {
            f64::from(*ordered.select_nth_unstable_by(at, f32::total_cmp).1)
        };
        let wall = self.frames.len().max(1) as f64;
        let gpu_frames = f64::from(self.collected.max(1));
        let cpu_frames = f64::from(self.begun.max(1));
        let metrics = FrameMetrics {
            window_s: elapsed.as_secs_f64(),
            frames: self.collected,
            frame_ms: self.wall.as_secs_f64() * 1000. / wall,
            frame_ms_max: self.slowest.as_secs_f64() * 1000.,
            frame_ms_p99: percentile,
            worker_busy_ms: busy_ms / wall,
        };
        let mut rows = Vec::new();
        for zone in zones {
            let t = std::mem::take(&mut zone.totals);
            if t.calls != 0 || t.cpu_only_calls != 0 {
                rows.push(Row {
                    path: Rc::clone(&zone.path),
                    depth: zone.depth,
                    gpu_ms: t.gpu_ns / 1e6 / gpu_frames,
                    cpu_ms: t.cpu.as_secs_f64() * 1000. / gpu_frames
                        + t.cpu_only.as_secs_f64() * 1000. / cpu_frames,
                    calls: t.calls as f64 / gpu_frames + t.cpu_only_calls as f64 / cpu_frames,
                    cpu_only: t.calls == 0,
                });
            }
        }
        rows.sort_unstable_by(|a, b| a.path.cmp(&b.path));
        let frame_list = std::mem::take(&mut self.frames);
        *self = Self {
            start: self.previous,
            previous: self.previous,
            ..Default::default()
        };
        Snapshot {
            metrics,
            frame_list,
            zones: rows,
        }
    }
}

struct Open {
    token: u64,
    zone: Option<usize>,
    start: Instant,
    query: Option<u32>,
    debug_group: bool,
    cancelled: bool,
}

/// A literal may have a stable key. Dynamic names are compared by their
/// complete normalized path, even when their hashes collide.
#[derive(Default)]
pub(super) struct Sampler {
    slots: [Slot; IN_FLIGHT],
    slot: usize,
    stack: Vec<Open>,
    zones: Vec<Zone>,
    paths: HashMap<Rc<[u8]>, usize>,
    literals: HashMap<(Option<usize>, usize), usize>,
    scratch: Vec<u8>,
    window: Window,
    pub latest: Rc<Snapshot>,
    pub log_count: u8,
    pub debug: bool,
    pub enabled: bool,
    /// Keep frame intervals and CPU submission zones on renderers such as
    /// Direct3D 11 that do not supply a GPU timestamp clock.
    pub cpu_only: bool,
}

fn collapse(target: &mut Vec<u8>, label: &[u8]) {
    let mut digits = false;
    for &c in label.iter().take_while(|&&c| c != 0) {
        if c.is_ascii_digit() {
            if !digits {
                target.push(b'#');
            }
            digits = true;
        } else {
            target.push(c);
            digits = false;
        }
    }
}

impl Sampler {
    pub fn configure(&mut self, device: &mut impl Device, enabled: bool) {
        if self.enabled == enabled {
            return;
        }
        self.abandon(device);
        self.enabled = enabled;
        self.window = Window::default();
        self.latest = Rc::default();
        self.log_count = 0;
        for slot in &mut self.slots {
            slot.used = 0;
            slot.records.clear();
        }
        for z in &mut self.zones {
            z.totals = Accumulator::default();
        }
    }

    pub fn frame(
        &mut self,
        device: &mut impl Device,
        now: Instant,
        busy: impl FnOnce() -> f64,
    ) -> bool {
        self.abandon(device);
        if !self.enabled {
            return false;
        }
        self.slot = (self.slot + 1) % IN_FLIGHT;
        let complete = if self.cpu_only {
            self.window.previous.is_some()
        } else {
            self.slots[self.slot].collect(device, &mut self.zones)
        };
        if complete {
            self.window.collected += 1;
        }
        let window = self.window.advance(now);
        if let Some(elapsed) = window {
            self.latest = Rc::new(self.window.finish(&mut self.zones, elapsed, busy()));
        }
        self.window.begun += 1;
        window.is_some()
    }

    fn intern(&mut self, label: &[u8], literal: Option<usize>) -> usize {
        let parent = self.stack.iter().rev().find_map(|s| s.zone);
        if let Some(key) = literal
            && let Some(&id) = self.literals.get(&(parent, key))
        {
            return id;
        }
        self.scratch.clear();
        let mut depth = 0;
        if let Some(id) = parent {
            self.scratch.extend_from_slice(&self.zones[id].path);
            self.scratch.push(b'/');
            depth = self.zones[id].depth + 1;
        }
        collapse(&mut self.scratch, label);
        let id = if let Some(&id) = self.paths.get(self.scratch.as_slice()) {
            id
        } else {
            let path: Rc<[u8]> = Rc::from(self.scratch.as_slice());
            let id = self.zones.len();
            self.paths.insert(Rc::clone(&path), id);
            self.zones.push(Zone {
                path,
                depth,
                totals: Accumulator::default(),
            });
            id
        };
        if let Some(key) = literal {
            self.literals.insert((parent, key), id);
        }
        id
    }

    pub fn begin(
        &mut self,
        device: &mut impl Device,
        token: u64,
        gpu: bool,
        label: &[u8],
        literal: Option<usize>,
    ) {
        let debug_group = gpu && self.debug;
        if debug_group {
            self.scratch.clear();
            collapse(&mut self.scratch, label);
            device.push(&self.scratch);
        }
        let zone = self.enabled.then(|| self.intern(label, literal));
        let query =
            (gpu && self.enabled && !self.cpu_only).then(|| self.slots[self.slot].stamp(device));
        self.stack.push(Open {
            token,
            zone,
            start: Instant::now(),
            query,
            debug_group,
            cancelled: false,
        });
    }

    pub fn end(&mut self, device: &mut impl Device, token: u64) {
        if self.stack.last().is_none_or(|s| s.token != token) {
            // A guard spanning a frame boundary cannot close another scope
            // at the same depth. Defer a parent's pop until its children exit.
            if let Some(stale) = self.stack.iter_mut().rev().find(|s| s.token == token) {
                stale.cancelled = true;
            }
            return;
        }
        let open = self.stack.pop().unwrap();
        if let Some(zone) = open.zone {
            if let Some(begin) = open.query {
                let slot = &mut self.slots[self.slot];
                let end = slot.stamp(device);
                slot.records.push(Record {
                    zone,
                    begin,
                    end,
                    elapsed: open.start.elapsed(),
                });
            } else {
                let acc = &mut self.zones[zone].totals;
                acc.cpu_only += open.start.elapsed();
                acc.cpu_only_calls += 1;
            }
        }
        if open.debug_group {
            device.pop();
        }
        while self.stack.last().is_some_and(|s| s.cancelled) {
            if self.stack.pop().unwrap().debug_group {
                device.pop();
            }
        }
    }

    fn abandon(&mut self, device: &mut impl Device) {
        for open in self.stack.drain(..).rev() {
            if open.debug_group {
                device.pop();
            }
        }
    }

    pub fn release(mut self, device: &mut impl Device) {
        self.abandon(device);
        for slot in self.slots {
            for id in slot.queries {
                device.delete(id);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)]
    struct TestGpu {
        ready: bool,
        next: u32,
        written: Vec<u32>,
        results: usize,
        deleted: Vec<u32>,
        groups: Vec<Vec<u8>>,
    }
    impl Device for TestGpu {
        fn query(&mut self) -> u32 {
            self.next += 1;
            self.next
        }
        fn delete(&mut self, query: u32) {
            self.deleted.push(query);
        }
        fn write(&mut self, query: u32) {
            self.written.push(query);
        }
        fn available(&mut self, _: u32) -> bool {
            self.ready
        }
        fn result(&mut self, query: u32) -> u64 {
            assert!(self.ready, "would wait for an unfinished GPU operation");
            self.results += 1;
            u64::from(query) * 1_000_000
        }
        fn push(&mut self, label: &[u8]) {
            self.groups.push(label.to_vec());
        }
        fn pop(&mut self) {
            self.groups.pop().expect("unbalanced debug groups");
        }
    }

    #[test]
    fn cpu_only_frames_measure_submission_without_issuing_gpu_queries() {
        let mut state = Sampler {
            cpu_only: true,
            ..Default::default()
        };
        let mut gpu = TestGpu::default();
        let time = Instant::now();
        state.configure(&mut gpu, true);
        for i in 0..=100 {
            state.frame(&mut gpu, time + Duration::from_millis(10 * i), || 0.);
            state.begin(&mut gpu, 1, true, b"Draw", None);
            state.end(&mut gpu, 1);
        }
        assert_eq!(state.latest.metrics.frames, 100);
        assert_eq!(state.latest.metrics.frame_ms, 10.);
        assert_eq!(state.latest.zones[0].calls, 1.);
        assert!(state.latest.zones[0].cpu_only);
        assert_eq!(gpu.next, 0);
    }

    #[test]
    fn late_gpu_frames_are_skipped_and_query_handles_reused_then_released() {
        let mut state = Sampler::default();
        let mut gpu = TestGpu::default();
        let time = Instant::now();
        state.configure(&mut gpu, true);
        for i in 0..8 {
            gpu.ready = i > 4;
            state.frame(&mut gpu, time + Duration::from_millis(i * 100), || 0.);
            state.begin(&mut gpu, i + 1, true, b"frame 1759", None);
            state.end(&mut gpu, i + 1);
        }
        assert_eq!(gpu.results, 6);
        assert_eq!(gpu.next, 8);
        assert_eq!(&gpu.written[..8], &gpu.written[8..]);
        assert_eq!(state.window.collected, 3);
        state.release(&mut gpu);
        gpu.deleted.sort_unstable();
        assert_eq!(gpu.deleted, (1..=8).collect::<Vec<_>>());
    }

    #[test]
    fn lost_or_out_of_order_guards_cannot_consume_a_new_scope() {
        let mut state = Sampler {
            debug: true,
            ..Default::default()
        };
        let mut gpu = TestGpu::default();
        state.configure(&mut gpu, true);
        state.begin(&mut gpu, 1, true, b"frame", None);
        assert_eq!(gpu.groups.len(), 1);
        state.frame(&mut gpu, Instant::now(), || 0.);
        assert!(gpu.groups.is_empty());
        state.begin(&mut gpu, 2, true, b"frame", None);
        state.end(&mut gpu, 1);
        assert_eq!(gpu.groups.len(), 1);
        state.begin(&mut gpu, 3, true, b"draw", None);
        state.end(&mut gpu, 2);
        state.end(&mut gpu, 3);
        assert!(state.stack.is_empty());
        assert!(gpu.groups.is_empty());
        state.begin(&mut gpu, 4, true, b"frame", None);
        state.configure(&mut gpu, false);
        state.end(&mut gpu, 4);
        assert!(gpu.groups.is_empty());
        assert!(state.slots.iter().all(|s| s.records.is_empty()));
        assert!(state.window.previous.is_none());
    }

    #[test]
    fn samples_keep_the_original_denominators_and_publish_an_immutable_window() {
        let mut gpu = TestGpu {
            ready: true,
            ..Default::default()
        };
        let mut state = Sampler::default();
        state.configure(&mut gpu, true);
        let start = Instant::now();
        for i in 0..4 {
            state.frame(
                &mut gpu,
                start + Duration::from_millis(i * 250),
                || panic!(),
            );
            state.begin(
                &mut gpu,
                1,
                true,
                format!("draw frame {i}").as_bytes(),
                None,
            );
            state.begin(&mut gpu, 2, false, b"static", Some(1));
            state.end(&mut gpu, 2);
            state.end(&mut gpu, 1);
            state.begin(&mut gpu, 3, false, b"static", Some(1));
            state.end(&mut gpu, 3);
        }
        assert!(state.frame(&mut gpu, start + Duration::from_secs(1), || 8.));
        let old = Rc::clone(&state.latest);
        assert_eq!(old.metrics.frames, 1);
        assert_eq!(old.metrics.worker_busy_ms, 2.);
        assert_eq!(old.metrics.frame_ms, 250.);
        assert_eq!(old.metrics.frame_ms_p99, 250.);
        assert_eq!(old.zones.len(), 3);
        assert_eq!(old.zones[0].gpu_ms, 1.);
        assert_eq!(&*old.zones[1].path, b"draw frame #/static");
        assert_eq!(old.zones[1].depth, 1);
        assert_eq!(&*old.zones[2].path, b"static");
        assert!(old.zones[2].cpu_only);
        assert!(old.zones.iter().all(|z| z.calls == 1.));
        state.configure(&mut gpu, false);
        assert_eq!(state.latest.metrics.frames, 0);
        assert_eq!(old.frame_list, [250.; 4]);
    }
}
