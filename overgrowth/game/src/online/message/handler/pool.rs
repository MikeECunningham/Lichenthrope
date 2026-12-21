//! First-fit storage for the ordinary multiplayer protocol. The pool owns
//! one fixed allocation. A slot owns either a span in it or an overflow
//! allocation. Neither stores a pointer into the other.
#![forbid(unsafe_code)]
use std::{alloc::Layout, collections::BTreeMap};

const BLOCK: usize = 64;
const COUNT: usize = 16 * 1024;
#[repr(C, align(64))]
struct Block([u8; BLOCK]);

pub(super) struct Pool {
    // Raw storage for codec objects. The vector stays at length zero and
    // never reallocates. In particular we must not materialize a reference
    // to a live payload when an unrelated message is inserted or removed.
    arena: Vec<Block>,
    free: BTreeMap<usize, usize>,
}

impl Default for Pool {
    fn default() -> Self {
        Self {
            arena: Vec::with_capacity(COUNT),
            free: BTreeMap::from([(0, COUNT)]),
        }
    }
}

pub(super) struct Slot(Storage);
enum Storage {
    Blocks {
        owner: usize,
        first: usize,
        count: usize,
    },
    Direct {
        storage: Vec<u8>,
        offset: usize,
    },
}

impl Pool {
    pub(super) fn take(&mut self, layout: Layout) -> Slot {
        assert!(layout.size() > 0);
        let count = layout.size().div_ceil(BLOCK);
        if layout.align() <= BLOCK
            && let Some((&first, &len)) = self.free.iter().find(|&(_, len)| *len >= count)
        {
            self.free.remove(&first);
            if len > count {
                self.free.insert(first + count, len - count);
            }
            Slot(Storage::Blocks {
                owner: self.arena.as_ptr().addr(),
                first,
                count,
            })
        } else {
            // Layout guarantees the padded size fits isize. A codec can ask
            // for stricter alignment than the pool or byte allocator supplies.
            let mut storage = Vec::<u8>::with_capacity(layout.size() + layout.align() - 1);
            let offset = storage.as_mut_ptr().align_offset(layout.align());
            assert!(offset < layout.align());
            Slot(Storage::Direct { storage, offset })
        }
    }

    /// The codec borrower must hold the slot until the operation finishes.
    /// Vec::as_mut_ptr preserves other raw pointers into the same allocation.
    pub(super) fn address(&mut self, slot: &mut Slot) -> *mut u8 {
        match &mut slot.0 {
            Storage::Blocks { owner, first, .. } => {
                let base = self.arena.as_mut_ptr();
                assert_eq!(*owner, base.addr());
                base.wrapping_add(*first).cast()
            }
            Storage::Direct { storage, offset } => storage.as_mut_ptr().wrapping_add(*offset),
        }
    }

    /// The message store recycles spans only after the codec destructor.
    pub(super) fn put(&mut self, slot: Slot) {
        let Storage::Blocks {
            owner,
            mut first,
            mut count,
        } = slot.0
        else {
            return;
        };
        assert_eq!(owner, self.arena.as_ptr().addr());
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
}
impl Drop for Pool {
    fn drop(&mut self) {
        debug_assert_eq!(self.free, BTreeMap::from([(0, COUNT)]));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn first_fit_coalesces_both_sides_and_releases_overflow() {
        fn layout(n: usize) -> Layout {
            Layout::from_size_align(n, 8).unwrap()
        }
        let mut p = Pool::default();
        let mut a = p.take(layout(1));
        let mut b = p.take(layout(65));
        let mut c = p.take(layout(64));
        let first = p.address(&mut a);
        assert_eq!(p.address(&mut b).addr() - first.addr(), 64);
        assert_eq!(p.address(&mut c).addr() - p.address(&mut b).addr(), 128);
        p.put(a);
        p.put(c);
        p.put(b);
        let mut full = p.take(layout(BLOCK * COUNT));
        assert_eq!(first, p.address(&mut full));
        let mut spill = p.take(layout(1025));
        assert!(matches!(spill.0, Storage::Direct { .. }));
        let address = p.address(&mut spill);
        p.put(full);
        let mut moved = Vec::from([spill]);
        assert_eq!(p.address(&mut moved[0]), address);
        p.put(moved.pop().unwrap());
        for alignment in [1, 8, 64, 128, 4096] {
            let mut slot = p.take(Layout::from_size_align(129, alignment).unwrap());
            assert_eq!(p.address(&mut slot).addr() % alignment, 0);
            p.put(slot);
        }
    }
}
