//! Standalone driver for the production ordering algorithm.
#![allow(dead_code)]
type Ptr = *mut u8;
#[path = "../src/view/element.rs"]
mod element;
#[path = "../src/view/order.rs"]
mod order;
#[unsafe(no_mangle)]
unsafe extern "C" fn run(ops: &element::Ops, base: Ptr, end: Ptr, stable: bool) {
    unsafe {
        ops.order(base, end, stable, |a, b| {
            a.cast::<i32>().read() < b.cast::<i32>().read()
        });
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn pick(ops: &element::Ops, base: Ptr, middle: Ptr, end: Ptr) {
    unsafe {
        ops.rank(base, middle, end, |a, b| {
            a.cast::<i32>().read() < b.cast::<i32>().read()
        });
    }
}
