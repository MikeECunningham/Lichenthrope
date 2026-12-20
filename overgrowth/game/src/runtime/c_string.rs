//! Fixed-size buffers shared with platform and asset APIs.
use crate::Ptr;

/// Utility/strings.h strscpy. The result distinguishes a truncated source,
/// a null source and a zero capacity. Short strings zero the entire tail,
/// including storage that could previously contain a longer filename.
pub(crate) unsafe fn copy_terminated(dst: Ptr, src: Ptr, capacity: u64) -> i32 {
    let capacity = capacity as usize;
    if capacity == 0 {
        return 3;
    }
    if src.is_null() {
        unsafe { dst.write_bytes(0, capacity) };
        return 2;
    }
    unsafe {
        let length = libc::strnlen(src.cast(), capacity);
        let written = length.min(capacity - 1);
        std::ptr::copy(src, dst, written);
        dst.add(written).write_bytes(0, capacity - written);
        i32::from(length == capacity)
    }
}

// Use the platform's C parsing rules for whitespace, exponents and partial
// numeric prefixes just as the original game and XML loader do.
pub(crate) unsafe fn to_int(src: Ptr) -> i32 {
    unsafe { libc::strtol(src.cast(), std::ptr::null_mut(), 10) as i32 }
}

pub(crate) unsafe fn to_double(src: Ptr) -> f64 {
    unsafe { libc::strtod(src.cast(), std::ptr::null_mut()) }
}

// fixed_string<N>::set reports truncation but always fills the rest of
// the declared buffer. The mod manifest parser uses the report for flags.
pub(crate) unsafe fn fill<const N: u64>(dst: Ptr, src: Ptr) -> i32 {
    unsafe { copy_terminated(dst, src, N) }
}
pub(crate) unsafe fn init_type(dst: Ptr, src: Ptr) {
    unsafe {
        fill::<17>(dst, src);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boundaries_and_zero_padding() {
        let mut output = [0xab; 10];
        let dst = output.as_mut_ptr();
        let mut source = *b"abc\0";
        unsafe {
            assert_eq!(copy_terminated(dst, source.as_mut_ptr(), 0), 3);
            assert_eq!(output, [0xab; 10]);
            assert_eq!(copy_terminated(dst, source.as_mut_ptr(), 3), 1);
            assert_eq!(&output[..4], b"ab\0\xab");
            assert_eq!(copy_terminated(dst, source.as_mut_ptr(), 4), 0);
            assert_eq!(&output[..5], b"abc\0\xab");
            assert_eq!(copy_terminated(dst, source.as_mut_ptr(), 9), 0);
            assert_eq!(&output, b"abc\0\0\0\0\0\0\xab");
            assert_eq!(copy_terminated(dst, std::ptr::null_mut(), 9), 2);
            assert_eq!(&output[..9], &[0; 9]);
            assert_eq!(output[9], 0xab);
        }
    }
}
