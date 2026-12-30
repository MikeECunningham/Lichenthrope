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
// Altered for Lichenthrope. Rust port of Bullet 2.89 mesh BVH and queries.
// SPDX-License-Identifier: Zlib

//! Mesh queries over Bullet's existing contiguous trees. The quantized and
//! float paths have different leaf encodings, but share one ordered walk.
//! The C++ side allocates nodes, retains buffers and owns virtual callbacks.

#[path = "mesh_indexed.rs"]
mod indexed;
#[path = "striding.rs"]
pub(super) mod striding;
#[path = "quantized_tree.rs"]
pub(super) mod tree;

use std::array::from_fn;
use std::ffi::c_void;
use std::mem::{MaybeUninit, offset_of, size_of};
#[cfg(not(feature = "game"))]
use std::sync::atomic::{AtomicI32, Ordering};

// Bullet's maximum traversal diagnostic used to race when worker pairs
// queried the same terrain. No simulation decisions depend on it.
#[cfg(not(feature = "game"))]
#[unsafe(export_name = "maxIterations")]
static MAX_ITERATIONS: AtomicI32 = AtomicI32::new(0);

#[cfg(not(feature = "game"))]
#[unsafe(no_mangle)]
extern "C" fn lich_bvh_steps(steps: i32) {
    MAX_ITERATIONS.fetch_max(steps, Ordering::Relaxed);
}

// Only the external Bullet comparison reads this statistic. Keep traversal
// and callbacks, but avoid a shared atomic operation on every game query.
#[cfg(feature = "game")]
#[inline]
fn lich_bvh_steps(_: i32) {}

type Vec3 = [f32; 3];
type Packed = [u16; 3];
type Handle = *mut c_void;
const AXES: [usize; 3] = [0, 1, 2];
const TRIANGLE_BITS: i32 = 21;
const SUBTREE_LIMIT: usize = 2048 / size_of::<Quantized>();

pub(super) use super::shapes::{Transform, Vector};

#[repr(C)]
#[derive(Copy, Clone)]
pub struct Bounds<T> {
    min: T,
    max: T,
}

impl<T: PartialOrd> Bounds<[T; 3]> {
    fn overlaps(&self, rhs: &Self) -> bool {
        !AXES
            .into_iter()
            .any(|i| self.min[i] > rhs.max[i] || self.max[i] < rhs.min[i])
    }
}

impl<T: PartialOrd + Copy> Bounds<[T; 3]> {
    fn merge(&mut self, rhs: Self) {
        for i in AXES {
            if self.min[i] > rhs.min[i] {
                self.min[i] = rhs.min[i];
            }
            if self.max[i] < rhs.max[i] {
                self.max[i] = rhs.max[i];
            }
        }
    }
}

type Aabb = Bounds<Vec3>;
type Compressed = Bounds<Packed>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Grid {
    min: Vector,
    max: Vector,
    scale: Vector,
}

impl Grid {
    fn rescale(&mut self) {
        self.scale = Vector::new(from_fn(|i| 65533. / (self.max.0[i] - self.min.0[i])));
    }

    fn new(min: Vec3, max: Vec3, margin: f32) -> Self {
        let mut grid = Self {
            min: Vector::new(min.map(|v| v - margin)),
            max: Vector::new(max.map(|v| v + margin)),
            scale: Vector::new([0.; 3]),
        };
        // Bullet expands both limits again by a grid-rounded margin, changing
        // scale between the two operations to keep neighboring boxes inclusive.
        grid.rescale();
        let lower = grid.unpack(grid.pack(grid.min.0, false));
        for i in AXES {
            if grid.min.0[i] > lower[i] - margin {
                grid.min.0[i] = lower[i] - margin;
            }
        }
        grid.rescale();
        let upper = grid.unpack(grid.pack(grid.max.0, true));
        for i in AXES {
            if grid.max.0[i] < upper[i] + margin {
                grid.max.0[i] = upper[i] + margin;
            }
        }
        grid.rescale();
        grid
    }

    fn pack(&self, p: Vec3, upper: bool) -> Packed {
        from_fn(|i| {
            let scaled = (p[i] - self.min.0[i]) * self.scale.0[i];
            if upper {
                ((scaled + 1.) as u16) | 1
            } else {
                (scaled as u16) & 0xfffe
            }
        })
    }

    fn unpack(&self, p: Packed) -> Vec3 {
        from_fn(|i| p[i] as f32 / self.scale.0[i] + self.min.0[i])
    }

    fn query(&self, bounds: Aabb) -> Compressed {
        let clamp = |p: Vec3| from_fn(|i| p[i].max(self.min.0[i]).min(self.max.0[i]));
        Compressed {
            min: self.pack(clamp(bounds.min), false),
            max: self.pack(clamp(bounds.max), true),
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_bvh_grid(min: &Vector, max: &Vector, margin: f32, output: *mut Grid) {
    unsafe { output.write(Grid::new(min.0, max.0, margin)) };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Quantized {
    bounds: Compressed,
    index: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Original {
    bounds: Bounds<Vector>,
    escape: i32,
    // Internal nodes contain no part or triangle ID.
    part: MaybeUninit<i32>,
    triangle: MaybeUninit<i32>,
    padding: [MaybeUninit<u8>; 20],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Header {
    bounds: Compressed,
    root: i32,
    len: i32,
    padding: [MaybeUninit<i32>; 3],
}

const _: () = {
    assert!(size_of::<Quantized>() == 16 && offset_of!(Quantized, index) == 12);
    assert!(size_of::<Original>() == 64 && offset_of!(Original, escape) == 32);
    assert!(size_of::<Header>() == 32 && offset_of!(Header, root) == 12);
    assert!(size_of::<Grid>() == 48);
};

#[derive(Copy, Clone)]
enum Entry {
    Leaf(i32, i32),
    Subtree(usize),
}

impl Quantized {
    fn entry(self) -> Entry {
        if self.index < 0 {
            Entry::Subtree(self.index.unsigned_abs() as usize)
        } else {
            Entry::Leaf(
                self.index >> TRIANGLE_BITS,
                self.index & ((1 << TRIANGLE_BITS) - 1),
            )
        }
    }

    fn expand(self, grid: &Grid) -> Aabb {
        Aabb {
            min: grid.unpack(self.bounds.min),
            max: grid.unpack(self.bounds.max),
        }
    }
}

impl Original {
    fn entry(self) -> Entry {
        if self.escape == -1 {
            // SAFETY: The mesh builder writes both indices on all leaves.
            unsafe { Entry::Leaf(self.part.assume_init(), self.triangle.assume_init()) }
        } else {
            Entry::Subtree(self.escape as usize)
        }
    }

    fn expand(self) -> Aabb {
        Aabb {
            min: self.bounds.min.0,
            max: self.bounds.max.0,
        }
    }
}

struct Sweep {
    source: Vec3,
    inverse: Vec3,
    length: f32,
    shape: Aabb,
    coarse: Aabb,
}

impl Sweep {
    fn new(source: Vec3, target: Vec3, shape: Aabb) -> Self {
        let delta: Vec3 = from_fn(|i| target[i] - source[i]);
        let dot = |v: Vec3| v[0] * delta[0] + v[1] * delta[1] + v[2] * delta[2];
        let reciprocal = 1. / dot(delta).sqrt();
        let unit = delta.map(|v| v * reciprocal);
        let length = dot(unit);
        let inverse = unit.map(|v| if v == 0. { 1e18f32 } else { 1. / v });
        let coarse = Aabb {
            min: from_fn(|i| source[i].min(target[i]) + shape.min[i]),
            max: from_fn(|i| source[i].max(target[i]) + shape.max[i]),
        };
        Self {
            source,
            inverse,
            length,
            shape,
            coarse,
        }
    }

    fn intersects(&self, bounds: Aabb) -> bool {
        // btRayAabb2. The swept box expands the opposite face of the node.
        // Endpoints are excluded. A zero-length ray produces no callbacks.
        let slab = |i: usize| {
            let lo = bounds.min[i] - self.shape.max[i];
            let hi = bounds.max[i] - self.shape.min[i];
            let inv = self.inverse[i];
            let (near, far) = if inv < 0. { (hi, lo) } else { (lo, hi) };
            ((near - self.source[i]) * inv, (far - self.source[i]) * inv)
        };
        let (mut enter, mut exit) = slab(0);
        for i in [1, 2] {
            let (near, far) = slab(i);
            if enter > far || near > exit {
                return false;
            }
            if near > enter {
                enter = near;
            }
            if far < exit {
                exit = far;
            }
        }
        enter < self.length && exit > 0.
    }
}

// A single immutable descriptor per native call. Raw pointer loads copy each
// visited node before invoking the user's virtual method, allowing nested
// queries without retaining any borrow of Bullet's allocation.
#[repr(C)]
pub struct Tree {
    nodes: *const c_void,
    count: i32,
    callback: Handle,
    emit: extern "C" fn(Handle, i32, i32),
}

impl Tree {
    fn visit(&self, start: i32, end: i32, mut test: impl FnMut(usize) -> (Entry, bool)) -> i32 {
        let mut iterations = 0;
        let mut pos = start.max(0) as usize;
        let stop = end.min(self.count).max(0) as usize;
        while pos < stop {
            iterations += 1;
            match test(pos) {
                (Entry::Leaf(part, triangle), overlap) => {
                    if overlap {
                        (self.emit)(self.callback, part, triangle);
                    }
                    pos += 1;
                }
                (Entry::Subtree(skip), false) => pos += skip.max(1),
                (Entry::Subtree(_), true) => pos += 1,
            }
        }
        iterations
    }

    fn original(&self, aabb: Aabb, sweep: Option<&Sweep>) -> i32 {
        self.visit(0, self.count, |i| {
            // SAFETY: uncompressed node array spans count initialized nodes.
            let node = unsafe { *self.nodes.cast::<Original>().add(i) };
            let bounds = node.expand();
            (
                node.entry(),
                aabb.overlaps(&bounds) && sweep.is_none_or(|ray| ray.intersects(bounds)),
            )
        })
    }

    fn packed(
        &self,
        aabb: Compressed,
        start: i32,
        end: i32,
        sweep: Option<(&Sweep, &Grid)>,
    ) -> i32 {
        self.visit(start, end, |i| {
            // SAFETY: quantized node array spans count initialized nodes.
            let node = unsafe { *self.nodes.cast::<Quantized>().add(i) };
            (
                node.entry(),
                aabb.overlaps(&node.bounds)
                    && sweep.is_none_or(|(ray, grid)| ray.intersects(node.expand(grid))),
            )
        })
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_bvh_report(
    tree: &Tree,
    grid: *const Grid,
    lower: &Vector,
    upper: &Vector,
    mode: i32,
    headers: *const Header,
    count: i32,
) -> i32 {
    let bounds = Aabb {
        min: lower.0,
        max: upper.0,
    };
    if grid.is_null() {
        return tree.original(bounds, None);
    }
    let query = unsafe { (*grid).query(bounds) };
    match mode {
        0 => tree.packed(query, 0, tree.count, None),
        1 => unsafe { cached(tree, query, headers, count) },
        // Preorder is identical to descending the left and then the right
        // child. The recursive mode doesn't increment the native statistic.
        2 => {
            tree.packed(query, 0, tree.count, None);
            0
        }
        _ => 0,
    }
}

unsafe fn cached(tree: &Tree, query: Compressed, headers: *const Header, count: i32) -> i32 {
    let mut maximum = 0;
    for i in 0..count {
        let h = unsafe { *headers.add(i as usize) };
        if query.overlaps(&h.bounds) {
            maximum = maximum.max(tree.packed(query, h.root, h.root.saturating_add(h.len), None));
        }
    }
    maximum
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_bvh_packed(
    tree: &Tree,
    lower: &Packed,
    upper: &Packed,
    start: i32,
    end: i32,
    headers: *const Header,
    count: i32,
) -> i32 {
    let query = Compressed {
        min: *lower,
        max: *upper,
    };
    if count >= 0 {
        unsafe { cached(tree, query, headers, count) }
    } else {
        tree.packed(query, start, end, None)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_bvh_sweep(
    tree: &Tree,
    grid: *const Grid,
    source: &Vector,
    target: &Vector,
    lower: &Vector,
    upper: &Vector,
    start: i32,
    end: i32,
) -> i32 {
    let sweep = Sweep::new(
        source.0,
        target.0,
        Aabb {
            min: lower.0,
            max: upper.0,
        },
    );
    if grid.is_null() {
        tree.original(sweep.coarse, Some(&sweep))
    } else {
        let grid = unsafe { &*grid };
        tree.packed(grid.query(sweep.coarse), start, end, Some((&sweep, grid)))
    }
}

// btBvhTriangleMeshShape, Copyright (c) 2003-2009 Erwin Coumans
// http://bulletphysics.org. Altered for Lichenthrope under the license above.
//
// The native mesh lock protects both buffers through processTriangle.
// Byte strides may include graphics attributes or trailing face metadata.
#[repr(C)]
pub struct MeshBuffer {
    pub(super) vertices: *const u8,
    pub(super) faces: *const u8,
    pub(super) scale: *const Vector,
    pub(super) vertex_count: i32,
    pub(super) face_count: i32,
    pub(super) vertex_stride: i32,
    pub(super) index_stride: i32,
    pub(super) vertex_type: i32,
    pub(super) index_type: i32,
}

const FLOAT: i32 = 0;
const DOUBLE: i32 = 1;
const INTEGER: i32 = 2;
const SHORT: i32 = 3;
const UCHAR: i32 = 5;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_mesh_triangle(
    view: &MeshBuffer,
    face: i32,
    output: *mut Vector,
) -> bool {
    let Some(points) = (unsafe { decode(view, face, false) }) else {
        return false;
    };
    unsafe { output.cast::<[Vector; 3]>().write(points.map(Vector::new)) };
    true
}

// btStridingMeshInterface keeps each part locked during its synchronous
// callbacks. Decode in face order and use the original face index even
// after rejecting a malformed triangle.
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_mesh_visit_part(
    view: &MeshBuffer,
    part: i32,
    ctx: Handle,
    visit: extern "C" fn(Handle, *mut Vector, i32, i32),
) {
    for face in 0..view.face_count {
        if let Some(points) = unsafe { decode(view, face, false) } {
            let mut triangle = points.map(Vector::new);
            visit(ctx, triangle.as_mut_ptr(), part, face);
        }
    }
}

#[unsafe(no_mangle)]
extern "C" fn lich_mesh_expand(bounds: &mut [Vector; 2], triangle: &[Vector; 3]) {
    for &point in triangle {
        for i in AXES {
            if bounds[0].0[i] > point.0[i] {
                bounds[0].0[i] = point.0[i];
            }
            if bounds[1].0[i] < point.0[i] {
                bounds[1].0[i] = point.0[i];
            }
        }
    }
}

#[unsafe(no_mangle)]
pub(super) extern "C" fn lich_mesh_overlaps(
    triangle: &[Vector; 3],
    lo: &Vector,
    hi: &Vector,
) -> bool {
    AXES.into_iter().all(|i| {
        !triangle.iter().all(|v| v.0[i] < lo.0[i]) && !triangle.iter().all(|v| v.0[i] > hi.0[i])
    })
}

// Preserve the order of positive and negative support calls. A derived
// shape may answer them through an accelerated triangle visitor.
#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_mesh_extents(
    shape: *const c_void,
    margin: f32,
    out: *mut [Vector; 2],
    support: extern "C" fn(*const c_void, &Vector, *mut Vector),
) {
    let mut bounds = [Vector::new([0.; 3]); 2];
    for axis in AXES {
        for side in [1_usize, 0] {
            let sign = if side == 1 { 1. } else { -1. };
            let mut direction = Vector::new([0.; 3]);
            direction.0[axis] = sign;
            let mut result = Vector::new([0.; 3]);
            support(shape, &direction, &mut result);
            bounds[side].0[axis] = result.0[axis] + sign * margin;
        }
    }
    unsafe { out.write(bounds) };
}

// GImpact scales in the source precision, including double-precision
// vertices. Its public triangle views live only until unlockChildShapes.
pub(super) unsafe fn vertex(view: &MeshBuffer, index: i32, refit: bool) -> Option<Vec3> {
    if view.vertices.is_null()
        || view.scale.is_null()
        || !matches!(view.vertex_type, FLOAT | DOUBLE)
        || view.vertex_stride < if view.vertex_type == FLOAT { 12 } else { 24 }
    {
        return None;
    }
    unsafe {
        let scale = (*view.scale).0;
        if !(0..view.vertex_count).contains(&index) {
            return None;
        }
        let pos = view
            .vertices
            .add(index as usize * view.vertex_stride as usize);
        Some(if view.vertex_type == FLOAT {
            let value = pos.cast::<Vec3>().read_unaligned();
            from_fn(|axis| value[axis] * scale[axis])
        } else {
            // During a refit Bullet scales in double precision and only
            // then rounds to btScalar. The query path rounds first.
            let value = pos.cast::<[f64; 3]>().read_unaligned();
            if refit {
                from_fn(|axis| (value[axis] * scale[axis] as f64) as f32)
            } else {
                from_fn(|axis| value[axis] as f32 * scale[axis])
            }
        })
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_gim_vertex(view: &MeshBuffer, id: i32, out: *mut Vector) {
    let value = unsafe { vertex(view, id, true) }.unwrap_or([0.; 3]);
    unsafe { out.write(Vector::new(value)) };
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_gim_triangle(view: &MeshBuffer, id: i32, out: *mut Vector) -> bool {
    let Some(points) = (unsafe { decode(view, id, true) }) else {
        return false;
    };
    unsafe { out.cast::<[Vector; 3]>().write(points.map(Vector::new)) };
    true
}

pub(super) unsafe fn decode(view: &MeshBuffer, face: i32, refit: bool) -> Option<[Vec3; 3]> {
    let mut points = [[0.; 3]; 3];
    if !(0..view.face_count).contains(&face)
        || view.vertices.is_null()
        || view.faces.is_null()
        || view.scale.is_null()
        || !matches!(view.vertex_type, FLOAT | DOUBLE)
        || view.vertex_stride < if view.vertex_type == FLOAT { 12 } else { 24 }
    {
        return None;
    }
    let bytes = match view.index_type {
        INTEGER => 4,
        SHORT => 2,
        UCHAR => 1,
        _ => return None,
    };
    if view.index_stride < 3 * bytes {
        return None;
    }
    // SAFETY: the locked view supplies a complete array for each declared
    // count and stride. Bounds are checked before every indexed read. Read
    // unaligned because the interface accepts arbitrary graphics buffers.
    unsafe {
        let row = view.faces.add(face as usize * view.index_stride as usize);
        for i in AXES.into_iter().rev() {
            let at = row.add(i * bytes as usize);
            let index = match view.index_type {
                INTEGER => at.cast::<i32>().read_unaligned(),
                SHORT => at.cast::<u16>().read_unaligned() as i32,
                _ => *at as i32,
            };
            points[i] = vertex(view, index, refit)?;
        }
    }
    Some(points)
}

// Building uses one contiguous preorder array. Each internal node skips its
// entire subtree. The native owner reserves capacity before entering Rust.
#[repr(C)]
pub struct Builder {
    leaves: *mut c_void,
    nodes: *mut c_void,
    headers: Handle,
    append: extern "C" fn(Handle, &Compressed, i32, i32),
    grid: Grid,
    compressed: bool,
}

trait Node: Copy {
    fn bounds(self, grid: &Grid) -> Aabb;
    fn inner(nodes: &[Self], grid: &Grid, size: usize) -> Self;
    fn header(self, _builder: &Builder, _root: usize, _len: usize) {}

    fn center(self, grid: &Grid) -> Vec3 {
        let b = self.bounds(grid);
        from_fn(|i| 0.5 * (b.max[i] + b.min[i]))
    }
}

impl Node for Quantized {
    fn bounds(self, grid: &Grid) -> Aabb {
        self.expand(grid)
    }

    fn inner(leaves: &[Self], grid: &Grid, size: usize) -> Self {
        let mut bounds = Compressed {
            min: grid.pack(grid.max.0, false),
            max: grid.pack(grid.min.0, true),
        };
        // Match getAabbMin/Max followed by mergeInternalNodeAabb. The
        // unpack/repack round trip can conservatively widen a bound by 2.
        for leaf in leaves {
            let b = leaf.expand(grid);
            bounds.merge(Compressed {
                min: grid.pack(b.min, false),
                max: grid.pack(b.max, true),
            });
        }
        Self {
            bounds,
            index: -(size as i32),
        }
    }

    fn header(self, builder: &Builder, root: usize, len: usize) {
        if len <= SUBTREE_LIMIT {
            (builder.append)(builder.headers, &self.bounds, root as i32, len as i32);
        }
    }
}

impl Node for Original {
    fn bounds(self, _grid: &Grid) -> Aabb {
        self.expand()
    }

    fn inner(leaves: &[Self], grid: &Grid, size: usize) -> Self {
        let mut bounds = Aabb {
            min: grid.max.0,
            max: grid.min.0,
        };
        for leaf in leaves {
            bounds.merge(leaf.expand());
        }
        Self {
            bounds: Bounds {
                min: Vector::new(bounds.min),
                max: Vector::new(bounds.max),
            },
            escape: size as i32,
            part: MaybeUninit::uninit(),
            triangle: MaybeUninit::uninit(),
            padding: [MaybeUninit::uninit(); 20],
        }
    }
}

fn mean<N: Node>(leaves: &[N], grid: &Grid) -> Vec3 {
    let mut sum = [0.; 3];
    for leaf in leaves {
        let c = leaf.center(grid);
        for i in AXES {
            sum[i] += c[i];
        }
    }
    let inv = 1. / leaves.len() as f32;
    sum.map(|v| v * inv)
}

fn split_axis<N: Node>(leaves: &[N], grid: &Grid, avg: Vec3) -> usize {
    let mut variance = [0.; 3];
    for leaf in leaves {
        let c = leaf.center(grid);
        for i in AXES {
            let delta = c[i] - avg[i];
            variance[i] += delta * delta;
        }
    }
    let inv = 1. / (leaves.len() as f32 - 1.);
    let [x, y, z] = variance.map(|v| v * inv);
    if x < y {
        if y < z { 2 } else { 1 }
    } else if x < z {
        2
    } else {
        0
    }
}

fn partition<N: Node>(leaves: &mut [N], grid: &Grid, axis: usize, threshold: f32) -> usize {
    let n = leaves.len();
    let mut split = 0;
    for i in 0..n {
        if leaves[i].center(grid)[axis] > threshold {
            leaves.swap(i, split);
            split += 1;
        }
    }
    // Even if the median is selected, Bullet preserves the swaps above.
    let third = n / 3;
    if split <= third || split >= n - 1 - third {
        n / 2
    } else {
        split
    }
}

impl Builder {
    fn build<N: Node>(&self, leaves: &mut [N], root: usize) -> N {
        let n = leaves.len();
        let node = if n == 1 {
            leaves[0]
        } else {
            let avg = mean(leaves, &self.grid);
            let axis = split_axis(leaves, &self.grid, avg);
            let mid = partition(leaves, &self.grid, axis, avg[axis]);
            let count = 2 * n - 1;
            let node = N::inner(leaves, &self.grid, count);
            let (left, right) = leaves.split_at_mut(mid);
            let l = root + 1;
            let r = l + (2 * mid - 1);
            let a = self.build(left, l);
            let b = self.build(right, r);
            if count > SUBTREE_LIMIT {
                a.header(self, l, r - l);
                b.header(self, r, root + count - r);
            }
            node
        };
        // SAFETY: buildTree's output is separate from its leaves, with
        // room for 2*N-1 nodes. Each recursive call owns a disjoint range.
        unsafe { self.nodes.cast::<N>().add(root).write(node) };
        node
    }

    unsafe fn run<N: Node>(
        &self,
        start: i32,
        end: i32,
        operation: i32,
        axis: i32,
        root: i32,
    ) -> i32 {
        // SAFETY: the C++ bridge provides an exclusive range of initialized
        // leaves and selects the correct storage representation for N.
        let n = (end - start) as usize;
        let leaves = unsafe {
            std::slice::from_raw_parts_mut(self.leaves.cast::<N>().add(start as usize), n)
        };
        match operation {
            0 => {
                self.build(leaves, root as usize);
                root + 2 * n as i32 - 1
            }
            1 => split_axis(leaves, &self.grid, mean(leaves, &self.grid)) as i32,
            _ => {
                let split = mean(leaves, &self.grid)[axis as usize];
                start + partition(leaves, &self.grid, axis as usize, split) as i32
            }
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_bvh_build(
    builder: &Builder,
    start: i32,
    end: i32,
    operation: i32,
    axis: i32,
    root: i32,
) -> i32 {
    if end <= start {
        return root;
    }
    unsafe {
        if builder.compressed {
            builder.run::<Quantized>(start, end, operation, axis, root)
        } else {
            builder.run::<Original>(start, end, operation, axis, root)
        }
    }
}

// Leaf generation and incremental mesh refitting from btOptimizedBvh.cpp.
fn triangle_bounds(vertices: [Vec3; 3]) -> Aabb {
    let mut bounds = Aabb {
        min: [1e18; 3],
        max: [-1e18; 3],
    };
    for point in vertices {
        bounds.merge(Aabb {
            min: point,
            max: point,
        });
    }
    bounds
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_bvh_leaf(
    triangle: &[Vector; 3],
    part: i32,
    face: i32,
    grid: *const Grid,
    out: Handle,
) {
    let mut bounds = triangle_bounds(triangle.map(|v| v.0));
    if grid.is_null() {
        let leaf = Original {
            bounds: Bounds {
                min: Vector::new(bounds.min),
                max: Vector::new(bounds.max),
            },
            escape: -1,
            part: MaybeUninit::new(part),
            triangle: MaybeUninit::new(face),
            padding: [MaybeUninit::uninit(); 20],
        };
        unsafe { out.cast::<Original>().write(leaf) };
    } else {
        // Widen nearly flat leaves on initial construction only.
        for i in AXES {
            if bounds.max[i] - bounds.min[i] < 0.002 {
                bounds.max[i] += 0.001;
                bounds.min[i] -= 0.001;
            }
        }
        let grid = unsafe { &*grid };
        let leaf = Quantized {
            bounds: Compressed {
                min: grid.pack(bounds.min, false),
                max: grid.pack(bounds.max, true),
            },
            index: (part << TRIANGLE_BITS) | face,
        };
        unsafe { out.cast::<Quantized>().write(leaf) };
    }
}

#[repr(C)]
pub struct Refit {
    grid: Grid,
    nodes: *mut Quantized,
    count: i32,
    header_count: i32,
    headers: *mut Header,
    mesh: Handle,
    lock: extern "C" fn(Handle, i32, *mut MeshBuffer),
    unlock: extern "C" fn(Handle, i32),
}

impl Refit {
    unsafe fn update(&self, first: i32, end: i32) {
        let mut current = -1;
        let mut buffer = MaybeUninit::<MeshBuffer>::uninit();
        // Each child is stored after its parent. Reverse iteration rebuilds
        // both child bounds before merging them, without a temporary stack.
        for i in (first.max(0)..end.min(self.count)).rev() {
            let at = unsafe { self.nodes.add(i as usize) };
            let new_bounds = match unsafe { (*at).entry() } {
                Entry::Leaf(part, face) => {
                    if current != part {
                        if current >= 0 {
                            (self.unlock)(self.mesh, current);
                        }
                        (self.lock)(self.mesh, part, buffer.as_mut_ptr());
                        current = part;
                    }
                    // SAFETY: mesh data remains valid until this part is unlocked.
                    let Some(vertices) = (unsafe { decode(buffer.assume_init_ref(), face, true) })
                    else {
                        continue;
                    };
                    let aabb = triangle_bounds(vertices);
                    Compressed {
                        min: self.grid.pack(aabb.min, false),
                        max: self.grid.pack(aabb.max, true),
                    }
                }
                Entry::Subtree(_) => {
                    let left_index = i as usize + 1;
                    if left_index >= self.count as usize {
                        continue;
                    }
                    let left = unsafe { *self.nodes.add(left_index) };
                    let right = left_index
                        + match left.entry() {
                            Entry::Leaf(..) => 1,
                            Entry::Subtree(skip) => skip,
                        };
                    if right >= self.count as usize {
                        continue;
                    }
                    let mut merged = left.bounds;
                    merged.merge(unsafe { (*self.nodes.add(right)).bounds });
                    merged
                }
            };
            unsafe { (*at).bounds = new_bounds };
        }
        if current >= 0 {
            (self.unlock)(self.mesh, current);
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_bvh_refit(
    tree: &Refit,
    min: *const Vector,
    max: *const Vector,
    first: i32,
    end: i32,
) {
    // Nonnegative first selects updateBvhNodes directly, without the
    // subtree-header maintenance requested by refit/refitPartial.
    if first >= 0 {
        unsafe { tree.update(first, end) };
        return;
    }
    let partial = if min.is_null() {
        unsafe { tree.update(0, tree.count) };
        None
    } else {
        Some(Compressed {
            min: tree.grid.pack(unsafe { (*min).0 }, false),
            max: tree.grid.pack(unsafe { (*max).0 }, true),
        })
    };
    for i in 0..tree.header_count {
        let at = unsafe { tree.headers.add(i as usize) };
        let h = unsafe { *at };
        if !(0..tree.count).contains(&h.root) {
            continue;
        }
        if let Some(query) = partial {
            if !query.overlaps(&h.bounds) {
                continue;
            }
            unsafe { tree.update(h.root, h.root.saturating_add(h.len)) };
        }
        unsafe { (*at).bounds = (*tree.nodes.add(h.root as usize)).bounds };
    }
}

// btScaledBvhTriangleMeshShape. Negative components reverse the queried
// interval in child coordinates and reverse the bounds of the scaled mesh.
fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

impl Transform {
    fn rotate(&self, v: Vec3) -> Vec3 {
        self.rows.map(|row| dot(row.0, v))
    }
    fn world(&self, v: Vec3) -> Vec3 {
        let t = self.rotate(v);
        from_fn(|i| t[i] + self.origin.0[i])
    }
}

fn scale_bounds(min: Vec3, max: Vec3, scale: Vec3, inverse: bool) -> Aabb {
    let factor = if inverse {
        scale.map(|s| 1. / s)
    } else {
        scale
    };
    Aabb {
        min: from_fn(|i| (if scale[i] >= 0. { min[i] } else { max[i] }) * factor[i]),
        max: from_fn(|i| (if scale[i] <= 0. { min[i] } else { max[i] }) * factor[i]),
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_mesh_scale_query(
    min: &Vector,
    max: &Vector,
    scale: &Vector,
    out: *mut Bounds<Vector>,
) {
    let b = scale_bounds(min.0, max.0, scale.0, true);
    unsafe {
        out.write(Bounds {
            min: Vector::new(b.min),
            max: Vector::new(b.max),
        })
    };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_mesh_scale_triangle(
    triangle: &[Vector; 3],
    scale: &Vector,
    out: *mut [Vector; 3],
) {
    let scaled = triangle.map(|v| Vector::new(from_fn(|i| v.0[i] * scale.0[i])));
    unsafe { out.write(scaled) };
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_mesh_scale_bounds(
    min: &Vector,
    max: &Vector,
    scale: &Vector,
    transform: &Transform,
    margin: f32,
    out: *mut Bounds<Vector>,
) {
    let b = scale_bounds(min.0, max.0, scale.0, false);
    let half = from_fn(|i| 0.5 * (b.max[i] - b.min[i]) + margin);
    let center = transform.world(from_fn(|i| 0.5 * (b.max[i] + b.min[i])));
    let extent = transform.rows.map(|r| dot(half, r.0.map(f32::abs)));
    let bounds = Bounds {
        min: Vector::new(from_fn(|i| center[i] - extent[i])),
        max: Vector::new(from_fn(|i| center[i] + extent[i])),
    };
    unsafe { out.write(bounds) };
}

// btConvexConcaveCollisionAlgorithm. The convex transform and its motion
// both need to be expressed in the triangle mesh's local frame.
impl Transform {
    fn transpose(&self) -> [Vec3; 3] {
        from_fn(|i| from_fn(|j| self.rows[j].0[i]))
    }

    fn relative_to(&self, mesh: &Self) -> Self {
        // Match inverse() * transform, including rounding the inverse origin
        // before adding it to the rotated convex origin.
        let inverse = mesh.transpose();
        let columns = self.transpose();
        Self {
            rows: inverse.map(|row| Vector::new(columns.map(|col| dot(row, col)))),
            origin: Vector::new(
                inverse.map(|row| dot(row, self.origin.0) + dot(row, mesh.origin.0.map(|x| -x))),
            ),
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_mesh_convex_bounds(
    convex: &Transform,
    mesh: &Transform,
    shape: *const c_void,
    bounds: extern "C" fn(*const c_void, &Transform, *mut Bounds<Vector>),
    margin: f32,
    threshold: f32,
    output: *mut Bounds<Vector>,
) {
    let relative = convex.relative_to(mesh);
    let mut result = MaybeUninit::uninit();
    bounds(shape, &relative, result.as_mut_ptr());
    let result = unsafe { result.assume_init() };
    let extra = margin + threshold;
    let expanded = Bounds {
        min: Vector::new(result.min.0.map(|v| v - extra)),
        max: Vector::new(result.max.0.map(|v| v + extra)),
    };
    unsafe { output.write(expanded) };
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_mesh_triangle_task(
    points: &[Vector; 3],
    min: &Vector,
    max: &Vector,
    threshold: f32,
) -> i32 {
    // Conservative triangle test, performed after the coarse BVH query.
    for i in [0, 2, 1] {
        let [a, b, c] = points.map(|p| p.0[i]);
        if a.min(b).min(c) > max.0[i] || a.max(b).max(c) < min.0[i] {
            return 0;
        }
    }
    if threshold > 0. { 2 } else { 1 }
}

#[repr(C)]
pub struct PairApi {
    prepare: extern "C" fn(Handle, bool),
    triangles: extern "C" fn(Handle),
    finish: extern "C" fn(Handle, bool),
    sample: extern "C" fn(Handle, &Vector, *mut f32, *mut Vector) -> bool,
    submit: extern "C" fn(Handle, &Vector, &Vector, f32),
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_mesh_collide(
    pair: Handle,
    api: &PairApi,
    convex: *const Transform,
    mesh: *const Transform,
    sdf: bool,
    points: *const Vector,
    count: i32,
    sphere: bool,
    radius: f32,
) {
    if sdf && count == 0 {
        return;
    }
    (api.prepare)(pair, sdf);
    if !sdf {
        (api.triangles)(pair);
    } else {
        let limit = if sphere {
            radius + f32::EPSILON
        } else {
            f32::EPSILON
        };
        for i in 0..count {
            // Reload transforms between user callbacks, which may move bodies.
            let world = unsafe { (*convex).world((*points.add(i as usize)).0) };
            let transform = unsafe { *mesh };
            let rel = from_fn(|i| world[i] - transform.origin.0[i]);
            let local = Vector::new(transform.transpose().map(|r| dot(r, rel)));
            let mut distance = 0.;
            let mut n = Vector::new([0.; 3]);
            if (api.sample)(pair, &local, &mut distance, &mut n) && distance <= limit {
                let len2 = dot(n.0, n.0);
                let unit = if len2 >= f32::EPSILON * f32::EPSILON {
                    let inv = 1. / len2.sqrt();
                    n.0.map(|x| x * inv)
                } else {
                    [1., 0., 0.]
                };
                let normal = unsafe { (*mesh).rotate(unit) };
                let mut vertex = world;
                if sphere {
                    distance -= radius;
                    vertex = from_fn(|i| world[i] - radius * normal[i]);
                }
                let point = from_fn(|i| vertex[i] - normal[i] * distance);
                (api.submit)(pair, &Vector::new(normal), &Vector::new(point), distance);
            }
        }
    }
    (api.finish)(pair, sdf);
}

#[repr(C)]
pub struct Motion {
    from: Transform,
    to: Transform,
    bounds: Bounds<Vector>,
    radius: f32,
    fraction: f32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_mesh_motion(
    start: &Transform,
    end: &Transform,
    mesh: &Transform,
    threshold: f32,
    radius: f32,
    fraction: f32,
    out: *mut Motion,
) -> bool {
    let delta = from_fn(|i| end.origin.0[i] - start.origin.0[i]);
    if dot(delta, delta) < threshold {
        return false;
    }
    let from = start.relative_to(mesh);
    let to = end.relative_to(mesh);
    let bounds = Bounds {
        min: Vector::new(from_fn(|i| from.origin.0[i].min(to.origin.0[i]) - radius)),
        max: Vector::new(from_fn(|i| from.origin.0[i].max(to.origin.0[i]) + radius)),
    };
    unsafe {
        out.write(Motion {
            from,
            to,
            bounds,
            radius,
            fraction,
        })
    };
    true
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_mesh_fraction(current: f32, hit: f32) -> f32 {
    if current > hit { hit } else { current }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quantization_is_conservative_on_grid_boundaries() {
        let grid = Grid::new([-8.; 3], [18.; 3], 1.);
        let point = [0., 1.25, -5.5];
        let q = grid.query(Aabb {
            min: point,
            max: point,
        });
        let min = grid.unpack(q.min);
        let max = grid.unpack(q.max);
        for i in AXES {
            assert!(min[i] <= point[i] && point[i] <= max[i]);
            assert_eq!(q.min[i] & 1, 0);
            assert_eq!(q.max[i] & 1, 1);
        }
        let q = grid.query(Aabb {
            min: [-10000.; 3],
            max: [10000.; 3],
        });
        assert_eq!(q.min, [0; 3]);
        assert_eq!(q.max, grid.pack(grid.max.0, true));
    }

    #[test]
    fn rays_exclude_endpoints_and_asymmetric_cast_expands_opposite_face() {
        let target = Aabb {
            min: [1.; 3],
            max: [2.; 3],
        };
        let point = Aabb {
            min: [0.; 3],
            max: [0.; 3],
        };
        let start = [0., 1.5, 1.5];
        let end = [1., 1.5, 1.5];
        assert!(!Sweep::new(start, start, point).intersects(target));
        assert!(!Sweep::new(start, end, point).intersects(target));
        assert!(Sweep::new(start, [3., 1.5, 1.5], point).intersects(target));
        let box_forward = Aabb {
            min: [0.; 3],
            max: [0.5, 0., 0.],
        };
        let box_backward = Aabb {
            min: [-0.5, 0., 0.],
            max: [0.; 3],
        };
        assert!(Sweep::new(start, end, box_forward).intersects(target));
        assert!(!Sweep::new(start, end, box_backward).intersects(target));
    }

    #[test]
    fn tree_skips_disjoint_siblings_and_decodes_parts() {
        extern "C" fn collect(ctx: Handle, part: i32, face: i32) {
            unsafe {
                (*ctx.cast::<Vec<(i32, i32)>>()).push((part, face));
            }
        }
        let leaf = |min, index| Quantized {
            bounds: Compressed {
                min: [min; 3],
                max: [min + 10; 3],
            },
            index,
        };
        let nodes = [
            leaf(0, -5),
            leaf(100, -3),
            leaf(100, 7),
            leaf(100, 8),
            leaf(0, (811 << 21) | 0x1fffff),
        ];
        let mut out = Vec::<(i32, i32)>::new();
        let tree = Tree {
            nodes: nodes.as_ptr().cast(),
            count: 5,
            callback: (&raw mut out).cast(),
            emit: collect,
        };
        let iterations = tree.packed(
            Compressed {
                min: [10; 3],
                max: [10; 3],
            },
            0,
            5,
            None,
        );
        assert_eq!(iterations, 3);
        assert_eq!(out, [(811, 0x1fffff)]);
    }

    #[test]
    fn strided_double_vertices_and_reversed_scaling() {
        let vertices = [[1., 2., 3., 99.], [4., 5., 6., 98.], [7., 8., 9., 97.]] as [[f64; 4]; 3];
        let indices = [2u16, 1, 0, 65535];
        let scale = Vector::new([-2., 0.5, 1.]);
        let buffer = MeshBuffer {
            vertices: vertices.as_ptr().cast(),
            faces: indices.as_ptr().cast(),
            scale: &scale,
            vertex_count: 3,
            face_count: 1,
            vertex_stride: 32,
            index_stride: 8,
            vertex_type: DOUBLE,
            index_type: SHORT,
        };
        let points = unsafe { decode(&buffer, 0, false) }.unwrap();
        assert_eq!(points[0], [-14., 4., 9.]);
        assert_eq!(points[2], [-2., 1., 3.]);
        let invalid = [2u16, 1, 4, 65535];
        let buffer = MeshBuffer {
            faces: invalid.as_ptr().cast(),
            ..buffer
        };
        assert!(unsafe { decode(&buffer, 0, false) }.is_none());
        let reversed = scale_bounds([1.; 3], [4.; 3], scale.0, true);
        assert_eq!(reversed.min, [-2., 2., 1.]);
        assert_eq!(reversed.max, [-0.5, 8., 4.]);
    }

    #[test]
    fn partition_keeps_swaps_before_falling_back_to_median() {
        let grid = Grid::new([0.; 3], [1.; 3], 1.);
        let mut leaves = [0, 0, 0, 0, 0, 100].map(|i| Quantized {
            bounds: Compressed {
                min: [i; 3],
                max: [i; 3],
            },
            index: i as i32,
        });
        let avg = mean(&leaves, &grid);
        let axis = split_axis(&leaves, &grid, avg);
        assert_eq!(axis, 0);
        assert_eq!(partition(&mut leaves, &grid, axis, avg[axis]), 3);
        assert_eq!(leaves[0].index, 100);
    }
    fn translated(origin: Vec3) -> Transform {
        Transform {
            rows: [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]].map(Vector::new),
            origin: Vector::new(origin),
        }
    }

    #[test]
    fn swept_motion_checks_threshold_before_expanding_local_bounds() {
        let mesh = translated([10., 50., 0.]);
        let start = translated([10., 48., 0.]);
        let end = translated([12., 52., 0.]);
        let mut motion = MaybeUninit::uninit();
        unsafe {
            assert!(!lich_mesh_motion(
                &start,
                &end,
                &mesh,
                20.5,
                0.25,
                0.75,
                motion.as_mut_ptr()
            ));
            assert!(lich_mesh_motion(
                &start,
                &end,
                &mesh,
                20.,
                0.25,
                0.75,
                motion.as_mut_ptr()
            ));
            let m = motion.assume_init();
            assert_eq!(m.bounds.min.0, [-0.25, -2.25, -0.25]);
            assert_eq!(m.bounds.max.0, [2.25, 2.25, 0.25]);
            assert_eq!(lich_mesh_fraction(m.fraction, 0.8), 0.75);
            assert_eq!(lich_mesh_fraction(m.fraction, 0.4), 0.4);
        }
    }

    #[test]
    fn signed_distance_sphere_contact_uses_mesh_normal_and_world_space_point() {
        #[derive(Default)]
        struct Trace {
            order: Vec<i32>,
            sample: Vec3,
            normal: Vec3,
            point: Vec3,
            depth: f32,
        }
        extern "C" fn prepare(ctx: Handle, sdf: bool) {
            unsafe {
                (*ctx.cast::<Trace>()).order.push(if sdf { 0 } else { -1 });
            }
        }
        extern "C" fn triangles(ctx: Handle) {
            unsafe {
                (*ctx.cast::<Trace>()).order.push(-2);
            }
        }
        extern "C" fn sample(ctx: Handle, p: &Vector, d: *mut f32, n: *mut Vector) -> bool {
            unsafe {
                let ctx = &mut *ctx.cast::<Trace>();
                ctx.order.push(1);
                ctx.sample = p.0;
                d.write(0.25);
                n.write(Vector::new([0., 2., 0.]));
            }
            true
        }
        extern "C" fn submit(ctx: Handle, n: &Vector, p: &Vector, d: f32) {
            unsafe {
                let ctx = &mut *ctx.cast::<Trace>();
                ctx.order.push(2);
                ctx.normal = n.0;
                ctx.point = p.0;
                ctx.depth = d;
            }
        }
        extern "C" fn finish(ctx: Handle, sdf: bool) {
            unsafe {
                (*ctx.cast::<Trace>()).order.push(if sdf { 3 } else { -3 });
            }
        }
        let api = PairApi {
            prepare,
            triangles,
            finish,
            sample,
            submit,
        };
        let mut trace = Trace::default();
        let mut mesh = translated([1., 2., 3.]);
        mesh.rows = [[0., -1., 0.], [1., 0., 0.], [0., 0., 1.]].map(Vector::new);
        let sphere = translated([0.75, 2., 3.]);
        let center = Vector::new([0.; 3]);
        unsafe {
            lich_mesh_collide(
                (&raw mut trace).cast(),
                &api,
                &sphere,
                &mesh,
                true,
                &center,
                1,
                true,
                0.5,
            );
        }
        assert_eq!(trace.order, [0, 1, 2, 3]);
        assert_eq!(trace.sample, [0., 0.25, 0.]);
        assert_eq!(trace.normal, [-1., 0., 0.]);
        assert_eq!(trace.point, [1., 2., 3.]);
        assert_eq!(trace.depth, -0.25);
    }
}

#[path = "concave_api.rs"]
pub(super) mod concave;
