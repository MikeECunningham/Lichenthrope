// SPDX-License-Identifier: Apache-2.0
//! Classic-locale numeric prefix extraction for the original config format.
//! Unlike a whole-string parse, a valid number can be followed by units.
//! A started exponent has to finish. Overflow means extraction failed.

fn digits(bytes: &[u8], at: &mut usize) {
    while bytes.get(*at).is_some_and(u8::is_ascii_digit) {
        *at += 1;
    }
}

fn prefix(mut bytes: &[u8], floating: bool) -> Option<&str> {
    // Match the exact affirmative aliases only on failed extraction. A
    // leading whitespace or different case prevents that fallback.
    if matches!(bytes, b"yes" | b"true") {
        return Some("1");
    }
    while matches!(bytes.first(), Some(b' ' | b'\t'..=b'\r')) {
        bytes = &bytes[1..];
    }
    let start = usize::from(matches!(bytes.first(), Some(b'-' | b'+')));
    let mut end = start;
    digits(bytes, &mut end);
    if floating && bytes.get(end) == Some(&b'.') {
        end += 1;
        digits(bytes, &mut end);
    }
    if start == end {
        return None;
    }
    if floating && matches!(bytes.get(end), Some(b'e' | b'E')) {
        end += 1;
        end += usize::from(matches!(bytes.get(end), Some(b'-' | b'+')));
        digits(bytes, &mut end);
    }
    std::str::from_utf8(&bytes[..end]).ok()
}

pub fn integer(data: &[u8]) -> i32 {
    prefix(data, false)
        .and_then(|v| v.parse().ok())
        .unwrap_or(0)
}

pub fn float(data: &[u8]) -> f32 {
    prefix(data, true)
        .and_then(|v| v.parse::<f32>().ok())
        .filter(|v| v.is_finite())
        .unwrap_or(0.0)
}

pub fn double(data: &[u8]) -> f64 {
    prefix(data, true)
        .and_then(|v| v.parse::<f64>().ok())
        .filter(|v| v.is_finite())
        .unwrap_or(0.0)
}

// std::defaultfloat with the stream's initial precision of six significant
// digits. Round once, then use the *rounded* exponent to choose notation.
pub fn display(value: f32) -> String {
    if value.is_nan() {
        return if value.is_sign_negative() {
            "-nan"
        } else {
            "nan"
        }
        .to_owned();
    }
    if value.is_infinite() {
        return value.to_string();
    }
    let rounded = format!("{:.5e}", value.abs());
    let (mantissa, exponent) = rounded.split_once('e').unwrap();
    let exponent = exponent.parse::<i32>().unwrap();
    let sign = if value.is_sign_negative() { "-" } else { "" };
    let mantissa = mantissa.trim_end_matches('0').trim_end_matches('.');
    if !(-4..6).contains(&exponent) {
        return format!("{sign}{mantissa}e{exponent:+03}");
    }
    let digits = mantissa.replace('.', "");
    if exponent < 0 {
        return format!("{sign}0.{}{digits}", "0".repeat((-1 - exponent) as usize));
    }
    let width = exponent as usize + 1;
    if digits.len() <= width {
        format!("{sign}{digits:0<width$}")
    } else {
        format!("{sign}{}.{}", &digits[..width], &digits[width..])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stream_prefixes_and_failed_conversions() {
        assert_eq!(integer(b"\x0b-2147483648.4"), i32::MIN);
        assert_eq!(integer(b"2147483648"), 0);
        assert_eq!(integer(b"true"), 1);
        assert_eq!(integer(b" yes"), 0);
        assert_eq!(double(b"+1.e2fps"), 100.0);
        assert_eq!(float(b"2e+"), 0.0);
        assert_eq!(float(b"1e500"), 0.0);
        assert_eq!(float(b"-.25\0x"), -0.25);
        assert_eq!(float(b"nan"), 0.0);
        assert_eq!(double(b"-1e-400").to_bits(), (-0.0f64).to_bits());
    }

    #[test]
    fn precision_and_exponent_boundaries() {
        for (n, expected) in [
            (-0.0, "-0"),
            (0.0001, "0.0001"),
            (0.00001, "1e-05"),
            (999999.5, "1e+06"),
            (0.9999999, "1"),
            (12.34567, "12.3457"),
            (100000.5, "100000"),
            (100001.5, "100002"),
            (f32::MAX, "3.40282e+38"),
        ] {
            assert_eq!(display(n), expected);
        }
    }
}
