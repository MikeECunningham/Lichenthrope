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
// Altered for Lichenthrope. Rust port of Bullet 2.89 GImpact collision traversal.
// SPDX-License-Identifier: Zlib

//! Preserve the order of mesh parts, candidate pairs and clipped points.
//! Game callbacks observe the current part and face identifiers, including
//! on rejected pairs. Native wrappers and mesh locks outlive each traversal.

use crate::collision::{dot, sub};
use std::{
    array::from_fn,
    ffi::c_void,
    mem::{MaybeUninit, offset_of, size_of},
};

type Handle = *mut c_void;
type V = [f32; 3];
type Matrix = [V; 3];

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector(V, MaybeUninit<f32>);

impl Vector {
    fn new(x: V) -> Self {
        Self(x, MaybeUninit::new(0.))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Frame {
    rows: [Vector; 3],
    origin: Vector,
}

fn transpose(m: Matrix) -> Matrix {
    from_fn(|i| from_fn(|j| m[j][i]))
}
fn rotate(m: Matrix, p: V) -> V {
    m.map(|r| dot(r, p))
}
fn add(a: V, b: V) -> V {
    from_fn(|i| a[i] + b[i])
}
fn scale(v: V, f: f32) -> V {
    v.map(|x| x * f)
}

impl Frame {
    fn basis(self) -> Matrix {
        self.rows.map(|r| r.0)
    }
    fn world(self, p: V) -> V {
        add(rotate(self.basis(), p), self.origin.0)
    }
    fn inverse(self) -> Self {
        let inv = transpose(self.basis());
        Self {
            rows: inv.map(Vector::new),
            origin: Vector::new(rotate(inv, self.origin.0.map(|x| -x))),
        }
    }
    fn compose(self, b: Self) -> Self {
        let cols = transpose(b.basis());
        Self {
            rows: self.basis().map(|r| Vector::new(cols.map(|c| dot(r, c)))),
            origin: Vector::new(self.world(b.origin.0)),
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_gimpact_frame(a: &Frame, b: &Frame, relative: bool, out: *mut Frame) {
    let frame = if relative { a.inverse() } else { *a };
    unsafe { out.write(frame.compose(*b)) };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Aabb {
    min: Vector,
    max: Vector,
}
impl Aabb {
    fn overlaps(self, other: Self) -> bool {
        !(0..3).any(|i| self.min.0[i] > other.max.0[i] || self.max.0[i] < other.min.0[i])
    }

    fn straddles(self, normal: V, offset: f32, margin: f32) -> bool {
        let min = self.min.0.map(|x| x - margin);
        let max = self.max.0.map(|x| x + margin);
        let center = scale(add(max, min), 0.5);
        let extent = sub(max, center);
        let origin = dot(normal, center);
        let radius = dot(extent, normal.map(f32::abs));
        const EPS: f32 = 0.000001;
        if offset > origin + radius + EPS {
            return false;
        }
        offset + EPS >= origin - radius
    }
}

// Candidate selection uses the real box trees when present. Unaccelerated
// children are visited in reverse order, including the original repeated
// lookup of outer index i on mesh B for each candidate j.
#[repr(C)]
pub struct Search {
    ctx: Handle,
    a: *const Frame,
    b: *const Frame,
    both_meshes: bool,
    accelerated: bool,
    count: extern "C" fn(Handle, bool) -> i32,
    bounds: extern "C" fn(Handle, bool, i32, &Frame, *mut Aabb),
    push: extern "C" fn(Handle, i32, i32),
    trees: extern "C" fn(Handle, *const Aabb),
}

impl Search {
    fn get(&self, second: bool, index: i32, pose: &Frame) -> Aabb {
        let mut out = MaybeUninit::uninit();
        (self.bounds)(self.ctx, second, index, pose, out.as_mut_ptr());
        // SAFETY: the bridge fills both vectors from a native getAabb call.
        unsafe { out.assume_init() }
    }

    fn find(&self, a: Frame, b: Frame) {
        if self.both_meshes {
            if self.accelerated {
                (self.trees)(self.ctx, std::ptr::null());
                return;
            }
            for i in (0..(self.count)(self.ctx, false)).rev() {
                let left = self.get(false, i, &a);
                let n = (self.count)(self.ctx, true);
                // A mismatched pair of unaccelerated arrays must not read
                // past B. Use the actual B child for those trailing rows.
                for j in (0..n).rev() {
                    let right = self.get(true, if i < n { i } else { j }, &b);
                    if right.overlaps(left) {
                        (self.push)(self.ctx, i, j);
                    }
                }
            }
        } else if self.accelerated {
            let query = self.get(true, -1, &a.inverse().compose(b));
            (self.trees)(self.ctx, &query);
        } else {
            let query = self.get(true, -1, &b);
            for i in (0..(self.count)(self.ctx, false)).rev() {
                if query.overlaps(self.get(false, i, &a)) {
                    (self.push)(self.ctx, i, -1);
                }
            }
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_gimpact_find(search: &Search) {
    search.find(unsafe { *search.a }, unsafe { *search.b });
}

#[repr(C)]
pub struct Parts {
    ctx: Handle,
    counts: [i32; 2],
    slots: [*mut i32; 2],
    visit: extern "C" fn(Handle, i32, i32),
}

impl Parts {
    unsafe fn walk(&self, axis: usize, indices: &mut [i32; 2]) {
        if axis == 2 {
            (self.visit)(self.ctx, indices[0], indices[1]);
        } else if self.counts[axis] < 0 {
            // Not a composite mesh. Retain the caller's part identifier.
            unsafe { self.walk(axis + 1, indices) };
        } else {
            let slot = self.slots[axis];
            unsafe { slot.write(self.counts[axis]) };
            loop {
                let next = unsafe { slot.read() } - 1;
                unsafe { slot.write(next) };
                if next < 0 {
                    break;
                }
                indices[axis] = next;
                unsafe { self.walk(axis + 1, indices) };
            }
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_gimpact_parts(parts: &Parts) {
    unsafe { parts.walk(0, &mut [-1; 2]) };
}

#[repr(C)]
pub struct Pairs {
    ctx: Handle,
    pairs: *const [i32; 2],
    count: i32,
    faces: [*mut i32; 2],
}

impl Pairs {
    unsafe fn select(&self, index: i32) -> [i32; 2] {
        // SAFETY: a GIM_PAIR is exactly two consecutive native ints and
        // both face pointers point into the live dispatcher's current job.
        unsafe {
            let ids = *self.pairs.add(index as usize);
            self.faces[0].write(ids[0]);
            self.faces[1].write(ids[1]);
            ids
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_gimpact_pairs(
    batch: &Pairs,
    forward: bool,
    visit: extern "C" fn(Handle, i32, i32),
) {
    for i in 0..batch.count {
        let pos = if forward { i } else { batch.count - 1 - i };
        let [a, b] = unsafe { batch.select(pos) };
        visit(batch.ctx, a, b);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_gimpact_children(
    ctx: Handle,
    count: i32,
    indices: *const i32,
    face: *mut i32,
    visit: extern "C" fn(Handle, i32),
) {
    for i in (0..count).rev() {
        let index = if indices.is_null() {
            i
        } else {
            unsafe { *indices.add(i as usize) }
        };
        if !face.is_null() {
            unsafe { face.write(index) };
        }
        visit(ctx, index);
    }
}

const MAX_POINTS: usize = 16;
#[repr(C)]
pub struct TriangleContact {
    depth: f32,
    count: i32,
    normal: Vector,
    points: [MaybeUninit<Vector>; MAX_POINTS],
}
type Submit = extern "C" fn(Handle, &Vector, &Vector, f32);
#[repr(C)]
pub struct Sat {
    transforms: [*const Frame; 2],
    triangles: [Handle; 2],
    result: *mut TriangleContact,
    load: extern "C" fn(Handle, i32, i32) -> bool,
    test: extern "C" fn(&Frame, &Frame, Handle, Handle, *mut TriangleContact) -> i32,
    submit: Submit,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_gimpact_sat(batch: &Pairs, sat: &Sat) {
    let [a, b] = sat.transforms.map(|p| unsafe { *p });
    for i in 0..batch.count {
        let [ia, ib] = unsafe { batch.select(i) };
        if !(sat.load)(batch.ctx, ia, ib) {
            continue;
        }
        if (sat.test)(&a, &b, sat.triangles[0], sat.triangles[1], sat.result) == 0 {
            continue;
        }
        // The clipper initialized only the reported prefix. Bullet sends
        // the deepest contact depth with each point, in reverse order.
        let c = unsafe { &*sat.result };
        let count = c.count.clamp(0, MAX_POINTS as i32) as usize;
        for point in c.points[..count].iter().rev() {
            (sat.submit)(
                batch.ctx,
                unsafe { point.assume_init_ref() },
                &c.normal,
                -c.depth,
            );
        }
    }
}

#[repr(C)]
pub struct Plane {
    ctx: Handle,
    mesh: Frame,
    plane: Frame,
    normal: Vector,
    bounds: Aabb,
    constant: f32,
    margin: f32,
    swapped: bool,
    lock: extern "C" fn(Handle, *mut f32) -> i32,
    vertex: extern "C" fn(Handle, i32, *mut Vector),
    submit: Submit,
    unlock: extern "C" fn(Handle),
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_gimpact_plane(job: &Plane) {
    let world_normal = rotate(job.plane.basis(), job.normal.0);
    let offset = dot(
        world_normal,
        job.plane.world(scale(job.normal.0, job.constant)),
    );
    if !job.bounds.straddles(world_normal, offset, job.margin) {
        return;
    }
    let mut mesh_margin = 0.;
    let count = (job.lock)(job.ctx, &mut mesh_margin);
    let margin = mesh_margin + job.margin;
    let normal = if job.swapped {
        Vector::new(world_normal.map(|v| -v))
    } else {
        Vector(world_normal, MaybeUninit::new(offset))
    };
    for i in (0..count).rev() {
        let mut vertex = Vector::new([0.; 3]);
        (job.vertex)(job.ctx, i, &mut vertex);
        let p = job.mesh.world(vertex.0);
        let depth = dot(p, world_normal) - offset - margin;
        if depth < 0. {
            (job.submit)(job.ctx, &Vector::new(p), &normal, depth);
        }
    }
    (job.unlock)(job.ctx);
}

// Triangle retrieval takes precedence over tetrahedron retrieval. Only
// concrete mesh parts expose the locked strided buffer directly.
#[unsafe(no_mangle)]
extern "C" fn lich_gim_retriever(triangle: bool, tetra: bool, part: bool) -> i32 {
    match (triangle, tetra, part) {
        (true, _, true) => 1,
        (true, _, false) => 2,
        (_, true, _) => 3,
        _ => 0,
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_gimpact_route(
    mesh_part: bool,
    plane: bool,
    compound: bool,
    concave: bool,
) -> i32 {
    if mesh_part && plane {
        1
    } else if compound {
        2
    } else if concave {
        3
    } else {
        0
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_gimpact_process(
    ctx: Handle,
    a: bool,
    b: bool,
    dispatch: extern "C" fn(Handle, bool, bool) -> bool,
    refresh: extern "C" fn(Handle),
) {
    if (a || b) && dispatch(ctx, a && b, !a) {
        refresh(ctx);
    }
}

const _: () = {
    assert!(size_of::<TriangleContact>() == 280 && offset_of!(TriangleContact, points) == 24);
    assert!(size_of::<Plane>() == 232 && offset_of!(Plane, lock) == 200);
    assert!(size_of::<Pairs>() == 40 && offset_of!(Pairs, faces) == 24);
    assert!(size_of::<Search>() == 64 && offset_of!(Search, count) == 32);
    assert!(size_of::<Parts>() == 40 && size_of::<Sat>() == 64);
};

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr;

    const X: V = [1., 0., 0.];
    const Y: V = [0., 1., 0.];
    const Z: V = [0., 0., 1.];

    fn frame(origin: V) -> Frame {
        Frame {
            rows: [X, Y, Z].map(Vector::new),
            origin: Vector::new(origin),
        }
    }

    #[derive(Default)]
    struct Trace {
        pairs: Vec<[i32; 2]>,
        hits: Vec<(V, V, f32)>,
        locked: i32,
    }
    extern "C" fn visit(ctx: Handle, i: i32, j: i32) {
        unsafe {
            (*ctx.cast::<Trace>()).pairs.push([i, j]);
        }
    }
    extern "C" fn submit(ctx: Handle, p: &Vector, n: &Vector, depth: f32) {
        unsafe {
            (*ctx.cast::<Trace>()).hits.push((p.0, n.0, depth));
        }
    }

    #[test]
    fn multipart_mesh_visits_both_arrays_backwards_and_resets_ids() {
        let mut trace = Trace::default();
        let mut left = 11;
        let mut right = 12;
        let parts = Parts {
            ctx: (&raw mut trace).cast(),
            counts: [2, 3],
            slots: [&mut left, &mut right],
            visit,
        };
        unsafe { lich_gimpact_parts(&parts) };
        assert_eq!(
            trace.pairs,
            [[1, 2], [1, 1], [1, 0], [0, 2], [0, 1], [0, 0]]
        );
        assert_eq!([left, right], [-1, -1]);

        trace.pairs.clear();
        let mut existing = 7;
        let single = Parts {
            counts: [-1, 2],
            slots: [&mut existing, &mut right],
            ..parts
        };
        unsafe { lich_gimpact_parts(&single) };
        assert_eq!(trace.pairs, [[-1, 1], [-1, 0]]);
        assert_eq!(existing, 7);
    }

    #[test]
    fn sat_contacts_reverse_only_points_and_keep_last_rejected_pair_ids() {
        extern "C" fn test(
            _: &Frame,
            _: &Frame,
            ctx: Handle,
            _: Handle,
            out: *mut TriangleContact,
        ) -> i32 {
            if unsafe { (*ctx.cast::<Trace>()).pairs.len() } != 1 {
                return 0;
            }
            let mut points = [MaybeUninit::uninit(); MAX_POINTS];
            points[0].write(Vector::new(X));
            points[1].write(Vector::new(Y));
            unsafe {
                out.write(TriangleContact {
                    points,
                    normal: Vector::new(Z),
                    depth: 0.25,
                    count: 2,
                })
            };
            1
        }
        let mut trace = Trace::default();
        let mut left = -1;
        let mut right = -1;
        let ids = [[7, 8], [2, 4]];
        let batch = Pairs {
            ctx: (&raw mut trace).cast(),
            pairs: ids.as_ptr(),
            count: 2,
            faces: [&mut left, &mut right],
        };
        let identity = frame([0.; 3]);
        let mut out = MaybeUninit::uninit();
        extern "C" fn load(ctx: Handle, i: i32, j: i32) -> bool {
            visit(ctx, i, j);
            i == 7
        }
        let sat = Sat {
            transforms: [&identity, &identity],
            triangles: [batch.ctx, ptr::null_mut()],
            result: out.as_mut_ptr(),
            load,
            test,
            submit,
        };
        unsafe { lich_gimpact_sat(&batch, &sat) };
        assert_eq!(trace.pairs, ids);
        assert_eq!(trace.hits, [(Y, Z, -0.25), (X, Z, -0.25)]);
        assert_eq!([left, right], [2, 4]);
        trace.pairs.clear();
        unsafe { lich_gimpact_pairs(&batch, false, visit) };
        assert_eq!(trace.pairs, [[2, 4], [7, 8]]);
    }

    #[test]
    fn plane_contacts_use_world_vertices_combined_margin_and_swapped_normal() {
        extern "C" fn lock(ctx: Handle, margin: *mut f32) -> i32 {
            unsafe {
                (*ctx.cast::<Trace>()).locked += 1;
                margin.write(0.125);
            }
            3
        }
        extern "C" fn vertex(_: Handle, i: i32, out: *mut Vector) {
            unsafe { out.write(Vector::new([0., i as f32 - 1., 0.])) };
        }
        extern "C" fn unlock(ctx: Handle) {
            unsafe {
                (*ctx.cast::<Trace>()).locked -= 1;
            }
        }
        let mut trace = Trace::default();
        let plane = Plane {
            ctx: (&raw mut trace).cast(),
            mesh: frame([0., 2., 0.]),
            plane: frame(Y),
            normal: Vector::new(Y),
            bounds: Aabb {
                min: Vector::new(Y),
                max: Vector::new([1., 3., 1.]),
            },
            constant: 1.,
            margin: 0.125,
            swapped: true,
            lock,
            vertex,
            submit,
            unlock,
        };
        lich_gimpact_plane(&plane);
        assert_eq!(trace.locked, 0);
        assert_eq!(
            trace.hits,
            [
                ([0., 2., 0.], [0., -1., 0.], -0.25),
                (Y, [0., -1., 0.], -1.25)
            ]
        );
        let outside = Plane {
            constant: 5.,
            ..plane
        };
        lich_gimpact_plane(&outside);
        assert_eq!(trace.hits.len(), 2);
    }

    #[test]
    fn fallback_does_not_fetch_a_missing_child_on_the_shorter_mesh() {
        extern "C" fn count(_: Handle, second: bool) -> i32 {
            if second { 2 } else { 3 }
        }
        extern "C" fn bounds(_: Handle, second: bool, i: i32, _: &Frame, out: *mut Aabb) {
            let pos = if second && i > 1 { [8.; 3] } else { [0.; 3] };
            unsafe {
                out.write(Aabb {
                    min: Vector::new(pos),
                    max: Vector::new(pos),
                })
            }
        }
        extern "C" fn trees(_: Handle, _: *const Aabb) {}
        let mut trace = Trace::default();
        let identity = frame([0.; 3]);
        let search = Search {
            ctx: (&raw mut trace).cast(),
            a: &identity,
            b: &identity,
            both_meshes: true,
            accelerated: false,
            count,
            bounds,
            push: visit,
            trees,
        };
        unsafe { lich_gimpact_find(&search) };
        assert_eq!(
            trace.pairs,
            [[2, 1], [2, 0], [1, 1], [1, 0], [0, 1], [0, 0]]
        );
    }

    #[test]
    fn mesh_query_composes_the_inverse_parent_frame() {
        let parent = Frame {
            rows: [Y, [-1., 0., 0.], Z].map(Vector::new),
            origin: Vector::new([5., 3., 0.]),
        };
        let child = frame([2., 4., 0.]);
        let world = parent.compose(child);
        assert_eq!(world.origin.0, [9., 1., 0.]);
        let relative = parent.inverse().compose(world);
        assert_eq!(relative.origin.0, child.origin.0);
        assert_eq!(relative.basis(), child.basis());
    }
}

#[path = "gimpact_dispatch.rs"]
pub(in crate::physics) mod algorithms;
