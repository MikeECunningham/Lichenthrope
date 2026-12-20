//! Standalone test driver. The table and storage operations are the ones
//! compiled into the game. The harness passes in actual C++ deque objects.
#![allow(dead_code, unused_imports, unused_macros)]

type Ptr = *mut u8;
const NULL: Ptr = std::ptr::null_mut();
#[path = "../src/view/iter.rs"]
mod iter;
#[path = "../src/view/tree.rs"]
mod tree;
unsafe fn cursor(it: Ptr) -> Ptr {
    unsafe { it.cast::<Ptr>().read() }
}
#[path = "../src/view/deque.rs"]
mod deque;
#[path = "../src/view/element.rs"]
mod element;
#[path = "../src/view/owners.rs"]
mod owners;
use element::Ops;

#[unsafe(no_mangle)]
unsafe extern "C" fn change(ops: &Ops, owner: Ptr, op: i32, data: Ptr, out: Ptr) {
    unsafe {
        match op {
            0 => ops.deque_init(owner),
            1 => ops.deque_push(owner, data, false, false),
            2 => ops.deque_push(owner, data, true, false),
            3 => ops.deque_push(owner, data, false, true),
            4 => ops.deque_pop(owner, true),
            5 => ops.deque_pop(owner, false),
            6 => ops.deque_erase(out, owner, data),
            7 => ops.deque_clear(owner),
            8 => {
                assert_eq!(ops.deque_replace(owner, data, false), owner);
            }
            9 => {
                assert_eq!(ops.deque_replace(owner, data, true), owner);
            }
            10 => ops.deque_move(owner, data),
            11 => ops.deque_release(owner),
            12 => deque::swap(owner, data),
            _ => unreachable!(),
        }
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn verify(ops: &Ops, owner: Ptr, n: u64, values: *const Ptr) {
    unsafe {
        assert_eq!(ops.deque_size(owner), n);
        assert_eq!(deque::empty(owner), n == 0);
        if n > 0 {
            assert_eq!(deque::front(owner), values.read());
            assert_eq!(ops.deque_back(owner), values.add((n - 1) as usize).read());
        }
        let mut it = [0usize; 4];
        let mut aux = [0usize; 4];
        let cursor = it.as_mut_ptr().cast();
        let copy = aux.as_mut_ptr().cast();
        deque::iter_init(cursor);
        deque::begin_iter(cursor, owner);
        for i in 0..n {
            let expected = values.add(i as usize).read();
            assert_eq!(ops.deque_at(owner, i), expected);
            ops.deque_post(copy, cursor);
            assert_eq!(deque::iter_get(copy), expected);
        }
        deque::end_iter(copy, owner);
        assert_eq!(it, aux);
        for i in (0..n).rev() {
            let expected = values.add(i as usize).read();
            assert_eq!(ops.deque_reverse(cursor), expected);
            ops.deque_step(cursor, true);
            assert_eq!(deque::iter_get(cursor), expected);
        }
        deque::begin_iter(copy, owner);
        assert_eq!(it, aux);
    }
}
