//! Doubly linked lists shared by scripts, scene objects and online messages.
//! The header doubles as the end sentinel. Splicing and sorting only relink
//! nodes so existing readers and object references remain valid.
use super::{
    element::{Ops, delete_bytes, new_bytes},
    owners::{self, List},
};
use crate::{NULL, Ptr};

const HEADER: usize = 2 * size_of::<Ptr>();

#[inline]
unsafe fn next(p: Ptr) -> Ptr {
    unsafe { p.cast::<Ptr>().read() }
}
#[inline]
unsafe fn prev(p: Ptr) -> Ptr {
    unsafe { p.cast::<Ptr>().add(1).read() }
}
#[inline]
unsafe fn link(a: Ptr, b: Ptr) {
    unsafe {
        a.cast::<Ptr>().write(b);
        b.cast::<Ptr>().add(1).write(a);
    }
}

/// Walk live payloads in stored order. The visitor may edit an item
/// but may not unlink nodes or replace the list during this pass.
pub(crate) unsafe fn visit(list: Ptr, mut item: impl FnMut(Ptr)) {
    unsafe {
        let mut at = next(list);
        while at != list {
            item(at.add(HEADER));
            at = next(at);
        }
    }
}

pub(crate) unsafe extern "C" fn create() -> Ptr {
    unsafe {
        let list = new_bytes(size_of::<List>());
        owners::list(list);
        list
    }
}
pub(crate) unsafe extern "C" fn size(list: Ptr) -> u64 {
    unsafe { (*list.cast::<List>()).length as u64 }
}
pub(crate) unsafe extern "C" fn empty(list: Ptr) -> bool {
    unsafe { next(list) == list }
}
pub(crate) unsafe extern "C" fn front(list: Ptr) -> Ptr {
    unsafe { next(list).add(HEADER) }
}
pub(crate) unsafe extern "C" fn back(list: Ptr) -> Ptr {
    unsafe { prev(list).add(HEADER) }
}

/// Erase a single pointer from a list of pointers without visiting the suffix.
/// The caller owns the header and the pointed-to objects.
pub(crate) unsafe fn unlink_pointer(list: Ptr, value: Ptr) -> bool {
    unsafe {
        let mut at = next(list);
        while at != list {
            if next(at.add(HEADER)) == value {
                super::records::WIDE.unlink_node(list, at);
                return true;
            }
            at = next(at);
        }
        false
    }
}

pub(crate) unsafe extern "C" fn splice(list: Ptr, it: Ptr, from: Ptr) {
    unsafe {
        if list == from || empty(from) {
            return;
        }
        let at = next(it);
        link(prev(at), next(from));
        link(prev(from), at);
        (*list.cast::<List>()).length += (*from.cast::<List>()).length;
        owners::list(from);
    }
}

/// Both callers sort voxel spans by descending height. Ties keep the
/// original scan order. Comparing the records never mutates the list.
pub(crate) unsafe extern "C" fn sort(list: Ptr, predicate: Ptr) {
    unsafe {
        if size(list) < 2 {
            return;
        }
        let less: unsafe extern "C" fn(Ptr, Ptr) -> bool = std::mem::transmute(predicate);
        let mut nodes = Vec::with_capacity(size(list) as usize);
        let mut node = next(list);
        while node != list {
            nodes.push(node);
            node = next(node);
        }
        nodes.sort_by(|&a, &b| {
            use std::cmp::Ordering;
            let (a, b) = (a.add(HEADER), b.add(HEADER));
            if less(a, b) {
                Ordering::Less
            } else if less(b, a) {
                Ordering::Greater
            } else {
                Ordering::Equal
            }
        });
        let mut tail = list;
        for node in nodes {
            link(tail, node);
            tail = node;
        }
        link(tail, list);
    }
}

impl Ops {
    fn node_bytes(&self) -> usize {
        HEADER + self.stride.next_multiple_of(8)
    }
    unsafe fn append_node(&self, list: Ptr, at: Ptr, init: impl FnOnce(Ptr)) {
        unsafe {
            let node = new_bytes(self.node_bytes());
            init(node.add(HEADER));
            link(prev(at), node);
            link(node, at);
            (*list.cast::<List>()).length += 1;
        }
    }
    unsafe fn free_node(&self, node: Ptr) {
        unsafe {
            if let Some(drop) = self.destroy {
                drop(node.add(HEADER));
            }
            delete_bytes(node, self.node_bytes());
        }
    }
    unsafe fn unlink_node(&self, list: Ptr, node: Ptr) -> Ptr {
        unsafe {
            let following = next(node);
            link(prev(node), following);
            (*list.cast::<List>()).length -= 1;
            self.free_node(node);
            following
        }
    }
    /// Drop rejected handles as they are consumed. The callback can change
    /// the payload but must leave the list structure intact.
    pub(crate) unsafe fn retain(&self, list: Ptr, mut keep: impl FnMut(Ptr) -> bool) {
        unsafe {
            let mut at = next(list);
            while at != list {
                at = if keep(at.add(HEADER)) {
                    next(at)
                } else {
                    self.unlink_node(list, at)
                };
            }
        }
    }
    pub(crate) unsafe fn list_clear(&self, list: Ptr) {
        unsafe {
            let mut node = next(list);
            while node != list {
                let current = node;
                node = next(current);
                self.free_node(current);
            }
            owners::list(list);
        }
    }
    pub(crate) unsafe fn list_delete(&self, list: Ptr) {
        unsafe {
            if !list.is_null() {
                self.list_clear(list);
                delete_bytes(list, size_of::<List>());
            }
        }
    }
    /// The payload must be a live member at its original address in this list.
    pub(crate) unsafe fn list_erase_member(&self, list: Ptr, payload: Ptr) {
        unsafe {
            self.unlink_node(list, payload.sub(HEADER));
        }
    }

    pub(crate) unsafe fn list_push(&self, list: Ptr, source: Ptr, moving: bool, front: bool) {
        unsafe {
            let at = if front { next(list) } else { list };
            let op = if moving { self.take } else { self.copy };
            self.append_node(list, at, |p| self.transfer(p, source, self.stride, op));
        }
    }
    pub(crate) unsafe fn list_pop(&self, list: Ptr) {
        unsafe {
            self.unlink_node(list, next(list));
        }
    }
    pub(crate) unsafe fn list_erase(&self, out: Ptr, list: Ptr, it: Ptr) {
        unsafe {
            out.cast::<Ptr>().write(self.unlink_node(list, next(it)));
        }
    }
    pub(crate) unsafe fn remove_pointer(&self, list: Ptr, value: Ptr) {
        unsafe {
            let wanted = next(value);
            let mut node = next(list);
            while node != list {
                node = if next(node.add(HEADER)) == wanted {
                    self.unlink_node(list, node)
                } else {
                    next(node)
                };
            }
        }
    }
    pub(crate) unsafe fn list_resize(&self, list: Ptr, n: u64) {
        unsafe {
            let len = size(list);
            if n > len {
                // Build the suffix separately. Default constructors can
                // observe the original owner while these values are made.
                let mut suffix = std::mem::MaybeUninit::<List>::uninit();
                let extra = suffix.as_mut_ptr().cast();
                owners::list(extra);
                for _ in len..n {
                    self.append_node(extra, extra, |p| self.fill(p, self.stride, NULL));
                }
                let mut end = list;
                splice(list, (&raw mut end).cast(), extra);
            } else if n < len {
                let mut node = list;
                for _ in n..len {
                    node = prev(node);
                }
                while node != list {
                    node = self.unlink_node(list, node);
                }
            }
        }
    }
    pub(crate) unsafe fn list_copy(&self, list: Ptr, source: Ptr) {
        unsafe {
            owners::list(list);
            let mut node = next(source);
            while node != source {
                self.list_push(list, node.add(HEADER), false, false);
                node = next(node);
            }
        }
    }
    pub(crate) unsafe fn list_assign(&self, list: Ptr, source: Ptr) -> Ptr {
        unsafe {
            if list == source {
                return list;
            }
            let (mut dest, mut node) = (next(list), next(source));
            while node != source && dest != list {
                self.transfer(dest.add(HEADER), node.add(HEADER), self.stride, self.assign);
                node = next(node);
                dest = next(dest);
            }
            while dest != list {
                dest = self.unlink_node(list, dest);
            }
            while node != source {
                self.list_push(list, node.add(HEADER), false, false);
                node = next(node);
            }
            list
        }
    }
    // The offset assertions next to this element descriptor check the
    // script line range and its embedded, trivially copyable path.
    pub(crate) unsafe fn include_range(
        &self,
        list: Ptr,
        start: Ptr,
        len: Ptr,
        offset: Ptr,
        path: Ptr,
    ) {
        unsafe {
            self.append_node(list, list, |p| {
                p.cast::<u32>().write(start.cast::<u32>().read());
                p.add(4).copy_from_nonoverlapping(path, 4108);
                p.add(4112).cast::<u32>().write(offset.cast::<u32>().read());
                p.add(4116).cast::<u32>().write(len.cast::<u32>().read());
            });
        }
    }
}

impl Ops {
    // A list built directly in node storage. No move or copy is needed.
    pub(crate) const fn linked(stride: usize, destroy: unsafe extern "C" fn(Ptr)) -> Self {
        Self {
            stride,
            relocation: 0,
            init: None,
            destroy: Some(destroy),
            copy: None,
            take: None,
            assign: None,
            shift: None,
        }
    }
    pub(crate) unsafe fn list_emplace(&self, list: Ptr, init: impl FnOnce(Ptr)) {
        unsafe { self.append_node(list, list, init) }
    }
}

/// Store a column of trivial samples inside another collection. The sentinel
/// node is the list header itself and must be re-linked on vector growth.
pub(crate) const fn column<const WIDTH: usize>() -> Ops {
    unsafe extern "C" fn clear<const WIDTH: usize>(list: Ptr) {
        unsafe { Ops::plain(WIDTH).list_clear(list) }
    }
    unsafe extern "C" fn copy<const WIDTH: usize>(dst: Ptr, src: Ptr) {
        unsafe { Ops::plain(WIDTH).list_copy(dst, src) }
    }
    unsafe extern "C" fn assign<const WIDTH: usize>(dst: Ptr, src: Ptr) {
        unsafe {
            Ops::plain(WIDTH).list_assign(dst, src);
        }
    }
    unsafe extern "C" fn take(dst: Ptr, src: Ptr) {
        unsafe {
            owners::list(dst);
            let mut end = dst;
            splice(dst, (&raw mut end).cast(), src);
        }
    }
    unsafe extern "C" fn shift<const WIDTH: usize>(dst: Ptr, src: Ptr) {
        if dst != src {
            unsafe {
                clear::<WIDTH>(dst);
                take(dst, src)
            }
        }
    }
    Ops {
        assign: Some(assign::<WIDTH>),
        shift: Some(shift::<WIDTH>),
        ..Ops::owned(24, owners::list, clear::<WIDTH>, copy::<WIDTH>, take)
    }
}

pub(crate) const COLUMNS: Ops = column::<8>();
pub(crate) const NEIGHBOURS: Ops = column::<4>();

#[cfg(test)]
mod column_tests {
    use super::*;

    #[test]
    fn growth_relinks_sentinels_and_assignment_owns_every_node() {
        let (mut a, mut b) = ([0usize; 3], [0usize; 3]);
        let (a, b) = (a.as_mut_ptr().cast(), b.as_mut_ptr().cast());
        let samples = Ops::plain(8);
        unsafe {
            for mut n in 0..127_u64 {
                COLUMNS.resize(a, n + 1);
                let col = COLUMNS.at(a, n);
                for _ in 0..n % 5 {
                    samples.list_push(col, (&raw mut n).cast(), false, false);
                }
            }
            COLUMNS.init_copy(b, a);
            COLUMNS.resize(b, 83);
            samples.list_clear(COLUMNS.at(b, 4));
            assert_eq!(size(COLUMNS.at(a, 4)), 4);
            COLUMNS.assign(b, a);
            COLUMNS.free(a);
            for i in 0..127 {
                let col = COLUMNS.at(b, i);
                assert_eq!(size(col), i % 5);
                let mut total = 0;
                visit(col, |p| {
                    assert_eq!(*p.cast::<u64>(), i);
                    total += 1;
                });
                assert_eq!(total, i % 5);
            }
            COLUMNS.free(b);
        }
    }
}
