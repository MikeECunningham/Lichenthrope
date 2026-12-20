//! Borrowed traversal of chains and contiguous ranges in libstdc++.
//!
//! A list is circular and ends at its embedded sentinel. The unordered
//! containers keep a link to the first node after two bucket fields and
//! terminate with a null link. No bucket search or redistribution occurs
//! during traversal. A node must remain alive until advancement. Never cache
//! a next pointer across an engine call which might change the chain.
use super::{Ptr, cursor};

const WORD: usize = std::mem::size_of::<Ptr>();

#[inline]
pub(crate) unsafe fn init(dst: Ptr) {
    unsafe { dst.cast::<Ptr>().write(std::ptr::null_mut()) }
}

#[inline]
pub(crate) unsafe fn copy(dst: Ptr, src: Ptr) {
    unsafe { dst.cast::<Ptr>().write(cursor(src)) }
}

#[inline]
pub(crate) unsafe fn assign(dst: Ptr, src: Ptr) -> Ptr {
    unsafe { copy(dst, src) }
    dst
}

#[inline]
pub(crate) unsafe fn equal(a: Ptr, b: Ptr) -> bool {
    unsafe { cursor(a) == cursor(b) }
}

#[inline]
pub(crate) unsafe fn different(a: Ptr, b: Ptr) -> bool {
    unsafe { !equal(a, b) }
}

#[inline]
pub(crate) unsafe fn list_begin(dst: Ptr, head: Ptr) {
    unsafe { copy(dst, head) }
}

/// Return the first matching list node, or the embedded end sentinel.
/// Only pass live lists whose elements are aligned to at most one word.
/// The predicate may inspect the value, but may not modify the links.
#[inline]
pub(crate) unsafe fn list_find(head: Ptr, mut matches: impl FnMut(Ptr) -> bool) -> Ptr {
    unsafe {
        let mut node = cursor(head);
        while node != head && !matches(node.add(2 * WORD)) {
            node = cursor(node);
        }
        node
    }
}

#[inline]
pub(crate) unsafe fn list_end(dst: Ptr, head: Ptr) {
    unsafe { dst.cast::<Ptr>().write(head) }
}

#[inline]
pub(crate) unsafe fn chain_begin(dst: Ptr, table: Ptr) {
    unsafe { copy(dst, table.add(2 * WORD)) }
}

#[inline]
pub(crate) unsafe fn chain_end(dst: Ptr, _table: Ptr) {
    unsafe { init(dst) }
}

#[inline]
pub(crate) unsafe fn list_value(it: Ptr) -> Ptr {
    unsafe { cursor(it).add(2 * WORD) }
}

#[inline]
pub(crate) unsafe fn chain_value(it: Ptr) -> Ptr {
    unsafe { cursor(it).add(WORD) }
}

#[inline]
pub(crate) unsafe fn next(it: Ptr) -> Ptr {
    unsafe { assign(it, cursor(it)) }
}

#[inline]
pub(crate) unsafe fn previous(it: Ptr) -> Ptr {
    unsafe { assign(it, cursor(it).add(WORD)) }
}

#[inline]
pub(crate) unsafe fn reverse_value(it: Ptr) -> Ptr {
    unsafe { cursor(cursor(it).add(WORD)).add(2 * WORD) }
}

#[inline]
pub(crate) unsafe fn post(dst: Ptr, it: Ptr, _tag: i32) {
    unsafe {
        let old = cursor(it);
        next(it);
        dst.cast::<Ptr>().write(old);
    }
}

#[inline]
pub(crate) unsafe fn post_previous(dst: Ptr, it: Ptr, _tag: i32) {
    unsafe {
        let old = cursor(it);
        previous(it);
        dst.cast::<Ptr>().write(old);
    }
}

#[inline]
pub(crate) unsafe fn post_contiguous<const STRIDE: usize>(dst: Ptr, it: Ptr, _tag: i32) {
    unsafe {
        let old = cursor(it);
        it.cast::<Ptr>().write(old.add(STRIDE));
        dst.cast::<Ptr>().write(old);
    }
}

/// Reverse vector iterators store the address *after* their current item.
/// Incrementing the iterator decrements that address by one element.
pub(crate) unsafe fn post_back<const STRIDE: usize>(dst: Ptr, it: Ptr, _tag: i32) {
    unsafe {
        let old = cursor(it);
        back::<STRIDE>(it);
        dst.cast::<Ptr>().write(old);
    }
}
pub(crate) unsafe fn back<const STRIDE: usize>(it: Ptr) -> Ptr {
    unsafe { it.cast::<Ptr>().write(behind::<STRIDE>(it)) };
    it
}

pub(crate) unsafe fn behind<const STRIDE: usize>(it: Ptr) -> Ptr {
    unsafe { cursor(it).sub(STRIDE) }
}

pub(crate) unsafe fn distance_i32(end: Ptr, begin: Ptr) -> i64 {
    unsafe {
        let a = cursor(end).cast::<i32>();
        let b = cursor(begin).cast::<i32>();
        if a == b { 0 } else { a.offset_from(b) as i64 }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn reverse_views_start_one_past_their_first_item() {
        let mut steps = [[0u8; 56]; 3];
        let mut next = unsafe { steps.as_mut_ptr().add(3).cast::<u8>() };
        let it = (&raw mut next).cast();
        for step in steps.iter_mut().rev() {
            let expected = step.as_mut_ptr();
            unsafe {
                assert_eq!(behind::<56>(it), expected);
                assert_eq!(back::<56>(it), it);
                assert_eq!(next, expected);
            }
        }
        let mut scores = [1, 2, 3, 5];
        let mut begin = scores.as_mut_ptr().cast::<u8>();
        let mut end = unsafe { scores.as_mut_ptr().add(4).cast::<u8>() };
        let (first, last) = ((&raw mut begin).cast(), (&raw mut end).cast());
        unsafe {
            assert_eq!(distance_i32(last, first), 4);
            assert_eq!(distance_i32(first, last), -4);
            assert_eq!(distance_i32(last, last), 0);
        }
    }

    use super::*;
    #[repr(C)]
    struct Node {
        next: Ptr,
        prev: Ptr,
        value: u64,
    }
    fn location<T>(p: *mut T) -> Ptr {
        p.cast()
    }

    #[test]
    fn list_sentinel_is_the_end_in_both_directions() {
        let mut list = [std::ptr::null_mut::<u8>(); 3];
        let head = list.as_mut_ptr().cast();
        let mut a = Node {
            next: head,
            prev: head,
            value: 31,
        };
        let mut b = Node {
            next: head,
            prev: head,
            value: 47,
        };
        let mut current = head;
        let mut stop = head;
        let mut old = head;
        let (it, end, saved) = (
            location(&raw mut current),
            location(&raw mut stop),
            location(&raw mut old),
        );
        unsafe {
            list[0] = head;
            list[1] = head;
            assert_eq!(list_find(head, |_| unreachable!()), head);
            list_begin(it, head);
            list_end(end, head);
            assert!(equal(it, end));
            list[0] = location(&raw mut a);
            list[1] = location(&raw mut b);
            a.next = list[1];
            b.prev = list[0];
            assert_eq!(list_find(head, |_| true), list[0]);
            assert_eq!(list_find(head, |value| *value.cast::<u64>() == 47), list[1]);
            assert_eq!(list_find(head, |value| *value.cast::<u64>() == 55), head);
            list_begin(it, head);
            post(saved, it, 0);
            assert_eq!(*list_value(saved).cast::<u64>(), 31);
            assert_eq!(*list_value(it).cast::<u64>(), 47);
            next(it);
            assert!(equal(it, end));
            assert_eq!(*reverse_value(it).cast::<u64>(), 47);
            post_previous(saved, it, 0);
            assert!(equal(saved, end));
            assert_eq!(*reverse_value(it).cast::<u64>(), 31);
            previous(it);
            assert_eq!(cursor(it), list[0]);
        }
    }

    #[test]
    fn unordered_nodes_stop_at_null_and_follow_the_current_link() {
        let mut table = [std::ptr::null_mut::<u8>(); 7];
        let object = table.as_mut_ptr().cast();
        let mut a = [std::ptr::null_mut::<u8>(); 2];
        let mut b = [std::ptr::null_mut::<u8>(); 2];
        let mut start = object;
        let mut last = object;
        let (it, end) = (location(&raw mut start), location(&raw mut last));
        unsafe {
            chain_begin(it, object);
            chain_end(end, object);
            assert!(equal(it, end));
            table[2] = a.as_mut_ptr().cast();
            chain_begin(it, object);
            assert_eq!(chain_value(it), location(&raw mut a[1]));
            a[0] = b.as_mut_ptr().cast();
            next(it);
            assert_eq!(chain_value(it), location(&raw mut b[1]));
            next(it);
            assert!(equal(it, end));
        }
    }
}
