//! Operations on contiguous storage shared with engine SDK types.
//!
//! Only the lifetime of an individual native value crosses the element
//! interface. Rust chooses capacity, iteration direction, order of construction
//! and destruction and the instant the new backing range replaces the old one.
//! Raw pointers avoid ever borrowing uninitialized storage or keeping a Rust
//! reference to a game object across an element callback.
//!
//! Based on the behavior of the libstdc++ allocator and vector used by Overdone.
//! The C++ layout contract excludes packed booleans, custom allocators and
//! extended alignment. All inputs are internal, valid ranges of one element
//! type. No C++ exception can unwind through a Rust frame.

#[path = "vector/bits.rs"]
pub(crate) mod bits;
#[path = "vector/ranges.rs"]
mod ranges;
#[path = "vector/sources.rs"]
mod sources;

use super::owners::{self, Vector};
use crate::{NULL, Ptr};
use std::ptr;

pub(crate) use super::element::Ops;
use super::element::{delete_bytes, new_bytes};

impl Vector {
    fn bytes(&self) -> usize {
        self.end.addr() - self.begin.addr()
    }
    fn capacity(&self) -> usize {
        self.limit.addr() - self.begin.addr()
    }
    unsafe fn deallocate(self) {
        unsafe {
            if !self.begin.is_null() {
                delete_bytes(self.begin, self.capacity());
            }
        }
    }
    unsafe fn store(self, owner: Ptr) {
        unsafe { owner.cast::<Self>().write(self) }
    }
}

/// Assign a slice to a live SDK vector of plain values, retaining capacity.
/// Its elements must have the same size and layout and may not own resources.
pub(crate) unsafe fn assign_copy<const WIDTH: usize, T: Copy>(owner: Ptr, items: &[T]) {
    const { assert!(WIDTH == size_of::<T>()) }
    let begin: Ptr = items.as_ptr().cast_mut().cast();
    let end = begin.wrapping_add(size_of_val(items));
    unsafe {
        Ops::plain(WIDTH).assign_span(
            owner,
            Vector {
                begin,
                end,
                limit: end,
            },
        )
    }
}

#[inline]
unsafe fn range(owner: Ptr) -> Vector {
    unsafe { owner.cast::<Vector>().read() }
}

/// Create a vector directly in its final SDK storage from a Rust slice.
/// The caller must initialize exactly one valid WIDTH-byte element per
/// invocation, with standard alignment and no unwinding. No temporary
/// ownership of self-referential values (e.g. short strings) is needed.
pub(crate) unsafe fn collect<const WIDTH: usize, T>(
    owner: Ptr,
    items: &[T],
    mut init: impl FnMut(Ptr, &T),
) {
    unsafe {
        let layout = Ops::plain(WIDTH);
        let mut result = layout.allocate(layout.size(items.len() as u64));
        for item in items {
            init(result.end, item);
            result.end = result.end.add(WIDTH);
        }
        result.store(owner);
    }
}

/// Initialize an empty header from copyable Rust values of the identical
/// SDK layout. Elements may not own a resource or point into themselves.
pub(crate) unsafe fn collect_copy<const N: usize, T: Copy>(dst: Ptr, items: &[T]) {
    const { assert!(N == size_of::<T>()) }
    unsafe { collect::<N, _>(dst, items, |p, value| p.cast::<T>().write(*value)) }
}

/// Append pairs of plain records, preserving patch and instance order.
/// Four-wide masks and the scalar tail have different nonzero encodings.
/// Both destination vectors, the sources and the mask must be disjoint.
#[inline]
pub(crate) unsafe fn append_visible<const A: usize, const B: usize>(
    first: Ptr,
    second: Ptr,
    a: super::Elements<A>,
    b: super::Elements<B>,
    mask: Option<&[u32]>,
) {
    assert_eq!(a.len(), b.len());
    let count = if let Some(bits) = mask {
        assert_eq!(bits.len() as u64, a.len());
        bits.iter().filter(|&&value| value != 0).count() as u64
    } else {
        a.len()
    };
    if count == 0 {
        return;
    }
    let (left, right) = (Ops::plain(A), Ops::plain(B));
    let (one, two) = (left.size(count), right.size(count));
    // Each vector grows at most once per patch. Copying bytes works even
    // with uninitialized padding. Both cursors advance on the same mask.
    unsafe {
        left.extend(first, one, true, |mut x| {
            right.extend(second, two, true, |mut y| {
                if let Some(visible) = mask {
                    for (index, &bits) in visible.iter().enumerate() {
                        if bits != 0 {
                            x.copy_from_nonoverlapping(a.get(index as u64), A);
                            y.copy_from_nonoverlapping(b.get(index as u64), B);
                            x = x.add(A);
                            y = y.add(B);
                        }
                    }
                } else {
                    x.copy_from_nonoverlapping(a.first, one);
                    y.copy_from_nonoverlapping(b.first, two);
                }
            });
        });
    }
}

impl Ops {
    #[inline]
    fn size(&self, count: u64) -> usize {
        assert!(
            count <= isize::MAX as u64 / self.stride as u64,
            "vector size overflow"
        );
        self.stride * count as usize
    }

    /// libstdc++ adds the larger of the old length and the number of new
    /// elements. Spare capacity does not enter the size calculation.
    fn growth(&self, used: usize, addition: usize) -> usize {
        let max = (isize::MAX as usize / self.stride) * self.stride;
        assert!(addition <= max - used, "vector capacity overflow");
        (used + used.max(addition)).min(max)
    }

    fn allocate(&self, bytes: usize) -> Vector {
        let begin = if bytes == 0 { NULL } else { new_bytes(bytes) };
        Vector {
            begin,
            end: begin,
            limit: begin.wrapping_add(bytes),
        }
    }

    /// The last element of a push (or new tail for resize) is constructed
    /// *before* this operation, because it can refer to an old element.
    unsafe fn relocate(&self, old: Vector, dst: Ptr, bulk: bool) {
        unsafe {
            let retire = !bulk && self.relocation == 0;
            self.move_to(dst, old.begin, old.bytes(), retire);
            if !retire {
                self.discard(old.begin, old.end);
            }
            old.deallocate();
        }
    }

    unsafe fn move_to(&self, dst: Ptr, src: Ptr, bytes: usize, retire: bool) {
        unsafe {
            if retire && let Some(drop) = self.destroy {
                for at in (0..bytes).step_by(self.stride) {
                    let source = src.add(at);
                    self.transfer(dst.add(at), source, self.stride, self.take);
                    drop(source);
                }
            } else {
                let operation = if self.relocation == 1 {
                    self.copy
                } else {
                    self.take
                };
                self.transfer(dst, src, bytes, operation);
            }
        }
    }

    unsafe fn extend(&self, owner: Ptr, extra: usize, bulk: bool, construct: impl FnOnce(Ptr)) {
        unsafe {
            let old = range(owner);
            let used = old.bytes();
            let mut new = if extra <= old.capacity() - used {
                construct(old.end);
                old
            } else {
                let fresh = self.allocate(self.growth(used, extra));
                construct(fresh.begin.add(used));
                self.relocate(old, fresh.begin, bulk);
                fresh
            };
            new.end = new.begin.wrapping_add(used + extra);
            new.store(owner);
        }
    }

    /// Append an immutable byte slice. The slice must not alias this vector.
    pub(crate) unsafe fn append_bytes(&self, owner: Ptr, bytes: &[u8]) {
        assert_eq!(self.stride, 1);
        if !bytes.is_empty() {
            unsafe {
                self.extend(owner, bytes.len(), true, |dst| {
                    dst.copy_from_nonoverlapping(bytes.as_ptr(), bytes.len())
                })
            }
        }
    }

    pub(crate) unsafe fn reserve(&self, owner: Ptr, count: u64) {
        unsafe {
            let old = range(owner);
            let bytes = self.size(count);
            if bytes <= old.capacity() {
                return;
            }
            let mut new = self.allocate(bytes);
            new.end = new.begin.add(old.bytes());
            self.relocate(old, new.begin, false);
            new.store(owner);
        }
    }

    pub(crate) unsafe fn push(&self, owner: Ptr, value: Ptr) {
        unsafe {
            self.extend(owner, self.stride, false, |tail| {
                self.transfer(tail, value, self.stride, self.copy)
            });
        }
    }

    pub(crate) unsafe fn push_move(&self, owner: Ptr, value: Ptr) {
        unsafe {
            self.extend(owner, self.stride, false, |tail| {
                self.transfer(tail, value, self.stride, self.take)
            });
        }
    }

    pub(crate) unsafe fn construct(&self, owner: Ptr, init: impl FnOnce(Ptr)) {
        unsafe { self.extend(owner, self.stride, false, init) }
    }

    pub(crate) unsafe fn emplace(&self, owner: Ptr) {
        unsafe {
            self.extend(owner, self.stride, false, |tail| {
                self.fill(tail, self.stride, NULL)
            });
        }
    }

    pub(crate) unsafe fn init_n(&self, owner: Ptr, count: u64) {
        unsafe { self.init_repeat(owner, count, NULL) }
    }

    pub(crate) unsafe fn init_repeat(&self, owner: Ptr, count: u64, value: Ptr) {
        unsafe {
            let bytes = self.size(count);
            let mut new = self.allocate(bytes);
            self.fill(new.begin, bytes, value);
            new.end = new.limit;
            new.store(owner);
        }
    }

    pub(crate) unsafe fn init_copy(&self, owner: Ptr, other: Ptr) {
        unsafe {
            let src = range(other);
            self.init_range(owner, src.begin, src.end);
        }
    }

    /// Model loading retries its allocation on failure. Never invoke the
    /// throwing C++ allocator over a Rust frame, and leave a failed vector
    /// completely untouched so the next attempt can use the previous range.
    pub(crate) unsafe fn try_resize(&self, owner: Ptr, count: u64) -> bool {
        unsafe { self.resize_with(owner, count, lichenthrope_storage::try_allocate) }
    }

    unsafe fn resize_with(
        &self,
        owner: Ptr,
        count: u64,
        allocate: impl FnOnce(usize) -> Ptr,
    ) -> bool {
        unsafe {
            let bytes = self.size(count);
            let old = range(owner);
            if bytes <= old.capacity() {
                self.resize(owner, count);
                return true;
            }
            let used = old.bytes();
            let capacity = self.growth(used, bytes - used);
            let begin = allocate(capacity);
            if begin.is_null() {
                return false;
            }
            self.fill(begin.add(used), bytes - used, NULL);
            self.relocate(old, begin, false);
            Vector {
                begin,
                end: begin.add(bytes),
                limit: begin.add(capacity),
            }
            .store(owner);
            true
        }
    }

    pub(crate) unsafe fn resize(&self, owner: Ptr, count: u64) {
        unsafe { self.resize_repeat(owner, count, NULL) }
    }

    pub(crate) unsafe fn resize_repeat(&self, owner: Ptr, count: u64, value: Ptr) {
        unsafe {
            let bytes = self.size(count);
            let old = range(owner);
            // Let the allocator supply clean pages on first use. Explicitly
            // clearing a multi-megabyte image here would touch every page
            // immediately before a file read overwrites it.
            if bytes >= 65536 && old.begin.is_null() && value.is_null() && self.init.is_none() {
                let begin = lichenthrope_storage::allocate_zeroed(bytes);
                let end = begin.add(bytes);
                Vector {
                    begin,
                    end,
                    limit: end,
                }
                .store(owner);
                return;
            }
            if bytes > old.bytes() {
                let add = bytes - old.bytes();
                // The fill overload moves (or copies) the complete old
                // range before the first destructor. Default append can
                // relocate and retire individual elements immediately.
                self.extend(owner, add, !value.is_null(), |tail| {
                    self.fill(tail, add, value)
                });
            } else if bytes < old.bytes() {
                self.truncate(owner, old.begin.add(bytes));
            }
        }
    }

    unsafe fn truncate(&self, owner: Ptr, to: Ptr) {
        unsafe {
            let v = owner.cast::<Vector>();
            self.discard(to, (*v).end);
            (*v).end = to;
        }
    }

    pub(crate) unsafe fn pop(&self, owner: Ptr) {
        unsafe {
            let v = owner.cast::<Vector>();
            // pop_back reduces the live range before invoking the destructor.
            (*v).end = (*v).end.sub(self.stride);
            if let Some(drop) = self.destroy {
                drop((*v).end);
            }
        }
    }

    pub(crate) unsafe fn clear(&self, owner: Ptr) {
        unsafe { self.truncate(owner, range(owner).begin) }
    }

    pub(crate) unsafe fn free(&self, owner: Ptr) {
        unsafe {
            let old = range(owner);
            self.discard(old.begin, old.end);
            old.deallocate();
        }
    }

    pub(crate) unsafe fn len(&self, owner: Ptr) -> usize {
        unsafe { range(owner).bytes() / self.stride }
    }

    pub(crate) unsafe fn at(&self, owner: Ptr, index: u64) -> Ptr {
        unsafe {
            let bytes = self.size(index);
            let v = range(owner);
            assert!(bytes < v.bytes(), "vector index {index} outside live range");
            v.begin.add(bytes)
        }
    }

    unsafe fn remove(&self, result: Ptr, owner: Ptr, first: Ptr, last: Ptr) {
        unsafe {
            if first != last {
                let old = range(owner);
                let bytes = old.end.offset_from_unsigned(last);
                self.transfer(first, last, bytes, self.shift);
                self.truncate(owner, first.add(bytes));
            }
            result.cast::<Ptr>().write(first);
        }
    }

    pub(crate) unsafe fn erase(&self, result: Ptr, owner: Ptr, it: Ptr) {
        unsafe {
            let p = it.cast::<Ptr>().read();
            self.remove(result, owner, p, p.add(self.stride))
        }
    }
    pub(crate) unsafe fn erase_range(&self, result: Ptr, owner: Ptr, first: Ptr, last: Ptr) {
        unsafe {
            self.remove(
                result,
                owner,
                first.cast::<Ptr>().read(),
                last.cast::<Ptr>().read(),
            )
        }
    }

    pub(crate) unsafe fn assign(&self, owner: Ptr, other: Ptr) -> Ptr {
        if owner == other {
            return owner;
        }
        unsafe { self.assign_span(owner, range(other)) }
        owner
    }

    unsafe fn assign_span(&self, owner: Ptr, src: Vector) {
        unsafe {
            let old = range(owner);
            if src.bytes() > old.capacity() {
                let mut new = self.allocate(src.bytes());
                self.transfer(new.begin, src.begin, src.bytes(), self.copy);
                new.end = new.limit;
                self.free(owner);
                new.store(owner);
            } else {
                let common = old.bytes().min(src.bytes());
                self.transfer(old.begin, src.begin, common, self.assign);
                let to = old.begin.wrapping_add(common);
                if old.bytes() > common {
                    self.truncate(owner, to);
                } else if src.bytes() > common {
                    self.transfer(to, src.begin.add(common), src.bytes() - common, self.copy);
                    (*owner.cast::<Vector>()).end = old.begin.add(src.bytes());
                }
            }
        }
    }

    pub(crate) unsafe fn assign_repeat(&self, owner: Ptr, count: u64, value: Ptr) {
        unsafe {
            let bytes = self.size(count);
            let old = range(owner);
            if bytes > old.capacity() {
                let mut new = self.allocate(bytes);
                self.fill(new.begin, bytes, value);
                new.end = new.limit;
                new.store(owner);
                self.discard(old.begin, old.end);
                old.deallocate();
            } else {
                for at in (0..old.bytes().min(bytes)).step_by(self.stride) {
                    self.transfer(old.begin.add(at), value, self.stride, self.assign);
                }
                self.resize_repeat(owner, count, value);
            }
        }
    }

    pub(crate) unsafe fn assign_move(&self, owner: Ptr, source: Ptr) -> Ptr {
        unsafe {
            // Transfer the buffer first. Destructors can inspect either owner.
            let old = range(owner);
            if owner == source {
                owners::vector(owner);
            } else {
                owners::take(owner, source);
            }
            self.discard(old.begin, old.end);
            old.deallocate();
        }
        owner
    }
}

pub(crate) unsafe fn swap(a: Ptr, b: Ptr) {
    unsafe { ptr::swap(a.cast::<Vector>(), b.cast::<Vector>()) }
}

pub(crate) unsafe fn rbegin(dst: Ptr, owner: Ptr) {
    unsafe { dst.cast::<Ptr>().write(range(owner).end) }
}

pub(crate) unsafe fn rend(dst: Ptr, owner: Ptr) {
    unsafe { dst.cast::<Ptr>().write(range(owner).begin) }
}

// Each call site specifies a Rust layout. Retain C signatures for callbacks.
macro_rules! bind {
    ($layout:path, $name:ident, $operation:ident ($($arg:ident: $ty:ty),*) $(-> $ret:ty)?) => {
        #[inline]
        pub(crate) unsafe extern "C" fn $name($($arg: $ty),*) $(-> $ret)? {
            unsafe { ($layout).$operation($($arg),*) }
        }
    };
}
pub(crate) use bind;

/// Construct an element in its final location before relocating old values.
/// The body is specialized to the original call's argument types, including
/// conversions from a pointer or string view to a different element type.
macro_rules! construct {
    ($layout:path, $name:ident ($object:ident: $ptr:ty, $($arg:ident: $ty:ty),+), |$dst:ident| $body:block) => {
        #[inline]
        pub(crate) unsafe extern "C" fn $name($object:$ptr,$($arg:$ty),+) {
            unsafe { ($layout).construct($object, |$dst| $body) }
        }
    };
}
pub(crate) use construct;

#[test]
fn large_plain_buffers_start_and_regrow_zeroed() {
    unsafe {
        let mut header = [0usize; 3];
        let p = header.as_mut_ptr().cast();
        let values = Ops::plain(4);
        values.resize(p, 32768);
        let first = range(p);
        assert_eq!(first.bytes(), 131072);
        assert_eq!(first.capacity(), first.bytes());
        assert!(
            std::slice::from_raw_parts(first.begin, first.bytes())
                .iter()
                .all(|&b| b == 0)
        );
        first.begin.write_bytes(0x35, first.bytes());
        values.resize(p, 1);
        values.resize(p, 32768);
        assert!(range(p).begin == first.begin);
        assert_eq!(first.begin.cast::<u32>().read(), 0x35353535);
        assert!(
            std::slice::from_raw_parts(first.begin.add(4), first.bytes() - 4)
                .iter()
                .all(|&b| b == 0)
        );
        values.free(p);
    }
}

#[test]
fn failed_face_allocation_preserves_storage_until_retry() {
    unsafe {
        let mut header = [0usize; 3];
        let p = header.as_mut_ptr().cast();
        let values = Ops::plain(4);
        assert!(values.try_resize(p, 3));
        range(p).begin.cast::<u32>().write(173);
        let saved = header;
        assert!(!values.resize_with(p, 4, |_| NULL));
        assert_eq!(header, saved);
        assert!(values.try_resize(p, 4));
        assert_eq!(range(p).capacity(), 24);
        assert_eq!(
            std::slice::from_raw_parts(range(p).begin.cast::<u32>(), 4),
            [173, 0, 0, 0]
        );
        assert!(values.resize_with(p, 2, |_| panic!("shrink allocated")));
        values.free(p);
    }
}

#[test]
fn camera_masks_keep_pairs_aligned_across_patch_boundaries() {
    fn source<const W: usize>(items: &mut [[u8; W]]) -> super::Elements<W> {
        super::Elements {
            first: items.as_mut_ptr().cast(),
            last: items.as_mut_ptr().wrapping_add(items.len()).cast(),
        }
    }
    let (mut left, mut right) = ([0usize; 3], [0usize; 3]);
    let (x, y) = (left.as_mut_ptr().cast(), right.as_mut_ptr().cast());
    let mut a = [[1u8; 16], [2; 16], [3; 16], [4; 16], [5; 16]];
    let mut b = [[6u8; 64], [7; 64], [8; 64], [9; 64], [10; 64]];
    let (items, matrices) = (source(&mut a), source(&mut b));
    unsafe {
        append_visible(x, y, items, matrices, Some(&[0; 5]));
        assert!(range(x).begin.is_null() && range(y).begin.is_null());
        append_visible(
            x,
            y,
            items,
            matrices,
            Some(&[0, 0x4f800000, 0, 0, u32::MAX]),
        );
        append_visible(x, y, items, matrices, None);
        append_visible(x, y, items, matrices, Some(&[0; 5]));
        assert_eq!(range(x).bytes(), 7 * 16);
        assert_eq!(range(y).bytes(), 7 * 64);
        for (i, j) in [1, 4, 0, 1, 2, 3, 4].into_iter().enumerate() {
            assert_eq!(range(x).begin.cast::<[u8; 16]>().add(i).read(), a[j]);
            assert_eq!(range(y).begin.cast::<[u8; 64]>().add(i).read(), b[j]);
        }
        assign_copy::<16, _>(x, &a);
        assert_eq!(range(x).bytes(), 5 * 16);
        assert_eq!(range(x).begin.cast::<[u8; 16]>().read(), a[0]);
        Ops::plain(16).free(x);
        Ops::plain(64).free(y);
    }
}
