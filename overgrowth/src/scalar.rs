//! One math implementation on both sides of the Bullet ABI. Keep the original
//! single-precision rounding points. Only the differential test compiles the
//! host transcendental path, to compare to the unmodified reference library.

macro_rules! unary {
    ($name:ident, $symbol:literal, $portable:ident) => {
        #[unsafe(export_name = $symbol)]
        pub extern "C" fn $name(x: f32) -> f32 {
            if cfg!(lich_bullet_reference) {
                x.$name()
            } else {
                libm::$portable(f64::from(x)) as f32
            }
        }
    };
}

unary!(sin, "lich_bt_sinf", sin);
unary!(cos, "lich_bt_cosf", cos);
unary!(asin, "lich_bt_asinf", asin);
unary!(acos, "lich_bt_acosf", acos);

#[unsafe(export_name = "lich_bt_atan2f")]
pub extern "C" fn atan2(y: f32, x: f32) -> f32 {
    if cfg!(lich_bullet_reference) {
        y.atan2(x)
    } else {
        libm::atan2(f64::from(y), f64::from(x)) as f32
    }
}

#[unsafe(export_name = "lich_bt_powf")]
pub extern "C" fn pow(x: f32, exponent: f32) -> f32 {
    if cfg!(lich_bullet_reference) {
        x.powf(exponent)
    } else {
        libm::pow(f64::from(x), f64::from(exponent)) as f32
    }
}

#[unsafe(export_name = "lich_bt_fmodf")]
pub extern "C" fn fmod(x: f32, y: f32) -> f32 {
    if cfg!(lich_bullet_reference) {
        x % y
    } else {
        libm::fmodf(x, y)
    }
}

#[unsafe(export_name = "lich_bt_ceilf")]
pub extern "C" fn ceil(x: f32) -> f32 {
    if cfg!(lich_bullet_reference) {
        x.ceil()
    } else {
        libm::ceilf(x)
    }
}

#[unsafe(export_name = "lich_bt_sqrtf")]
pub extern "C" fn sqrt(x: f32) -> f32 {
    if cfg!(lich_bullet_reference) {
        x.sqrt()
    } else {
        libm::sqrtf(x)
    }
}

// GCC combines calls with the same argument, even with fast-math off.
#[unsafe(export_name = "lich_bt_sincosf")]
unsafe extern "C" fn sincos(x: f32, s: *mut f32, c: *mut f32) {
    unsafe {
        s.write(sin(x));
        c.write(cos(x));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn combined_trig_and_signed_zero_match_the_scalar_contract() {
        for x in [-0.0_f32, 0.0, 0.125, 1.0, -2.5, 12288.75] {
            let (mut a, mut b) = (0., 0.);
            unsafe {
                sincos(x, &mut a, &mut b);
            }
            assert_eq!(a.to_bits(), sin(x).to_bits());
            assert_eq!(b.to_bits(), cos(x).to_bits());
        }
        assert_eq!(sin(-0.0).to_bits(), (-0.0_f32).to_bits());
        assert_eq!(atan2(-0., -1.), -std::f32::consts::PI);
        assert_eq!(fmod(-4., 2.).to_bits(), (-0.0_f32).to_bits());
    }
    #[test]
    fn subnormal_square_roots_survive() {
        for bits in [1, 2, 0x007fffff, 0x00800000, 0x3f800001, 0x7f7fffff] {
            let f = f32::from_bits(bits);
            assert_eq!(sqrt(f).to_bits(), f.sqrt().to_bits());
        }
    }
}
