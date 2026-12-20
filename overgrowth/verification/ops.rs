//! Private scalar ABI for the independent arithmetic build. This object is
//! compiled normally so its own definitions can never be rewritten as calls
//! to themselves. Only the bits of a floating-point argument are accessed.
#![no_std]
#![deny(unsafe_op_in_unsafe_fn)]
#[path = "../language/src/binary.rs"]
#[allow(dead_code)]
mod binary;

macro_rules! scalar {
    ($mod:ident, $float:ty, $width:literal) => {
        mod $mod {
            use super::binary::$mod as fp;
            #[unsafe(export_name=concat!("lich_ieee_class",$width))]
            pub extern "C" fn classify(x: $float) -> u32 {
                fp::class(x)
            }
            #[unsafe(export_name=concat!("lich_ieee_add",$width))]
            pub extern "C" fn add(a: $float, b: $float) -> $float {
                fp::add(a, b)
            }
            #[unsafe(export_name=concat!("lich_ieee_sub",$width))]
            pub extern "C" fn sub(a: $float, b: $float) -> $float {
                fp::sub(a, b)
            }
            #[unsafe(export_name=concat!("lich_ieee_mul",$width))]
            pub extern "C" fn mul(a: $float, b: $float) -> $float {
                fp::mul(a, b)
            }
            #[unsafe(export_name=concat!("lich_ieee_div",$width))]
            pub extern "C" fn div(a: $float, b: $float) -> $float {
                fp::div(a, b)
            }
            #[unsafe(export_name=concat!("lich_ieee_rem",$width))]
            pub extern "C" fn rem(a: $float, b: $float) -> $float {
                fp::rem(a, b)
            }
            #[unsafe(export_name=concat!("lich_ieee_sqrt",$width))]
            pub extern "C" fn sqrt(a: $float) -> $float {
                fp::sqrt(a)
            }
            #[unsafe(export_name=concat!("lich_ieee_ceil",$width))]
            pub extern "C" fn ceil(x: $float) -> $float {
                fp::ceil(x)
            }
            #[unsafe(export_name=concat!("lich_ieee_floor",$width))]
            pub extern "C" fn floor(x: $float) -> $float {
                fp::floor(x)
            }
            #[unsafe(export_name=concat!("lich_ieee_trunc",$width))]
            pub extern "C" fn trunc(x: $float) -> $float {
                fp::trunc(x)
            }
            #[unsafe(export_name=concat!("lich_ieee_round",$width))]
            pub extern "C" fn round(x: $float) -> $float {
                fp::round(x)
            }
            #[unsafe(export_name=concat!("lich_ieee_round_even",$width))]
            pub extern "C" fn round_even(x: $float) -> $float {
                fp::round_even(x)
            }
            #[unsafe(export_name=concat!("lich_ieee_minnum",$width))]
            pub extern "C" fn minnum(x: $float, y: $float) -> $float {
                fp::extreme(x, y, false, true)
            }
            #[unsafe(export_name=concat!("lich_ieee_minimum",$width))]
            pub extern "C" fn minimum(x: $float, y: $float) -> $float {
                fp::extreme(x, y, false, false)
            }
            #[unsafe(export_name=concat!("lich_ieee_maxnum",$width))]
            pub extern "C" fn maxnum(x: $float, y: $float) -> $float {
                fp::extreme(x, y, true, true)
            }
            #[unsafe(export_name=concat!("lich_ieee_maximum",$width))]
            pub extern "C" fn maximum(x: $float, y: $float) -> $float {
                fp::extreme(x, y, true, false)
            }
            #[unsafe(export_name=concat!("lich_ieee_cmp",$width))]
            pub extern "C" fn cmp(a: $float, b: $float) -> u32 {
                fp::relation(a, b)
            }
            #[unsafe(export_name=concat!("lich_ieee_wide_i",$width))]
            pub extern "C" fn from_signed_wide(n: i128) -> $float {
                fp::from_i128(n)
            }
            #[unsafe(export_name=concat!("lich_ieee_wide_u",$width))]
            pub extern "C" fn from_unsigned_wide(n: u128) -> $float {
                fp::from_u128(n)
            }
            #[unsafe(export_name=concat!("lich_ieee_from_i",$width))]
            pub extern "C" fn from_signed(n: i64) -> $float {
                fp::from_i64(n)
            }
            #[unsafe(export_name=concat!("lich_ieee_from_u",$width))]
            pub extern "C" fn from_unsigned(n: u64) -> $float {
                fp::from_u64(n)
            }
            #[unsafe(export_name=concat!("lich_ieee_to_i",$width))]
            pub extern "C" fn to_signed(n: $float, width: u32) -> i64 {
                fp::signed(n, width) as i64
            }
            #[unsafe(export_name=concat!("lich_ieee_to_wide_i",$width))]
            pub extern "C" fn to_signed_wide(n: $float, width: u32) -> i128 {
                fp::signed(n, width)
            }
            #[unsafe(export_name=concat!("lich_ieee_to_u",$width))]
            pub extern "C" fn to_unsigned(n: $float, width: u32) -> u64 {
                fp::unsigned(n, width) as u64
            }
            #[unsafe(export_name=concat!("lich_ieee_to_wide_u",$width))]
            pub extern "C" fn to_unsigned_wide(n: $float, width: u32) -> u128 {
                fp::unsigned(n, width)
            }
        }
    };
}
scalar!(single, f32, "32");
scalar!(double, f64, "64");

#[unsafe(no_mangle)]
pub extern "C" fn lich_ieee_widen32(value: f32) -> f64 {
    binary::widen(value)
}
#[unsafe(no_mangle)]
pub extern "C" fn lich_ieee_narrow64(value: f64) -> f32 {
    binary::narrow(value)
}
