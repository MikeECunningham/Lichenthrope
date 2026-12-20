//! Values passed between IMUI and AngelScript. A FontSetup owns the first
//! string at offset zero. SizePolicy is polymorphic and assignment must
//! preserve the destination's vptr. Layout checks live in the IMUI ABI.
//! Derived from im_support.cpp, im_text.h and im_container.h.
//! Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
use crate::{Ptr, text, view::Components as V};
pub(super) use lichenthrope_storage::allocate;
pub(super) use lichenthrope_storage::release as delete;

fn parse(bytes: &[u8], base: u32) -> i64 {
    if !matches!(base, 10 | 16) {
        return 0;
    }
    let (negative, bytes) = match bytes {
        [b'-', rest @ ..] => (true, rest),
        [b'+', rest @ ..] => (false, rest),
        other => (false, other),
    };
    let mut result = 0i64;
    for &c in bytes {
        let Some(digit) = char::from(c).to_digit(base) else {
            break;
        };
        result = result
            .wrapping_mul(i64::from(base))
            .wrapping_add(i64::from(digit));
    }
    if negative {
        result.wrapping_neg()
    } else {
        result
    }
}

fn color(bytes: &[u8]) -> V<4> {
    // The SDK interprets #rgb as a fixed fraction in sixteenths.
    let (width, divisor) = match bytes {
        [b'#', _, _, _] => (1, 16.),
        [b'#', _, _, _, _, _, _] => (2, 255.),
        _ => return V::splat(1.),
    };
    let channel = |i: usize| {
        let start = 1 + width * i;
        parse(&bytes[start..start + width], 16) as f32 / divisor
    };
    V([channel(0), channel(1), channel(2), 1.])
}

pub(crate) unsafe extern "C" fn hex_color(hex: Ptr) -> V<4> {
    color(unsafe { text::bytes(hex) })
}

unsafe fn properties(dst: Ptr, size: i32, tint: V<4>, shadow: bool) {
    unsafe {
        dst.add(32).cast::<i32>().write_unaligned(size);
        tint.store(dst.add(36));
        dst.add(52).cast::<f32>().write_unaligned(0.);
        dst.add(56).write(shadow.into());
    }
}

pub(crate) unsafe extern "C" fn default_font(dst: Ptr) {
    unsafe {
        text::from_c(dst, c"OpenSans-Regular".as_ptr().cast_mut().cast());
        properties(dst, 60, color(b"#fff"), false);
    }
}
pub(crate) unsafe extern "C" fn font(dst: Ptr, name: Ptr, size: i32, tint: V<4>, shadow: bool) {
    unsafe {
        text::copy(dst, name);
        properties(dst, size, tint, shadow);
    }
}
pub(crate) unsafe extern "C" fn copy_font(dst: Ptr, src: Ptr) {
    unsafe {
        text::copy(dst, src);
        dst.add(32).copy_from_nonoverlapping(src.add(32), 25);
    }
}
pub(crate) unsafe extern "C" fn assign_font(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        unsafe {
            text::assign(dst, src);
            dst.add(32).copy_from_nonoverlapping(src.add(32), 25);
        }
    }
    dst
}

pub(crate) unsafe extern "C" fn new_font() -> Ptr {
    unsafe {
        let dst = allocate(64);
        default_font(dst);
        dst
    }
}
pub(crate) unsafe extern "C" fn delete_font(dst: Ptr) {
    if !dst.is_null() {
        unsafe {
            text::destroy(dst);
            delete(dst, 64);
        }
    }
}

pub(crate) use super::im_container::{
    initialize_size_policy_size_policy as default_policy,
    initialize_size_policy_size_policy_2 as policy,
};

pub(crate) unsafe extern "C" fn assign_policy(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        unsafe {
            dst.add(8).write(src.add(8).read());
            dst.add(12).copy_from_nonoverlapping(src.add(12), 12);
        }
    }
    dst
}
pub(crate) unsafe extern "C" fn copy_policy(dst: Ptr, src: Ptr) {
    unsafe {
        default_policy(dst);
        assign_policy(dst, src);
    }
}
// By-value policies are exact SizePolicy instances with no owned resources.
pub(crate) unsafe extern "C" fn drop_policy(_: Ptr) {}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn script_integer_prefix_and_color_conventions() {
        assert_eq!(parse(b" -99", 10), 0);
        assert_eq!(parse(b"+008x", 10), 8);
        assert_eq!(parse(b"-FeD\0A", 16), -0xfed);
        assert_eq!(parse(b"10", 2), 0);
        assert_eq!(parse(b"FFFFFFFFFFFFFFFF", 16), -1);
        assert_eq!(color(b"#fff").0, [15. / 16., 15. / 16., 15. / 16., 1.]);
        assert_eq!(color(b"#FFFFFF").0, [1.; 4]);
        assert_eq!(
            color(b"#1aF008").0,
            [26. / 255., 240. / 255., 8. / 255., 1.]
        );
        assert_eq!(
            color(b"#fZ-711").0,
            [15. / 255., -7. / 255., 17. / 255., 1.]
        );
        assert_eq!(color(b"abc").0, [1.; 4]);
    }
}
