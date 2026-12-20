//! Fixed-size SDK values. These operations borrow the caller's storage.
//! In particular, std::min/max return the address of an argument. A tie or
//! an unordered floating-point comparison always retains the first one.
use crate::Ptr;

#[inline]
pub(crate) unsafe fn select<T: Copy + PartialOrd, const MAX: bool>(a: Ptr, b: Ptr) -> Ptr {
    let (x, y) = unsafe { (a.cast::<T>().read(), b.cast::<T>().read()) };
    let prefer_second = if MAX { x < y } else { y < x };
    if prefer_second { b } else { a }
}

#[inline]
pub(crate) unsafe fn list_min<T: Copy + PartialOrd>(list: Ptr) -> T {
    // GNU initializer_list consists of a pointer and a size. Like the
    // original overload, this operation requires at least one element.
    unsafe {
        let first = super::cursor(list).cast::<T>();
        let n = list.add(8).cast::<usize>().read();
        let mut best = first.read();
        for index in 1..n {
            let x = first.add(index).read();
            if x < best {
                best = x;
            }
        }
        best
    }
}

#[inline]
pub(crate) unsafe fn length<const N: u64>(_: Ptr) -> u64 {
    N
}

/// Copy a value whose full representation is copied by both supported
/// compilers. Layout and trivial copy semantics are asserted beside the
/// original declaration. Raw copy permits self-assignment and padding.
#[inline]
pub(crate) unsafe fn assign<const BYTES: usize>(dst: Ptr, src: Ptr) -> Ptr {
    unsafe { std::ptr::copy(src, dst, BYTES) };
    dst
}

#[inline]
pub(crate) unsafe fn assign_indices<const N: usize>(dst: Ptr, src: Ptr) -> Ptr {
    unsafe {
        let words = src.cast::<[i32; N]>().read();
        dst.cast::<[i32; N]>().write(words);
    }
    dst
}

#[inline]
pub(crate) unsafe fn ivec2(dst: Ptr, x: i32, y: i32) {
    unsafe { dst.cast::<[i32; 2]>().write([x, y]) }
}

#[inline]
pub(crate) unsafe fn splat(dst: Ptr, xy: i32) {
    unsafe { ivec2(dst, xy, xy) }
}

#[inline]
pub(crate) unsafe fn origin(dst: Ptr) {
    unsafe { splat(dst, 0) }
}

#[inline]
pub(crate) unsafe fn as_data(dst: Ptr) {
    // ASData starts with the scene and GUI pointers cleared.
    unsafe { dst.write_bytes(0, 16) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn select_original_scalar_and_keep_ties() {
        for (mut x, mut y, min, max) in [
            (0.0f32, -0.0, 0, 0),
            (f32::NAN, 4., 0, 0),
            (-4., f32::NAN, 0, 0),
            (3., -2., 1, 0),
            (-2., 3., 0, 1),
        ] {
            let a = (&raw mut x).cast();
            let b = (&raw mut y).cast();
            unsafe {
                assert_eq!(select::<f32, false>(a, b), [a, b][min]);
                assert_eq!(select::<f32, true>(a, b), [a, b][max]);
            }
        }
    }
}
