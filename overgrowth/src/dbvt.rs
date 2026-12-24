// Bullet 2.89 btDbvt.cpp and btDbvt.h, copyright Erwin Coumans, Nathanael
// Presson and contributors. Altered Rust port, see ../BULLET-LICENSE.txt.
//! Dynamic bounding volume trees used by broadphase proxies and compound
//! shapes. The native pool owns every node. Only child ordinals determine
//! traversal order, so the allocator can place the nodes anywhere.

#[path = "dbvt_api.rs"]
pub(super) mod api;
#[path = "dbvt_rebuild.rs"]
mod rebuild;
#[path = "dbvt_stages.rs"]
pub(crate) mod stages;

use std::{ffi::c_void, mem::MaybeUninit, ptr};

#[repr(C)]
#[derive(Copy, Clone)]
pub(crate) struct Axis {
    pub(crate) v: [f32; 3],
    pub(crate) padding: MaybeUninit<f32>,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Volume {
    pub(crate) lo: Axis,
    pub(crate) hi: Axis,
}

impl Volume {
    fn contains(self, other: Self) -> bool {
        (0..3).all(|i| self.lo.v[i] <= other.lo.v[i] && self.hi.v[i] >= other.hi.v[i])
    }

    fn same(self, other: Self) -> bool {
        self.lo.v == other.lo.v && self.hi.v == other.hi.v
    }

    fn merged(self, other: Self) -> Self {
        let mut out = other;
        for i in 0..3 {
            if self.lo.v[i] < other.lo.v[i] {
                out.lo.v[i] = self.lo.v[i];
            }
            if self.hi.v[i] > other.hi.v[i] {
                out.hi.v[i] = self.hi.v[i];
            }
        }
        out
    }

    fn proximity(self, other: Self) -> f32 {
        let distance =
            |i: usize| ((self.lo.v[i] + self.hi.v[i]) - (other.lo.v[i] + other.hi.v[i])).abs();
        distance(0) + distance(1) + distance(2)
    }

    fn expand(&mut self, velocity: Option<[f32; 3]>, margin: Option<f32>) {
        if let Some(m) = margin {
            for i in 0..3 {
                self.lo.v[i] -= m;
                self.hi.v[i] += m;
            }
        }
        if let Some(velocity) = velocity {
            for (i, delta) in velocity.into_iter().enumerate() {
                if delta > 0.0 {
                    self.hi.v[i] += delta;
                } else {
                    self.lo.v[i] += delta;
                }
            }
        }
    }
}

type Link = *mut Node;
#[repr(C)]
pub struct Node {
    pub(crate) bounds: Volume,
    pub(crate) parent: Link,
    // child[0] aliases an opaque client payload on leaves. Only read that
    // slot after establishing that the second child is non-null.
    pub(crate) child: [Link; 2],
}

#[repr(C)]
pub struct Tree {
    root: Link,
    pool: *mut c_void,
    allocate: extern "C" fn(*mut c_void, Link) -> Link,
    recycle: extern "C" fn(*mut c_void, Link),
}

// SAFETY for these tree operations: Bullet holds exclusive access to this
// tree. Only internal nodes have children, both children point back to their
// parent, and each non-root has exactly one incoming edge. The two callbacks
// only manage pool storage. They never traverse or mutate a live branch.
unsafe fn side(n: Link) -> usize {
    unsafe { usize::from((*(*n).parent).child[1] == n) }
}

unsafe fn refit(n: Link) {
    unsafe {
        let [left, right] = (*n).child;
        (*n).bounds = (*left).bounds.merged((*right).bounds);
    }
}

impl Tree {
    unsafe fn insert(&mut self, mut target: Link, leaf: Link) {
        unsafe {
            if self.root.is_null() {
                self.root = leaf;
                (*leaf).parent = ptr::null_mut();
                return;
            }
            let bounds = (*leaf).bounds;
            while !(*target).child[1].is_null() {
                let [left, right] = (*target).child;
                // On equal distances Bullet selects the second child.
                target = if bounds.proximity((*left).bounds) < bounds.proximity((*right).bounds) {
                    left
                } else {
                    right
                };
            }
            let mut ancestor = (*target).parent;
            let mut branch = (self.allocate)(self.pool, ancestor);
            (*branch).bounds = bounds.merged((*target).bounds);
            if ancestor.is_null() {
                self.root = branch;
            } else {
                (*ancestor).child[side(target)] = branch;
            }
            (*branch).child = [target, leaf];
            (*target).parent = branch;
            (*leaf).parent = branch;
            while !ancestor.is_null() && !(*ancestor).bounds.contains((*branch).bounds) {
                refit(ancestor);
                branch = ancestor;
                ancestor = (*branch).parent;
            }
        }
    }

    unsafe fn detach(&mut self, leaf: Link) -> Link {
        unsafe {
            if leaf == self.root {
                self.root = ptr::null_mut();
                return self.root;
            }
            let parent = (*leaf).parent;
            let mut ancestor = (*parent).parent;
            let sibling = (*parent).child[1 - side(leaf)];
            if ancestor.is_null() {
                self.root = sibling;
            } else {
                (*ancestor).child[side(parent)] = sibling;
            }
            (*sibling).parent = ancestor;
            (self.recycle)(self.pool, parent);
            while !ancestor.is_null() {
                let old = (*ancestor).bounds;
                refit(ancestor);
                if old.same((*ancestor).bounds) {
                    return ancestor;
                }
                ancestor = (*ancestor).parent;
            }
            self.root
        }
    }

    unsafe fn update(&mut self, leaf: Link, volume: Option<Volume>, lookahead: i32) {
        unsafe {
            let mut target = self.detach(leaf);
            if lookahead < 0 {
                target = self.root;
            } else if !target.is_null() {
                for _ in 0..lookahead {
                    if (*target).parent.is_null() {
                        break;
                    }
                    target = (*target).parent;
                }
            }
            if let Some(bounds) = volume {
                (*leaf).bounds = bounds;
            }
            self.insert(target, leaf);
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_dbvt_insert(tree: &mut Tree, leaf: Link) {
    unsafe {
        tree.insert(tree.root, leaf);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_dbvt_remove(tree: &mut Tree, leaf: Link) {
    unsafe {
        tree.detach(leaf);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_dbvt_update(
    tree: &mut Tree,
    leaf: Link,
    lookahead: i32,
    volume: *mut Volume,
    conditional: bool,
    velocity: *const [f32; 3],
    margin: *const f32,
) -> bool {
    unsafe {
        let replacement = if volume.is_null() {
            None
        } else {
            let mut bounds = volume.read();
            if conditional {
                if (*leaf).bounds.contains(bounds) {
                    return false;
                }
                bounds.expand(velocity.as_ref().copied(), margin.as_ref().copied());
                volume.write(bounds);
            }
            Some(bounds)
        };
        tree.update(leaf, replacement, lookahead);
        true
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_dbvt_incremental(
    tree: &mut Tree,
    mut path: u32,
    passes: i32,
    leaves: i32,
) -> u32 {
    if tree.root.is_null() {
        return path;
    }
    for _ in 0..if passes < 0 { leaves } else { passes } {
        let mut node = tree.root;
        let mut bit = 0;
        unsafe {
            while !(*node).child[1].is_null() {
                // btDbvt::sort swaps internal storage slots by address,
                // exchanging bounds and relinking both children in their
                // original positions. Following the same structural path
                // directly selects the identical leaf without that swap.
                node = (*node).child[((path >> bit) & 1) as usize];
                bit = (bit + 1) & 31;
            }
            tree.update(node, None, -1);
        }
        path = path.wrapping_add(1);
    }
    path
}

impl Volume {
    fn intersects(self, other: Self) -> bool {
        (0..3).all(|i| self.lo.v[i] <= other.hi.v[i] && self.hi.v[i] >= other.lo.v[i])
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Pair(Link, Link);
impl Pair {
    pub(super) unsafe fn intersects(self) -> bool {
        unsafe { (*self.0).bounds.intersects((*self.1).bounds) }
    }
}

type Opaque = *mut c_void;

/// Preserve the persistent native stack and its exact push order. Emitting
/// the same pairs in a different order changes manifolds and warm starts.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_dbvt_pairs(
    tree: Opaque,
    a: Link,
    b: Link,
    policy: Opaque,
    resize: extern "C" fn(Opaque, i32) -> *mut Pair,
    emit: extern "C" fn(Opaque, Link, Link),
) {
    // SAFETY: the caller lends the broadphase tree's persistent stack.
    unsafe { pair_walk(a, b, |n| resize(tree, n), |x, y| emit(policy, x, y), None) };
}

use super::shapes::Transform;

fn transformed(mut b: Volume, t: &Transform, threshold: f32) -> Volume {
    let center = std::array::from_fn(|i| 0.5 * (b.hi.v[i] + b.lo.v[i]));
    let extent = std::array::from_fn(|i| 0.5 * (b.hi.v[i] - b.lo.v[i]));
    for i in 0..3 {
        let row = t.rows[i].0;
        let c = crate::collision::dot(center, row) + t.origin.0[i];
        let e = crate::collision::dot(extent, row.map(f32::abs));
        b.lo.v[i] = (c - e) - threshold;
        b.hi.v[i] = (c + e) + threshold;
    }
    b
}

unsafe fn compound_walk(
    a: Link,
    b: Link,
    transform: &Transform,
    threshold: f32,
    emit: impl FnMut(Link, Link),
) {
    // The local stack must be reentrant. A compound child can itself be
    // another compound, queried from inside the leaf callback.
    let mut local = [MaybeUninit::<Pair>::uninit(); 128];
    let mut extra = Vec::<MaybeUninit<Pair>>::new();
    let resize = |size: i32| {
        if size as usize <= local.len() {
            return local.as_mut_ptr().cast();
        }
        if extra.is_empty() {
            extra.extend_from_slice(&local);
        }
        extra.resize(size as usize, MaybeUninit::uninit());
        extra.as_mut_ptr().cast()
    };
    // SAFETY: both compound trees remain alive through synchronous callbacks.
    unsafe { pair_walk(a, b, resize, emit, Some((transform, threshold))) };
}

unsafe fn pair_walk(
    a: Link,
    b: Link,
    mut resize: impl FnMut(i32) -> *mut Pair,
    mut emit: impl FnMut(Link, Link),
    compound: Option<(&Transform, f32)>,
) {
    if a.is_null() || b.is_null() {
        return;
    }
    let mut capacity = 128;
    let mut stack = resize(capacity);
    let mut depth = 1;
    // SAFETY: storage is owned by the tree, resized only through resize.
    // The pair-cache callback receives two leaves and cannot rotate the tree.
    unsafe {
        stack.write(Pair(a, b));
        while depth > 0 {
            depth -= 1;
            let Pair(a, b) = stack.add(depth).read();
            if depth > capacity as usize - 4 {
                capacity *= 2;
                stack = resize(capacity);
            }
            let mut push = |x, y| {
                stack.add(depth).write(Pair(x, y));
                depth += 1;
            };
            let a_internal = !(*a).child[1].is_null();
            if a == b && compound.is_none() {
                if a_internal {
                    let [l, r] = (*a).child;
                    push(l, l);
                    push(r, r);
                    push(l, r);
                }
            } else if (*a).bounds.intersects(match compound {
                Some((t, margin)) => transformed((*b).bounds, t, margin),
                None => (*b).bounds,
            }) {
                match (a_internal, !(*b).child[1].is_null()) {
                    (true, true) => {
                        let [x, y] = (*a).child;
                        let [l, r] = (*b).child;
                        push(x, l);
                        push(y, l);
                        push(x, r);
                        push(y, r);
                    }
                    (true, false) => {
                        push((*a).child[0], b);
                        push((*a).child[1], b);
                    }
                    (false, true) => {
                        push(a, (*b).child[0]);
                        push(a, (*b).child[1]);
                    }
                    (false, false) => emit(a, b),
                }
            }
        }
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_dbvt_query(
    root: Link,
    bounds: &Volume,
    context: Opaque,
    emit: extern "C" fn(Opaque, Link),
) {
    let bounds = *bounds;
    // SAFETY: the world owns a stable tree during a query.
    unsafe {
        walk(
            root,
            |node| bounds.intersects(node),
            |leaf| emit(context, leaf),
        )
    };
}

// The sign bits come from the ray callback, as in btRayAabb2. A sweep
// expands the bounds by the reflected extents of the cast shape.
#[repr(C)]
pub struct Ray {
    from: [f32; 3],
    inverse: [f32; 3],
    signs: [u32; 3],
    limit: f32,
    min: [f32; 3],
    max: [f32; 3],
}
impl Ray {
    fn hits(&self, volume: Volume) -> bool {
        let slab = |i: usize| {
            let mut a = volume.lo.v[i] - self.max[i];
            let mut b = volume.hi.v[i] - self.min[i];
            if self.signs[i] != 0 {
                std::mem::swap(&mut a, &mut b);
            }
            (
                (a - self.from[i]) * self.inverse[i],
                (b - self.from[i]) * self.inverse[i],
            )
        };
        let (mut first, mut last) = slab(0);
        for i in 1..3 {
            let (a, b) = slab(i);
            if first > b || a > last {
                return false;
            }
            if a > first {
                first = a;
            }
            if b < last {
                last = b;
            }
        }
        first < self.limit && last > 0.
    }
}

// A compound leaf stores an integer index in the payload union. Read
// only that lane, since native reindexing can leave the high bytes stale.
unsafe fn compound_index(leaf: Link) -> i32 {
    unsafe { (&raw const (*leaf).child).cast::<i32>().read() }
}

pub(super) unsafe fn compound_pairs(
    a: Link,
    b: Link,
    relative: &Transform,
    margin: f32,
    mut emit: impl FnMut(i32, i32),
) {
    unsafe {
        compound_walk(a, b, relative, margin, |x, y| {
            emit(compound_index(x), compound_index(y))
        });
    }
}

pub(super) unsafe fn compound_box(
    root: Link,
    low: [f32; 3],
    high: [f32; 3],
    mut emit: impl FnMut(i32),
) {
    let axis = |v| Axis {
        v,
        padding: MaybeUninit::new(0.),
    };
    let bounds = Volume {
        lo: axis(low),
        hi: axis(high),
    };
    unsafe {
        walk(
            root,
            |b| bounds.intersects(b),
            |node| emit(compound_index(node)),
        )
    }
}

pub(super) unsafe fn compound_ray(
    root: Link,
    from: &[f32; 3],
    to: &[f32; 3],
    mut emit: impl FnMut(i32),
) {
    let mut inverse = [0.; 3];
    let mut signs = [0; 3];
    let limit = super::dispatcher::lich_bt_ray_setup(from, to, &mut inverse, &mut signs);
    let ray = Ray {
        from: *from,
        inverse,
        signs,
        limit,
        min: [0.; 3],
        max: [0.; 3],
    };
    unsafe {
        walk(root, |b| ray.hits(b), |node| emit(compound_index(node)));
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_dbvt_ray(
    root: Link,
    ray: &Ray,
    context: Opaque,
    emit: extern "C" fn(Opaque, Link),
) {
    // SAFETY: each callback borrows its tree and has its own stack, including
    // nested casts issued by the same thread during a callback.
    unsafe { walk(root, |bounds| ray.hits(bounds), |leaf| emit(context, leaf)) };
}

unsafe fn walk(root: Link, mut overlaps: impl FnMut(Volume) -> bool, mut visit: impl FnMut(Link)) {
    if root.is_null() {
        return;
    }
    let mut stack = [ptr::null_mut(); 128];
    let mut spill = Vec::new();
    stack[0] = root;
    let mut depth = 1;
    while depth != 0 {
        depth -= 1;
        let n = if depth < stack.len() {
            stack[depth]
        } else {
            spill.pop().unwrap()
        };
        // SAFETY: native query policy borrows a live tree for the call.
        unsafe {
            if overlaps((*n).bounds) {
                if (*n).child[1].is_null() {
                    visit(n);
                } else {
                    for child in (*n).child {
                        if depth < stack.len() {
                            stack[depth] = child;
                        } else {
                            spill.push(child);
                        }
                        depth += 1;
                    }
                }
            }
        }
    }
}

fn lich_dbvt_velocity(
    bounds: &Volume,
    next: &Volume,
    previous_min: &[f32; 3],
    previous_max: &[f32; 3],
    prediction: f32,
    out: &mut [f32; 3],
) -> bool {
    if !bounds.intersects(*next) {
        return false;
    }
    for i in 0..3 {
        let v = (previous_max[i] - previous_min[i]) * 0.5 * prediction;
        out[i] = if next.lo.v[i] - previous_min[i] < 0.0 {
            -v
        } else {
            v
        };
    }
    true
}

fn clean_pairs(
    mut length: i32,
    cursor: i32,
    new_pairs: i32,
    percentage: i32,
    mut test: impl FnMut(i32) -> Option<i32>,
) -> i32 {
    if length == 0 {
        return cursor;
    }
    let mut limit = length.min(new_pairs.max(length * percentage / 100));
    let mut i = 0;
    while i < limit {
        if let Some(after) = test((cursor + i) % length) {
            limit -= 1;
            length = after;
            if length == 0 {
                return 0;
            }
            // Removal swaps in the tail. Revisit this index.
        } else {
            i += 1;
        }
    }
    (cursor + limit) % length
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_dbvt_clean(
    context: Opaque,
    count: i32,
    cursor: i32,
    new_pairs: i32,
    percentage: i32,
    read: extern "C" fn(Opaque, i32) -> Pair,
    remove: extern "C" fn(Opaque, i32) -> i32,
) -> i32 {
    clean_pairs(count, cursor, new_pairs, percentage, |i| {
        let Pair(a, b) = read(context, i);
        // SAFETY: the callback returns current live proxy leaves. No reference
        // is retained when the pair cache removes or reorders a pair.
        if unsafe { (*a).bounds.intersects((*b).bounds) } {
            None
        } else {
            Some(remove(context, i))
        }
    })
}

// The world expands the current and predicted bounds separately before
// taking the union. Static level geometry is exempt from the overflow limit.
#[unsafe(no_mangle)]
pub extern "C" fn lich_bt_world_bounds(
    lo: &mut [f32; 3],
    hi: &mut [f32; 3],
    other_lo: &[f32; 3],
    other_hi: &[f32; 3],
    continuous: bool,
    threshold: f32,
    fixed: bool,
) -> bool {
    for i in 0..3 {
        lo[i] -= threshold;
        hi[i] += threshold;
        if continuous {
            let x = other_lo[i] - threshold;
            let y = other_hi[i] + threshold;
            if x < lo[i] {
                lo[i] = x;
            }
            if y > hi[i] {
                hi[i] = y;
            }
        }
    }
    let [x, y, z] = crate::collision::sub(*hi, *lo);
    fixed || x * x + y * y + z * z < 1e12
}

#[repr(C)]
pub struct Broadphase {
    scene: Opaque,
    optimize: extern "C" fn(Opaque, i32, i32),
    migrate: extern "C" fn(Opaque, i32) -> i32,
    collide: extern "C" fn(Opaque, i32),
    cleanup: extern "C" fn(Opaque),
    dynamic_leaves: i32,
    fixed_leaves: i32,
    dynamic_percent: i32,
    fixed_percent: i32,
    stage: i32,
    fixed_left: i32,
    deferred: i32,
    cleanup_due: i32,
    calls: u32,
    updates: u32,
    ratio: f32,
}

// btDbvtBroadphase::collide. Advance the two-stage list before checking
// which proxies have gone a full cycle without their AABB being updated.
#[unsafe(no_mangle)]
pub extern "C" fn lich_dbvt_collide(b: &mut Broadphase) {
    (b.optimize)(b.scene, 0, 1 + b.dynamic_leaves * b.dynamic_percent / 100);
    if b.fixed_left != 0 {
        let count = 1 + b.fixed_leaves * b.fixed_percent / 100;
        (b.optimize)(b.scene, 1, count);
        b.fixed_left = (b.fixed_left - count).max(0);
    }
    b.stage = (b.stage + 1) % 2;
    let fixed = (b.migrate)(b.scene, b.stage);
    if fixed >= 0 {
        b.fixed_left = fixed;
        b.cleanup_due = 1;
    }
    if b.deferred != 0 {
        (b.collide)(b.scene, 1);
        (b.collide)(b.scene, 0);
    }
    if b.cleanup_due != 0 {
        (b.cleanup)(b.scene);
    }
    b.ratio = if b.calls > 0 {
        b.updates as f32 / b.calls as f32
    } else {
        0.
    };
    b.updates /= 2;
    b.calls /= 2;
}

#[repr(C)]
pub struct ProxyUpdate {
    context: Opaque,
    wake: extern "C" fn(Opaque),
    move_leaf: extern "C" fn(Opaque, *const [f32; 3]) -> i32,
    restage: extern "C" fn(Opaque, i32),
    collide: extern "C" fn(Opaque, i32),
}

// Keep the previous and next bounds local. Waking a proxy frees its old leaf.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_dbvt_set_bounds(
    p: &ProxyUpdate,
    bounds: *const Volume,
    next: *const Volume,
    old_lo: *const [f32; 3],
    old_hi: *const [f32; 3],
    prediction: f32,
    fixed: bool,
    force: bool,
    defer: bool,
) {
    let changed = if fixed {
        (p.wake)(p.context);
        true
    } else {
        let mut delta = [0.; 3];
        // SAFETY: all four pointers are live up to the move_leaf callback.
        let moving = !force
            && unsafe {
                lich_dbvt_velocity(&*bounds, &*next, &*old_lo, &*old_hi, prediction, &mut delta)
            };
        let velocity = if moving {
            std::ptr::from_ref(&delta)
        } else {
            std::ptr::null()
        };
        (p.move_leaf)(p.context, velocity) != 0
    };
    // Even if the new AABB fits in the expanded leaf, it stays awake.
    (p.restage)(p.context, changed.into());
    if changed && !defer {
        (p.collide)(p.context, 1);
        (p.collide)(p.context, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cube(lo: f32, hi: f32) -> Volume {
        let axis = |x| Axis {
            v: [x; 3],
            padding: MaybeUninit::uninit(),
        };
        Volume {
            lo: axis(lo),
            hi: axis(hi),
        }
    }

    #[test]
    fn sleeping_leaf_transfer_preserves_exact_topology_and_proxy_bounds() {
        fn tree() -> api::Dbvt {
            let mut cell = MaybeUninit::uninit();
            unsafe {
                api::create(cell.as_mut_ptr());
                cell.assume_init()
            }
        }
        // Compare branch order, client identities, signed zeroes and parent
        // links with a separate remove/insert tree. Never compare allocations.
        unsafe fn same(left: &api::Dbvt, right: &api::Dbvt) {
            assert_eq!(left.leaves, right.leaves);
            let mut work = vec![(left.root, right.root)];
            while let Some((a, b)) = work.pop() {
                if a.is_null() || b.is_null() {
                    assert_eq!(a, b);
                    continue;
                }
                unsafe {
                    assert_eq!(
                        (*a).bounds.lo.v.map(f32::to_bits),
                        (*b).bounds.lo.v.map(f32::to_bits)
                    );
                    assert_eq!(
                        (*a).bounds.hi.v.map(f32::to_bits),
                        (*b).bounds.hi.v.map(f32::to_bits)
                    );
                    assert_eq!((*a).child[1].is_null(), (*b).child[1].is_null());
                    if (*a).child[1].is_null() {
                        assert_eq!((*a).child[0], (*b).child[0]);
                    } else {
                        for i in 0..2 {
                            assert_eq!((*(*a).child[i]).parent, a);
                            work.push(((*a).child[i], (*b).child[i]));
                        }
                    }
                }
            }
        }
        unsafe {
            let mut fast = [tree(), tree()];
            let mut reference = [tree(), tree()];
            for count in [1, 3, 97] {
                let mut leaves = Vec::new();
                for i in 0..count {
                    let x = ((i * 91) % 11) as f32;
                    let fat = cube(-1., x + 2.);
                    let exact = cube(-0., x + 1.);
                    let data = ptr::without_provenance_mut(i + 1);
                    let a = api::insert(&mut fast[0], &fat, data);
                    let b = api::insert(&mut reference[0], &fat, data);
                    leaves.push((a, b, data, exact));
                }
                for (a, b, data, exact) in leaves.into_iter().rev() {
                    api::settle(&mut fast, a, exact);
                    api::remove(&mut reference[0], b);
                    api::insert(&mut reference[1], &exact, data);
                    same(&fast[0], &reference[0]);
                    same(&fast[1], &reference[1]);
                }
            }
            for tree in fast.iter_mut().chain(reference.iter_mut()) {
                api::destroy(tree);
            }
        }
    }

    // Allocate identical trees from opposite ends of a contiguous pool.
    // Label storage by allocation sequence so the test detects a physical
    // slot swap even when it happens to preserve the leaf visit order.
    fn layout_trace(reverse: bool) -> Vec<usize> {
        const N: usize = 9;
        extern "C" fn allocate(pool: Opaque, parent: Link) -> Link {
            let available = unsafe { &mut *pool.cast::<Vec<Link>>() };
            let branch = available.pop().unwrap();
            unsafe { (*branch).parent = parent };
            branch
        }
        extern "C" fn recycle(pool: Opaque, branch: Link) {
            unsafe { (*pool.cast::<Vec<Link>>()).push(branch) };
        }
        let blank = |_| Node {
            bounds: cube(0., 1.),
            parent: ptr::null_mut(),
            child: [ptr::null_mut(); 2],
        };
        let mut storage: [Node; 2 * N - 1] = std::array::from_fn(blank);
        let mut slots = storage.each_mut().map(ptr::from_mut);
        if reverse {
            slots.reverse();
        }
        let (leaves, branches) = slots.split_at(N);
        let mut available = branches.iter().copied().rev().collect::<Vec<_>>();
        let mut tree = Tree {
            root: ptr::null_mut(),
            pool: (&raw mut available).cast(),
            allocate,
            recycle,
        };
        let label = |node: Link| slots.iter().position(|&p| p == node).unwrap();
        let mut trace = Vec::new();
        use super::super::shapes::vector;
        let identity = Transform {
            rows: std::array::from_fn(|i| {
                let mut axis = [0.; 3];
                axis[i] = 1.;
                vector(axis)
            }),
            origin: vector([0.; 3]),
        };
        // The storage and pool remain live throughout each synchronous call.
        unsafe {
            for &leaf in leaves {
                lich_dbvt_insert(&mut tree, leaf);
            }
            let mut path = u32::MAX - 3;
            for frame in 0..24 {
                let x = (frame % 5) as f32 * 0.25;
                tree.update(leaves[frame % N], Some(cube(x, x + 0.75)), -1);
                path = lich_dbvt_incremental(&mut tree, path, 3, N as i32);
                trace.push(label(tree.root));
                for &leaf in leaves {
                    let parent = (*leaf).parent;
                    assert!((*parent).child.contains(&leaf));
                    trace.push(label(parent));
                }
                let mut stack = [MaybeUninit::<Pair>::uninit(); 128];
                let mut log = Vec::<Pair>::new();
                pair_walk(
                    tree.root,
                    tree.root,
                    |_| stack.as_mut_ptr().cast(),
                    |a, b| log.push(Pair(a, b)),
                    None,
                );
                trace.push(log.len());
                // Compound children can share one shape's acceleration tree.
                compound_walk(tree.root, tree.root, &identity, 0., |a, b| {
                    log.push(Pair(a, b))
                });
                trace.push(log.len());
                for Pair(a, b) in log {
                    trace.extend([label(a), label(b)]);
                }
            }
        }
        trace
    }

    #[test]
    fn reversing_allocation_preserves_branches_broadphase_and_compound_visits() {
        assert_eq!(layout_trace(false), layout_trace(true));
    }

    #[test]
    fn expansion_includes_touches_and_preserves_motion_sign() {
        let mut bounds = cube(-1., 1.);
        assert!(bounds.intersects(cube(1., 2.)));
        bounds.expand(Some([-2., 0., 1.]), Some(0.125));
        assert_eq!(bounds.lo.v, [-3.125, -1.125, -1.125]);
        assert_eq!(bounds.hi.v, [1.125, 1.125, 2.125]);
        let mut v = [0.; 3];
        assert!(lich_dbvt_velocity(
            &bounds,
            &cube(-1., 1.),
            &[-2., 0., -1.],
            &[0., 4., 1.],
            0.25,
            &mut v
        ));
        assert_eq!(v, [0.25, -0.5, 0.25]);
        assert!(!lich_dbvt_velocity(
            &bounds,
            &cube(5., 6.),
            &[0.; 3],
            &[1.; 3],
            1.,
            &mut v
        ));
    }

    #[test]
    fn removal_checks_the_replacement_and_advances_the_cursor() {
        let mut indices = Vec::new();
        let cursor = clean_pairs(10, 8, 4, 10, |i| {
            indices.push(i);
            (indices.len() == 1).then_some(9)
        });
        assert_eq!((cursor, indices), (2, vec![8, 8, 0, 1]));
        assert_eq!(clean_pairs(1, 0, 1, 10, |_| Some(0)), 0);
    }

    #[test]
    fn moving_bounds_and_static_size_exemption() {
        let (mut lo, mut hi) = ([0.; 3], [1.; 3]);
        assert!(lich_bt_world_bounds(
            &mut lo, &mut hi, &[-3.; 3], &[-2.; 3], true, 0.25, false
        ));
        assert_eq!((lo, hi), ([-3.25; 3], [1.25; 3]));
        hi[0] = 1e6;
        assert!(!lich_bt_world_bounds(
            &mut lo, &mut hi, &[0.; 3], &[0.; 3], false, 0., false
        ));
        assert!(lich_bt_world_bounds(
            &mut lo, &mut hi, &[0.; 3], &[0.; 3], false, 0., true
        ));
    }

    #[test]
    fn broadphase_cast_extends_bounds_and_excludes_endpoint() {
        let mut r = Ray {
            from: [0., 0., 4.],
            inverse: [1e18, 1e18, -1.],
            signs: [0, 0, 1],
            limit: 3.,
            min: [0.; 3],
            max: [0.; 3],
        };
        assert!(!r.hits(cube(-1., 1.)));
        r.min[2] = -0.5;
        assert!(r.hits(cube(-1., 1.)));
        r.from[0] = 2.;
        assert!(!r.hits(cube(-1., 1.)));
    }
}
#[path = "broadphase.rs"]
pub(in crate::physics) mod broadphase;

#[cfg(feature = "game")]
#[path = "dbvt_checkpoint.rs"]
pub(super) mod checkpoint;

/// Return only the dynamic and fixed roots. They expire when the world
/// updates, so callers must finish their traversal before stepping physics.
pub(super) unsafe fn ray_roots(world: *const broadphase::World) -> [*const Node; 2] {
    unsafe { [(*world).trees[0].root, (*world).trees[1].root] }
}
