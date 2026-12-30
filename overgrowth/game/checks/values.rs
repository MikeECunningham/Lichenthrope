//! Link the shipping storage routines directly into the SDK test.
#![allow(dead_code, unused_imports, unused_macros)]
type Ptr = *mut u8;
const NULL: Ptr = std::ptr::null_mut();
#[path = "../src/view/contiguous.rs"]
mod contiguous;
use contiguous::Elements;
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
unsafe fn set_pointer(p: Ptr, v: Ptr) {
    unsafe {
        p.cast::<Ptr>().write(v);
    }
}
#[path = "../src/view/scan.rs"]
mod scan;
#[path = "../src/view/vector.rs"]
mod vector;

#[path = "../src/view/pair.rs"]
mod pair;
mod sdk {
    use crate::Ptr;
    unsafe extern "C" {
        #[link_name = "lich_sdk_basic_ostream_append_v3"]
        pub(crate) fn basic_ostream_append_v3(dst: Ptr, n: f32) -> Ptr;
        #[link_name = "lich_sdk_std_append"]
        pub(crate) fn std_append(dst: Ptr, literal: Ptr) -> Ptr;
    }
}
#[path = "../src/text.rs"]
mod text;
fn c_text(text: &'static std::ffi::CStr) -> Ptr {
    text.as_ptr().cast_mut().cast()
}

#[unsafe(no_mangle)]
unsafe extern "C" fn move_create(dst: Ptr, src: Ptr) {
    unsafe { text::move_to(dst, src) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn move_assign(dst: Ptr, src: Ptr) -> Ptr {
    unsafe { text::replace(dst, src) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn dispose(src: Ptr) {
    unsafe { text::destroy(src) }
}
#[unsafe(no_mangle)]
unsafe extern "C" fn extend(dst: Ptr, p: Ptr, n: u64) -> Ptr {
    unsafe { text::append_n(dst, p, n) }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn compose(dst: Ptr, a: Ptr, b: Ptr, kind: i32) {
    use pair::*;
    unsafe {
        match kind {
            0 => create::<Text, Text>(dst, a, b),
            1 => create::<TakeText, TakeText>(dst, a, b),
            2 => create::<Literal, Literal>(dst, a, b),
            3 => create::<Indirect, Text>(dst, a, b),
            4 => create::<u32, Indices>(dst, a, b),
            5 => create::<Text, TakeVector>(dst, a, b),
            6 => promote(dst, a),
            7 => empty::<Literal, u32>(dst),
            8 => create::<u8, u32>(dst, a, b),
            9 => dispose::<Text, Text>(dst),
            10 => dispose::<Text, TakeVector>(dst),
            11 => dispose::<u32, Indices>(dst),
            12 => assert_eq!(text::stream_vec3(dst, a), dst),
            _ => unreachable!(),
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn text_op(op: u32, p: Ptr, q: Ptr, at: u64, n: u64) {
    use text::edit::*;
    unsafe {
        match op {
            11 => assert_eq!(insert(p, at, q), p),
            12 => assert_eq!(replace_c(p, at, 0, q), p),
            13 => assert_eq!(replace_c(p, at, n, q), p),
            14 => assert_eq!(erase(p, at, n), p),
            15 => resize(p, n),
            16 => push(p, n as i8),
            17 => pop(p),
            _ => unreachable!(),
        }
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn join_text(op: u32, out: Ptr, a: Ptr, b: Ptr) {
    use text::edit::*;
    unsafe {
        match op {
            0 => append_literal(out, a, b),
            1 => copy_prefix(out, a, b),
            2 => copy_suffix(out, a, b),
            3 => prepend_literal(out, a, b),
            4 => append(out, a, b),
            5 => combine(out, a, b),
            6 => copy_pair(out, a, b),
            7 => prepend(out, a, b),
            8 => decimal_float(out, a.cast::<f32>().read()),
            _ => unreachable!(),
        }
    }
}
