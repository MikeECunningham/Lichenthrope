//! Segmented game queues. The map stores pointers to separately allocated
//! blocks. Growing it may move iterators' node slots, never live values.
//! The finish iterator always belongs to a block, even at a block boundary.
use super::element::{Ops, delete_bytes, new_bytes};
use crate::Ptr;
use std::ptr;

#[repr(C)]
#[derive(Copy, Clone)]
pub(super) struct Cursor {
    pub(super) current: Ptr,
    pub(super) first: Ptr,
    pub(super) last: Ptr,
    pub(super) node: *mut Ptr,
}

#[repr(C)]
struct Queue {
    map: *mut Ptr,
    slots: usize,
    start: Cursor,
    finish: Cursor,
}

const _: () = {
    assert!(size_of::<Cursor>() == 32);
    assert!(size_of::<Queue>() == 80);
};

impl Cursor {
    unsafe fn block(node: *mut Ptr, bytes: usize) -> Self {
        unsafe {
            let first = node.read();
            Self {
                current: first,
                first,
                last: first.add(bytes),
                node,
            }
        }
    }
    fn used(self) -> usize {
        self.current.addr() - self.first.addr()
    }
    fn bytes(self) -> usize {
        self.last.addr() - self.first.addr()
    }
    pub(super) unsafe fn distance(self, start: Self) -> usize {
        unsafe {
            let n = self.node.offset_from_unsigned(start.node);
            n * start.bytes() + self.used() - start.used()
        }
    }
    unsafe fn advance(self, bytes: usize) -> Self {
        unsafe {
            let pos = self.used() + bytes;
            let block = self.bytes();
            let mut out = Self::block(self.node.add(pos / block), block);
            out.current = out.first.add(pos % block);
            out
        }
    }
    unsafe fn prev(mut self, stride: usize) -> Self {
        unsafe {
            if self.current == self.first {
                self = Self::block(self.node.sub(1), self.bytes());
                self.current = self.last;
            }
            self.current = self.current.sub(stride);
            self
        }
    }
    unsafe fn next(mut self, stride: usize) -> Self {
        unsafe {
            self.current = self.current.add(stride);
            if self.current == self.last {
                self = Self::block(self.node.add(1), self.bytes());
            }
            self
        }
    }
}

#[inline]
unsafe fn start(owner: Ptr) -> Cursor {
    unsafe { (*owner.cast::<Queue>()).start }
}
#[inline]
unsafe fn end(owner: Ptr) -> Cursor {
    unsafe { (*owner.cast::<Queue>()).finish }
}

pub(crate) unsafe extern "C" fn begin_iter(dst: Ptr, owner: Ptr) {
    unsafe {
        dst.cast::<Cursor>().write(start(owner));
    }
}
pub(crate) unsafe extern "C" fn end_iter(dst: Ptr, owner: Ptr) {
    unsafe {
        dst.cast::<Cursor>().write(end(owner));
    }
}
pub(crate) unsafe extern "C" fn swap(a: Ptr, b: Ptr) {
    unsafe { ptr::swap(a.cast::<Queue>(), b.cast::<Queue>()) }
}
pub(crate) unsafe extern "C" fn empty(owner: Ptr) -> bool {
    unsafe { start(owner).current == end(owner).current }
}
pub(crate) unsafe extern "C" fn front(owner: Ptr) -> Ptr {
    unsafe { start(owner).current }
}
pub(crate) unsafe extern "C" fn iter_get(it: Ptr) -> Ptr {
    unsafe { (*it.cast::<Cursor>()).current }
}
pub(crate) unsafe extern "C" fn iter_init(it: Ptr) {
    unsafe {
        it.cast::<Cursor>().write_bytes(0, 1);
    }
}
pub(crate) unsafe extern "C" fn iter_copy(to: Ptr, from: Ptr) {
    unsafe {
        to.cast::<Cursor>().copy_from(from.cast(), 1);
    }
}
pub(crate) unsafe extern "C" fn iter_assign(to: Ptr, from: Ptr) -> Ptr {
    unsafe {
        iter_copy(to, from);
    }
    to
}

impl Ops {
    #[inline]
    fn block_bytes(&self) -> usize {
        (512 / self.stride).max(1) * self.stride
    }
    pub(crate) unsafe fn deque_init(&self, object: Ptr) {
        unsafe {
            let map = new_bytes(8 * size_of::<Ptr>()).cast::<Ptr>();
            let node = map.add(3);
            let size = self.block_bytes();
            node.write(new_bytes(size));
            let first = Cursor::block(node, size);
            object.cast::<Queue>().write(Queue {
                map,
                slots: 8,
                start: first,
                finish: first,
            });
        }
    }
    pub(crate) unsafe fn deque_move(&self, object: Ptr, other: Ptr) {
        unsafe {
            self.deque_init(object);
            swap(object, other);
        }
    }
    pub(crate) unsafe fn deque_size(&self, object: Ptr) -> u64 {
        unsafe { (end(object).distance(start(object)) / self.stride) as u64 }
    }
    pub(crate) unsafe fn deque_at(&self, object: Ptr, n: u64) -> Ptr {
        unsafe { start(object).advance(self.stride * n as usize).current }
    }
    pub(crate) unsafe fn deque_back(&self, object: Ptr) -> Ptr {
        unsafe { end(object).prev(self.stride).current }
    }
    pub(crate) unsafe fn deque_step(&self, it: Ptr, reverse: bool) -> Ptr {
        unsafe {
            let cursor = it.cast::<Cursor>().read();
            it.cast::<Cursor>().write(if reverse {
                cursor.prev(self.stride)
            } else {
                cursor.next(self.stride)
            });
            it
        }
    }
    pub(crate) unsafe fn deque_post(&self, dst: Ptr, it: Ptr) {
        unsafe {
            iter_copy(dst, it);
            self.deque_step(it, false);
        }
    }
    pub(crate) unsafe fn deque_reverse(&self, it: Ptr) -> Ptr {
        unsafe { (*it.cast::<Cursor>()).prev(self.stride).current }
    }
    pub(crate) unsafe fn deque_extract(&self, begin: Ptr, end: Ptr, mut dst: Ptr) -> Ptr {
        unsafe {
            let mut pos = begin.cast::<Cursor>().read();
            let finish = end.cast::<Cursor>().read();
            while pos.current != finish.current {
                let stop = if pos.node == finish.node {
                    finish.current
                } else {
                    pos.last
                };
                let n = stop.offset_from_unsigned(pos.current);
                self.transfer(dst, pos.current, n, self.assign);
                dst = dst.add(n);
                if pos.node == finish.node {
                    break;
                }
                pos = Cursor::block(pos.node.add(1), pos.bytes());
            }
            dst
        }
    }
}

#[path = "deque/storage.rs"]
mod storage;
