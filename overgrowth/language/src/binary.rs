//! Integer implementation of the simulation's scalar binary formats.
//!
//! Floating point types are only the calling convention. The compiler and
//! interpreter use the same operations, including gradual underflow, signed
//! zero and ties to even. Keep the payload of the first NaN, quiet signaling
//! NaNs and use the x86 indefinite value for other invalid operations.
//!
//! `e` is the exponent field (including bias), extended below 1 to express
//! subnormals. A normalized significand has the implicit bit at `F`.

macro_rules! format {
    ($name:ident, $real:ty, $bits:ty, $wide:ty, $fraction:literal) => {
        pub mod $name {
            type Real = $real;
            type Bits = $bits;
            type Wide = $wide;
            const F: u32 = $fraction;
            const SIGN: Bits = 1 << (Bits::BITS - 1);
            const ONE: Bits = 1 << F;
            const FRAC: Bits = ONE - 1;
            const INF: Bits = SIGN - ONE;
            const QUIET: Bits = ONE / 2;
            const INVALID: Bits = SIGN | INF | QUIET;
            const BIAS: i32 = ((INF >> F) / 2) as i32;

            /// Discard low bits, leaving a sticky bit if any were nonzero.
            #[inline]
            fn shift(n: Bits, by: u32) -> Bits {
                if by == 0 {
                    n
                } else if by >= Bits::BITS {
                    Bits::from(n != 0)
                } else {
                    (n >> by) | Bits::from(n << (Bits::BITS - by) != 0)
                }
            }

            #[inline]
            pub(super) fn unpack(magnitude: Bits) -> (i32, Bits) {
                let e = (magnitude >> F) as i32;
                if e == 0 {
                    debug_assert!(magnitude != 0);
                    let leading = magnitude.leading_zeros() - ONE.leading_zeros();
                    (1 - leading as i32, magnitude << leading)
                } else {
                    (e, ONE | (magnitude & FRAC))
                }
            }

            /// Magnitude has three extra bits. Subnormal alignment precedes
            /// the one rounding step so the smallest normal has no special tie.
            #[inline]
            pub(super) fn pack(sign: Bits, mut e: i32, mut n: Bits) -> Real {
                debug_assert!((ONE << 3..ONE << 4).contains(&n));
                if e <= 0 {
                    n = shift(n, (1 - e) as u32);
                    e = 1;
                } else if e > BIAS * 2 {
                    return Real::from_bits(sign | INF);
                }
                let rounded = (n + 3 + ((n >> 3) & 1)) >> 3;
                // A carry from rounding advances the exponent, possibly to infinity.
                Real::from_bits(sign | ((((e - 1) as Bits) << F) + rounded))
            }

            #[inline]
            fn sum(a: Bits, b: Bits) -> Real {
                let (mut x, mut y) = (a & !SIGN, b & !SIGN);
                if x > INF {
                    return Real::from_bits(a | QUIET);
                }
                if y > INF {
                    return Real::from_bits(b | QUIET);
                }
                let subtract = (a ^ b) & SIGN != 0;
                let sign = if x < y {
                    core::mem::swap(&mut x, &mut y);
                    b & SIGN
                } else {
                    a & SIGN
                };
                if x == INF {
                    return Real::from_bits(if subtract && y == INF {
                        INVALID
                    } else {
                        sign | INF
                    });
                }
                if subtract && x == y {
                    return Real::from_bits(0);
                }
                if y == 0 {
                    return Real::from_bits(sign | x);
                }
                let (mut e, left) = unpack(x);
                let (small, right) = unpack(y);
                let left = left << 3;
                let right = shift(right << 3, (e - small) as u32);
                let n = if subtract {
                    let diff = left - right;
                    let by = diff.leading_zeros() - (ONE << 3).leading_zeros();
                    e -= by as i32;
                    diff << by
                } else {
                    let total = left + right;
                    if total >= ONE << 4 {
                        e += 1;
                        shift(total, 1)
                    } else {
                        total
                    }
                };
                pack(sign, e, n)
            }

            #[inline]
            pub fn add(a: Real, b: Real) -> Real {
                sum(a.to_bits(), b.to_bits())
            }

            #[inline]
            pub fn sub(a: Real, b: Real) -> Real {
                let right = b.to_bits();
                sum(
                    a.to_bits(),
                    if right & !SIGN > INF {
                        right
                    } else {
                        right ^ SIGN
                    },
                )
            }

            #[inline]
            pub fn mul(a: Real, b: Real) -> Real {
                let (a, b) = (a.to_bits(), b.to_bits());
                let (x, y) = (a & !SIGN, b & !SIGN);
                let sign = (a ^ b) & SIGN;
                if x >= INF || y >= INF {
                    if x > INF {
                        return Real::from_bits(a | QUIET);
                    }
                    if y > INF {
                        return Real::from_bits(b | QUIET);
                    }
                    return Real::from_bits(if x == 0 || y == 0 {
                        INVALID
                    } else {
                        sign | INF
                    });
                }
                if x == 0 || y == 0 {
                    return Real::from_bits(sign);
                }
                let (ex, mx) = unpack(x);
                let (ey, my) = unpack(y);
                let full = (mx as Wide) * (my as Wide);
                let carry = (full >> (F * 2 + 1)) as u32;
                let removed = F - 3 + carry;
                let sticky = Bits::from(full << (Wide::BITS - removed) != 0);
                pack(
                    sign,
                    ex + ey - BIAS + carry as i32,
                    (full >> removed) as Bits | sticky,
                )
            }

            #[inline]
            pub fn div(a: Real, b: Real) -> Real {
                let (a, b) = (a.to_bits(), b.to_bits());
                let (x, y) = (a & !SIGN, b & !SIGN);
                let sign = (a ^ b) & SIGN;
                if x > INF {
                    return Real::from_bits(a | QUIET);
                }
                if y > INF {
                    return Real::from_bits(b | QUIET);
                }
                if x == INF || y == 0 {
                    return Real::from_bits(if x == y { INVALID } else { sign | INF });
                }
                if x == 0 || y == INF {
                    return Real::from_bits(sign);
                }
                let (ex, mx) = unpack(x);
                let (ey, my) = unpack(y);
                let borrow = u32::from(mx < my);
                let top = (mx as Wide) << (F + 3 + borrow);
                let bottom = my as Wide;
                let high = (top / bottom) as Bits;
                let sticky = Bits::from(top % bottom != 0);
                pack(sign, ex - ey + BIAS - borrow as i32, high | sticky)
            }

            /// Remainder after truncating the quotient, as in AngelScript.
            pub fn rem(a: Real, b: Real) -> Real {
                let (a, b) = (a.to_bits(), b.to_bits());
                let (x, y) = (a & !SIGN, b & !SIGN);
                if x > INF {
                    return Real::from_bits(a | QUIET);
                }
                if y > INF {
                    return Real::from_bits(b | QUIET);
                }
                if x == INF || y == 0 {
                    return Real::from_bits(INVALID);
                }
                if x < y {
                    return Real::from_bits(a);
                }
                let (ex, mx) = unpack(x);
                let (ey, my) = unpack(y);
                let mut r = mx % my;
                let mut gap = (ex - ey) as u32;
                // Reduce in exact integer chunks, never form a huge quotient.
                while gap != 0 && r != 0 {
                    let by = gap.min(Bits::BITS - F - 1);
                    r = (r << by) % my;
                    gap -= by;
                }
                if r == 0 {
                    return Real::from_bits(a & SIGN);
                }
                let normalize = r.leading_zeros() - ONE.leading_zeros();
                pack(a & SIGN, ey - normalize as i32, r << (normalize + 3))
            }

            pub fn sqrt(a: Real) -> Real {
                let x = a.to_bits();
                if x & !SIGN > INF {
                    return Real::from_bits(x | QUIET);
                }
                if x & !SIGN == 0 || x == INF {
                    return a;
                }
                if x & SIGN != 0 {
                    return Real::from_bits(INVALID);
                }
                let (e, mantissa) = unpack(x);
                let unbiased = e - BIAS;
                let square = (mantissa as Wide) << (F + (unbiased & 1) as u32);
                let root = square.isqrt();
                // Round past root+1/2 exactly when square > root²+root.
                // A square with integer coordinates cannot hit this midpoint.
                let rounded = root as Bits + Bits::from(square - root * root > root);
                let base = (BIAS + (unbiased >> 1) - 1) as Bits;
                Real::from_bits((base << F) + rounded)
            }

            #[inline]
            fn integer(sign: Bits, value: u64) -> Real {
                if value == 0 {
                    return Real::from_bits(0);
                }
                let top = 63 - value.leading_zeros();
                let n = if top <= F + 3 {
                    value << (F + 3 - top)
                } else {
                    let by = top - F - 3;
                    (value >> by) | u64::from(value << (64 - by) != 0)
                };
                pack(sign, BIAS + top as i32, n as Bits)
            }

            #[inline]
            pub fn from_u64(value: u64) -> Real {
                integer(0, value)
            }

            #[inline]
            pub fn from_i64(value: i64) -> Real {
                integer(if value < 0 { SIGN } else { 0 }, value.unsigned_abs())
            }

            /// Narrow wide clock counters only after accumulating sticky
            /// bits. Converting through a double would introduce a second tie.
            pub fn from_u128(value: u128) -> Real {
                if value <= u64::MAX as u128 {
                    return from_u64(value as u64);
                }
                let top = 127 - value.leading_zeros();
                let by = top - F - 3;
                let n = (value >> by) as Bits | Bits::from((value << (128 - by)) != 0);
                pack(0, BIAS + top as i32, n)
            }

            pub fn from_i128(value: i128) -> Real {
                let magnitude = from_u128(value.unsigned_abs()).to_bits();
                Real::from_bits(magnitude | if value < 0 { SIGN } else { 0 })
            }

            /// The SDK converts through signed integers, even for unsigned
            /// bytecodes. Out-of-range results are the signed minimum.
            #[inline]
            pub fn trunc_i64(a: Real) -> i64 {
                let bits = a.to_bits();
                let exponent = ((bits & !SIGN) >> F) as i32 - BIAS;
                if exponent < 0 {
                    return 0;
                }
                if exponent >= 63 {
                    return i64::MIN;
                }
                let mantissa = ((bits & FRAC) | ONE) as u64;
                let n = (if (exponent as u32) < F {
                    mantissa >> (F - exponent as u32)
                } else {
                    mantissa << (exponent as u32 - F)
                }) as i64;
                if bits & SIGN == 0 { n } else { -n }
            }

            #[inline]
            pub fn trunc_i32(a: Real) -> i32 {
                i32::try_from(trunc_i64(a)).unwrap_or(i32::MIN)
            }

            /// Saturating casts used by Rust (distinct from the SDK's
            /// indefinite result for out-of-range conversions).
            #[inline]
            fn magnitude(a: Real, limit: u128) -> u128 {
                let raw = a.to_bits() & !SIGN;
                if raw > INF {
                    return 0;
                }
                let exponent = (raw >> F) as i32 - BIAS;
                if exponent < 0 {
                    return 0;
                }
                if exponent >= 128 {
                    return limit;
                }
                let n = ((raw & FRAC) | ONE) as u128;
                let integer = if (exponent as u32) < F {
                    n >> (F - exponent as u32)
                } else {
                    n << (exponent as u32 - F)
                };
                integer.min(limit)
            }

            pub fn signed(a: Real, width: u32) -> i128 {
                assert!((1..=128).contains(&width));
                let half = 1_u128 << (width - 1);
                if a.to_bits() & SIGN != 0 {
                    magnitude(a, half).wrapping_neg() as i128
                } else {
                    magnitude(a, half - 1) as i128
                }
            }

            pub fn unsigned(a: Real, width: u32) -> u128 {
                assert!((1..=128).contains(&width));
                if a.to_bits() & SIGN != 0 {
                    return 0;
                }
                magnitude(a, u128::MAX >> (128 - width))
            }

            /// Rounding a finite normal to an integral value means clearing
            /// low significand bits, with one possible carry into the exponent.
            fn integral(x: Real, mode: Integral) -> Real {
                let raw = x.to_bits();
                let abs = raw & !SIGN;
                let sign = raw & SIGN;
                let exp = (abs >> F) as i32 - BIAS;
                if abs > INF {
                    return Real::from_bits(raw | QUIET);
                }
                if abs == 0 || exp >= F as i32 {
                    return x;
                }
                let unit = (BIAS as Bits) << F;
                let (base, step, tail, half, odd) = if exp < 0 {
                    (0, unit, abs, unit - ONE, false)
                } else {
                    let step = (1 as Bits) << (F - exp as u32);
                    let mask = step - 1;
                    (abs & !mask, step, abs & mask, step >> 1, abs & step != 0)
                };
                let inc = match mode {
                    Integral::Floor => sign != 0 && tail != 0,
                    Integral::Ceil => sign == 0 && tail != 0,
                    Integral::Trunc => false,
                    Integral::Away => tail >= half,
                    Integral::Even => tail > half || (tail == half && odd),
                };
                Real::from_bits(sign | if inc { base + step } else { base })
            }

            enum Integral {
                Floor,
                Ceil,
                Trunc,
                Away,
                Even,
            }
            pub fn floor(x: Real) -> Real {
                integral(x, Integral::Floor)
            }
            pub fn ceil(x: Real) -> Real {
                integral(x, Integral::Ceil)
            }
            pub fn trunc(x: Real) -> Real {
                integral(x, Integral::Trunc)
            }
            pub fn round(x: Real) -> Real {
                integral(x, Integral::Away)
            }
            pub fn round_even(x: Real) -> Real {
                integral(x, Integral::Even)
            }

            /// Pick an extremum. Number-preferring variants select the
            /// non-NaN argument. Equal zeros select -0 for min and +0 for max.
            pub fn extreme(a: Real, b: Real, maximum: bool, prefer_number: bool) -> Real {
                let (x, y) = (a.to_bits(), b.to_bits());
                match relation(a, b) {
                    1 => Real::from_bits(if maximum { x & y } else { x | y }),
                    2 => {
                        if maximum {
                            a
                        } else {
                            b
                        }
                    }
                    4 => {
                        if maximum {
                            b
                        } else {
                            a
                        }
                    }
                    _ if prefer_number && x & !SIGN <= INF => a,
                    _ if prefer_number && y & !SIGN <= INF => b,
                    _ => Real::from_bits((if x & !SIGN > INF { x } else { y }) | QUIET),
                }
            }

            /// LLVM floating-point classification bits, with quiet and
            /// signaling NaNs kept distinct. No arithmetic on the input.
            pub fn class(x: Real) -> u32 {
                let bits = x.to_bits();
                let abs = bits & !SIGN;
                if abs > INF {
                    return if abs & QUIET == 0 { 1 } else { 2 };
                }
                let kind = if abs == 0 {
                    0
                } else if abs < ONE {
                    1
                } else if abs == INF {
                    3
                } else {
                    2
                };
                if bits & SIGN == 0 {
                    64 << kind
                } else {
                    32 >> kind
                }
            }

            /// One bit for each of equal, greater, less or unordered.
            #[inline]
            pub fn relation(a: Real, b: Real) -> u32 {
                let (a, b) = (a.to_bits(), b.to_bits());
                if a & !SIGN > INF || b & !SIGN > INF {
                    return 8;
                }
                if a == b || (a | b) & !SIGN == 0 {
                    return 1;
                }
                if (a < b) ^ ((a | b) & SIGN != 0) {
                    4
                } else {
                    2
                }
            }

            /// Preserve the VM's unordered comparison result (+1). Signed
            /// zeros compare equal, including an immediate operand of -0.
            #[inline]
            pub fn compare(a: Real, b: Real) -> i32 {
                match relation(a, b) {
                    1 => 0,
                    4 => -1,
                    _ => 1,
                }
            }

            #[inline]
            pub fn zero(value: Real) -> bool {
                value.to_bits() & !SIGN == 0
            }
        }
    };
}

format!(single, f32, u32, u64, 23);
format!(double, f64, u64, u128, 52);

#[inline]
pub fn widen(a: f32) -> f64 {
    let n = a.to_bits();
    let sign = (n as u64 & 0x8000_0000) << 32;
    let magnitude = n & 0x7fff_ffff;
    if magnitude == 0 {
        return f64::from_bits(sign);
    }
    if magnitude >= 0x7f80_0000 {
        let payload = if magnitude == 0x7f80_0000 {
            0
        } else {
            ((n as u64 & 0x7f_ffff) << 29) | (1 << 51)
        };
        return f64::from_bits(sign | 0x7ff0_0000_0000_0000 | payload);
    }
    let (e, m) = single::unpack(magnitude);
    f64::from_bits(sign | (((e + 1023 - 127) as u64) << 52) | ((m & 0x7f_ffff) as u64) << 29)
}

#[inline]
pub fn narrow(a: f64) -> f32 {
    let n = a.to_bits();
    let sign = (n >> 32) as u32 & 0x8000_0000;
    let magnitude = n & 0x7fff_ffff_ffff_ffff;
    if magnitude == 0 {
        return f32::from_bits(sign);
    }
    if magnitude >= 0x7ff0_0000_0000_0000 {
        let payload = if magnitude == 0x7ff0_0000_0000_0000 {
            0
        } else {
            ((n >> 29) as u32 & 0x7f_ffff) | (1 << 22)
        };
        return f32::from_bits(sign | 0x7f80_0000 | payload);
    }
    let (e, m) = double::unpack(magnitude);
    let high = (m >> 26) as u32 | u32::from((m << 38) != 0);
    single::pack(sign, e - 1023 + 127, high)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hint::black_box;

    macro_rules! check {
        ($get:expr, $want:expr, $a:expr, $b:expr) => {{
            let actual = $get;
            let expected = $want;
            if !expected.is_nan() || !actual.is_nan() {
                assert_eq!(
                    actual.to_bits(),
                    expected.to_bits(),
                    "{} {:x}, {:x}",
                    stringify!($get),
                    $a.to_bits(),
                    $b.to_bits()
                );
            }
        }};
    }

    macro_rules! compare {
        ($module:ident, $real:ty, $bits:ty, $test:ident) => {
            fn $test(a: $real, b: $real) {
                let (a, b) = black_box((a, b));
                check!($module::add(a, b), a + b, a, b);
                check!($module::sub(a, b), a - b, a, b);
                check!($module::mul(a, b), a * b, a, b);
                check!($module::div(a, b), a / b, a, b);
                check!($module::rem(a, b), a % b, a, b);
                check!($module::sqrt(a), a.sqrt(), a, b);
                check!($module::ceil(a), a.ceil(), a, b);
                check!($module::floor(a), a.floor(), a, b);
                check!($module::trunc(a), a.trunc(), a, b);
                // A platform round() can add 0.5 before truncation. That
                // rounds the predecessor of 0.5 up twice on MinGW. Compare
                // against the fractional magnitude instead. Subtraction
                // from the integer part is exact, and trunc preserves -0.
                let whole = a.trunc();
                let nearest = if (a - whole).abs() >= 0.5 {
                    whole + a.signum()
                } else {
                    whole
                };
                check!($module::round(a), nearest, a, b);
                check!($module::round_even(a), a.round_ties_even(), a, b);
                if a != b {
                    check!($module::extreme(a, b, true, true), a.max(b), a, b);
                    check!($module::extreme(a, b, false, true), a.min(b), a, b);
                }
                assert_eq!($module::signed(a, 128), a as i128);
                assert_eq!($module::signed(a, 64), (a as i64).into());
                assert_eq!($module::signed(a, 32), (a as i32).into());
                assert_eq!($module::signed(a, 16), (a as i16).into());
                assert_eq!($module::unsigned(a, 128), a as u128);
                assert_eq!($module::unsigned(a, 64), (a as u64).into());
                assert_eq!($module::unsigned(a, 32), (a as u32).into());
                assert_eq!($module::unsigned(a, 8), (a as u8).into());
                let ordered = if a == b {
                    0
                } else if a < b {
                    -1
                } else {
                    1
                };
                assert_eq!($module::compare(a, b), ordered);
                assert_eq!($module::zero(a), a == 0.0);
                let expected = if a.is_nan() || a >= 9223372036854775808.0 {
                    i64::MIN
                } else {
                    a as i64
                };
                assert_eq!($module::trunc_i64(a), expected);
                assert_eq!(
                    $module::trunc_i32(a),
                    i32::try_from(expected).unwrap_or(i32::MIN)
                );
            }
        };
    }
    compare!(single, f32, u32, check32);
    compare!(double, f64, u64, check64);

    #[test]
    fn random_operands_including_subnormals() {
        let mut state = 0x39ec_a529_b165_42d3u64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for _ in 0..100_000 {
            let (i, j) = (next(), next());
            let (a, b) = (f32::from_bits(i as u32), f32::from_bits(j as u32));
            let (x, y) = (f64::from_bits(i), f64::from_bits(j));
            check32(a, b);
            check64(x, y);
            check!(widen(a), f64::from(a), a, b);
            check!(narrow(x), x as f32, x, y);
            let wide = ((i as u128) << 64) | (j as u128);
            check!(single::from_u128(wide), wide as f32, a, b);
            check!(double::from_u128(wide), wide as f64, x, y);
            check!(single::from_i128(wide as i128), wide as i128 as f32, a, b);
            check!(double::from_i128(wide as i128), wide as i128 as f64, x, y);
            for n in [i, i >> 32, i >> 42] {
                assert_eq!(
                    single::from_i64(n as i64).to_bits(),
                    ((n as i64) as f32).to_bits()
                );
                assert_eq!(single::from_u64(n).to_bits(), (n as f32).to_bits());
                assert_eq!(
                    double::from_i64(n as i64).to_bits(),
                    ((n as i64) as f64).to_bits()
                );
                assert_eq!(double::from_u64(n).to_bits(), (n as f64).to_bits());
            }
        }
    }

    #[test]
    fn extremes_cancellation_and_ties_at_every_exponent() {
        macro_rules! edges {
            ($real:ty,$f:literal,$max:literal,$test:ident) => {{
                for e in 0..=$max {
                    let center = <$real>::from_bits(e << $f);
                    let up = <$real>::from_bits((e << $f) + 1);
                    let down = <$real>::from_bits((e << $f).saturating_sub(1));
                    let half = <$real>::from_bits(e.saturating_sub($f + 1) << $f);
                    for a in [down, center, up] {
                        for b in [
                            down,
                            center,
                            up,
                            half,
                            <$real>::from_bits(1),
                            0.0,
                            0.5,
                            1.0,
                            2.0,
                            <$real>::MAX,
                            <$real>::INFINITY,
                        ] {
                            $test(a, b);
                            $test(a, -b);
                            $test(-a, b);
                            $test(-a, -b);
                        }
                    }
                }
            }};
        }
        edges!(f32, 23, 255u32, check32);
        edges!(f64, 52, 2047u64, check64);
        for e in 0..255 {
            for extra in [0, 1, 0x7f_fffe, 0x7f_ffff] {
                let low = f32::from_bits((e << 23) | extra);
                let high = f32::from_bits(low.to_bits() + 1);
                if !high.is_finite() {
                    continue;
                }
                let mid = ((low as f64 + high as f64) * 0.5).to_bits();
                for bits in mid - 1..=mid + 1 {
                    let value = black_box(f64::from_bits(bits));
                    check!(narrow(value), value as f32, low, high);
                    check!(narrow(-value), (-value) as f32, low, high);
                }
            }
        }
    }

    #[test]
    fn non_finite_values_have_a_fixed_encoding() {
        assert_eq!(single::extreme(-0.0, 0.0, true, true).to_bits(), 0);
        assert_eq!(
            double::extreme(0.0, -0.0, false, false).to_bits(),
            (-0.0_f64).to_bits()
        );
        assert!(single::extreme(0.0, f32::NAN, false, false).is_nan());
        let snan = f32::from_bits(0xff80_0073);
        for (bit, value) in [
            snan,
            f32::NAN,
            f32::NEG_INFINITY,
            -1.0,
            -f32::from_bits(1),
            -0.0,
            0.0,
            f32::from_bits(1),
            1.0,
            f32::INFINITY,
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(single::class(value), 1 << bit);
        }
        let qnan = f32::from_bits(0x7fc0_0025);
        for op in [
            single::add,
            single::sub,
            single::mul,
            single::div,
            single::rem,
        ] {
            assert_eq!(op(snan, qnan).to_bits(), 0xffc0_0073);
            assert_eq!(op(qnan, snan).to_bits(), 0x7fc0_0025);
            assert_eq!(op(0.0, snan).to_bits(), 0xffc0_0073);
        }
        assert_eq!(narrow(widen(snan)).to_bits(), 0xffc0_0073);
        assert_eq!(double::div(-0.0, 0.0).to_bits(), 0xfff8_0000_0000_0000);
        assert_eq!(single::mul(-0.0, f32::INFINITY).to_bits(), 0xffc0_0000);
        assert_eq!(double::sqrt(-0.0).to_bits(), (-0.0_f64).to_bits());
        assert_eq!(single::sqrt(-1.0).to_bits(), 0xffc0_0000);
    }
}
