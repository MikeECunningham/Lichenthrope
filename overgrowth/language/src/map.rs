//! Ordered compiler tables compatible with AngelScript 2.32 as_map.h.
//! Altered Rust implementation, copyright Andreas Jonsson. See LICENSE.
//!
//! Cursors are stable addresses. Erasure rebalances before moving the
//! successor into the erased node's place and never moves a key or value.
//! This matters when a compiler pass retains its next cursor across erase.
//!
//! # Safety
//! The caller owns the table and every cursor for the duration of an
//! operation. K and V must match the SDK instantiation. Do not form a
//! reference to the entire table or node. Some inline storage is unused.
use super::{NULL, Ptr, array, as_memory, as_string};
use std::{cmp::Ordering, mem::offset_of};

#[repr(C)]
struct Node<K, V> {
    parent: Ptr,
    children: [Ptr; 2],
    red: bool,
    key: K,
    value: V,
}

#[repr(C)]
pub(super) struct Map<K, V> {
    root: Ptr,
    dummy: Node<K, V>,
    count: i32,
}

pub(super) trait Cell {
    unsafe fn init(dst: Ptr);
    unsafe fn copy(dst: Ptr, src: Ptr);
    unsafe fn drop_at(_p: Ptr) {}
}
pub(super) trait Key: Cell {
    unsafe fn compare(a: Ptr, b: Ptr) -> Ordering;
}

macro_rules! scalar {
    ($ty:ty, $default:expr) => {
        impl Cell for $ty {
            unsafe fn init(dst: Ptr) {
                unsafe { dst.cast::<Self>().write($default) }
            }
            unsafe fn copy(dst: Ptr, src: Ptr) {
                unsafe { dst.cast::<Self>().write(src.cast::<Self>().read()) }
            }
        }
        impl Key for $ty {
            unsafe fn compare(a: Ptr, b: Ptr) -> Ordering {
                unsafe { a.cast::<Self>().read().cmp(&b.cast::<Self>().read()) }
            }
        }
    };
}
scalar!(Ptr, NULL);
scalar!(i32, 0);
scalar!(bool, false);

#[repr(C)]
pub(super) struct Text([usize; 3]);

impl Cell for Text {
    unsafe fn init(dst: Ptr) {
        unsafe { as_string::init(dst) }
    }
    unsafe fn copy(dst: Ptr, src: Ptr) {
        unsafe { as_string::copy(dst, src) }
    }
    unsafe fn drop_at(p: Ptr) {
        unsafe { as_string::destroy(p) }
    }
}
impl Key for Text {
    unsafe fn compare(a: Ptr, b: Ptr) -> Ordering {
        unsafe { as_string::cmp(a, b).cmp(&0) }
    }
}

#[repr(C)]
pub(super) struct Qualified {
    namespace: Ptr,
    name: Text,
}
impl Qualified {
    pub(super) unsafe fn init_pair(dst: Ptr, namespace: Ptr, name: Ptr) {
        unsafe {
            dst.cast::<Ptr>().write(namespace);
            Text::copy(dst.add(offset_of!(Self, name)), name);
        }
    }
    pub(super) unsafe fn assign(dst: Ptr, src: Ptr) -> Ptr {
        unsafe {
            dst.cast::<Ptr>().write(src.cast::<Ptr>().read());
            let offset = offset_of!(Self, name);
            as_string::assign_copy(dst.add(offset), src.add(offset));
        }
        dst
    }
    pub(super) unsafe extern "C" fn destroy(p: Ptr) {
        unsafe { Self::drop_at(p) }
    }
    unsafe fn compare_name(namespace: Ptr, name: Ptr, pair: Ptr) -> Ordering {
        unsafe {
            namespace
                .cmp(&pair.cast::<Ptr>().read())
                .then_with(|| Text::compare(name, pair.add(offset_of!(Self, name))))
        }
    }
}
impl Cell for Qualified {
    unsafe fn init(dst: Ptr) {
        unsafe {
            dst.cast::<Ptr>().write(NULL);
            Text::init(dst.add(offset_of!(Self, name)));
        }
    }
    unsafe fn copy(dst: Ptr, src: Ptr) {
        unsafe {
            Self::init_pair(
                dst,
                src.cast::<Ptr>().read(),
                src.add(offset_of!(Self, name)),
            )
        }
    }
    unsafe fn drop_at(p: Ptr) {
        unsafe { Text::drop_at(p.add(offset_of!(Self, name))) }
    }
}
impl Key for Qualified {
    unsafe fn compare(a: Ptr, b: Ptr) -> Ordering {
        unsafe { Self::compare_name(a.cast::<Ptr>().read(), a.add(offset_of!(Self, name)), b) }
    }
}

#[repr(C)]
pub(super) struct Indexes([usize; 4]);
impl Cell for Indexes {
    unsafe fn init(dst: Ptr) {
        unsafe { array::init(dst) }
    }
    unsafe fn copy(dst: Ptr, src: Ptr) {
        unsafe { array::Array::<u32>::copy(dst, src) }
    }
    unsafe fn drop_at(p: Ptr) {
        unsafe { array::Array::<u32>::destroy(p) }
    }
}

impl<K: Key, V: Cell> Map<K, V> {
    const LEFT: usize = 0;
    const RIGHT: usize = 1;
    #[inline]
    unsafe fn root(this: Ptr) -> Ptr {
        unsafe { this.cast::<Ptr>().read() }
    }
    #[inline]
    unsafe fn parent(node: Ptr) -> Ptr {
        unsafe { node.cast::<Ptr>().read() }
    }
    #[inline]
    unsafe fn child(node: Ptr, side: usize) -> Ptr {
        unsafe {
            node.add(offset_of!(Node<K,V>, children))
                .cast::<Ptr>()
                .add(side)
                .read()
        }
    }
    #[inline]
    unsafe fn attach(node: Ptr, side: usize, child: Ptr) {
        unsafe {
            node.add(offset_of!(Node<K,V>, children))
                .cast::<Ptr>()
                .add(side)
                .write(child);
            if !child.is_null() {
                child.cast::<Ptr>().write(node);
            }
        }
    }
    #[inline]
    unsafe fn red(node: Ptr) -> bool {
        unsafe { !node.is_null() && node.add(offset_of!(Node<K,V>, red)).cast::<bool>().read() }
    }
    #[inline]
    unsafe fn paint(node: Ptr, red: bool) {
        unsafe {
            node.add(offset_of!(Node<K,V>, red))
                .cast::<bool>()
                .write(red)
        }
    }
    #[inline]
    unsafe fn key(node: Ptr) -> Ptr {
        unsafe { node.add(offset_of!(Node<K,V>, key)) }
    }
    #[inline]
    unsafe fn payload(node: Ptr) -> Ptr {
        unsafe { node.add(offset_of!(Node<K,V>, value)) }
    }
    pub(super) unsafe fn value(this: Ptr, cursor: Ptr) -> Ptr {
        unsafe {
            Self::payload(if cursor.is_null() {
                this.add(offset_of!(Self, dummy))
            } else {
                cursor
            })
        }
    }

    pub(super) unsafe fn init(this: Ptr) {
        unsafe {
            this.cast::<Ptr>().write(NULL);
            this.add(offset_of!(Self, count)).cast::<i32>().write(0);
            let dummy = this.add(offset_of!(Self, dummy));
            Self::reset_links(dummy);
            K::init(Self::key(dummy));
            V::init(Self::payload(dummy));
        }
    }
    unsafe fn reset_links(node: Ptr) {
        unsafe {
            node.cast::<[Ptr; 3]>().write([NULL; 3]);
            Self::paint(node, true);
        }
    }
    pub(super) unsafe fn dispose(this: Ptr) {
        unsafe {
            Self::clear(this);
            let dummy = this.add(offset_of!(Self, dummy));
            V::drop_at(Self::payload(dummy));
            K::drop_at(Self::key(dummy));
        }
    }

    unsafe fn minimum(mut node: Ptr) -> Ptr {
        unsafe {
            while !node.is_null() {
                let left = Self::child(node, Self::LEFT);
                if left.is_null() {
                    break;
                }
                node = left;
            }
            node
        }
    }
    pub(super) unsafe fn first(this: Ptr, out: Ptr) -> bool {
        unsafe {
            let entry = Self::minimum(Self::root(this));
            out.cast::<Ptr>().write(entry);
            !entry.is_null()
        }
    }
    unsafe fn successor(mut node: Ptr) -> Ptr {
        unsafe {
            if node.is_null() {
                return NULL;
            }
            let right = Self::child(node, Self::RIGHT);
            if !right.is_null() {
                return Self::minimum(right);
            }
            let mut parent = Self::parent(node);
            while !parent.is_null() && Self::child(parent, Self::RIGHT) == node {
                node = parent;
                parent = Self::parent(node);
            }
            parent
        }
    }
    pub(super) unsafe fn next(_this: Ptr, out: Ptr, node: Ptr) -> bool {
        unsafe {
            let entry = Self::successor(node);
            out.cast::<Ptr>().write(entry);
            !entry.is_null()
        }
    }

    unsafe fn locate(this: Ptr, compare: impl Fn(Ptr) -> Ordering) -> Ptr {
        unsafe {
            let mut node = Self::root(this);
            while !node.is_null() {
                match compare(Self::key(node)) {
                    Ordering::Less => node = Self::child(node, Self::LEFT),
                    Ordering::Equal => return node,
                    Ordering::Greater => node = Self::child(node, Self::RIGHT),
                }
            }
            NULL
        }
    }
    pub(super) unsafe fn find(this: Ptr, out: Ptr, key: Ptr) -> bool {
        unsafe {
            let node = Self::locate(this, |probe| K::compare(key, probe));
            if !out.is_null() {
                out.cast::<Ptr>().write(node)
            }
            !node.is_null()
        }
    }

    unsafe fn replace_link(this: Ptr, old: Ptr, replacement: Ptr) {
        unsafe {
            let parent = Self::parent(old);
            if parent.is_null() {
                this.cast::<Ptr>().write(replacement);
                if !replacement.is_null() {
                    replacement.cast::<Ptr>().write(NULL);
                }
            } else {
                let side = usize::from(Self::child(parent, Self::RIGHT) == old);
                Self::attach(parent, side, replacement);
            }
        }
    }

    // Raising a right child is a left rotation. Mirroring the index lets
    // both balance operations use precisely the same cases in either direction.
    unsafe fn promote(this: Ptr, node: Ptr, side: usize) {
        unsafe {
            let pivot = Self::child(node, side);
            let inner = Self::child(pivot, 1 - side);
            Self::replace_link(this, node, pivot);
            Self::attach(node, side, inner);
            Self::attach(pivot, 1 - side, node);
        }
    }

    unsafe fn fix_after_insert(this: Ptr, mut node: Ptr) {
        unsafe {
            while Self::red(Self::parent(node)) {
                let parent = Self::parent(node);
                let grand = Self::parent(parent);
                let side = usize::from(Self::child(grand, Self::RIGHT) == parent);
                let other = Self::child(grand, 1 - side);
                if Self::red(other) {
                    Self::paint(parent, false);
                    Self::paint(other, false);
                    Self::paint(grand, true);
                    node = grand;
                } else {
                    if node == Self::child(parent, 1 - side) {
                        node = parent;
                        Self::promote(this, node, 1 - side);
                    }
                    let parent = Self::parent(node);
                    Self::paint(parent, false);
                    Self::paint(grand, true);
                    Self::promote(this, grand, side);
                }
            }
            Self::paint(Self::root(this), false);
        }
    }

    pub(super) unsafe fn insert(this: Ptr, key: Ptr, value: Ptr) -> i32 {
        unsafe {
            let node = as_memory::allocate(size_of::<Node<K, V>>() as u64);
            if node.is_null() {
                return -1;
            }
            Self::reset_links(node);
            K::copy(Self::key(node), key);
            V::copy(Self::payload(node), value);
            let mut parent = Self::root(this);
            if parent.is_null() {
                this.cast::<Ptr>().write(node);
            } else {
                loop {
                    let side = usize::from(K::compare(key, Self::key(parent)) != Ordering::Less);
                    let child = Self::child(parent, side);
                    if child.is_null() {
                        Self::attach(parent, side, node);
                        break;
                    }
                    parent = child;
                }
            }
            Self::fix_after_insert(this, node);
            *this.add(offset_of!(Self, count)).cast::<i32>() += 1;
            0
        }
    }

    unsafe fn fix_after_erase(this: Ptr, mut child: Ptr, mut parent: Ptr) {
        unsafe {
            while child != Self::root(this) && !Self::red(child) {
                // The removed leaf may have been the null left child.
                let side = usize::from(child != Self::child(parent, Self::LEFT));
                let mut brother = Self::child(parent, 1 - side);
                if Self::red(brother) {
                    Self::paint(parent, true);
                    Self::paint(brother, false);
                    Self::promote(this, parent, 1 - side);
                    brother = Self::child(parent, 1 - side);
                }
                if brother.is_null() {
                    break;
                }
                let near = Self::child(brother, side);
                let far = Self::child(brother, 1 - side);
                if !Self::red(far) {
                    if !Self::red(near) {
                        Self::paint(brother, true);
                        child = parent;
                        parent = Self::parent(child);
                        continue;
                    }
                    Self::paint(near, false);
                    Self::paint(brother, true);
                    Self::promote(this, brother, side);
                    brother = Self::child(parent, 1 - side);
                }
                Self::paint(brother, Self::red(parent));
                Self::paint(parent, false);
                Self::paint(Self::child(brother, 1 - side), false);
                Self::promote(this, parent, 1 - side);
                break;
            }
            if !child.is_null() {
                Self::paint(child, false);
            }
        }
    }

    unsafe fn release_node(node: Ptr) {
        unsafe {
            V::drop_at(Self::payload(node));
            K::drop_at(Self::key(node));
            as_memory::release(node);
        }
    }
    pub(super) unsafe fn erase(this: Ptr, cursor: Ptr) {
        if cursor.is_null() {
            return;
        }
        unsafe {
            let both = !Self::child(cursor, 0).is_null() && !Self::child(cursor, 1).is_null();
            let remove = if both {
                Self::successor(cursor)
            } else {
                cursor
            };
            let left = Self::child(remove, Self::LEFT);
            let child = if left.is_null() {
                Self::child(remove, Self::RIGHT)
            } else {
                left
            };
            let parent = Self::parent(remove);
            Self::replace_link(this, remove, child);
            if !Self::red(remove) {
                Self::fix_after_erase(this, child, parent);
            }
            if remove != cursor {
                Self::replace_link(this, cursor, remove);
                Self::paint(remove, Self::red(cursor));
                for side in 0..2 {
                    Self::attach(remove, side, Self::child(cursor, side));
                }
            }
            *this.add(offset_of!(Self, count)).cast::<i32>() -= 1;
            Self::release_node(cursor);
        }
    }

    unsafe fn clear_nodes(node: Ptr) {
        if node.is_null() {
            return;
        }
        unsafe {
            Self::clear_nodes(Self::child(node, Self::LEFT));
            Self::clear_nodes(Self::child(node, Self::RIGHT));
            Self::release_node(node);
        }
    }

    pub(super) unsafe fn clear(this: Ptr) {
        unsafe {
            Self::clear_nodes(Self::root(this));
            this.cast::<Ptr>().write(NULL);
            this.add(offset_of!(Self, count)).cast::<i32>().write(0);
        }
    }
}

impl Map<Qualified, Indexes> {
    pub(super) unsafe fn swap_with(a: Ptr, b: Ptr) {
        unsafe {
            std::ptr::swap(a.cast::<Ptr>(), b.cast::<Ptr>());
            let count = offset_of!(Self, count);
            std::ptr::swap(a.add(count).cast::<i32>(), b.add(count).cast::<i32>());
        }
    }

    pub(super) unsafe fn locate_name(this: Ptr, namespace: Ptr, name: Ptr) -> Ptr {
        unsafe { Self::locate(this, |pair| Qualified::compare_name(namespace, name, pair)) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{collections::BTreeMap, mem::MaybeUninit, ptr::addr_of_mut};
    type Tree = Map<i32, Ptr>;

    unsafe fn height(node: Ptr, parent: Ptr) -> u32 {
        unsafe {
            if node.is_null() {
                return 1;
            }
            assert_eq!(Tree::parent(node), parent);
            let [l, r] = [Tree::child(node, 0), Tree::child(node, 1)];
            if Tree::red(node) {
                assert!(!Tree::red(l) && !Tree::red(r));
            }
            let n = height(l, node);
            assert_eq!(n, height(r, node));
            n + u32::from(!Tree::red(node))
        }
    }

    unsafe fn validate(table: Ptr, known: &BTreeMap<i32, Ptr>) {
        unsafe {
            assert_eq!(
                table.add(offset_of!(Tree, count)).cast::<i32>().read() as usize,
                known.len()
            );
            let root = Tree::root(table);
            assert!(!Tree::red(root));
            height(root, NULL);
            let mut cursor = NULL;
            let out = addr_of_mut!(cursor).cast();
            assert_eq!(Tree::first(table, out), !known.is_empty());
            for (i, (&k, &p)) in known.iter().enumerate() {
                assert_eq!(cursor, p);
                assert_eq!(Tree::key(cursor).cast::<i32>().read(), k);
                assert_eq!(Tree::value(table, cursor).cast::<Ptr>().read(), table);
                assert_eq!(Tree::next(table, out, cursor), i + 1 < known.len());
            }
            assert!(cursor.is_null());
        }
    }

    #[test]
    fn balanced_removal_preserves_all_other_cursors() {
        let mut scratch = MaybeUninit::<Tree>::uninit();
        let table = scratch.as_mut_ptr().cast();
        let mut known = BTreeMap::new();
        unsafe {
            Tree::init(table);
            let mut value = table;
            for stride in [1, 256, 119] {
                for i in 0..257 {
                    let mut k: i32 = (i * stride) % 257;
                    let key = addr_of_mut!(k).cast();
                    let mut cursor = NULL;
                    let out = addr_of_mut!(cursor).cast();
                    assert!(!Tree::find(table, out, key));
                    assert_eq!(Tree::insert(table, key, addr_of_mut!(value).cast()), 0);
                    assert!(Tree::find(table, out, key));
                    assert!(known.insert(k, cursor).is_none());
                    validate(table, &known);
                }
                for i in 0..257 {
                    let index = if i % 3 == 0 {
                        Tree::key(Tree::root(table)).cast::<i32>().read()
                    } else {
                        *known.keys().nth(i * 157 % known.len()).unwrap()
                    };
                    Tree::erase(table, known.remove(&index).unwrap());
                    validate(table, &known);
                }
            }
            Tree::dispose(table);
        }
    }
}
