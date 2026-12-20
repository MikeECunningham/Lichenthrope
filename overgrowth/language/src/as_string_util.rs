//! Altered Rust implementation of AngelScript 2.32 as_string_util.cpp.
//! Copyright Andreas Jonsson. See ../LICENSE for the original notice.
//!
//! Input strings belong to the parser. Numeric scans must stop at the first
//! nonmatching byte (often another token), and report bytes consumed.
use super::Ptr;
use std::cmp::Ordering;

#[unsafe(export_name = "_Z16asCompareStringsPKcmS0_m")]
pub(super) unsafe extern "C" fn compare(left: Ptr, n: u64, right: Ptr, m: u64) -> i32 {
    // The SDK orders a proper prefix *after* the longer string. For a
    // mismatch inside the common part it returns the unsigned byte delta.
    let m = if right.is_null() { 0 } else { m };
    for i in 0..n.min(m) as usize {
        let diff = unsafe { i32::from(left.add(i).read()) - i32::from(right.add(i).read()) };
        if diff != 0 {
            return diff;
        }
    }
    match n.cmp(&m) {
        Ordering::Less => 1,
        Ordering::Equal => 0,
        Ordering::Greater => -1,
    }
}

// Compute the scale independently of libc, LLVM pow intrinsics, and locale.
// The Linux reference rounds two in-range powers one ULP above the nearest
// decimal conversion. Keep those exact bits, even on other target CPUs.
// vm_numbers.cpp compares every possible finite power against the SDK.
fn decimal_scale(exponent: i32) -> f64 {
    // Recorded games use the same pinned library here and at execution.
    // The standalone SDK probe and legacy sessions use Linux semantics.
    if let Some(power) = super::arithmetic::simulation_power() {
        return power(10.0, f64::from(exponent));
    }
    match exponent {
        ..=-324 => 0.0,
        309.. => f64::INFINITY,
        23 => f64::from_bits(0x44b5_2d02_c7e1_4af7),
        210 => f64::from_bits(0x6b88_557f_3132_6bbc),
        _ => {
            let n = exponent.unsigned_abs();
            let mut literal = *b"1e+000";
            if exponent < 0 {
                literal[2] = b'-';
            }
            literal[3] += (n / 100) as u8;
            literal[4] += (n / 10 % 10) as u8;
            literal[5] += (n % 10) as u8;
            std::str::from_utf8(&literal).unwrap().parse().unwrap()
        }
    }
}

#[unsafe(export_name = "_Z18asStringScanDoublePKcPm")]
pub(crate) unsafe extern "C" fn scan_double(text: Ptr, consumed: Ptr) -> f64 {
    // Do not parse the mantissa in one operation. The compiler accumulates
    // it digit by digit and rounds each multiply and add separately.
    unsafe {
        let mut i = 0;
        let mut value = 0.0;
        while let digit @ b'0'..=b'9' = text.add(i).read() {
            value = value * 10.0 + f64::from(digit - b'0');
            i += 1;
        }
        if text.add(i).read() == b'.' {
            i += 1;
            let mut fraction = 0.1;
            while let digit @ b'0'..=b'9' = text.add(i).read() {
                value += fraction * f64::from(digit - b'0');
                fraction *= 0.1;
                i += 1;
            }
        }
        if matches!(text.add(i).read(), b'e' | b'E') {
            i += 1;
            let sign = text.add(i).read();
            if matches!(sign, b'-' | b'+') {
                i += 1;
            }
            let mut exponent = 0i32;
            while let digit @ b'0'..=b'9' = text.add(i).read() {
                exponent = exponent
                    .wrapping_mul(10)
                    .wrapping_add(i32::from(digit - b'0'));
                i += 1;
            }
            if sign == b'-' {
                exponent = exponent.wrapping_neg();
            }
            if exponent != 0 {
                value *= decimal_scale(exponent);
            }
        }
        if !consumed.is_null() {
            consumed.cast::<usize>().write(i);
        }
        value
    }
}

#[unsafe(export_name = "_Z18asStringScanUInt64PKciPmPb")]
pub(crate) unsafe extern "C" fn scan_integer(
    text: Ptr,
    mut base: i32,
    consumed: Ptr,
    overflow: Ptr,
) -> u64 {
    unsafe {
        let mut i = 0;
        let mut value = 0u64;
        let mut wrapped = false;
        if base == 0 && text.read() == b'0' {
            base = match text.add(1).read().to_ascii_lowercase() {
                b'b' => 2,
                b'o' => 8,
                b'd' => 10,
                b'x' => 16,
                _ => 0,
            };
            i += 2;
        }
        if base > 0 {
            loop {
                let digit = match text.add(i).read().to_ascii_lowercase() {
                    c @ b'0'..=b'9' => c - b'0',
                    c @ b'a'..=b'z' => c - b'a' + 10,
                    _ => break,
                };
                if i32::from(digit) >= base {
                    break;
                }
                let (product, mul) = value.overflowing_mul(base as u64);
                let (sum, add) = product.overflowing_add(u64::from(digit));
                value = sum;
                wrapped |= mul || add;
                i += 1;
            }
        }
        if !overflow.is_null() {
            overflow.cast::<bool>().write(wrapped);
        }
        if !consumed.is_null() {
            consumed.cast::<usize>().write(i);
        }
        value
    }
}

#[unsafe(export_name = "_Z18asStringEncodeUTF8jPc")]
pub(crate) unsafe extern "C" fn encode_utf8(code: u32, output: Ptr) -> i32 {
    let Some(ch) = char::from_u32(code) else {
        return -1;
    };
    let mut bytes = [0; 4];
    let count = ch.encode_utf8(&mut bytes).len();
    unsafe { output.copy_from_nonoverlapping(bytes.as_ptr(), count) }
    count as i32
}

#[unsafe(export_name = "_Z18asStringDecodeUTF8PKcPj")]
pub(crate) unsafe extern "C" fn decode_utf8(bytes: Ptr, size: Ptr) -> i32 {
    // The 2.32 decoder accepts structurally valid three- and four-byte
    // sequences even if they are not Unicode scalar values. On failure it
    // leaves the optional output length untouched.
    unsafe {
        let first = bytes.read();
        let (len, start) = match first {
            0..=0x7f => (1, first),
            0xc2..=0xdf => (2, first & 31),
            0xe0..=0xef => (3, first & 15),
            0xf0..=0xf7 => (4, first & 7),
            _ => return -1,
        };
        let mut value = i32::from(start);
        for i in 1..len {
            let byte = bytes.add(i).read();
            if byte & 0xc0 != 0x80 {
                return -1;
            }
            value = (value << 6) | i32::from(byte & 63);
        }
        if !size.is_null() {
            size.cast::<u32>().write(len as u32);
        }
        value
    }
}

#[unsafe(export_name = "_Z19asStringEncodeUTF16jPc")]
pub(crate) unsafe extern "C" fn encode_utf16(code: u32, output: Ptr) -> i32 {
    // The original emits raw surrogate code units verbatim.
    unsafe {
        if code < 0x1_0000 {
            output.cast::<u16>().write_unaligned((code as u16).to_le());
            return 2;
        }
        let pair = code - 0x1_0000;
        let high = 0xd800 | ((pair >> 10) as u16 & 1023);
        let low = 0xdc00 | (pair as u16 & 1023);
        output.cast::<u16>().write_unaligned(high.to_le());
        output.add(2).cast::<u16>().write_unaligned(low.to_le());
        4
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr::null_mut;

    #[test]
    fn powers_and_precision() {
        assert_eq!(decimal_scale(-324), 0.0);
        assert_eq!(decimal_scale(-323).to_bits(), 2);
        assert_eq!(decimal_scale(309), f64::INFINITY);
        assert_eq!(decimal_scale(23).to_bits(), 1e23f64.to_bits() + 1);
        assert_eq!(decimal_scale(210).to_bits(), 1e210f64.to_bits() + 1);
        let mut len = 0usize;
        let value = unsafe {
            scan_double(
                c"12.75E-02f".as_ptr().cast_mut().cast(),
                (&raw mut len).cast(),
            )
        };
        assert_eq!((value, len), (0.1275, 9));
    }

    #[test]
    fn integer_overflow_stays_set_after_wraparound() {
        let mut overflow = false;
        let bits = unsafe {
            scan_integer(
                c"0x10000000000000003;".as_ptr().cast_mut().cast(),
                0,
                null_mut(),
                (&raw mut overflow).cast(),
            )
        };
        assert_eq!(bits, 3);
        assert!(overflow);
    }

    #[test]
    fn failed_decode_preserves_size() {
        let mut size = 57u32;
        for mut sequence in [[0xc0, 0x80, 0, 0], [0xf0, 0x90, 0x80, 0]] {
            let result = unsafe { decode_utf8(sequence.as_mut_ptr(), (&raw mut size).cast()) };
            assert_eq!((result, size), (-1, 57));
        }
    }
}
