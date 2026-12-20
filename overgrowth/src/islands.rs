// Altered Rust port of Bullet 2.89 btUnionFind, btAlignedObjectArray,
// btSimulationIslandManager and btSimulationIslandManagerMt.
// Copyright Erwin Coumans and contributors. See ../BULLET-LICENSE.txt.
//! Island IDs, batch composition and ordering of ties affect the order in
//! which the solver sees contacts. Mirror Bullet's path halving, pivot choice
//! and two-pass handling of sleeping bodies.

use std::ffi::c_void;
#[path = "island_api.rs"]
pub(super) mod api;

#[derive(Copy, Clone, PartialEq, Debug)]
#[repr(C)]
pub struct Element {
    parent: i32,
    // Used for tree size until the body's offset in the world is stored.
    index: i32,
}

fn root(tree: &mut [Element], mut i: usize) -> usize {
    while tree[i].parent as usize != i {
        let grandparent = tree[tree[i].parent as usize].parent;
        tree[i].parent = grandparent;
        i = grandparent as usize;
    }
    i
}

fn unite(tree: &mut [Element], a: i32, b: i32) {
    if a as usize >= tree.len() || b as usize >= tree.len() {
        return;
    }
    let from = root(tree, a as usize);
    let to = root(tree, b as usize);
    if from != to {
        // USE_PATH_COMPRESSION always links the first root under the second.
        tree[from].parent = to as i32;
        tree[to].index += tree[from].index;
    }
}

pub(super) fn quick_sort<T: Copy>(values: &mut [T], before: impl Fn(T, T) -> bool + Copy) {
    if values.len() < 2 {
        return;
    }
    let pivot = values[(values.len() - 1) / 2];
    let (mut i, mut end) = (0, values.len());
    while i < end {
        while before(values[i], pivot) {
            i += 1;
        }
        while before(pivot, values[end - 1]) {
            end -= 1;
        }
        if i < end {
            values.swap(i, end - 1);
            i += 1;
            end -= 1;
        }
    }
    quick_sort(&mut values[..end], before);
    quick_sort(&mut values[i..], before);
}

// All spans are borrowed from the calling world's btAlignedObjectArray.
// btUnionFind::sortIslands destructively switches from trees to body ranges.
// A zero-size btAlignedObjectArray has no allocation.
unsafe fn elements<'a>(data: *mut Element, count: usize) -> &'a mut [Element] {
    if count == 0 {
        return &mut [];
    }
    // SAFETY: C++ passes count contiguous btElements. No allocation or
    // mutation of this array from callbacks is allowed during this borrow.
    unsafe { std::slice::from_raw_parts_mut(data, count) }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_bt_union_reset(data: *mut Element, count: usize) {
    for i in 0..count {
        // Newly allocated storage can be uninitialized until reset.
        unsafe {
            data.add(i).write(Element {
                parent: i as i32,
                index: 1,
            })
        };
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_bt_unite(data: *mut Element, count: usize, a: i32, b: i32) {
    unite(unsafe { elements(data, count) }, a, b);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_bt_store_root(
    data: *mut Element,
    count: usize,
    at: usize,
    index: i32,
) -> i32 {
    let tree = unsafe { elements(data, count) };
    let id = root(tree, at) as i32;
    tree[at].index = index;
    id
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_bt_sort_islands(data: *mut Element, count: usize) {
    let tree = unsafe { elements(data, count) };
    for i in 0..count {
        tree[i].parent = root(tree, i) as i32;
    }
    quick_sort(tree, |a, b| a.parent < b.parent);
}

type Ptr = *mut c_void;

/// Clear the previous frame's ID-to-island table and place storage in
/// descending capacity order for the backwards best-fit scan. Stable IDs
/// and active-island order come from the union-find pass, never addresses.
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_bt_recycle_islands(
    lookup: *mut Ptr,
    slots: usize,
    allocated: *mut Ptr,
    count: usize,
    capacity: extern "C" fn(Ptr) -> i32,
) {
    if slots > 0 {
        // SAFETY: the native pool owns slots initialized by this pass.
        unsafe { lookup.write_bytes(0, slots) };
    }
    if count < 2 {
        return;
    }
    // Mirror Bullet's capacity sort, including how it permutes equal sizes.
    let entries = unsafe { std::slice::from_raw_parts_mut(allocated, count) };
    quick_sort(entries, |a, b| capacity(a) > capacity(b));
}

#[repr(C)]
struct JointTags {
    a: i32,
    b: i32,
}

impl JointTags {
    fn island(&self) -> i32 {
        if self.a >= 0 { self.a } else { self.b }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_bt_assign_joints(
    constraints: *const Ptr,
    count: i32,
    manager: Ptr,
    read: extern "C" fn(Ptr) -> JointTags,
    append: extern "C" fn(Ptr, i32, Ptr),
) {
    // Follow world insertion order. Both tags are negative on disabled
    // joints and on pairs of immovable objects with no simulation island.
    for i in 0..count {
        let joint = unsafe { *constraints.add(i as usize) };
        let id = read(joint).island();
        if id >= 0 {
            append(manager, id, joint);
        }
    }
}

type SolveIsland = extern "C" fn(Ptr, Ptr, Ptr);

#[unsafe(no_mangle)]
unsafe extern "C" fn lich_bt_solve_range(
    islands: *const Ptr,
    first: i32,
    end: i32,
    solver: Ptr,
    params: Ptr,
    solve: SolveIsland,
) {
    // Each scheduled range owns disjoint dynamic bodies. The scheduler
    // joins all workers before the native manager can recycle the buffer.
    for i in first..end {
        let island = unsafe { *islands.add(i as usize) };
        solve(solver, island, params);
    }
}

/// Return the first island for the worker pool. The optional large-island
/// solver handles a contiguous prefix only. The array is ordered by cost,
/// so searching for all qualifying islands would alter Bullet's dispatch.
#[unsafe(no_mangle)]
unsafe extern "C" fn lich_bt_dispatch_islands(
    islands: *const Ptr,
    count: i32,
    pool: Ptr,
    dedicated: Ptr,
    params: Ptr,
    parallel: bool,
    minimum: i32,
    manifolds: extern "C" fn(Ptr) -> i32,
    solve: SolveIsland,
) -> i32 {
    let mut first = 0;
    if !parallel {
        let solver = if dedicated.is_null() { pool } else { dedicated };
        unsafe { lich_bt_solve_range(islands, 0, count, solver, params, solve) };
        return count;
    }
    if !dedicated.is_null() {
        while first < count {
            let island = unsafe { *islands.add(first as usize) };
            if manifolds(island) < minimum {
                break;
            }
            solve(dedicated, island, params);
            first += 1;
        }
    }
    first
}
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Actor {
    tag: i32,
    state: i32,
}

const ACTIVE: i32 = 1;
const SLEEPING: i32 = 2;
const WANTS_SLEEP: i32 = 3;
const ALWAYS_AWAKE: i32 = 4;
const SIMULATION_DISABLED: i32 = 5;

fn groups(tree: &[Element]) -> impl Iterator<Item = &[Element]> {
    tree.chunk_by(|a, b| a.parent == b.parent)
}

fn settle(tree: &[Element], read: impl Fn(i32) -> Actor, mut write: impl FnMut(i32, i32)) {
    for group in groups(tree) {
        let id = group[0].parent;
        let sleeping = !group.iter().any(|e| {
            let actor = read(e.index);
            actor.tag == id && matches!(actor.state, ACTIVE | ALWAYS_AWAKE)
        });
        for e in group {
            let actor = read(e.index);
            if actor.tag != id {
                continue;
            }
            if sleeping {
                write(e.index, SLEEPING);
            } else if actor.state == SLEEPING {
                write(e.index, WANTS_SLEEP);
            }
        }
    }
}

type Read = extern "C" fn(Ptr, i32) -> Actor;

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_bt_settle(
    data: *mut Element,
    count: usize,
    objects: Ptr,
    read: Read,
    write: extern "C" fn(Ptr, i32, i32),
) {
    settle(
        unsafe { elements(data, count) },
        |i| read(objects, i),
        |i, state| write(objects, i, state),
    );
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_bt_add_bodies(
    data: *mut Element,
    count: usize,
    objects: Ptr,
    read: Read,
    manager: Ptr,
    allocate: extern "C" fn(Ptr, i32, i32) -> Ptr,
    push: extern "C" fn(Ptr, Ptr, i32),
) {
    for group in groups(unsafe { elements(data, count) }) {
        if group
            .iter()
            .any(|e| !matches!(read(objects, e.index).state, SLEEPING | SIMULATION_DISABLED))
        {
            let destination = allocate(manager, group[0].parent, group.len() as i32);
            for e in group {
                push(destination, objects, e.index);
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct Batch {
    bodies: i32,
    manifolds: i32,
    constraints: i32,
}
impl Batch {
    fn cost(self) -> i32 {
        self.bodies + 8 * self.manifolds + 4 * self.constraints
    }
    fn include(&mut self, other: Self) {
        self.bodies += other.bodies;
        self.manifolds += other.manifolds;
        self.constraints += other.constraints;
    }
}

fn merge<T: Copy>(
    items: &mut [T],
    minimum: i32,
    read: impl Fn(T) -> Batch + Copy,
    mut append: impl FnMut(T, Batch, &[T]),
) -> usize {
    quick_sort(items, |a, b| read(a).cost() > read(b).cost());
    let mut end = items.len();
    let Some(mut dest) = items.iter().position(|&i| read(i).cost() < minimum) else {
        return end;
    };
    while dest + 1 < end {
        let mut total = read(items[dest]);
        let mut start = end;
        loop {
            start -= 1;
            total.include(read(items[start]));
            if total.cost() >= minimum || start == dest + 1 {
                break;
            }
        }
        // Count from the back, append from the front. Reversing this loop
        // changes contact order for the sequential solver.
        append(items[dest], total, &items[start..end]);
        end = start;
        dest += 1;
    }
    end
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_bt_merge(
    data: *mut Ptr,
    count: usize,
    minimum: i32,
    read: extern "C" fn(Ptr) -> Batch,
    reserve: extern "C" fn(Ptr, Batch),
    append: extern "C" fn(Ptr, Ptr),
) -> usize {
    if count == 0 {
        return 0;
    }
    // SAFETY: active-island pointer storage stays allocated until return.
    let items = unsafe { std::slice::from_raw_parts_mut(data, count) };
    merge(
        items,
        minimum,
        |p| read(p),
        |dest, total, sources| {
            reserve(dest, total);
            for &source in sources {
                append(dest, source);
            }
        },
    )
}

#[repr(C)]
pub struct ContactPair {
    manifold: Ptr,
    a: Ptr,
    b: Ptr,
    count: i32,
}
type BodyInfo = extern "C" fn(Ptr) -> i32;

#[unsafe(no_mangle)]
pub extern "C" fn lich_bt_collect_contacts(
    dispatcher: Ptr,
    count: i32,
    skip_empty: bool,
    split: bool,
    out: Ptr,
    read: extern "C" fn(Ptr, i32) -> ContactPair,
    state: BodyInfo,
    flags: BodyInfo,
    activate: extern "C" fn(Ptr),
    responds: extern "C" fn(Ptr, Ptr, Ptr) -> i32,
    push: extern "C" fn(Ptr, Ptr),
) {
    const KINEMATIC: i32 = 2;
    const SENSOR: i32 = 4;
    for i in 0..count {
        let p = read(dispatcher, i);
        if (skip_empty && p.count == 0) || p.a.is_null() || p.b.is_null() {
            continue;
        }
        if state(p.a) == SLEEPING && state(p.b) == SLEEPING {
            continue;
        }
        // A moving platform can wake the other body before it is examined.
        for (platform, rider) in [(p.a, p.b), (p.b, p.a)] {
            if flags(platform) & (KINEMATIC | SENSOR) == KINEMATIC && state(platform) != SLEEPING {
                activate(rider);
            }
        }
        if split && responds(dispatcher, p.a, p.b) != 0 {
            push(out, p.manifold);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, PartialOrd, Ord, PartialEq, Eq)]
pub struct SortKey {
    island: i32,
    a: i32,
    b: i32,
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn lich_bt_process_islands(
    data: *mut Element,
    count: usize,
    contacts: *mut Ptr,
    n: usize,
    deterministic: bool,
    ctx: Ptr,
    key: extern "C" fn(Ptr, bool) -> SortKey,
    append: extern "C" fn(Ptr, i32) -> i32,
    finish: extern "C" fn(Ptr, i32, i32, i32, i32),
) {
    // SAFETY: the dispatcher owns the two disjoint buffers through this pass.
    // End the mutable borrow before a solver sees pointers into the list.
    if n > 1 {
        quick_sort(
            unsafe { std::slice::from_raw_parts_mut(contacts, n) },
            |x, y| key(x, deterministic) < key(y, deterministic),
        );
    }
    let mut cursor = 0;
    for group in groups(unsafe { elements(data, count) }) {
        let id = group[0].parent;
        let mut awake = false;
        for e in group {
            awake |= append(ctx, e.index) != 0;
        }
        let first = cursor;
        while cursor < n && key(unsafe { *contacts.add(cursor) }, false).island == id {
            cursor += 1;
        }
        finish(ctx, awake.into(), id, first as i32, (cursor - first) as i32);
    }
}

#[repr(C)]
pub struct SolverRange {
    start: i32,
    count: i32,
    immediate: i32,
    flush: i32,
}

// The serial solver batches by contact and joint count. Unlike the worker
// cost model it never counts bodies, and only flushes *above* the threshold.
fn solver_range(
    count: i32,
    id: i32,
    minimum: i32,
    pending: i32,
    contacts: i32,
    tag: impl Fn(i32) -> i32,
) -> SolverRange {
    if id < 0 {
        return SolverRange {
            start: 0,
            count,
            immediate: 1,
            flush: 0,
        };
    }
    let mut first = -1;
    let mut length = 0;
    for i in 0..count {
        if tag(i) == id {
            if first < 0 {
                first = i;
            }
            length += 1;
        }
    }
    SolverRange {
        start: first,
        count: length,
        immediate: (minimum <= 1).into(),
        flush: (pending + length + contacts > minimum).into(),
    }
}

#[path = "world_solver.rs"]
pub(super) mod world_solver;

#[derive(Debug, PartialEq)]
#[repr(C)]
pub struct Allocation {
    index: i32,
    capacity: i32,
    batch: i32,
}

fn allocation(
    n: i32,
    minimum: i32,
    queued: i32,
    free: i32,
    capacity: impl Fn(i32) -> i32,
) -> Allocation {
    let small = n < minimum;
    if small && queued >= 0 {
        return Allocation {
            index: -2,
            capacity: 0,
            batch: (queued + n < minimum).into(),
        };
    }
    let required = if small { minimum * 2 } else { n };
    // Search backwards so the smallest suitable free block is reused.
    // Leave a partial batch open when a large island intervenes.
    let found = (0..free)
        .rev()
        .find(|&i| capacity(i) >= required)
        .unwrap_or(-1);
    Allocation {
        index: found,
        capacity: required,
        batch: small.into(),
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn lich_bt_allocate_island(
    n: i32,
    minimum: i32,
    queued: i32,
    free: i32,
    source: Ptr,
    capacity: extern "C" fn(Ptr, i32) -> i32,
) -> Allocation {
    allocation(n, minimum, queued, free, |i| capacity(source, i))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn union_follows_argument_order_and_halves_paths() {
        let mut tree = (0..5)
            .map(|parent| Element { parent, index: 1 })
            .collect::<Vec<_>>();
        for i in 0..4 {
            unite(&mut tree, i, i + 1);
        }
        assert_eq!(tree[4].index, 5);
        assert_eq!(root(&mut tree, 0), 4);
        assert_eq!(
            tree.iter().map(|e| e.parent).collect::<Vec<_>>(),
            [2, 2, 4, 4, 4]
        );
        unite(&mut tree, -1, 2);
        assert_eq!(tree[4].index, 5);
    }

    #[test]
    fn equal_tags_follow_bullet_quicksort_swaps() {
        let mut keys = [0, 1, 2, 3];
        quick_sort(&mut keys, |_, _| false);
        assert_eq!(keys, [2, 3, 0, 1]);
    }

    #[test]
    fn sleep_and_wake_apply_per_island() {
        let tree = [0, 0, 2, 2]
            .into_iter()
            .enumerate()
            .map(|(index, parent)| Element {
                parent,
                index: index as i32,
            })
            .collect::<Vec<_>>();
        let mut changes = Vec::new();
        let states = [ALWAYS_AWAKE, SLEEPING, WANTS_SLEEP, SLEEPING];
        settle(
            &tree,
            |i| Actor {
                tag: tree[i as usize].parent,
                state: states[i as usize],
            },
            |i, state| changes.push((i, state)),
        );
        assert_eq!(changes, [(1, WANTS_SLEEP), (2, SLEEPING), (3, SLEEPING)]);
    }

    #[test]
    fn dedicated_solver_uses_only_the_large_prefix() {
        struct Island {
            contacts: i32,
            solver: i32,
        }
        extern "C" fn contacts(island: Ptr) -> i32 {
            unsafe { (*island.cast::<Island>()).contacts }
        }
        extern "C" fn solve(solver: Ptr, island: Ptr, _: Ptr) {
            unsafe { (*island.cast::<Island>()).solver = *solver.cast::<i32>() };
        }
        let mut values = [400, 250, 170, 270].map(|contacts| Island {
            contacts,
            solver: 0,
        });
        let entries = values
            .each_mut()
            .map(|p| std::ptr::from_mut(p).cast::<c_void>());
        let mut solver_ids = [1_i32, 2];
        let [pool, dedicated] = solver_ids
            .each_mut()
            .map(|p| std::ptr::from_mut(p).cast::<c_void>());
        let params = std::ptr::null_mut();
        unsafe {
            let start = lich_bt_dispatch_islands(
                entries.as_ptr(),
                4,
                pool,
                dedicated,
                params,
                true,
                250,
                contacts,
                solve,
            );
            assert_eq!(start, 2);
            lich_bt_solve_range(entries.as_ptr(), start, 4, pool, params, solve);
        }
        assert_eq!(values.map(|i| i.solver), [2, 2, 1, 1]);
    }

    #[test]
    fn parallel_batches_accumulate_from_back_then_append_forward() {
        let mut costs = [1, 5, 2, 8, 10, 3];
        let mut joined = vec![];
        let len = merge(
            &mut costs,
            10,
            |bodies| Batch {
                bodies,
                manifolds: 0,
                constraints: 0,
            },
            |dest, total, items| joined.push((dest, total.cost(), items.to_vec())),
        );
        assert_eq!(&costs[..len], &[10, 8, 5]);
        assert_eq!(joined, [(8, 11, vec![2, 1]), (5, 8, vec![3])]);
    }

    #[test]
    fn serial_batch_flush_is_strict() {
        let tags = [0, 1, 1, 3];
        let select = |pending| solver_range(4, 1, 5, pending, 2, |i| tags[i as usize]);
        let r = select(1);
        assert_eq!((r.start, r.count, r.immediate, r.flush), (1, 2, 0, 0));
        assert_eq!(select(2).flush, 1);
        assert_eq!(solver_range(4, -1, 20, 0, 0, |_| unreachable!()).count, 4);
    }

    #[test]
    fn worker_batches_prefer_last_suitable_capacity() {
        let sizes = [32, 16, 8, 2];
        let select = |n, queued| allocation(n, 8, queued, 4, |i| sizes[i as usize]);
        assert_eq!(
            select(2, -1),
            Allocation {
                index: 1,
                capacity: 16,
                batch: 1
            }
        );
        assert_eq!(select(8, 5).index, 2);
        assert_eq!(
            select(3, 5),
            Allocation {
                index: -2,
                capacity: 0,
                batch: 0
            }
        );
        assert_eq!(select(2, 5).batch, 1);
        assert_eq!(select(40, -1).index, -1);
    }
}
