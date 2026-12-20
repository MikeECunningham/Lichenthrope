// Port of Overgrowth Source/Physics/bulletworld.cpp, including the Overgrowth
// Online broadphase ray filter. Bullet retains its object and tree ownership.
// Copyright 2022 Wolfire Games LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! Contact response, sweep endpoints, material combination and ray filtering.
//! Broadphase queries borrow the two live DBVT roots only during traversal.

use crate::collision::{dot, sub};
use std::{array::from_fn, ffi::c_void, mem::MaybeUninit, ptr};

type V = [f32; 3];

/// The adapter checks the offsets and stride of SlideCollisionContact.
/// The solver reads only point and normal. Metadata may be unset.
#[repr(C)]
pub struct SlideContact {
    point: V,
    normal: V,
    custom_normal: MaybeUninit<V>,
    object_id: MaybeUninit<i32>,
    triangle: MaybeUninit<i32>,
}

struct Depth {
    depth: f32,
    id: usize,
}

// The game resolves equally deep planes in the order produced by the
// reference Linux build. Use its median-of-three partition and small-run
// insertion order explicitly so ties no longer depend on the host C++ STL.
fn order_depths(entries: &mut [Depth]) {
    fn partition(data: &mut [Depth], limit: u32) {
        if data.len() <= 16 {
            return;
        }
        if limit == 0 {
            // Bound worst-case recursion on adversarial meshes.
            data.sort_by(|a, b| b.depth.total_cmp(&a.depth).then(a.id.cmp(&b.id)));
            return;
        }
        let (a, b, c) = (1, data.len() / 2, data.len() - 1);
        let first = |i: usize, j: usize| data[i].depth > data[j].depth;
        let median = if first(a, b) {
            if first(b, c) {
                b
            } else if first(a, c) {
                c
            } else {
                a
            }
        } else if first(a, c) {
            a
        } else if first(b, c) {
            c
        } else {
            b
        };
        data.swap(0, median);
        let pivot = data[0].depth;
        let (mut left, mut right) = (1, data.len() - 1);
        loop {
            while data[left].depth > pivot {
                left += 1;
            }
            while data[right].depth < pivot {
                right -= 1;
            }
            if left >= right {
                break;
            }
            data.swap(left, right);
            left += 1;
            right -= 1;
        }
        let (lo, hi) = data.split_at_mut(left);
        partition(lo, limit - 1);
        partition(hi, limit - 1);
    }
    if entries.is_empty() {
        return;
    }
    partition(entries, 2 * entries.len().ilog2());
    for i in 1..entries.len() {
        let mut j = i;
        while j > 0 && entries[j].depth > entries[j - 1].depth {
            entries.swap(j - 1, j);
            j -= 1;
        }
    }
}

impl SlideContact {
    fn depth(&self, position: V, radius: f32, scale: Option<&V>) -> f32 {
        let radius = if let Some(scale) = scale {
            let scaled: V = from_fn(|i| scale[i] * self.normal[i]);
            radius * dot(scaled, scaled).sqrt()
        } else {
            radius
        };
        let plane = dot(self.normal, self.point);
        plane - (dot(self.normal, position) - radius)
    }
}

pub fn slide(position: V, radius: f32, scale: Option<&V>, contacts: &[SlideContact]) -> V {
    if contacts.is_empty() {
        return position;
    }
    let mut depths: Vec<_> = contacts
        .iter()
        .enumerate()
        .map(|(i, contact)| Depth {
            depth: contact.depth(position, radius, scale),
            id: i,
        })
        .collect();
    // Sort once against the original position, then re-evaluate penetration
    // after each correction. Re-sorting midway changes corner behavior.
    order_depths(&mut depths);
    let mut result = position;
    for entry in depths {
        let contact = &contacts[entry.id];
        let depth = contact.depth(result, radius, scale);
        if depth > 0.00001 {
            result = from_fn(|i| result[i] + contact.normal[i] * depth);
        }
    }
    result
}

pub fn material(
    friction_a: f32,
    friction_b: f32,
    restitution_a: f32,
    restitution_b: f32,
) -> (f32, f32) {
    (
        (friction_a * friction_b).clamp(-10., 10.),
        restitution_a * restitution_b,
    )
}

pub fn effect(a: V, b: V, separation: f32, lifetime: i32, impulse: f32) -> (V, bool) {
    (
        from_fn(|i| (a[i] + b[i]) * 0.5),
        separation < 0.0 && lifetime < 3 && impulse > 0.1,
    )
}

pub fn valid_sweep(start: V, end: V) -> bool {
    let delta = sub(start, end);
    dot(delta, delta) > f32::EPSILON
}

// Use the original, distinct formulas. A capsule miss returns the exact
// endpoint even for rays whose start and end differ by orders of magnitude.
pub fn capsule(start: V, end: V, fraction: f32) -> V {
    if fraction == 1.0 {
        end
    } else {
        from_fn(|i| start[i] + (end[i] - start[i]) * fraction)
    }
}

pub fn ray_point(start: V, end: V, fraction: f32) -> V {
    from_fn(|i| end[i] * fraction + start[i] * (1.0 - fraction))
}

fn crosses_box(start: V, delta: V, min: V, max: V) -> bool {
    // This is the conservative, 1 cm padded broadphase query. Unordered
    // comparisons fall through to Bullet's narrow phase.
    let (mut first, mut last) = (0.0, 1.0);
    for i in 0..3 {
        let (low, high) = (min[i] - 0.01, max[i] + 0.01);
        if delta[i].abs() < 1.0e-12 {
            if start[i] < low || start[i] > high {
                return false;
            }
        } else {
            let mut a = (low - start[i]) / delta[i];
            let mut b = (high - start[i]) / delta[i];
            if a > b {
                std::mem::swap(&mut a, &mut b);
            }
            if a > first {
                first = a;
            }
            if b < last {
                last = b;
            }
            if first > last {
                return false;
            }
        }
    }
    true
}

type Node = *const c_void;

#[derive(Default)]
struct RayNode {
    low: V,
    high: V,
    children: [Node; 2],
}

fn may_hit(start: V, end: V, roots: [Node; 2], read: impl Fn(Node) -> RayNode) -> bool {
    let delta = sub(end, start);
    let mut stack = [ptr::null(); 64];
    for root in roots {
        if root.is_null() {
            continue;
        }
        let mut depth = 1;
        stack[0] = root;
        while depth > 0 {
            depth -= 1;
            let node = read(stack[depth]);
            if !crosses_box(start, delta, node.low, node.high) {
                continue;
            }
            // A leaf or an unusually deep tree requires the real ray test.
            if node.children[1].is_null() || depth + 2 > stack.len() {
                return true;
            }
            stack[depth..depth + 2].copy_from_slice(&node.children);
            depth += 2;
        }
    }
    false
}

/// Conservatively reject rays which cannot reach a broadphase leaf.
/// # Safety
/// Pass null or a live DBVT broadphase. Neither tree may mutate during this call.
pub unsafe fn ray_may_hit(world: *const u8, start: V, end: V) -> bool {
    use super::dbvt;
    if world.is_null() {
        return true;
    }
    unsafe {
        let roots = dbvt::ray_roots(world.cast()).map(|p| p.cast());
        may_hit(start, end, roots, |ptr| {
            let node = &*ptr.cast::<dbvt::Node>();
            // child[0] is an opaque payload on leaves.
            let children = if node.child[1].is_null() {
                [ptr::null(); 2]
            } else {
                node.child.map(|p| p.cast_const().cast())
            };
            RayNode {
                low: node.bounds.lo.v,
                high: node.bounds.hi.v,
                children,
            }
        })
    }
}

// Overgrowth treats a triangle as one-sided. Its winding, even when a
// character is underneath it, supplies the normal used by the solver.
pub fn triangle([a, b, c]: [V; 3], basis: [V; 3]) -> V {
    let n = crate::collision::cross(sub(b, a), sub(c, a));
    let inv = 1. / dot(n, n).sqrt();
    let unit = n.map(|v| v * inv);
    basis.map(|row| dot(row, unit))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ZERO: V = [0.0; 3];
    const X: V = [1.0, 0.0, 0.0];
    const Y: V = [0.0, 1.0, 0.0];

    fn contact(point: V, normal: V) -> SlideContact {
        SlideContact {
            point,
            normal,
            custom_normal: MaybeUninit::uninit(),
            object_id: MaybeUninit::uninit(),
            triangle: MaybeUninit::uninit(),
        }
    }

    #[test]
    fn resolves_deepest_first_and_recomputes_the_remaining_penetration() {
        let contacts = [contact(ZERO, [0.6, 0.8, 0.0]), contact(X, X)];
        let result = slide(ZERO, 1.0, None, &contacts);
        // Moving two units to the right has already cleared the sloped plane.
        assert_eq!(result, [2.0, 0.0, 0.0]);
    }

    #[test]
    fn depth_ties_follow_the_reference_corner_order() {
        let mut data: Vec<_> = (0..32)
            .map(|id| Depth {
                depth: (id % 5) as f32,
                id,
            })
            .collect();
        order_depths(&mut data);
        assert_eq!(
            data.iter().map(|d| d.id).collect::<Vec<_>>(),
            [
                19, 4, 29, 9, 24, 14, 3, 28, 18, 8, 23, 13, 27, 22, 17, 12, 7, 2, 26, 16, 31, 21,
                11, 6, 1, 20, 0, 15, 25, 10, 5, 30
            ]
        );
        data.truncate(17);
        for (id, d) in data.iter_mut().enumerate() {
            *d = Depth { depth: 0.5, id };
        }
        order_depths(&mut data);
        assert_eq!(
            data.iter().map(|d| d.id).collect::<Vec<_>>(),
            [8, 16, 15, 14, 13, 12, 11, 10, 9, 0, 7, 6, 5, 4, 3, 2, 1]
        );
    }

    #[test]
    fn scaled_sphere_uses_normal_dependent_radius_and_tolerance() {
        let contacts = [contact(ZERO, X), contact(ZERO, Y)];
        let result = slide(ZERO, 0.5, Some(&[3.0, 0.5, 2.0]), &contacts);
        assert_eq!(result, [1.5, 0.25, 0.0]);
        assert_eq!(slide(ZERO, 0.00001, None, &contacts), ZERO);
        assert_eq!(slide(X, 1.0, None, &[]), X);
    }

    #[test]
    fn material_and_impact_boundary_rules() {
        assert_eq!(material(-3., 5., 0.5, 0.25), (-10., 0.125));
        assert_eq!(effect(X, Y, -1., 2, 0.11), ([0.5, 0.5, 0.0], true));
        assert!(!effect(X, Y, -1., 3, 0.11).1);
        assert!(!effect(X, Y, -1., 2, 0.1).1);
    }

    #[test]
    fn padded_ray_bounds_and_two_broadphase_trees() {
        assert!(crosses_box([0.0, -0.009, 0.0], X, ZERO, [1.0; 3]));
        assert!(!crosses_box([0.0, -0.011, 0.0], X, ZERO, [1.0; 3]));
        assert!(crosses_box([f32::NAN; 3], X, ZERO, [1.0; 3]));
        let miss = RayNode {
            low: [3.0; 3],
            high: [4.0; 3],
            ..Default::default()
        };
        let hit = RayNode {
            low: ZERO,
            high: [1.0; 3],
            ..Default::default()
        };
        let miss_id = ptr::from_ref(&miss).cast();
        let hit_id = ptr::from_ref(&hit).cast();
        assert!(may_hit(ZERO, X, [miss_id, hit_id], |node| {
            let bounds = if node == miss_id { &miss } else { &hit };
            RayNode {
                low: bounds.low,
                high: bounds.high,
                ..Default::default()
            }
        }));
        assert!(!may_hit(ZERO, X, [ptr::null(); 2], |_| unreachable!()));
        // If the fixed-size stack fills, let the narrow phase decide.
        assert!(may_hit(ZERO, X, [hit_id, ptr::null()], |_| RayNode {
            low: ZERO,
            high: [1.0; 3],
            children: [hit_id; 2],
        }));
    }

    #[test]
    fn capsule_miss_returns_end_without_rounding() {
        assert_eq!(capsule([1.0e10; 3], X, 1.), X);
        assert!(!valid_sweep(X, X));
        assert_eq!(ray_point(X, Y, 0.25), [0.75, 0.25, 0.0]);
    }

    #[test]
    fn triangle_winding_controls_world_normal() {
        let z = [0., 0., 1.];
        assert_eq!(triangle([ZERO, X, Y], [z, X, Y]), X);
        assert_eq!(triangle([ZERO, Y, X], [z, X, Y]), [-1., 0., 0.]);
    }
}
