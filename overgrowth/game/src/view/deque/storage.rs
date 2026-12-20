//! Allocation and mutation for the engine's map of fixed-size blocks.
use super::{Cursor, Ops, Ptr, Queue, delete_bytes, end, new_bytes, ptr, start, swap};

/// Reserve node slots without moving their payload. Recenter in the
/// current map when most slots are free, otherwise grow geometrically.
unsafe fn reserve(q: *mut Queue, extra: usize, front: bool) {
    unsafe {
        let old = (*q).map;
        let slots = (*q).slots;
        let begin = (*q).start.node;
        let count = (*q).finish.node.offset_from_unsigned(begin) + 1;
        let offset = begin.offset_from_unsigned(old);
        let free = if front {
            offset
        } else {
            slots - offset - count
        };
        if free >= extra {
            return;
        }
        let needed = count + extra;
        let (map, capacity) = if slots > 2 * needed {
            (old, slots)
        } else {
            let n = slots + slots.max(extra) + 2;
            (new_bytes(n * size_of::<Ptr>()).cast::<Ptr>(), n)
        };
        let dst = map.add((capacity - needed) / 2 + if front { extra } else { 0 });
        ptr::copy(begin, dst, count);
        if map != old {
            delete_bytes(old.cast(), slots * size_of::<Ptr>());
            (*q).map = map;
            (*q).slots = capacity;
        }
        (*q).start.node = dst;
        (*q).finish.node = dst.add(count - 1);
    }
}

impl Ops {
    /// The GNU destructor visits complete interior blocks first, then
    /// the edges. A script handle may drop the last reference here.
    unsafe fn deque_discard(&self, first: Cursor, last: Cursor) {
        unsafe {
            if self.destroy.is_none() {
                return;
            }
            if first.node == last.node {
                self.discard(first.current, last.current);
                return;
            }
            let mut node = first.node.add(1);
            while node != last.node {
                let data = node.read();
                self.discard(data, data.add(self.block_bytes()));
                node = node.add(1);
            }
            self.discard(first.current, first.last);
            self.discard(last.first, last.current);
        }
    }
    unsafe fn deque_truncate(&self, object: Ptr, limit: Cursor) {
        unsafe {
            let old = end(object);
            self.deque_discard(limit, old);
            let mut node = limit.node;
            while node != old.node {
                node = node.add(1);
                delete_bytes(node.read(), self.block_bytes());
            }
            (*object.cast::<Queue>()).finish = limit;
        }
    }
    pub(crate) unsafe fn deque_clear(&self, object: Ptr) {
        unsafe {
            self.deque_truncate(object, start(object));
        }
    }
    pub(crate) unsafe fn deque_release(&self, object: Ptr) {
        unsafe {
            let q = object.cast::<Queue>();
            if !(*q).map.is_null() {
                let first = start(object);
                let last = end(object);
                self.deque_discard(first, last);
                let mut node = first.node;
                loop {
                    delete_bytes(node.read(), self.block_bytes());
                    if node == last.node {
                        break;
                    }
                    node = node.add(1);
                }
                delete_bytes((*q).map.cast(), (*q).slots * size_of::<Ptr>());
            }
        }
    }

    pub(crate) unsafe fn deque_emplace(&self, object: Ptr, front: bool, init: impl FnOnce(Ptr)) {
        unsafe {
            let q = object.cast::<Queue>();
            let size = self.block_bytes();
            if front {
                if start(object).current == start(object).first {
                    reserve(q, 1, true);
                    start(object).node.sub(1).write(new_bytes(size));
                }
                let first = start(object).prev(self.stride);
                (*q).start = first;
                init(first.current);
            } else {
                if end(object).current.add(self.stride) == end(object).last {
                    reserve(q, 1, false);
                    end(object).node.add(1).write(new_bytes(size));
                }
                let pos = end(object);
                init(pos.current);
                (*q).finish = pos.next(self.stride);
            }
        }
    }
    pub(crate) unsafe fn deque_push(&self, object: Ptr, value: Ptr, moving: bool, front: bool) {
        unsafe {
            let operation = if moving { self.take } else { self.copy };
            self.deque_emplace(object, front, |dst| {
                self.transfer(dst, value, self.stride, operation)
            });
        }
    }
    pub(crate) unsafe fn deque_pop(&self, object: Ptr, front: bool) {
        unsafe {
            let q = object.cast::<Queue>();
            if front {
                let pos = start(object);
                if let Some(drop) = self.destroy {
                    drop(pos.current);
                }
                let after = pos.next(self.stride);
                if after.node != pos.node {
                    delete_bytes(pos.first, self.block_bytes());
                }
                (*q).start = after;
            } else {
                let pos = end(object);
                let last = pos.prev(self.stride);
                if pos.node != last.node {
                    delete_bytes(pos.first, self.block_bytes());
                }
                (*q).finish = last;
                if let Some(drop) = self.destroy {
                    drop(last.current);
                }
            }
        }
    }
    pub(crate) unsafe fn deque_erase(&self, out: Ptr, object: Ptr, it: Ptr) {
        unsafe {
            let mut dest = it.cast::<Cursor>().read();
            let offset = dest.distance(start(object));
            let before = offset / self.stride;
            let length = self.deque_size(object) as usize;
            // Move the shorter half. Break equal distances toward the back.
            let front = before < length / 2;
            let count = if front { before } else { length - before - 1 };
            for _ in 0..count {
                let src = if front {
                    dest.prev(self.stride)
                } else {
                    dest.next(self.stride)
                };
                self.transfer(dest.current, src.current, self.stride, self.shift);
                dest = src;
            }
            self.deque_pop(object, front);
            out.cast::<Cursor>().write(start(object).advance(offset));
        }
    }
    pub(crate) unsafe fn deque_replace(&self, object: Ptr, source: Ptr, moving: bool) -> Ptr {
        unsafe {
            if moving {
                swap(object, source);
                self.deque_clear(source);
                return object;
            }
            if object == source {
                return object;
            }
            let a = self.deque_size(object);
            let b = self.deque_size(source);
            let mut dst = start(object);
            let mut src = start(source);
            for _ in 0..a.min(b) {
                self.transfer(dst.current, src.current, self.stride, self.assign);
                src = src.next(self.stride);
                dst = dst.next(self.stride);
            }
            if a >= b {
                self.deque_truncate(object, dst);
            } else {
                let block = self.block_bytes();
                let bytes = (b - a) as usize * self.stride;
                // On an empty destination begin == end. Range insertion
                // resolves that tie at the front, leaving finish in place.
                let prepend = a == 0;
                let extra = if prepend {
                    bytes.saturating_sub(dst.used()).div_ceil(block)
                } else {
                    (dst.used() + bytes) / block
                };
                reserve(object.cast(), extra, prepend);
                dst = end(object);
                for i in 1..=extra {
                    let slot = if prepend {
                        dst.node.sub(i)
                    } else {
                        dst.node.add(i)
                    };
                    slot.write(new_bytes(block));
                }
                if prepend {
                    let offset = dst.used() + extra * block - bytes;
                    dst = Cursor::block(dst.node.sub(extra), block);
                    dst.current = dst.first.add(offset);
                    (*object.cast::<Queue>()).start = dst;
                }
                for _ in a..b {
                    self.transfer(dst.current, src.current, self.stride, self.copy);
                    src = src.next(self.stride);
                    dst = dst.next(self.stride);
                }
                (*object.cast::<Queue>()).finish = dst;
            }
            object
        }
    }
}
