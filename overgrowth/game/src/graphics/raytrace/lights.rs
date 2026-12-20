//! Match raster light reach, filtering out authored fill lights unless
//! they represent an emitter or a fire. Only the nearest 256 can trace.
// Portions copyright 2022 Wolfire Games LLC and Overgrowth Online contributors.
// SPDX-License-Identifier: Apache-2.0
use super::*;
use crate::graphics::transform::{dot, point};
use crate::main::scenegraph::lighting::Light;
use scene::Emitter;
use std::collections::HashSet;

const LIMIT: usize = 256;
type Planes = [[f32; 4]; 5];

fn frustum(m: &M) -> Planes {
    std::array::from_fn(|n| {
        let mut plane = std::array::from_fn(|i| {
            let w = m[i * 4 + 3];
            let v = m[i * 4 + n / 2];
            if n == 0 || n == 2 { w + v } else { w - v }
        });
        let [x, y, z, _] = plane;
        let len = (x * x + y * y + z * z).sqrt();
        if len > 1e-12 {
            for v in &mut plane {
                *v /= len
            }
        }
        plane
    })
}
fn position(m: &M, [x, y, z]: V) -> V {
    let mut v = [0.; 4];
    point(&mut v, m, &[x, y, z, 1.]);
    [v[0], v[1], v[2]]
}
fn close(e: &Emitter, pos: V) -> bool {
    let local = position(&e.inverse, pos);
    let clamped = std::array::from_fn(|k| e.min[k].max(e.max[k].min(local[k])));
    distance(position(&e.transform, clamped), pos) <= 3.
}
#[derive(Default)]
pub(super) struct Lights {
    fill: HashSet<u32>,
    near: Vec<(f32, usize)>,
    pub packed: Vec<[f32; 8]>,
    logged: bool,
}
impl Lights {
    fn pack(&mut self, lights: &[Light], emitters: &[Emitter], vp: &M, cam: V) {
        let planes = frustum(vp);
        let luminance = |color| dot([0.2126, 0.7152, 0.0722], color);
        self.near.clear();
        for (i, l) in lights.iter().enumerate() {
            let reach = 0.5 * l.radius;
            if reach <= 0.8 || luminance(l.color) <= 0. {
                continue;
            }
            if !planes
                .iter()
                .any(|&[x, y, z, w]| dot([x, y, z], l.position) + w < -reach)
            {
                self.near.push((distance(l.position, cam) - reach, i));
            }
        }
        if self.near.len() > LIMIT {
            self.near
                .select_nth_unstable_by(LIMIT, |a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            self.near.truncate(LIMIT);
        }
        self.packed.clear();
        for &(_, i) in &self.near {
            let l = &lights[i];
            let [r, g, b] = l.color;
            let flame = b <= 0.1 * r.max(g) && r >= g && r > 0.;
            let fill = !flame
                && self.fill.contains(&l.id)
                && !emitters.iter().any(|em| close(em, l.position));
            let [x, y, z] = l.position;
            let power = luminance(l.color);
            self.packed.push([
                x,
                y,
                z,
                l.radius * 0.5,
                r,
                g,
                b,
                if fill { -power } else { power },
            ]);
        }
    }
    pub unsafe fn gather(&mut self, scene: Ptr, emitters: &[Emitter], vp: &M, eye: V) {
        unsafe {
            self.fill.clear();
            if !boolean("rt_light_shadows_fill") {
                for &obj in pointers(scene.add(SCENE_GRAPH_OBJECTS)) {
                    if !obj.is_null()
                        && ffi::object_get_type(obj) as u32 == DYNAMIC_LIGHT_OBJECT
                        && !obj.add(OBJECT_EXCLUDE_FROM_SAVE).cast::<bool>().read()
                    {
                        self.fill
                            .insert(ffi::dynamic_light_object_light_id(obj) as u32);
                    }
                }
            }
            let list = ffi::dynamic_light_collection_get_lights(
                scene.add(SCENE_GRAPH_DYNAMIC_LIGHT_COLLECTION),
            );
            self.pack(view::elements::<32>(list).read_slice(), emitters, vp, eye);
            if !self.logged && !self.packed.is_empty() && boolean("rt_log_lights") {
                self.logged = true;
                for &[x, y, z, reach, r, g, b, power] in &self.packed {
                    let kind = if power < 0. {
                        "fill: no shadow"
                    } else {
                        "shadowed"
                    };
                    report!(
                        "Ray tracing: light at {x}, {y}, {z} reach {reach} colour {r}, {g}, {b} ({kind})"
                    );
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::graphics::transform::identity;
    #[test]
    fn fill_and_flame_and_emitter() {
        let mut set = Lights::default();
        set.fill.extend([1, 2]);
        let lights = [
            Light {
                id: 1,
                position: [0.; 3],
                color: [1.; 3],
                radius: 3.,
            },
            Light {
                id: 2,
                position: [0.; 3],
                color: [1., 0.4, 0.02],
                radius: 3.,
            },
            Light {
                id: 3,
                position: [0., 0., 9.],
                color: [1.; 3],
                radius: 2.,
            },
        ];
        set.pack(&lights, &[], &identity(), [0.; 3]);
        assert_eq!(set.packed.len(), 2);
        assert!(set.packed[0][7] < 0. && set.packed[1][7] > 0.);
        let em = Emitter {
            transform: identity(),
            inverse: identity(),
            min: [-1.; 3],
            max: [1.; 3],
        };
        set.pack(&lights, &[em], &identity(), [0.; 3]);
        assert!(set.packed[0][7] > 0.);
    }
}
