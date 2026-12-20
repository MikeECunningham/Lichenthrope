//! Thin Linux SDK operations. Integer widths inside the translated code
//! are fixed, while the system allocator and IO use pointer-sized counts.
pub(crate) mod c_string;
use crate::Ptr;
use std::ffi::{CStr, c_void};

unsafe extern "C" {
    fn malloc(len: usize) -> *mut c_void;
    fn calloc(count: usize, size: usize) -> *mut c_void;
    fn realloc(p: *mut c_void, len: usize) -> *mut c_void;
    fn free(p: *mut c_void);
    fn memcmp(a: *const c_void, b: *const c_void, n: usize) -> i32;
    fn read(fd: i32, buf: *mut c_void, n: usize) -> isize;
    fn write(fd: i32, buf: *const c_void, n: usize) -> isize;
}

pub(crate) unsafe extern "C" fn allocation(n: u64) -> Ptr {
    unsafe { malloc(n as usize).cast() }
}
pub(crate) unsafe extern "C" fn zeroed(count: u64, n: u64) -> Ptr {
    unsafe { calloc(count as usize, n as usize).cast() }
}
pub(crate) unsafe extern "C" fn resize(p: Ptr, n: u64) -> Ptr {
    unsafe { realloc(p.cast(), n as usize).cast() }
}
pub(crate) unsafe extern "C" fn release(p: Ptr) {
    unsafe { free(p.cast()) }
}
pub(crate) unsafe extern "C" fn compare(a: Ptr, b: Ptr, n: u64) -> i32 {
    if n == 0 {
        return 0;
    }
    unsafe { memcmp(a.cast(), b.cast(), n as usize) }
}
pub(crate) unsafe extern "C" fn length(p: Ptr) -> u64 {
    unsafe { CStr::from_ptr(p.cast()).count_bytes() as u64 }
}
pub(crate) unsafe extern "C" fn read_fd(fd: i32, p: Ptr, n: u64) -> i64 {
    unsafe { read(fd, p.cast(), n as usize) as i64 }
}
pub(crate) unsafe extern "C" fn write_fd(fd: i32, p: Ptr, n: u64) -> i64 {
    unsafe { write(fd, p.cast(), n as usize) as i64 }
}
pub(crate) unsafe extern "C" fn copy(dest: Ptr, src: Ptr, n: u64) -> Ptr {
    if n != 0 {
        unsafe { std::ptr::copy_nonoverlapping(src, dest, n as usize) }
    }
    dest
}
pub(crate) unsafe extern "C" fn relocate(dest: Ptr, src: Ptr, n: u64) -> Ptr {
    if n != 0 {
        unsafe { std::ptr::copy(src, dest, n as usize) }
    }
    dest
}
pub(crate) unsafe extern "C" fn fill(dest: Ptr, value: i32, n: u64) -> Ptr {
    if n != 0 {
        unsafe { dest.write_bytes(value as u8, n as usize) }
    }
    dest
}

pub(crate) extern "C" fn magnitude(x: f32) -> f32 {
    x.abs()
}
pub(crate) extern "C" fn magnitude64(x: f64) -> f64 {
    x.abs()
}
pub(crate) extern "C" fn finite(x: f32) -> bool {
    x.is_finite()
}
pub(crate) extern "C" fn finite64(x: f64) -> bool {
    x.is_finite()
}
pub(crate) extern "C" fn floor32(x: f32) -> f32 {
    x.floor()
}
pub(crate) extern "C" fn ceil32(x: f32) -> f32 {
    x.ceil()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn overlapping_slide_and_byte_fill() {
        let mut row = *b"input_";
        let p = row.as_mut_ptr();
        unsafe {
            assert_eq!(relocate(p.add(1), p, 5), p.add(1));
            assert_eq!(fill(p, 0x17e, 1), p);
        }
        assert_eq!(&row, b"~input");
    }
}
