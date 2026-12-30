// Copyright 2022 Wolfire Games LLC
// Modified by Overgrowth Online (crxhvrd). Rust port for Lichenthrope.
// SPDX-License-Identifier: Apache-2.0
//
// Ported from Source/Objects/movementobject.cpp, Graphics/bonetransform.cpp
// and Math/{vec3math,quaternions,mat4}.cpp. Keep the engine's operation order
// here, including its handling of a zero-length direction. All references
// borrow engine values only for the duration of one synchronous call.

#[cfg(lich_client)]
use crate::precision;
#[cfg(not(lich_client))]
#[rustfmt::skip]
#[path = "../tests/support/native_math.rs"]
mod precision;

use std::ops::{Add, Div, Mul, Sub};

#[path = "movement/affine.rs"]
pub mod affine;
#[path = "movement/composition.rs"]
mod composition;
#[path = "movement/rotation.rs"]
pub mod rotation;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct Vec3(pub f32, pub f32, pub f32);

impl Add for Vec3 {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self(self.0 + other.0, self.1 + other.1, self.2 + other.2)
    }
}

impl Sub for Vec3 {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self(self.0 - other.0, self.1 - other.1, self.2 - other.2)
    }
}

impl Mul<f32> for Vec3 {
    type Output = Self;
    fn mul(self, scale: f32) -> Self {
        Self(self.0 * scale, self.1 * scale, self.2 * scale)
    }
}

impl Div<f32> for Vec3 {
    type Output = Self;
    fn div(self, scale: f32) -> Self {
        Self(self.0 / scale, self.1 / scale, self.2 / scale)
    }
}

impl Vec3 {
    pub const ZERO: Self = Self(0.0, 0.0, 0.0);
    pub const UP: Self = Self(0.0, 1.0, 0.0);

    pub fn dot(self, b: Self) -> f32 {
        self.0 * b.0 + self.1 * b.1 + self.2 * b.2
    }

    pub fn cross(self, b: Self) -> Self {
        Self(
            self.1 * b.2 - self.2 * b.1,
            self.2 * b.0 - self.0 * b.2,
            self.0 * b.1 - self.1 * b.0,
        )
    }

    pub fn normalized(self) -> Self {
        let squared = self.dot(self);
        if squared == 0.0 {
            Self::ZERO
        } else {
            self / squared.sqrt()
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct Quaternion {
    pub axis: Vec3,
    pub w: f32,
}

impl Quaternion {
    pub fn rotate(self, point: Vec3) -> Vec3 {
        // QuaternionMultiplyVector computes q * (point * inverse(q)). The
        // input animation and bind transforms need not be unit quaternions.
        let v = self.axis;
        let inv_len = 1.0 / (v.dot(v) + self.w * self.w);
        let inv = v * -inv_len;
        let Vec3(x, y, z) = point;
        let w = self.w * inv_len;
        let a = x * w + y * inv.2 - z * inv.1;
        let b = y * w + z * inv.0 - x * inv.2;
        let c = z * w + x * inv.1 - y * inv.0;
        let d = -point.dot(inv);
        Vec3(
            v.0 * d + a * self.w + v.1 * c - v.2 * b,
            v.1 * d + b * self.w + v.2 * a - v.0 * c,
            v.2 * d + c * self.w + v.0 * b - v.1 * a,
        )
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
pub struct BoneTransform {
    pub rotation: Quaternion,
    pub origin: Vec3,
}

impl BoneTransform {
    pub fn point(self, point: Vec3) -> Vec3 {
        self.rotation.rotate(point) + self.origin
    }
}

#[repr(C)]
pub struct ControlTick {
    pub counter: i32,
    pub clock_step: f32,
    pub advance_camera: bool,
    pub run_script: bool,
    pub advance_clock: bool,
}

/// UpdateBeforePose. Called after the message queue, shop pause and sounds.
/// The caller adds the *current* period to counter after invoking the script.
/// A script is allowed to change its period or switch scripts mid-update.
pub fn control_tick(
    local_controller: bool,
    proxy: bool,
    split_screen: bool,
    controller: i32,
    counter: i32,
    period: i32,
    timestep: f32,
) -> ControlTick {
    let counter = counter.wrapping_sub(1);
    let due = counter <= 0;
    ControlTick {
        counter,
        clock_step: timestep * period as f32,
        // The viewport stays with its local seat across a simulation handoff.
        advance_camera: local_controller && (split_screen || controller == 0),
        run_script: due && !proxy,
        advance_clock: due && proxy,
    }
}

/// For a ragdoll, position and velocity already come from the physics rig.
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_movement_before_pose(
    position: &mut Vec3,
    velocity: &Vec3,
    animated: bool,
    timestep: f32,
    leg_radius: f32,
    floor_height: f32,
    ground: &mut Vec3,
) {
    if animated {
        *position = *position + *velocity * timestep;
    }
    *ground = *position - Vec3(0.0, leg_radius + floor_height, 0.0);
}

type Matrix = [f32; 16];

/// Apply animation root motion. The engine uses column-major matrices and
/// a fast affine path for transformations with bottom row (0, 0, 0, 1).
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_movement_after_pose(
    position: &mut Vec3,
    center_offset: &Vec3,
    yaw: f32,
    current: &Matrix,
    out: &mut Matrix,
) -> bool {
    *position = *position + *center_offset;
    if yaw == 0.0 {
        return false;
    }
    let (s, c) = precision::sin_cos(yaw);
    let affine = current[3] == 0.0 && current[7] == 0.0 && current[11] == 0.0 && current[15] == 1.0;
    for col in 0..4 {
        let i = col * 4;
        let (x, y, z, w) = (current[i], current[i + 1], current[i + 2], current[i + 3]);
        let mut v = Vec3(
            c * x + 0.0 * y + s * z,
            0.0 * x + y + 0.0 * z,
            -s * x + 0.0 * y + c * z,
        );
        if !affine {
            v = v + Vec3::ZERO * w;
        } else if col == 3 {
            v = v + Vec3::ZERO;
        }
        out[i] = v.0;
        out[i + 1] = v.1;
        out[i + 2] = v.2;
        out[i + 3] = if affine { (col == 3) as u8 as f32 } else { w };
    }
    true
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_movement_rotation(facing: &Vec3, rotation: &mut Matrix) -> bool {
    if facing.dot(*facing) < 0.00001 {
        return false;
    }
    let front = facing.normalized();
    let right = Vec3::UP.cross(*facing).normalized();
    let up = front.cross(right).normalized();
    *rotation = [
        right.0, right.1, right.2, 0.0, up.0, up.1, up.2, 0.0, front.0, front.1, front.2, 0.0, 0.0,
        0.0, 0.0, 1.0,
    ];
    true
}

// Multiplication of the engine's transform by (0,0,1,w). GetFacing uses
// a point (w=1), whereas editor placement uses a direction (w=0).
fn forward(m: &Matrix, w: f32) -> Vec3 {
    let row = |i: usize| m[i] * 0.0 + m[i + 4] * 0.0 + m[i + 8] + m[i + 12] * w;
    Vec3(row(0), row(1), row(2))
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_movement_facing(rotation: &Matrix, facing: &mut Vec3) {
    *facing = forward(rotation, 1.0);
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_movement_editor_facing(transform: &Matrix, facing: &mut Vec3) {
    let Vec3(x, _, z) = forward(transform, 0.0);
    *facing = Vec3(x, 0.0, z).normalized();
    if facing.dot(*facing) == 0.0 {
        *facing = Vec3(1.0, 0.0, 0.0);
    }
}

/// One of six contributions to CGetCenterOfMassEstimateImpl, in accumulation
/// order (left and right legs, left and right arms, torso, head).
#[derive(Clone, Copy)]
#[repr(C)]
pub struct MassSegment {
    base: BoneTransform,
    tip: BoneTransform,
    base_point: Vec3,
    tip_point: Vec3,
    mass: f32,
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_movement_center_of_mass(parts: &[MassSegment; 6], center: &mut Vec3) {
    let mut weighted = Vec3::ZERO;
    let mut body_mass = 0.0;
    for part in parts {
        let start = part.base.point(part.base_point);
        let end = part.tip.point(part.tip_point);
        weighted = weighted + (start + end) * 0.5 * part.mass;
        body_mass += part.mass;
    }
    *center = weighted / body_mass;
}

#[repr(C)]
pub struct HipInput {
    hip: BoneTransform,
    feet: [BoneTransform; 2],
    hip_points: [Vec3; 2],
    foot_points: [Vec3; 2],
    root: Vec3,
    velocity: Vec3,
    lengths: [f32; 2],
    old_offset: Vec3,
}

fn midpoint(points: [Vec3; 2]) -> Vec3 {
    (points[0] + points[1]) * 0.5
}

/// DoHipIKImpl. Constrain both legs twice, then rotate around the torso
/// root. Keep the initial horizontal midpoint, even on uneven ground.
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_movement_hip_ik(
    input: &HipInput,
    frames: i32,
    offset: &mut Vec3,
    rotation: &mut Quaternion,
) {
    let feet = [
        input.feet[0].point(input.foot_points[0]),
        input.feet[1].point(input.foot_points[1]),
    ];
    let original = input.hip_points.map(|p| input.hip.point(p));
    let mut hips = original;
    let center = midpoint(original);
    let span = original[1] - original[0];
    for _ in 0..2 {
        let delta = hips[0] - hips[1];
        let width = delta.dot(delta).sqrt();
        for j in 0..2 {
            hips[j] = feet[j] + (hips[j] - feet[j]).normalized() * input.lengths[j];
        }
        let mid = Vec3(center.0, midpoint(hips).1, center.2);
        let dir = (hips[1] - hips[0] + span * 3.0).normalized();
        hips = [mid + dir * width * -0.5, mid + dir * width * 0.5];
    }

    let old_dir = span.normalized();
    let new_dir = (hips[1] - hips[0]).normalized();
    let axis = old_dir.cross(new_dir).normalized();
    let right = old_dir.cross(axis);
    let angle = precision::atan2f(-new_dir.dot(right), new_dir.dot(old_dir));
    let Vec3(x, _, z) = input.velocity;
    let flat_speed = (x * x + z * z).sqrt();
    let limit = 0.0_f32.max(0.2 - flat_speed * 0.2);
    let clamped = (-limit).max(limit.min(angle));
    let (s, w) = precision::sin_cos(clamped / 2.0);
    *rotation = Quaternion { axis: axis * s, w };

    let pivot = center - input.hip.point(input.root);
    let target = midpoint(hips) - center + pivot - rotation.rotate(pivot);
    let old = if input.old_offset == Vec3::ZERO {
        target
    } else {
        input.old_offset
    };
    // C++ pow(float, int) and mix(T,T,double) both promote to double. Each
    // weight converts to float separately in vec3::operator*.
    let inertia = precision::pow(f64::from(0.95_f32), f64::from(frames));
    *offset = target * (1.0 - inertia) as f32 + old * inertia as f32;
}

#[cfg(test)]
mod tests {
    use super::*;

    const IDENTITY: Quaternion = Quaternion {
        axis: Vec3::ZERO,
        w: 1.0,
    };
    const BIND: BoneTransform = BoneTransform {
        rotation: IDENTITY,
        origin: Vec3::ZERO,
    };

    #[test]
    fn controller_and_remote_clock_are_independent() {
        let proxy = control_tick(false, true, true, 2, 1, 4, 0.125);
        assert!(proxy.advance_clock && !proxy.run_script && !proxy.advance_camera);
        let held = control_tick(true, true, true, 2, 1, 4, 0.125);
        assert!(held.advance_camera && held.advance_clock && !held.run_script);
        let borrowed = control_tick(false, false, true, 4, 1, 1, 0.125);
        assert!(!borrowed.advance_camera && borrowed.run_script);
        assert_eq!(proxy.clock_step, 0.5);
        let waiting = control_tick(true, false, true, 2, 2, 4, 0.125);
        assert!(waiting.advance_camera && !waiting.run_script && !waiting.advance_clock);
        assert_eq!(waiting.counter, 1);
        let local = control_tick(true, false, false, 2, -2, 4, 0.125);
        assert!(local.run_script && !local.advance_clock && !local.advance_camera);
        assert_eq!(local.counter, -3);
        assert!(control_tick(true, false, false, 0, 1, 1, 1.0).advance_camera);
    }

    #[test]
    fn ragdoll_position_is_already_integrated() {
        let mut position = Vec3(0.0, 2.0, 1.0);
        let velocity = Vec3(4.0, -2.0, 0.0);
        let mut ground = Vec3::ZERO;
        lich_movement_before_pose(
            &mut position,
            &velocity,
            false,
            0.25,
            0.5,
            0.125,
            &mut ground,
        );
        assert_eq!(ground, Vec3(0.0, 1.375, 1.0));
        lich_movement_before_pose(
            &mut position,
            &velocity,
            true,
            0.25,
            0.5,
            0.125,
            &mut ground,
        );
        assert_eq!(position, Vec3(1.0, 1.5, 1.0));
        assert_eq!(ground, Vec3(1.0, 0.875, 1.0));
    }

    #[test]
    fn editor_projection_preserves_the_vertical_fallback() {
        let mut m = [2.0; 16];
        assert!(!lich_movement_rotation(&Vec3(0.001, 0.0, 0.0), &mut m));
        assert_eq!(m, [2.0; 16]);
        assert!(lich_movement_rotation(&Vec3::UP, &mut m));
        let mut dir = Vec3::ZERO;
        lich_movement_facing(&m, &mut dir);
        assert_eq!(dir, Vec3::UP);
        lich_movement_editor_facing(&m, &mut dir);
        assert_eq!(dir, Vec3(1.0, 0.0, 0.0));
    }

    #[test]
    fn center_offset_applies_even_without_root_yaw() {
        let mut m = [0.0; 16];
        lich_movement_rotation(&Vec3(0.0, 0.0, 1.0), &mut m);
        let mut next = [0.0; 16];
        let mut p = Vec3::ZERO;
        assert!(!lich_movement_after_pose(
            &mut p,
            &Vec3::UP,
            0.0,
            &m,
            &mut next
        ));
        assert_eq!(p, Vec3::UP);
        assert!(lich_movement_after_pose(
            &mut p,
            &Vec3::UP,
            std::f32::consts::FRAC_PI_2,
            &m,
            &mut next
        ));
        assert_eq!(p, Vec3(0.0, 2.0, 0.0));
        assert_eq!(next[8], 1.0);
        assert_eq!(next[2], -1.0);
    }

    #[test]
    fn center_of_mass_uses_transformed_endpoints_and_weights() {
        let mut parts = [MassSegment {
            base: BIND,
            tip: BIND,
            base_point: Vec3::ZERO,
            tip_point: Vec3::ZERO,
            mass: 0.0,
        }; 6];
        parts[0].mass = 1.0;
        parts[0].base.origin = Vec3(0.0, 8.0, 0.0);
        parts[5].mass = 3.0;
        parts[5].tip.rotation = Quaternion {
            axis: Vec3(0.0, 2.0, 0.0),
            w: 0.0,
        };
        parts[5].tip_point = Vec3(4.0, 0.0, 0.0);
        let mut center = Vec3::ZERO;
        lich_movement_center_of_mass(&parts, &mut center);
        assert_eq!(center, Vec3(-1.5, 1.0, 0.0));
    }

    #[test]
    fn uneven_ground_matches_original_hip_solver() {
        // Recorded from the fork's DoHipIKImpl using its own math functions.
        let mut input = HipInput {
            hip: BIND,
            feet: [BIND; 2],
            hip_points: [Vec3(-0.2, 1.0, 0.0), Vec3(0.2, 1.0, 0.0)],
            foot_points: [Vec3(-0.2, 0.0, 0.0), Vec3(0.2, 0.4, 0.0)],
            root: Vec3(0.0, 0.8, 0.0),
            velocity: Vec3::ZERO,
            lengths: [1.0; 2],
            old_offset: Vec3::ZERO,
        };
        let mut offset = Vec3::ZERO;
        let mut rotation = IDENTITY;
        lich_movement_hip_ik(&input, 3, &mut offset, &mut rotation);
        assert_eq!(offset.0.to_bits(), 0x3d22bffa);
        assert_eq!(offset.1.to_bits(), 0x3e50dce6);
        assert_eq!(rotation.axis.2.to_bits(), 0x3dcc7577);
        assert_eq!(rotation.w.to_bits(), 0x3f7eb898);

        input.old_offset = Vec3(-0.03, 0.1, 0.03);
        lich_movement_hip_ik(&input, 3, &mut offset, &mut rotation);
        assert_eq!(offset.0.to_bits(), 0xbca448b7);
        assert_eq!(offset.1.to_bits(), 0x3deb2b26);
        input.velocity = Vec3(2.0, 0.0, 0.0);
        lich_movement_hip_ik(&input, 3, &mut offset, &mut rotation);
        assert_eq!(rotation, IDENTITY);
        assert_eq!(offset.1.to_bits(), 0x3dea010a);
    }
}
