//! Source/Utility/serialize.cpp, Wolfire Games LLC, Apache-2.0.
//! Overgrowth writes an eight-digit, uppercase mask. A bad digit reads as
//! zero, but an early terminator means the entire destination stays intact.
use std::ffi::c_char;

#[cfg_attr(not(lich_client), unsafe(export_name = "_Z6to_hexh"))]
extern "C" fn to_hex(n: u8) -> c_char {
    (match n {
        0..=9 => b'0' + n,
        10..=15 => b'A' + (n - 10),
        _ => b'x',
    }) as c_char
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z8from_hexc"))]
extern "C" fn from_hex(c: c_char) -> u8 {
    crate::asset_kinds::digit(c as u8)
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z15flags_to_stringPcj"))]
pub(crate) extern "C" fn write_flags(dst: &mut [c_char; 9], value: u32) -> i32 {
    for (idx, digit) in dst[..8].iter_mut().enumerate() {
        *digit = to_hex(((value >> ((7 - idx) * 4)) & 15) as u8);
    }
    dst[8] = 0;
    0
}
#[cfg_attr(not(lich_client), unsafe(export_name = "_Z22string_flags_to_uint32PjPKc"))]
pub(crate) unsafe extern "C" fn read_flags(dst: *mut u32, src: *const c_char) -> i32 {
    if src.is_null() || dst.is_null() {
        return -1;
    }
    let mut value = 0;
    for i in 0..8 {
        // SAFETY: source is a C string. Stop at its first terminator.
        let next = unsafe { *src.add(i) };
        if next == 0 {
            return -1;
        }
        value = (value << 4) | u32::from(from_hex(next));
    }
    unsafe { dst.write(value) };
    0
}

#[test]
fn preserve_destination_on_short_mask() {
    let mut result = 0x123;
    assert_eq!(unsafe { read_flags(&mut result, c"FFF".as_ptr()) }, -1);
    assert_eq!(result, 0x123);
    assert_eq!(
        unsafe { read_flags(&mut result, c"FfAAFE98suffix".as_ptr()) },
        0
    );
    assert_eq!(result, 0xF0AAFE98);
}
