// Port of Overgrowth Source/Physics/bulletcollision.cpp.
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

//! Contact and sweep callbacks for the character collision queries. Each hit
//! already has its own slot in the native contact list. A rejected hit leaves
//! that slot in place, including any object, triangle and custom-normal data.
//! Only triangle shapes supply a face. Boxes and convex hulls have no winding
//! to test and must never use an uninitialized face normal.

use lichenthrope_physics::collision::{cross, dot, sub};
use std::array::from_fn;

type V = [f32; 3];
type Q = [f32; 4];
type Triangle = [V; 3];

pub(super) struct ContactFace {
    pub(super) vertices: Triangle,
    pub(super) rotation: Q,
}

pub(super) struct SweepFace {
    pub(super) vertices: Triangle,
    pub(super) scale: V,
    pub(super) rows: [V; 3],
    pub(super) origin: V,
}

// Adapted scalar quaternion rotation from Bullet's btQuaternion.h. This is
// an altered Rust implementation, preserving Bullet's multiplication order.
/*
Copyright (c) 2003-2006 Gino van den Bergen / Erwin Coumans  http://continuousphysics.com/Bullet/

This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
*/
fn rotate([x, y, z, w]: Q, [a, b, c]: V) -> V {
    let i = w * a + y * c - z * b;
    let j = w * b + z * a - x * c;
    let k = w * c + x * b - y * a;
    let r = -x * a - y * b - z * c;
    [
        r * -x + i * w + j * -z - k * -y,
        r * -y + j * w + k * -x - i * -z,
        r * -z + k * w + i * -y - j * -x,
    ]
}

fn unit(v: V) -> Option<V> {
    // Bullet divides a vector by multiplying each component by 1 / length.
    // A degenerate normal cannot define a separating plane. Leave the slot
    // inert rather than injecting NaN into the subsequent penetration sort.
    let length_squared = dot(v, v);
    if !length_squared.is_finite() || length_squared <= 0.0 {
        return None;
    }
    let inv_length = 1.0 / length_squared.sqrt();
    Some(v.map(|x| x * inv_length))
}

fn face_normal([a, b, c]: Triangle) -> V {
    cross(sub(b, a), sub(c, a))
}

impl SweepFace {
    fn normal(&self) -> V {
        // Preserve the world-space subtraction, including the precision loss
        // at distant coordinates and the winding reversal of mirrored meshes.
        let world = self.vertices.map(|v| {
            let scaled = from_fn(|i| v[i] * self.scale[i]);
            from_fn(|i| dot(scaled, self.rows[i]) + self.origin[i])
        });
        face_normal(world)
    }
}

/// Hit geometry is only committed when the normal and point are valid.
/// The owner and triangle fields of rejected slots are handled separately.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Plane {
    pub(super) normal: V,
    pub(super) point: V,
}

pub(super) fn contact(face: Option<&ContactFace>, normal: V, point: V) -> Option<Plane> {
    if let Some(face) = face
        && let Some(axis) = unit(face_normal(face.vertices))
        && dot(rotate(face.rotation, axis), normal) < 0.0
    {
        return None;
    }
    let normal = unit(normal)?;
    point
        .iter()
        .all(|x| x.is_finite())
        .then_some(Plane { normal, point })
}

pub(super) struct Sweep {
    pub(super) start: V,
    pub(super) end: V,
    pub(super) normal: V,
    pub(super) point: V,
    pub(super) fraction: f32,
}

pub(super) struct SweepHit {
    pub(super) nearest: f32,
    pub(super) plane: Option<Plane>,
}

impl Sweep {
    pub(super) fn solve(
        self,
        face: Option<&SweepFace>,
        rotation: Option<Q>,
        closest: f32,
    ) -> Option<SweepHit> {
        let motion = sub(self.end, self.start);
        if !(0.0..=1.0).contains(&self.fraction)
            || !self.point.iter().chain(&motion).all(|x| x.is_finite())
            || face.is_some_and(|f| dot(f.normal(), motion) > 0.)
        {
            return None;
        }
        let world = rotation.map_or(self.normal, |q| rotate(q, self.normal));
        let normal = unit(world)?;
        // Preserve a valid nearest fraction even if the normal faces away.
        // The incoming value wins a tie (including signed zero).
        let nearest = if closest < self.fraction {
            closest
        } else {
            self.fraction
        };
        let plane = (dot(normal, motion) <= 0.).then_some(Plane {
            normal,
            point: self.point,
        });
        Some(SweepHit { nearest, plane })
    }
}

pub(super) fn ray(fraction: f32, closest: f32, normal: V, triangle: Option<i32>) -> Option<i32> {
    // A primitive reports 0, never the last triangle from a farther hit.
    // Preserve explicit feature IDs, including -1.
    ((0.0..=closest).contains(&fraction) && normal.iter().all(|x| x.is_finite()))
        .then_some(triangle.unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ZERO: V = [0.; 3];
    const X: V = [1., 0., 0.];
    const Y: V = [0., 1., 0.];
    const Z: V = [0., 0., 1.];
    const POINT: V = [4., 5., 6.];
    const HALF_TURN: Q = [0., 1., 0., 0.];

    fn sweep(
        face: Option<&SweepFace>,
        rotation: Option<&Q>,
        normal: V,
        fraction: f32,
    ) -> (f32, f32, V, V) {
        let query = Sweep {
            start: Z,
            end: ZERO,
            normal,
            fraction,
            point: POINT,
        };
        match query.solve(face, rotation.copied(), 0.75) {
            None => (0.75, 0.875, ZERO, ZERO),
            Some(SweepHit {
                nearest,
                plane: None,
            }) => (nearest, 0.875, ZERO, ZERO),
            Some(SweepHit {
                nearest,
                plane: Some(hit),
            }) => (nearest, 1., hit.normal, hit.point),
        }
    }

    fn triangle() -> SweepFace {
        SweepFace {
            vertices: [ZERO, X, Y],
            scale: [2., 3., 4.],
            rows: [X, Y, Z],
            origin: POINT,
        }
    }

    #[test]
    fn one_sided_contacts_use_the_rotated_face_but_store_the_hit_normal() {
        let face = ContactFace {
            vertices: [ZERO, X, Y],
            rotation: HALF_TURN,
        };

        assert_eq!(contact(Some(&face), Z, POINT), None);
        assert_eq!(
            contact(Some(&face), [0., 3., -4.], POINT),
            Some(Plane {
                normal: [0., 0.6, -0.8],
                point: POINT
            })
        );
    }
    #[test]
    fn primitives_accept_contact_without_a_face() {
        assert_eq!(
            contact(None, [0., 0., -8.], POINT),
            Some(Plane {
                normal: [0., 0., -1.],
                point: POINT
            })
        );
        assert_eq!(sweep(None, None, Z, 0.25), (0.25, 1., Z, POINT));
    }

    #[test]
    fn mirrored_mesh_rejects_the_back_face_before_recording_distance() {
        let mut face = triangle();
        assert_eq!(face.normal(), [0., 0., 6.]);
        assert_eq!(sweep(Some(&face), None, Z, 0.25), (0.25, 1., Z, POINT));
        face.scale[0] = -2.;
        assert_eq!(face.normal(), [0., 0., -6.]);
        assert_eq!(sweep(Some(&face), None, Z, 0.25), (0.75, 0.875, ZERO, ZERO));
    }

    #[test]
    fn outward_motion_rejects_the_normal_after_recording_distance() {
        // Bullet's world-space input bypasses rotation. The same normal in
        // local space faces the other way after a half turn about Y.
        assert_eq!(sweep(None, None, Z, 0.25), (0.25, 1., Z, POINT));
        assert_eq!(
            sweep(None, Some(&HALF_TURN), Z, 0.25),
            (0.25, 0.875, ZERO, ZERO)
        );
    }

    #[test]
    fn tangent_contact_is_retained_beyond_the_earliest_hit() {
        assert_eq!(
            sweep(Some(&triangle()), None, X, 0.875),
            (0.75, 1., X, POINT)
        );
    }

    #[test]
    fn world_space_triangle_winding_keeps_bullet_rounding() {
        let mut face = triangle();
        // The transformed vertices collapse to a point in single precision.
        // Crossing in object space would turn this into a rejected back face.
        face.scale[0] = -2.;
        face.origin = [1.0e9; 3];
        assert_eq!(face.normal(), ZERO);
        assert_eq!(sweep(Some(&face), None, Z, 0.25), (0.25, 1., Z, POINT));
    }

    #[test]
    fn malformed_hits_neither_poison_contact_slots_nor_shorten_sweeps() {
        for normal in [ZERO, [f32::NAN, 0., 1.], [0., f32::INFINITY, 0.]] {
            assert_eq!(contact(None, normal, POINT), None);
            assert_eq!(sweep(None, None, normal, 0.2), (0.75, 0.875, ZERO, ZERO));
        }
        for fraction in [f32::NAN, f32::INFINITY, -0.01, 1.001] {
            assert_eq!(sweep(None, None, Z, fraction), (0.75, 0.875, ZERO, ZERO));
        }
        let collapsed = ContactFace {
            vertices: [ZERO; 3],
            rotation: HALF_TURN,
        };

        assert_eq!(
            contact(Some(&collapsed), Z, POINT),
            Some(Plane {
                normal: Z,
                point: POINT
            })
        );
    }

    #[test]
    fn nearest_primitive_clears_previous_face_and_preserves_explicit_ids() {
        assert_eq!(ray(0.8, 1., X, Some(37)), Some(37));
        assert_eq!(ray(0.2, 0.8, Y, None), Some(0));
        for invalid in [0.9, -0.1, f32::NAN] {
            assert_eq!(ray(invalid, 0.2, Z, None), None);
        }
        assert_eq!(ray(0.2, 0.2, Z, Some(-1)), Some(-1));
    }
}
