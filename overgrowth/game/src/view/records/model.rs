//! Mesh simplification owns six arrays of floats or 32-bit indices.
//! A rigged morph target adds two arrays of weights. Keep the vertex
//! and UV histories separate, including when reusing vector capacity.
use super::WORD;
use crate::Ptr;

pub(crate) unsafe fn copy(dst: Ptr, src: Ptr) {
    for i in 0..6 {
        unsafe {
            WORD.init_copy(dst.add(24 * i), src.add(24 * i));
        }
    }
}
pub(crate) unsafe fn assign(dst: Ptr, src: Ptr) -> Ptr {
    if dst != src {
        for i in 0..6 {
            unsafe {
                WORD.assign(dst.add(24 * i), src.add(24 * i));
            }
        }
    }
    dst
}
pub(crate) unsafe extern "C" fn release<const N: usize>(value: Ptr) {
    for i in (0..N).rev() {
        unsafe {
            WORD.free(value.add(24 * i));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn morph_targets_keep_independent_mesh_buffers() {
        let mut storage = [[0u64; 24]; 3];
        let [src, a, b] = storage.each_mut().map(|row| row.as_mut_ptr().cast::<u8>());
        unsafe {
            for i in 0..8 {
                for j in 0..=i {
                    let mut v = ((i << 16) + j) as u32;
                    WORD.push(src.add(i * 24), (&raw mut v).cast());
                }
            }
            copy(a, src);
            assign(b, src);
            release::<8>(src);
            assign(b, b);
            for i in 0..6 {
                let left = WORD.at(a.add(i * 24), i as u64);
                let right = WORD.at(b.add(i * 24), i as u64);
                assert_ne!(left, right);
                let last = left.cast::<u32>().read();
                assert_eq!(last, ((i << 16) + i) as u32);
                assert_eq!(last, right.cast::<u32>().read());
            }
            release::<6>(a);
            release::<6>(b);
        }
    }
}
