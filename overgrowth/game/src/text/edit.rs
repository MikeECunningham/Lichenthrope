//! Editing and concatenation for script, path and message strings.
//! Keep the overload-specific ownership rules. In particular the two
//! rvalue case may preserve the entire first operand.
use super::{
    Ptr, append_byte,
    buffer::{self, Span, splice},
    bytes, lich_std_create, lich_std_string, literal, move_to,
};

pub(crate) unsafe fn erase(s: Ptr, at: u64, count: u64) -> Ptr {
    unsafe { splice(s, at as _, count as _, std::ptr::null(), 0) }
}
pub(crate) unsafe fn insert(s: Ptr, at: u64, other: Ptr) -> Ptr {
    unsafe {
        let b = lich_std_string(other);
        splice(s, at as _, 0, b.data, b.len)
    }
}
pub(crate) unsafe fn replace_c(s: Ptr, at: u64, count: u64, c: Ptr) -> Ptr {
    unsafe { splice(s, at as _, count as _, c, literal(c).len()) }
}
pub(crate) unsafe fn insert_c(s: Ptr, at: u64, c: Ptr) -> Ptr {
    unsafe { replace_c(s, at, 0, c) }
}
pub(crate) unsafe fn push(s: Ptr, byte: i8) {
    unsafe {
        append_byte(s, byte);
    }
}
pub(crate) unsafe fn pop(s: Ptr) {
    unsafe {
        let len = lich_std_string(s).len;
        assert!(len > 0);
        erase(s, (len - 1) as u64, 1);
    }
}
pub(crate) unsafe fn resize(s: Ptr, len: u64) {
    let n = len as usize;
    unsafe {
        let old = lich_std_string(s).len;
        splice(
            s,
            old.min(n),
            old.saturating_sub(n),
            std::ptr::null(),
            n.saturating_sub(old),
        );
    }
}
pub(crate) unsafe fn less(a: Ptr, b: Ptr) -> bool {
    unsafe { bytes(a) < bytes(b) }
}
pub(crate) unsafe fn equal_left_c(a: Ptr, b: Ptr) -> bool {
    unsafe { literal(a) == bytes(b) }
}
pub(crate) unsafe fn replace_char(start: Ptr, end: Ptr, old: Ptr, new: Ptr) {
    unsafe {
        let mut p = start.cast::<Ptr>().read();
        let stop = end.cast::<Ptr>().read();
        while p != stop {
            if p.read() == old.read() {
                p.write(new.read());
            }
            p = p.add(1);
        }
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Input {
    Borrow,
    Take,
    Literal,
}
use Input::*;
impl Input {
    unsafe fn span(self, p: Ptr) -> Span {
        unsafe {
            if self == Literal {
                Span {
                    data: p,
                    len: literal(p).len(),
                }
            } else {
                lich_std_string(p)
            }
        }
    }
}

unsafe fn join(dst: Ptr, a: Ptr, b: Ptr, left: Input, right: Input) {
    unsafe {
        let x = left.span(a);
        let y = right.span(b);
        let n = x.len.checked_add(y.len).unwrap();
        if right == Take && (left != Take || (n > buffer::room(a) && n <= buffer::room(b))) {
            splice(b, 0, 0, x.data, x.len);
            move_to(dst, b);
        } else if left == Take {
            buffer::append_n(a, y.data.cast_mut(), y.len as _);
            move_to(dst, a);
        } else {
            buffer::concat(dst, x, y);
        }
    }
}
macro_rules! concat {
    ($func:ident, $a:ident, $b:ident) => {
        pub(crate) unsafe fn $func(dst: Ptr, a: Ptr, b: Ptr) {
            unsafe { join(dst, a, b, $a, $b) }
        }
    };
}
concat!(append_literal, Take, Literal);
concat!(copy_prefix, Literal, Borrow);
concat!(copy_suffix, Borrow, Literal);
concat!(prepend_literal, Literal, Take);
concat!(append, Take, Borrow);
concat!(combine, Take, Take);
concat!(copy_pair, Borrow, Borrow);
concat!(prepend, Borrow, Take);

// Integer conversion is independent of locale. Preserve the SDK's %f
// decimal representation for floats, including signed zero and inf/nan.
pub(crate) unsafe fn decimal<T: std::fmt::Display>(out: Ptr, value: T) {
    let digits = value.to_string();
    unsafe { lich_std_create(out, digits.as_ptr(), digits.len()) }
}
pub(crate) unsafe fn decimal_float(out: Ptr, value: f32) {
    unsafe { fixed_point::<96>(out, value.into()) }
}

pub(crate) unsafe fn decimal_double(out: Ptr, value: f64) {
    // DBL_MAX has 309 digits before the decimal point.
    unsafe { fixed_point::<384>(out, value) }
}
unsafe fn fixed_point<const CAP: usize>(out: Ptr, value: f64) {
    unsafe extern "C" {
        fn snprintf(buf: Ptr, n: u64, format: Ptr, ...) -> i32;
    }
    let mut scratch = [0; CAP];
    unsafe {
        let n = snprintf(
            scratch.as_mut_ptr(),
            scratch.len() as u64,
            c"%f".as_ptr().cast_mut().cast(),
            value,
        );
        assert!((n as usize) < scratch.len());
        lich_std_create(out, scratch.as_ptr(), n as usize);
    }
}
