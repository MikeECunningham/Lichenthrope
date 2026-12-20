//! Incremental irradiance bake. The last complete GPU buffer stays in use
//! until all cells of its replacement have been sampled.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
use super::*;
use crate::graphics::lightprobecollection::mesh::Field;
use std::sync::Arc;

const HEADER: usize = 16;
const CELL: usize = 12;
const STEP: usize = 6144;
// This packed shader format rounds ties up, saturates, and flushes subnormals.
fn half(v: f32) -> u32 {
    let bits = v.to_bits();
    let sign = (bits >> 16) & 0x8000;
    let biased = (bits >> 23 & 255) as i32 - 112;
    if biased <= 0 {
        return sign;
    }
    let mantissa = (bits & 0x7fffff) + 0x1000;
    sign | (((biased as u32) << 10) + (mantissa >> 13)).min(0x7bff)
}
#[derive(Default)]
struct Bake {
    data: Vec<u32>,
    origin: V,
    dims: [usize; 3],
    spacing: f32,
    next: usize,
    guess: i32,
}
impl Bake {
    fn start(&mut self, lo: V, hi: V) -> bool {
        let e = offset(hi, lo);
        if e.iter().any(|x| *x <= 0. || !x.is_finite()) {
            return false;
        }
        self.origin = lo;
        let mut s = (e[0] * e[1] * e[2] / 300000.).cbrt().max(1.);
        for n in e {
            s = s.max(n / 159.)
        }
        if !s.is_finite() {
            return false;
        }
        self.spacing = s;
        self.dims = e.map(|x| ((x / s).ceil() as usize + 1).clamp(2, 161));
        self.guess = -1;
        self.next = 0;
        self.data.clear();
        self.data
            .resize(HEADER + CELL * self.dims.iter().product::<usize>(), 0);
        for k in 0..3 {
            self.data[k] = self.dims[k] as u32;
            self.data[k + 4] = lo[k].to_bits();
            self.data[k + 8] = (1. / s).to_bits();
        }
        self.data[3] = 1;
        true
    }
    fn advance(&mut self, mut sample: impl FnMut(V, &mut [V; 6], i32) -> i32) -> bool {
        let [w, h, d] = self.dims;
        let end = (self.next + STEP).min(w * h * d);
        for i in self.next..end {
            let at = [i % w, i / w % h, i / (w * h)];
            let pos = std::array::from_fn(|k| self.origin[k] + at[k] as f32 * self.spacing);
            let mut cube = [[-1.; 3]; 6];
            let tet = sample(pos, &mut cube, self.guess);
            if tet < 0 || cube[0][0] < 0. {
                continue;
            }
            self.guess = tet;
            let dst = &mut self.data[HEADER + i * CELL..][..CELL];
            for (face, [r, g, b]) in cube.into_iter().enumerate() {
                dst[2 * face] = half(r) | (half(g) << 16);
                dst[2 * face + 1] = half(b) | if face == 0 { 0x3c000000 } else { 0 };
            }
        }
        self.next = end;
        end == w * h * d
    }
}

/// Owned numerical input to the Bevy worker. No graphics handles, scene
/// addresses, wall-clock queries, logging or gameplay random stream.
pub struct ProbeBake {
    source: u64,
    field: Arc<Field>,
    work: Bake,
    done: bool,
}
impl ProbeBake {
    /// Bound a single poll so a new edit or level change can cancel the work.
    /// Allocation and sampling both happen on the worker.
    pub fn advance(&mut self) -> bool {
        if self.done {
            return true;
        }
        if self.work.next == 0 {
            let [lo, hi] = self.field.bounds();
            if !self.work.start(lo, hi) {
                self.done = true;
                return true;
            }
        }
        self.done = self
            .work
            .advance(|pos, cube, guess| self.field.sample(pos, cube, guess));
        self.done
    }

    pub fn install(self, view: &mut crate::ViewLighting) {
        view.rays.probes.install(self);
    }
}

#[derive(Default)]
pub(super) struct Probes {
    source: u64,
    dirty: bool,
    decals: Vec<u32>,
    pub data: Vec<u32>,
    pub version: u64,
}
impl Probes {
    pub(super) fn disable(&mut self) {
        self.source = 0;
        self.dirty |= self.remove_grid();
    }
    fn start(&mut self, source: u64, field: &Arc<Field>) -> Option<ProbeBake> {
        if self.source == source {
            return None;
        }
        self.source = source;
        Some(ProbeBake {
            source,
            field: Arc::clone(field),
            work: Bake::default(),
            done: false,
        })
    }
    pub(super) unsafe fn request(&mut self, scene: Ptr) -> Option<ProbeBake> {
        unsafe {
            let collection = scene.add(SCENE_GRAPH_LIGHT_PROBE_COLLECTION);
            let Some((source, field)) = crate::graphics::lightprobecollection::field(collection)
            else {
                self.disable();
                return None;
            };
            // Wait for the editor to finish the current bounce, including
            // the last changed coefficient. Keep the last complete upload.
            if !ffi::queue_empty(collection.add(LIGHT_PROBE_COLLECTION_TO_PROCESS)) {
                return None;
            }
            self.start(source, field)
        }
    }
    fn install(&mut self, result: ProbeBake) {
        if !result.done || result.source != self.source {
            return;
        }
        if result.work.data.is_empty() {
            self.dirty |= self.remove_grid();
            return;
        }
        let [w, h, d] = result.work.dims;
        report!(
            "Ray tracing: GI's light probe grid {w}x{h}x{d} ({} probes)",
            result.field.probes.len()
        );
        self.data = result.work.data;
        self.dirty = true;
    }
    fn remove_grid(&mut self) -> bool {
        if self.data.len() < HEADER || self.data[3] == 0 {
            return false;
        }
        self.data.clear();
        true
    }
    pub unsafe fn update(&mut self, scene: Ptr) {
        unsafe {
            let changed = std::mem::take(&mut self.dirty);
            self.decals.clear();
            for &obj in pointers(scene.add(SCENE_GRAPH_DECAL_OBJECTS)) {
                if obj.is_null() || !obj.add(OBJECT_ENABLED).cast::<bool>().read() {
                    continue;
                }
                let asset = obj.add(DECAL_OBJECT_DECAL_FILE_REF);
                if !ffi::asset_ref_valid(asset) {
                    continue;
                }
                let kind = ffi::asset_ref_get(asset)
                    .add(DECAL_FILE_SPECIAL_TYPE)
                    .cast::<i32>()
                    .read();
                if !matches!(kind, 1 | 7 | 13) {
                    continue;
                }
                let matrix = inverse(&ffi::object_get_transform(obj).cast::<M>().read());
                let tint = obj.add(DECAL_OBJECT_COLOR_TINT_COMPONENT);
                let red = tint.add(COLOR_TINT_COMPONENT_TINT).cast::<f32>().read();
                let bright = tint
                    .add(COLOR_TINT_COMPONENT_OVERBRIGHT)
                    .cast::<f32>()
                    .read();
                for row in 0..3 {
                    for c in 0..4 {
                        self.decals.push(matrix[c * 4 + row].to_bits());
                    }
                }
                self.decals.extend([
                    (kind as f32).to_bits(),
                    (red * (1. + bright * 0.3)).to_bits(),
                    0,
                    0,
                ]);
                if self.decals.len() >= 256 * 16 {
                    break;
                }
            }
            self.publish(changed);
        }
    }
    fn publish(&mut self, changed: bool) {
        if self.data.is_empty() {
            self.data.resize(HEADER, 0)
        }
        let end = if changed || self.data[13] == 0 {
            self.data.len()
        } else {
            self.data[13] as usize
        };
        if !changed && self.data[13] != 0 && self.data[end..] == self.decals {
            return;
        }
        self.data.truncate(end);
        self.data[12] = (self.decals.len() / 16) as u32;
        self.data[13] = end as u32;
        self.data.extend_from_slice(&self.decals);
        // Several Bevy views can use one device. Their first publication
        // must not compare equal, even if both have baked just one grid.
        thread_local! {static VERSION:std::cell::Cell<u64>=const{std::cell::Cell::new(0)}}
        self.version = VERSION.get().wrapping_add(1);
        VERSION.set(self.version);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::lightprobecollection::mesh::Field;
    use std::sync::Arc;
    #[test]
    fn an_edited_or_disabled_field_rejects_old_results() {
        use crate::graphics::lightprobecollection::mesh::Probe;
        let points = [[0.; 3], [32., 0., 0.], [0., 32., 0.], [0., 0., 32.]];
        let mut field = Arc::new(
            Field::build(
                points
                    .into_iter()
                    .map(|pos| Probe {
                        pos,
                        negative: false,
                        color: [[1.; 3]; 6],
                    })
                    .collect(),
            )
            .unwrap(),
        );
        let mut probes = Probes::default();
        let mut old = probes.start(1, &field).unwrap();
        assert!(probes.start(1, &field).is_none());
        assert!(!old.advance());
        Arc::make_mut(&mut field).probes[0].color = [[0.25; 3]; 6];
        let mut current = probes.start(2, &field).unwrap();
        while !old.advance() {}
        assert_eq!(old.work.data[HEADER] & 0xffff, half(1.));
        probes.install(old);
        assert!(!probes.dirty && probes.data.is_empty());
        while !current.advance() {}
        assert_eq!(current.work.data[HEADER] & 0xffff, half(0.25));
        probes.disable();
        probes.install(current);
        assert!(probes.data.is_empty());
    }
    #[test]
    fn encoding_matches_shader() {
        assert_eq!(half(1.), 0x3c00);
        assert_eq!(half(-1.0e-10), 0x8000);
        assert_eq!(half(f32::INFINITY), 0x7bff);
        assert_eq!(half(1. + 1. / 2048.), 0x3c01);
    }
    #[test]
    fn published_probe_words_survive_decal_replacements() {
        let mut a = Probes::default();
        let mut b = Probes::default();
        a.publish(false);
        b.publish(false);
        assert_ne!(a.version, b.version);
        let mut pending = Bake::default();
        assert!(pending.start([-1.; 3], [20.; 3]));
        assert!(!pending.advance(|_, cube, _| {
            *cube = [[1.; 3]; 6];
            2
        }));
        assert_eq!(a.data.len(), HEADER);
        assert!(pending.advance(|_, _, guess| {
            assert_eq!(guess, 2);
            -1
        }));
        a.data = std::mem::take(&mut pending.data);
        a.decals.extend([12; 16]);
        a.publish(true);
        assert_eq!(a.data[3], 1);
        let end = a.data[13] as usize;
        let before = a.data[..end].to_vec();
        let version = a.version;
        a.publish(false);
        assert_eq!(a.version, version);
        a.decals[8] = 14;
        a.publish(false);
        assert_ne!(a.version, version);
        assert_eq!(a.data[..end], before);
        assert_eq!(&a.data[end..], &a.decals);
        assert!(a.remove_grid());
        a.publish(true);
        assert_eq!(a.data.len(), 32);
        assert_eq!(a.data[3], 0);
    }
}
