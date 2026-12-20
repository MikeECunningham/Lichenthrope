//! Non-contiguous input ranges from graphics history, ordered score maps
//! and campaign text. The input remains borrowed until construction ends.

use super::super::{cursor, tree};
use super::{Ops, Ptr};

use super::super::deque::Cursor;

impl Ops {
    /// Copy a double range from the segmented frame-time deque. The first
    /// and last blocks can both be partial, including an empty end block.
    pub(crate) unsafe fn init_frame_times(&self, owner: Ptr, first: Ptr, last: Ptr) {
        unsafe {
            assert_eq!(self.stride, size_of::<f64>());
            let begin = first.cast::<Cursor>().read();
            let limit = last.cast::<Cursor>().read();
            let mut out = self.allocate(limit.distance(begin));
            out.end = self.deque_extract(first, last, out.begin);
            out.store(owner);
        }
    }

    /// The score table stores a const int key followed by an int score.
    /// Iterate over its ordered nodes, constructing mutable key/value pairs
    /// in that same order without ever treating a node as the vector type.
    pub(crate) unsafe fn init_scores(&self, owner: Ptr, first: Ptr, last: Ptr) {
        unsafe {
            assert_eq!(self.stride, size_of::<[i32; 2]>());
            let pairs = tree_values::<[i32; 2]>(first, last);
            let mut out = self.allocate(self.size(pairs.len() as u64));
            for pair in pairs {
                out.end.cast::<[i32; 2]>().write(pair);
                out.end = out.end.add(self.stride);
            }
            out.store(owner);
        }
    }

    pub(crate) unsafe fn assign_keys(&self, owner: Ptr, first: Ptr, last: Ptr) {
        unsafe {
            assert_eq!(self.stride, size_of::<i32>());
            let keys = tree_values::<i32>(first, last);
            let begin = keys.as_ptr().cast_mut().cast::<u8>();
            self.assign_range(
                owner,
                begin,
                begin.wrapping_add(size_of_val(keys.as_slice())),
            );
        }
    }

    /// Campaign faction names borrow the source strings. The view is two
    /// words, unlike the four-word string from which it was constructed.
    pub(crate) unsafe fn init_text_views(&self, owner: Ptr, first: Ptr, last: Ptr) {
        unsafe {
            let mut src = cursor(first);
            let end = cursor(last);
            const STRING_BYTES: usize = 32;
            assert_eq!(self.stride, 2 * size_of::<Ptr>());
            let count = (end.addr() - src.addr()) / STRING_BYTES;
            let mut out = self.allocate(self.size(count as u64));
            while src != end {
                std::ptr::copy_nonoverlapping(src, out.end, self.stride);
                out.end = out.end.add(self.stride);
                src = src.add(STRING_BYTES);
            }
            out.store(owner);
        }
    }
}

unsafe fn tree_values<T: Copy>(first: Ptr, last: Ptr) -> Vec<T> {
    unsafe {
        let mut node = cursor(first);
        let end = cursor(last);
        let iter = (&raw mut node).cast();
        let mut values = Vec::new();
        while cursor(iter) != end {
            values.push(tree::value(iter).cast::<T>().read());
            tree::next(iter);
        }
        values
    }
}
