// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
//! Source/Math/quaternions.cpp. The engine exposes two different multiplication
//! algorithms, two normalizations and two Euler construction paths. Keep the
//! rounding points and the non-unit inputs used by legacy clips and scripts.
use crate::movement::rotation::{matrix_from_quaternion, normalize, relative_rotation};
use crate::movement::{BoneTransform, Quaternion, Vec3};
use crate::physics::scalar::{acos, asin, atan2, cos, sin};
use std::f32::consts::{FRAC_PI_2, PI};

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_q_dot(a: &Quaternion, b: &Quaternion) -> f32 {
    a.axis.dot(b.axis) + a.w * b.w
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_q_equal(a: &Quaternion, b: &Quaternion) -> bool {
    a == b
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_q_sum(a: &Quaternion, b: &Quaternion) -> Quaternion {
    Quaternion {
        axis: a.axis + b.axis,
        w: a.w + b.w,
    }
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_q_scale(q: &Quaternion, t: f32) -> Quaternion {
    Quaternion {
        axis: q.axis * t,
        w: q.w * t,
    }
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_q_normalize(q: &Quaternion, squared: bool) -> Quaternion {
    if !squared {
        return normalize(*q);
    }
    // QNormalize divides by the squared norm, unlike QuaternionNormalize.
    let norm = lich_q_dot(q, q);
    Quaternion {
        axis: q.axis / norm,
        w: q.w / norm,
    }
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_q_inverse(q: &Quaternion, unit: bool) -> Quaternion {
    if unit {
        let Vec3(x, y, z) = q.axis;
        Quaternion {
            axis: Vec3(-x, -y, -z),
            w: q.w,
        }
    } else {
        let scale = 1. / lich_q_dot(q, q);
        Quaternion {
            axis: q.axis * (-scale),
            w: q.w * scale,
        }
    }
}

// QuaternionMultiply uses the direct Hamilton product. The multiplication
// operator instead takes the eight-product path in blend.rs.
fn direct(a: Quaternion, b: Quaternion) -> Quaternion {
    let (Vec3(x, y, z), w) = (a.axis, a.w);
    let (Vec3(i, j, k), r) = (b.axis, b.w);
    Quaternion {
        axis: Vec3(
            x * r + i * w + y * k - z * j,
            y * r + j * w + z * i - x * k,
            z * r + k * w + x * j - y * i,
        ),
        w: w * r - a.axis.dot(b.axis),
    }
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_q_product(a: &Quaternion, b: &Quaternion, operator: bool) -> Quaternion {
    if operator {
        a.multiply(*b)
    } else {
        direct(*a, *b)
    }
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_q_vector_product(p: &Vec3, q: &Quaternion) -> Quaternion {
    let Vec3(x, y, z) = *p;
    let Vec3(i, j, k) = q.axis;
    Quaternion {
        axis: Vec3(
            x * q.w + y * k - z * j,
            y * q.w + z * i - x * k,
            z * q.w + x * j - y * i,
        ),
        w: -p.dot(q.axis),
    }
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_q_rotate_point(q: &Quaternion, p: &Vec3) -> Vec3 {
    q.rotate(*p)
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_q_rotate_cached(
    q: &Quaternion,
    inverse: &Quaternion,
    p: &Vec3,
) -> Quaternion {
    direct(*q, lich_q_vector_product(p, inverse))
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_q_direction(q: &Quaternion) -> Vec3 {
    // Quat2Vector discarded QNormalize's return value.
    let (Vec3(x, y, z), w) = (q.axis, q.w);
    Vec3(
        2. * (x * z - w * y),
        2. * (y * z + w * x),
        1. - 2. * (x * x + y * y),
    )
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_q_axis(axis: &Vec3, angle: f32, normalize: bool) -> Quaternion {
    let axis = if normalize { axis.normalized() } else { *axis };
    Quaternion {
        axis: axis * sin(angle * 0.5),
        w: cos(angle * 0.5),
    }
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_q_rotate(q: &Quaternion, axis: &Vec3, angle: f32) -> Quaternion {
    direct(*q, lich_q_axis(axis, angle, true))
}

// POD xyzw return layout doubles as axis.xyz, angle.
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_q_to_axis(q: &Quaternion, unit: bool) -> Quaternion {
    if unit {
        // Quat_2_AA assumes a unit input but special-cases the identity.
        if q.w >= 1. {
            return Quaternion {
                axis: Vec3(1., 0., 0.),
                w: 0.,
            };
        }
        let angle = acos(q.w) * 2.;
        Quaternion {
            axis: q.axis / sin(angle / 2.),
            w: angle,
        }
    } else {
        let q = normalize(*q);
        let mut scale = (1. - q.w * q.w).sqrt();
        if scale.abs() < 0.0005 {
            scale = 1.;
        }
        Quaternion {
            axis: q.axis / scale,
            w: acos(q.w) * 2.,
        }
    }
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_q_euler(angles: &Vec3, degrees: bool, constructor: bool) -> Quaternion {
    let radians = if degrees {
        *angles * PI / 180.
    } else {
        *angles
    };
    let Vec3(x, y, z) = radians * 0.5;
    let (cr, cp, cy) = (cos(x), cos(y), cos(z));
    let (sr, sp, sy) = (sin(x), sin(y), sin(z));
    // The class constructor factors two products before applying roll.
    let (x, w) = if constructor {
        let (cpcy, spsy) = (cp * cy, sp * sy);
        (sr * cpcy - cr * spsy, cr * cpcy + sr * spsy)
    } else {
        (sr * cp * cy - cr * sp * sy, cr * cp * cy + sr * sp * sy)
    };
    Quaternion {
        axis: Vec3(x, cr * sp * cy + sr * cp * sy, cr * cp * sy - sr * sp * cy),
        w,
    }
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_q_to_euler(q: &Quaternion) -> Vec3 {
    let (Vec3(x, y, z), w) = (q.axis, q.w);
    let pitch = 2. * (w * y - z * x);
    Vec3(
        atan2(2. * (w * x + y * z), 1. - 2. * (x * x + y * y)),
        if pitch.abs() >= 1. {
            FRAC_PI_2.copysign(pitch)
        } else {
            asin(pitch)
        },
        atan2(2. * (w * z + x * y), 1. - 2. * (y * y + z * z)),
    )
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_q_slerp(a: Option<&Quaternion>, b: &Quaternion, t: f32) -> Quaternion {
    a.copied()
        .unwrap_or(BoneTransform::IDENTITY.rotation)
        .slerp(*b, t)
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_q_from_matrix(m: &[f32; 16]) -> Quaternion {
    relative_rotation(m)
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_q_to_mat4(q: &Quaternion, out: &mut [f32; 16]) {
    *out = matrix_from_quaternion(*q);
}
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_q_to_mat3(q: &Quaternion, out: &mut [f32; 9]) {
    let m = matrix_from_quaternion(*q);
    *out = std::array::from_fn(|i| m[i / 3 * 4 + i % 3]);
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: Quaternion = BoneTransform::IDENTITY.rotation;
    const RIGHT: Vec3 = Vec3(1., 0., 0.);
    const FORWARD: Vec3 = Vec3(0., 0., 1.);

    #[test]
    fn squared_normalization_and_true_inverse_are_distinct() {
        let twice = Quaternion {
            axis: Vec3::UP * 2.,
            w: 0.,
        };
        assert_eq!(lich_q_normalize(&twice, true).axis, Vec3::UP * 0.5);
        assert_eq!(lich_q_normalize(&twice, false).axis, Vec3::UP);
        assert_eq!(lich_q_inverse(&twice, true).axis, Vec3::UP * -2.);
        assert_eq!(lich_q_inverse(&twice, false).axis, Vec3::UP * -0.5);
        assert_eq!(lich_q_direction(&twice), FORWARD * -7.);
        assert_eq!(lich_q_rotate_point(&twice, &FORWARD), FORWARD * -1.);
    }

    #[test]
    fn cached_inverse_path_uses_the_supplied_value() {
        let q = Quaternion {
            axis: Vec3::UP,
            w: 0.,
        };
        let inverse = lich_q_inverse(&q, false);
        let v = Vec3(4., -5., 7.);
        assert_eq!(
            lich_q_rotate_cached(&q, &inverse, &v).axis,
            Vec3(-4., -5., -7.)
        );
        let intermediate = lich_q_rotate_cached(&q, &ID, &v);
        assert_eq!(intermediate.axis, Vec3(7., 0., -4.));
        assert_eq!(intermediate.w, 5.);
    }

    #[test]
    fn constructor_keeps_axis_length_but_axis_angle_helper_normalizes() {
        let axis = Vec3::UP * 4.;
        let q = lich_q_axis(&axis, FRAC_PI_2, true);
        let packed = lich_q_axis(&axis, FRAC_PI_2, false);
        assert_eq!(q.axis * 4., packed.axis);
        let direction = lich_q_rotate_point(&q, &FORWARD);
        assert!((direction.0 - 1.).abs() < 0.000001);
        assert_eq!(lich_q_to_axis(&ID, true).axis, RIGHT);
        assert_eq!(lich_q_to_axis(&ID, false).axis, Vec3::ZERO);
    }

    #[test]
    fn euler_poles_have_finite_pitch_and_the_matrix_columns_match() {
        let positive = Quaternion {
            axis: Vec3::UP,
            w: 1.,
        };
        let negative = Quaternion {
            axis: Vec3::UP,
            w: -1.,
        };
        assert_eq!(lich_q_to_euler(&positive).1, FRAC_PI_2);
        assert_eq!(lich_q_to_euler(&negative).1, -FRAC_PI_2);
        let q = lich_q_euler(&Vec3(0., 90., 0.), true, true);
        assert_eq!(q, lich_q_euler(&Vec3(0., FRAC_PI_2, 0.), false, false));
        let (mut full, mut small) = ([0.; 16], [0.; 9]);
        lich_q_to_mat4(&q, &mut full);
        lich_q_to_mat3(&q, &mut small);
        for j in 0..3 {
            assert_eq!(&full[j * 4..j * 4 + 3], &small[j * 3..j * 3 + 3]);
        }
        let round_trip = lich_q_from_matrix(&full);
        assert!((lich_q_dot(&q, &round_trip) - 1.).abs() < 0.000001);
    }

    #[test]
    fn near_parallel_and_antipodal_blends_keep_the_source_hemisphere() {
        let opposite = lich_q_scale(&ID, -1.);
        assert_eq!(lich_q_slerp(None, &opposite, 0.5), ID);
        let almost = Quaternion {
            axis: RIGHT * 0.01,
            w: 1.,
        };
        assert_eq!(
            lich_q_slerp(None, &almost, 0.5),
            Quaternion {
                axis: RIGHT * 0.005,
                w: 1.
            }
        );
        let turn = Quaternion {
            axis: Vec3::UP,
            w: 0.,
        };
        let half = lich_q_slerp(None, &turn, 0.5);
        assert!((half.w - std::f32::consts::FRAC_1_SQRT_2).abs() < 0.000001);
        assert_eq!(half.axis.1, half.w);
    }
}
