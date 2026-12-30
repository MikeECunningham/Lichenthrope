//! Numeric literal conversion shared by the compiler and runtime checks.
//! Altered from AngelScript 2.32 as_string_util.cpp. Copyright Andreas
//! Jonsson. See ../LICENSE. Source spans need no sentinel or UTF-8 validation.
#![forbid(unsafe_code)]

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

/// Return the value and number of source bytes consumed. Accumulate the
/// mantissa digit-by-digit to preserve AngelScript's intermediate rounding.
pub fn decimal(text: &[u8]) -> (f64, usize) {
    let mut i = 0;
    let mut value = 0.0;
    while let Some(&digit @ b'0'..=b'9') = text.get(i) {
        value = value * 10.0 + f64::from(digit - b'0');
        i += 1;
    }
    if text.get(i) == Some(&b'.') {
        i += 1;
        let mut fraction = 0.1;
        while let Some(&digit @ b'0'..=b'9') = text.get(i) {
            value += fraction * f64::from(digit - b'0');
            fraction *= 0.1;
            i += 1;
        }
    }
    if matches!(text.get(i), Some(b'e' | b'E')) {
        i += 1;
        let sign = text.get(i).copied().unwrap_or(0);
        if matches!(sign, b'-' | b'+') {
            i += 1;
        }
        let mut exponent = 0i32;
        while let Some(&digit @ b'0'..=b'9') = text.get(i) {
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
    (value, i)
}

/// Base zero selects a radix prefix. Overflow is sticky even if the
/// wrapped result fits again after the next digit.
pub(crate) fn integer(text: &[u8], mut base: i32) -> (u64, usize, bool) {
    let mut i = 0;
    let mut value = 0u64;
    let mut wrapped = false;
    if base == 0 && text.first() == Some(&b'0') {
        base = match text.get(1).copied().unwrap_or(0).to_ascii_lowercase() {
            b'b' => 2,
            b'o' => 8,
            b'd' => 10,
            b'x' => 16,
            _ => 0,
        };
        i += 2;
    }
    if base > 0 {
        while let Some(byte) = text.get(i) {
            let digit = match byte.to_ascii_lowercase() {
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
    (value, i, wrapped)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn powers_and_precision() {
        assert_eq!(decimal_scale(-324), 0.0);
        assert_eq!(decimal_scale(-323).to_bits(), 2);
        assert_eq!(decimal_scale(309), f64::INFINITY);
        assert_eq!(decimal_scale(23).to_bits(), 1e23f64.to_bits() + 1);
        assert_eq!(decimal_scale(210).to_bits(), 1e210f64.to_bits() + 1);
        assert_eq!(decimal(b"12.75E-02f"), (0.1275, 9));
        assert_eq!(decimal(b"25"), (25., 2));
        assert_eq!(decimal(b""), (0., 0));
        assert_eq!(decimal(b"3e-"), (3., 3));
        assert_eq!(decimal(b".1\0x"), (0.1, 2));
    }

    #[test]
    fn integer_overflow_stays_set_after_wraparound() {
        assert_eq!(integer(b"0x10000000000000003;", 0), (3, 19, true));
        assert_eq!(integer(b"18446744073709551615", 10), (u64::MAX, 20, false));
        assert_eq!(integer(b"0B1101", 0), (13, 6, false));
        assert_eq!(integer(b"0o7728", 0), (506, 5, false));
        assert_eq!(integer(b"0d03", 0), (3, 4, false));
        assert_eq!(integer(b"0x", 0), (0, 2, false));
    }
}
