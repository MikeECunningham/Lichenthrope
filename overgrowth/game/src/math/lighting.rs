//! Editor sun controls and the flare renderer use the same thresholds.
//! Source/Editors/sky_editor.cpp and Graphics/flares.h, Wolfire Games LLC.
//! SPDX-License-Identifier: Apache-2.0
use crate::view::Components;
use std::f32::consts::PI;

pub(crate) const SHARP_GLARE: f32 = 1.5;
pub(crate) const SOFT_GLARE: f32 = 2.5;
pub(crate) const NO_GLARE: f32 = 4.0;

pub(crate) const DEFAULT_ANGLE: f32 = PI / 30.0;
pub(crate) const MIN_ANGLE: f32 = PI / 100.0;
pub(crate) const MAX_ANGLE: f32 = PI / 10.0;

// Round tanf once at each of the three fixed angles. Preserve the native
// binary32 results independently of host libm and compiler constant folding.
const DEFAULT_SIZE: f32 = f32::from_bits(0x3dd7_40e4);
const MIN_SIZE: f32 = f32::from_bits(0x3d00_b8d4);
const MAX_SIZE: f32 = f32::from_bits(0x3ea6_5be0);
pub(crate) const ORB_SCALE: f32 = DEFAULT_SIZE * 0.1;
pub(crate) const BRIGHTNESS: f32 = 1.0 / (DEFAULT_SIZE * DEFAULT_SIZE);
pub(crate) const MIN_BRIGHTNESS: f32 = MIN_SIZE * MIN_SIZE * BRIGHTNESS;
pub(crate) const MAX_BRIGHTNESS: f32 = MAX_SIZE * MAX_SIZE * BRIGHTNESS;

const STOPS: [[f32; 3]; 6] = [
    [1., 1., 1.],
    [252. / 255., 1., 178. / 255.],
    [1., 223. / 255., 178. / 255.],
    [1., 178. / 255., 178. / 255.],
    [1., 178. / 255., 232. / 255.],
    [225. / 255., 248. / 255., 1.],
];

/// The angle has already been reduced to the first revolution. Preserve
/// the final sector for a negative angle that rounded up to 360 degrees.
pub(crate) fn sky_color(angle: f32) -> Components<3> {
    let index = (0..5).find(|i| angle < (i + 1) as f32 * 60.).unwrap_or(5);
    let t = (angle - index as f32 * 60.) / 60.;
    let a = Components(STOPS[index]);
    let b = Components(STOPS[(index + 1) % STOPS.len()]);
    b.mul(Components::splat(t))
        .add(a.mul(Components::splat(1.0 - t)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_editor_ranges() {
        assert_eq!(BRIGHTNESS.to_bits(), 0x42b50bd8);
        assert_eq!(MIN_BRIGHTNESS.to_bits(), 0x3db7182b);
        assert_eq!(MAX_BRIGHTNESS.to_bits(), 0x4118e894);
        assert_eq!(ORB_SCALE.to_bits(), 0x3c2c33ea);
    }

    #[test]
    fn adjacent_stops_and_wrap() {
        for (i, stop) in STOPS.iter().enumerate() {
            assert_eq!(sky_color(60. * i as f32).0, *stop);
        }
        assert_eq!(sky_color(360.).0, STOPS[0]);
        for i in 0..=3600 {
            assert!(
                sky_color(i as f32 * 0.1)
                    .0
                    .iter()
                    .all(|x| (0.0..=1.0).contains(x))
            );
        }
    }
}
