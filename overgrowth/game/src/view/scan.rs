//! Bounded searches and stable range filters for game containers.
//! A filter overwrites earlier entries and returns a new logical end.
//! The owner is responsible for destroying the tail exactly once.
use super::{cursor, element::Ops, set_pointer, tree::lookup::bytes};
use crate::Ptr;

pub(super) unsafe fn find(
    mut p: Ptr,
    end: Ptr,
    stride: usize,
    equals: impl Fn(Ptr) -> bool,
) -> Ptr {
    unsafe {
        while p != end && !equals(p) {
            p = p.add(stride);
        }
        p
    }
}

pub(crate) unsafe extern "C" fn integer(first: Ptr, last: Ptr, key: Ptr) -> Ptr {
    unsafe {
        let needle = key.cast::<u32>().read();
        find(first, last, 4, |p| p.cast::<u32>().read() == needle)
    }
}
pub(crate) unsafe extern "C" fn word(out: Ptr, first: Ptr, last: Ptr, key: Ptr) {
    unsafe {
        set_pointer(out, integer(cursor(first), cursor(last), key));
    }
}
pub(crate) unsafe extern "C" fn pointer(out: Ptr, first: Ptr, last: Ptr, key: Ptr) {
    unsafe {
        let needle = cursor(key);
        set_pointer(
            out,
            find(cursor(first), cursor(last), size_of::<Ptr>(), |p| {
                cursor(p) == needle
            }),
        );
    }
}
pub(crate) unsafe extern "C" fn string(out: Ptr, first: Ptr, last: Ptr, key: Ptr) {
    unsafe {
        let needle = bytes(key);
        set_pointer(
            out,
            find(cursor(first), cursor(last), 32, |p| bytes(p) == needle),
        );
    }
}
pub(crate) unsafe extern "C" fn list_pointer(out: Ptr, first: Ptr, last: Ptr, key: Ptr) {
    unsafe {
        let mut p = cursor(first);
        let end = cursor(last);
        let needle = cursor(key);
        while p != end && cursor(p.add(16)) != needle {
            p = cursor(p);
        }
        set_pointer(out, p);
    }
}

pub(crate) unsafe extern "C" fn pointer_distance(first: Ptr, last: Ptr) -> i64 {
    unsafe {
        let a = cursor(first);
        let b = cursor(last);
        if a == b {
            return 0;
        }
        b.cast::<Ptr>().offset_from(a.cast::<Ptr>()) as i64
    }
}

pub(crate) unsafe extern "C" fn reverse_points(first: Ptr, last: Ptr) {
    unsafe {
        if first != last {
            let n = last.offset_from_unsigned(first) / 8;
            let begin = first.cast::<[f32; 2]>();
            for i in 0..n / 2 {
                std::ptr::swap(begin.add(i), begin.add(n - i - 1));
            }
        }
    }
}

pub(crate) unsafe fn chars(out: Ptr, first: Ptr, last: Ptr, target: Ptr, map: impl Fn(u8) -> u8) {
    unsafe {
        let mut p = cursor(first);
        let mut dest = cursor(target);
        let end = cursor(last);
        while p != end {
            dest.write(map(p.read()));
            p = p.add(1);
            dest = dest.add(1);
        }
        set_pointer(out, dest);
    }
}

pub(crate) unsafe extern "C" fn map_char(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    target: Ptr,
    operation: Ptr,
) {
    unsafe {
        let callback: unsafe extern "C" fn(i32) -> i32 = std::mem::transmute(operation);
        chars(out, first, last, target, |b| {
            callback(i32::from(b as i8)) as u8
        });
    }
}

impl Ops {
    pub(crate) unsafe fn find_name(&self, out: Ptr, first: Ptr, last: Ptr, key: Ptr) {
        use std::ffi::CStr;
        unsafe {
            let name = CStr::from_ptr(key.cast());
            set_pointer(
                out,
                find(cursor(first), cursor(last), self.stride, |p| {
                    CStr::from_ptr(p.cast()) == name
                }),
            );
        }
    }

    pub(crate) unsafe fn filter(
        &self,
        out: Ptr,
        first: Ptr,
        last: Ptr,
        remove: impl Fn(Ptr) -> bool,
    ) {
        unsafe {
            let mut p = cursor(first);
            let mut dest = p;
            let end = cursor(last);
            while p != end {
                if !remove(p) {
                    if p != dest {
                        self.transfer(dest, p, self.stride, self.shift);
                    }
                    dest = dest.add(self.stride);
                }
                p = p.add(self.stride);
            }
            set_pointer(out, dest);
        }
    }

    pub(crate) unsafe fn copy_to(&self, first: Ptr, last: Ptr, dst: Ptr) -> Ptr {
        unsafe {
            if first == last {
                return dst;
            }
            let n = last.offset_from_unsigned(first);
            self.transfer(dst, first, n, self.assign);
            dst.add(n)
        }
    }
    pub(crate) unsafe fn back_insert(&self, out: Ptr, first: Ptr, last: Ptr, receiver: Ptr) {
        unsafe {
            let target = cursor(receiver);
            let mut p = cursor(first);
            let end = cursor(last);
            while p != end {
                self.push(target, p);
                p = p.add(self.stride);
            }
            set_pointer(out, target);
        }
    }
}

pub(super) unsafe fn any_node(first: Ptr, last: Ptr, predicate: impl Fn(Ptr) -> bool) -> bool {
    unsafe {
        let mut it = cursor(first);
        let end = cursor(last);
        while it != end {
            if predicate(it.add(super::tree::PAYLOAD)) {
                return true;
            }
            it = super::tree::successor(it);
        }
        false
    }
}

pub(super) unsafe fn minimum(
    out: Ptr,
    first: Ptr,
    last: Ptr,
    stride: usize,
    less: impl Fn(Ptr, Ptr) -> bool,
) {
    unsafe {
        let mut best = cursor(first);
        let mut it = best;
        let end = cursor(last);
        if it != end {
            it = it.add(stride);
            while it != end {
                // A tie leaves the first candidate selected.
                if less(it, best) {
                    best = it;
                }
                it = it.add(stride);
            }
        }
        set_pointer(out, best);
    }
}

pub(crate) unsafe extern "C" fn copy_words(src: Ptr, n: i32, dst: Ptr) -> Ptr {
    if n <= 0 {
        return dst;
    }
    let len = n as usize * 4;
    unsafe {
        std::ptr::copy(src, dst, len);
        dst.add(len)
    }
}

pub(crate) unsafe extern "C" fn fill<T: Copy>(first: Ptr, last: Ptr, src: Ptr) {
    if first != last {
        unsafe {
            let n = last.offset_from_unsigned(first) / size_of::<T>();
            let value = src.cast::<T>().read();
            std::slice::from_raw_parts_mut(first.cast::<T>(), n).fill(value);
        }
    }
}

pub(crate) unsafe extern "C" fn fill_points(first: Ptr, last: Ptr, value: Ptr) {
    unsafe { fill::<[f32; 3]>(cursor(first), cursor(last), value) }
}
