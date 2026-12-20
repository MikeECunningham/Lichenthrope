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
// btDbvt implementation by Nathanael Presson
//! Altered Rust translation of btDbvt rebuilds and depth-first traversal.
//! Buckets and node numbers always derive from traversal order. The allocator
//! can return different addresses without changing the order of queries.

use super::{Link, Tree, Volume};
use std::{ffi::c_void, ptr};
type Opaque = *mut c_void;

impl Volume {
    fn cost(self) -> f32 {
        let [x, y, z] = crate::collision::sub(self.hi.v, self.lo.v);
        x * y * z + x + y + z
    }
    fn center(self, i: usize) -> f32 {
        (self.lo.v[i] + self.hi.v[i]) * 0.5
    }
}

impl Tree {
    // Both clear and optimize release internal nodes in post-order. Keep
    // leaves at the same addresses during an optimization, since external
    // proxies still own handles to those leaf nodes.
    unsafe fn drain(&mut self, keep: bool) -> Vec<Link> {
        let mut leaves = Vec::new();
        if self.root.is_null() {
            return leaves;
        }
        let mut work = vec![(self.root, false)];
        while let Some((node, visited)) = work.pop() {
            unsafe {
                if visited {
                    (self.recycle)(self.pool, node);
                } else if (*node).child[1].is_null() {
                    if keep {
                        (*node).parent = ptr::null_mut();
                        leaves.push(node);
                    } else {
                        (self.recycle)(self.pool, node);
                    }
                } else {
                    work.push((node, true));
                    work.push(((*node).child[1], false));
                    work.push(((*node).child[0], false));
                }
            }
        }
        self.root = ptr::null_mut();
        leaves
    }

    unsafe fn bottom_up(&self, nodes: &mut [Link]) -> Link {
        unsafe {
            for n in (2..=nodes.len()).rev() {
                let mut best = f32::MAX;
                let mut pair = [0, 1];
                for i in 0..n {
                    for j in i + 1..n {
                        let cost = (*nodes[i]).bounds.merged((*nodes[j]).bounds).cost();
                        if cost < best {
                            best = cost;
                            pair = [i, j];
                        }
                    }
                }
                let [i, j] = pair;
                let parent = (self.allocate)(self.pool, ptr::null_mut());
                (*parent).child = [nodes[i], nodes[j]];
                (*nodes[i]).parent = parent;
                (*nodes[j]).parent = parent;
                super::refit(parent);
                nodes[i] = parent;
                nodes[j] = nodes[n - 1];
            }
        }
        nodes[0]
    }

    unsafe fn rebuild(&mut self, threshold: usize) {
        let mut nodes = unsafe { self.drain(true) };
        if nodes.is_empty() {
            return;
        }
        // Explicit stack also handles deeply skewed trees. Allocate parents
        // before their left and right subtrees, as in btDbvt::topdown.
        let mut work = vec![(nodes.as_mut_slice(), ptr::null_mut::<super::Node>(), 0usize)];
        while let Some((part, parent, side)) = work.pop() {
            unsafe {
                let node = if part.len() <= threshold {
                    let root = self.bottom_up(part);
                    (*root).parent = parent;
                    root
                } else {
                    let mut bounds = (*part[0]).bounds;
                    for &p in &part[1..] {
                        bounds = bounds.merged((*p).bounds);
                    }
                    let split = partition(part, bounds);
                    let branch = (self.allocate)(self.pool, parent);
                    (*branch).bounds = bounds;
                    let (left, right) = part.split_at_mut(split);
                    work.push((right, branch, 1));
                    work.push((left, branch, 0));
                    branch
                };
                if parent.is_null() {
                    self.root = node;
                } else {
                    (*parent).child[side] = node;
                }
            }
        }
    }
}

unsafe fn partition(nodes: &mut [Link], bounds: Volume) -> usize {
    let left =
        |node: Link, axis: usize| unsafe { (*node).bounds.center(axis) <= bounds.center(axis) };
    let count = nodes.len();
    let mut score = count;
    let mut axis = None;
    for i in 0..3 {
        let a = nodes.iter().filter(|&&p| left(p, i)).count();
        let diff = a.abs_diff(count - a);
        if diff < score {
            score = diff;
            axis = Some(i);
        }
    }
    // Equal centers use the same deliberately off-center partition.
    let Some(axis) = axis else {
        return count / 2 + 1;
    };
    let (mut start, mut end) = (0, count);
    loop {
        while start < end && left(nodes[start], axis) {
            start += 1;
        }
        while start < end && !left(nodes[end - 1], axis) {
            end -= 1;
        }
        if start == end {
            return start;
        }
        end -= 1;
        nodes.swap(start, end);
        start += 1;
    }
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_dbvt_rebuild(tree: &mut Tree, threshold: i32) {
    // A top-down threshold below 3 can yield an empty partition. The native
    // debug build also requires a strictly larger threshold than 2.
    unsafe { tree.rebuild(threshold.max(3) as usize) }
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_dbvt_release(tree: &mut Tree) {
    unsafe {
        tree.drain(false);
    }
}

#[repr(C)]
#[derive(Default)]
pub(super) struct Stats {
    pub(super) depth: i32,
    pub(super) count: i32,
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_dbvt_stats(
    root: Link,
    out: Opaque,
    append: Option<extern "C" fn(Opaque, Link)>,
) -> Stats {
    let mut stats = Stats::default();
    if root.is_null() {
        return stats;
    }
    let mut work = vec![(root, 1)];
    while let Some((node, depth)) = work.pop() {
        unsafe {
            if (*node).child[1].is_null() {
                stats.count += 1;
                stats.depth = stats.depth.max(depth);
                if let Some(record) = append {
                    record(out, node);
                }
            } else {
                work.push(((*node).child[1], depth + 1));
                work.push(((*node).child[0], depth + 1));
            }
        }
    }
    stats
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_dbvt_write(
    root: Link,
    writer: Opaque,
    prepare: extern "C" fn(Opaque, Link, i32),
    write: extern "C" fn(Opaque, Link, i32, i32, i32, i32),
) {
    // Build each index once. Searching the tree by address again for
    // every parent and both children made the original writer quadratic.
    let mut records = Vec::<(Link, i32, [i32; 2])>::new();
    if !root.is_null() {
        let mut work = vec![(root, -1i32, 0usize)];
        while let Some((node, parent, side)) = work.pop() {
            let id = records.len() as i32;
            records.push((node, parent, [-1; 2]));
            if parent >= 0 {
                records[parent as usize].2[side] = id;
            }
            unsafe {
                if !(*node).child[1].is_null() {
                    work.push(((*node).child[1], id, 1));
                    work.push(((*node).child[0], id, 0));
                }
            }
        }
    }
    prepare(writer, root, records.len() as i32);
    for (index, (node, parent, [a, b])) in records.into_iter().enumerate() {
        write(writer, node, index as i32, parent, a, b);
    }
}

#[unsafe(no_mangle)]
pub(super) unsafe extern "C" fn lich_dbvt_clone(
    source: Link,
    dest: &mut Tree,
    context: Opaque,
    leaf: extern "C" fn(Opaque, Link),
) -> i32 {
    if source.is_null() {
        return 0;
    }
    let mut count = 0;
    let mut work = vec![(source, ptr::null_mut::<super::Node>())];
    while let Some((original, parent)) = work.pop() {
        let copy = (dest.allocate)(dest.pool, parent);
        unsafe {
            (*copy).bounds = (*original).bounds;
            if parent.is_null() {
                dest.root = copy;
            } else {
                // Bullet uses the pending stack length's low bit as its
                // child slot, and visits the right subtree first.
                (*parent).child[work.len() & 1] = copy;
            }
            if (*original).child[1].is_null() {
                (*copy).child = (*original).child;
                leaf(context, copy);
                count += 1;
            } else {
                work.push(((*original).child[0], copy));
                work.push(((*original).child[1], copy));
            }
        }
    }
    count
}
