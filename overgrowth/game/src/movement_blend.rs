// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
//! Animation transform composition, shared with pose and network sampling.
use crate::movement::rotation::{matrix_from_quaternion, relative_rotation};
use crate::movement::{BoneTransform, Quaternion, Vec3};
use crate::physics::scalar;

impl Quaternion {
    pub fn slerp(self, mut other: Self, t: f32) -> Self {
        let mut cosine = self.axis.dot(other.axis) + self.w * other.w;
        if cosine < 0.0 {
            cosine = -cosine;
            other.axis = other.axis * -1.0;
            other.w = -other.w;
        }
        let (left, right) = if 1.0 - cosine > 0.01 {
            let omega = scalar::acos(cosine);
            let sine = scalar::sin(omega);
            (
                scalar::sin((1.0 - t) * omega) / sine,
                scalar::sin(t * omega) / sine,
            )
        } else {
            // Near-parallel rotations are linearly interpolated without
            // renormalization, just as in the original Slerp.
            (1.0 - t, t)
        };
        Self {
            axis: self.axis * left + other.axis * right,
            w: left * self.w + right * other.w,
        }
    }
}

impl BoneTransform {
    pub fn from_matrix(m: &[f32; 16]) -> Self {
        Self {
            rotation: relative_rotation(m),
            origin: Vec3(m[12], m[13], m[14]),
        }
    }
    pub fn matrix(self) -> [f32; 16] {
        let mut result = matrix_from_quaternion(self.rotation);
        let Vec3(x, y, z) = self.origin;
        result[12] = x;
        result[13] = y;
        result[14] = z;
        result
    }
    pub fn inverse(self) -> Self {
        // Inversion conjugates only. rotate() accounts for quaternion length
        // separately when transforming the translated origin.
        let rotation = Quaternion {
            axis: self.rotation.axis * -1.,
            w: self.rotation.w,
        };
        Self {
            rotation,
            origin: rotation.rotate(self.origin * -1.),
        }
    }
    pub fn rotated_by(self, q: Quaternion) -> Self {
        Self {
            rotation: q.multiply(self.rotation),
            origin: q.rotate(self.origin),
        }
    }

    pub fn blend(self, other: Self, t: f32) -> Self {
        Self {
            rotation: self.rotation.slerp(other.rotation, t),
            origin: self.origin * (1.0 - t) + other.origin * t,
        }
    }
}
