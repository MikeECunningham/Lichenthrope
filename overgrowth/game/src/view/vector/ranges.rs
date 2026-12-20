//! Iterator adapters and insertion into a live vector. Source ranges refer
//! to independent storage. A single value, by contrast, can alias any
//! element of the destination, even an element which is about to move.

use super::{Ops, Ptr, Vector, delete_bytes, new_bytes, range};
use std::ptr;

#[repr(C)]
struct Initializer {
    data: Ptr,
    count: u64,
}

#[inline]
unsafe fn address(iter: Ptr) -> Ptr {
    unsafe { iter.cast::<Ptr>().read() }
}

impl Ops {
    pub(crate) unsafe fn init_range(&self, owner: Ptr, first: Ptr, last: Ptr) {
        unsafe {
            let bytes = last.addr() - first.addr();
            let mut new = self.allocate(bytes);
            self.transfer(new.begin, first, bytes, self.copy);
            new.end = new.limit;
            new.store(owner);
        }
    }

    pub(crate) unsafe fn init_iter(&self, owner: Ptr, first: Ptr, last: Ptr) {
        unsafe { self.init_range(owner, address(first), address(last)) }
    }

    pub(crate) unsafe fn init_indices(&self, owner: Ptr, first: Ptr, last: Ptr) {
        unsafe {
            // Construct unsigned indices from signed mesh indices. An explicit
            // modulo 2^32 conversion preserves negative sentinel values.
            let src = address(first).cast::<i32>();
            let count = address(last).cast::<i32>().offset_from_unsigned(src);
            assert_eq!(self.stride, size_of::<u32>());
            let mut new = self.allocate(self.size(count as u64));
            for i in 0..count {
                new.begin
                    .cast::<u32>()
                    .add(i)
                    .write(src.add(i).read() as u32);
            }
            new.end = new.limit;
            new.store(owner);
        }
    }

    pub(crate) unsafe fn init_list(&self, owner: Ptr, list: Ptr) {
        unsafe {
            let Initializer { data, count } = list.cast::<Initializer>().read();
            self.init_range(owner, data, data.wrapping_add(self.size(count)));
        }
    }

    pub(crate) unsafe fn assign_range(&self, owner: Ptr, first: Ptr, last: Ptr) {
        unsafe {
            self.assign_span(
                owner,
                Vector {
                    begin: first,
                    end: last,
                    limit: last,
                },
            );
        }
    }

    pub(crate) unsafe fn assign_iter(&self, owner: Ptr, first: Ptr, last: Ptr) {
        unsafe { self.assign_range(owner, address(first), address(last)) }
    }

    pub(crate) unsafe fn assign_list(&self, owner: Ptr, list: Ptr) -> Ptr {
        unsafe {
            let Initializer { data, count } = list.cast::<Initializer>().read();
            self.assign_range(owner, data, data.wrapping_add(self.size(count)));
        }
        owner
    }

    unsafe fn shift_right(&self, start: Ptr, bytes: usize, by: usize) {
        unsafe {
            if let Some(shift) = self.shift {
                for at in (0..bytes).step_by(self.stride).rev() {
                    shift(start.add(at + by), start.add(at));
                }
            } else if bytes != 0 {
                ptr::copy(start, start.add(by), bytes);
            }
        }
    }

    pub(crate) unsafe fn insert(&self, result: Ptr, owner: Ptr, it: Ptr, value: Ptr) {
        unsafe {
            let old = range(owner);
            let place = address(it);
            let n = self.stride;
            if place == old.end {
                let offset = old.bytes();
                self.push(owner, value);
                result.cast::<Ptr>().write(range(owner).begin.add(offset));
                return;
            }
            if old.limit == old.end {
                let mut new = self.allocate(self.growth(old.bytes(), n));
                let prefix = place.offset_from_unsigned(old.begin);
                let inserted = new.begin.add(prefix);
                self.transfer(inserted, value, n, self.copy);
                let retire = self.relocation == 0;
                self.move_to(new.begin, old.begin, prefix, retire);
                self.move_to(inserted.add(n), place, old.bytes() - prefix, retire);
                if !retire {
                    self.discard(old.begin, old.end);
                }
                new.end = new.begin.add(old.bytes() + n);
                old.deallocate();
                new.store(owner);
                result.cast::<Ptr>().write(inserted);
            } else {
                // Preserve the argument across shifts. No Rust references to
                // the original allocation survive an element callback.
                let tmp = new_bytes(n);
                self.transfer(tmp, value, n, self.copy);
                self.transfer(old.end, old.end.sub(n), n, self.take);
                (*owner.cast::<Vector>()).end = old.end.add(n);
                self.shift_right(place, old.end.offset_from_unsigned(place) - n, n);
                self.transfer(place, tmp, n, self.shift);
                if let Some(drop) = self.destroy {
                    drop(tmp);
                }
                delete_bytes(tmp, n);
                result.cast::<Ptr>().write(place);
            }
        }
    }

    pub(crate) unsafe fn insert_iter(
        &self,
        result: Ptr,
        owner: Ptr,
        it: Ptr,
        first: Ptr,
        last: Ptr,
    ) {
        unsafe {
            self.insert_range(result, owner, it, address(first), address(last));
        }
    }

    pub(crate) unsafe fn insert_range(
        &self,
        result: Ptr,
        owner: Ptr,
        it: Ptr,
        first: Ptr,
        last: Ptr,
    ) {
        unsafe {
            let old = range(owner);
            let place = address(it);
            let n = last.addr() - first.addr();
            if n == 0 {
                result.cast::<Ptr>().write(place);
                return;
            }
            let suffix = old.end.offset_from_unsigned(place);
            if old.capacity() - old.bytes() < n {
                // Ranges preserve the old elements until the entire new
                // range has been built, even for a non-throwing move.
                let mut new = self.allocate(self.growth(old.bytes(), n));
                let prefix = old.bytes() - suffix;
                let inserted = new.begin.add(prefix);
                self.move_to(new.begin, old.begin, prefix, false);
                self.transfer(inserted, first, n, self.copy);
                self.move_to(inserted.add(n), place, suffix, false);
                new.end = new.begin.add(old.bytes() + n);
                self.discard(old.begin, old.end);
                old.deallocate();
                new.store(owner);
                result.cast::<Ptr>().write(inserted);
                return;
            }
            let v = owner.cast::<Vector>();
            if suffix > n {
                self.transfer(old.end, old.end.sub(n), n, self.take);
                (*v).end = old.end.add(n);
                self.shift_right(place, suffix - n, n);
            } else {
                self.transfer(old.end, first.add(suffix), n - suffix, self.copy);
                (*v).end = old.end.add(n - suffix);
                self.transfer((*v).end, place, suffix, self.take);
                (*v).end = old.end.add(n);
            }
            self.transfer(place, first, n.min(suffix), self.assign);
            result.cast::<Ptr>().write(place);
        }
    }
}
