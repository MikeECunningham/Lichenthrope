/*
Bullet Continuous Collision Detection and Physics Library
Copyright (c) 2003-2009 Erwin Coumans  http://bulletphysics.org

This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
*/

//! Altered Rust port of Bullet 2.89 btConvexTriangleMeshShape.cpp and
//! John McCutchan's btShapeHull.cpp. The mesh interface owns index decoding
//! and the hull library triangulates the sampled support points.

use super::{
    collision::{cross, dot, sub},
    compound::diagonalize,
    shapes::{LARGE, Transform, Vector, add, direction, scale, vector},
};
use std::{ffi::c_void, slice};

type V = [f32; 3];
const ZERO: V = [0.; 3];
const SIXTH: f32 = 1. / 6.;
type Triangle = [Vector; 3];
type Visit = unsafe extern "C" fn(*mut c_void, &Triangle);
type Walk = unsafe extern "C" fn(*const c_void, *mut c_void, Visit);

// The C++ visitor is synchronous and stack-allocated. The closure contains
// pass-local state only and no pointer to a triangle survives its callback.
unsafe fn triangles<F: FnMut(&Triangle)>(mesh: *const c_void, walk: Walk, mut visit: F) {
    unsafe extern "C" fn call<F: FnMut(&Triangle)>(raw: *mut c_void, tri: &Triangle) {
        let f = unsafe { &mut *raw.cast::<F>() };
        f(tri);
    }
    unsafe { walk(mesh, (&raw mut visit).cast(), call::<F>) };
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_mesh_support(
    mesh: *const c_void,
    walk: Walk,
    dirs: *const Vector,
    out: *mut Vector,
    count: i32,
    batch: i32,
) {
    for j in 0..count.max(0) as usize {
        let d = unsafe { (*dirs.add(j)).0 };
        let d = if batch != 0 { d } else { direction(d, 0.0001) };
        let mut best = vector(ZERO);
        let mut score = -LARGE;
        let select = |tri: &Triangle| {
            for &point in tri {
                let value = dot(d, point.0);
                if value > score {
                    score = value;
                    best = point;
                }
            }
        };
        unsafe {
            triangles(mesh, walk, select);
            out.add(j).write(best);
        }
    }
}

#[derive(Default)]
struct Center {
    reference: Option<V>,
    sum: V,
    volume6: f32,
}

impl Center {
    fn add(&mut self, tri: &Triangle) {
        let [a, b, c] = tri.map(|v| v.0);
        let Some(r) = self.reference else {
            self.reference = Some(a);
            return;
        };
        let volume = dot(sub(a, r), cross(sub(b, r), sub(c, r))).abs();
        let vertices = add(add(add(a, b), c), r);
        self.sum = add(self.sum, scale(vertices, 0.25 * volume));
        self.volume6 += volume;
    }
    fn finish(self) -> (V, f32) {
        let center = if self.volume6 > 0. {
            scale(self.sum, 1. / self.volume6)
        } else {
            self.reference.unwrap_or(ZERO)
        };
        (center, self.volume6 * SIXTH)
    }
}

// Integral about the center for one tetrahedron. Bullet accumulates the
// absolute volume, including when adjacent faces have opposite winding.
fn integrate(sum: &mut [V; 3], tri: &Triangle, center: V) {
    let [a, b, c] = tri.map(|p| sub(p.0, center));
    let neg_volume = -dot(a, cross(b, c)).abs() * SIXTH;
    let mut inertia = [ZERO; 3];
    for j in 0..3 {
        for k in 0..=j {
            let diagonal = a[j] * a[k] + b[j] * b[k] + c[j] * c[k];
            let mixed =
                a[j] * b[k] + a[k] * b[j] + a[j] * c[k] + a[k] * c[j] + b[j] * c[k] + b[k] * c[j];
            let value = neg_volume * (0.1 * diagonal + 0.05 * mixed);
            inertia[j][k] = value;
            inertia[k][j] = value;
        }
    }
    let [x, y, z] = [-inertia[0][0], -inertia[1][1], -inertia[2][2]];
    inertia[0][0] = y + z;
    inertia[1][1] = z + x;
    inertia[2][2] = x + y;
    for i in 0..3 {
        sum[i] = add(sum[i], inertia[i]);
    }
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_mesh_principal(
    mesh: *const c_void,
    walk: Walk,
    t: &mut Transform,
    out: &mut Vector,
) -> f32 {
    let mut pass = Center::default();
    unsafe { triangles(mesh, walk, |tri| pass.add(tri)) };
    let (center, volume) = pass.finish();
    let mut tensor = [ZERO; 3];
    unsafe { triangles(mesh, walk, |tri| integrate(&mut tensor, tri, center)) };
    let (basis, diagonal) = diagonalize(tensor);
    t.origin = vector(center);
    t.rows = basis.map(vector);
    *out = vector(scale(diagonal, 1. / volume));
    volume
}

type Support = unsafe extern "C" fn(*const c_void, &Vector, &mut Vector);
type PreferredCount = unsafe extern "C" fn(*const c_void) -> i32;
type Preferred = unsafe extern "C" fn(*const c_void, i32, &mut Vector);
type Build = unsafe extern "C" fn(*mut c_void, *const Vector, u32) -> i32;
const LOW: usize = 42;
const HIGH: usize = 256;
const CAPACITY: usize = HIGH + 20;

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_shape_sample_hull(
    shape: *const c_void,
    support: Support,
    count: PreferredCount,
    preferred: Preferred,
    dirs: *const Vector,
    highres: i32,
    ctx: *mut c_void,
    build: Build,
) -> i32 {
    let n = if highres != 0 { HIGH } else { LOW };
    let directions = unsafe { slice::from_raw_parts(dirs, n) };
    let mut points = [vector(ZERO); CAPACITY];
    for (d, p) in directions.iter().zip(&mut points) {
        unsafe { support(shape, d, p) };
    }
    let extra = unsafe { count(shape) }.max(0) as usize;
    if extra > CAPACITY - n {
        // A custom shape exceeding Bullet's fixed scratch buffer cannot
        // supply a valid sample list. Preserve the caller's previous hull.
        return 0;
    }
    for i in 0..extra {
        let mut d = vector(ZERO);
        unsafe {
            preferred(shape, i as i32, &mut d);
            support(shape, &d, &mut points[n + i]);
        }
    }
    unsafe { build(ctx, points.as_ptr(), (n + extra) as u32) }
}

#[cfg(test)]
mod tests {
    use super::*;
    const X: V = [1., 0., 0.];
    const Y: V = [0., 1., 0.];
    const Z: V = [0., 0., 1.];

    unsafe extern "C" fn walk(raw: *const c_void, ctx: *mut c_void, visit: Visit) {
        let mesh = unsafe { &*raw.cast::<[Triangle; 4]>() };
        for tri in mesh {
            unsafe { visit(ctx, tri) };
        }
    }

    fn tetrahedron() -> [Triangle; 4] {
        [[ZERO, Y, X], [ZERO, X, Z], [ZERO, Z, Y], [X, Y, Z]].map(|tri| tri.map(vector))
    }

    #[test]
    fn support_keeps_first_tie_and_uses_distinct_batch_threshold() {
        let mesh = tetrahedron();
        let raw = (&raw const mesh).cast();
        let dirs = [vector([0., 0.001, 0.]), vector([1., 1., 0.])];
        let mut hits = [vector(ZERO); 2];
        unsafe { lich_mesh_support(raw, walk, dirs.as_ptr(), hits.as_mut_ptr(), 2, 0) };
        assert_eq!(hits[0].0, X);
        assert_eq!(hits[1].0, Y);
        unsafe { lich_mesh_support(raw, walk, dirs.as_ptr(), hits.as_mut_ptr(), 2, 1) };
        assert_eq!(hits[0].0, Y);
        assert_eq!(hits[1].0, Y);
    }

    #[test]
    fn unit_tetrahedron_has_correct_volume_center_and_principal_moments() {
        let mesh = tetrahedron();
        let mut t = Transform {
            rows: [vector(ZERO); 3],
            origin: vector(ZERO),
        };
        let mut inertia = vector(ZERO);
        let volume =
            unsafe { lich_mesh_principal((&raw const mesh).cast(), walk, &mut t, &mut inertia) };
        assert_eq!(volume, SIXTH);
        assert_eq!(t.origin.0, [0.25; 3]);
        let mut values = inertia.0;
        values.sort_by(f32::total_cmp);
        for (actual, expected) in values.into_iter().zip([0.0625, 0.0625, 0.1]) {
            assert!((actual - expected).abs() < 1e-6);
        }
    }

    #[test]
    fn zero_volume_center_uses_first_mesh_point() {
        let mut pass = Center::default();
        let tri = [X, Y, ZERO].map(vector);
        pass.add(&tri);
        pass.add(&tri);
        assert_eq!(pass.finish(), (X, 0.));
    }

    fn sample(highres: i32, extra: i32) -> (i32, Vec<V>) {
        unsafe extern "C" fn support(_: *const c_void, d: &Vector, p: &mut Vector) {
            *p = vector(add(d.0, X));
        }
        unsafe extern "C" fn count(raw: *const c_void) -> i32 {
            unsafe { *raw.cast::<i32>() }
        }
        unsafe extern "C" fn preferred(_: *const c_void, i: i32, d: &mut Vector) {
            *d = vector([300. + i as f32, 1., 2.]);
        }
        unsafe extern "C" fn build(raw: *mut c_void, points: *const Vector, n: u32) -> i32 {
            let result = unsafe { &mut *raw.cast::<Vec<V>>() };
            result.extend(
                unsafe { slice::from_raw_parts(points, n as usize) }
                    .iter()
                    .map(|p| p.0),
            );
            1
        }
        let dirs: [Vector; HIGH] = std::array::from_fn(|i| vector([i as f32, 0., 0.]));
        let mut result = Vec::new();
        let status = unsafe {
            lich_shape_sample_hull(
                (&raw const extra).cast(),
                support,
                count,
                preferred,
                dirs.as_ptr(),
                highres,
                (&raw mut result).cast(),
                build,
            )
        };
        (status, result)
    }

    #[test]
    fn preferred_directions_follow_the_regular_support_samples() {
        for (highres, n) in [(0, LOW), (1, HIGH)] {
            let (ok, points) = sample(highres, 2);
            assert_eq!(ok, 1);
            assert_eq!(points.len(), n + 2);
            assert_eq!(points[0], X);
            assert_eq!(points[n - 1], [n as f32, 0., 0.]);
            assert_eq!(points[n..], [[301., 1., 2.], [302., 1., 2.]]);
        }
    }

    #[test]
    fn oversized_custom_shape_does_not_overrun_sample_buffer() {
        let (ok, points) = sample(1, 21);
        assert_eq!(ok, 0);
        assert!(points.is_empty());
    }
}
