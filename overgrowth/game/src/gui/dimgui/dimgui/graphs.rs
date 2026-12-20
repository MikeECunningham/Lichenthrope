//! Character diagnostics belong to the local renderer. Sampling a closed
//! node does no work and never reads an absent or partially loaded rig.
use super::*;
use crate::{gui::imgui, objects::riggedobject, online::char_snapshot};
use std::{cell::RefCell, collections::BTreeMap, ffi::CStr};

const LABELS: [&CStr; 9] = [
    c"Playback Delay (ms)",
    c"Snapshot Interval (ms)",
    c"Target offset (ms)",
    c"Extrapolating",
    c"Root Bone X",
    c"Root Bone Y",
    c"Root Bone Z",
    c"Player Velocity History",
    c"Buffered snapshots",
];

struct Samples {
    next: usize,
    values: [[f32; 256]; LABELS.len()],
}
impl Samples {
    const fn new() -> Self {
        Self {
            next: 0,
            values: [[0.; 256]; LABELS.len()],
        }
    }
    fn push(&mut self, values: [f32; LABELS.len()]) {
        for (line, value) in self.values.iter_mut().zip(values) {
            line[self.next] = if value.is_finite() { value } else { 0. };
        }
        self.next = (self.next + 1) % 256;
    }
    fn limits(line: &[f32]) -> (f32, f32) {
        line.iter()
            .fold((0.0f32, 1.0f32), |(lo, hi), &v| (lo.min(v), hi.max(v)))
    }
    unsafe fn draw(&self) {
        for (label, line) in LABELS.iter().zip(&self.values) {
            let (lo, hi) = Self::limits(line);
            unsafe { imgui::plot_history(c_text(label), line, self.next, lo, hi) }
        }
    }
}

thread_local! {
    static SERIES: RefCell<BTreeMap<i32, Samples>>=const {RefCell::new(BTreeMap::new())};
}

pub(super) unsafe fn show(scene: Ptr) {
    if scene.is_null() {
        SERIES.with_borrow_mut(|s| s.clear());
        return;
    }
    let ids = std::pin::pin!(Storage::<24>::new(Some(ffi::drop_vector_7)));
    unsafe {
        let list = ids.create(|dst| ffi::init_vector_4(dst));
        ffi::scene_graph_get_character_i_ds(scene, list);
        let objects = view::elements::<4>(list);
        let mut active = std::collections::BTreeSet::new();
        for i in 0..objects.len() {
            let id = objects.get(i).cast::<i32>().read();
            let actor = ffi::scene_graph_get_object_from_id(scene, id);
            if actor.is_null() {
                continue;
            }
            let rig = ffi::movement_object_rigged_object(actor);
            if rig.is_null() {
                continue;
            }
            active.insert(id);
            ffi::im_gui_push_id(id);
            if crate::gui::dimgui::format::tree(c_text(c"avatar"), format!("MO #{}", id)) {
                let buffer = actor.add(MOVEMENT_OBJECT_NET_BUFFER);
                let poses = riggedobject::rigged_object_get_view_bones(rig);
                if !view::elements::<64>(poses).is_empty() {
                    let [x, y, z] = ffi::rigged_object_get_display_bone_position(rig, 0).0;
                    let values = [
                        ffi::buffer_delay_ms(buffer) as f32,
                        ffi::buffer_interval_ms(buffer) as f32,
                        char_snapshot::buffer_target(buffer) as f32,
                        u8::from(ffi::buffer_extrapolating(buffer)) as f32,
                        x,
                        y,
                        z,
                        ffi::length(actor.add(MOVEMENT_OBJECT_VELOCITY)),
                        ffi::buffer_size(buffer) as f32,
                    ];
                    ffi::im_gui_checkbox(
                        c_text(c"Update Camera Pos"),
                        rig.add(RIGGED_OBJECT_UPDATE_CAMERA_POS),
                    );
                    SERIES.with_borrow_mut(|all| {
                        let data = all.entry(id).or_insert_with(Samples::new);
                        data.push(values);
                        data.draw();
                    });
                }
                ffi::im_gui_tree_pop();
            }
            ffi::im_gui_pop_id();
        }
        SERIES.with_borrow_mut(|all| all.retain(|id, _| active.contains(id)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn axes_exclude_evicted_packets_and_have_a_nonempty_range() {
        let mut s = Samples::new();
        s.push([10000., -4., f32::NAN, 0., 0., 0., 0., 0., 0.]);
        for _ in 1..256 {
            s.push([0.5; 9]);
        }
        assert_eq!(Samples::limits(&s.values[0]), (0., 10000.));
        assert_eq!(Samples::limits(&s.values[1]), (-4., 1.));
        assert_eq!(s.values[2][0], 0.);
        s.push([1.; 9]);
        assert_eq!(s.next, 1);
        for line in &s.values {
            assert_eq!(Samples::limits(line), (0., 1.));
        }
    }
}
