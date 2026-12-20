//! Unique-key hash table mutation on the shared GNU storage. No Rust
//! reference to a table is retained across a game constructor or destructor.
use super::{Hash, Key, NULL, Ptr, next, payload};
use lichenthrope_storage::allocate;
use lichenthrope_storage::release as deallocate;
#[path = "buckets.rs"]
mod buckets;

#[repr(C)]
pub(crate) struct Ops {
    size: usize,
    mapped: usize,
    construct: Option<unsafe extern "C" fn(Ptr, Ptr, Ptr)>,
    destroy: Option<unsafe extern "C" fn(Ptr)>,
}

#[inline]
unsafe fn head(t: *mut Hash) -> Ptr {
    unsafe { (&raw mut (*t).next).cast() }
}
#[inline]
unsafe fn slot(t: *mut Hash, hash: usize) -> *mut Ptr {
    unsafe { (*t).buckets.cast::<Ptr>().add(hash % (*t).capacity) }
}
#[inline]
unsafe fn link(node: Ptr, to: Ptr) {
    unsafe { node.cast::<Ptr>().write(to) }
}
unsafe fn free_buckets(t: *mut Hash) {
    unsafe {
        if (*t).buckets != (&raw mut (*t).bucket).cast() {
            deallocate((*t).buckets, (*t).capacity * size_of::<Ptr>());
        }
    }
}

pub(crate) unsafe extern "C" fn create() -> Ptr {
    unsafe {
        let table = allocate(size_of::<Hash>());
        super::super::owners::chain(table);
        table
    }
}

// Both users of swap have int keys. Two pointers may refer back into
// the old table: its inline bucket and the first bucket's predecessor.
pub(crate) unsafe extern "C" fn swap(a: Ptr, b: Ptr) {
    unsafe { swap_with(Key::Signed, a, b) }
}
pub(crate) unsafe fn swap_with(key: Key, a: Ptr, b: Ptr) {
    unsafe {
        if a == b {
            return;
        }
        let (left, right) = (a.cast::<Hash>(), b.cast::<Hash>());
        std::ptr::swap(left, right);
        for (t, old) in [(left, right), (right, left)] {
            if (*t).buckets == (&raw mut (*old).bucket).cast() {
                (*t).buckets = (&raw mut (*t).bucket).cast();
            }
            if !(*t).next.is_null() {
                slot(t, key.code(payload((*t).next))).write(head(t));
            }
        }
    }
}

impl Ops {
    /// A node with a nontrivial key and mapped value. Size includes both
    /// the leading link and any trailing cached hash.
    pub(crate) const fn owned(
        size: usize,
        mapped: usize,
        construct: unsafe extern "C" fn(Ptr, Ptr, Ptr),
        destroy: unsafe extern "C" fn(Ptr),
    ) -> Self {
        assert!(size > size_of::<Ptr>() + mapped);
        Self {
            size,
            mapped,
            construct: Some(construct),
            destroy: Some(destroy),
        }
    }

    // Exact copy for edit synchronization. Inserting in traversal
    // order would reverse collision chains and reorder the buckets.
    pub(crate) unsafe fn assign(&self, key: Key, object: Ptr, source: Ptr) -> Ptr {
        unsafe {
            if object == source {
                return object;
            }
            self.clear(object);
            let (dst, src) = (object.cast::<Hash>(), source.cast::<Hash>());
            if (*dst).capacity != (*src).capacity {
                free_buckets(dst);
                let capacity = (*src).capacity;
                (*dst).buckets = if capacity == 1 {
                    (&raw mut (*dst).bucket).cast()
                } else {
                    allocate(capacity * size_of::<Ptr>())
                };
                (*dst).buckets.cast::<Ptr>().write_bytes(0, capacity);
                (*dst).capacity = capacity;
            }
            (*dst).factor = (*src).factor;
            (*dst).resize_at = (*src).resize_at;
            let mut prev = head(dst);
            let mut cursor = (*src).next;
            while !cursor.is_null() {
                let value = payload(cursor);
                let node = self.make(value, NULL);
                let bucket = slot(dst, key.code(value));
                if bucket.read().is_null() {
                    bucket.write(prev);
                }
                link(prev, node);
                prev = node;
                cursor = next(cursor);
            }
            link(prev, NULL);
            (*dst).length = (*src).length;
            object
        }
    }

    pub(crate) unsafe fn range(&self, object: Ptr, begin: Ptr, end: Ptr) {
        use super::super::tree;
        unsafe {
            let mut node = next(begin);
            let stop = next(end);
            while node != stop {
                // The unsigned player ID starts each pair.
                self.insert(Key::Unsigned, object, node.add(tree::PAYLOAD));
                node = tree::successor(node);
            }
        }
    }

    // emplace may consume non-copyable state even on duplicate keys.
    pub(crate) unsafe fn emplace(&self, k: Key, out: Ptr, object: Ptr, a: Ptr, b: Ptr) {
        unsafe {
            let node = self.make(a, b);
            let value = payload(node);
            let existing = k.lookup(object, value);
            if existing.is_null() {
                self.commit(k, object, node, k.code(value));
                out.cast::<Ptr>().write(node);
            } else {
                self.dispose(node);
                out.cast::<Ptr>().write(existing);
            }
            out.add(8).write(u8::from(existing.is_null()));
        }
    }
    unsafe fn dispose(&self, node: Ptr) {
        unsafe {
            if let Some(drop) = self.destroy {
                drop(payload(node));
            }
            deallocate(node, self.size);
        }
    }
    unsafe fn code(&self, key: Key, node: Ptr) -> usize {
        unsafe {
            if matches!(key, Key::Text) {
                node.add(self.size - 8).cast::<usize>().read()
            } else {
                key.code(payload(node))
            }
        }
    }
    unsafe fn make(&self, a: Ptr, b: Ptr) -> Ptr {
        unsafe {
            let node = allocate(self.size);
            (self.construct.expect("missing hash value constructor"))(payload(node), a, b);
            node
        }
    }
    pub(crate) unsafe fn clear(&self, object: Ptr) {
        unsafe {
            let t = object.cast::<Hash>();
            let mut node = (*t).next;
            while !node.is_null() {
                let following = next(node);
                self.dispose(node);
                node = following;
            }
            (*t).buckets.cast::<Ptr>().write_bytes(0, (*t).capacity);
            (*t).length = 0;
            (*t).next = NULL;
        }
    }
    pub(crate) unsafe fn release(&self, object: Ptr) {
        unsafe {
            self.clear(object);
            free_buckets(object.cast());
        }
    }
    // A new bucket goes first. An existing bucket keeps its place but
    // receives the node before its old first element. Rehashing uses the
    // same operation in the old traversal order.
    unsafe fn attach(&self, t: *mut Hash, k: Key, node: Ptr, hash: usize) {
        unsafe {
            let bucket = slot(t, hash);
            let prev = bucket.read();
            if prev.is_null() {
                let old = (*t).next;
                link(node, old);
                (*t).next = node;
                if !old.is_null() {
                    slot(t, self.code(k, old)).write(node);
                }
                bucket.write(head(t));
            } else {
                link(node, next(prev));
                link(prev, node);
            }
        }
    }
    unsafe fn grow(&self, t: *mut Hash, k: Key) {
        unsafe {
            let needed = (*t).length + 1;
            if needed <= (*t).resize_at {
                return;
            }
            let factor = f64::from((*t).factor);
            let minimum = if (*t).resize_at == 0 {
                needed.max(11)
            } else {
                needed
            };
            let load = minimum as f64 / factor;
            if load >= (*t).capacity as f64 {
                let requested = (load as usize)
                    .saturating_add(1)
                    .max((*t).capacity.saturating_mul(2));
                let count = buckets::capacity(requested);
                let len = count
                    .checked_mul(size_of::<Ptr>())
                    .expect("hash table too large");
                let new = allocate(len);
                new.write_bytes(0, len);
                free_buckets(t);
                (*t).buckets = new;
                (*t).capacity = count;
                let mut node = std::mem::replace(&mut (*t).next, NULL);
                while !node.is_null() {
                    let following = next(node);
                    self.attach(t, k, node, self.code(k, node));
                    node = following;
                }
            }
            (*t).resize_at = ((*t).capacity as f64 * factor) as usize;
        }
    }

    unsafe fn insert(&self, k: Key, object: Ptr, key: Ptr) -> (Ptr, bool) {
        unsafe {
            let found = k.lookup(object, key);
            if !found.is_null() {
                return (found, false);
            }
            let code = k.code(key);
            // The constructor can move its key; compute the hash before
            // handing ownership to it, and do not read the source again.
            let node = self.make(key, NULL);
            self.commit(k, object, node, code);
            (node, true)
        }
    }
    unsafe fn commit(&self, k: Key, object: Ptr, node: Ptr, code: usize) {
        unsafe {
            if matches!(k, Key::Text) {
                node.add(self.size - 8).cast::<usize>().write(code);
            }
            let t = object.cast::<Hash>();
            self.grow(t, k);
            self.attach(t, k, node, code);
            (*t).length += 1;
        }
    }
    pub(crate) unsafe fn access(&self, k: Key, object: Ptr, key: Ptr) -> Ptr {
        unsafe { payload(self.insert(k, object, key).0).add(self.mapped) }
    }
    pub(crate) unsafe fn checked(&self, k: Key, object: Ptr, key: Ptr) -> Ptr {
        unsafe {
            let entry = k.lookup(object, key);
            assert!(!entry.is_null(), "unordered_map::at");
            payload(entry).add(self.mapped)
        }
    }
    pub(crate) unsafe fn add(&self, k: Key, out: Ptr, object: Ptr, key: Ptr) {
        unsafe {
            let (node, created) = self.insert(k, object, key);
            out.cast::<Ptr>().write(node);
            out.add(8).write(u8::from(created));
        }
    }
    unsafe fn remove(&self, k: Key, t: *mut Hash, bucket: *mut Ptr, prev: Ptr) -> Ptr {
        unsafe {
            let node = next(prev);
            let after = next(node);
            let next_bucket = if after.is_null() {
                std::ptr::null_mut()
            } else {
                slot(t, self.code(k, after))
            };
            if next_bucket != bucket {
                if bucket.read() == prev {
                    bucket.write(NULL);
                }
                if !next_bucket.is_null() {
                    next_bucket.write(prev);
                }
            }
            link(prev, after);
            self.dispose(node);
            (*t).length -= 1;
            after
        }
    }
    pub(crate) unsafe fn erase(&self, k: Key, object: Ptr, key: Ptr) -> u64 {
        unsafe {
            let t = object.cast::<Hash>();
            let code = k.code(key);
            let prev = k.before(t, key, code % (*t).capacity);
            if prev.is_null() {
                return 0;
            }
            self.remove(k, t, slot(t, code), prev);
            1
        }
    }
    pub(crate) unsafe fn erase_at(&self, k: Key, out: Ptr, object: Ptr, it: Ptr) {
        unsafe {
            let node = it.cast::<Ptr>().read();
            let t = object.cast::<Hash>();
            let bucket = slot(t, self.code(k, node));
            let mut prev = bucket.read();
            while next(prev) != node {
                prev = next(prev);
            }
            out.cast::<Ptr>().write(self.remove(k, t, bucket, prev));
        }
    }
}
