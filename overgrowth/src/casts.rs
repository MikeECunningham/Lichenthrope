/*
Bullet Continuous Collision Detection and Physics Library
Copyright (c) 2003-2006 Erwin Coumans  http://continuousphysics.com/Bullet/

This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
*/

//! Altered Rust port of Bullet 2.89's btSubSimplexConvexCast, btGjkConvexCast,
//! btContinuousConvexCollision and btRaycastCallback. Only the adapters
//! handle native shape lifetimes and debug callbacks.

pub(super) use super::dynamics::Transform;
use super::dynamics::{self, Vector};
use crate::collision::{cross, dot, sub};
use std::array::from_fn;

#[path = "world_query.rs"]
pub(super) mod world_query;

use super::bullet_abi;
#[path = "cast_api.rs"]
pub(super) mod api;

type V = [f32; 3];
const ZERO: V = [0.; 3];
const EPS2: f32 = f32::EPSILON * f32::EPSILON;
const RADIUS: f32 = 0.001;

#[derive(Default, Clone, Copy)]
struct Sample {
    normal: V,
    point: V,
    distance: f32,
}

fn length(v: V) -> f32 {
    dot(v, v).sqrt()
}
fn scale(v: V, k: f32) -> V {
    v.map(|x| x * k)
}
fn unit(v: V) -> V {
    scale(v, 1. / length(v))
}
fn negate(v: V) -> V {
    v.map(|x| -x)
}
fn add(a: V, b: V) -> V {
    from_fn(|i| a[i] + b[i])
}
fn interpolate(from: V, to: V, t: f32) -> V {
    from_fn(|i| (1. - t) * from[i] + t * to[i])
}

impl Transform {
    fn column(&self, i: usize) -> V {
        from_fn(|j| self.basis[j].xyz[i])
    }
    fn rotate(&self, v: V) -> V {
        self.basis.map(|row| dot(row.xyz, v))
    }
    fn inverse_rotate(&self, v: V) -> V {
        from_fn(|i| dot(self.column(i), v))
    }
    fn point(&self, v: V) -> V {
        add(self.rotate(v), self.origin.xyz)
    }

    // Form inverse(self) * other before transforming the support point.
    // Reassociating the two transforms changes near-plane hit times.
    fn relative(&self, other: &Self) -> Self {
        let rows = from_fn(|i| {
            let row = self.column(i);
            Vector::new(from_fn(|j| dot(row, other.column(j))))
        });
        let offset = add(
            self.inverse_rotate(other.origin.xyz),
            self.inverse_rotate(negate(self.origin.xyz)),
        );
        Self {
            basis: rows,
            origin: Vector::new(offset),
        }
    }
}

struct Advance {
    fraction: f32,
    normal: V,
    accepted: bool,
}

fn cast_simplex(
    mut support: impl FnMut(usize, V) -> V,
    mut closest: impl FnMut(V, V, V) -> Option<V>,
    from_a: &Transform,
    to_a: &V,
    from_b: &Transform,
    to_b: &V,
    allowed: f32,
    epsilon: f32,
    mut remaining: i32,
) -> Option<Advance> {
    let basis = [from_a, from_b];
    let mut vertices = |positions: [V; 2], direction: V| -> [V; 2] {
        from_fn(|i| {
            let v = if i == 0 { negate(direction) } else { direction };
            let local = support(i, basis[i].inverse_rotate(v));
            add(basis[i].rotate(local), positions[i])
        })
    };
    let from = [from_a.origin.xyz, from_b.origin.xyz];
    let to = [*to_a, *to_b];
    let relative = sub(sub(to[0], from[0]), sub(to[1], from[1]));
    let mut positions = from;
    let [a, b] = vertices(positions, relative);
    let mut direction = sub(a, b);
    let mut distance2 = dot(direction, direction);
    let mut normal = ZERO;
    let mut fraction = 0.;
    while distance2 > epsilon && remaining != 0 {
        remaining = remaining.wrapping_sub(1);
        let [a, b] = vertices(positions, direction);
        let w = sub(a, b);
        let separation = dot(direction, w);
        if fraction > 1. {
            return None;
        }
        if separation > 0. {
            let speed = dot(direction, relative);
            if speed >= -EPS2 {
                return None;
            }
            fraction -= separation / speed;
            positions = from_fn(|i| interpolate(from[i], to[i], fraction));
            normal = direction;
        }
        // Keep this iteration's support vertices after moving the origins.
        let Some(next) = closest(w, a, b) else {
            break;
        };
        direction = next;
        distance2 = dot(direction, direction);
    }
    let normal = if dot(normal, normal) >= EPS2 {
        unit(normal)
    } else {
        ZERO
    };
    // A late rejection still updates fraction and normal. Keep Bullet's
    // unordered comparison for a non-finite allowed penetration.
    Some(Advance {
        fraction,
        normal,
        accepted: !(dot(normal, relative) >= -allowed),
    })
}

fn cast_gjk(
    mut closest: impl FnMut(i32, f32, &V, &V) -> Option<Sample>,
    from_a: &V,
    to_a: &V,
    from_b: &V,
    to_b: &V,
    allowed: impl Fn() -> f32,
) -> Option<Sample> {
    let motion = sub(sub(*to_a, *from_a), sub(*to_b, *from_b));
    let mut hit = closest(0, 0., from_a, from_b)?;
    let mut time = 0.;
    let mut steps = 0;
    while hit.distance > RADIUS {
        steps += 1;
        if steps > 32 {
            return None;
        }
        let next = time - hit.distance / dot(motion, hit.normal);
        if outside_step(next, time) {
            return None;
        }
        time = next;
        let a = interpolate(*from_a, *to_a, time);
        let b = interpolate(*from_b, *to_b, time);
        hit = closest(steps, time, &a, &b)?;
        if hit.distance < 0. {
            return Some(Sample {
                distance: time,
                ..hit
            });
        }
    }
    if dot(hit.normal, motion) >= -allowed() {
        return None;
    }
    Some(Sample {
        distance: time,
        ..hit
    })
}

// Keep the strict C++ comparisons for unordered time values.
#[allow(clippy::manual_range_contains)]
fn outside_step(next: f32, previous: f32) -> bool {
    next > 1. || next < 0. || next <= previous
}

fn cast_plane(
    support: impl FnOnce(V) -> V,
    convex: &Transform,
    plane: &Transform,
    normal: &V,
    constant: f32,
) -> Sample {
    let in_plane = plane.relative(convex);
    let in_convex = convex.relative(plane);
    let point = support(in_convex.rotate(negate(*normal)));
    let vertex = in_plane.point(point);
    let distance = dot(*normal, vertex) - constant;
    Sample {
        point: plane.point(sub(vertex, scale(*normal, distance))),
        normal: plane.rotate(*normal),
        distance,
    }
}

trait MotionQuery {
    fn closest(&mut self, a: &Transform, b: &Transform, time: f32) -> Option<Sample>;
    fn trace(&mut self, code: i32, step: i32, point: V);
    fn allowed(&self) -> f32;
}

fn cast_continuous(
    query: &mut impl MotionQuery,
    from_a: &Transform,
    to_a: &Transform,
    from_b: &Transform,
    to_b: &Transform,
    radius_a: f32,
    radius_b: f32,
) -> Option<Sample> {
    let (linear_a, angular_a) = dynamics::kinematic_velocity(from_a, to_a, 1.);
    let (linear_b, angular_b) = dynamics::kinematic_velocity(from_b, to_b, 1.);
    let angular = length(angular_a) * radius_a + length(angular_b) * radius_b;
    let motion = sub(linear_b, linear_a);
    if length(motion) + angular == 0. {
        return None;
    }
    let mut hit = query.closest(from_a, from_b, 0.)?;
    let mut gap = hit.distance + query.allowed();
    if dot(motion, hit.normal) + angular <= f32::EPSILON {
        return None;
    }
    let mut time = 0.;
    let mut steps = 0;
    while gap > RADIUS {
        query.trace(0, steps, hit.point);
        let speed = dot(motion, hit.normal) + angular;
        if speed <= f32::EPSILON {
            return None;
        }
        let next = time + gap / speed;
        if outside_step(next, time) {
            return None;
        }
        time = next;
        // Integrate from the *initial* pose each time to avoid accumulating
        // roundoff through the successive conservative advances.
        let a = dynamics::integrate(*from_a, linear_a, angular_a, time);
        let b = dynamics::integrate(*from_b, linear_b, angular_b, time);
        let Some(next_hit) = query.closest(&a, &b, time) else {
            query.trace(-1, steps, hit.point);
            return None;
        };
        hit = next_hit;
        steps += 1;
        if steps > 64 {
            query.trace(-2, steps, hit.point);
            return None;
        }
        gap = hit.distance + query.allowed();
    }
    Some(Sample {
        distance: time,
        ..hit
    })
}

fn cast_ray(
    triangle: &[Vector; 3],
    from: &V,
    to: &V,
    flags: u32,
    limit: f32,
    out: &mut Sample,
) -> i32 {
    let [a, b, c] = triangle.map(|v| v.xyz);
    let normal = cross(sub(b, a), sub(c, a));
    let plane = dot(a, normal);
    let left = dot(normal, *from) - plane;
    let right = dot(normal, *to) - plane;
    if left * right >= 0. || (flags & 1 != 0 && left <= 0.) {
        return 0;
    }
    let fraction = left / (left - right);
    if fraction < limit {
        let tolerance = dot(normal, normal) * -0.0001;
        let point = interpolate(*from, *to, fraction);
        let [x, y, z] = [a, b, c].map(|p| sub(p, point));
        if dot(cross(x, y), normal) >= tolerance
            && dot(cross(y, z), normal) >= tolerance
            && dot(cross(z, x), normal) >= tolerance
        {
            let axis = unit(normal);
            out.normal = if flags & 2 == 0 && left <= 0. {
                negate(axis)
            } else {
                axis
            };
            out.distance = fraction;
            return 1;
        }
    }
    0
}

fn cast_triangle(normal: &mut V, fraction: f32, limit: f32) -> i32 {
    if dot(*normal, *normal) > 0.0001 && fraction < limit {
        *normal = unit(*normal);
        1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const X: V = [1., 0., 0.];
    const Y: V = [0., 1., 0.];
    const Z: V = [0., 0., 1.];

    fn vec3(v: V) -> Vector {
        Vector::new(v)
    }

    fn translated(v: V) -> Transform {
        Transform {
            basis: [X, Y, Z].map(vec3),
            origin: vec3(v),
        }
    }

    #[test]
    fn ray_backface_policy_and_closest_limit() {
        let tri = [ZERO, X, Y].map(vec3);
        let a = [0.25, 0.25, -1.];
        let b = [0.25, 0.25, 3.];
        let mut hit = Sample::default();
        assert_eq!(cast_ray(&tri, &a, &b, 0, 1., &mut hit), 1);
        assert_eq!(hit.distance, 0.25);
        assert_eq!(hit.normal, negate(Z));
        assert_eq!(cast_ray(&tri, &a, &b, 2, 1., &mut hit), 1);
        assert_eq!(hit.normal, Z);
        assert_eq!(cast_ray(&tri, &a, &b, 1, 1., &mut hit), 0);
        assert_eq!(cast_ray(&tri, &a, &b, 0, 0.25, &mut hit), 0);
        assert_eq!(cast_ray(&tri, &b, &a, 1, 1., &mut hit), 1);
        assert_eq!(hit.distance, 0.75);
    }

    #[test]
    fn ray_edge_tolerance_excludes_coplanar_endpoints() {
        let tri = [ZERO, X, Y].map(vec3);
        let cast = |x, end| {
            cast_ray(
                &tri,
                &[x, 0.5, 1.],
                &[x, 0.5, end],
                0,
                1.,
                &mut Sample::default(),
            )
        };
        assert_eq!(cast(-0.0001, -1.), 1);
        assert_eq!(cast(-0.00011, -1.), 0);
        assert_eq!(cast(0., 0.), 0);
    }

    #[test]
    fn triangle_sweep_normalizes_only_accepted_normals() {
        let mut normal = [0., 2., 0.];
        assert_eq!(cast_triangle(&mut normal, 0.5, 0.5), 0);
        assert_eq!(normal, [0., 2., 0.]);
        assert_eq!(cast_triangle(&mut normal, 0.5, 0.6), 1);
        assert_eq!(normal, Y);
        assert_eq!(cast_triangle(&mut [0., 0.009, 0.], 0., 1.), 0);
    }

    #[test]
    fn plane_contact_projects_support_in_plane_space() {
        let hit = cast_plane(unit, &translated([4., 5., 6.]), &translated(Y), &Y, 0.25);
        assert_eq!(hit.normal, Y);
        assert_eq!(hit.point, [4., 1.25, 6.]);
        assert_eq!(hit.distance, 2.75);
    }

    #[test]
    fn late_simplex_rejection_still_reports_fraction_and_normal() {
        let hit = cast_simplex(
            |_, dir| unit(dir),
            |_, _, _| None,
            &translated(scale(X, 4.)),
            &ZERO,
            &translated(ZERO),
            &ZERO,
            4.,
            EPS2,
            1,
        )
        .unwrap();
        assert!(!hit.accepted);
        assert_eq!(hit.fraction, 0.5);
        assert_eq!(hit.normal, X);
    }

    #[test]
    fn gjk_stops_on_penetration_even_if_motion_is_below_threshold() {
        let hit = cast_gjk(
            |step, _, a, b| {
                Some(Sample {
                    normal: X,
                    point: sub(*a, *b),
                    distance: if step == 0 { 1. } else { -0.125 },
                })
            },
            &scale(X, 2.),
            &ZERO,
            &ZERO,
            &ZERO,
            || 3.,
        )
        .unwrap();
        assert_eq!(hit.point, X);
        assert_eq!(hit.distance, 0.5);
    }

    #[derive(Default)]
    struct Calls {
        queries: i32,
        draws: i32,
        failure: (i32, i32),
        fail_on_advance: bool,
    }

    impl MotionQuery for Calls {
        fn closest(&mut self, _: &Transform, _: &Transform, time: f32) -> Option<Sample> {
            self.queries += 1;
            (time == 0. || !self.fail_on_advance).then_some(Sample {
                normal: Y,
                distance: 0.005,
                ..Sample::default()
            })
        }
        fn trace(&mut self, code: i32, step: i32, _: V) {
            if code == 0 {
                self.draws += 1;
            } else {
                self.failure = (code, step);
            }
        }
        fn allowed(&self) -> f32 {
            0.
        }
    }
    fn continuous(speed: f32, fail_on_advance: bool) -> Calls {
        let mut calls = Calls {
            fail_on_advance,
            ..Calls::default()
        };
        let pose = |distance| Transform {
            basis: [X, Y, Z].map(dynamics::Vector::new),
            origin: dynamics::Vector::new(scale(Y, distance)),
        };
        let hit = cast_continuous(
            &mut calls,
            &pose(0.),
            &pose(0.),
            &pose(0.),
            &pose(speed),
            1.,
            0.,
        );
        assert!(hit.is_none());
        calls
    }

    #[test]
    fn conservative_advancement_distinguishes_missing_contact_from_nonconvergence() {
        assert_eq!(continuous(0., false).queries, 0);
        let missing = continuous(1., true);
        assert_eq!(missing.failure, (-1, 0));
        assert_eq!((missing.queries, missing.draws), (2, 1));
        let stalled = continuous(1., false);
        assert_eq!(stalled.failure, (-2, 65));
        assert_eq!((stalled.queries, stalled.draws), (66, 65));
    }
}
