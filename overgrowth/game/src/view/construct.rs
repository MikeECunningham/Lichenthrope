//! Constructors used by the content, game, and presentation bindings.
//! The fixed SDK layouts used here are checked in their owning units.
use crate::Ptr;

/// Only records with an all-zero initial representation use this path.
/// This includes empty vector triplets. They still have their usual
/// destruction path once the owner fills them with elements.
#[inline]
pub(crate) unsafe extern "C" fn cleared<const N: usize>(dst: Ptr) {
    unsafe { dst.write_bytes(0, N) }
}

/// Fixed strings own their character storage. The constructor only
/// writes a terminator. This is also correct for a reused buffer.
#[inline]
pub(crate) unsafe extern "C" fn empty_string(dst: Ptr) {
    unsafe { dst.write(0) }
}

#[inline]
pub(crate) unsafe fn ivec3(dst: Ptr, x: i32, y: i32, z: i32) {
    unsafe { dst.cast::<[i32; 3]>().write([x, y, z]) }
}
#[inline]
pub(crate) unsafe fn ivec4(dst: Ptr, x: i32, y: i32, z: i32, w: i32) {
    unsafe { dst.cast::<[i32; 4]>().write([x, y, z, w]) }
}
#[inline]
pub(crate) unsafe fn splat3(dst: Ptr, value: i32) {
    unsafe { ivec3(dst, value, value, value) }
}
#[inline]
pub(crate) unsafe fn splat4(dst: Ptr, value: i32) {
    unsafe { ivec4(dst, value, value, value, value) }
}
#[inline]
pub(crate) unsafe fn point4(dst: Ptr) {
    unsafe { ivec4(dst, 0, 0, 0, 1) }
}

/// Initialize arrays in their final addresses. Strings must point at
/// their own inline storage and the nonzero component of vec4 is 1.0f.
pub(crate) unsafe fn vec4_points<const COUNT: usize>(dst: Ptr) {
    for i in 0..COUNT {
        unsafe { dst.cast::<[f32; 4]>().add(i).write([0., 0., 0., 1.]) };
    }
}
pub(crate) unsafe fn unsigned4(dst: Ptr, x: u32, y: u32, z: u32, w: u32) {
    unsafe {
        dst.cast::<[u32; 4]>().write([x, y, z, w]);
    }
}
pub(crate) unsafe fn coordinates(dst: Ptr, dimensions: Ptr) {
    unsafe {
        let [x, y] = dimensions.cast::<[i32; 2]>().read();
        dst.cast::<[f32; 2]>().write([x as f32, y as f32]);
    }
}
pub(crate) unsafe fn sky_paths(dst: Ptr) {
    unsafe {
        crate::text::empty(dst);
        crate::text::empty(dst.add(32));
    }
}
pub(crate) unsafe fn ray_images(dst: Ptr) {
    for i in 0..6 {
        unsafe {
            super::initial::image_info(dst.add(i * 48));
        }
    }
}
pub(crate) unsafe fn validation_rows(dst: Ptr) {
    use crate::editors::object_sanity_state::initialize_object_sanity_state_object_sanity_state as initialize;
    for i in 0..64 {
        unsafe {
            initialize(dst.add(i * 12));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clear_only_the_expected_storage() {
        let mut bytes = [0x66; 72];
        unsafe {
            empty_string(bytes.as_mut_ptr());
            cleared::<56>(bytes.as_mut_ptr().add(8));
        }
        assert_eq!(bytes[0], 0);
        assert_eq!(bytes[1..8], [0x66; 7]);
        assert_eq!(bytes[8..64], [0; 56]);
        assert_eq!(bytes[64..], [0x66; 8]);
    }

    #[test]
    fn default_w_differs_from_an_explicit_zero() {
        let mut ints = [9i32; 4];
        let p = ints.as_mut_ptr().cast();
        unsafe {
            point4(p);
            assert_eq!(ints, [0, 0, 0, 1]);
            splat3(p, -3);
            assert_eq!(ints, [-3, -3, -3, 1]);
            splat4(p, 0);
            assert_eq!(ints, [0; 4]);
        }
    }
}
