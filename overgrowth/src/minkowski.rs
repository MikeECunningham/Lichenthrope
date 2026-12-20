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

//! Altered port of Bullet 2.89 btMinkowskiPenetrationDepthSolver.cpp.
//! The 42 unit-sphere samples are shared read-only. Extra axes supplied by
//! a shape belong to this query, including when several workers run GJK.

use super::shapes::{LARGE, Transform, Vector, add, scale, vector};
use crate::collision::{dot, sub};
use std::{array::from_fn, ffi::c_void};

type V = [f32; 3];
const SAMPLES: usize = 42;
const LIMIT: usize = SAMPLES + 2 * 10;
const ZERO: V = [0.; 3];

#[repr(C)]
struct Shape {
    object: *const c_void,
    preferred: unsafe extern "C" fn(*const c_void, i32, &mut Vector),
    support: unsafe extern "C" fn(*const c_void, *const Vector, *mut Vector, i32),
    count: i32,
    margin: f32,
}

type Closest = unsafe extern "C" fn(*mut c_void, &Vector, &Vector, &mut Vector, &mut f32) -> bool;

fn rotate(t: &Transform, v: V) -> V {
    t.rows.map(|row| dot(row.0, v))
}
fn local(t: &Transform, n: V) -> V {
    from_fn(|i| dot(n, from_fn(|j| t.rows[j].0[i])))
}

fn samples(
    fixed: &[Vector; SAMPLES],
    transforms: [&Transform; 2],
    shapes: &[Shape; 2],
    directions: &mut [V; LIMIT],
) -> Option<usize> {
    for (target, sample) in directions.iter_mut().zip(fixed) {
        *target = sample.0;
    }
    let mut count = SAMPLES;
    for (shape, transform) in shapes.iter().zip(transforms) {
        for i in 0..shape.count {
            let dest = directions.get_mut(count)?;
            let mut axis = vector(ZERO);
            unsafe { (shape.preferred)(shape.object, i, &mut axis) };
            *dest = rotate(transform, axis.0);
            count += 1;
        }
    }
    Some(count)
}

fn estimate(
    directions: &[V],
    transforms: [&Transform; 2],
    shapes: &[Shape; 2],
    planar: bool,
) -> Option<(V, f32)> {
    let mut query = [vector(ZERO); LIMIT];
    let mut points = [[vector(ZERO); LIMIT]; 2];
    for (i, shape) in shapes.iter().enumerate() {
        for (q, &direction) in query.iter_mut().zip(directions) {
            // Project to the plane only after both 3D support queries.
            let axis = if i == 0 {
                scale(direction, -1.)
            } else {
                direction
            };
            *q = vector(local(transforms[i], axis));
        }
        unsafe {
            (shape.support)(
                shape.object,
                query.as_ptr(),
                points[i].as_mut_ptr(),
                directions.len() as i32,
            )
        };
    }
    let mut depth = LARGE;
    let mut best = ZERO;
    for (i, &dir) in directions.iter().enumerate() {
        let mut n = dir;
        if planar {
            n[2] = 0.;
        }
        // The reference compares a single-precision dot with a double literal.
        if f64::from(dot(n, n)) > 0.01 {
            let [a, b] = from_fn(|j| {
                let t = transforms[j];
                let mut point = add(rotate(t, points[j][i].0), t.origin.0);
                if planar {
                    point[2] = 0.;
                }
                point
            });
            let projection = dot(n, sub(b, a));
            if projection < depth {
                depth = projection;
                best = n;
            }
        }
    }
    if depth < 0. {
        return None;
    }
    Some((best, depth + (0.5 + (shapes[0].margin + shapes[1].margin))))
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_minkowski_penetration(
    fixed: &[Vector; SAMPLES],
    shapes: &[Shape; 2],
    a: &Transform,
    b: &Transform,
    planar: bool,
    context: *mut c_void,
    closest: Closest,
    normal: *mut Vector,
    point_a: *mut Vector,
    point_b: *mut Vector,
) -> bool {
    let mut directions = [ZERO; LIMIT];
    let Some(n) = samples(fixed, [a, b], shapes, &mut directions) else {
        return false;
    };
    let Some((axis, offset)) = estimate(&directions[..n], [a, b], shapes, planar) else {
        return false;
    };
    let origin = vector(add(a.origin.0, scale(axis, offset)));
    let mut witness = vector(ZERO);
    let mut distance = 0.;
    if !unsafe {
        closest(
            context,
            &origin,
            &vector(scale(axis, -1.)),
            &mut witness,
            &mut distance,
        )
    } {
        return false;
    }
    // Preserve the caller's input/output arguments on either failure path.
    unsafe {
        point_a.write(vector(sub(witness.0, scale(axis, offset - distance))));
        point_b.write(witness);
        normal.write(vector(axis));
    }
    true
}

#[path = "minkowski_api.rs"]
pub(super) mod api;

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr;

    const X: V = [1., 0., 0.];
    const Y: V = [0., 1., 0.];
    const Z: V = [0., 0., 1.];

    fn transform(origin: V) -> Transform {
        Transform {
            rows: [X, Y, Z].map(vector),
            origin: vector(origin),
        }
    }

    fn shape() -> Shape {
        unsafe extern "C" fn preferred(_: *const c_void, _: i32, out: &mut Vector) {
            *out = vector(X);
        }
        unsafe extern "C" fn support(
            _: *const c_void,
            axes: *const Vector,
            out: *mut Vector,
            count: i32,
        ) {
            unsafe { ptr::copy_nonoverlapping(axes, out, count as usize) };
        }
        Shape {
            object: ptr::null(),
            preferred,
            support,
            count: 1,
            margin: 0.125,
        }
    }

    #[test]
    fn local_samples_follow_each_transform_and_do_not_mutate_the_sphere() {
        let fixed = [vector(Z); SAMPLES];
        let mut rotated = transform(ZERO);
        rotated.rows = [scale(Y, -1.), X, Z].map(vector);
        let mut dirs = [ZERO; LIMIT];
        let total = samples(
            &fixed,
            [&rotated, &transform(ZERO)],
            &[shape(), shape()],
            &mut dirs,
        );
        assert_eq!(total, Some(SAMPLES + 2));
        assert_eq!(dirs[SAMPLES..SAMPLES + 2], [Y, X]);
        assert!(fixed.iter().all(|n| n.0 == Z));
    }

    #[test]
    fn planar_search_skips_poles_and_preserves_the_shortened_normal() {
        let axes = [Z, [0.5, 0., 0.75]];
        let a = transform(ZERO);
        let b = transform([0., 0., 10.]);
        let result = estimate(&axes, [&a, &b], &[shape(), shape()], true);
        assert_eq!(result, Some(([0.5, 0., 0.], 1.25)));
    }

    #[test]
    fn displaced_gjk_corrects_the_witness_and_misses_leave_outputs_unchanged() {
        unsafe extern "C" fn closest(
            ctx: *mut c_void,
            origin: &Vector,
            axis: &Vector,
            point: &mut Vector,
            depth: &mut f32,
        ) -> bool {
            unsafe { *ctx.cast::<[V; 2]>() = [origin.0, axis.0] };
            *point = vector([2., -4., 1.]);
            *depth = 0.25;
            true
        }
        let mut seen = [ZERO; 2];
        let mut points = [vector(Y), vector(Z), vector(Y)];
        let mut solve = |offset: f32, seen: &mut [V; 2]| {
            let [n, a, b] = &mut points;
            unsafe {
                lich_minkowski_penetration(
                    &[vector(Y); SAMPLES],
                    &[shape(), shape()],
                    &transform(ZERO),
                    &transform([offset, 0., 0.]),
                    false,
                    ptr::from_mut(seen).cast(),
                    closest,
                    n,
                    a,
                    b,
                )
            }
        };
        assert!(!solve(-3., &mut seen));
        assert_eq!(seen, [ZERO; 2]);
        assert!(solve(-1.5, &mut seen));
        assert_eq!(seen, [[1.25, 0., 0.], [-1., 0., 0.]]);
        assert_eq!(points.map(|v| v.0), [X, [1., -4., 1.], [2., -4., 1.]]);
    }
}
