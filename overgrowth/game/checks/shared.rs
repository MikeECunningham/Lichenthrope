//! Exercises the production primitives with live SDK objects.
#![allow(dead_code)]
type Ptr = *mut u8;
const NULL: Ptr = std::ptr::null_mut();
#[path = "../src/view/element.rs"]
mod element;
#[path = "../src/view/shared.rs"]
mod shared;

macro_rules! expose {
    ($name:ident,$op:ident,$($arg:ident),+) => {
        #[unsafe(no_mangle)]
        unsafe extern "C" fn $name($($arg:Ptr),+){
            unsafe{ shared::$op($($arg),+); }
        }
    };
}
expose!(blank, empty, p);
expose!(clear_owner, reset, p);
expose!(copy_owner, copy, dst, src);
expose!(move_owner, take, dst, src);
expose!(set_owner, assign, dst, src);
expose!(transfer_owner, transfer, dst, src);
expose!(drop_owner, destroy, p);
#[unsafe(no_mangle)]
unsafe extern "C" fn make_owner(p: Ptr, item: Ptr, table: *const ()) {
    unsafe {
        shared::adopt(p, item, table);
    }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn call_moved(p: Ptr, f: unsafe extern "C" fn(Ptr, Ptr)) {
    unsafe {
        shared::moved(p, |q| f(p, q));
    }
}

expose!(virtual_owner, adopt_virtual, dst, src);
