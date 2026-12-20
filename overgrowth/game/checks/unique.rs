#![allow(dead_code)]
type Ptr = *mut u8;
const NULL: Ptr = std::ptr::null_mut();
#[path = "../src/view/element.rs"]
mod element;
#[path = "../src/view/unique.rs"]
mod unique;
unsafe extern "C" {
    fn dispose(p: Ptr);
}

macro_rules! exercise {
    ($name:ident($($arg:ident),+), $operation:expr) => {
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($arg: Ptr),+) { unsafe { $operation; } }
    }
}
exercise!(init_custom(p, v, d), unique::custom(p,v,d));
exercise!(retire_file(p), unique::drop_file(p));
exercise!(retire_custom(p), unique::drop_custom(p));
exercise!(replace_custom(p,v), unique::reset_custom(p,v));
exercise!(construct(p,v), unique::adopt(p,v));
exercise!(transfer(p,q), unique::assign(p,q,dispose));
exercise!(reset(p,v), unique::reset(p,v,dispose));
exercise!(retire(p), unique::destroy(p,dispose));
#[unsafe(no_mangle)]
pub unsafe extern "C" fn release(p: Ptr) -> Ptr {
    unsafe { unique::release(p) }
}
