//! Shared arithmetic for translated game code. Preserve operand order,
//! C++ mixed argument promotion and the session's selected math library.

// Source/Math/enginemath.h computes both ratios in double precision
// and rounds only when casting to a float at each editor operation.
pub(crate) const DEG_TO_RAD: f32 = (std::f64::consts::PI / 180.) as f32;
pub(crate) const RAD_TO_DEG: f32 = (180. / std::f64::consts::PI) as f32;
pub(crate) const EPSILON: f32 = 0.000_001;

/// The engine's binary min and max keep the first operand on equality
/// or unordered input. Preserve its bit pattern, including signed zero.
/// For arguments that alias a mutation, view::fixed::select keeps the
/// original late load and returns the selected address.
#[inline]
pub(crate) fn minimum<T: PartialOrd>(a: T, b: T) -> T {
    if b < a { b } else { a }
}

#[inline]
pub(crate) fn maximum<T: PartialOrd>(a: T, b: T) -> T {
    if a < b { b } else { a }
}

/// The engine tests the lower bound first, even with crossed bounds. A NaN
/// input survives the comparisons. Ord::clamp would panic in that case.
#[inline]
pub(crate) fn clamp<T: PartialOrd>(value: T, low: T, high: T) -> T {
    if value < low {
        low
    } else if value > high {
        high
    } else {
        value
    }
}

#[inline]
pub(crate) fn sign(x: f32) -> i32 {
    if x < 0.0 { -1 } else { 1 }
}
#[inline]
pub(crate) fn square(x: f32) -> f32 {
    x * x
}
#[inline]
pub(crate) fn first_set(bits: i32) -> i32 {
    if bits == 0 {
        0
    } else {
        bits.trailing_zeros() as i32 + 1
    }
}
#[inline]
pub(crate) fn root(value: u64) -> f64 {
    (value as f64).sqrt()
}

pub(crate) fn power(x: impl Into<f64>, y: impl Into<f64>) -> f64 {
    crate::precision::pow(x.into(), y.into())
}
pub(crate) fn log(x: i32) -> f64 {
    crate::precision::log(x.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extrema_keep_signed_zero_and_the_first_unordered_operand() {
        let nan = f32::from_bits(0x7fc0_1172);
        for (a, b) in [(nan, 1.), (1., nan), (-0., 0.), (0., -0.)] {
            assert_eq!(minimum(a, b).to_bits(), a.to_bits());
            assert_eq!(maximum(a, b).to_bits(), a.to_bits());
        }
        assert_eq!(minimum(8_u32, 2), 2);
        assert_eq!(maximum(-5_i32, -3), -3);
    }

    #[test]
    fn game_scalar_edges() {
        assert_eq!(clamp(3, 4, -1), 4);
        assert_eq!(clamp(5, 4, -1), -1);
        assert_eq!(clamp(-0.0f32, 0.0, 1.0).to_bits(), (-0.0f32).to_bits());
        let nan = f32::from_bits(0xffc01234);
        assert_eq!(clamp(nan, 1., 2.).to_bits(), nan.to_bits());
        assert_eq!((sign(nan), sign(-0.0), sign(-0.1)), (1, 1, -1));
        assert_eq!(
            (first_set(0), first_set(-8), first_set(i32::MIN)),
            (0, 4, 32)
        );
        assert_eq!(power(0.5f32, -2), 4.);
        assert_eq!(power(-3, 2.0f32), 9.);
        assert_eq!(log(1), 0.);
        assert_eq!(root(u64::MAX), 4294967296.);
    }
}
