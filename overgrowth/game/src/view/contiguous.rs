use crate::Ptr;

// These views borrow a contiguous range for a single operation. Growth,
// reallocation, destruction and element ownership stay with its allocator.
// Pointer arithmetic wraps so sentinel pointers (including a null end
// iterator for an empty vector) never imply a reference to storage.
#[derive(Copy, Clone)]
pub(crate) struct Elements<const STRIDE: usize> {
    pub(crate) first: Ptr,
    pub(crate) last: Ptr,
}
impl<const STRIDE: usize> Elements<STRIDE> {
    #[inline]
    pub(crate) fn len(self) -> u64 {
        (self.last as usize).wrapping_sub(self.first as usize) as u64 / STRIDE as u64
    }
    #[inline]
    pub(crate) fn is_empty(self) -> bool {
        self.first == self.last
    }
    #[inline]
    pub(crate) fn get(self, index: u64) -> Ptr {
        self.first
            .wrapping_add((index as usize).wrapping_mul(STRIDE))
    }
    /// Copy slot addresses in order. A caller must finish all reads
    /// before growing or releasing the underlying allocation.
    #[inline]
    pub(crate) fn iter(self) -> impl ExactSizeIterator<Item = Ptr> + DoubleEndedIterator {
        (0..self.len() as usize).map(move |i| self.get(i as u64))
    }
    /// Return an iterator compatible with begin/end, including a null end
    /// for an empty vector. The predicate must not change the allocation.
    #[inline]
    pub(crate) fn find(self, mut matches: impl FnMut(Ptr) -> bool) -> Ptr {
        (0..self.len())
            .map(|index| self.get(index))
            .find(|&value| matches(value))
            .unwrap_or(self.last)
    }
    /// Compare initialized elements, excluding allocation capacity.
    #[inline]
    pub(crate) fn same_by(self, other: Self, mut equal: impl FnMut(Ptr, Ptr) -> bool) -> bool {
        self.len() == other.len() && (0..self.len()).all(|i| equal(self.get(i), other.get(i)))
    }
    #[inline]
    pub(crate) fn back(self) -> Ptr {
        self.last.wrapping_sub(STRIDE)
    }
}
#[inline]
pub(crate) unsafe fn elements<const STRIDE: usize>(object: Ptr) -> Elements<STRIDE> {
    const { assert!(STRIDE > 0) }
    unsafe {
        // Embedded vectors in script values (e.g. a LobbySetting's
        // choices) may start on any word of the VM's 32-bit stack.
        let p = object.cast::<super::owners::Vector>();
        Elements {
            first: (*p).begin,
            last: (*p).end,
        }
    }
}

impl<const STRIDE: usize> Elements<STRIDE> {
    /// Borrow initialized, contiguous engine values with this exact Rust
    /// layout. The caller keeps the allocation fixed and prevents writes
    /// for the entire borrow. Empty C++ vectors may have a null data pointer.
    #[inline]
    pub(crate) unsafe fn read_slice<'a, T>(self) -> &'a [T] {
        const { assert!(STRIDE == size_of::<T>() && STRIDE != 0) }
        if self.is_empty() {
            return &[];
        }
        unsafe { std::slice::from_raw_parts(self.first.cast(), self.len() as usize) }
    }

    /// Same layout and lifetime requirements, with exclusive access to
    /// every element until the end of the borrow. Resize before borrowing.
    #[inline]
    pub(crate) unsafe fn write_slice<'a, T>(self) -> &'a mut [T] {
        const { assert!(STRIDE == size_of::<T>() && STRIDE != 0) }
        if self.is_empty() {
            return &mut [];
        }
        unsafe { std::slice::from_raw_parts_mut(self.first.cast(), self.len() as usize) }
    }
}

#[cfg(test)]
mod search {
    use super::Elements;

    #[test]
    fn first_matching_element_or_actual_end() {
        let mut values = [3_i32, 7, 7, 2];
        let first = values.as_mut_ptr().cast::<u8>();
        let last = first.wrapping_add(size_of_val(&values));
        let span = Elements::<4> { first, last };
        assert_eq!(
            span.find(|p| unsafe { p.cast::<i32>().read() == 7 }),
            first.wrapping_add(4)
        );
        assert_eq!(span.find(|_| false), last);
        for end in [std::ptr::null_mut(), first, last] {
            let empty = Elements::<4> {
                first: end,
                last: end,
            };
            assert_eq!(empty.find(|_| unreachable!()), end);
        }
    }
}
