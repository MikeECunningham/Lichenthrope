//! First-fit storage for the ordinary multiplayer protocol. Keep the original
//! 16,384 blocks of 64 bytes. A long transfer is allowed to outgrow the pool.
//! A payload stays at one address until its final destructor returns.

use std::alloc::{Layout, alloc, dealloc, handle_alloc_error};
use std::collections::BTreeMap;
use std::ptr::NonNull;

const BLOCK: usize = 64;
const COUNT: usize = 16 * 1024;
#[repr(C, align(64))]
struct Region([u8; BLOCK * COUNT]);
const ARENA: Layout = Layout::new::<Region>();

fn allocate(layout: Layout) -> NonNull<u8> {
    assert!(layout.size() != 0);
    // SAFETY: all layouts have nonzero size and a power-of-two alignment.
    NonNull::new(unsafe { alloc(layout) }).unwrap_or_else(|| handle_alloc_error(layout))
}

pub(super) struct Pool {
    // Keep the region disjoint from the Rust structure itself. Other threads
    // can use a checked-out payload while this metadata is locked for edits.
    base: NonNull<u8>,
    free: BTreeMap<usize, usize>,
}

// SAFETY: the heap block has no thread affinity. The mailbox mutex protects
// the free ranges and allocation/release require exclusive access.
unsafe impl Send for Pool {}

impl Default for Pool {
    fn default() -> Self {
        Self {
            base: allocate(ARENA),
            free: BTreeMap::from([(0, COUNT)]),
        }
    }
}

pub(super) struct Slot {
    ptr: NonNull<u8>,
    storage: Storage,
}

enum Storage {
    Blocks { first: usize, count: usize },
    Direct(Layout),
}

// SAFETY: only a complete message is transferred to the worker. The slot
// owns a distinct byte range. The protocol keeps its data alive via IDs.
unsafe impl Send for Slot {}

impl Slot {
    pub(super) fn ptr(&self) -> *mut u8 {
        self.ptr.as_ptr()
    }
}

impl Pool {
    pub(super) fn take(&mut self, layout: Layout) -> Slot {
        let count = layout.size().div_ceil(BLOCK);
        if layout.align() <= BLOCK
            && count != 0
            && let Some((&first, &len)) = self.free.iter().find(|&(_, len)| *len >= count)
        {
            self.free.remove(&first);
            if len > count {
                self.free.insert(first + count, len - count);
            }
            // SAFETY: the removed span was entirely free and at least
            // count blocks long. The slab and the offset are block aligned.
            let ptr = unsafe { self.base.add(first * BLOCK) };
            Slot {
                ptr,
                storage: Storage::Blocks { first, count },
            }
        } else {
            Slot {
                ptr: allocate(layout),
                storage: Storage::Direct(layout),
            }
        }
    }

    /// Only the original pool may take a slot back, after the typed
    /// destructor has run and every borrower has relinquished its handle.
    pub(super) unsafe fn put(&mut self, slot: Slot) {
        match slot.storage {
            Storage::Blocks {
                mut first,
                mut count,
            } => {
                debug_assert_eq!(
                    slot.ptr.as_ptr(),
                    self.base.as_ptr().wrapping_add(first * BLOCK)
                );
                if let Some((&left, &size)) = self.free.range(..first).next_back()
                    && left + size == first
                {
                    self.free.remove(&left);
                    first = left;
                    count += size;
                }
                if let Some(right) = self.free.remove(&(first + count)) {
                    count += right;
                }
                let previous = self.free.insert(first, count);
                debug_assert!(previous.is_none());
            }
            // SAFETY: the non-copyable slot remembers the exact allocation.
            Storage::Direct(layout) => unsafe { dealloc(slot.ptr(), layout) },
        }
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        debug_assert_eq!(self.free, BTreeMap::from([(0, COUNT)]));
        // SAFETY: the service retires every payload before dropping its slab.
        unsafe { dealloc(self.base.as_ptr(), ARENA) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_fit_coalesces_both_sides_and_releases_overflow() {
        let mut p = Pool::default();
        let layout = |n| Layout::from_size_align(n, 8).unwrap();
        let a = p.take(layout(63));
        let b = p.take(layout(65));
        let c = p.take(layout(64));
        assert_eq!(b.ptr().addr() - a.ptr().addr(), 64);
        assert_eq!(c.ptr().addr() - b.ptr().addr(), 128);
        let first = a.ptr();
        unsafe {
            p.put(a);
            p.put(c);
            p.put(b);
            let full = p.take(ARENA);
            assert_eq!(first, full.ptr());
            let spill = p.take(layout(1025));
            assert!(matches!(spill.storage, Storage::Direct(_)));
            p.put(full);
            p.put(spill);
            let aligned = p.take(Layout::from_size_align(64, 128).unwrap());
            assert_eq!(aligned.ptr().addr() % 128, 0);
            p.put(aligned);
        }
    }
}
