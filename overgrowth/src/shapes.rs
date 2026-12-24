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
//! Altered Rust port of Bullet 2.89's convex shape support, projection,
//! inertia and bounds routines. All shape data is borrowed for one call.
//! The adapter keeps virtual dispatch, ownership and public layouts in Bullet.

use crate::collision::{dot, sub};
use std::{array::from_fn, ffi::c_void, mem::MaybeUninit, slice};

type V = [f32; 3];
const ZERO: V = [0.; 3];
const X: V = [1., 0., 0.];
const EPS2: f32 = f32::EPSILON * f32::EPSILON;
pub(super) const LARGE: f32 = 1e18;

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct Vector(pub(super) V, MaybeUninit<f32>);
impl Vector {
    pub(super) const fn new(xyz: V) -> Self {
        vector(xyz)
    }
}

pub(super) const fn vector(v: V) -> Vector {
    Vector(v, MaybeUninit::new(0.))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub(crate) struct Transform {
    pub(super) rows: [Vector; 3],
    pub(super) origin: Vector,
}

impl Transform {
    fn point(&self, p: V) -> V {
        from_fn(|i| dot(self.rows[i].0, p) + self.origin.0[i])
    }
    fn axis(&self, d: V) -> V {
        from_fn(|i| dot(from_fn(|j| self.rows[j].0[i]), d))
    }
    fn extent(&self, half: V) -> V {
        self.rows.map(|row| dot(half, row.0.map(f32::abs)))
    }
}

pub(super) fn add(a: V, b: V) -> V {
    from_fn(|i| a[i] + b[i])
}
fn mul(a: V, b: V) -> V {
    from_fn(|i| a[i] * b[i])
}
pub(super) fn scale(a: V, b: f32) -> V {
    a.map(|x| x * b)
}
fn length(v: V) -> f32 {
    dot(v, v).sqrt()
}
pub(super) fn direction(v: V, threshold: f32) -> V {
    let size = dot(v, v);
    if size < threshold {
        X
    } else {
        scale(v, 1. / size.sqrt())
    }
}
pub(super) fn margin_direction(mut v: V) -> V {
    if dot(v, v) < EPS2 {
        v = [-1.; 3];
    }
    scale(v, 1. / length(v))
}
fn axis(i: usize, x: f32) -> V {
    let mut v = ZERO;
    v[i] = x;
    v
}
fn axes(up: usize) -> [usize; 3] {
    match up {
        0 => [1, 0, 2],
        2 => [0, 2, 1],
        _ => [0, 1, 2],
    }
}

const SPHERE: i32 = 0;
const BOX: i32 = 1;
const TRIANGLE: i32 = 2;
const CAPSULE: i32 = 3;
const CYLINDER: i32 = 4;
const CONE: i32 = 5;
const HULL: i32 = 6;
const CLOUD: i32 = 7;
const MULTI: i32 = 8;
const POLY: i32 = 9;

const NONVIRTUAL: i32 = 0;
const VIRTUAL: i32 = 1;
const BATCH: i32 = 2;

#[repr(C)]
struct Shape {
    points: *const Vector,
    radii: *const f32,
    count: i32,
    kind: i32,
    up: i32,
    margin: f32,
    // Box, cylinder and capsule dimensions, cone radius/height/sin(angle),
    // or local scale for a hull, cloud or sphere array.
    params: V,
}

struct Support {
    point: V,
    score: f32,
}

impl Support {
    fn new(point: V) -> Self {
        Self { point, score: 0. }
    }
    fn empty() -> Self {
        Self {
            point: ZERO,
            score: -LARGE,
        }
    }
    fn consider(&mut self, p: V, d: V) {
        let score = dot(p, d);
        if score > self.score {
            self.score = score;
            self.point = p;
        }
    }
}

fn triangle(vertices: &[Vector], d: V) -> V {
    // btVector3::maxAxis selects the first vertex on equal dot products.
    let scores: V = from_fn(|i| dot(d, vertices[i].0));
    let a = usize::from(scores[0] < scores[1]);
    let index = if scores[a] < scores[2] { 2 } else { a };
    vertices[index].0
}

fn capsule(up: usize, half_height: f32, d: V, mode: i32) -> V {
    let d = match mode {
        BATCH => d,
        NONVIRTUAL => direction(d, EPS2),
        _ => direction(d, 0.0001),
    };
    let mut best = Support::empty();
    best.consider(axis(up, half_height), d);
    best.consider(axis(up, -half_height), d);
    best.point
}

fn cylinder(up: usize, half: V, d: V) -> V {
    let [x, y, z] = axes(up);
    let mut v = axis(y, if d[y] < 0. { -half[y] } else { half[y] });
    let s = (d[x] * d[x] + d[z] * d[z]).sqrt();
    if s != 0. {
        let k = half[x] / s;
        v[x] = d[x] * k;
        v[z] = d[z] * k;
    } else {
        v[x] = half[x];
    }
    v
}

fn cone(up: usize, [radius, height, sine]: V, d: V) -> V {
    let [x, y, z] = axes(up);
    let h = height * 0.5;
    if d[y] > length(d) * sine {
        return axis(y, h);
    }
    let mut v = axis(y, -h);
    let s = (d[x] * d[x] + d[z] * d[z]).sqrt();
    if s > f32::EPSILON {
        let k = radius / s;
        v[x] = d[x] * k;
        v[z] = d[z] * k;
    }
    v
}

fn hull(points: &[Vector], scale: V, d: V, cloud_virtual: bool) -> Support {
    let Some(first) = points.first() else {
        return Support::empty();
    };
    // The virtual cloud method normalizes in unscaled space. Both batch
    // methods and both nonvirtual methods scale the direction before maxDot.
    let search = if cloud_virtual {
        direction(d, 0.0001)
    } else {
        mul(d, scale)
    };
    let mut best = Support {
        point: first.0,
        score: -f32::MAX,
    };
    // A single running maximum serializes every dot product in the hull.
    // Keep four independent runs for LLVM to vectorize. Merge by original
    // index on equal scores, including signed zero. Bullet's first witness
    // determines the next simplex, so a different tie break can change play.
    let mut rest = points;
    if points.len() >= 16 {
        let (groups, tail) = points.as_chunks::<4>();
        let mut scores = [-f32::MAX; 4];
        let mut ids = [0u32; 4]; // The incoming Bullet count is a positive i32.
        for (group, vertices) in groups.iter().enumerate() {
            for (lane, p) in vertices.iter().enumerate() {
                let score = dot(p.0, search);
                if score > scores[lane] {
                    scores[lane] = score;
                    ids[lane] = (4 * group + lane) as u32;
                }
            }
        }
        let mut winner = 0;
        for i in 1..4 {
            if scores[i] > scores[winner] || (scores[i] == scores[winner] && ids[i] < ids[winner]) {
                winner = i;
            }
        }
        best.point = points[ids[winner] as usize].0;
        best.score = scores[winner];
        rest = tail;
    }
    for p in rest {
        best.consider(p.0, search);
    }
    best.point = mul(best.point, scale);
    best
}

fn multi_sphere(
    points: &[Vector],
    radii: &[f32],
    params: V,
    margin: f32,
    d: V,
    batch: bool,
) -> Support {
    let d = if batch { d } else { direction(d, EPS2) };
    let mut best = Support::empty();
    let scaled = mul(d, params);
    let offset = scale(d, margin);
    for (p, &r) in points.iter().zip(radii) {
        let v = sub(add(mul(p.0, params), scale(scaled, r)), offset);
        best.consider(v, d);
    }
    best
}

impl Shape {
    // The adapters provide contiguous arrays of count elements. Empty
    // Bullet arrays may have a null data pointer.
    unsafe fn points(&self) -> &[Vector] {
        if self.count > 0 {
            unsafe { slice::from_raw_parts(self.points, self.count as usize) }
        } else {
            &[]
        }
    }
    unsafe fn support(&self, d: V, mode: i32) -> Support {
        let q = self.params;
        let up = self.up as usize;
        let p = match self.kind {
            SPHERE => ZERO,
            BOX => from_fn(|i| if d[i] >= 0. { q[i] } else { -q[i] }),
            TRIANGLE => triangle(unsafe { self.points() }, d),
            CAPSULE => capsule(up, q[up], d, mode),
            CYLINDER => cylinder(up, q, d),
            CONE => cone(up, q, d),
            HULL | CLOUD => {
                return hull(
                    unsafe { self.points() },
                    q,
                    d,
                    self.kind == CLOUD && mode == VIRTUAL,
                );
            }
            MULTI => {
                let points = unsafe { self.points() };
                let radii = if points.is_empty() {
                    &[]
                } else {
                    unsafe { slice::from_raw_parts(self.radii, points.len()) }
                };
                return multi_sphere(points, radii, q, self.margin, d, mode == BATCH);
            }
            _ => ZERO,
        };
        Support::new(p)
    }
    fn capsule_half(&self) -> V {
        let up = self.up as usize;
        let mut half = [self.params[(up + 2) % 3]; 3];
        half[up] += self.params[up];
        half
    }
}

// Raw pointers permit an in-place batch. The fourth lane carries maxDot
// for point arrays. Empty arrays leave the caller's XYZ lanes untouched.
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_shape_support(
    shape: &Shape,
    mode: i32,
    dirs: *const Vector,
    out: *mut Vector,
    count: i32,
) {
    for i in 0..count.max(0) as usize {
        let at = unsafe { out.add(i) };
        let d = if shape.kind == SPHERE {
            ZERO
        } else {
            unsafe { (*dirs.add(i)).0 }
        };
        let best = unsafe { shape.support(d, mode) };
        if mode == BATCH && (shape.kind == HULL || shape.kind == CLOUD) {
            if shape.count > 0 {
                unsafe { (*at).0 = best.point };
            }
            unsafe { (*at).1 = MaybeUninit::new(best.score) };
        } else if !(mode == BATCH && shape.kind == MULTI && best.score <= -LARGE) {
            unsafe { at.write(vector(best.point)) };
        }
    }
}

#[unsafe(no_mangle)]
extern "C" fn lich_shape_unit(d: &Vector, out: &mut Vector) {
    *out = vector(margin_direction(d.0))
}

#[unsafe(no_mangle)]
extern "C" fn lich_shape_margin(
    vertex: &Vector,
    d: &Vector,
    margin: f32,
    normalized: i32,
    out: &mut Vector,
) {
    let unit = if normalized != 0 {
        d.0
    } else {
        margin_direction(d.0)
    };
    *out = vector(add(vertex.0, scale(unit, margin)));
}

type Vertex = unsafe extern "C" fn(*const c_void, i32, &mut Vector);

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_shape_poly_support(
    ctx: *const c_void,
    vertex: Vertex,
    vertices: i32,
    mode: i32,
    dirs: *const Vector,
    out: *mut Vector,
    count: i32,
) {
    for i in 0..count.max(0) as usize {
        let d = unsafe { (*dirs.add(i)).0 };
        let d = if mode == BATCH {
            d
        } else {
            direction(d, 0.0001)
        };
        let mut best = Support::empty();
        // Bullet 2.89 starts getVertex at zero in each 128-element block.
        // Preserve its indexing and the order of virtual callbacks.
        for k in (0..vertices).step_by(128) {
            for j in 0..(vertices - k).min(128) {
                let mut v = vector(ZERO);
                unsafe { vertex(ctx, j, &mut v) };
                best.consider(v.0, d);
            }
        }
        let at = unsafe { out.add(i) };
        if mode == BATCH {
            if best.score > -LARGE {
                unsafe { (*at).0 = best.point };
            }
            unsafe { (*at).1 = MaybeUninit::new(best.score) };
        } else {
            unsafe { at.write(vector(best.point)) };
        }
    }
}

type GetSupport = unsafe extern "C" fn(*const c_void, &Vector, &mut Vector);
type Batch = unsafe extern "C" fn(*const c_void, *const Vector, *mut Vector, i32);

#[repr(C)]
struct Projection {
    lo: Vector,
    hi: Vector,
    min: f32,
    max: f32,
}

impl Projection {
    fn order(&mut self) {
        if self.min > self.max {
            std::mem::swap(&mut self.min, &mut self.max);
            std::mem::swap(&mut self.lo, &mut self.hi);
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_shape_project(
    ctx: *const c_void,
    support: GetSupport,
    t: &Transform,
    d: &Vector,
    out: &mut Projection,
) {
    let local = t.axis(d.0);
    let mut point = vector(ZERO);
    unsafe { support(ctx, &vector(local), &mut point) };
    out.lo = vector(t.point(point.0));
    unsafe { support(ctx, &vector(local.map(|x| -x)), &mut point) };
    out.hi = vector(t.point(point.0));
    out.min = dot(out.lo.0, d.0);
    out.max = dot(out.hi.0, d.0);
    out.order();
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_shape_hull_project(
    shape: &Shape,
    t: &Transform,
    d: &Vector,
    out: &mut Projection,
) {
    out.min = f32::MAX;
    out.max = -f32::MAX;
    for p in unsafe { shape.points() } {
        let world = t.point(mul(p.0, shape.params));
        let s = dot(world, d.0);
        if s < out.min {
            out.min = s;
            out.lo = vector(world);
        }
        if s > out.max {
            out.max = s;
            out.hi = vector(world);
        }
    }
    out.order();
}

pub(super) type Bounds = [Vector; 2];

fn bounds(center: V, extent: V) -> Bounds {
    [vector(sub(center, extent)), vector(add(center, extent))]
}

fn support_bounds(t: &Transform, margin: f32, mut support: impl FnMut(V) -> V) -> Bounds {
    let mut low = ZERO;
    let mut high = ZERO;
    for i in 0..3 {
        let max = support(t.axis(axis(i, 1.)));
        high[i] = t.point(max)[i] + margin;
        let min = support(t.axis(axis(i, -1.)));
        low[i] = t.point(min)[i] - margin;
    }
    [vector(low), vector(high)]
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_shape_bounds(shape: &Shape, t: &Transform, out: &mut Bounds) {
    let extent = match shape.kind {
        // In the nonvirtual path the unscaled radius is added to the
        // effective margin. The virtual sphere adapter supplies zero here.
        SPHERE => [shape.params[0] + shape.margin; 3],
        TRIANGLE => {
            let points = unsafe { shape.points() };
            *out = support_bounds(t, shape.margin, |d| triangle(points, d));
            return;
        }
        CAPSULE => t.extent(shape.capsule_half()),
        _ => t.extent(add(shape.params, [shape.margin; 3])),
    };
    *out = bounds(t.origin.0, extent);
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_shape_slow_bounds(
    ctx: *const c_void,
    support: GetSupport,
    t: &Transform,
    margin: f32,
    out: &mut Bounds,
) {
    *out = support_bounds(t, margin, |d| {
        let mut p = vector(ZERO);
        unsafe { support(ctx, &vector(d), &mut p) };
        p.0
    });
}

#[unsafe(no_mangle)]
pub(super) extern "C" fn lich_shape_cached_bounds(
    local: &Bounds,
    margin: f32,
    t: &Transform,
    out: &mut Bounds,
) {
    let [low, high] = local.map(|v| v.0);
    let half = add(scale(sub(high, low), 0.5), [margin; 3]);
    let center = t.point(scale(add(high, low), 0.5));
    *out = bounds(center, t.extent(half));
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_shape_recalc(
    ctx: *const c_void,
    batch: Batch,
    margin: f32,
    out: &mut Bounds,
) {
    let dirs: [Vector; 6] = from_fn(|i| vector(axis(i % 3, if i < 3 { 1. } else { -1. })));
    let mut points = [vector(ZERO); 6];
    unsafe { batch(ctx, dirs.as_ptr(), points.as_mut_ptr(), 6) };
    out[0] = vector(from_fn(|i| points[i + 3].0[i] - margin));
    out[1] = vector(from_fn(|i| points[i].0[i] + margin));
}

#[unsafe(no_mangle)]
extern "C" fn lich_shape_bounding_sphere(aabb: &Bounds, center: &mut Vector) -> f32 {
    let [low, high] = aabb.map(|v| v.0);
    *center = vector(scale(add(low, high), 0.5));
    length(sub(high, low)) * 0.5
}

#[unsafe(no_mangle)]
extern "C" fn lich_shape_angular_disc(center: &Vector, radius: f32) -> f32 {
    radius + length(center.0)
}

#[unsafe(no_mangle)]
extern "C" fn lich_shape_temporal(
    aabb: &Bounds,
    linear: &Vector,
    angular: &Vector,
    disc: f32,
    step: f32,
    out: &mut Bounds,
) {
    let [mut low, mut high] = aabb.map(|v| v.0);
    for (i, x) in scale(linear.0, step).into_iter().enumerate() {
        if x > 0. {
            high[i] += x;
        } else {
            low[i] += x;
        }
    }
    let motion = [length(angular.0) * disc * step; 3];
    *out = [vector(sub(low, motion)), vector(add(high, motion))];
}

pub(super) fn box_inertia(half: V, scaled_mass: f32) -> V {
    let [x, y, z] = half.map(|r| {
        let l = 2. * r;
        l * l
    });
    scale([y + z, x + z, x + y], scaled_mass)
}

#[unsafe(no_mangle)]
extern "C" fn lich_shape_inertia(shape: &Shape, mass: f32, out: &mut Vector) {
    let dims = add(shape.params, [shape.margin; 3]);
    *out = vector(match shape.kind {
        SPHERE => [0.4 * mass * shape.margin * shape.margin; 3],
        CYLINDER => {
            let [x, y, _] = axes(shape.up as usize);
            let r2 = dims[x] * dims[x];
            let h2 = 4. * dims[y] * dims[y];
            let mut v = [mass / 12. * h2 + mass / 4. * r2; 3];
            v[y] = mass / 2. * r2;
            v
        }
        CAPSULE => box_inertia(shape.capsule_half(), mass * 0.08333333),
        _ => box_inertia(dims, mass / 12.),
    });
}

#[unsafe(no_mangle)]
extern "C" fn lich_shape_bounds_inertia(
    aabb: &Bounds,
    kind: i32,
    margin: f32,
    mass: f32,
    out: &mut Vector,
) {
    let [low, high] = aabb.map(|v| v.0);
    let half = scale(sub(high, low), 0.5);
    // Polyhedra and capsules retain 2.89's rounded 1/12 constant.
    *out = vector(if kind == POLY {
        box_inertia(add(half, [margin; 3]), mass * 0.08333333)
    } else {
        box_inertia(half, mass / 12.)
    });
}

#[path = "shape_api.rs"]
pub(super) mod api;

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr::null;
    const Y: V = [0., 1., 0.];
    const Z: V = [0., 0., 1.];

    fn shape(kind: i32, params: V) -> Shape {
        Shape {
            points: null(),
            radii: null(),
            count: 0,
            kind,
            up: 1,
            margin: 0.,
            params,
        }
    }

    fn translated(p: V) -> Transform {
        Transform {
            rows: [X, Y, Z].map(vector),
            origin: vector(p),
        }
    }

    #[test]
    fn first_vertex_wins_ties_and_signed_zero_selects_positive_box_corner() {
        let tri = [X, Y, Z].map(vector);
        assert_eq!(triangle(&tri, [1., 1., 0.]), X);
        assert_eq!(triangle(&tri, [0., 1., 1.]), Y);
        let b = shape(BOX, [1., 2., 3.]);
        let hit = unsafe { b.support([-0., -1., 0.], NONVIRTUAL) };
        assert_eq!(hit.point, [1., -2., 3.]);
    }

    #[test]
    fn packed_support_matches_scalar_witness_across_lanes_ties_and_tails() {
        let mut points: Vec<_> = (0..=131)
            .map(|i| vector([(i % 5) as f32 - 2., i as f32, ((71 * i) % 37) as f32]))
            .collect();
        points[2] = vector([9., -0., 0.]);
        points[8] = vector([9., 0., 1.]);
        points[14] = vector([f32::NAN; 3]);
        points[34] = vector([10., 0., -2.]);
        for size in 1..=points.len() {
            for d in [X, ZERO, Y, Z, [-0.23, 0.67, 1.]] {
                for scales in [[1.; 3], [-2., 3., 0.3]] {
                    for cloud in [true, false] {
                        let dir = if cloud {
                            direction(d, 0.0001)
                        } else {
                            mul(d, scales)
                        };
                        let mut expected = Support {
                            point: points[0].0,
                            score: -f32::MAX,
                        };
                        for p in &points[..size] {
                            expected.consider(p.0, dir);
                        }
                        let result = hull(&points[..size], scales, d, cloud);
                        assert_eq!(
                            result.point.map(f32::to_bits),
                            mul(expected.point, scales).map(f32::to_bits)
                        );
                        assert_eq!(result.score.to_bits(), expected.score.to_bits());
                    }
                }
            }
        }
    }

    #[test]
    fn capsule_distinguishes_small_virtual_nonvirtual_and_batch_queries() {
        let near = [0., -0.001, 0.];
        assert_eq!(capsule(1, 2., near, VIRTUAL), scale(Y, 2.));
        assert_eq!(capsule(1, 2., near, NONVIRTUAL), scale(Y, -2.));
        let tiny = scale(Y, -1e-12);
        assert_eq!(capsule(1, 2., tiny, NONVIRTUAL), scale(Y, 2.));
        assert_eq!(capsule(1, 2., tiny, BATCH), scale(Y, -2.));
    }

    #[test]
    fn cylinder_and_cone_handle_axial_queries() {
        let half = [2., 3., 4.];
        assert_eq!(cylinder(0, half, X), [2., 3., 0.]);
        assert_eq!(cylinder(1, half, scale(Y, -1.)), [2., -3., 0.]);
        assert_eq!(cylinder(2, half, Z), [2., 0., 4.]);
        let cone_dims = [2., 6., 0.3];
        assert_eq!(cone(2, cone_dims, Z), [0., 0., 3.]);
        assert_eq!(cone(2, cone_dims, X), [2., 0., -3.]);
        assert_eq!(cone(2, cone_dims, ZERO), [0., 0., -3.]);
    }

    #[test]
    fn scaled_cloud_uses_unscaled_direction_only_for_virtual_single_query() {
        let pts = [X, Y].map(vector);
        let cloud = Shape {
            points: pts.as_ptr(),
            count: 2,
            ..shape(CLOUD, [1., 3., 1.])
        };
        let d = [2., 1., 0.];
        let v = unsafe { cloud.support(d, VIRTUAL) };
        let nv = unsafe { cloud.support(d, NONVIRTUAL) };
        assert_eq!(v.point, X);
        assert_eq!(nv.point, scale(Y, 3.));
        let mut batch = [vector(d), vector(X)];
        unsafe {
            lich_shape_support(&cloud, BATCH, batch.as_ptr(), batch.as_mut_ptr(), 2);
            assert_eq!(batch[0].1.assume_init(), 3.);
        }
        assert_eq!(batch[0].0, nv.point);
        assert_eq!(batch[1].0, X);
    }

    #[test]
    fn empty_hull_does_not_index_a_null_array() {
        let empty = shape(HULL, [1.; 3]);
        let mut out = vector(Z);
        unsafe {
            assert_eq!(empty.support(X, NONVIRTUAL).point, ZERO);
            lich_shape_support(&empty, BATCH, &vector(X), &mut out, 1);
            assert_eq!(out.1.assume_init(), -LARGE);
        }
        assert_eq!(out.0, Z);
    }

    #[test]
    fn multi_sphere_finds_scaled_extremum_beyond_first_block() {
        let mut pts = [vector(ZERO); 129];
        pts[128] = vector(X);
        let result = multi_sphere(&pts, &[0.5; 129], [2., 1., 1.], 0.25, X, false);
        assert_eq!(result.point, [2.75, 0., 0.]);
    }

    #[test]
    fn polyhedron_fallback_preserves_legacy_block_order() {
        unsafe extern "C" fn vertex(_: *const c_void, i: i32, out: &mut Vector) {
            *out = vector(scale(X, i as f32));
        }
        let mut out = vector(ZERO);
        unsafe {
            lich_shape_poly_support(null(), vertex, 129, BATCH, &vector(X), &mut out, 1);
            assert_eq!(out.1.assume_init(), 127.);
        }
        assert_eq!(out.0, scale(X, 127.));
    }

    #[test]
    fn projection_orders_world_witnesses_with_translation_and_negative_scale() {
        let points = [X, Y, Z].map(vector);
        let hull = Shape {
            points: points.as_ptr(),
            count: 3,
            ..shape(HULL, [-2., 3., 4.])
        };
        let mut out = Projection {
            lo: vector(ZERO),
            hi: vector(ZERO),
            min: 0.,
            max: 0.,
        };
        unsafe {
            lich_shape_hull_project(&hull, &translated(X), &vector([1., 1., 0.]), &mut out);
        }
        assert_eq!((out.min, out.max), (-1., 4.));
        assert_eq!(out.lo.0, [-1., 0., 0.]);
        assert_eq!(out.hi.0, [1., 3., 0.]);
    }

    #[test]
    fn cached_bounds_transform_offset_and_margin() {
        let local = [vector([1., 0., 0.]), vector([3., 4., 6.])];
        let mut out = [vector(ZERO); 2];
        let t = Transform {
            rows: [scale(Y, -1.), X, Z].map(vector),
            origin: vector([2., 0., 0.]),
        };
        lich_shape_cached_bounds(&local, 0.25, &t, &mut out);
        assert_eq!(out[0].0, [-2.25, 0.75, -0.25]);
        assert_eq!(out[1].0, [2.25, 3.25, 6.25]);
    }

    #[test]
    fn temporal_bounds_extend_both_sides_for_rotation_and_one_for_travel() {
        let local = [vector([-1.; 3]), vector([1.; 3])];
        let mut out = [vector(ZERO); 2];
        lich_shape_temporal(
            &local,
            &vector([-2., 4., 0.]),
            &vector(Z),
            2.,
            0.5,
            &mut out,
        );
        assert_eq!(out[0].0, [-3., -2., -2.]);
        assert_eq!(out[1].0, [2., 4., 2.]);
    }

    #[test]
    fn capsule_inertia_keeps_bullets_rounded_constant() {
        let cap = shape(CAPSULE, [1., 2., 1.]);
        let mut out = vector(ZERO);
        lich_shape_inertia(&cap, 1., &mut out);
        assert_eq!(out.0, [40. * 0.08333333, 8. * 0.08333333, 40. * 0.08333333]);
        assert_ne!(out.0[1], 8. / 12.);
        let cyl = shape(CYLINDER, [2., 3., 2.]);
        lich_shape_inertia(&cyl, 12., &mut out);
        assert_eq!(out.0, [48., 24., 48.]);
    }
}
