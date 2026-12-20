// SPDX-License-Identifier: Apache-2.0
#[path = "../src/internal/config/variant/number.rs"]
mod number;

#[unsafe(no_mangle)]
unsafe extern "C" fn extract(
    data: *const u8,
    size: usize,
    integer: *mut i32,
    float: *mut f32,
    double: *mut f64,
) {
    unsafe {
        let bytes = std::slice::from_raw_parts(data, size);
        *integer = number::integer(bytes);
        *float = number::float(bytes);
        *double = number::double(bytes);
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn display(value: f32, text: *mut u8) -> usize {
    let result = number::display(value);
    assert!(result.len() < 32);
    unsafe { std::ptr::copy_nonoverlapping(result.as_ptr(), text, result.len()) };
    result.len()
}
