//! Allocator-compatible red-black tree owners. Native operations only
//! construct or destroy a single key/value. All comparison, insertion,
//! erasure, rebalancing and destruction order is decided on this side.
use super::{COUNT, HEADER, LEFT, PARENT, PAYLOAD, Ptr, RIGHT, balance, link, lookup::Key};
use lichenthrope_storage::allocate;
use lichenthrope_storage::release as deallocate;
use std::ptr::null_mut;

#[path = "copy.rs"]
mod copy;
pub(crate) use copy::move_init;

#[repr(C)]
pub(crate) struct Ops {
    size: usize,
    mapped: usize,
    construct: Option<unsafe extern "C" fn(Ptr, Ptr, Ptr)>,
    destroy: Option<unsafe extern "C" fn(Ptr)>,
}

const _: () = assert!(size_of::<Ops>() == 32);

impl Ops {
    /// Destroy a set or map with a plain payload of at most eight bytes,
    /// e.g. an object ID, a pair of indices or an integer tally.
    pub(crate) unsafe fn free_words(tree: Ptr) {
        let layout = Self {
            size: 40,
            mapped: 0,
            construct: None,
            destroy: None,
        };
        unsafe { layout.free(tree) }
    }

    /// Layout for nodes whose key and value require no destruction.
    pub(crate) const fn trivial(
        size: usize,
        mapped: usize,
        construct: unsafe extern "C" fn(Ptr, Ptr, Ptr),
    ) -> Self {
        assert!(size > PAYLOAD + mapped);
        Self {
            size,
            mapped,
            construct: Some(construct),
            destroy: None,
        }
    }

    /// Layout of an owning map node with the payload after the tree links.
    /// The constructor copies a pair. It is also used for each recycled node.
    pub(crate) const fn owned(
        size: usize,
        mapped: usize,
        construct: unsafe extern "C" fn(Ptr, Ptr, Ptr),
        destroy: unsafe extern "C" fn(Ptr),
    ) -> Self {
        assert!(size > PAYLOAD + mapped);
        Self {
            size,
            mapped,
            construct: Some(construct),
            destroy: Some(destroy),
        }
    }

    unsafe fn make(&self, a: Ptr, b: Ptr) -> Ptr {
        unsafe {
            let node = allocate(self.size);
            (self.construct.expect("tree node constructor"))(node.add(PAYLOAD), a, b);
            node
        }
    }
    unsafe fn dispose(&self, node: Ptr) {
        unsafe {
            if let Some(drop) = self.destroy {
                drop(node.add(PAYLOAD));
            }
            deallocate(node, self.size);
        }
    }

    /// Bounds-checked access. An invalid access is fatal, as an uncaught
    /// out_of_range would be. Never unwind through the language boundary.
    pub(crate) unsafe fn at(&self, kind: Key, tree: Ptr, key: Ptr) -> Ptr {
        unsafe {
            let found = kind.search(tree, key);
            assert_ne!(found, tree.add(HEADER), "map::at key not present");
            found.add(PAYLOAD + self.mapped)
        }
    }

    // operator[] default-constructs only for an absent key. Preserve the
    // caller's rvalue when a hit needs no insertion.
    pub(crate) unsafe fn access(&self, kind: Key, tree: Ptr, key: Ptr) -> Ptr {
        unsafe { self.entry(kind, tree, key).0 }
    }

    /// Return the mapped value and whether this call inserted it. Callers
    /// supplying defaults need only one walk of the tree, including on a miss.
    #[inline]
    pub(crate) unsafe fn entry(&self, kind: Key, tree: Ptr, key: Ptr) -> (Ptr, bool) {
        unsafe {
            let (found, parent, side) = kind.locate(tree, key);
            if found != tree.add(HEADER) {
                return (found.add(PAYLOAD + self.mapped), false);
            }
            let node = self.make(key, null_mut());
            balance::insert(tree, parent, side, node);
            (node.add(PAYLOAD + self.mapped), true)
        }
    }

    /// Multimap insertion goes just after every equivalent key. Following
    /// the right link on equality preserves the relative order of bindings
    /// even when a red-black rotation subsequently changes the parent.
    pub(crate) unsafe fn append_equal(&self, kind: Key, tree: Ptr, key: Ptr, value: Ptr) {
        unsafe {
            self.insert_ordered(tree, key, value, |item| kind.order(item, key).is_gt());
        }
    }

    /// Insert at the upper bound and return the new stable node handle.
    /// The comparison borrows a live payload only until it chooses a child.
    pub(crate) unsafe fn insert_ordered(
        &self,
        tree: Ptr,
        key: Ptr,
        value: Ptr,
        before: impl Fn(Ptr) -> bool,
    ) -> Ptr {
        unsafe {
            let mut parent = tree.add(HEADER);
            let mut side = LEFT;
            let mut node = link(parent, PARENT);
            while !node.is_null() {
                parent = node;
                side = if before(node.add(PAYLOAD)) {
                    LEFT
                } else {
                    RIGHT
                };
                node = link(node, side);
            }
            let added = self.make(key, value);
            balance::insert(tree, parent, side, added);
            added
        }
    }

    /// Set insertion and map insertion of an exact value_type may look up
    /// the key in the supplied value. A converting insertion or emplace must
    /// build its candidate first and dispose of it on a duplicate.
    pub(crate) unsafe fn insert(
        &self,
        kind: Key,
        out: Ptr,
        tree: Ptr,
        a: Ptr,
        b: Ptr,
        eager: bool,
    ) {
        unsafe {
            let candidate = if eager { self.make(a, b) } else { null_mut() };
            let query = if eager { candidate.add(PAYLOAD) } else { a };
            let (mut found, parent, side) = kind.locate(tree, query);
            let added = found == tree.add(HEADER);
            if added {
                found = if eager { candidate } else { self.make(a, b) };
                balance::insert(tree, parent, side, found);
            } else if eager {
                self.dispose(candidate);
            }
            if !out.is_null() {
                out.cast::<Ptr>().write(found);
                out.add(8).cast::<bool>().write(added);
            }
        }
    }

    // A standard range-insert takes copies and preserves existing values.
    pub(crate) unsafe fn integers(&self, tree: Ptr, first: Ptr, last: Ptr, ordered: bool) {
        unsafe {
            let mut node = first.cast::<Ptr>().read();
            let end = last.cast::<Ptr>().read();
            while node != end {
                let key = if ordered { node.add(PAYLOAD) } else { node };
                self.insert(Key::Signed, null_mut(), tree, key, null_mut(), false);
                node = if ordered {
                    super::successor(node)
                } else {
                    node.add(4)
                };
            }
        }
    }

    unsafe fn erase_one(&self, tree: Ptr, node: Ptr) -> Ptr {
        unsafe {
            let next = balance::detach(tree, node);
            self.dispose(node);
            *tree.add(COUNT).cast::<u64>() -= 1;
            next
        }
    }

    pub(crate) unsafe fn remove(&self, kind: Key, tree: Ptr, key: Ptr) -> u64 {
        unsafe {
            let found = kind.search(tree, key);
            if found == tree.add(HEADER) {
                return 0;
            }
            self.erase_one(tree, found);
            1
        }
    }

    pub(crate) unsafe fn erase(&self, out: Ptr, tree: Ptr, it: Ptr) {
        unsafe {
            let next = self.erase_one(tree, it.cast::<Ptr>().read());
            out.cast::<Ptr>().write(next);
        }
    }

    pub(crate) unsafe fn erase_range(&self, out: Ptr, tree: Ptr, first: Ptr, last: Ptr) {
        unsafe {
            let mut node = first.cast::<Ptr>().read();
            let end = last.cast::<Ptr>().read();
            if node == link(tree, HEADER + LEFT) && end == tree.add(HEADER) {
                self.clear(tree);
            } else {
                while node != end {
                    node = self.erase_one(tree, node);
                }
            }
            out.cast::<Ptr>().write(end);
        }
    }

    // The standard library drops the right subtree first, then the
    // element, then the left subtree. Destructors can observe this order.
    unsafe fn drain(&self, mut node: Ptr) {
        unsafe {
            while !node.is_null() {
                self.drain(link(node, RIGHT));
                let next = link(node, LEFT);
                self.dispose(node);
                node = next;
            }
        }
    }
    pub(crate) unsafe fn free(&self, tree: Ptr) {
        unsafe {
            self.drain(link(tree, HEADER + PARENT));
        }
    }
    pub(crate) unsafe fn clear(&self, tree: Ptr) {
        unsafe {
            self.free(tree);
            balance::reset(tree);
        }
    }
}
