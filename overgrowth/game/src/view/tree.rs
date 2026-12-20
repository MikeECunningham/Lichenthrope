//! Borrowed, ordered traversal of map and set storage shared with the SDK.
//!
//! A cursor holds just the current node. Insertion and rebalancing can move a
//! node's links, so read links again on every increment. The header is a real
//! sentinel inside the container. Never follow it as a value or increment end.
//! The layout contract is checked alongside the native allocator in
//! `collections_abi.cpp`. Traversal and lookup borrow the current
//! keys without retaining any reference across a call back into gameplay.
use super::{Ptr, cursor};
#[path = "tree/balance.rs"]
pub(crate) mod balance;
#[path = "tree/lookup.rs"]
pub(crate) mod lookup;
#[path = "tree/mutation.rs"]
pub(crate) mod mutation;

const HEADER: usize = 8;
const PARENT: usize = 8;
const LEFT: usize = 16;
const RIGHT: usize = 24;
pub(super) const PAYLOAD: usize = 32;
const COUNT: usize = HEADER + PAYLOAD;

#[inline]
unsafe fn link(node: Ptr, offset: usize) -> Ptr {
    unsafe { node.add(offset).cast::<Ptr>().read() }
}

#[inline]
pub(crate) unsafe fn size(tree: Ptr) -> u64 {
    unsafe { tree.add(COUNT).cast::<u64>().read() }
}

#[inline]
pub(crate) unsafe fn empty(tree: Ptr) -> bool {
    unsafe { size(tree) == 0 }
}

#[inline]
pub(crate) unsafe fn begin(dst: Ptr, tree: Ptr) {
    unsafe { dst.cast::<Ptr>().write(link(tree, HEADER + LEFT)) }
}

#[inline]
pub(crate) unsafe fn end(dst: Ptr, tree: Ptr) {
    unsafe { dst.cast::<Ptr>().write(tree.add(HEADER)) }
}

pub(crate) use super::iter::{assign, copy, different, equal, init};

#[inline]
pub(crate) unsafe fn value(it: Ptr) -> Ptr {
    unsafe { cursor(it).add(PAYLOAD) }
}

/// Visit SDK map or set values in key order. The visitor may change a
/// mapped value but must not add, remove or move nodes in this tree.
pub(crate) unsafe fn visit(tree: Ptr, mut action: impl FnMut(Ptr)) {
    unsafe {
        let end = tree.add(HEADER);
        let mut item = link(end, LEFT);
        while item != end {
            action(item.add(PAYLOAD));
            item = successor(item);
        }
    }
}

/// Compare ordered key/value pairs without copying the keys.
/// Neither tree may be modified by the comparator.
pub(crate) unsafe fn same_by(a: Ptr, b: Ptr, mut equal: impl FnMut(Ptr, Ptr) -> bool) -> bool {
    unsafe {
        if size(a) != size(b) {
            return false;
        }
        let (mut left, mut right) = (link(a, HEADER + LEFT), link(b, HEADER + LEFT));
        while left != a.add(HEADER) {
            if !equal(left.add(PAYLOAD), right.add(PAYLOAD)) {
                return false;
            }
            left = successor(left);
            right = successor(right);
        }
        true
    }
}

pub(super) unsafe fn successor(mut node: Ptr) -> Ptr {
    unsafe {
        let right = link(node, RIGHT);
        if !right.is_null() {
            node = right;
            loop {
                let left = link(node, LEFT);
                if left.is_null() {
                    return node;
                }
                node = left;
            }
        }
        // Move up through right children. The root's parent is the header,
        // whose right link is the maximum. If the root *is* the maximum,
        // this loop reaches the header itself. Don't wrap back to the root.
        let mut up = link(node, PARENT);
        while link(up, RIGHT) == node {
            node = up;
            up = link(node, PARENT);
        }
        if link(node, RIGHT) == up { node } else { up }
    }
}

#[inline]
pub(crate) unsafe fn next(it: Ptr) -> Ptr {
    unsafe { it.cast::<Ptr>().write(successor(cursor(it))) }
    it
}

#[inline]
pub(crate) unsafe fn post(dst: Ptr, it: Ptr, _tag: i32) {
    unsafe {
        let previous = cursor(it);
        next(it);
        dst.cast::<Ptr>().write(previous);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr::null_mut;

    #[repr(C)]
    #[derive(Default)]
    struct Node {
        color: u64,
        parent: Ptr,
        left: Ptr,
        right: Ptr,
        key: u64,
    }

    #[repr(C)]
    #[derive(Default)]
    struct Map {
        comparator: u64,
        header: Node,
    }

    fn ordered(keys: &[usize]) {
        let mut nodes: [Node; 7] = Default::default();
        let mut map = Map::default();
        let tree: Ptr = (&raw mut map).cast();
        let header = unsafe { tree.add(HEADER).cast::<Node>() };
        let first = nodes.as_mut_ptr();
        let mut current: Ptr = null_mut();
        let mut finish: Ptr = null_mut();
        let mut previous: Ptr = null_mut();
        let it = (&raw mut current).cast();
        let last = (&raw mut finish).cast();
        let old = (&raw mut previous).cast();
        unsafe {
            // Construct arbitrary tree shapes without a foreign allocator. A
            // rotation only changes the links, so include unbalanced shapes too.
            for &i in keys {
                let n = first.add(i);
                (*n).key = i as u64;
                let mut parent = header;
                let mut slot = &raw mut (*header).parent;
                while !(*slot).is_null() {
                    parent = (*slot).cast::<Node>();
                    slot = if i < (*parent).key as usize {
                        &raw mut (*parent).left
                    } else {
                        &raw mut (*parent).right
                    };
                }
                (*n).parent = parent.cast();
                *slot = n.cast();
            }
            (*header).key = keys.len() as u64;
            (*header).left = if keys.is_empty() { header } else { first }.cast();
            (*header).right = if keys.is_empty() {
                header
            } else {
                first.add(keys.len() - 1)
            }
            .cast();
            end(last, tree);
            begin(it, tree);
            assert_eq!(size(tree), keys.len() as u64);
            assert_eq!(empty(tree), keys.is_empty());
            init(old);
            assert!(different(old, last));
            for i in 0..keys.len() {
                assert!(different(it, last));
                if i % 2 == 0 {
                    post(old, it, 0);
                } else {
                    assert_eq!(assign(old, it), old);
                    assert!(equal(old, it));
                    assert_eq!(next(it), it);
                }
                assert_eq!(value(old).cast::<u64>().read(), i as u64);
            }
            assert!(equal(it, last));
            copy(old, it);
            assert!(equal(old, last));
        }
    }

    #[test]
    fn inorder_independent_of_insertion_and_root() {
        fn permute(order: &mut [usize], start: usize) {
            if start == order.len() {
                ordered(order);
                return;
            }
            for i in start..order.len() {
                order.swap(start, i);
                permute(order, start + 1);
                order.swap(start, i);
            }
        }
        for count in 0..=7 {
            permute(&mut (0..count).collect::<Vec<_>>(), 0);
        }
    }
}
