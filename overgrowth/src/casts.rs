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
//! btContinuousConvexCollision and btRaycastCallback. Native callbacks borrow
//! the shape and simplex objects for a single synchronous query.

use super::dynamics::{self, Transform as MotionPose};
use crate::collision::{cross, dot, sub};
use std::{array::from_fn, ffi::c_void, mem::MaybeUninit};

#[path = "world_query.rs"]
pub(super) mod world_query;

use super::bullet_abi;
#[path = "cast_api.rs"]
pub(super) mod api;

type V = [f32; 3];
const ZERO: V = [0.; 3];
const EPS2: f32 = f32::EPSILON * f32::EPSILON;
const RADIUS: f32 = 0.001;

#[repr(C)]
#[derive(Clone, Copy)]
struct Vector(V, MaybeUninit<f32>);

#[repr(C)]
pub(super) struct Transform {
    rows: [Vector; 3],
    origin: Vector,
}

#[repr(C)]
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
        from_fn(|j| self.rows[j].0[i])
    }
    fn rotate(&self, v: V) -> V {
        self.rows.map(|row| dot(row.0, v))
    }
    fn inverse_rotate(&self, v: V) -> V {
        from_fn(|i| dot(self.column(i), v))
    }
    fn point(&self, v: V) -> V {
        add(self.rotate(v), self.origin.0)
    }

    // Form inverse(self) * other before transforming the support point.
    // Reassociating the two transforms changes near-plane hit times.
    fn relative(&self, other: &Self) -> Self {
        let rows = from_fn(|i| {
            let row = self.column(i);
            Vector(from_fn(|j| dot(row, other.column(j))), MaybeUninit::new(0.))
        });
        let offset = add(
            self.inverse_rotate(other.origin.0),
            self.inverse_rotate(negate(self.origin.0)),
        );
        Self {
            rows,
            origin: Vector(offset, MaybeUninit::new(0.)),
        }
    }
}

type Support = unsafe extern "C" fn(*const c_void, &V, &mut V);
type Closest = unsafe extern "C" fn(*mut c_void, &V, &V, &V, &mut V) -> i32;

#[repr(C)]
struct Simplex {
    shapes: [*const c_void; 2],
    solver: *mut c_void,
    support: Support,
    closest: Closest,
}

impl Simplex {
    unsafe fn vertices(&self, bases: [&Transform; 2], positions: [V; 2], direction: V) -> [V; 2] {
        from_fn(|i| {
            let v = if i == 0 { negate(direction) } else { direction };
            let search = bases[i].inverse_rotate(v);
            let mut local = ZERO;
            unsafe {
                (self.support)(self.shapes[i], &search, &mut local);
            }
            add(bases[i].rotate(local), positions[i])
        })
    }
}

// A late rejection still updates fraction and normal, unlike an early exit.
// Return -1 for this case so the adapter can retain the caller's hit point.
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_cast_simplex(
    simplex: &Simplex,
    from_a: &Transform,
    to_a: &V,
    from_b: &Transform,
    to_b: &V,
    allowed: f32,
    epsilon: f32,
    mut remaining: i32,
    output: &mut Sample,
) -> i32 {
    let basis = [from_a, from_b];
    let from = [from_a.origin.0, from_b.origin.0];
    let to = [*to_a, *to_b];
    let relative = sub(sub(to[0], from[0]), sub(to[1], from[1]));
    let mut positions = from;
    let [a, b] = unsafe { simplex.vertices(basis, positions, relative) };
    let mut direction = sub(a, b);
    let mut distance2 = dot(direction, direction);
    let mut normal = ZERO;
    let mut fraction = 0.;
    while distance2 > epsilon && remaining != 0 {
        remaining = remaining.wrapping_sub(1);
        let [a, b] = unsafe { simplex.vertices(basis, positions, direction) };
        let w = sub(a, b);
        let separation = dot(direction, w);
        if fraction > 1. {
            return 0;
        }
        if separation > 0. {
            let speed = dot(direction, relative);
            if speed >= -EPS2 {
                return 0;
            }
            fraction -= separation / speed;
            positions = from_fn(|i| interpolate(from[i], to[i], fraction));
            normal = direction;
        }
        // Keep this iteration's support vertices after moving the origins.
        let valid = unsafe { (simplex.closest)(simplex.solver, &w, &a, &b, &mut direction) };
        distance2 = if valid != 0 {
            dot(direction, direction)
        } else {
            0.
        };
    }
    output.distance = fraction;
    output.normal = if dot(normal, normal) >= EPS2 {
        unit(normal)
    } else {
        ZERO
    };
    if dot(output.normal, relative) >= -allowed {
        -1
    } else {
        1
    }
}

type LinearQuery = unsafe extern "C" fn(*mut c_void, i32, f32, &V, &V, &mut Sample) -> i32;

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_cast_gjk(
    context: *mut c_void,
    closest: LinearQuery,
    from_a: &V,
    to_a: &V,
    from_b: &V,
    to_b: &V,
    allowed: *const f32,
    out: &mut Sample,
) -> i32 {
    let motion = sub(sub(*to_a, *from_a), sub(*to_b, *from_b));
    let mut hit = Sample::default();
    if unsafe { closest(context, 0, 0., from_a, from_b, &mut hit) } == 0 {
        return 0;
    }
    let mut time = 0.;
    let mut steps = 0;
    while hit.distance > RADIUS {
        steps += 1;
        if steps > 32 {
            return 0;
        }
        let next = time - hit.distance / dot(motion, hit.normal);
        if outside_step(next, time) {
            return 0;
        }
        time = next;
        let a = interpolate(*from_a, *to_a, time);
        let b = interpolate(*from_b, *to_b, time);
        if unsafe { closest(context, steps, time, &a, &b, &mut hit) } == 0 {
            return 0;
        }
        if hit.distance < 0. {
            *out = Sample {
                distance: time,
                ..hit
            };
            return 1;
        }
    }
    if dot(hit.normal, motion) >= -unsafe { *allowed } {
        return 0;
    }
    *out = Sample {
        distance: time,
        ..hit
    };
    1
}

// Keep the strict C++ comparisons for unordered time values.
#[allow(clippy::manual_range_contains)]
fn outside_step(next: f32, previous: f32) -> bool {
    next > 1. || next < 0. || next <= previous
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_cast_plane(
    shape: *const c_void,
    support: Support,
    convex: &Transform,
    plane: &Transform,
    normal: &V,
    constant: f32,
    out: &mut Sample,
) {
    let in_plane = plane.relative(convex);
    let in_convex = convex.relative(plane);
    let mut point = ZERO;
    unsafe {
        support(shape, &in_convex.rotate(negate(*normal)), &mut point);
    }
    let vertex = in_plane.point(point);
    let distance = dot(*normal, vertex) - constant;
    out.point = plane.point(sub(vertex, scale(*normal, distance)));
    out.normal = plane.rotate(*normal);
    out.distance = distance;
}

type MotionQuery =
    unsafe extern "C" fn(*mut c_void, &MotionPose, &MotionPose, f32, &mut Sample) -> i32;
type Trace = unsafe extern "C" fn(*mut c_void, i32, i32, &V);

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_cast_continuous(
    context: *mut c_void,
    closest: MotionQuery,
    trace: Trace,
    from_a: &MotionPose,
    to_a: &MotionPose,
    from_b: &MotionPose,
    to_b: &MotionPose,
    radius_a: f32,
    radius_b: f32,
    allowed: *const f32,
    out: &mut Sample,
) -> i32 {
    let (linear_a, angular_a) = dynamics::kinematic_velocity(from_a, to_a, 1.);
    let (linear_b, angular_b) = dynamics::kinematic_velocity(from_b, to_b, 1.);
    let angular = length(angular_a) * radius_a + length(angular_b) * radius_b;
    let motion = sub(linear_b, linear_a);
    if length(motion) + angular == 0. {
        return 0;
    }
    let mut hit = Sample::default();
    if unsafe { closest(context, from_a, from_b, 0., &mut hit) } == 0 {
        return 0;
    }
    let mut gap = hit.distance + unsafe { *allowed };
    if dot(motion, hit.normal) + angular <= f32::EPSILON {
        return 0;
    }
    let mut time = 0.;
    let mut steps = 0;
    while gap > RADIUS {
        unsafe {
            trace(context, 0, steps, &hit.point);
        }
        let speed = dot(motion, hit.normal) + angular;
        if speed <= f32::EPSILON {
            return 0;
        }
        let next = time + gap / speed;
        if outside_step(next, time) {
            return 0;
        }
        time = next;
        // Integrate from the *initial* pose each time to avoid accumulating
        // roundoff through the successive conservative advances.
        let a = dynamics::integrate(*from_a, linear_a, angular_a, time);
        let b = dynamics::integrate(*from_b, linear_b, angular_b, time);
        if unsafe { closest(context, &a, &b, time, &mut hit) } == 0 {
            unsafe {
                trace(context, -1, steps, &hit.point);
            }
            return 0;
        }
        steps += 1;
        if steps > 64 {
            unsafe {
                trace(context, -2, steps, &hit.point);
            }
            return 0;
        }
        gap = hit.distance + unsafe { *allowed };
    }
    *out = Sample {
        distance: time,
        ..hit
    };
    1
}

#[unsafe(no_mangle)]
extern "C" fn lich_cast_ray(
    triangle: &[Vector; 3],
    from: &V,
    to: &V,
    flags: u32,
    limit: f32,
    out: &mut Sample,
) -> i32 {
    let [a, b, c] = triangle.map(|v| v.0);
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

#[unsafe(no_mangle)]
extern "C" fn lich_cast_triangle(normal: &mut V, fraction: f32, limit: f32) -> i32 {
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
    use std::ptr::{null, null_mut};

    const X: V = [1., 0., 0.];
    const Y: V = [0., 1., 0.];
    const Z: V = [0., 0., 1.];

    fn vec3(v: V) -> Vector {
        Vector(v, MaybeUninit::uninit())
    }

    fn translated(v: V) -> Transform {
        Transform {
            rows: [X, Y, Z].map(vec3),
            origin: vec3(v),
        }
    }

    #[test]
    fn ray_backface_policy_and_closest_limit() {
        let tri = [ZERO, X, Y].map(vec3);
        let a = [0.25, 0.25, -1.];
        let b = [0.25, 0.25, 3.];
        let mut hit = Sample::default();
        assert_eq!(lich_cast_ray(&tri, &a, &b, 0, 1., &mut hit), 1);
        assert_eq!(hit.distance, 0.25);
        assert_eq!(hit.normal, negate(Z));
        assert_eq!(lich_cast_ray(&tri, &a, &b, 2, 1., &mut hit), 1);
        assert_eq!(hit.normal, Z);
        assert_eq!(lich_cast_ray(&tri, &a, &b, 1, 1., &mut hit), 0);
        assert_eq!(lich_cast_ray(&tri, &a, &b, 0, 0.25, &mut hit), 0);
        assert_eq!(lich_cast_ray(&tri, &b, &a, 1, 1., &mut hit), 1);
        assert_eq!(hit.distance, 0.75);
    }

    #[test]
    fn ray_edge_tolerance_excludes_coplanar_endpoints() {
        let tri = [ZERO, X, Y].map(vec3);
        let cast = |x, end| {
            lich_cast_ray(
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
        assert_eq!(lich_cast_triangle(&mut normal, 0.5, 0.5), 0);
        assert_eq!(normal, [0., 2., 0.]);
        assert_eq!(lich_cast_triangle(&mut normal, 0.5, 0.6), 1);
        assert_eq!(normal, Y);
        assert_eq!(lich_cast_triangle(&mut [0., 0.009, 0.], 0., 1.), 0);
    }

    unsafe extern "C" fn unit_sphere(_: *const c_void, dir: &V, out: &mut V) {
        *out = unit(*dir);
    }

    #[test]
    fn plane_contact_projects_support_in_plane_space() {
        let mut hit = Sample::default();
        unsafe {
            lich_cast_plane(
                null(),
                unit_sphere,
                &translated([4., 5., 6.]),
                &translated(Y),
                &Y,
                0.25,
                &mut hit,
            );
        }
        assert_eq!(hit.normal, Y);
        assert_eq!(hit.point, [4., 1.25, 6.]);
        assert_eq!(hit.distance, 2.75);
    }

    #[test]
    fn late_simplex_rejection_still_reports_fraction_and_normal() {
        unsafe extern "C" fn stop(_: *mut c_void, _: &V, _: &V, _: &V, _: &mut V) -> i32 {
            0
        }
        let simplex = Simplex {
            shapes: [null(); 2],
            solver: null_mut(),
            support: unit_sphere,
            closest: stop,
        };
        let mut hit = Sample::default();
        let code = unsafe {
            lich_cast_simplex(
                &simplex,
                &translated(scale(X, 4.)),
                &ZERO,
                &translated(ZERO),
                &ZERO,
                4.,
                EPS2,
                1,
                &mut hit,
            )
        };
        assert_eq!(code, -1);
        assert_eq!(hit.distance, 0.5);
        assert_eq!(hit.normal, X);
    }

    #[test]
    fn gjk_stops_on_penetration_even_if_motion_is_below_threshold() {
        unsafe extern "C" fn query(
            _: *mut c_void,
            step: i32,
            _: f32,
            a: &V,
            b: &V,
            hit: &mut Sample,
        ) -> i32 {
            hit.normal = X;
            hit.point = sub(*a, *b);
            hit.distance = if step == 0 { 1. } else { -0.125 };
            1
        }
        let mut hit = Sample::default();
        let code = unsafe {
            lich_cast_gjk(
                null_mut(),
                query,
                &scale(X, 2.),
                &ZERO,
                &ZERO,
                &ZERO,
                &3.,
                &mut hit,
            )
        };
        assert_eq!(code, 1);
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

    fn continuous(speed: f32, fail_on_advance: bool) -> Calls {
        unsafe extern "C" fn query(
            ctx: *mut c_void,
            _: &MotionPose,
            _: &MotionPose,
            time: f32,
            hit: &mut Sample,
        ) -> i32 {
            let calls = unsafe { &mut *ctx.cast::<Calls>() };
            calls.queries += 1;
            hit.normal = Y;
            hit.distance = 0.005;
            i32::from(time == 0. || !calls.fail_on_advance)
        }
        unsafe extern "C" fn trace(ctx: *mut c_void, code: i32, step: i32, _: &V) {
            let calls = unsafe { &mut *ctx.cast::<Calls>() };
            if code == 0 {
                calls.draws += 1;
            } else {
                calls.failure = (code, step);
            }
        }
        let mut calls = Calls {
            fail_on_advance,
            ..Calls::default()
        };
        let pose = |distance| MotionPose {
            basis: [X, Y, Z].map(dynamics::Vector::new),
            origin: dynamics::Vector::new(scale(Y, distance)),
        };
        let code = unsafe {
            lich_cast_continuous(
                (&raw mut calls).cast(),
                query,
                trace,
                &pose(0.),
                &pose(0.),
                &pose(0.),
                &pose(speed),
                1.,
                0.,
                &0.,
                &mut Sample::default(),
            )
        };
        assert_eq!(code, 0);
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
