// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
//! Color wheel and terrain classification. Preserve the truncation of the
//! red sector in the game, including angles below zero.
#![forbid(unsafe_code)]

pub(crate) fn hsv(rgb: [f32; 3]) -> [f32; 3] {
    let [r, g, b] = rgb;
    let hi = r.max(g).max(b);
    let lo = r.min(g).min(b);
    let range = hi - lo;
    let h = if hi == lo {
        0.
    } else if hi == r {
        ((60. * ((g - b) / range)) as i32 % 360) as f32
    } else if hi == g {
        60. * ((b - r) / range) + 120.
    } else {
        60. * ((r - g) / range) + 240.
    };
    [h, if hi == 0. { 0. } else { range / hi }, hi]
}

/// The weight-map calculation divides by 256 and measures the shorter hue arc.
pub(crate) fn hsv_bytes(c: [u8; 3]) -> [f32; 3] {
    let [h, s, v] = hsv(c.map(|b| f32::from(b) / 256.));
    [h / 360., s, v]
}
pub(crate) fn distance([x, sa, va]: [f32; 3], [y, sb, vb]: [f32; 3]) -> f32 {
    let h = (x - y)
        .abs()
        .min((x - (1. + y)).abs().min((1. + x - y).abs()));
    let (s, v) = (sa - sb, va - vb);
    h * h + s * s + v * v
}

/// Write the final RGBA order directly. Further materials use the implicit
/// fourth weight. A strict comparison preserves the earlier entry on ties.
pub(crate) fn weights(pixels: &mut [[u8; 4]], palette: &[[f32; 3]]) {
    const MASKS: [[u8; 4]; 4] = [
        [0, 0, 255, 255],
        [0, 255, 0, 255],
        [255, 0, 0, 255],
        [0, 0, 0, 255],
    ];
    if palette.len() <= 1 {
        pixels.fill(MASKS[if palette.is_empty() { 3 } else { 0 }]);
        return;
    }
    for pixel in pixels {
        let [r, g, b, _] = *pixel;
        let key = hsv_bytes([r, g, b]);
        let mut nearest = 3;
        let mut best = f32::INFINITY;
        for (i, &color) in palette.iter().enumerate() {
            let d = distance(key, color);
            if d < best {
                best = d;
                nearest = i;
            }
        }
        *pixel = MASKS[nearest.min(3)];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn weights_match_original_channels_and_first_of_tied_colors() {
        let keys = [
            [120, 12, 20],
            [19, 33, 44],
            [0, 12, 70],
            [123, 123, 123],
            [120, 12, 20],
        ];
        let mut pixels = keys.map(|[x, y, z]| [x, y, z, 0]);
        weights(&mut pixels, &keys.map(hsv_bytes));
        assert_eq!(
            pixels,
            [
                [0, 0, 255, 255],
                [0, 255, 0, 255],
                [255, 0, 0, 255],
                [0, 0, 0, 255],
                [0, 0, 255, 255]
            ]
        );
        weights(&mut pixels, &[]);
        assert_eq!(pixels, [[0, 0, 0, 255]; 5]);
    }
}
