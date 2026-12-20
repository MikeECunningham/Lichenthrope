// SPDX-License-Identifier: Apache-2.0
//! Terrain color sampling uses Crunch's CPU interpolation, including a
//! three-color palette for reversed DXT3 and DXT5 endpoints. The GPU still gets the
//! original blocks. DDS uses a different rounding rule for decoded colors.
#![forbid(unsafe_code)]

use super::{
    PIXEL_FMT_DXT1, PIXEL_FMT_DXT1_A, PIXEL_FMT_DXT2, PIXEL_FMT_DXT3, PIXEL_FMT_DXT4,
    PIXEL_FMT_DXT5,
};

fn endpoint(c: u16) -> [u8; 4] {
    let expand5 = |x: u16| ((x << 3) | (x >> 2)) as u8;
    let g = (c >> 5) & 63;
    [
        expand5(c & 31),
        ((g << 2) | (g >> 4)) as u8,
        expand5(c >> 11),
        255,
    ]
}

fn blend(a: u8, b: u8, step: u16, steps: u16) -> u8 {
    ((u16::from(a) * (steps - step) + u16::from(b) * step) / steps) as u8
}

fn palette(block: &[u8]) -> [[u8; 4]; 4] {
    let [a, b, c, d] = block[..4] else {
        unreachable!()
    };
    let l = u16::from_le_bytes([a, b]);
    let r = u16::from_le_bytes([c, d]);
    let (x, y) = (endpoint(l), endpoint(r));
    let at = |n, d| std::array::from_fn(|i| blend(x[i], y[i], n, d));
    if l > r {
        [x, y, at(1, 3), at(2, 3)]
    } else {
        [x, y, at(1, 2), [0; 4]]
    }
}

fn alpha_table(x: u8, y: u8) -> [u8; 8] {
    let mut values = [x, y, 0, 0, 0, 0, 0, 255];
    let steps = if x > y { 7 } else { 5 };
    for i in 1..steps {
        values[i + 1] = blend(x, y, i as u16, steps as u16);
    }
    values
}

#[derive(Clone, Copy, PartialEq)]
enum Alpha {
    Palette,
    Explicit,
    Interpolated,
}

pub(super) fn bgra(format: u32, width: usize, height: usize, source: &[u8]) -> Option<Vec<u8>> {
    let n = width.checked_mul(height)?.checked_mul(4)?;
    if n == 0 || n > 1 << 30 {
        return None;
    }
    let alpha = match format {
        PIXEL_FMT_DXT1 | PIXEL_FMT_DXT1_A => Alpha::Palette,
        PIXEL_FMT_DXT2 | PIXEL_FMT_DXT3 => Alpha::Explicit,
        PIXEL_FMT_DXT4 | PIXEL_FMT_DXT5 => Alpha::Interpolated,
        _ => {
            if source.len() != n {
                return None;
            }
            let mut data = source.to_vec();
            for pixel in data.as_chunks_mut::<4>().0 {
                pixel.swap(0, 2);
            }
            return Some(data);
        }
    };
    let pitch = width.div_ceil(4);
    let stride = if alpha == Alpha::Palette { 8 } else { 16 };
    if source.len() != pitch * height.div_ceil(4) * stride {
        return None;
    }
    let mut output = vec![0u8; n];
    let pixels = output.as_chunks_mut::<4>().0;
    for (by, row) in source.chunks_exact(pitch * stride).enumerate() {
        let top = by * 4;
        let rows = (height - top).min(4);
        for (bx, block) in row.chunks_exact(stride).enumerate() {
            let left = bx * 4;
            let cols = (width - left).min(4);
            let rgb = &block[stride - 8..];
            let table = palette(rgb);
            let mut colors = u32::from_le_bytes(rgb[4..].try_into().ok()?);
            let mut alphas = u64::from_le_bytes(block[..8].try_into().ok()?);
            let opacity = if alpha == Alpha::Interpolated {
                alphas >>= 16;
                alpha_table(block[0], block[1])
            } else {
                [0; 8]
            };
            for y in 0..rows {
                let offset = (top + y) * width + left;
                let mut indices = colors;
                let mut weights = alphas;
                for pixel in &mut pixels[offset..offset + cols] {
                    *pixel = table[(indices & 3) as usize];
                    indices >>= 2;
                    match alpha {
                        Alpha::Palette => (),
                        Alpha::Explicit => {
                            pixel[3] = (weights as u8 & 15) * 17;
                            weights >>= 4;
                        }
                        Alpha::Interpolated => {
                            pixel[3] = opacity[(weights & 7) as usize];
                            weights >>= 3;
                        }
                    }
                }
                colors >>= 8;
                alphas >>= if alpha == Alpha::Explicit { 16 } else { 12 };
            }
        }
    }
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clipped_blocks_keep_their_four_texel_stride() {
        let data = [0, 0, 0xff, 0xff, 0, 0x55, 0xaa, 0xff];
        let out = bgra(PIXEL_FMT_DXT1, 1, 4, &data).unwrap();
        assert_eq!(
            out.as_chunks::<4>().0,
            &[[0, 0, 0, 255], [255; 4], [127, 127, 127, 255], [0; 4]]
        );
        assert!(bgra(PIXEL_FMT_DXT1, 1, 5, &data).is_none());
        assert!(bgra(PIXEL_FMT_DXT3, usize::MAX, 2, &[]).is_none());
    }
    #[test]
    fn explicit_and_interpolated_alpha_keep_the_black_selector() {
        let mut data = [0xff; 16];
        data[8] = 0;
        data[9] = 0;
        assert_eq!(bgra(PIXEL_FMT_DXT3, 1, 1, &data).unwrap(), [0, 0, 0, 255]);
        assert_eq!(bgra(PIXEL_FMT_DXT5, 1, 1, &data).unwrap(), [0, 0, 0, 255]);
        assert_eq!(alpha_table(30, 99), [30, 99, 43, 57, 71, 85, 0, 255]);
    }
}
