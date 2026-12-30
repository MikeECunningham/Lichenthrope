//! Altered Rust implementation of AngelScript 2.32 as_string_util.cpp.
//! Copyright Andreas Jonsson. See ../LICENSE for the original notice.
//!
//! Input strings belong to the parser. Numeric scans must stop at the first
//! nonmatching byte (often another token), and report bytes consumed.
use super::Ptr;
use std::cmp::Ordering;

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

// Only the standalone comparison harness calls the historical C++ API.
// The game compiler passes the bounded token directly to the same scanners.
#[cfg(lich_reference_abi)]
#[unsafe(export_name = "_Z18asStringScanDoublePKcPm")]
unsafe extern "C" fn scan_double(text: Ptr, consumed: Ptr) -> f64 {
    let bytes = unsafe { std::ffi::CStr::from_ptr(text.cast()) }.to_bytes();
    let (value, n) = crate::literal::decimal(bytes);
    if !consumed.is_null() {
        unsafe { consumed.cast::<usize>().write(n) }
    }
    value
}

#[cfg(lich_reference_abi)]
#[unsafe(export_name = "_Z18asStringScanUInt64PKciPmPb")]
unsafe extern "C" fn scan_integer(text: Ptr, base: i32, consumed: Ptr, overflow: Ptr) -> u64 {
    let bytes = unsafe { std::ffi::CStr::from_ptr(text.cast()) }.to_bytes();
    let (value, n, wrapped) = crate::literal::integer(bytes, base);
    if !consumed.is_null() {
        unsafe { consumed.cast::<usize>().write(n) }
    }
    if !overflow.is_null() {
        unsafe { overflow.cast::<bool>().write(wrapped) }
    }
    value
}

#[cfg_attr(lich_reference_abi, unsafe(export_name = "_Z18asStringEncodeUTF8jPc"))]
pub(crate) unsafe extern "C" fn encode_utf8(code: u32, output: Ptr) -> i32 {
    let Some(ch) = char::from_u32(code) else {
        return -1;
    };
    let mut bytes = [0; 4];
    let count = ch.encode_utf8(&mut bytes).len();
    unsafe { output.copy_from_nonoverlapping(bytes.as_ptr(), count) }
    count as i32
}

#[cfg_attr(lich_reference_abi, unsafe(export_name = "_Z18asStringDecodeUTF8PKcPj"))]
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

#[cfg_attr(lich_reference_abi, unsafe(export_name = "_Z19asStringEncodeUTF16jPc"))]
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

    #[test]
    fn failed_decode_preserves_size() {
        let mut size = 57u32;
        for mut sequence in [[0xc0, 0x80, 0, 0], [0xf0, 0x90, 0x80, 0]] {
            let result = unsafe { decode_utf8(sequence.as_mut_ptr(), (&raw mut size).cast()) };
            assert_eq!((result, size), (-1, 57));
        }
    }
}
