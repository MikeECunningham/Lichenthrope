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

//! Altered port of Bullet 2.89's btCompoundShape.cpp and the Jacobi
//! diagonalization used by its principal axis calculation. The native
//! child array and DBVT retain ownership of their storage.

use super::dbvt;
use super::shapes::{Bounds, LARGE, Transform, Vector, add, box_inertia, scale, vector};
use crate::collision::{dot, sub};
use std::{array::from_fn, ffi::c_void, slice};

type V = [f32; 3];
type Matrix = [V; 3];
type Handle = *mut c_void;
const ZERO: V = [0.; 3];
const IDENTITY: Matrix = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];

#[repr(C)]
#[derive(Clone, Copy)]
struct Child {
    transform: Transform,
    shape: Handle,
    kind: i32,
    margin: f32,
    node: Handle,
}

type GetBounds = unsafe extern "C" fn(Handle, &Transform, &mut Bounds);
type Inertia = unsafe extern "C" fn(Handle, f32, &mut Vector);

#[repr(C)]
struct TreeOps {
    bounds: GetBounds,
    insert: unsafe extern "C" fn(Handle, &Bounds, i32) -> Handle,
    update: unsafe extern "C" fn(Handle, Handle, &Bounds),
    remove: unsafe extern "C" fn(Handle, Handle),
    reindex: unsafe extern "C" fn(Handle, i32),
}

impl Child {
    unsafe fn bounds(&self, query: GetBounds) -> Bounds {
        let mut result = [vector(ZERO); 2];
        unsafe { query(self.shape, &self.transform, &mut result) };
        result
    }

    unsafe fn update(&self, tree: Handle, ops: &TreeOps) {
        if !tree.is_null() {
            let bounds = unsafe { self.bounds(ops.bounds) };
            unsafe { (ops.update)(tree, self.node, &bounds) };
        }
    }
}

fn columns(t: &Transform) -> Matrix {
    from_fn(|i| from_fn(|j| t.rows[j].0[i]))
}
fn basis(a: Matrix, b: &Transform) -> [Vector; 3] {
    let columns = columns(b);
    a.map(|row| vector(columns.map(|col| dot(row, col))))
}
pub(super) fn compose(a: &Transform, b: &Transform) -> Transform {
    let rows = a.rows.map(|v| v.0);
    Transform {
        rows: basis(rows, b),
        origin: vector(add(rows.map(|v| dot(v, b.origin.0)), a.origin.0)),
    }
}

// btTransform::inverse() * b. Keep the inverse translation separate
// from the projected point. inverseTimes (used for rays) rounds differently.
fn relative(a: &Transform, b: &Transform) -> Transform {
    let transpose = columns(a);
    let t = transpose.map(|v| dot(v, a.origin.0.map(|x| -x)));
    Transform {
        rows: basis(transpose, b),
        origin: vector(add(transpose.map(|v| dot(v, b.origin.0)), t)),
    }
}

#[unsafe(no_mangle)]
pub(super) extern "C" fn lich_world_cast_rotation(
    world: &Transform,
    to: &Transform,
    out: &mut std::mem::MaybeUninit<Transform>,
) {
    out.write(Transform {
        rows: basis(columns(world), to),
        origin: vector(ZERO),
    });
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_world_children(
    children: *const Child,
    count: i32,
    root: *mut dbvt::Node,
    world: &Transform,
    from: &Transform,
    to: &Transform,
    cast: Handle,
    query: GetBounds,
    context: Handle,
    visit: extern "C" fn(Handle, i32, Handle, &Transform),
) {
    // The native callback may perform another cast, but the compound's
    // children and its bounding tree stay fixed throughout this query.
    let list = unsafe { read_slice(children, count) };
    let emit = |index: i32| {
        if let Some(child) = list.get(index as usize) {
            let pose = compose(world, &child.transform);
            visit(context, index, child.shape, &pose);
        }
    };
    if root.is_null() {
        for index in 0..count {
            emit(index);
        }
    } else if cast.is_null() {
        let local = |t: &Transform| {
            let delta = sub(t.origin.0, world.origin.0);
            columns(world).map(|v| dot(delta, v))
        };
        unsafe { dbvt::compound_ray(root, &local(from), &local(to), emit) };
    } else {
        let bounds = |t: &Transform| {
            let mut result = [vector(ZERO); 2];
            unsafe { query(cast, &relative(world, t), &mut result) };
            result
        };
        let mut span = bounds(from);
        extend(&mut span, bounds(to));
        unsafe { dbvt::compound_box(root, span[0].0, span[1].0, emit) };
    }
}

// Native callbacks only read the given child or operate on its separate
// collision shape / DBVT. The adapter never resizes the array during a call.
// Empty aligned arrays may have no allocation.
unsafe fn children<'a>(p: *mut Child, count: i32) -> &'a mut [Child] {
    if count <= 0 {
        &mut []
    } else {
        unsafe { slice::from_raw_parts_mut(p, count as usize) }
    }
}
unsafe fn read_slice<'a, T>(p: *const T, count: i32) -> &'a [T] {
    if count <= 0 {
        &[]
    } else {
        unsafe { slice::from_raw_parts(p, count as usize) }
    }
}

fn extend(bounds: &mut Bounds, child: Bounds) {
    for i in 0..3 {
        if bounds[0].0[i] > child[0].0[i] {
            bounds[0].0[i] = child[0].0[i];
        }
        if bounds[1].0[i] < child[1].0[i] {
            bounds[1].0[i] = child[1].0[i];
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_shape_compound_add(
    ops: &TreeOps,
    tree: Handle,
    child: &mut Child,
    index: i32,
    local: &mut Bounds,
) {
    let bounds = unsafe { child.bounds(ops.bounds) };
    extend(local, bounds);
    if !tree.is_null() {
        child.node = unsafe { (ops.insert)(tree, &bounds, index) };
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_shape_compound_build(
    ops: &TreeOps,
    tree: Handle,
    p: *mut Child,
    count: i32,
) {
    for (i, child) in unsafe { children(p, count) }.iter_mut().enumerate() {
        let bounds = unsafe { child.bounds(ops.bounds) };
        child.node = unsafe { (ops.insert)(tree, &bounds, i as i32) };
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_shape_compound_update(
    ops: &TreeOps,
    tree: Handle,
    p: *mut Child,
    t: *const Transform,
) {
    // A caller may pass the child's current transform by reference.
    let value = unsafe { *t };
    unsafe {
        (*p).transform = value;
        (*p).update(tree, ops);
    }
}

unsafe fn remove_at(ops: &TreeOps, tree: Handle, list: &mut [Child], index: usize) {
    let last = list.len() - 1;
    if !tree.is_null() {
        unsafe { (ops.remove)(tree, list[index].node) };
    }
    if index != last {
        list.swap(index, last);
        // When the last entry itself is removed its leaf is already in
        // the native free list. Only a surviving leaf needs a new index.
        if !tree.is_null() {
            unsafe { (ops.reindex)(list[index].node, index as i32) };
        }
    }
}

// A nonnegative index removes exactly one slot and leaves the cached AABB
// alone. Removal by pointer may find multiple instances of a shared shape.
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_shape_compound_remove(
    ops: &TreeOps,
    tree: Handle,
    p: *mut Child,
    count: i32,
    index: i32,
    shape: Handle,
    revision: &mut i32,
) -> i32 {
    let list = unsafe { children(p, count) };
    let mut size = list.len();
    *revision = revision.wrapping_add(1);
    if index >= 0 {
        if (index as usize) < size {
            unsafe { remove_at(ops, tree, list, index as usize) };
            size -= 1;
        }
    } else {
        for i in (0..size).rev() {
            if list[i].shape == shape {
                *revision = revision.wrapping_add(1);
                unsafe { remove_at(ops, tree, &mut list[..size], i) };
                size -= 1;
            }
        }
    }
    size as i32
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_shape_compound_recalc(
    query: GetBounds,
    p: *const Child,
    count: i32,
    out: &mut Bounds,
) {
    *out = [vector([LARGE; 3]), vector([-LARGE; 3])];
    for child in unsafe { read_slice(p, count) } {
        extend(out, unsafe { child.bounds(query) });
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_shape_compound_scale(
    ops: &TreeOps,
    tree: Handle,
    p: *mut Child,
    count: i32,
    previous: &Vector,
    next: &Vector,
    get: unsafe extern "C" fn(Handle, &mut Vector),
    set: unsafe extern "C" fn(Handle, &Vector),
) {
    // The order of multiply and divide matters, as does visiting shared
    // shapes once per child. The second instance observes the new scale.
    let rescale = |v: V| from_fn(|i| v[i] * next.0[i] / previous.0[i]);
    for child in unsafe { children(p, count) } {
        let origin = child.transform.origin.0;
        let mut current = vector(ZERO);
        unsafe { get(child.shape, &mut current) };
        let value = vector(rescale(current.0));
        unsafe { set(child.shape, &value) };
        child.transform.origin = vector(rescale(origin));
        unsafe { child.update(tree, ops) };
    }
}

#[unsafe(no_mangle)]
extern "C" fn lich_shape_compound_inertia(local: &Bounds, mass: f32, out: &mut Vector) {
    let half = scale(sub(local[1].0, local[0].0), 0.5);
    *out = vector(box_inertia(half, mass / 12.));
}

// Add R diag(I) R^T first, then the point mass contribution about the
// shared center of mass. Preserve both additions for every child.
fn accumulate(tensor: &mut Matrix, t: &Transform, center: V, mass: f32, inertia: V) {
    let rows = t.rows.map(|row| row.0);
    let offset = sub(t.origin.0, center);
    let distance2 = dot(offset, offset);
    for (i, row) in tensor.iter_mut().enumerate() {
        for (j, x) in row.iter_mut().enumerate() {
            let column = from_fn(|k| rows[j][k] * inertia[k]);
            *x += dot(column, rows[i]);
            let diagonal = if i == j { distance2 } else { 0. };
            *x += mass * (diagonal + offset[j] * -offset[i]);
        }
    }
}

pub(super) fn diagonalize(mut matrix: Matrix) -> (Matrix, V) {
    let mut rotation = IDENTITY;
    for _ in 0..20 {
        let [mut p, mut q, mut r] = [0, 1, 2];
        let mut max = matrix[0][1].abs();
        if matrix[0][2].abs() > max {
            [q, r] = [2, 1];
            max = matrix[0][2].abs();
        }
        if matrix[1][2].abs() > max {
            [p, q, r] = [1, 2, 0];
            max = matrix[1][2].abs();
        }
        let threshold = 0.00001 * (matrix[0][0].abs() + matrix[1][1].abs() + matrix[2][2].abs());
        if max <= f32::EPSILON * threshold {
            break;
        }

        let off = matrix[p][q];
        let theta = (matrix[q][q] - matrix[p][p]) / (2. * off);
        let theta2 = theta * theta;
        let (t, c) = if theta2 * theta2 < 10. / f32::EPSILON {
            let root = (1. + theta2).sqrt();
            let t = 1.
                / if theta >= 0. {
                    theta + root
                } else {
                    theta - root
                };
            (t, 1. / (1. + t * t).sqrt())
        } else {
            let t = 1. / (theta * (2. + 0.5 / theta2));
            (t, 1. - 0.5 * t * t)
        };
        let s = c * t;
        let rotate = |x: f32, y: f32| [c * x - s * y, c * y + s * x];
        matrix[p][q] = 0.;
        matrix[q][p] = 0.;
        matrix[p][p] -= t * off;
        matrix[q][q] += t * off;
        let [a, b] = rotate(matrix[r][p], matrix[r][q]);
        matrix[r][p] = a;
        matrix[p][r] = a;
        matrix[r][q] = b;
        matrix[q][r] = b;
        for row in &mut rotation {
            [row[p], row[q]] = rotate(row[p], row[q]);
        }
        // Bullet still makes one final rotation at the soft threshold.
        if max <= threshold {
            break;
        }
    }
    (rotation, from_fn(|i| matrix[i][i]))
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_shape_compound_principal(
    get: Inertia,
    p: *const Child,
    count: i32,
    masses: *const f32,
    principal: &mut Transform,
    out: &mut Vector,
) {
    let children = unsafe { read_slice(p, count) };
    let masses = unsafe { read_slice(masses, count) };
    let mut center = ZERO;
    let mut total = 0.;
    for (child, &mass) in children.iter().zip(masses) {
        center = add(center, scale(child.transform.origin.0, mass));
        total += mass;
    }
    center = scale(center, 1. / total);
    principal.origin = vector(center);
    let mut tensor = [ZERO; 3];
    for (child, &mass) in children.iter().zip(masses) {
        let mut inertia = vector(ZERO);
        unsafe { get(child.shape, mass, &mut inertia) };
        accumulate(&mut tensor, &child.transform, center, mass, inertia.0);
    }
    let (basis, inertia) = diagonalize(tensor);
    principal.rows = basis.map(vector);
    *out = vector(inertia);
}

// Child algorithms persist between frames. The single-compound case uses
// an indexed array. Two compounds instead use a dense cache of index pairs
// that changes order on removal, so erasures must be deferred.
#[repr(C, align(16))]
struct CacheBounds(Bounds);
#[repr(C, align(16))]
struct Poses([Transform; 2]);

#[repr(C)]
struct CacheOps {
    size: extern "C" fn(Handle) -> i32,
    entry: extern "C" fn(Handle, i32, &mut i32, &mut i32) -> Handle,
    collect: extern "C" fn(Handle, Handle) -> i32,
    refresh: extern "C" fn(Handle, i32),
    free: extern "C" fn(Handle, Handle),
    erase: extern "C" fn(Handle, i32, i32),
    bounds: extern "C" fn(Handle, &Transform, &mut CacheBounds),
    lookup: extern "C" fn(Handle, i32, i32) -> Handle,
    dispatch: extern "C" fn(Handle, i32, i32, &Poses, Handle, bool) -> Handle,
}

#[repr(C)]
struct View {
    list: *const Child,
    root: *mut dbvt::Node,
    pose: *const Transform,
    shape: Handle,
    count: i32,
}

type Filter = extern "C" fn(Handle, Handle) -> bool;

struct Collision<'a> {
    ctx: Handle,
    api: &'a CacheOps,
    views: &'a [View; 2],
    children: [&'a [Child]; 2],
    world: [Transform; 2],
    threshold: f32,
    filter: Option<Filter>,
}

fn overlap(a: Bounds, b: Bounds, extra_a: f32, extra_b: f32) -> bool {
    [0, 2, 1].into_iter().all(|i| {
        !(a[0].0[i] - extra_a > b[1].0[i] + extra_b || a[1].0[i] + extra_a < b[0].0[i] - extra_b)
    })
}

impl Collision<'_> {
    fn bounds(&self, shape: Handle, pose: &Transform) -> Bounds {
        let mut out = CacheBounds([vector(ZERO); 2]);
        (self.api.bounds)(shape, pose, &mut out);
        out.0
    }

    // A negative index addresses the other object in a single-compound
    // query. The second object can itself be a compound without a tree.
    fn body(&self, side: usize, index: i32) -> (Handle, Transform) {
        let t = self.world[side];
        if index < 0 {
            (self.views[side].shape, t)
        } else {
            let child = &self.children[side][index as usize];
            (child.shape, compose(&t, &child.transform))
        }
    }

    fn process(&self, a: i32, b: i32) {
        let (first, x) = self.body(0, a);
        let (second, y) = self.body(1, b);
        // Bullet's two filter callbacks deliberately use different
        // argument orders and run on different sides of getAabb.
        if b < 0 && self.filter.is_some_and(|accept| !accept(second, first)) {
            return;
        }
        let poses = Poses([x, y]);
        let lo = self.bounds(first, &poses.0[0]);
        let hi = self.bounds(second, &poses.0[1]);
        if b >= 0 && self.filter.is_some_and(|accept| !accept(first, second)) {
            return;
        }
        if !overlap(lo, hi, self.threshold, 0.) {
            return;
        }
        // A temporary closest-points query must never displace a
        // persistent algorithm or release its cached manifold.
        let temporary = self.threshold > 0.;
        let cached = if temporary {
            std::ptr::null_mut()
        } else {
            (self.api.lookup)(self.ctx, a, b)
        };
        let used = (self.api.dispatch)(self.ctx, a, b, &poses, cached, temporary);
        if temporary {
            (self.api.free)(self.ctx, used);
        }
    }

    fn cache(&self, refresh: bool) {
        let (ctx, api) = (self.ctx, self.api);
        let mut retired = Vec::new();
        for i in 0..(api.size)(ctx) {
            let (mut a, mut b) = (0, -1);
            let algo = (api.entry)(ctx, i, &mut a, &mut b);
            if algo.is_null() {
                continue;
            }
            if refresh {
                for j in 0..(api.collect)(ctx, algo) {
                    (api.refresh)(ctx, j);
                }
                continue;
            }
            let (first, x) = self.body(0, a);
            let (second, y) = self.body(1, b);
            let poses = Poses([x, y]);
            // A proximity query expands *both* cached children when
            // pruning a pair, but neither for a single compound.
            let extra = if b < 0 { 0. } else { self.threshold };
            if !overlap(
                self.bounds(first, &poses.0[0]),
                self.bounds(second, &poses.0[1]),
                extra,
                extra,
            ) {
                (api.free)(ctx, algo);
                if b < 0 {
                    (api.erase)(ctx, a, b)
                } else {
                    retired.push((a, b));
                }
            }
        }
        for (a, b) in retired {
            (api.erase)(ctx, a, b);
        }
    }

    unsafe fn visit(&self) {
        let [a, b] = self.views;
        if b.count >= 0 {
            let t = relative(&self.world[0], &self.world[1]);
            unsafe {
                dbvt::compound_pairs(a.root, b.root, &t, self.threshold, |i, j| {
                    self.process(i, j)
                })
            };
        } else if !a.root.is_null() {
            let t = Poses([relative(&self.world[0], &self.world[1]), self.world[1]]);
            let span = self.bounds(b.shape, &t.0[0]);
            let low = span[0].0.map(|x| x - self.threshold);
            let high = span[1].0.map(|x| x + self.threshold);
            unsafe { dbvt::compound_box(a.root, low, high, |i| self.process(i, -1)) };
        } else {
            for i in 0..a.count {
                self.process(i, -1);
            }
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_compound_collide(
    ctx: Handle,
    api: &CacheOps,
    views: &[View; 2],
    threshold: f32,
    filter: Option<Filter>,
) {
    // Child arrays and trees remain borrowed for the traversal. Dispatch
    // may recurse into another compound but cannot edit either topology.
    let collision = Collision {
        ctx,
        api,
        views,
        threshold,
        filter,
        children: from_fn(|i| unsafe { read_slice(views[i].list, views[i].count) }),
        world: from_fn(|i| unsafe { *views[i].pose }),
    };
    collision.cache(true);
    unsafe { collision.visit() };
    collision.cache(false);
}

#[cfg(test)]
#[test]
fn pair_pruning_has_a_wider_margin_than_first_contact() {
    let a = [vector(ZERO), vector([1.; 3])];
    let b = [vector([1.15, 0., 0.]), vector([2.; 3])];
    assert!(!overlap(a, b, 0.1, 0.));
    assert!(overlap(a, b, 0.1, 0.1));
    assert!(overlap(a, [a[1]; 2], 0., 0.));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr::{null, null_mut, without_provenance_mut};

    fn transform(origin: V) -> Transform {
        Transform {
            rows: IDENTITY.map(vector),
            origin: vector(origin),
        }
    }
    fn child(id: usize, x: f32) -> Child {
        Child {
            transform: transform([x, 0., 0.]),
            shape: without_provenance_mut(id),
            kind: 0,
            margin: 0.,
            node: null_mut(),
        }
    }
    #[derive(Default, Clone, Copy)]
    struct Leaf {
        index: i32,
        hi: V,
        updates: i32,
    }
    #[derive(Default)]
    struct Tree {
        leaves: [Leaf; 8],
        used: usize,
    }

    unsafe extern "C" fn query(_: Handle, t: &Transform, out: &mut Bounds) {
        *out = [
            vector(sub(t.origin.0, [1.; 3])),
            vector(add(t.origin.0, [1.; 3])),
        ];
    }
    unsafe extern "C" fn insert(raw: Handle, b: &Bounds, i: i32) -> Handle {
        let tree = raw.cast::<Tree>();
        unsafe {
            let slot = &raw mut (*tree).leaves[(*tree).used];
            (*tree).used += 1;
            (*slot).index = i;
            (*slot).hi = b[1].0;
            slot.cast()
        }
    }
    unsafe extern "C" fn update(_: Handle, p: Handle, b: &Bounds) {
        let slot = unsafe { &mut *p.cast::<Leaf>() };
        slot.hi = b[1].0;
        slot.updates += 1;
    }
    unsafe extern "C" fn remove(_: Handle, p: Handle) {
        unsafe { (*p.cast::<Leaf>()).index = -1 };
    }
    unsafe extern "C" fn reindex(p: Handle, i: i32) {
        unsafe { (*p.cast::<Leaf>()).index = i };
    }
    const OPS: TreeOps = TreeOps {
        bounds: query,
        insert,
        update,
        remove,
        reindex,
    };

    #[test]
    fn rebuilding_empty_and_nonempty_bounds_uses_child_local_coordinates() {
        let list = [child(1, 3.), child(2, -5.)];
        let mut b = [vector(ZERO); 2];
        unsafe {
            lich_shape_compound_recalc(query, null(), 0, &mut b);
            assert_eq!(b[0].0, [LARGE; 3]);
            assert_eq!(b[1].0, [-LARGE; 3]);
            lich_shape_compound_recalc(query, list.as_ptr(), 2, &mut b);
        }
        assert_eq!(b[0].0, [-6., -1., -1.]);
        assert_eq!(b[1].0, [4., 1., 1.]);
    }

    #[test]
    fn add_and_move_update_leaf_without_implicitly_rebuilding_cache() {
        let mut tree = Tree::default();
        let raw = (&raw mut tree).cast();
        let mut entry = child(1, 2.);
        let mut b = [vector([LARGE; 3]), vector([-LARGE; 3])];
        unsafe {
            lich_shape_compound_add(&OPS, raw, &mut entry, 0, &mut b);
            lich_shape_compound_update(&OPS, raw, &mut entry, &transform([4., 2., 8.]));
            lich_shape_compound_update(&OPS, raw, &raw mut entry, &raw const entry.transform);
        }
        assert_eq!(tree.used, 1);
        assert_eq!(tree.leaves[0].updates, 2);
        assert_eq!(tree.leaves[0].hi, [5., 3., 9.]);
        assert_eq!(b[1].0, [3., 1., 1.]);
    }

    #[test]
    fn pointer_removal_retains_revision_count_and_reindexes_only_surviving_nodes() {
        let mut tree = Tree::default();
        let raw = (&raw mut tree).cast();
        let mut list = [
            child(1, 1.),
            child(2, 2.),
            child(1, 3.),
            child(3, 4.),
            child(1, 5.),
        ];
        let mut revision = 6;
        let n = unsafe {
            lich_shape_compound_build(&OPS, raw, list.as_mut_ptr(), 5);
            lich_shape_compound_remove(
                &OPS,
                raw,
                list.as_mut_ptr(),
                5,
                -1,
                list[0].shape,
                &mut revision,
            )
        };
        assert_eq!(n, 2);
        assert_eq!(revision, 10);
        assert_eq!(list[0].transform.origin.0[0], 4.);
        assert_eq!(list[1].transform.origin.0[0], 2.);
        assert_eq!(tree.leaves.map(|p| p.index), [-1, 1, -1, 0, -1, 0, 0, 0]);
        let n = unsafe {
            lich_shape_compound_remove(
                &OPS,
                raw,
                list.as_mut_ptr(),
                n,
                1,
                null_mut(),
                &mut revision,
            )
        };
        assert_eq!((n, revision), (1, 11));
        assert_eq!(tree.leaves[1].index, -1);
    }

    #[test]
    fn scaling_shared_children_observes_prior_instances() {
        unsafe extern "C" fn get(p: Handle, v: &mut Vector) {
            *v = unsafe { *p.cast::<Vector>() };
        }
        unsafe extern "C" fn set(p: Handle, v: &Vector) {
            unsafe { *p.cast::<Vector>() = *v };
        }
        let mut shared = vector([1.; 3]);
        let mut list = [child(1, -3.), child(1, 4.)];
        for item in &mut list {
            item.shape = (&raw mut shared).cast();
        }
        unsafe {
            lich_shape_compound_scale(
                &OPS,
                null_mut(),
                list.as_mut_ptr(),
                2,
                &vector([1., 2., 3.]),
                &vector([2., 1., 9.]),
                get,
                set,
            );
        }
        assert_eq!(shared.0, [4., 0.25, 9.]);
        assert_eq!(list[0].transform.origin.0, [-6., 0., 0.]);
        assert_eq!(list[1].transform.origin.0, [8., 0., 0.]);
    }

    #[test]
    fn principal_axes_include_the_parallel_axis_term() {
        unsafe extern "C" fn inertia(_: Handle, mass: f32, v: &mut Vector) {
            *v = vector([mass; 3]);
        }
        let list = [child(1, -3.), child(2, 1.)];
        let masses = [1., 3.];
        let mut principal = transform([99.; 3]);
        let mut out = vector(ZERO);
        unsafe {
            lich_shape_compound_principal(
                inertia,
                list.as_ptr(),
                2,
                masses.as_ptr(),
                &mut principal,
                &mut out,
            );
        }
        assert_eq!(principal.origin.0, ZERO);
        assert_eq!(principal.rows.map(|r| r.0), IDENTITY);
        assert_eq!(out.0, [4., 16., 16.]);
    }

    #[test]
    fn jacobi_rotations_reconstruct_the_input_tensor() {
        let matrix = [[4., -0.1, 0.7], [-0.1, 7., 1.5], [0.7, 1.5, 12.]];
        let (basis, values) = diagonalize(matrix);
        let t = Transform {
            rows: basis.map(vector),
            origin: vector(ZERO),
        };
        let mut result = [ZERO; 3];
        accumulate(&mut result, &t, ZERO, 0., values);
        for (a, b) in result
            .into_iter()
            .flatten()
            .zip(matrix.into_iter().flatten())
        {
            assert!((a - b).abs() < 0.00001);
        }
        let (basis, _) = diagonalize([[1., 0.000001, 0.], [0.000001, 2., 0.], [0., 0., 3.]]);
        assert_ne!(basis[0][1], 0.);
    }
}
#[path = "compound_api.rs"]
pub(super) mod api;
#[path = "compound_collision.rs"]
pub(super) mod collision;
