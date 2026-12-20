//! Altered Rust translation of the 2.32 integer exponent helpers. See
//! LICENSE. Used by both the SDK constant folder and the running VM.
use super::limits::*;

macro_rules! signed {
    ($fn:ident,$num:ty,$limits:ident,$link:literal) => {
        // The compiler passes an uninitialized output argument. Do not
        // materialize a reference to it until its first write.
        const _: () = {
            #[unsafe(export_name=$link)]
            unsafe extern "C" fn export(base: $num, exp: $num, out: *mut bool) -> $num {
                let mut overflow = false;
                let value = $fn(base, exp, &mut overflow);
                unsafe { out.write(overflow) };
                value
            }
        };
        pub(super) fn $fn(base: $num, exp: $num, overflow: &mut bool) -> $num {
            *overflow = false;
            if exp < 0 || (base == 0 && exp == 0) {
                *overflow = base == 0;
                return 0;
            }
            if exp >= <$num>::BITS as $num - 1 {
                return match base {
                    0 => 0,
                    1 => 1,
                    -1 => {
                        if exp & 1 == 0 {
                            1
                        } else {
                            -1
                        }
                    }
                    _ => {
                        *overflow = true;
                        0
                    }
                };
            }
            let limit = $limits[exp as usize];
            if limit != 0 && limit < u64::from(base.unsigned_abs()) {
                *overflow = true;
                return 0;
            }
            base.wrapping_pow(exp as u32)
        }
    };
}
macro_rules! unsigned {
    ($fn:ident,$num:ty,$limits:ident,$link:literal) => {
        // The compiler passes an uninitialized output argument. Do not
        // materialize a reference to it until its first write.
        const _: () = {
            #[unsafe(export_name=$link)]
            unsafe extern "C" fn export(base: $num, exp: $num, out: *mut bool) -> $num {
                let mut overflow = false;
                let value = $fn(base, exp, &mut overflow);
                unsafe { out.write(overflow) };
                value
            }
        };
        pub(super) fn $fn(base: $num, exp: $num, overflow: &mut bool) -> $num {
            *overflow = false;
            if base == 0 && exp == 0 {
                *overflow = true;
                return 0;
            }
            if exp >= <$num>::BITS as $num {
                if base == 1 {
                    return 1;
                }
                *overflow = base != 0;
                return 0;
            }
            let limit = $limits[exp as usize];
            if limit != 0 && limit < u64::from(base) {
                *overflow = true;
                return 0;
            }
            base.wrapping_pow(exp as u32)
        }
    };
}
signed!(i32_power, i32, SIGNED32, "_Z7as_powiiiRb");
signed!(i64_power, i64, SIGNED64, "_Z9as_powi64llRb");
unsigned!(u32_power, u32, UNSIGNED32, "_Z7as_powujjRb");
unsigned!(u64_power, u64, UNSIGNED64, "_Z9as_powu64mmRb");

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compiler_power_bounds_and_negative_exponents() {
        let mut fail = true;
        assert_eq!(i32_power(-2, 30, &mut fail), 1 << 30);
        assert!(!fail);
        assert_eq!(i32_power(-2, 31, &mut fail), 0);
        assert!(fail);
        assert_eq!(i64_power(-1, -2, &mut fail), 0);
        assert!(!fail);
        assert_eq!(u64_power(0, 0, &mut fail), 0);
        assert!(fail);
        assert_eq!(u32_power(1, u32::MAX, &mut fail), 1);
        assert!(!fail);
        assert_eq!(u64_power(2, 63, &mut fail), 1 << 63);
        assert!(!fail);
    }
}
