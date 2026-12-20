//! Storage for packed animation, visibility and skeleton flags. The SDK
//! represents a bit reference as a word pointer and mask. No reference
//! into the container may be retained over a call which could grow it.

use super::{Ptr, delete_bytes, new_bytes};
use std::ptr;

type Word = u64;
const BITS: usize = Word::BITS as usize;
const WORD: usize = size_of::<Word>();

#[derive(Clone, Copy)]
#[repr(C)]
struct Cursor {
    word: *mut Word,
    offset: u32,
}

#[derive(Clone, Copy)]
#[repr(C)]
struct Flags {
    first: Cursor,
    end: Cursor,
    limit: *mut Word,
}

#[derive(Clone, Copy)]
#[repr(C)]
struct Bit {
    word: *mut Word,
    mask: Word,
}

const _: () = {
    assert!(size_of::<Flags>() == 40 && std::mem::offset_of!(Flags, limit) == 32);
    assert!(size_of::<Bit>() == 16 && std::mem::offset_of!(Cursor, offset) == 8);
};

impl Flags {
    fn allocate(count: usize) -> Self {
        assert!(count <= isize::MAX as usize - BITS);
        let words = count.div_ceil(BITS);
        let word = if words == 0 {
            ptr::null_mut()
        } else {
            unsafe {
                let p = new_bytes(words * WORD).cast::<Word>();
                p.write_bytes(0, words);
                p
            }
        };
        let first = Cursor { word, offset: 0 };
        Self {
            first,
            end: first,
            limit: word.wrapping_add(words),
        }
    }

    fn bytes(self) -> usize {
        self.limit.addr() - self.first.word.addr()
    }

    fn len(self) -> usize {
        (self.end.word.addr() - self.first.word.addr()) * 8 + self.end.offset as usize
    }

    fn bit(self, index: usize) -> Bit {
        Bit {
            word: self.first.word.wrapping_add(index / BITS),
            mask: 1 << (index % BITS),
        }
    }

    unsafe fn release(self) {
        if !self.first.word.is_null() {
            unsafe { delete_bytes(self.first.word.cast(), self.bytes()) }
        }
    }

    unsafe fn ensure(self, n: usize) -> Self {
        if n <= self.bytes() * 8 {
            return self;
        }
        let len = self.len();
        let mut new = Self::allocate(n.max(len * 2));
        unsafe {
            if len > 0 {
                ptr::copy_nonoverlapping(self.first.word, new.first.word, len.div_ceil(BITS));
            }
            new.set_len(len);
            self.release();
        }
        new
    }

    fn set_len(&mut self, n: usize) {
        self.end = Cursor {
            word: self.first.word.wrapping_add(n / BITS),
            offset: (n % BITS) as u32,
        };
    }

    unsafe fn fill(&mut self, n: usize, value: bool) {
        unsafe {
            if n > 0 {
                self.first
                    .word
                    .write_bytes(if value { 255 } else { 0 }, n.div_ceil(BITS));
            }
            self.set_len(n);
        }
    }

    unsafe fn append(&mut self, value: bool) {
        let i = self.len();
        let at = self.bit(i);
        unsafe {
            // A previously unused word in a buffer obtained from the SDK
            // has no initialized bits. Never read it to set the first one.
            if i.is_multiple_of(BITS) {
                at.word.write(value as Word);
            } else {
                at.set(value);
            }
        }
        self.set_len(i + 1);
    }
}

impl Bit {
    unsafe fn set(self, value: bool) {
        unsafe {
            let current = self.word.read();
            self.word.write(if value {
                current | self.mask
            } else {
                current & !self.mask
            });
        }
    }
    unsafe fn get(self) -> bool {
        unsafe { self.word.read() & self.mask != 0 }
    }
}

#[inline]
unsafe fn flags(owner: Ptr) -> Flags {
    unsafe { owner.cast::<Flags>().read() }
}

pub(crate) unsafe extern "C" fn init(owner: Ptr, n: u64, value: Ptr) {
    unsafe {
        let mut v = Flags::allocate(n as usize);
        v.fill(n as usize, value.cast::<bool>().read());
        owner.cast::<Flags>().write(v);
    }
}

/// Copy only live words. Capacity left over from a previous animation
/// is not part of a new keyframe.
pub(crate) unsafe fn copy_into(dst: Ptr, src: Ptr) {
    unsafe {
        let old = flags(src);
        let count = old.len();
        let mut new = Flags::allocate(count);
        if count != 0 {
            ptr::copy_nonoverlapping(old.first.word, new.first.word, count.div_ceil(BITS));
        }
        new.set_len(count);
        dst.cast::<Flags>().write(new);
    }
}

pub(crate) unsafe extern "C" fn free(owner: Ptr) {
    unsafe { flags(owner).release() }
}

pub(crate) unsafe fn clear(owner: Ptr) {
    unsafe { (*owner.cast::<Flags>()).set_len(0) }
}

pub(crate) unsafe fn size(owner: Ptr) -> u64 {
    unsafe { flags(owner).len() as u64 }
}

pub(crate) unsafe fn at(out: Ptr, owner: Ptr, i: u64) {
    unsafe {
        let v = flags(owner);
        assert!(i < v.len() as u64, "packed flag index out of bounds");
        out.cast::<Bit>().write(v.bit(i as usize));
    }
}

pub(crate) unsafe fn value(owner: Ptr, i: u64) -> bool {
    unsafe {
        let v = flags(owner);
        assert!(i < v.len() as u64, "packed flag index out of bounds");
        v.bit(i as usize).get()
    }
}

pub(crate) unsafe fn get(bit: Ptr) -> bool {
    unsafe { bit.cast::<Bit>().read().get() }
}

pub(crate) unsafe fn set(bit: Ptr, new: bool) -> Ptr {
    unsafe { bit.cast::<Bit>().read().set(new) }
    bit
}

pub(crate) unsafe fn push(owner: Ptr, value: bool) {
    unsafe {
        let old = flags(owner);
        let mut v = old.ensure(old.len() + 1);
        v.append(value);
        owner.cast::<Flags>().write(v);
    }
}

pub(crate) unsafe fn resize(owner: Ptr, n: u64) {
    unsafe {
        let n = n as usize;
        let mut v = flags(owner).ensure(n);
        let len = v.len();
        if n > len {
            // Preserve the live prefix of the final partial word.
            let whole = len.div_ceil(BITS);
            if !len.is_multiple_of(BITS) {
                *v.end.word &= (1 << v.end.offset) - 1;
            }
            v.first
                .word
                .add(whole)
                .write_bytes(0, n.div_ceil(BITS) - whole);
        }
        v.set_len(n);
        owner.cast::<Flags>().write(v);
    }
}

pub(crate) unsafe fn assign(owner: Ptr, n: u64, value: Ptr) {
    unsafe {
        let mut v = flags(owner).ensure(n as usize);
        v.fill(n as usize, value.cast::<bool>().read());
        owner.cast::<Flags>().write(v);
    }
}

pub(crate) unsafe fn from_bytes(owner: Ptr, first: Ptr, last: Ptr) {
    unsafe {
        let n = last.addr() - first.addr();
        let mut v = flags(owner).ensure(n);
        v.set_len(0);
        for i in 0..n {
            v.append(first.add(i).read() != 0);
        }
        owner.cast::<Flags>().write(v);
    }
}

/// Replace initialized packed flags from an ordered Rust slice.
pub(crate) unsafe fn replace(owner: Ptr, values: &[bool]) {
    unsafe {
        let mut v = flags(owner).ensure(values.len());
        v.set_len(0);
        for &value in values {
            v.append(value);
        }
        owner.cast::<Flags>().write(v);
    }
}
