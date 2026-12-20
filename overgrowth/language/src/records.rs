//! Small compiler records shared with the AngelScript 2.32 headers.
//! Altered from Andreas Jonsson's implementation. See ../LICENSE.
//!
//! # Safety
//! Callers supply initialized source objects and exact record storage
//! checked in abi/*.cpp. A declaration owns its strings and arrays.
//! Syntax nodes and file pointers inside these records are non-owning.
use super::{
    Ptr,
    array::{Array, Element, Text},
    as_datatype, as_string,
};
use std::ptr;

pub(super) unsafe fn copy(dst: Ptr, src: Ptr, n: u64) -> Ptr {
    if n != 0 {
        unsafe {
            ptr::copy_nonoverlapping(src, dst, n as usize);
        }
    }
    dst
}
pub(super) unsafe fn fill(dst: Ptr, value: i32, n: u64) -> Ptr {
    if n != 0 {
        unsafe {
            dst.write_bytes(value as u8, n as usize);
        }
    }
    dst
}
pub(super) unsafe fn length(text: Ptr) -> u64 {
    unsafe { std::ffi::CStr::from_ptr(text.cast()).count_bytes() as u64 }
}
pub(super) unsafe fn compare_n(a: Ptr, b: Ptr, n: u64) -> i32 {
    unsafe {
        for i in 0..n as usize {
            let l = a.add(i).read();
            let r = b.add(i).read();
            if l != r || l == 0 {
                return i32::from(l) - i32::from(r);
            }
        }
        0
    }
}
pub(super) unsafe fn compare(a: Ptr, b: Ptr) -> i32 {
    unsafe { compare_n(a, b, u64::MAX) }
}

pub(super) unsafe fn named<const N: usize, const NAME: usize>(dst: Ptr) {
    unsafe {
        dst.write_bytes(0, N);
        as_string::init(dst.add(NAME));
    }
}

pub(super) unsafe extern "C" fn drop_name<const NAME: usize>(p: Ptr) {
    unsafe { as_string::destroy(p.add(NAME)) }
}
pub(super) unsafe fn typed<const N: usize, const NAME: usize, const TYPE: usize>(dst: Ptr) {
    unsafe {
        named::<N, NAME>(dst);
        as_datatype::init(dst.add(TYPE));
    }
}
pub(super) unsafe extern "C" fn drop_typed<const NAME: usize, const TYPE: usize>(p: Ptr) {
    unsafe {
        as_datatype::destroy(p.add(TYPE));
        as_string::destroy(p.add(NAME));
    }
}

pub(super) unsafe fn init_object_property(dst: Ptr) {
    unsafe {
        typed::<64, 0, 24>(dst);
        dst.add(52).cast::<u32>().write(u32::MAX);
    }
}
pub(super) unsafe fn copy_object_property(dst: Ptr, src: Ptr) {
    unsafe {
        as_string::copy(dst, src);
        as_datatype::init_from(dst.add(24), src.add(24));
        ptr::copy_nonoverlapping(src.add(48), dst.add(48), 16);
    }
}

pub(super) unsafe extern "C" fn drop_function(p: Ptr) {
    unsafe {
        Array::<Text>::destroy(p.add(48));
        drop_name::<16>(p);
    }
}
pub(super) unsafe extern "C" fn drop_class(p: Ptr) {
    unsafe {
        Array::<Property>::destroy(p.add(64));
        drop_name::<16>(p);
    }
}

pub(super) unsafe fn init_property(dst: Ptr, name: Ptr, node: Ptr, init: Ptr, file: Ptr) {
    unsafe {
        as_string::copy(dst, name);
        dst.add(24).cast::<[Ptr; 3]>().write([node, init, file]);
    }
}
pub(super) struct Property;
impl Element for Property {
    const WIDTH: usize = 48;
    unsafe fn create(dst: Ptr) {
        unsafe { named::<48, 0>(dst) }
    }
    unsafe fn destroy(dst: Ptr) {
        unsafe { as_string::destroy(dst) }
    }
    unsafe fn assign(dst: Ptr, src: Ptr) {
        unsafe {
            as_string::assign_copy(dst, src);
            ptr::copy(src.add(24), dst.add(24), 24);
        }
    }
}

pub(super) unsafe fn init_message(dst: Ptr) {
    unsafe {
        named::<64, 0>(dst);
        as_string::init(dst.add(40));
    }
}
pub(super) unsafe extern "C" fn drop_message(p: Ptr) {
    unsafe {
        as_string::destroy(p.add(40));
        as_string::destroy(p);
    }
}

pub(super) unsafe fn assign_token(dst: Ptr, src: Ptr) -> Ptr {
    unsafe {
        ptr::copy(src, dst, 24);
    }
    dst
}

pub(super) unsafe fn assign_behaviour(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        unsafe {
            ptr::copy_nonoverlapping(src, dst, 64);
            for field in [64, 96] {
                Array::<i32>::assign(dst.add(field), src.add(field));
            }
        }
    }
    dst
}

/// Addresses and locations alternate, with column bits above bit 19.
/// A constructor may initialize fields declared before its body. Its
/// locations need the minimum qualifying line, independent of order.
pub(super) fn next_line(words: &[i32], declared: i32, line: i32, constructor: bool) -> i32 {
    const MASK: i32 = 0xfffff;
    let start = declared & MASK;
    let mut lines = words.as_chunks::<2>().0.iter().map(|pair| pair[1] & MASK);
    if !constructor {
        if line < start || lines.clone().next_back().is_none_or(|last| line > last) {
            return -1;
        }
        return lines.find(|&n| n >= line).unwrap_or(-1);
    }
    let mut first = start;
    let mut candidate = None;
    for n in lines {
        first = first.min(n);
        if n >= line && candidate.is_none_or(|best| n < best) {
            candidate = Some(n);
        }
    }
    if line < first {
        -1
    } else {
        candidate.unwrap_or(-1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn constructor_initialization_can_precede_declaration() {
        let code = [0, 22 | (79 << 20), 8, 4, 12, 23, 16, 9];
        assert_eq!(next_line(&code, 20, 3, true), -1);
        assert_eq!(next_line(&code, 20, 4, true), 4);
        assert_eq!(next_line(&code, 20, 6, true), 9);
        assert_eq!(next_line(&code, 20, 20, true), 22);
        assert_eq!(next_line(&code, 20, 22, true), 22);
        assert_eq!(next_line(&code, 20, 24, true), -1);
        assert_eq!(next_line(&code, 20, 6, false), -1);
        assert_eq!(next_line(&code[..2], 20, 20, false), 22);
        assert_eq!(next_line(&[], 20, 20, false), -1);
    }
}
