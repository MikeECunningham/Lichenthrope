/*
Bullet Continuous Collision Detection and Physics Library
Copyright (c) 2011 Advanced Micro Devices, Inc.  http://bulletphysics.org

This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
*/

// Original by Erwin Coumans, based on separating-axis work by Pierre
// Terdiman and clipping work by Simon Hobbs.

//! Altered port of Bullet 2.89's btPolyhedralContactClipping.cpp. The
//! adapter lends the polyhedron arrays and native scratch polygons for
//! one call. Projection, axis choice and contact clipping run here.

use super::shapes::{Transform, Vector, add, scale, vector};
use crate::collision::{cross, dot, sub};
use std::{array::from_fn, ffi::c_void, ptr, slice};

type V = [f32; 3];
const ZERO: V = [0.; 3];

fn rotate(t: &Transform, v: V) -> V {
    t.rows.map(|row| dot(row.0, v))
}
fn inverse(t: &Transform, v: V) -> V {
    from_fn(|i| dot(from_fn(|j| t.rows[j].0[i]), v))
}
fn point(t: &Transform, v: V) -> V {
    add(rotate(t, v), t.origin.0)
}
fn unit(v: V) -> V {
    scale(v, 1. / dot(v, v).sqrt())
}
fn orient(v: V, delta: V) -> V {
    if dot(delta, v) < 0. { scale(v, -1.) } else { v }
}

#[repr(C)]
struct FaceData {
    plane: *const [f32; 4],
    indices: *const i32,
    count: i32,
}

type ReadFace = unsafe extern "C" fn(*const c_void, i32, &mut FaceData);

#[repr(C)]
struct RawHull {
    obj: *const c_void,
    transform: *const Transform,
    vertices: *const Vector,
    edges: *const Vector,
    center: *const Vector,
    extent: *const Vector,
    radius: *const f32,
    read_face: ReadFace,
    n_vertices: i32,
    n_edges: i32,
    n_faces: i32,
}

struct Hull<'a> {
    raw: &'a RawHull,
    t: &'a Transform,
    vertices: &'a [Vector],
    edges: &'a [Vector],
}

#[derive(Clone, Copy)]
struct Face<'a> {
    normal: V,
    offset: f32,
    indices: &'a [i32],
}

// Empty btAlignedObjectArrays may have no allocation.
unsafe fn array<'a, T>(p: *const T, n: i32) -> &'a [T] {
    if n <= 0 {
        &[]
    } else {
        unsafe { slice::from_raw_parts(p, n as usize) }
    }
}

impl RawHull {
    // All member pointers and face arrays must remain valid and immutable
    // for the query. Center and extents are only read during SAT.
    unsafe fn borrow(&self) -> Hull<'_> {
        unsafe {
            Hull {
                raw: self,
                t: &*self.transform,
                vertices: array(self.vertices, self.n_vertices),
                edges: array(self.edges, self.n_edges),
            }
        }
    }
}

impl Hull<'_> {
    fn faces(&self) -> impl Iterator<Item = Face<'_>> {
        (0..self.raw.n_faces).map(|i| {
            let mut data = FaceData {
                plane: ptr::null(),
                indices: ptr::null(),
                count: 0,
            };
            unsafe { (self.raw.read_face)(self.raw.obj, i, &mut data) };
            let [x, y, z, offset] = unsafe { *data.plane };
            Face {
                normal: rotate(self.t, [x, y, z]),
                offset,
                indices: unsafe { array(data.indices, data.count) },
            }
        })
    }

    fn extremal_face(&self, axis: V, maximum: bool) -> Option<Face<'_>> {
        let mut best = if maximum { -f32::MAX } else { f32::MAX };
        let mut chosen = None;
        for face in self.faces() {
            let d = dot(face.normal, axis);
            let closer = if maximum { d > best } else { d < best };
            if closer {
                best = d;
                chosen = Some(face);
            }
        }
        chosen
    }

    fn project(&self, axis: V) -> Projection {
        let mut p = Projection {
            lo: f32::MAX,
            hi: -f32::MAX,
            low_point: ZERO,
            high_point: ZERO,
        };
        for v in self.vertices {
            let w = point(self.t, v.0);
            let d = dot(w, axis);
            if d < p.lo {
                p.lo = d;
                p.low_point = w;
            }
            if d > p.hi {
                p.hi = d;
                p.high_point = w;
            }
        }
        if p.lo > p.hi {
            std::mem::swap(&mut p.lo, &mut p.hi);
            std::mem::swap(&mut p.low_point, &mut p.high_point);
        }
        p
    }

    fn center(&self) -> V {
        point(self.t, unsafe { (*self.raw.center).0 })
    }

    fn internal_radius(&self, axis: V) -> f32 {
        let local = inverse(self.t, axis);
        let half = unsafe { (*self.raw.extent).0 };
        let r = unsafe { *self.raw.radius };
        let support = from_fn(|i| if local[i] < 0. { -half[i] } else { half[i] });
        let extent = dot(support, local);
        if extent > r { extent } else { r }
    }
}

struct Projection {
    lo: f32,
    hi: f32,
    low_point: V,
    high_point: V,
}
struct Witness {
    depth: f32,
    a: V,
    b: V,
}
fn overlap(a: Projection, b: Projection) -> Option<Witness> {
    if a.hi < b.lo || b.hi < a.lo {
        return None;
    }
    let d0 = a.hi - b.lo;
    let d1 = b.hi - a.lo;
    Some(if d0 < d1 {
        Witness {
            depth: d0,
            a: a.high_point,
            b: b.low_point,
        }
    } else {
        Witness {
            depth: d1,
            a: a.low_point,
            b: b.high_point,
        }
    })
}

fn internal_depth(a: &Hull, b: &Hull, delta: V, axis: V) -> f32 {
    let projection = dot(delta, axis);
    let radius = b.internal_radius(axis) + a.internal_radius(axis);
    let lo = radius + projection;
    let hi = radius - projection;
    if lo < hi { lo } else { hi }
}

#[unsafe(no_mangle)]
extern "C" fn lich_clip_inverse(t: &Transform, d: &Vector, out: &mut Vector) {
    *out = vector(inverse(t, d.0));
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_clip_internal(
    a: &RawHull,
    b: &RawHull,
    delta: &Vector,
    axis: &Vector,
    minimum: f32,
) -> i32 {
    let a = unsafe { a.borrow() };
    let b = unsafe { b.borrow() };
    // An unordered comparison cannot eliminate the candidate axis.
    if internal_depth(&a, &b, delta.0, axis.0) > minimum {
        0
    } else {
        1
    }
}

#[repr(C)]
struct AxisResult {
    expected: i32,
    actual: i32,
    changed: i32,
    contact: i32,
    axis: Vector,
    normal: Vector,
    point: Vector,
    depth: f32,
}

struct EdgePair {
    a: V,
    b: V,
    witness: Witness,
}

impl EdgePair {
    fn report(self, delta: V, out: &mut AxisResult) {
        const LIMIT: f32 = 1e30;
        let translation = sub(self.witness.b, self.witness.a);
        let ab = dot(self.a, self.b);
        let at = dot(self.a, translation);
        let bt = dot(self.b, translation);
        let denom = 1. - ab * ab;
        let mut ta = if denom == 0. {
            0.
        } else {
            ((at - bt * ab) / denom).clamp(-LIMIT, LIMIT)
        };
        let mut tb = ta * ab - bt;
        if tb < -LIMIT || tb > LIMIT {
            tb = tb.clamp(-LIMIT, LIMIT);
            ta = (tb * ab + at).clamp(-LIMIT, LIMIT);
        }
        let offset = scale(self.b, tb);
        let between = add(sub(translation, scale(self.a, ta)), offset);
        let d2 = dot(between, between);
        if d2 > f32::EPSILON {
            let d = d2.sqrt();
            out.normal = vector(orient(scale(between, 1. / d), delta));
            out.point = vector(add(self.witness.b, offset));
            out.depth = -d;
            out.contact = 1;
        }
    }
}

fn separating_axis(a: &Hull, b: &Hull, internal: bool, out: &mut AxisResult) -> bool {
    let delta = sub(a.center(), b.center());
    let mut minimum = f32::MAX;
    let mut closest = None;
    let mut test = |axis: V, edges: Option<(V, V)>| {
        let axis = orient(axis, delta);
        out.expected = out.expected.wrapping_add(1);
        if internal && internal_depth(a, b, delta, axis) > minimum {
            return true;
        }
        out.actual = out.actual.wrapping_add(1);
        let Some(witness) = overlap(a.project(axis), b.project(axis)) else {
            return false;
        };
        if witness.depth < minimum {
            minimum = witness.depth;
            out.axis = vector(axis);
            out.changed = 1;
            closest = edges.map(|(a, b)| EdgePair { a, b, witness });
        }
        true
    };
    for face in a.faces().chain(b.faces()) {
        if !test(face.normal, None) {
            return false;
        }
    }
    for e0 in a.edges {
        let first = rotate(a.t, e0.0);
        for e1 in b.edges {
            let second = rotate(b.t, e1.0);
            let axis = cross(first, second);
            if axis.iter().any(|n| n.abs() > 1e-6) && !test(unit(axis), Some((first, second))) {
                return false;
            }
        }
    }
    if let Some(edge) = closest {
        edge.report(delta, out);
    }
    if out.changed != 0 && dot(delta, out.axis.0) < 0. {
        out.axis = vector(out.axis.0.map(|x| -x));
    }
    true
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_clip_axis(
    a: &RawHull,
    b: &RawHull,
    internal: i32,
    out: &mut AxisResult,
) -> i32 {
    let a = unsafe { a.borrow() };
    let b = unsafe { b.borrow() };
    i32::from(separating_axis(&a, &b, internal != 0, out))
}

fn clip_plane(input: &[Vector], normal: V, offset: f32, mut emit: impl FnMut(Vector)) {
    if input.len() < 2 {
        return;
    }
    let mut first = input[input.len() - 1].0;
    let mut ds = dot(normal, first) + offset;
    for &last in input {
        let de = dot(normal, last.0) + offset;
        // Plane equality counts as outside. Crossings precede the incoming
        // vertex, which matters to the manifold's point replacement order.
        if (ds < 0.) != (de < 0.) {
            emit(vector(add(
                first,
                scale(sub(last.0, first), ds / (ds - de)),
            )));
        }
        if de < 0. {
            emit(last);
        }
        first = last.0;
        ds = de;
    }
}

type Buffer = *mut c_void;
type Push = unsafe extern "C" fn(Buffer, &Vector);
type Contact = unsafe extern "C" fn(Buffer, &Vector, &Vector, f32);

#[repr(C)]
struct Polygons {
    first: Buffer,
    second: Buffer,
    result: Buffer,
    data: unsafe extern "C" fn(Buffer, &mut i32) -> *const Vector,
    clear: unsafe extern "C" fn(Buffer, i32),
    push: Push,
    report: Contact,
}

impl Polygons {
    // Only the other scratch polygon may be mutated during a traversal.
    unsafe fn vertices(&self, p: Buffer) -> &[Vector] {
        let mut n = 0;
        let points = unsafe { (self.data)(p, &mut n) };
        unsafe { array(points, n) }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_clip_plane(
    input: *const Vector,
    count: i32,
    out: Buffer,
    push: Push,
    normal: &Vector,
    offset: f32,
) {
    let vertices = unsafe { array(input, count) };
    clip_plane(vertices, normal.0, offset, |p| unsafe { push(out, &p) });
}

unsafe fn clip_hulls(
    axis: V,
    a: &Hull,
    b: Option<&Hull>,
    scratch: &Polygons,
    minimum: f32,
    maximum: f32,
) {
    let mut input = scratch.first;
    let mut output = scratch.second;
    let mut separating = axis;
    if let Some(b) = b {
        separating = unit(axis);
        unsafe { (scratch.clear)(input, 0) };
        // No witness can be generated from an empty hull or zero axis.
        let Some(face) = b.extremal_face(separating, true) else {
            return;
        };
        for &index in face.indices {
            let Some(v) = b.vertices.get(index as usize) else {
                return;
            };
            let world = vector(point(b.t, v.0));
            unsafe { (scratch.push)(input, &world) };
        }
    }
    let size = unsafe { scratch.vertices(input) }.len();
    unsafe { (scratch.clear)(output, size as i32) };
    let Some(face) = a.extremal_face(separating, false) else {
        return;
    };
    for i in 0..face.indices.len() {
        let Some(&first) = a.vertices.get(face.indices[i] as usize) else {
            return;
        };
        let next = face.indices[(i + 1) % face.indices.len()];
        let Some(&second) = a.vertices.get(next as usize) else {
            return;
        };
        let edge = rotate(a.t, sub(first.0, second.0));
        let normal = cross(edge, face.normal).map(|x| -x);
        let offset = -dot(point(a.t, first.0), normal);
        let vertices = unsafe { scratch.vertices(input) };
        clip_plane(vertices, normal, offset, |p| unsafe {
            (scratch.push)(output, &p)
        });
        std::mem::swap(&mut input, &mut output);
        unsafe { (scratch.clear)(output, 0) };
    }
    let offset = face.offset - dot(face.normal, a.t.origin.0);
    let normal = vector(separating);
    for &vertex in unsafe { scratch.vertices(input) } {
        let d = dot(face.normal, vertex.0) + offset;
        let depth = if d <= minimum { minimum } else { d };
        if depth <= maximum {
            unsafe { (scratch.report)(scratch.result, &normal, &vertex, depth) };
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_clip_hulls(
    axis: &Vector,
    a: &RawHull,
    b: *const RawHull,
    scratch: &Polygons,
    minimum: f32,
    maximum: f32,
) {
    let a = unsafe { a.borrow() };
    let b = unsafe { b.as_ref().map(|h| h.borrow()) };
    unsafe { clip_hulls(axis.0, &a, b.as_ref(), scratch, minimum, maximum) };
}

#[cfg(test)]
mod tests {
    use super::*;

    const X: V = [1., 0., 0.];
    const Y: V = [0., 1., 0.];
    const Z: V = [0., 0., 1.];

    fn result() -> AxisResult {
        AxisResult {
            expected: 0,
            actual: 0,
            changed: 0,
            contact: 0,
            axis: vector(ZERO),
            normal: vector(ZERO),
            point: vector(ZERO),
            depth: 0.,
        }
    }

    struct Fixture {
        vertices: [Vector; 8],
        t: Transform,
        center: Vector,
        extent: Vector,
    }

    impl Fixture {
        fn cube(origin: V) -> Self {
            Self {
                vertices: [
                    [-1., -1., 1.],
                    [1., -1., 1.],
                    [1., 1., 1.],
                    [-1., 1., 1.],
                    [-1., -1., -1.],
                    [1., -1., -1.],
                    [1., 1., -1.],
                    [-1., 1., -1.],
                ]
                .map(vector),
                t: Transform {
                    rows: [X, Y, Z].map(vector),
                    origin: vector(origin),
                },
                center: vector(ZERO),
                extent: vector([0.5; 3]),
            }
        }
        fn raw(&self, n_faces: i32) -> RawHull {
            unsafe extern "C" fn face(_: *const c_void, index: i32, out: &mut FaceData) {
                static PLANES: [[f32; 4]; 3] =
                    [[0., 0., 1., -1.], [1., 0., 0., -1.], [0., 1., 0., -1.]];
                static FACES: [[i32; 4]; 3] = [[0, 1, 2, 3], [1, 5, 6, 2], [2, 6, 7, 3]];
                out.plane = &PLANES[index as usize];
                out.indices = FACES[index as usize].as_ptr();
                out.count = 4;
            }
            RawHull {
                obj: ptr::null(),
                transform: &self.t,
                vertices: self.vertices.as_ptr(),
                edges: ptr::null(),
                center: &self.center,
                extent: &self.extent,
                radius: &0.5,
                read_face: face,
                n_vertices: 8,
                n_edges: 0,
                n_faces,
            }
        }
    }

    #[test]
    fn plane_crossings_follow_polygon_order_and_exclude_coplanar_edges() {
        let fixture = Fixture::cube(ZERO);
        let points = &fixture.vertices[..4];
        let mut out = Vec::new();
        clip_plane(points, X, 0., |v| out.push(v.0));
        assert_eq!(
            out,
            [[-1., -1., 1.], [0., -1., 1.], [0., 1., 1.], [-1., 1., 1.]]
        );
        out.clear();
        clip_plane(points, Z, -1., |v| out.push(v.0));
        clip_plane(&points[..1], Z, -2., |v| out.push(v.0));
        assert!(out.is_empty());
    }

    #[test]
    fn equal_projection_depth_chooses_low_a_and_high_b() {
        let a = Fixture::cube(ZERO);
        let raw = a.raw(3);
        let hull = unsafe { raw.borrow() };
        let w = overlap(hull.project(X), hull.project(X)).unwrap();
        assert_eq!(w.depth, 2.);
        assert_eq!(w.a, [-1., -1., 1.]);
        assert_eq!(w.b, [1., -1., 1.]);
    }

    #[test]
    fn internal_bounds_reduce_projection_count_without_changing_axis() {
        let a = Fixture::cube(ZERO);
        let b = Fixture::cube([0., 0., -1.75]);
        for (internal, actual) in [(0, 6), (1, 2)] {
            let mut out = result();
            let status = unsafe { lich_clip_axis(&a.raw(3), &b.raw(3), internal, &mut out) };
            assert_eq!(status, 1);
            assert_eq!((out.expected, out.actual), (6, actual));
            assert_eq!(out.axis.0, Z);
            assert_eq!(out.contact, 0);
        }
    }

    #[test]
    fn failed_later_axis_retains_earlier_witness() {
        let a = Fixture::cube(ZERO);
        let b = Fixture::cube([3., 0., 0.]);
        let mut out = result();
        let status = unsafe { lich_clip_axis(&a.raw(3), &b.raw(3), 0, &mut out) };
        assert_eq!(status, 0);
        assert_eq!(out.actual, 2);
        assert_eq!(out.changed, 1);
        assert_eq!(out.axis.0, Z);
    }

    #[test]
    fn closest_edges_orient_normal_and_suppress_tiny_separation() {
        let pair = |z| EdgePair {
            a: X,
            b: Y,
            witness: Witness {
                depth: 1.,
                a: ZERO,
                b: [3., 2., z],
            },
        };
        let mut out = result();
        pair(-0.0001).report(Z, &mut out);
        assert_eq!(out.contact, 0);
        pair(-1.).report(Z, &mut out);
        assert_eq!(out.contact, 1);
        assert_eq!(out.normal.0, Z);
        assert_eq!(out.point.0, [3., 0., -1.]);
        assert_eq!(out.depth, -1.);
    }

    type Hits = Vec<(V, V, f32)>;

    fn contacts(axis: V, from_hull: bool, minimum: f32, maximum: f32) -> Hits {
        unsafe extern "C" fn data(raw: Buffer, n: &mut i32) -> *const Vector {
            let v = unsafe { &*raw.cast::<Vec<Vector>>() };
            *n = v.len() as i32;
            v.as_ptr()
        }
        unsafe extern "C" fn clear(raw: Buffer, n: i32) {
            let v = unsafe { &mut *raw.cast::<Vec<Vector>>() };
            v.clear();
            v.reserve(n as usize);
        }
        unsafe extern "C" fn push(raw: Buffer, v: &Vector) {
            unsafe { (*raw.cast::<Vec<Vector>>()).push(*v) };
        }
        unsafe extern "C" fn report(raw: Buffer, n: &Vector, p: &Vector, d: f32) {
            unsafe { (*raw.cast::<Hits>()).push((n.0, p.0, d)) };
        }
        let a = Fixture::cube(ZERO);
        let mut b = Fixture::cube([0., 0., -0.25]);
        for v in &mut b.vertices {
            v.0[0] *= 0.5;
            v.0[1] *= 0.5;
        }
        let mut one: Vec<_> = b.vertices[..4]
            .iter()
            .map(|v| vector(point(&b.t, v.0)))
            .collect();
        let mut two = vec![vector(X)];
        let mut hits = Vec::new();
        let scratch = Polygons {
            first: (&raw mut one).cast(),
            second: (&raw mut two).cast(),
            result: (&raw mut hits).cast(),
            data,
            clear,
            push,
            report,
        };
        let raw = b.raw(1);
        let other = if from_hull {
            &raw as *const RawHull
        } else {
            ptr::null()
        };
        unsafe { lich_clip_hulls(&vector(axis), &a.raw(1), other, &scratch, minimum, maximum) };
        assert_eq!(one.len(), 4);
        assert!(two.is_empty());
        hits
    }

    #[test]
    fn hull_clipping_normalizes_axis_and_keeps_points_at_limit() {
        let hits = contacts([0., 0., -3.], true, -0.125, -0.125);
        assert_eq!(hits.len(), 4);
        assert_eq!(hits[0], ([0., 0., -1.], [-0.5, -0.5, 0.75], -0.125));
        assert!(contacts(Z, true, -0.125, -0.13).is_empty());
    }

    #[test]
    fn face_clipping_preserves_supplied_normal() {
        let hits = contacts([0., 0., -3.], false, -1., 0.);
        assert_eq!(hits.len(), 4);
        assert_eq!(hits[3], ([0., 0., -3.], [-0.5, 0.5, 0.75], -0.25));
    }
}
#[path = "clipping_api.rs"]
pub(super) mod api;
