// Rust adaptation of Recast and Wolfire's navigation geometry.
// Copyright (c) 2009-2010 Mikko Mononen memon@inside.org
//
// This software is provided 'as-is', without any express or implied
// warranty.  In no event will the authors be held liable for any damages
// arising from the use of this software.
// Permission is granted to anyone to use this software for any purpose,
// including commercial applications, and to alter it and redistribute it
// freely, subject to the following restrictions:
// 1. The origin of this software must not be misrepresented; you must not
//    claim that you wrote the original software. If you use this software
//    in a product, an acknowledgment in the product documentation would be
//    appreciated but is not required.
// 2. Altered source versions must be plainly marked as such, and must not be
//    misrepresented as being the original software.
// 3. This notice may not be removed or altered from any source distribution.
//

use std::slice;

type Point = [f32; 2];
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub(super) struct Node {
    lo: Point,
    hi: Point,
    // Leaf triangle offset, or negative escape distance to the next sibling.
    pub(super) index: i32,
    pub(super) count: i32,
}

#[repr(C)]
pub(super) struct Mesh {
    nodes: *mut Node,
    count: i32,
    faces: *mut [i32; 3],
    triangles: i32,
    max_leaf: i32,
}

struct Tree {
    nodes: Vec<Node>,
    faces: Vec<[i32; 3]>,
    max_leaf: i32,
}

// The temporary sort records only need the original face index. Keep
// leaf counts in the output tree, out of both working buffers.
#[derive(Clone, Copy)]
struct Triangle {
    lo: Point,
    hi: Point,
    index: i32,
}

impl Triangle {
    fn include(&mut self, lo: Point, hi: Point) {
        for i in 0..2 {
            if lo[i] < self.lo[i] {
                self.lo[i] = lo[i];
            }
            if hi[i] > self.hi[i] {
                self.hi[i] = hi[i];
            }
        }
    }
}

impl Tree {
    fn build(v: &[[f32; 3]], faces: &[[i32; 3]], limit: usize) -> Self {
        let mut items: Vec<_> = faces
            .iter()
            .enumerate()
            .map(|(i, face)| {
                let [a, b, c] = face.map(|id| {
                    let [x, _, z] = v[id as usize];
                    [x, z]
                });
                let mut n = Triangle {
                    lo: a,
                    hi: a,
                    index: i as i32,
                };
                n.include(b, b);
                n.include(c, c);
                n
            })
            .collect();
        let mut tree = Self {
            nodes: Vec::new(),
            faces: Vec::with_capacity(faces.len()),
            max_leaf: 0,
        };
        if !items.is_empty() {
            tree.split(&mut items, faces, limit, None);
        }
        tree
    }
    fn split(
        &mut self,
        items: &mut [Triangle],
        faces: &[[i32; 3]],
        limit: usize,
        parent_axis: Option<usize>,
    ) {
        let start = self.nodes.len();
        let mut bounds = items[0];
        for item in &items[1..] {
            bounds.include(item.lo, item.hi);
        }
        let mut node = Node {
            lo: bounds.lo,
            hi: bounds.hi,
            index: 0,
            count: 0,
        };
        if items.len() <= limit {
            node.index = self.faces.len() as i32;
            node.count = items.len() as i32;
            self.faces
                .extend(items.iter().map(|item| faces[item.index as usize]));
            self.max_leaf = self.max_leaf.max(node.count);
            self.nodes.push(node);
            return;
        }
        self.nodes.push(node);
        let axis = usize::from(node.hi[1] - node.lo[1] > node.hi[0] - node.lo[0]);
        // A child inherits the parent's sorted order. A change of axis
        // must preserve that order on ties, including both signs of zero.
        if parent_axis != Some(axis) {
            radsort::sort_by_key(items, |item| {
                let coordinate = item.lo[axis];
                if coordinate == 0. { 0. } else { coordinate }
            });
        }
        let (left, right) = items.split_at_mut(items.len() / 2);
        self.split(left, faces, limit, Some(axis));
        self.split(right, faces, limit, Some(axis));
        self.nodes[start].index = start as i32 - self.nodes.len() as i32;
    }
}

pub(super) fn clip<const N: usize>(
    p: [f32; N],
    q: [f32; N],
    lo: [f32; N],
    hi: [f32; N],
) -> Option<(f32, f32)> {
    let (mut near, mut far) = (0., 1.);
    for i in 0..N {
        let direction = q[i] - p[i];
        if direction.abs() < 1e-6 {
            if p[i] < lo[i] || p[i] > hi[i] {
                return None;
            }
        } else {
            let inv = 1. / direction;
            let mut a = (lo[i] - p[i]) * inv;
            let mut b = (hi[i] - p[i]) * inv;
            if a > b {
                std::mem::swap(&mut a, &mut b);
            }
            if a > near {
                near = a;
            }
            if b < far {
                far = b;
            }
            if near > far {
                return None;
            }
        }
    }
    Some((near, far))
}

pub(super) fn query(nodes: &[Node], a: Point, b: Point, segment: bool, out: &mut [i32]) -> usize {
    let mut i = 0;
    let mut count = 0;
    while i < nodes.len() && count < out.len() {
        let node = nodes[i];
        let overlap = if segment {
            clip(a, b, node.lo, node.hi).is_some()
        } else {
            !(a[0] > node.hi[0] || b[0] < node.lo[0] || a[1] > node.hi[1] || b[1] < node.lo[1])
        };
        if overlap && node.index >= 0 {
            out[count] = i as i32;
            count += 1;
        }
        i += if overlap || node.index >= 0 {
            1
        } else {
            node.index.unsigned_abs() as usize
        };
    }
    count
}

// Commit both owned arrays only after both allocations succeed.
use lichenthrope_storage::{free as delete_array, try_allocate as new_array};

#[cfg_attr(not(lich_client), unsafe(export_name = "_Z21rcCreateChunkyTriMeshPKfPKiiiP15rcChunkyTriMesh"))]
pub(crate) unsafe extern "C" fn build(
    verts: *const [f32; 3],
    tris: *const [i32; 3],
    n: i32,
    limit: i32,
    mesh: *mut Mesh,
) -> bool {
    if verts.is_null()
        || tris.is_null()
        || mesh.is_null()
        || n <= 0
        || n > i32::MAX / 3
        || limit <= 0
    {
        return false;
    }
    // Recast's API supplies valid indices but no independent vertex count.
    unsafe {
        let faces = slice::from_raw_parts(tris, n as usize);
        if faces.iter().flatten().any(|i| *i < 0) {
            return false;
        }
        let size = *faces.iter().flatten().max().unwrap() as usize + 1;
        let data = Tree::build(slice::from_raw_parts(verts, size), faces, limit as usize);
        let nodes = new_array(data.nodes.len() * size_of::<Node>()).cast::<Node>();
        if nodes.is_null() {
            return false;
        }
        let buf = new_array(size_of_val(faces)).cast::<[i32; 3]>();
        if buf.is_null() {
            delete_array(nodes.cast());
            return false;
        }
        nodes.copy_from_nonoverlapping(data.nodes.as_ptr(), data.nodes.len());
        buf.copy_from_nonoverlapping(data.faces.as_ptr(), faces.len());
        mesh.write(Mesh {
            nodes,
            count: data.nodes.len() as i32,
            faces: buf,
            triangles: n,
            max_leaf: data.max_leaf,
        });
        true
    }
}

impl Mesh {
    pub(super) unsafe fn data(&self) -> (&[Node], &[[i32; 3]]) {
        unsafe {
            (
                slice::from_raw_parts(self.nodes, self.count as usize),
                slice::from_raw_parts(self.faces, self.triangles as usize),
            )
        }
    }
}

unsafe fn collect(
    mesh: *const Mesh,
    a: *const Point,
    b: *const Point,
    out: *mut i32,
    max: i32,
    segment: bool,
) -> i32 {
    if mesh.is_null() || a.is_null() || b.is_null() || out.is_null() || max <= 0 {
        return 0;
    }
    unsafe {
        if (*mesh).count <= 0 {
            return 0;
        }
        query(
            (*mesh).data().0,
            *a,
            *b,
            segment,
            slice::from_raw_parts_mut(out, max as usize),
        ) as i32
    }
}

#[cfg_attr(not(lich_client), unsafe(export_name = "_Z26rcGetChunksOverlappingRectPK15rcChunkyTriMeshPfS2_Pii"))]
pub(crate) unsafe extern "C" fn rect(
    mesh: *const Mesh,
    a: *const Point,
    b: *const Point,
    out: *mut i32,
    max: i32,
) -> i32 {
    unsafe { collect(mesh, a, b, out, max, false) }
}

#[cfg_attr(not(lich_client), unsafe(export_name = "_Z29rcGetChunksOverlappingSegmentPK15rcChunkyTriMeshPfS2_Pii"))]
unsafe extern "C" fn line(
    mesh: *const Mesh,
    a: *const Point,
    b: *const Point,
    out: *mut i32,
    max: i32,
) -> i32 {
    unsafe { collect(mesh, a, b, out, max, true) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn alternate_axes_preserve_ties_including_signed_zero() {
        let mut verts = Vec::new();
        let mut faces = Vec::new();
        for i in 0..2048 {
            let x = [0.0, -0.0, -10., 10.][i % 4];
            let z = ((i * 61) % 9) as f32 - 4.;
            verts.push([x, 0., z]);
            faces.push([i as i32; 3]);
        }
        fn reference(faces: &mut [[i32; 3]], verts: &[[f32; 3]]) {
            if faces.len() <= 8 {
                return;
            }
            let width = |axis: usize| {
                let values = faces.iter().map(|f| verts[f[0] as usize][axis]);
                values.clone().fold(f32::NEG_INFINITY, f32::max)
                    - values.fold(f32::INFINITY, f32::min)
            };
            let axis = if width(2) > width(0) { 2 } else { 0 };
            faces.sort_by(|a, b| {
                verts[a[0] as usize][axis]
                    .partial_cmp(&verts[b[0] as usize][axis])
                    .unwrap()
            });
            let (a, b) = faces.split_at_mut(faces.len() / 2);
            reference(a, verts);
            reference(b, verts);
        }
        let tree = Tree::build(&verts, &faces, 8);
        reference(&mut faces, &verts);
        assert_eq!(tree.faces, faces);
    }

    #[test]
    fn shared_bounds_keep_face_order_and_close_at_edges() {
        let verts = [[0., 0., 0.], [0., 1., 1.], [1., 0., 0.]];
        let tris = [[0, 1, 2], [2, 1, 0], [1, 2, 0], [1, 0, 2], [2, 0, 1]];
        let tree = Tree::build(&verts, &tris, 2);
        assert_eq!(tree.faces, tris);
        assert_eq!(tree.nodes[0].index, -5);
        assert_eq!(tree.max_leaf, 2);
        let mut ids = [0; 2];
        assert_eq!(query(&tree.nodes, [-1., 0.], [0., 0.], true, &mut ids), 2);
        assert_eq!(ids, [1, 3]);
        assert_eq!(query(&tree.nodes, [1., 1.], [2., 2.], false, &mut ids), 2);
        assert_eq!(query(&tree.nodes, [1.01, 1.], [2., 2.], false, &mut ids), 0);
    }
    #[test]
    fn parallel_slab_epsilon_and_reverse() {
        assert_eq!(
            clip([1., 0.], [-1., 0.], [-0.5, 0.], [0.5, 0.]),
            Some((0.25, 0.75))
        );
        assert_eq!(clip([0., -1.], [0., 1.], [0.00001, 0.], [1., 0.]), None);
    }
}
