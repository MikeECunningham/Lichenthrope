//! Ordering shared engine arrays without exposing transient, moved-from
//! objects to a comparison. Sort a permutation first, then apply its cycles.
//! The fast path preserves the original Linux client's equal-key order,
//! including the 16-item partition threshold and right-child heap ties.
use super::element::{Ops, delete_bytes, new_bytes};
use crate::Ptr;

#[path = "order/indices.rs"]
pub(crate) mod indices;

impl Ops {
    pub(crate) unsafe fn order(
        &self,
        base: Ptr,
        end: Ptr,
        stable_order: bool,
        cmp: impl Fn(Ptr, Ptr) -> bool,
    ) {
        unsafe {
            self.permute(base, end, stable_order, None, cmp);
        }
    }
    pub(crate) unsafe fn rank(
        &self,
        first: Ptr,
        middle: Ptr,
        end: Ptr,
        cmp: impl Fn(Ptr, Ptr) -> bool,
    ) {
        if middle == end {
            return;
        }
        unsafe {
            let n = middle.offset_from_unsigned(first) / self.stride;
            self.permute(first, end, false, Some(n), cmp);
        }
    }
    unsafe fn permute(
        &self,
        base: Ptr,
        end: Ptr,
        stable_order: bool,
        rank: Option<usize>,
        cmp: impl Fn(Ptr, Ptr) -> bool,
    ) {
        if base == end {
            return;
        }
        unsafe {
            let count = end.offset_from_unsigned(base) / self.stride;
            if count < 2 {
                return;
            }
            let at = |i: usize| base.add(i * self.stride);
            let less = |a, b| cmp(at(a), at(b));
            let mut indices = indices::permutation(count, stable_order, rank, less);

            // Elements can own strings with inline data or intrusive
            // handles. Never bit-copy a nontrivial value between slots.
            let Some(first) = indices.iter().enumerate().position(|(i, &n)| i != n) else {
                return;
            };
            let tmp = new_bytes(self.stride);
            for i in first..count {
                if indices[i] == i {
                    continue;
                }
                self.transfer(tmp, at(i), self.stride, self.take);
                let mut at_index = i;
                while indices[at_index] != i {
                    let from = indices[at_index];
                    self.transfer(at(at_index), at(from), self.stride, self.shift);
                    indices[at_index] = at_index;
                    at_index = from;
                }
                self.transfer(at(at_index), tmp, self.stride, self.shift);
                indices[at_index] = at_index;
                if let Some(drop) = self.destroy {
                    drop(tmp);
                }
            }
            delete_bytes(tmp, self.stride);
        }
    }
}
