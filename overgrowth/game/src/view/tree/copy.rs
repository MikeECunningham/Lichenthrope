//! Structural tree copies preserve iteration order, node colors and the order
//! of observable value lifetimes. Assignment recycles old storage one leaf at
//! a time. In particular, copying an empty source still retires old values.
use super::super::{lookup::Key, size};
use super::{COUNT, HEADER, LEFT, Ops, PARENT, PAYLOAD, Ptr, RIGHT, balance, link, null_mut};
use balance::set;

struct Recycle {
    root: Ptr,
    leaf: Ptr,
}

unsafe fn extreme(mut at: Ptr, side: usize) -> Ptr {
    unsafe {
        while !link(at, side).is_null() {
            at = link(at, side);
        }
        at
    }
}

impl Recycle {
    unsafe fn take(tree: Ptr) -> Self {
        unsafe {
            let root = link(tree, HEADER + PARENT);
            let mut leaf = root;
            if !root.is_null() {
                set(root, PARENT, null_mut());
                leaf = link(tree, HEADER + RIGHT);
                if !link(leaf, LEFT).is_null() {
                    leaf = link(leaf, LEFT);
                }
            }
            balance::reset(tree);
            Self { root, leaf }
        }
    }

    // Right-first postorder, using the old parent links as a stack. A
    // rightmost node in a red-black tree has at most one red left child.
    unsafe fn pop(&mut self) -> Ptr {
        unsafe {
            let node = self.leaf;
            if !node.is_null() {
                self.leaf = link(node, PARENT);
                if self.leaf.is_null() {
                    self.root = null_mut();
                } else if link(self.leaf, LEFT) == node {
                    set(self.leaf, LEFT, null_mut());
                } else {
                    set(self.leaf, RIGHT, null_mut());
                    let other = link(self.leaf, LEFT);
                    if !other.is_null() {
                        self.leaf = extreme(other, RIGHT);
                        if !link(self.leaf, LEFT).is_null() {
                            self.leaf = link(self.leaf, LEFT);
                        }
                    }
                }
            }
            node
        }
    }

    // Depth is bounded by twice log2(size + 1) for a valid tree.
    unsafe fn build(&mut self, ops: &Ops, from: Ptr, parent: Ptr) -> Ptr {
        unsafe {
            if from.is_null() {
                return null_mut();
            }
            let mut node = self.pop();
            let value = from.add(PAYLOAD);
            if node.is_null() {
                node = ops.make(value, null_mut());
            } else {
                let target = node.add(PAYLOAD);
                if let Some(destroy) = ops.destroy {
                    destroy(target);
                }
                (ops.construct.expect("tree node copy"))(target, value, null_mut());
            }
            node.cast::<u32>().write(from.cast::<u32>().read());
            set(node, PARENT, parent);
            for side in [RIGHT, LEFT] {
                set(node, side, self.build(ops, link(from, side), node));
            }
            node
        }
    }
}

unsafe fn initialize(dst: Ptr) {
    unsafe {
        dst.add(HEADER).cast::<u32>().write(0);
        balance::reset(dst);
    }
}

pub(crate) unsafe extern "C" fn move_init(dst: Ptr, src: Ptr) {
    unsafe {
        initialize(dst);
        balance::swap(dst, src);
    }
}

impl Ops {
    pub(crate) unsafe fn copy_init(&self, dst: Ptr, src: Ptr) {
        unsafe {
            initialize(dst);
            self.copy_assign(dst, src);
        }
    }

    pub(crate) unsafe fn copy_assign(&self, dst: Ptr, src: Ptr) -> Ptr {
        unsafe {
            if dst != src {
                let mut old = Recycle::take(dst);
                let end = dst.add(HEADER);
                let root = old.build(self, link(src, HEADER + PARENT), end);
                if !root.is_null() {
                    set(end, LEFT, extreme(root, LEFT));
                    set(end, RIGHT, extreme(root, RIGHT));
                    dst.add(COUNT).cast::<u64>().write(size(src));
                    set(end, PARENT, root);
                }
                self.drain(old.root);
            }
            dst
        }
    }
    pub(crate) unsafe fn move_assign(&self, dst: Ptr, src: Ptr) -> Ptr {
        unsafe {
            self.clear(dst);
            balance::swap(dst, src);
            dst
        }
    }

    pub(crate) unsafe fn int_range(&self, dst: Ptr, first: Ptr, last: Ptr) {
        unsafe {
            initialize(dst);
            self.integers(dst, first, last, false);
        }
    }

    // initializer_list<T> is a data word followed by an element count.
    pub(crate) unsafe fn list(&self, dst: Ptr, list: Ptr, kind: Key, stride: usize) {
        unsafe {
            initialize(dst);
            let data = list.cast::<Ptr>().read();
            let len = list.add(8).cast::<usize>().read();
            for i in 0..len {
                self.insert(
                    kind,
                    null_mut(),
                    dst,
                    data.add(i * stride),
                    null_mut(),
                    false,
                );
            }
        }
    }
}
