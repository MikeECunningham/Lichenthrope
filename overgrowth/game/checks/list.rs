//! Standalone test driver. The table and storage operations are the ones
//! compiled into the game. The harness passes in actual C++ list objects.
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
#[path = "../src/view/element.rs"]
mod element;
#[path = "../src/view/list.rs"]
mod list;
#[path = "../src/view/owners.rs"]
mod owners;
use element::Ops;

#[unsafe(no_mangle)]
unsafe extern "C" fn make_list() -> Ptr {
    unsafe { list::create() }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn change(ops: &Ops, owner: Ptr, what: i32, data: Ptr, other: Ptr, n: u64) {
    unsafe {
        match what {
            0 => ops.list_push(owner, data, false, false),
            1 => ops.list_push(owner, data, true, false),
            2 => ops.list_push(owner, data, false, true),
            3 => ops.list_resize(owner, n),
            4 => ops.list_pop(owner),
            5 => ops.list_erase(other, owner, data),
            6 => ops.list_clear(owner),
            7 => {
                assert_eq!(ops.list_assign(owner, other), owner);
            }
            8 => list::sort(owner, data),
            9 => list::splice(owner, data, other),
            10 => ops.list_copy(owner, other),
            11 => ops.list_delete(owner),
            12 => ops.remove_pointer(owner, data),
            _ => unreachable!(),
        }
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn verify(owner: Ptr, len: u64, front: Ptr, back: Ptr) {
    unsafe {
        assert_eq!(list::size(owner), len);
        assert_eq!(list::empty(owner), len == 0);
        if len != 0 {
            assert_eq!(list::front(owner), front);
            assert_eq!(list::back(owner), back);
        }
    }
}
