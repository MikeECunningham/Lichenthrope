// SPDX-License-Identifier: Apache-2.0
//! Ephemeral editor state belongs to the thread that owns the interface.
//! No reference into this state survives a call to a game or script callback.
#![forbid(unsafe_code)]

use crate::{gui::controls::with, wall};
use lichenthrope_interface::vec2;
use std::cell::{Cell, RefCell};

#[derive(Clone, Copy)]
pub(super) struct Brush {
    pub target: i32,
    pub spread: i32,
    pub threshold: f32,
    pub material: i32,
    pub size: f32,
}

struct Graph {
    paused: bool,
    last: Option<wall::Time>,
    times: [f32; 40],
}

thread_local! {
    pub(super) static BRUSH: Cell<Brush> = const { Cell::new(Brush {
        target: 0, spread: 1, threshold: 0., material: 0, size: 10.,
    }) };
    pub(super) static SELECTION: Cell<Option<(i32, bool)>> = const { Cell::new(None) };
    pub(super) static POPUP_SIZE: Cell<[f32; 2]> = const { Cell::new([0.; 2]) };
    pub(super) static LOAD_SEARCH: Cell<(i32, i32)> = const { Cell::new((0, 0)) };
    pub(super) static NETWORK_PERIOD: Cell<i32> = const { Cell::new(30) };
    pub(super) static LAYER_GAIN: Cell<f32> = const { Cell::new(0.) };
    static PALETTE: Cell<i32> = const { Cell::new(0) };
    static FILTERS: Cell<[(bool, bool); 5]> = const { Cell::new([(false, true); 5]) };
    static GRAPH: RefCell<Graph> = const { RefCell::new(Graph {
        paused: true, last: None, times: [0.; 40],
    }) };
    static CHECKED_PATH: RefCell<(Vec<u8>, bool)> = const { RefCell::new((Vec::new(), false)) };
}

pub(super) fn path_exists(path: &[u8], exists: impl FnOnce() -> bool) -> bool {
    if let Some(result) =
        CHECKED_PATH.with_borrow(|(last, result)| (path == last).then_some(*result))
    {
        return result;
    }
    let result = exists();
    CHECKED_PATH.with_borrow_mut(|(last, value)| {
        last.clear();
        last.extend_from_slice(path);
        *value = result;
    });
    result
}

pub(super) fn connection_filter(index: usize) -> (bool, bool) {
    let mut filters = FILTERS.get();
    let (named, connected) = &mut filters[index];
    with(|ui| {
        ui.label("Connected objects", None, false);
        *named ^= ui.check("Show only named items in available list", *named, false);
        *connected ^= ui.check(
            "Show items with connections in available list",
            *connected,
            false,
        );
    });
    FILTERS.set(filters);
    filters[index]
}

pub(super) fn frame_times() {
    let now = wall::now();
    GRAPH.with_borrow_mut(|g| {
        with(|ui| {
            g.paused ^= ui.check("Pause", g.paused, false);
            let previous = g.last.replace(now);
            if !g.paused
                && let Some(then) = previous
            {
                g.times.rotate_left(1);
                *g.times.last_mut().unwrap() = (now - then).ms_f32();
            }
            ui.plot("Frame Times", &g.times, "", 0., 100., vec2(0., 80.), true);
            let max = g.times.into_iter().fold(0., f32::max);
            let fps = if max > 0. { 1000. / max } else { 0. };
            ui.label(
                &format!("Max time: {max:3.2} ms ({fps:3.0} fps)"),
                None,
                false,
            );
        })
    });
}

/// Preserve original bytes for equality, including names containing invalid
/// UTF-8, and use the lossy conversion only for display.
#[derive(Default)]
pub(super) struct Palette {
    keys: Vec<Vec<u8>>,
    labels: Vec<String>,
}

impl Palette {
    pub fn add(&mut self, label: &[u8]) {
        if self.keys.len() < 24 && !self.keys.iter().any(|key| key == label) {
            self.keys.push(label.to_owned());
            self.labels
                .push(String::from_utf8_lossy(label).into_owned());
        }
    }

    fn bounded(&self, selected: i32) -> i32 {
        selected.max(0).min((self.keys.len() as i32 - 1).max(0))
    }

    pub fn choose(&self) -> Option<&[u8]> {
        if self.keys.is_empty() {
            return None;
        }
        let mut index = self.bounded(PALETTE.get());
        with(|ui| ui.pick("Palette", &mut index, &self.labels, -1, false));
        let index = self.bounded(index);
        PALETTE.set(index);
        Some(&self.keys[index as usize])
    }
}

#[test]
fn palette_handles_long_duplicate_and_non_utf8_labels() {
    let mut palette = Palette::default();
    assert!(palette.choose().is_none());
    for name in [vec![b'A'; 4096], vec![0xfe], vec![0xff], vec![0xff]] {
        palette.add(&name);
    }
    assert_eq!(palette.keys.len(), 3);
    assert_eq!(palette.labels[0].len(), 4096);
    assert_eq!(palette.bounded(24), 2);
    assert_eq!(palette.bounded(-1), 0);
    for n in 0..30 {
        palette.add(&[n]);
    }
    assert_eq!(palette.keys.len(), 24);
    assert_eq!(palette.labels.len(), 24);
}
