//! Owned string fields separated by plain data. Inline strings point into
//! their parent, so neither a byte copy nor a bitwise move of the whole
//! record is valid. Keep scalar regions (including padding) opaque.
use super::element::{delete_bytes, new_bytes};
use crate::{Ptr, text};

pub(crate) struct Record {
    size: usize,
    offsets: &'static [usize],
}

impl Record {
    /// Offsets in declaration order. All remaining fields must be plain data.
    pub(crate) const fn new(size: usize, offsets: &'static [usize]) -> Self {
        let (mut i, mut end) = (0, 0);
        while i < offsets.len() {
            assert!(offsets[i] >= end && offsets[i].is_multiple_of(8));
            end = offsets[i] + 32;
            i += 1;
        }
        assert!(end <= size);
        Self { size, offsets }
    }

    #[inline]
    unsafe fn transfer(&self, dst: Ptr, src: Ptr, field: impl Fn(Ptr, Ptr)) {
        unsafe {
            let mut head = 0;
            for &offset in self.offsets {
                src.add(head)
                    .copy_to_nonoverlapping(dst.add(head), offset - head);
                field(dst.add(offset), src.add(offset));
                head = offset + 32;
            }
            src.add(head)
                .copy_to_nonoverlapping(dst.add(head), self.size - head);
        }
    }

    pub(crate) unsafe fn copy(&self, dst: Ptr, src: Ptr) {
        unsafe { self.transfer(dst, src, |d, s| text::copy(d, s)) }
    }

    pub(crate) unsafe fn take(&self, dst: Ptr, src: Ptr) {
        unsafe { self.transfer(dst, src, |d, s| text::move_to(d, s)) }
    }

    pub(crate) unsafe fn assign(&self, dst: Ptr, src: Ptr) -> Ptr {
        if dst != src {
            unsafe {
                self.transfer(dst, src, |d, s| {
                    text::assign(d, s);
                });
            }
        }
        dst
    }

    pub(crate) unsafe fn destroy(&self, data: Ptr) {
        for &offset in self.offsets.iter().rev() {
            unsafe { text::destroy(data.add(offset)) }
        }
    }

    pub(crate) unsafe fn allocate_copy(&self, src: Ptr) -> Ptr {
        unsafe {
            let data = new_bytes(self.size);
            self.copy(data, src);
            data
        }
    }

    pub(crate) unsafe fn delete(&self, data: Ptr) {
        if !data.is_null() {
            unsafe {
                self.destroy(data);
                delete_bytes(data, self.size);
            }
        }
    }
}
