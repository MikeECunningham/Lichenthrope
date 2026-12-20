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

//! Altered port of Bullet 2.89 btConvexPolyhedron.cpp. The edge list feeds
//! SAT, and its inscribed box can reject whole sets of projection tests.
//! Preserve corner order, the 1024-step refinement and the first tied vertex.

use super::shapes::{Transform, Vector, add, scale, vector};
use crate::collision::{cross, dot, sub};
use std::{array::from_fn, ffi::c_void, mem::MaybeUninit, ptr, slice};

type V = [f32; 3];
type Plane = [f32; 4];

#[repr(C)]
struct RawFace {
    indices: *const i32,
    count: i32,
    plane: Plane,
}

#[repr(C)]
struct Bounds {
    center: Vector,
    extents: Vector,
    sum: Vector,
    span: Vector,
    radius: f32,
}

unsafe fn array<'a, T>(p: *const T, n: i32) -> &'a [T] {
    if n <= 0 {
        &[]
    } else {
        unsafe { slice::from_raw_parts(p, n as usize) }
    }
}

fn almost_zero(v: V) -> bool {
    !v.iter().any(|&x| f64::from(x.abs()) > 1e-6)
}

fn unique_edges(vertices: &[Vector], face: &[i32], edges: &mut Vec<Vector>) {
    for (j, &a) in face.iter().enumerate() {
        let b = face[(j + 1) % face.len()];
        // The native unordered pair puts the larger vertex number first.
        let d = sub(vertices[a.min(b) as usize].0, vertices[a.max(b) as usize].0);
        let edge = scale(d, 1. / dot(d, d).sqrt());
        if !edges
            .iter()
            .any(|e| almost_zero(sub(e.0, edge)) || almost_zero(add(e.0, edge)))
        {
            edges.push(vector(edge));
        }
    }
}

#[derive(Default)]
struct Surface {
    area: f32,
    moment: V,
}

impl Surface {
    fn add_face(&mut self, vertices: &[Vector], face: &[i32]) {
        let Some((&index, tail)) = face.split_first() else {
            return;
        };
        let origin = vertices[index as usize].0;
        for pair in tail.windows(2) {
            let b = vertices[pair[0] as usize].0;
            let c = vertices[pair[1] as usize].0;
            let n = cross(sub(origin, b), sub(origin, c));
            let area = dot(n, n).sqrt() * 0.5;
            let center = scale(add(add(origin, b), c), 1. / 3.);
            self.moment = add(self.moment, scale(center, area));
            self.area += area;
        }
    }

    fn center(&self) -> V {
        scale(self.moment, 1. / self.area)
    }
}

fn distance(point: V, [x, y, z, w]: Plane) -> f32 {
    dot(point, [x, y, z]) + w
}

fn contains(center: V, extents: V, planes: &[Plane]) -> bool {
    for corner in 0..8 {
        let p = add(
            center,
            from_fn(|i| {
                if corner & (4 >> i) == 0 {
                    extents[i]
                } else {
                    -extents[i]
                }
            }),
        );
        if planes.iter().any(|&plane| distance(p, plane) > 0.) {
            return false;
        }
    }
    true
}

fn inner_box(center: V, span: V, radius: f32, planes: &[Plane]) -> V {
    let r = radius / 3_f32.sqrt();
    let mut largest = 0;
    for i in 1..3 {
        if span[largest] < span[i] {
            largest = i;
        }
    }
    let mut extents = [r; 3];
    extents[largest] = span[largest] * 0.5;
    let shrink = (extents[largest] - r) / 1024.;
    // Shrink the longest axis until all corners fit. The other two axes
    // then grow together, restoring the last contained box on failure.
    for _ in 0..1024 {
        if contains(center, extents, planes) {
            let a = (largest + 1) % 3;
            let b = (largest + 2) % 3;
            let grow = (radius - r) / 1024.;
            for _ in 0..1024 {
                let mut next = extents;
                next[a] += grow;
                next[b] += grow;
                if !contains(center, next, planes) {
                    break;
                }
                extents = next;
            }
            return extents;
        }
        extents[largest] -= shrink;
    }
    [r; 3]
}

fn measure(vertices: &[Vector], planes: &[Plane], center: V) -> Bounds {
    let mut radius = f32::MAX;
    for &plane in planes {
        let d = distance(center, plane).abs();
        if d < radius {
            radius = d;
        }
    }
    let mut low = [f32::MAX; 3];
    let mut high = [-f32::MAX; 3];
    for &v in vertices {
        for axis in 0..3 {
            if v.0[axis] < low[axis] {
                low[axis] = v.0[axis];
            }
            if v.0[axis] > high[axis] {
                high[axis] = v.0[axis];
            }
        }
    }
    let span = sub(high, low);
    Bounds {
        center: vector(center),
        extents: vector(inner_box(center, span, radius, planes)),
        sum: vector(add(high, low)),
        span: vector(span),
        radius,
    }
}

type ReadFace = unsafe extern "C" fn(*const c_void, i32) -> RawFace;
type Append = unsafe extern "C" fn(*mut c_void, *const Vector, usize);

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_polyhedron_initialize(
    hull: *mut c_void,
    vertices: *const Vector,
    vertex_count: i32,
    existing: *const Vector,
    existing_count: i32,
    face_count: i32,
    read: ReadFace,
    append: Option<Append>,
    out: *mut Bounds,
) {
    // The nullable append hook distinguishes initialize from initialize2.
    // Copy the old edge list before the native array is allowed to grow.
    let vertices = unsafe { array(vertices, vertex_count) };
    let mut edges = if append.is_some() {
        unsafe { array(existing, existing_count) }.to_vec()
    } else {
        Vec::new()
    };
    let mut planes = Vec::with_capacity(face_count as usize);
    let mut surface = Surface::default();
    for i in 0..face_count {
        let face = unsafe { read(hull, i) };
        let indices = unsafe { array(face.indices, face.count) };
        if append.is_some() {
            unique_edges(vertices, indices, &mut edges);
        }
        surface.add_face(vertices, indices);
        planes.push(face.plane);
    }
    if let Some(add_edges) = append {
        let added = &edges[existing_count as usize..];
        if !added.is_empty() {
            unsafe { add_edges(hull, added.as_ptr(), added.len()) };
        }
    }
    unsafe { out.write(measure(vertices, &planes, surface.center())) };
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_polyhedron_contains(
    hull: *const c_void,
    count: i32,
    read: ReadFace,
    center: &Vector,
    extents: &Vector,
) -> bool {
    let planes: Vec<_> = (0..count).map(|i| unsafe { read(hull, i).plane }).collect();
    contains(center.0, extents.0, &planes)
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_polyhedron_project(
    vertices: *const Vector,
    count: i32,
    t: &Transform,
    direction: &Vector,
    minimum: *mut f32,
    maximum: *mut f32,
    near: *mut Vector,
    far: *mut Vector,
) {
    let (mut lo, mut hi) = (f32::MAX, -f32::MAX);
    for v in unsafe { array(vertices, count) } {
        let point = add(t.rows.map(|r| dot(r.0, v.0)), t.origin.0);
        let value = dot(point, direction.0);
        if value < lo {
            lo = value;
            unsafe { near.write(vector(point)) };
        }
        if value > hi {
            hi = value;
            unsafe { far.write(vector(point)) };
        }
    }
    if lo > hi {
        std::mem::swap(&mut lo, &mut hi);
        // Empty hulls swap the caller's witness storage, possibly unwritten.
        unsafe { ptr::swap(near.cast::<MaybeUninit<Vector>>(), far.cast()) };
    }
    unsafe {
        minimum.write(lo);
        maximum.write(hi);
    }
}

#[path = "polyhedron_api.rs"]
pub(super) mod api;

#[cfg(test)]
mod tests {
    use super::*;

    const FACE: [V; 4] = [[-2., -1., 3.], [2., -1., 3.], [2., 1., 3.], [-2., 1., 3.]];

    #[test]
    fn opposite_edges_share_a_direction_and_reinitialization_preserves_order() {
        let vertices = FACE.map(vector);
        let mut edges = Vec::new();
        unique_edges(&vertices, &[0, 1, 2, 3], &mut edges);
        unique_edges(&vertices, &[3, 2, 1, 0], &mut edges);
        assert_eq!(edges.len(), 2);
        assert_eq!(edges[0].0, [-1., 0., 0.]);
        assert_eq!(edges[1].0, [0., -1., 0.]);
        let mut surface = Surface::default();
        surface.add_face(&vertices, &[0, 1, 2, 3]);
        assert_eq!(surface.area, 8.);
        assert_eq!(surface.center(), [0., 0., 3.]);
    }

    #[test]
    fn inscribed_box_uses_full_long_axis_and_stays_inside_all_planes() {
        let planes = [
            [1., 0., 0., -2.],
            [-1., 0., 0., -2.],
            [0., 1., 0., -1.],
            [0., -1., 0., -1.],
            [0., 0., 1., -0.5],
            [0., 0., -1., -0.5],
        ];
        let b = measure(
            &[vector([-2., -1., -0.5]), vector([2., 1., 0.5])],
            &planes,
            [0.; 3],
        );
        let [x, y, z] = b.extents.0;
        assert_eq!(b.radius, 0.5);
        assert_eq!(x, 2.);
        assert_eq!(y, z);
        assert!(z > 0.499);
        assert!(contains(b.center.0, b.extents.0, &planes));
        assert!(!contains(b.center.0, [x, y, z + 0.001], &planes));
    }

    #[test]
    fn projection_ties_choose_first_witness_and_empty_input_swaps_storage() {
        let t = Transform {
            rows: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]].map(vector),
            origin: vector([0., 0., 2.]),
        };
        let verts = FACE.map(vector);
        let (mut lo, mut hi) = (0., 0.);
        let (mut a, mut b) = (vector([0.; 3]), vector([0.; 3]));
        let project = |count, lo: &mut f32, hi: &mut f32, a: &mut Vector, b: &mut Vector| unsafe {
            lich_polyhedron_project(
                verts.as_ptr(),
                count,
                &t,
                &vector([1., 0., 0.]),
                lo,
                hi,
                a,
                b,
            )
        };
        project(4, &mut lo, &mut hi, &mut a, &mut b);
        assert_eq!((lo, hi), (-2., 2.));
        assert_eq!(a.0, [-2., -1., 5.]);
        assert_eq!(b.0, [2., -1., 5.]);
        project(0, &mut lo, &mut hi, &mut a, &mut b);
        assert_eq!((lo, hi), (-f32::MAX, f32::MAX));
        assert_eq!(a.0, [2., -1., 5.]);
        assert_eq!(b.0, [-2., -1., 5.]);
    }
}
