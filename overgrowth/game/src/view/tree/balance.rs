//! Red-black insertion and removal at the C++ storage boundary. Reconnect
//! nodes instead of moving their contents. In particular, an iterator to
//! the successor survives erasing a node with two children.
use super::{COUNT, HEADER, LEFT, PARENT, Ptr, RIGHT, link, successor};
use std::ptr::null_mut;

const RED: u32 = 0;
const BLACK: u32 = 1;

fn other(side: usize) -> usize {
    LEFT + RIGHT - side
}
unsafe fn color(node: Ptr) -> u32 {
    if node.is_null() {
        BLACK
    } else {
        unsafe { node.cast::<u32>().read() }
    }
}
unsafe fn paint(node: Ptr, color: u32) {
    if !node.is_null() {
        unsafe { node.cast::<u32>().write(color) }
    }
}
pub(super) unsafe fn set(node: Ptr, offset: usize, value: Ptr) {
    unsafe { node.add(offset).cast::<Ptr>().write(value) }
}
unsafe fn connect(node: Ptr, side: usize, child: Ptr) {
    unsafe {
        set(node, side, child);
        if !child.is_null() {
            set(child, PARENT, node);
        }
    }
}
unsafe fn side(parent: Ptr, child: Ptr) -> usize {
    if unsafe { link(parent, LEFT) } == child {
        LEFT
    } else {
        RIGHT
    }
}
unsafe fn replace(end: Ptr, old: Ptr, new: Ptr) {
    unsafe {
        let up = link(old, PARENT);
        connect(up, if up == end { PARENT } else { side(up, old) }, new);
    }
}
// Raise the child on 'promote', putting its inside subtree under 'pivot'.
unsafe fn rotate(end: Ptr, pivot: Ptr, promote: usize) {
    unsafe {
        let child = link(pivot, promote);
        let inside = other(promote);
        connect(pivot, promote, link(child, inside));
        replace(end, pivot, child);
        connect(child, inside, pivot);
    }
}

pub(super) unsafe fn insert(tree: Ptr, mut up: Ptr, side_to_fill: usize, mut node: Ptr) {
    unsafe {
        let end = tree.add(HEADER);
        set(node, LEFT, null_mut());
        set(node, RIGHT, null_mut());
        paint(node, RED);
        if up == end {
            connect(end, PARENT, node);
            set(end, LEFT, node);
            set(end, RIGHT, node);
        } else {
            connect(up, side_to_fill, node);
            if link(end, side_to_fill) == up {
                set(end, side_to_fill, node);
            }
        }
        while up != end && color(up) == RED {
            let grand = link(up, PARENT);
            let branch = side(grand, up);
            let uncle = link(grand, other(branch));
            if color(uncle) == RED {
                paint(uncle, BLACK);
                paint(up, BLACK);
                paint(grand, RED);
                node = grand;
                up = link(node, PARENT);
                continue;
            }
            if link(up, other(branch)) == node {
                rotate(end, up, other(branch));
                up = node;
            }
            paint(up, BLACK);
            paint(grand, RED);
            rotate(end, grand, branch);
            break;
        }
        paint(link(end, PARENT), BLACK);
        *tree.add(COUNT).cast::<u64>() += 1;
    }
}

// Lift the missing black level until a red node absorbs it or a rotation
// restores both subtree heights. A null leaf needs an explicit parent.
unsafe fn repair(end: Ptr, mut up: Ptr, mut node: Ptr) {
    unsafe {
        while node != link(end, PARENT) && color(node) == BLACK {
            let near = side(up, node);
            let far = other(near);
            let mut sibling = link(up, far);
            if color(sibling) == RED {
                paint(sibling, BLACK);
                paint(up, RED);
                rotate(end, up, far);
                sibling = link(up, far);
            }
            if color(link(sibling, near)) == BLACK && color(link(sibling, far)) == BLACK {
                paint(sibling, RED);
                node = up;
                up = link(node, PARENT);
                continue;
            }
            if color(link(sibling, far)) == BLACK {
                paint(link(sibling, near), BLACK);
                paint(sibling, RED);
                rotate(end, sibling, near);
                sibling = link(up, far);
            }
            paint(sibling, color(up));
            paint(up, BLACK);
            paint(link(sibling, far), BLACK);
            rotate(end, up, far);
            return;
        }
        paint(node, BLACK);
    }
}

pub(super) unsafe fn detach(tree: Ptr, node: Ptr) -> Ptr {
    unsafe {
        let end = tree.add(HEADER);
        let next = successor(node);
        let left = link(node, LEFT);
        let right = link(node, RIGHT);
        if link(end, LEFT) == node {
            set(end, LEFT, next);
        }
        if link(end, RIGHT) == node {
            // A maximum has no right branch. In a red-black tree its
            // only possible left child is a red leaf, hence its predecessor.
            set(
                end,
                RIGHT,
                if left.is_null() {
                    link(node, PARENT)
                } else {
                    left
                },
            );
        }
        let up;
        let child;
        let removed;
        if left.is_null() || right.is_null() {
            child = if left.is_null() { right } else { left };
            up = link(node, PARENT);
            removed = color(node);
            replace(end, node, child);
        } else {
            child = link(next, RIGHT);
            removed = color(next);
            if next == right {
                up = next;
            } else {
                up = link(next, PARENT);
                connect(up, LEFT, child);
                connect(next, RIGHT, right);
            }
            replace(end, node, next);
            connect(next, LEFT, left);
            paint(next, color(node));
        }
        if removed == BLACK {
            repair(end, up, child);
        }
        next
    }
}

pub(super) unsafe fn reset(tree: Ptr) {
    unsafe {
        let end = tree.add(HEADER);
        set(end, PARENT, null_mut());
        set(end, LEFT, end);
        set(end, RIGHT, end);
        tree.add(COUNT).cast::<u64>().write(0);
    }
}

/// These specializations use the same stateless comparator and allocator.
/// After exchanging the header links, every nonempty root must refer back
/// to its new sentinel. Empty sentinels instead point to themselves.
pub(crate) unsafe extern "C" fn swap(a: Ptr, b: Ptr) {
    if a == b {
        return;
    }
    unsafe {
        std::ptr::swap_nonoverlapping(a.add(HEADER + PARENT), b.add(HEADER + PARENT), 32);
        for tree in [a, b] {
            let end = tree.add(HEADER);
            let root = link(end, PARENT);
            if root.is_null() {
                reset(tree);
            } else {
                set(root, PARENT, end);
            }
        }
    }
}
