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
// Altered for Lichenthrope. Rust port of Bullet 2.89 btConvexConvexAlgorithm.
// SPDX-License-Identifier: Zlib

//! Convex-pair selection, margin compensation, manifold generation and
//! continuous collision detection. All queries in one pass share the same
//! native GJK detector so its cached axis survives the perturbations.

use super::scalar;
use crate::collision::{cross, dot, sub};
use std::{
    array::from_fn,
    f32::consts::{FRAC_1_SQRT_2, FRAC_PI_8, TAU},
    ffi::c_void,
    mem::MaybeUninit,
    ptr,
};

type V = [f32; 3];
type Basis = [V; 3];
type Handle = *mut c_void;
const ZERO: V = [0.; 3];

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector(V, MaybeUninit<f32>);

impl Vector {
    const fn new(v: V) -> Self {
        Self(v, MaybeUninit::new(0.))
    }
}
fn add(a: V, b: V) -> V {
    from_fn(|i| a[i] + b[i])
}
fn scale(a: V, k: f32) -> V {
    a.map(|x| x * k)
}
fn unit(v: V) -> V {
    scale(v, 1. / dot(v, v).sqrt())
}
fn transpose(a: Basis) -> Basis {
    from_fn(|i| from_fn(|j| a[j][i]))
}
fn product(a: Basis, b: Basis) -> Basis {
    let cols = transpose(b);
    a.map(|row| cols.map(|col| dot(row, col)))
}
fn rotate(a: Basis, p: V) -> V {
    a.map(|row| dot(row, p))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Transform {
    rows: [Vector; 3],
    origin: Vector,
}

impl Transform {
    fn basis(&self) -> Basis {
        self.rows.map(|r| r.0)
    }
    fn world(&self, p: V) -> V {
        add(rotate(self.basis(), p), self.origin.0)
    }

    // Preserve the operation order of (original * perturbed.inverse())(p).
    // Applying two transforms directly instead changes the resulting depth
    // enough to alter contact matching on nearly coplanar surfaces.
    fn undo(&self, perturbed: &Self, p: V) -> V {
        let inv = transpose(perturbed.basis());
        let origin = rotate(inv, perturbed.origin.0.map(|x| -x));
        add(rotate(product(self.basis(), inv), p), self.world(origin))
    }
}

#[derive(Clone, Copy)]
struct Quaternion(f32, f32, f32, f32);
impl Quaternion {
    fn axis_angle([x, y, z]: V, angle: f32) -> Self {
        let h = angle * 0.5;
        let k = scalar::sin(h) / (x * x + y * y + z * z).sqrt();
        Self(x * k, y * k, z * k, scalar::cos(h))
    }
    fn inverse(self) -> Self {
        Self(-self.0, -self.1, -self.2, self.3)
    }
    fn mul(self, r: Self) -> Self {
        let Self(x, y, z, w) = self;
        Self(
            w * r.0 + x * r.3 + y * r.2 - z * r.1,
            w * r.1 + y * r.3 + z * r.0 - x * r.2,
            w * r.2 + z * r.3 + x * r.1 - y * r.0,
            w * r.3 - x * r.0 - y * r.1 - z * r.2,
        )
    }
    fn matrix(self) -> Basis {
        let Self(x, y, z, w) = self;
        let s = 2. / (x * x + y * y + z * z + w * w);
        let (xs, ys, zs) = (x * s, y * s, z * s);
        [
            [1. - (y * ys + z * zs), x * ys - w * zs, x * zs + w * ys],
            [x * ys + w * zs, 1. - (x * xs + z * zs), y * zs - w * xs],
            [x * zs - w * ys, y * zs + w * xs, 1. - (x * xs + y * ys)],
        ]
    }
}

// First tangent from btPlaneSpace1.
fn tangent([x, y, z]: V) -> V {
    if z.abs() > FRAC_1_SQRT_2 {
        let k = 1. / (y * y + z * z).sqrt();
        [0., -z * k, y * k]
    } else {
        let k = 1. / (x * x + y * y).sqrt();
        [-y * k, x * k, 0.]
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hit {
    point: Vector,
    normal: Vector,
    depth: f32,
}

#[repr(C)]
pub struct Correction {
    original: *const Transform,
    perturbed: *const Transform,
    margin_a: f32,
    margin_b: f32,
    rotate_a: bool,
}

impl Correction {
    unsafe fn apply(&self, hit: Hit) -> Hit {
        let normal = hit.normal.0;
        let point = hit.point.0;
        if self.original.is_null() {
            return Hit {
                point: Vector::new(sub(point, scale(normal, self.margin_b))),
                normal: hit.normal,
                depth: hit.depth + (self.margin_a + self.margin_b),
            };
        }
        // SAFETY: both transforms refer to the current synchronous GJK query.
        let undo = |p| unsafe { (*self.original).undo(&*self.perturbed, p) };
        let end = add(point, scale(normal, hit.depth));
        let (start, depth) = if self.rotate_a {
            let end = undo(end);
            let depth = dot(sub(end, point), normal);
            (sub(end, scale(normal, depth)), depth)
        } else {
            let start = undo(point);
            (start, dot(sub(end, start), normal))
        };
        Hit {
            point: Vector::new(start),
            normal: hit.normal,
            depth,
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_convex_adjust(correction: &Correction, hit: &mut Hit) {
    *hit = unsafe { correction.apply(*hit) };
}

#[repr(C)]
pub struct TriangleFeatures {
    world: [Vector; 3],
    edges: [Vector; 3],
    planes: [[f32; 4]; 2],
}

impl TriangleFeatures {
    fn new(vertices: [V; 3], frame: &Transform) -> Self {
        let [a, b, c] = vertices;
        let edges = [sub(b, a), sub(c, b), sub(a, c)].map(unit);
        let face = cross(edges[0], edges[1]);
        let planes = [face, face.map(|x| -x)].map(|n| {
            let n = unit(n);
            let mut distance = 1e30f32;
            for p in vertices {
                let d = dot(p, n);
                if distance > d {
                    distance = d;
                }
            }
            [n[0], n[1], n[2], -distance]
        });
        Self {
            world: vertices.map(|v| Vector::new(frame.world(v))),
            edges: edges.map(Vector::new),
            planes,
        }
    }
}

#[repr(C)]
pub struct Query {
    a: *const Transform,
    b: *const Transform,
    triangle: *const [Vector; 3],
    margin_a: f32,
    margin_b: f32,
    breaking: f32,
    closest: f32,
    iterations: i32,
    minimum: i32,
    owned: bool,
    sat: bool,
    hull_a: bool,
    hull_b: bool,
    box_a: bool,
    box_b: bool,
}

#[repr(C)]
pub struct Axis {
    normal: Vector,
    depth: f32,
    found: bool,
}

#[repr(C)]
pub struct Api {
    closest: extern "C" fn(Handle, &Transform, &Transform, f32, *const Correction, *mut Axis),
    features: extern "C" fn(Handle, &TriangleFeatures),
    separating_axis: extern "C" fn(Handle, *mut Vector) -> bool,
    clip: extern "C" fn(Handle, bool, &Vector, f32, f32),
    count: extern "C" fn(Handle) -> i32,
    radii: extern "C" fn(Handle, *mut f32, *mut f32) -> f32,
    refresh: extern "C" fn(Handle),
}

impl Query {
    fn max_distance_sq(&self) -> f32 {
        let margin = self.margin_a + self.margin_b + self.breaking + self.closest;
        margin * margin
    }

    fn margins(&self) -> Correction {
        // Boxes already include their collision margin in the vertices.
        Correction {
            original: ptr::null(),
            perturbed: ptr::null(),
            margin_a: if self.box_a { 0. } else { self.margin_a },
            margin_b: if self.box_b { 0. } else { self.margin_b },
            rotate_a: false,
        }
    }

    unsafe fn solve(&self, ctx: Handle, api: &Api) {
        // Copy frame values before calling native code. Callbacks may inspect
        // or move the real bodies, but this query retains its input poses.
        let (a, b) = unsafe { (*self.a, *self.b) };
        let max_d2 = self.max_distance_sq();
        let mut axis = Axis {
            normal: Vector::new(ZERO),
            depth: -1e30,
            found: false,
        };
        let triangle = self.sat && !self.hull_b && !self.triangle.is_null();
        if self.hull_a && (self.hull_b || triangle) {
            let threshold = self.breaking + self.closest;
            let found = if self.sat {
                if triangle {
                    let local = unsafe { (*self.triangle).map(|v| v.0) };
                    (api.features)(ctx, &TriangleFeatures::new(local, &b));
                }
                (api.separating_axis)(ctx, &mut axis.normal)
            } else {
                let correction = self.margins();
                (api.closest)(ctx, &a, &b, max_d2, &correction, &mut axis);
                axis.found && axis.depth < 0.
            };
            if found {
                (api.clip)(
                    ctx,
                    triangle,
                    &axis.normal,
                    axis.depth - threshold,
                    threshold,
                );
            }
        } else {
            (api.closest)(ctx, &a, &b, max_d2, ptr::null(), &mut axis);
            if self.iterations != 0 && (api.count)(ctx) < self.minimum {
                unsafe { self.perturb(ctx, api, axis.normal.0, a, b, max_d2) };
            }
        }
        if self.owned {
            (api.refresh)(ctx);
        }
    }

    unsafe fn perturb(
        &self,
        ctx: Handle,
        api: &Api,
        axis: V,
        a: Transform,
        b: Transform,
        max_d2: f32,
    ) {
        let len2 = dot(axis, axis);
        if len2 <= f32::EPSILON || len2.is_nan() {
            return;
        }
        // Bullet 2.89 divides by squared length here, including when the
        // separating axis is not unit length.
        let normal = scale(axis, 1. / len2);
        let v = tangent(normal);
        let (mut ra, mut rb) = (0., 0.);
        let breaking = (api.radii)(ctx, &mut ra, &mut rb);
        let rotate_a = ra < rb;
        let mut angle = breaking / if rotate_a { ra } else { rb };
        if angle > FRAC_PI_8 {
            angle = FRAC_PI_8;
        }
        let original = if rotate_a { a } else { b };
        if dot(v, v) > f32::EPSILON {
            let tilt = Quaternion::axis_angle(v, angle);
            for i in 0..self.iterations {
                let spin =
                    Quaternion::axis_angle(normal, i as f32 * (TAU / self.iterations as f32));
                let rotation = spin.inverse().mul(tilt).mul(spin).matrix();
                let (mut first, mut second) = unsafe { (*self.a, *self.b) };
                let changed = if rotate_a { &mut first } else { &mut second };
                changed.rows = product(rotation, changed.basis()).map(Vector::new);
                changed.origin = original.origin;
                let correction = Correction {
                    original: &original,
                    perturbed: changed,
                    margin_a: 0.,
                    margin_b: 0.,
                    rotate_a,
                };
                (api.closest)(ctx, &first, &second, max_d2, &correction, ptr::null_mut());
            }
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_convex_pair(ctx: Handle, query: &Query, api: &Api) {
    unsafe { query.solve(ctx, api) };
}

#[repr(C)]
pub struct Motion {
    from: Vector,
    to: Vector,
    threshold: f32,
}

impl Motion {
    fn below_threshold(&self) -> bool {
        let delta = sub(self.to.0, self.from.0);
        dot(delta, delta) < self.threshold
    }
}

#[repr(C)]
pub struct CastApi {
    cast: extern "C" fn(Handle, bool, *mut f32) -> bool,
    fraction: extern "C" fn(Handle, bool) -> f32,
    update: extern "C" fn(Handle, bool, f32),
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_convex_time(
    ctx: Handle,
    api: &CastApi,
    a: &Motion,
    b: &Motion,
    disabled: bool,
) -> f32 {
    let mut fraction = 1.;
    if disabled || (a.below_threshold() && b.below_threshold()) {
        return fraction;
    }
    // Keep cast order. Each successful cast updates both bodies before
    // issuing the next one, independently of the return-value minimum.
    for sphere_a in [false, true] {
        let mut hit = 1.;
        if (api.cast)(ctx, sphere_a, &mut hit) {
            for body_b in [false, true] {
                if (api.fraction)(ctx, body_b) > hit {
                    (api.update)(ctx, body_b, hit);
                }
            }
            if fraction > hit {
                fraction = hit;
            }
        }
    }
    fraction
}

#[cfg(test)]
mod tests {
    use super::*;

    const X: V = [1., 0., 0.];
    const Y: V = [0., 1., 0.];
    const Z: V = [0., 0., 1.];
    const IDENTITY: Transform = Transform {
        rows: [Vector::new(X), Vector::new(Y), Vector::new(Z)],
        origin: Vector::new(ZERO),
    };

    fn query() -> Query {
        Query {
            a: &IDENTITY,
            b: &IDENTITY,
            triangle: ptr::null(),
            margin_a: 0.25,
            margin_b: 0.125,
            breaking: 0.0625,
            closest: 0.0625,
            iterations: 3,
            minimum: 3,
            owned: true,
            sat: false,
            hull_a: false,
            hull_b: false,
            box_a: false,
            box_b: false,
        }
    }

    #[test]
    fn box_vertices_include_their_margin_but_search_keeps_both() {
        let mut query = query();
        let hit = Hit {
            point: Vector::new(X),
            normal: Vector::new(X),
            depth: -0.25,
        };
        query.box_a = true;
        assert_eq!(query.max_distance_sq(), 0.25);
        let mut out = hit;
        unsafe { lich_convex_adjust(&query.margins(), &mut out) };
        assert_eq!(out.point.0, [0.875, 0., 0.]);
        assert_eq!(out.depth, -0.125);
        query.box_a = false;
        query.box_b = true;
        let out = unsafe { query.margins().apply(hit) };
        assert_eq!(out.point.0, X);
        assert_eq!(out.depth, 0.);
    }

    #[test]
    fn perturbations_correct_the_selected_surface() {
        let rotated = Transform {
            rows: [Vector::new([0., -1., 0.]), Vector::new(X), Vector::new(Z)],
            ..IDENTITY
        };
        let correction = Correction {
            original: &IDENTITY,
            perturbed: &rotated,
            margin_a: 0.,
            margin_b: 0.,
            rotate_a: true,
        };
        let hit = Hit {
            point: Vector::new([0., 2., 0.]),
            normal: Vector::new(X),
            depth: -0.25,
        };
        let on_a = unsafe { correction.apply(hit) };
        assert_eq!(on_a.point.0, [0., 0.25, 0.]);
        assert_eq!(on_a.depth, 2.);
        let other = Correction {
            rotate_a: false,
            ..correction
        };
        let on_b = unsafe { other.apply(hit) };
        assert_eq!(on_b.point.0, [2., 0., 0.]);
        assert_eq!(on_b.depth, -2.25);
    }

    #[test]
    fn triangle_planes_keep_local_winding_while_vertices_use_world_space() {
        let frame = Transform {
            origin: Vector::new([0., 0., 4.]),
            ..IDENTITY
        };
        let features = TriangleFeatures::new([Z, add(Z, X), add(Z, Y)], &frame);
        // The diagonal edge is normalized before the cross product, then
        // the face is normalized again. Bullet yields the float below 1.
        let n = 1.0_f32 - f32::EPSILON * 0.5;
        assert_eq!(features.planes[0], [0., 0., n, -n]);
        assert_eq!(features.planes[1], [0., 0., -n, n]);
        assert_eq!(features.world[1].0, [1., 0., 5.]);
        assert_eq!(features.edges[0].0, X);
    }

    #[derive(Default)]
    struct Trace {
        normal: V,
        radii: [f32; 2],
        contacts: i32,
        depth: f32,
        calls: Vec<&'static str>,
        clips: Vec<(bool, f32, f32)>,
        perturbed: Vec<(bool, Basis, Basis)>,
    }

    extern "C" fn closest(
        ctx: Handle,
        a: &Transform,
        b: &Transform,
        _: f32,
        correction: *const Correction,
        axis: *mut Axis,
    ) {
        let trace = unsafe { &mut *ctx.cast::<Trace>() };
        if axis.is_null() {
            trace.calls.push("perturbed");
            trace
                .perturbed
                .push((unsafe { (*correction).rotate_a }, a.basis(), b.basis()));
        } else {
            trace.calls.push(if correction.is_null() {
                "closest"
            } else {
                "margin"
            });
            unsafe {
                axis.write(Axis {
                    normal: Vector::new(trace.normal),
                    depth: trace.depth,
                    found: true,
                });
            }
        }
    }
    extern "C" fn features(ctx: Handle, _: &TriangleFeatures) {
        unsafe {
            (*ctx.cast::<Trace>()).calls.push("features");
        }
    }
    extern "C" fn separating_axis(ctx: Handle, out: *mut Vector) -> bool {
        unsafe {
            (*ctx.cast::<Trace>()).calls.push("sat");
            out.write(Vector::new(Y));
        }
        true
    }
    extern "C" fn clip(ctx: Handle, triangle: bool, _: &Vector, lo: f32, hi: f32) {
        unsafe {
            (*ctx.cast::<Trace>()).clips.push((triangle, lo, hi));
        }
    }
    extern "C" fn count(ctx: Handle) -> i32 {
        unsafe { (*ctx.cast::<Trace>()).contacts }
    }
    extern "C" fn radii(ctx: Handle, a: *mut f32, b: *mut f32) -> f32 {
        let trace = unsafe { &*ctx.cast::<Trace>() };
        unsafe {
            a.write(trace.radii[0]);
            b.write(trace.radii[1]);
        }
        0.02
    }
    extern "C" fn refresh(ctx: Handle) {
        unsafe {
            (*ctx.cast::<Trace>()).calls.push("refresh");
        }
    }
    fn run(query: &Query, mut trace: Trace) -> Trace {
        let api = Api {
            closest,
            features,
            separating_axis,
            clip,
            count,
            radii,
            refresh,
        };
        unsafe { lich_convex_pair((&raw mut trace).cast(), query, &api) };
        trace
    }

    #[test]
    fn perturbation_selects_smaller_disc_and_ties_go_to_b() {
        for (radii, rotate_a) in [([0.5, 1.], true), ([1., 1.], false), ([2., 1.], false)] {
            let trace = run(
                &query(),
                Trace {
                    normal: Y,
                    radii,
                    ..Trace::default()
                },
            );
            assert_eq!(
                trace.calls,
                ["closest", "perturbed", "perturbed", "perturbed", "refresh"]
            );
            for (selected, a, b) in trace.perturbed {
                assert_eq!(selected, rotate_a);
                assert_eq!(a != IDENTITY.basis(), rotate_a);
                assert_eq!(b != IDENTITY.basis(), !rotate_a);
            }
        }
        // A borrowed manifold belongs to the enclosing algorithm.
        let borrowed = Query {
            owned: false,
            ..query()
        };
        let trace = run(
            &borrowed,
            Trace {
                normal: Y,
                contacts: 3,
                ..Trace::default()
            },
        );
        assert_eq!(trace.calls, ["closest"]);
        assert_eq!(run(&borrowed, Trace::default()).calls, ["closest"]);
    }

    #[test]
    fn hull_clips_only_for_negative_corrected_depth_or_sat_overlap() {
        let mut hull = Query {
            hull_a: true,
            hull_b: true,
            ..query()
        };
        let tangent = run(&hull, Trace::default());
        assert!(tangent.clips.is_empty());
        assert_eq!(tangent.calls, ["margin", "refresh"]);
        let overlap = run(
            &hull,
            Trace {
                depth: -0.5,
                ..Trace::default()
            },
        );
        assert_eq!(overlap.clips, [(false, -0.625, 0.125)]);
        hull.hull_b = false;
        hull.sat = true;
        let tri = [Vector::new(ZERO), Vector::new(X), Vector::new(Y)];
        hull.triangle = &tri;
        let face = run(&hull, Trace::default());
        assert_eq!(face.calls, ["features", "sat", "refresh"]);
        assert_eq!(face.clips, [(true, -1e30, 0.125)]);
    }

    #[test]
    fn ccd_updates_both_bodies_between_casts_without_raising_earlier_hits() {
        struct CastTrace {
            fractions: [f32; 2],
            starts: Vec<(bool, [f32; 2])>,
        }
        extern "C" fn cast(ctx: Handle, sphere_a: bool, hit: *mut f32) -> bool {
            let t = unsafe { &mut *ctx.cast::<CastTrace>() };
            t.starts.push((sphere_a, t.fractions));
            unsafe { hit.write(if sphere_a { 0.25 } else { 0.5 }) };
            true
        }
        extern "C" fn fraction(ctx: Handle, b: bool) -> f32 {
            unsafe { (*ctx.cast::<CastTrace>()).fractions[b as usize] }
        }
        extern "C" fn update(ctx: Handle, b: bool, v: f32) {
            unsafe {
                (*ctx.cast::<CastTrace>()).fractions[b as usize] = v;
            }
        }
        let api = CastApi {
            cast,
            fraction,
            update,
        };
        let mut trace = CastTrace {
            fractions: [0.1, 1.],
            starts: Vec::new(),
        };
        let ctx = (&raw mut trace).cast();
        let slow = Motion {
            from: Vector::new(ZERO),
            to: Vector::new(X),
            threshold: 1.1,
        };
        let equal = Motion {
            threshold: 1.,
            ..slow
        };
        assert_eq!(lich_convex_time(ctx, &api, &slow, &slow, false), 1.);
        assert_eq!(lich_convex_time(ctx, &api, &equal, &slow, true), 1.);
        assert!(trace.starts.is_empty());
        assert_eq!(lich_convex_time(ctx, &api, &equal, &slow, false), 0.25);
        assert_eq!(trace.starts, [(false, [0.1, 1.]), (true, [0.1, 0.5])]);
        assert_eq!(trace.fractions, [0.1, 0.25]);
    }
}

#[path = "convex_api.rs"]
pub(super) mod api;
