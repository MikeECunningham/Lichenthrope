/*! \file gim_box_set.h
\author Francisco Leon Najera
*/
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

//! Altered version of Bullet 2.89 btGImpactBvh.cpp, btGImpactQuantizedBvh.cpp,
//! btQuantization.h and the box tests in btBoxCollision.h. Both trees live in
//! Bullet's arrays and use negative escape counts to skip subtrees. Only the
//! packed tree rounds both endpoints onto a grid with 65535 intervals.

use super::collision::{cross, dot, sub};
use super::dynamics::{Matrix, Transform, V, Vector, add, apply, multiply, rows, scale, transpose};
use super::mesh_bvh::{MeshBuffer, decode};
use std::{array::from_fn, ffi::c_void, mem::MaybeUninit, slice};

type Packed = [u16; 3];
type Handle = *mut c_void;
type Fetch = extern "C" fn(Handle, i32, *mut Bounds);
type Hit = extern "C" fn(Handle, i32);
type Pair = extern "C" fn(Handle, i32, i32);

#[derive(Clone, Copy)]
#[repr(C)]
struct Bounds {
    low: Vector,
    high: Vector,
}

impl Bounds {
    fn new(low: V, high: V) -> Self {
        Self {
            low: Vector::new(low),
            high: Vector::new(high),
        }
    }
    fn merge(&mut self, rhs: Self) {
        for i in 0..3 {
            if self.low.xyz[i] > rhs.low.xyz[i] {
                self.low.xyz[i] = rhs.low.xyz[i];
            }
            if self.high.xyz[i] < rhs.high.xyz[i] {
                self.high.xyz[i] = rhs.high.xyz[i];
            }
        }
    }
    fn enclosing(boxes: &[Primitive]) -> Self {
        let mut result = Self::new([f32::MAX; 3], [-f32::MAX; 3]);
        for p in boxes {
            result.merge(p.bounds);
        }
        result
    }
    fn center(self) -> V {
        scale(add(self.high.xyz, self.low.xyz), 0.5)
    }
    fn center_extent(self) -> (V, V) {
        let center = self.center();
        (center, sub(self.high.xyz, center))
    }
    fn overlaps(self, other: Self) -> bool {
        !(0..3).any(|i| self.low.xyz[i] > other.high.xyz[i] || self.high.xyz[i] < other.low.xyz[i])
    }
    fn ray(self, origin: V, dir: V) -> bool {
        let (center, extent) = self.center_extent();
        let delta = sub(origin, center);
        for i in 0..3 {
            if delta[i].abs() > extent[i] && delta[i] * dir[i] >= 0. {
                return false;
            }
        }
        let perpendicular = cross(dir, delta);
        for (i, j, k) in [(0, 1, 2), (1, 0, 2), (2, 0, 1)] {
            if perpendicular[i].abs() > extent[j] * dir[k].abs() + extent[k] * dir[j].abs() {
                return false;
            }
        }
        true
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
struct Primitive {
    bounds: Bounds,
    id: i32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
struct Node {
    low: Packed,
    high: Packed,
    index: i32,
}

trait Entry: Copy {
    fn index(self) -> i32;
    fn span(self) -> usize {
        if self.index() >= 0 {
            1
        } else {
            self.index().unsigned_abs() as usize
        }
    }
}

impl Entry for Node {
    fn index(self) -> i32 {
        self.index
    }
}

// GIM_BVH_TREE_NODE stores the same bounds and signed index as GIM_BVH_DATA.
// Its internal nodes use the index slot for the negated subtree length.
impl Entry for Primitive {
    fn index(self) -> i32 {
        self.id
    }
}

impl Node {
    fn overlaps(self, low: Packed, high: Packed) -> bool {
        (0..3).all(|i| self.low[i] <= high[i] && self.high[i] >= low[i])
    }
}

const _: () = {
    assert!(size_of::<Primitive>() == 36 && size_of::<Bounds>() == 32);
    assert!(std::mem::offset_of!(Primitive, id) == 32);
    assert!(size_of::<Node>() == 16 && std::mem::offset_of!(Node, index) == 12);
};

trait Format {
    type Node: Entry;
    fn node(&self, bounds: Bounds, index: i32) -> Self::Node;
    fn decode(&self, node: Self::Node) -> Bounds;
}

struct FullPrecision;

impl Format for FullPrecision {
    type Node = Primitive;
    fn node(&self, bounds: Bounds, id: i32) -> Primitive {
        Primitive { bounds, id }
    }
    fn decode(&self, node: Primitive) -> Bounds {
        node.bounds
    }
}

#[derive(Clone, Copy)]
struct Grid {
    bounds: Bounds,
    step: V,
}

impl Grid {
    fn new(bounds: Bounds, margin: f32) -> Self {
        let low = sub(bounds.low.xyz, [margin; 3]);
        let high = add(bounds.high.xyz, [margin; 3]);
        Self {
            bounds: Bounds::new(low, high),
            step: sub(high, low).map(|size| 65535.0 / size),
        }
    }
    fn pack(&self, p: V) -> Packed {
        from_fn(|i| {
            let mut v = p[i];
            let low = self.bounds.low.xyz[i];
            let high = self.bounds.high.xyz[i];
            if v < low {
                v = low;
            }
            if v > high {
                v = high;
            }
            ((v - low) * self.step[i] + 0.5) as u16
        })
    }
    fn unpack(&self, p: Packed) -> V {
        from_fn(|i| f32::from(p[i]) / self.step[i] + self.bounds.low.xyz[i])
    }
}

impl Format for Grid {
    type Node = Node;
    fn node(&self, b: Bounds, index: i32) -> Node {
        Node {
            low: self.pack(b.low.xyz),
            high: self.pack(b.high.xyz),
            index,
        }
    }
    fn decode(&self, n: Node) -> Bounds {
        Bounds::new(self.unpack(n.low), self.unpack(n.high))
    }
}

fn mean(boxes: &[Primitive]) -> V {
    let sum = boxes
        .iter()
        .fold([0.; 3], |sum, p| add(sum, p.bounds.center()));
    scale(sum, 1.0 / boxes.len() as f32)
}
fn axis(boxes: &[Primitive], center: V) -> usize {
    let mut variance = [0.; 3];
    for p in boxes {
        let d = sub(p.bounds.center(), center);
        variance = add(variance, d.map(|x| x * x));
    }
    let v = scale(variance, 1.0 / (boxes.len() as f32 - 1.0));
    let i = usize::from(v[0] < v[1]);
    if v[i] < v[2] { 2 } else { i }
}
fn partition(boxes: &mut [Primitive], axis: usize, split: f32) -> usize {
    let n = boxes.len();
    let mut pivot = 0;
    for i in 0..n {
        if boxes[i].bounds.center()[axis] > split {
            boxes.swap(i, pivot);
            pivot += 1;
        }
    }
    // Keep the partial ordering even when falling back to a midpoint.
    let third = n / 3;
    if pivot <= third || pivot >= n - 1 - third {
        n / 2
    } else {
        pivot
    }
}

fn build<F: Format>(grid: &F, boxes: &mut [Primitive], nodes: &mut [MaybeUninit<F::Node>]) {
    if let [leaf] = boxes {
        nodes[0].write(grid.node(leaf.bounds, leaf.id));
        return;
    }
    let center = mean(boxes);
    let split_axis = axis(boxes, center);
    let pivot = partition(boxes, split_axis, center[split_axis]);
    let escape = -(nodes.len() as i32);
    nodes[0].write(grid.node(Bounds::enclosing(boxes), escape));
    let (left, right) = boxes.split_at_mut(pivot);
    // A full binary subtree with n primitives always spans 2*n - 1 nodes.
    let (left_nodes, right_nodes) = nodes[1..].split_at_mut(2 * pivot - 1);
    build(grid, left, left_nodes);
    build(grid, right, right_nodes);
}

// BT_MIN3 and BT_MAX3 compare a with the result of comparing b and
// c. The left argument survives ties, including opposite signed zeros.
fn triangle_bounds([a, b, c]: [V; 3], margin: f32) -> Bounds {
    let lo = |x, y| if x > y { y } else { x };
    let hi = |x, y| if x < y { y } else { x };
    Bounds::new(
        from_fn(|i| lo(a[i], lo(b[i], c[i])) - margin),
        from_fn(|i| hi(a[i], hi(b[i], c[i])) + margin),
    )
}

// The same strided buffer is borrowed throughout a single build or
// refit. Compound and custom managers supply their own primitive bounds.
#[repr(C)]
struct PrimitiveSource {
    manager: Handle,
    fetch: Option<Fetch>,
    mesh: MeshBuffer,
    margin: f32,
    count: i32,
}
const _: () = {
    assert!(size_of::<PrimitiveSource>() == 72);
    assert!(std::mem::offset_of!(PrimitiveSource, mesh) == 16);
    assert!(std::mem::offset_of!(PrimitiveSource, count) == 68);
};
impl PrimitiveSource {
    unsafe fn bounds(&self, index: i32) -> Option<Bounds> {
        if !(0..self.count).contains(&index) {
            return None;
        }
        if let Some(fetch) = self.fetch {
            let mut bounds = Bounds::new([0.; 3], [0.; 3]);
            fetch(self.manager, index, &mut bounds);
            Some(bounds)
        } else {
            // The manager's lock covers the complete synchronous call.
            let face = unsafe { decode(&self.mesh, index, true) }?;
            Some(triangle_bounds(face, self.margin))
        }
    }

    unsafe fn refresh<F: Format>(&self, grid: &F, nodes: &mut [F::Node]) -> bool {
        // A topology change, or a previously rejected face, requires
        // rebuilding the tree instead of using indices from the old mesh.
        if self.count <= 0 || nodes.len() != 2 * self.count as usize - 1 {
            return false;
        }
        let mut valid = true;
        refit(grid, nodes, |i| match unsafe { self.bounds(i) } {
            Some(bounds) => bounds,
            None => {
                valid = false;
                Bounds::new([0.; 3], [0.; 3])
            }
        });
        valid
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_gi_collect(source: &PrimitiveSource, out: *mut Primitive) -> i32 {
    let mut count = 0;
    for id in 0..source.count {
        if let Some(bounds) = unsafe { source.bounds(id) } {
            // Keep the original face id even when compacting malformed
            // geometry. It is used for triangle callbacks and contacts.
            unsafe {
                out.add(count).write(Primitive { bounds, id });
            }
            count += 1;
        }
    }
    count as i32
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_gi_grid(
    boxes: *const Primitive,
    count: i32,
    margin: f32,
    bounds: &mut MaybeUninit<Bounds>,
    step: &mut MaybeUninit<Vector>,
) {
    let input = unsafe { slice::from_raw_parts(boxes, count as usize) };
    let grid = Grid::new(Bounds::enclosing(input), margin);
    bounds.write(grid.bounds);
    step.write(Vector::new(grid.step));
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_gi_axis(boxes: *const Primitive, count: i32) -> i32 {
    let input = unsafe { slice::from_raw_parts(boxes, count as usize) };
    axis(input, mean(input)) as i32
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_gi_partition(boxes: *mut Primitive, count: i32, axis: i32) -> i32 {
    let input = unsafe { slice::from_raw_parts_mut(boxes, count as usize) };
    let split = mean(input)[axis as usize];
    partition(input, axis as usize, split) as i32
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_gi_build(
    boxes: *mut Primitive,
    count: i32,
    out: *mut MaybeUninit<Node>,
    bounds: &Bounds,
    step: &V,
) -> i32 {
    let input = unsafe { slice::from_raw_parts_mut(boxes, count as usize) };
    let n = 2 * input.len() - 1;
    let nodes = unsafe { slice::from_raw_parts_mut(out, n) };
    build(
        &Grid {
            bounds: *bounds,
            step: *step,
        },
        input,
        nodes,
    );
    n as i32
}

#[repr(C)]
struct View {
    bounds: *const Bounds,
    step: *const V,
    nodes: *const Node,
    count: i32,
}

impl View {
    // The adapter passes only nonempty trees. These pointers refer to the
    // live bounds and node array for the duration of the synchronous call.
    unsafe fn grid(&self) -> Grid {
        unsafe {
            Grid {
                bounds: *self.bounds,
                step: *self.step,
            }
        }
    }
    unsafe fn tree(&self) -> Tree<'_> {
        unsafe {
            Tree {
                grid: self.grid(),
                nodes: slice::from_raw_parts(self.nodes, self.count as usize),
            }
        }
    }
}

struct Tree<'a, F: Format = Grid> {
    grid: F,
    nodes: &'a [F::Node],
}

impl<F: Format> Tree<'_, F> {
    fn children(&self, i: usize) -> [usize; 2] {
        let left = i + 1;
        [left, left + self.nodes[left].span()]
    }
    fn query(&self, mut overlaps: impl FnMut(F::Node) -> bool, mut hit: impl FnMut(i32)) {
        let mut i = 0;
        while i < self.nodes.len() {
            let node = self.nodes[i];
            if overlaps(node) {
                if node.index() >= 0 {
                    hit(node.index());
                }
                i += 1;
            } else {
                i += node.span();
            }
        }
    }
}

fn refit<F: Format>(grid: &F, nodes: &mut [F::Node], mut fetch: impl FnMut(i32) -> Bounds) {
    for i in (0..nodes.len()).rev() {
        let index = nodes[i].index();
        let bounds = if index >= 0 {
            fetch(index)
        } else {
            // Decode, merge and requantize as GImpact does. A direct min/max
            // on packed coordinates can lose the original rounding behavior.
            let left = nodes[i + 1];
            let right = nodes[i + 1 + left.span()];
            let mut b = grid.decode(left);
            b.merge(grid.decode(right));
            b
        };
        nodes[i] = grid.node(bounds, index);
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_gi_refit(view: &View, source: &PrimitiveSource) -> bool {
    let grid = unsafe { view.grid() };
    // Only refit receives a mutable native tree. The primitive manager
    // obtains a bound from the mesh, independently of the tree storage.
    let nodes = unsafe { slice::from_raw_parts_mut(view.nodes.cast_mut(), view.count as usize) };
    unsafe { source.refresh(&grid, nodes) }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_gi_box(view: &View, bounds: &Bounds, results: Handle, hit: Hit) {
    let tree = unsafe { view.tree() };
    let low = tree.grid.pack(bounds.low.xyz);
    let high = tree.grid.pack(bounds.high.xyz);
    tree.query(|node| node.overlaps(low, high), |id| hit(results, id));
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_gi_ray(view: &View, dir: &V, origin: &V, results: Handle, hit: Hit) {
    let tree = unsafe { view.tree() };
    tree.query(
        |node| tree.grid.decode(node).ray(*origin, *dir),
        |id| hit(results, id),
    );
}

// BT_BOX_BOX_TRANSFORM_CACHE::calc_from_homogenic. Compute the inverse
// translation separately: combining the translations first changes rounding.
struct Relative {
    rotation: Matrix,
    absolute: Matrix,
    translation: V,
}

impl Relative {
    fn new(a: &Transform, b: &Transform) -> Self {
        let inverse = transpose(rows(&a.basis));
        let origin = apply(inverse, a.origin.xyz.map(|n| -n));
        let translation = add(apply(inverse, b.origin.xyz), origin);
        let rotation = multiply(inverse, rows(&b.basis));
        let absolute = rotation.map(|row| row.map(|v| 1e-6 + v.abs()));
        Self {
            rotation,
            absolute,
            translation,
        }
    }

    fn overlaps(&self, a: Bounds, b: Bounds, full: bool) -> bool {
        let (ca, ea) = a.center_extent();
        let (cb, eb) = b.center_extent();
        let r = &self.rotation;
        let ar = &self.absolute;
        let mut delta = [0.; 3];
        for i in 0..3 {
            delta[i] = dot(r[i], cb) + self.translation[i] - ca[i];
            if delta[i].abs() > dot(ar[i], eb) + ea[i] {
                return false;
            }
        }
        for i in 0..3 {
            let along = delta[0] * r[0][i] + delta[1] * r[1][i] + delta[2] * r[2][i];
            let extent = ea[0] * ar[0][i] + ea[1] * ar[1][i] + ea[2] * ar[2][i] + eb[i];
            if along.abs() > extent {
                return false;
            }
        }
        // Only the two roots use the nine cross-product axes. The lower
        // levels use the cheaper six-axis conservative overlap test.
        if full {
            const OTHER: [(usize, usize); 3] = [(1, 2), (0, 2), (0, 1)];
            for (i, (o, p)) in OTHER.into_iter().enumerate() {
                let m = (i + 1) % 3;
                let n = (i + 2) % 3;
                for (j, (u, v)) in OTHER.into_iter().enumerate() {
                    let along = delta[n] * r[m][j] - delta[m] * r[n][j];
                    let extent =
                        ea[o] * ar[p][j] + ea[p] * ar[o][j] + eb[u] * ar[i][v] + eb[v] * ar[i][u];
                    if along.abs() > extent {
                        return false;
                    }
                }
            }
        }
        true
    }
}

fn pairs<F: Format>(
    a: &Tree<'_, F>,
    b: &Tree<'_, F>,
    relative: &Relative,
    i: usize,
    j: usize,
    emit: &mut impl FnMut(i32, i32),
) {
    let left = a.nodes[i];
    let right = b.nodes[j];
    if !relative.overlaps(a.grid.decode(left), b.grid.decode(right), i == 0 && j == 0) {
        return;
    }
    match (left.index() >= 0, right.index() >= 0) {
        (true, true) => emit(left.index(), right.index()),
        (true, false) => {
            for y in b.children(j) {
                pairs(a, b, relative, i, y, emit);
            }
        }
        (false, true) => {
            for x in a.children(i) {
                pairs(a, b, relative, x, j, emit);
            }
        }
        (false, false) => {
            for x in a.children(i) {
                for y in b.children(j) {
                    pairs(a, b, relative, x, y, emit);
                }
            }
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_gi_pairs(
    first: &View,
    a: &Transform,
    second: &View,
    b: &Transform,
    results: Handle,
    push: Pair,
) {
    let first = unsafe { first.tree() };
    let second = unsafe { second.tree() };
    pairs(
        &first,
        &second,
        &Relative::new(a, b),
        0,
        0,
        &mut |left, right| push(results, left, right),
    );
}

#[repr(C)]
struct FullView {
    nodes: *const Primitive,
    count: i32,
}

impl FullView {
    // All callers check the count before borrowing Bullet's node array.
    unsafe fn tree(&self) -> Tree<'_, FullPrecision> {
        Tree {
            grid: FullPrecision,
            nodes: unsafe { slice::from_raw_parts(self.nodes, self.count as usize) },
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_gi_full_build(
    boxes: *mut Primitive,
    count: i32,
    out: *mut MaybeUninit<Primitive>,
) -> i32 {
    let input = unsafe { slice::from_raw_parts_mut(boxes, count as usize) };
    let n = 2 * input.len() - 1;
    let nodes = unsafe { slice::from_raw_parts_mut(out, n) };
    build(&FullPrecision, input, nodes);
    n as i32
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_gi_full_refit(view: &FullView, source: &PrimitiveSource) -> bool {
    // refit is a non-const method and exclusively owns all nodes until return.
    let nodes = unsafe { slice::from_raw_parts_mut(view.nodes.cast_mut(), view.count as usize) };
    unsafe { source.refresh(&FullPrecision, nodes) }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_gi_full_box(view: &FullView, bounds: &Bounds, results: Handle, hit: Hit) {
    let tree = unsafe { view.tree() };
    tree.query(|node| node.bounds.overlaps(*bounds), |id| hit(results, id));
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_gi_full_ray(
    view: &FullView,
    dir: &V,
    origin: &V,
    results: Handle,
    hit: Hit,
) {
    let tree = unsafe { view.tree() };
    tree.query(|node| node.bounds.ray(*origin, *dir), |id| hit(results, id));
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_gi_full_pairs(
    first: &FullView,
    a: &Transform,
    second: &FullView,
    b: &Transform,
    results: Handle,
    push: Pair,
) {
    let first = unsafe { first.tree() };
    let second = unsafe { second.tree() };
    pairs(&first, &second, &Relative::new(a, b), 0, 0, &mut |i, j| {
        push(results, i, j)
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree_nodes<const N: usize>(centers: [f32; N]) -> (Grid, Vec<Node>) {
        let mut boxes: [Primitive; N] = from_fn(|i| {
            let x = centers[i];
            Primitive {
                bounds: Bounds::new([x - 0.25, -0.25, -0.25], [x + 0.25, 0.25, 0.25]),
                id: i as i32,
            }
        });
        let grid = Grid::new(Bounds::enclosing(&boxes), 1.);
        let mut nodes = vec![MaybeUninit::uninit(); 2 * N - 1];
        build(&grid, &mut boxes, &mut nodes);
        // build writes every entry of the 2*N-1 node prefix.
        (
            grid,
            nodes
                .into_iter()
                .map(|n| unsafe { n.assume_init() })
                .collect(),
        )
    }

    fn identity() -> Transform {
        Transform {
            basis: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]].map(Vector::new),
            origin: Vector::new([0.; 3]),
        }
    }

    #[test]
    fn triangle_margin_uses_left_vertex_for_signed_zero_ties() {
        let b = triangle_bounds([[-0., 1., 4.], [0., 2., 5.], [0., -1., 8.]], 0.);
        assert_eq!(b.low.xyz[0].to_bits(), (-0f32).to_bits());
        assert_eq!(b.high.xyz[0].to_bits(), 0f32.to_bits());
        let b = triangle_bounds([[-0., 1., 4.], [0., 2., 5.], [0., -1., 8.]], 0.25);
        assert_eq!(b.low.xyz, [-0.25, -1.25, 3.75]);
        assert_eq!(b.high.xyz, [0.25, 2.25, 8.25]);
    }
    #[test]
    fn point_bounds_round_both_endpoints_to_the_same_grid_coordinate() {
        let b = Bounds::new([0.; 3], [0.; 3]);
        let grid = Grid::new(b, 1.);
        assert_eq!(grid.pack([-5., 0., 5.]), [0, 32768, 65535]);
        let node = grid.node(b, 5);
        assert_eq!(node.low, node.high);
        assert!(node.overlaps([32768; 3], [32768; 3]));
        assert!(!node.overlaps([0; 3], [32767; 3]));
    }

    #[test]
    fn full_precision_query_distinguishes_adjacent_floats_after_refit() {
        let point = |x| Bounds::new([x, 0., 0.], [x, 0., 0.]);
        let mut boxes = [
            Primitive {
                bounds: point(1.),
                id: 0,
            },
            Primitive {
                bounds: point(1. + f32::EPSILON),
                id: 1,
            },
        ];
        let mut nodes = [MaybeUninit::uninit(); 3];
        let written = unsafe { lich_gi_full_build(boxes.as_mut_ptr(), 2, nodes.as_mut_ptr()) };
        assert_eq!(written, 3);
        let mut nodes = nodes.map(|node| unsafe { node.assume_init() });
        assert_eq!(nodes.map(|node| node.id), [-3, 1, 0]);
        let query = |nodes: &[Primitive], x| {
            let tree = Tree {
                grid: FullPrecision,
                nodes,
            };
            let mut hits = Vec::new();
            tree.query(|node| node.bounds.overlaps(point(x)), |id| hits.push(id));
            hits
        };
        assert_eq!(query(&nodes, 1.), [0]);
        assert_eq!(query(&nodes, 1. + f32::EPSILON), [1]);
        // This update lies outside the original tree. There is no packing
        // domain to clamp either the leaf or the newly merged root.
        let mut visited = Vec::new();
        refit(&FullPrecision, &mut nodes, |id| {
            visited.push(id);
            point(if id == 0 { -100. } else { 500. })
        });
        assert_eq!(visited, [0, 1]);
        assert_eq!(nodes[0].bounds.low.xyz, [-100., 0., 0.]);
        assert_eq!(nodes[0].bounds.high.xyz, [500., 0., 0.]);
        assert_eq!(query(&nodes, 500.), [1]);
        assert!(query(&nodes, 1.).is_empty());
    }

    #[test]
    fn full_precision_pairs_keep_left_right_order_across_asymmetric_trees() {
        let bounds = Bounds::new([-1.; 3], [1.; 3]);
        let nodes = [-5, 10, -3, 20, 30].map(|id| Primitive { bounds, id });
        let a = Tree {
            grid: FullPrecision,
            nodes: &nodes,
        };
        let b = Tree {
            grid: FullPrecision,
            nodes: &nodes[2..],
        };
        let mut hits = Vec::new();
        pairs(
            &a,
            &b,
            &Relative::new(&identity(), &identity()),
            0,
            0,
            &mut |i, j| hits.push((i, j)),
        );
        // The right subtree of A is tested in full against B's left leaf
        // before that same subtree is visited against B's right leaf.
        assert_eq!(
            hits,
            [(10, 20), (10, 30), (20, 20), (30, 20), (20, 30), (30, 30)]
        );
    }

    #[test]
    fn median_fallback_preserves_partial_partition_and_skip_lengths() {
        let (grid, nodes) = tree_nodes([1., 4., 2., 3.]);
        assert_eq!(
            nodes.iter().map(|n| n.index).collect::<Vec<_>>(),
            [-7, -3, 1, 3, -3, 2, 0]
        );
        let tree = Tree {
            grid,
            nodes: &nodes,
        };
        let mut log = Vec::new();
        let mut visits = 0;
        let low = grid.pack([0., -1., -1.]);
        let high = grid.pack([2.5, 1., 1.]);
        tree.query(
            |node| {
                visits += 1;
                node.overlaps(low, high)
            },
            |id| log.push(id),
        );
        assert_eq!(visits, 5);
        assert_eq!(log, [2, 0]);
    }

    #[test]
    fn refit_walks_leaves_in_reverse_and_clamps_to_the_original_grid() {
        let (grid, mut nodes) = tree_nodes([1., 4., 2., 3.]);
        let mut ids = Vec::new();
        refit(&grid, &mut nodes, |id| {
            ids.push(id);
            let x = id as f32 * 10. - 10.;
            Bounds::new([x; 3], [x; 3])
        });
        assert_eq!(ids, [0, 2, 3, 1]);
        assert_eq!(
            nodes[0],
            Node {
                low: [0; 3],
                high: [65535; 3],
                index: -7
            }
        );
        assert_eq!(nodes[1].index, -3);
        assert_eq!(nodes[4].index, -3);
    }

    #[test]
    fn ray_accepts_face_contact_and_rejects_receding_or_parallel_rays() {
        let b = Bounds::new([-1.; 3], [1.; 3]);
        assert!(b.ray([1., 1., 1.], [0., 0., -1.]));
        assert!(b.ray([0.; 3], [0.; 3]));
        assert!(!b.ray([2., 0., 0.], [1., 0., 0.]));
        assert!(!b.ray([2., 0., 0.], [0., 0., 1.]));
        assert!(!b.ray([2., 2., 0.], [-1., -0.1, 0.]));
    }

    #[test]
    fn coincident_meshes_emit_left_then_right_in_native_pair_order() {
        let (ga, a) = tree_nodes([0.; 2]);
        let (gb, b) = tree_nodes([0.; 3]);
        let left = Tree {
            grid: ga,
            nodes: &a,
        };
        let right = Tree {
            grid: gb,
            nodes: &b,
        };
        let mut log = Vec::new();
        pairs(
            &left,
            &right,
            &Relative::new(&identity(), &identity()),
            0,
            0,
            &mut |x, y| log.push((x, y)),
        );
        assert_eq!(log, [(0, 0), (0, 1), (0, 2), (1, 0), (1, 1), (1, 2)]);
    }

    #[test]
    fn skew_boxes_are_separated_only_by_the_full_root_test() {
        let b = Bounds::new([-2., -0.1, -0.1], [2., 0.1, 0.1]);
        let p = 1.0 / 3.0f32.sqrt();
        let q = 1.0 / 2.0f32.sqrt();
        let r = 1.0 / 6.0f32.sqrt();
        let tilted = Transform {
            basis: [[p, -q, -r], [p, q, -r], [p, 0., 2. * r]].map(Vector::new),
            origin: Vector::new([0., -0.45, 0.45]),
        };
        let relative = Relative::new(&identity(), &tilted);
        assert!(relative.overlaps(b, b, false));
        assert!(!relative.overlaps(b, b, true));
    }
}
#[path = "gimpact_trees.rs"]
pub(super) mod api;
