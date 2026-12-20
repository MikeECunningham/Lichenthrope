// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
//! Rotation and hierarchy composition. These are also needed by the raw
//! movement and network codecs, without animation playback or interpolation.
use super::{BoneTransform, Quaternion, Vec3};
impl Quaternion {
    // Quat_Mult uses this eight-product form. Replacing it with a direct
    // Hamilton product changes rounding when sampling parent-relative bones.
    pub fn multiply(self, rhs: Self) -> Self {
        let Vec3(x, y, z) = self.axis;
        let Vec3(i, j, k) = rhs.axis;
        let (w, r) = (self.w, rhs.w);
        let a = (w + x) * (r + i);
        let b = (z - y) * (j - k);
        let c = (w - x) * (j + k);
        let d = (y + z) * (r - i);
        let e = (x + z) * (i + j);
        let f = (x - z) * (i - j);
        let g = (w + y) * (r - k);
        let h = (w - y) * (r + k);
        Self {
            axis: Vec3(
                a - (e + f + g + h) / 2.0,
                c + (e - f + g - h) / 2.0,
                d + (e - f - g + h) / 2.0,
            ),
            w: b + (-e - f + g + h) / 2.0,
        }
    }
}
impl BoneTransform {
    pub const IDENTITY: Self = Self {
        rotation: Quaternion {
            axis: Vec3::ZERO,
            w: 1.0,
        },
        origin: Vec3::ZERO,
    };

    pub fn compose(self, child: Self) -> Self {
        Self {
            rotation: self.rotation.multiply(child.rotation),
            origin: self.point(child.origin),
        }
    }
}
