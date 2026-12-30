/*
This source file is part of GIMPACT Library.

For the latest info, see http://gimpact.sourceforge.net/

Copyright (c) 2007 Francisco Leon Najera. C.C. 80087371.
email: projectileman@yahoo.com


This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
*/

//! Altered Rust port of Bullet 2.89's btTriangleShapeEx.cpp, the GImpact
//! polygon clipper in btClipPolygon.h and its edge planes in btGeometryOperations.h.
//! Scratch space stays on the stack, including in the mesh-pair callback.

use super::shapes::{Transform, Vector, add, scale, vector};
use crate::collision::{cross, dot, sub};
use std::{mem::MaybeUninit, ptr, slice};

type V = [f32; 3];
type Triangle = [Vector; 3];
const MAX_POINTS: usize = 16;
const ZERO: V = [0.; 3];

#[repr(C)]
#[derive(Clone, Copy)]
struct Plane {
    normal: V,
    offset: f32,
}

impl Plane {
    fn through(vertex: V, direction: V) -> Self {
        // The scalar Bullet build performs reciprocal multiplication.
        // A degenerate face retains Bullet's unordered comparisons.
        let normal = scale(direction, 1. / dot(direction, direction).sqrt());
        Self {
            normal,
            offset: dot(vertex, normal),
        }
    }
    fn triangle(vertices: &Triangle) -> Self {
        let [a, b, c] = vertices.map(|p| p.0);
        Self::through(a, cross(sub(b, a), sub(c, a)))
    }
    fn edge(self, a: V, b: V) -> Self {
        Self::through(b, cross(sub(b, a), self.normal))
    }
    fn distance(self, v: V) -> f32 {
        dot(v, self.normal) - self.offset
    }
    fn separates(self, vertices: &Triangle, margin: f32) -> bool {
        vertices.iter().all(|p| self.distance(p.0) - margin > 0.)
    }
}

#[repr(C)]
struct Primitive {
    vertices: Triangle,
    plane: Plane,
    margin: f32,
    dummy: MaybeUninit<f32>,
}

#[repr(C)]
struct Contact {
    depth: f32,
    count: i32,
    plane: Plane,
    points: [Vector; MAX_POINTS],
}

struct Polygon {
    points: [Vector; MAX_POINTS],
    len: usize,
}

impl Polygon {
    fn empty() -> Self {
        Self {
            points: [vector(ZERO); MAX_POINTS],
            len: 0,
        }
    }
    fn slice(&self) -> &[Vector] {
        &self.points[..self.len]
    }
    fn push(&mut self, p: Vector) {
        // Valid triangle clipping fits in sixteen slots. Bound the number
        // of ties too when the separate merge API receives a larger list.
        if self.len < MAX_POINTS {
            self.points[self.len] = p;
            self.len += 1;
        }
    }
}

fn clip_plane(plane: Plane, input: &[Vector]) -> Polygon {
    let mut out = Polygon::empty();
    let Some(&first) = input.first() else {
        return out;
    };
    let mut previous = first;
    let mut distance = plane.distance(first.0);
    let mut outside = distance > f32::EPSILON;
    if !outside {
        out.push(first);
    }
    // GImpact emits the first point again on the closing edge. The point
    // order and repetitions feed the reverse iteration of GImpact contacts.
    for &p in input[1..].iter().chain(&input[..1]) {
        let next = plane.distance(p.0);
        let reject = next > f32::EPSILON;
        if reject != outside {
            let t = -distance / (next - distance);
            let q = add(scale(previous.0, 1. - t), scale(p.0, t));
            out.push(vector(q));
        }
        if !reject {
            out.push(p);
        }
        previous = p;
        distance = next;
        outside = reject;
    }
    out
}

impl Primitive {
    fn overlaps(&self, other: &Self) -> bool {
        let margin = self.margin + other.margin;
        !self.plane.separates(&other.vertices, margin)
            && !other.plane.separates(&self.vertices, margin)
    }
    fn clip(&self, other: &Triangle) -> Polygon {
        let [a, b, c] = self.vertices.map(|v| v.0);
        let first = clip_plane(self.plane.edge(a, b), other);
        if first.len == 0 {
            return first;
        }
        let second = clip_plane(self.plane.edge(b, c), first.slice());
        if second.len == 0 {
            return second;
        }
        clip_plane(self.plane.edge(c, a), second.slice())
    }
    fn deepest(&self, other: &Triangle, margin: f32) -> Option<Merged> {
        let polygon = self.clip(other);
        if polygon.len == 0 {
            return None;
        }
        let best = merge(self.plane, margin, polygon.slice());
        (best.points.len != 0).then_some(best)
    }
}

struct Merged {
    depth: f32,
    points: Polygon,
}

impl Merged {
    // GIM_TRIANGLE_CONTACT's default constructor leaves all fields
    // uninitialized. Write only the live subset, preserving the normal in
    // merge_points and the untouched tail in both public entry points.
    unsafe fn store(&self, out: *mut Contact) {
        unsafe {
            (*out).depth = self.depth;
            (*out).count = self.points.len as i32;
            ptr::copy_nonoverlapping(
                self.points.points.as_ptr(),
                (&raw mut (*out).points).cast::<Vector>(),
                self.points.len,
            );
        }
    }
}

fn merge(plane: Plane, margin: f32, points: &[Vector]) -> Merged {
    let mut best = Merged {
        depth: -1000.,
        points: Polygon::empty(),
    };
    for &p in points {
        let depth = -plane.distance(p.0) + margin;
        if depth >= 0. {
            if depth > best.depth {
                best.depth = depth;
                best.points.len = 0;
                best.points.push(p);
            } else if depth + f32::EPSILON >= best.depth {
                best.points.push(p);
            }
        }
    }
    best
}

fn contacts(a: &Primitive, b: &Primitive) -> Option<(Plane, Merged)> {
    let margin = a.margin + b.margin;
    let first = a.deepest(&b.vertices, margin)?;
    let second = b.deepest(&a.vertices, margin)?;
    if second.depth < first.depth {
        Some((b.plane, second))
    } else {
        // btVector4 inherits the scalar btVector3 operator*=, which flips
        // XYZ but keeps the plane offset unchanged.
        let normal = Plane {
            normal: scale(a.plane.normal, -1.),
            ..a.plane
        };
        Some((normal, first))
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_gimpact_merge(
    plane: *const Plane,
    margin: f32,
    points: *const Vector,
    count: i32,
    out: *mut Contact,
) {
    let input = if count <= 0 {
        &[]
    } else {
        unsafe { slice::from_raw_parts(points, count as usize) }
    };
    let merged = merge(unsafe { *plane }, margin, input);
    unsafe { merged.store(out) };
}

#[unsafe(no_mangle)]
extern "C" fn lich_gimpact_overlap(a: &Primitive, b: &Primitive) -> i32 {
    i32::from(a.overlaps(b))
}

#[unsafe(no_mangle)]
extern "C" fn lich_gimpact_shape_overlap(
    a: &Triangle,
    b: &Triangle,
    margin_a: f32,
    margin_b: f32,
) -> i32 {
    let margin = margin_a + margin_b;
    let first = Plane::triangle(a);
    let second = Plane::triangle(b);
    i32::from(!first.separates(b, margin) && !second.separates(a, margin))
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_gimpact_clip(
    a: *const Primitive,
    b: *const Triangle,
    out: *mut Vector,
) -> i32 {
    // The incident triangle need not have a plane yet.
    let polygon = unsafe { (&*a).clip(&*b) };
    if polygon.len != 0 {
        unsafe { ptr::copy_nonoverlapping(polygon.points.as_ptr(), out, polygon.len) };
    }
    polygon.len as i32
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_gimpact_contacts(a: &Primitive, b: &Primitive, out: *mut Contact) -> i32 {
    let Some((plane, merged)) = contacts(a, b) else {
        return 0;
    };
    unsafe {
        (*out).plane = plane;
        merged.store(out);
    }
    1
}

// The primitive manager initializes vertices and margin only. Fill the
// plane before borrowing the primitive as a fully initialized Rust value.
unsafe fn transform(t: &Transform, tri: *mut Primitive) {
    let local = unsafe { (*tri).vertices };
    let world = local.map(|p| vector(add(t.rows.map(|r| dot(r.0, p.0)), t.origin.0)));
    unsafe {
        (*tri).vertices = world;
        (*tri).plane = Plane::triangle(&world);
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_gimpact_triangle_pair(
    ta: &Transform,
    tb: &Transform,
    a: *mut Primitive,
    b: *mut Primitive,
    out: *mut Contact,
) -> i32 {
    unsafe {
        transform(ta, a);
        transform(tb, b);
        let a = &*a;
        let b = &*b;
        if !a.overlaps(b) {
            return 0;
        }
        lich_gimpact_contacts(a, b, out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const X: V = [1., 0., 0.];
    const Y: V = [0., 1., 0.];
    const Z: V = [0., 0., 1.];

    fn triangle(z: f32, margin: f32) -> Primitive {
        let vertices = [ZERO, X, Y].map(|v| vector(add(v, scale(Z, z))));
        Primitive {
            vertices,
            plane: Plane::triangle(&vertices),
            margin,
            dummy: MaybeUninit::uninit(),
        }
    }
    fn sentinel() -> Contact {
        Contact {
            depth: 42.,
            count: 2,
            plane: Plane {
                normal: X,
                offset: 8.,
            },
            points: [vector([9.; 3]); MAX_POINTS],
        }
    }

    #[test]
    fn overlap_includes_both_margins_at_equality() {
        let a = triangle(0., 0.125);
        let b = triangle(0.25, 0.125);
        let c = triangle(0.25 + f32::EPSILON, 0.125);
        for (other, expected) in [(&b, 1), (&c, 0)] {
            assert_eq!(lich_gimpact_overlap(&a, other), expected);
            assert_eq!(
                lich_gimpact_shape_overlap(&a.vertices, &other.vertices, a.margin, other.margin),
                expected
            );
        }
    }

    #[test]
    fn clipper_preserves_closing_points_at_each_edge() {
        let a = triangle(1., 0.);
        let clipped = a.clip(&a.vertices);
        let p = a.vertices.map(|v| v.0);
        assert_eq!(clipped.len, 6);
        assert_eq!(
            clipped.points[..6].iter().map(|v| v.0).collect::<Vec<_>>(),
            [p[0], p[1], p[2], p[0], p[0], p[0]]
        );
    }

    #[test]
    fn epsilon_is_inclusive_and_blend_reaches_the_actual_plane() {
        let plane = Plane {
            normal: X,
            offset: 0.,
        };
        let input = [[-1., 0., 0.], [1., 2., 0.], [f32::EPSILON, 1., 0.]].map(vector);
        let out = clip_plane(plane, &input);
        assert_eq!(out.len, 5);
        assert_eq!(out.points[1].0, Y);
        assert_eq!(out.points[3].0, input[2].0);
        assert_eq!(out.points[4].0, input[0].0);
    }

    #[test]
    fn merge_replaces_a_new_maximum_before_accepting_epsilon_ties() {
        let plane = Plane {
            normal: Z,
            offset: 0.,
        };
        let points = [
            [1., 0., -0.5],
            [2., 0., -1.],
            [3., 0., -1. + f32::EPSILON],
            [4., 0., -1. + 2. * f32::EPSILON],
            [5., 0., 1.],
        ]
        .map(vector);
        let mut out = sentinel();
        unsafe { lich_gimpact_merge(&plane, 0., points.as_ptr(), points.len() as i32, &mut out) };
        assert_eq!((out.depth, out.count), (1., 2));
        assert_eq!(out.points[0].0, points[1].0);
        assert_eq!(out.points[1].0, points[2].0);
        assert_eq!(out.points[2].0, [9.; 3]);
        assert_eq!(out.plane.normal, X);
        unsafe { lich_gimpact_merge(&plane, 0., ptr::null(), 0, &mut out) };
        assert_eq!((out.depth, out.count), (-1000., 0));
    }

    #[test]
    fn equal_depth_flips_xyz_without_changing_the_plane_offset() {
        let a = triangle(2., 0.125);
        let b = triangle(2., 0.25);
        let (plane, merged) = contacts(&a, &b).unwrap();
        assert_eq!(plane.normal, scale(Z, -1.));
        assert_eq!(plane.offset, 2.);
        assert_eq!(merged.depth, 0.375);
        assert_eq!(merged.points.len, 6);
    }

    #[test]
    fn shallower_second_direction_supplies_its_own_points_and_normal() {
        let a = triangle(1., 0.125);
        let b = triangle(0.875, 0.125);
        let (plane, merged) = contacts(&a, &b).unwrap();
        assert_eq!(plane.normal, Z);
        assert_eq!(plane.offset, 0.875);
        assert_eq!(merged.depth, 0.125);
        assert_eq!(merged.points.points[0].0, Z);
    }

    #[test]
    fn transformed_pair_rebuilds_planes_and_preserves_output_on_rejection() {
        let mut a = triangle(0., 0.);
        let mut b = triangle(0., 0.);
        let ta = Transform {
            rows: [X, Z, scale(Y, -1.)].map(vector),
            origin: vector([0., 3., 0.]),
        };
        let tb = Transform {
            origin: vector([0., 4., 0.]),
            ..ta
        };
        let mut out = sentinel();
        let ok = unsafe { lich_gimpact_triangle_pair(&ta, &tb, &mut a, &mut b, &mut out) };
        assert_eq!(ok, 0);
        assert_eq!(a.plane.normal, Y);
        assert_eq!((a.plane.offset, b.plane.offset), (3., 4.));
        assert_eq!((out.depth, out.count, out.plane.offset), (42., 2, 8.));
        assert_eq!(out.points[0].0, [9.; 3]);
    }

    #[test]
    fn zero_area_planes_do_not_generate_contacts() {
        let a = triangle(0., 0.);
        let mut b = triangle(0., 0.);
        b.vertices[2] = b.vertices[1];
        b.plane = Plane::triangle(&b.vertices);
        assert!(a.overlaps(&b));
        assert!(contacts(&a, &b).is_none());
    }
}

#[cfg(not(feature = "game"))]
mod api {
    use super::super::{
        bullet_abi::{Object, field},
        bullet_array::method,
    };
    use super::*;
    #[unsafe(export_name = "_ZN17btTriangleShapeEx25overlap_test_conservativeERKS_")]
    unsafe extern "C" fn shape(a: Object, b: Object) -> bool {
        unsafe {
            let margin = |s| method::<extern "C" fn(Object) -> f32>(s, 12)(s);
            lich_gimpact_shape_overlap(
                &*field(a.cast_mut(), 80),
                &*field(b.cast_mut(), 80),
                margin(a),
                margin(b),
            ) != 0
        }
    }
    #[unsafe(export_name = "_ZN19btPrimitiveTriangle13clip_triangleERS_P9btVector3")]
    unsafe extern "C" fn clip(a: *const Primitive, b: *const Primitive, out: *mut Vector) -> i32 {
        unsafe { lich_gimpact_clip(a, b.cast(), out) }
    }
    #[unsafe(export_name = "_ZN19btPrimitiveTriangle25overlap_test_conservativeERKS_")]
    extern "C" fn overlap(a: &Primitive, b: &Primitive) -> bool {
        lich_gimpact_overlap(a, b) != 0
    }
    #[unsafe(export_name = "_ZN19btPrimitiveTriangle35find_triangle_collision_clip_methodERS_R20GIM_TRIANGLE_CONTACT")]
    unsafe extern "C" fn contacts(a: &Primitive, b: &Primitive, out: *mut Contact) -> bool {
        unsafe { lich_gimpact_contacts(a, b, out) != 0 }
    }
    #[unsafe(export_name = "_ZN20GIM_TRIANGLE_CONTACT12merge_pointsERK9btVector4fPK9btVector3i")]
    unsafe extern "C" fn merge(
        out: *mut Contact,
        plane: *const Plane,
        margin: f32,
        points: *const Vector,
        n: i32,
    ) {
        unsafe { lich_gimpact_merge(plane, margin, points, n, out) }
    }
}

pub(super) unsafe fn intersect(
    a: *const std::ffi::c_void,
    b: *const std::ffi::c_void,
    x: *mut std::ffi::c_void,
    y: *mut std::ffi::c_void,
    out: *mut std::ffi::c_void,
) -> i32 {
    unsafe { lich_gimpact_triangle_pair(&*a.cast(), &*b.cast(), x.cast(), y.cast(), out.cast()) }
}
pub(super) unsafe fn conservative(a: *const std::ffi::c_void, b: *const std::ffi::c_void) -> bool {
    unsafe {
        lich_gimpact_shape_overlap(
            &*a.byte_add(80).cast(),
            &*b.byte_add(80).cast(),
            a.byte_add(60).cast::<f32>().read(),
            b.byte_add(60).cast::<f32>().read(),
        ) != 0
    }
}
