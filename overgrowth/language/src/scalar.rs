//! Scalar operations shared by AngelScript constant folding and execution.
//! The normal client uses IEEE binary32/binary64 instructions with no
//! contraction. Worker entry sets round-to-nearest and keeps subnormals.
//! Rust leaves NaN payloads unspecified, so only exceptional values take
//! the reference path. Script divide-by-zero exceptions belong to the VM.
#![forbid(unsafe_code)]

macro_rules! precision {
    ($name:ident, $float:ty) => {
        pub mod $name {
            use crate::binary::$name as reference;
            type Float = $float;

            #[inline]
            pub fn add(a: Float, b: Float) -> Float {
                let value = a + b;
                if value.is_nan() {
                    reference::add(a, b)
                } else {
                    value
                }
            }
            #[inline]
            pub fn sub(a: Float, b: Float) -> Float {
                let value = a - b;
                if value.is_nan() {
                    reference::sub(a, b)
                } else {
                    value
                }
            }
            #[inline]
            pub fn mul(a: Float, b: Float) -> Float {
                let value = a * b;
                if value.is_nan() {
                    reference::mul(a, b)
                } else {
                    value
                }
            }
            #[inline]
            pub fn div(a: Float, b: Float) -> Float {
                let value = a / b;
                if value.is_nan() {
                    reference::div(a, b)
                } else {
                    value
                }
            }
            #[inline]
            pub fn rem(a: Float, b: Float) -> Float {
                let value = a % b;
                if value.is_nan() {
                    reference::rem(a, b)
                } else {
                    value
                }
            }
            #[inline]
            pub fn compare(a: Float, b: Float) -> i32 {
                if a < b { -1 } else { i32::from(a != b) }
            }
            #[inline]
            pub fn zero(a: Float) -> bool {
                a == 0.0
            }
            #[inline]
            pub fn from_u64(a: u64) -> Float {
                a as Float
            }
            #[inline]
            pub fn from_i64(a: i64) -> Float {
                a as Float
            }

            // AngelScript returns an indefinite integer on overflow, not
            // the saturating result of a direct Rust cast. The upper bound
            // is exclusive since MAX rounds up to 2^63 in either precision.
            #[inline]
            pub fn trunc_i64(a: Float) -> i64 {
                if a < -(i64::MIN as Float) {
                    a as i64
                } else {
                    i64::MIN
                }
            }
            #[inline]
            pub fn trunc_i32(a: Float) -> i32 {
                if a < -(i32::MIN as Float) {
                    a as i32
                } else {
                    i32::MIN
                }
            }
        }
    };
}
precision!(single, f32);
precision!(double, f64);

#[inline]
pub fn narrow(x: f64) -> f32 {
    if x.is_nan() {
        crate::binary::narrow(x)
    } else {
        x as f32
    }
}
#[inline]
pub fn widen(x: f32) -> f64 {
    if x.is_nan() {
        crate::binary::widen(x)
    } else {
        f64::from(x)
    }
}

#[cfg(test)]
mod tests {
    macro_rules! check {
        ($name:ident, $f:ty, $u:ty) => {
            #[test]
            fn $name() {
                use super::$name as fast;
                use crate::binary::$name as reference;
                let check = |a: $f, b: $f| {
                    for (actual, expected) in [
                        (fast::add(a, b), reference::add(a, b)),
                        (fast::sub(a, b), reference::sub(a, b)),
                        (fast::mul(a, b), reference::mul(a, b)),
                        (fast::div(a, b), reference::div(a, b)),
                        (fast::rem(a, b), reference::rem(a, b)),
                    ] {
                        assert_eq!(actual.to_bits(), expected.to_bits(), "{a:?}, {b:?}");
                    }
                    assert_eq!(fast::compare(a, b), reference::compare(a, b));
                    assert_eq!(fast::zero(a), reference::zero(a));
                    assert_eq!(fast::trunc_i32(a), reference::trunc_i32(a));
                    assert_eq!(fast::trunc_i64(a), reference::trunc_i64(a));
                };
                let cases = [
                    0.,
                    -0.,
                    1.,
                    -1.,
                    <$f>::from_bits(1),
                    <$f>::MIN_POSITIVE,
                    -<$f>::MAX,
                    <$f>::MAX,
                    <$f>::NAN,
                    <$f>::INFINITY,
                    <$f>::NEG_INFINITY,
                    <$f>::from_bits(<$f>::INFINITY.to_bits() + 1),
                    i32::MIN as $f,
                    -(i32::MIN as $f),
                    i64::MAX as $f,
                    i64::MIN as $f,
                ];
                for a in cases {
                    for b in cases {
                        check(a, b);
                    }
                }
                let mut bits = 17u64;
                for _ in 0..32_768 {
                    let mut next = || {
                        bits ^= bits << 13;
                        bits ^= bits >> 7;
                        bits ^= bits << 17;
                        bits
                    };
                    let (x, y) = (next(), next());
                    check(<$f>::from_bits(x as $u), <$f>::from_bits(y as $u));
                    assert_eq!(fast::from_u64(x), reference::from_u64(x));
                    assert_eq!(fast::from_i64(y as i64), reference::from_i64(y as i64));
                    let f = f32::from_bits(x as u32);
                    let d = f64::from_bits(y);
                    assert_eq!(super::widen(f).to_bits(), crate::binary::widen(f).to_bits());
                    assert_eq!(
                        super::narrow(d).to_bits(),
                        crate::binary::narrow(d).to_bits()
                    );
                }
            }
        };
    }
    check!(single, f32, u32);
    check!(double, f64, u64);
}
