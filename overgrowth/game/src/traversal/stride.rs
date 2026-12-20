// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// Rust port for Lichenthrope. SPDX-License-Identifier: Apache-2.0
//! Ground movement in UpdateGroundMovementControls, aschar.as.
//! Contacts and takeoff can both change the velocity before this runs.

use crate::movement::Vec3;
use crate::traversal::mix;

#[repr(C)]
pub struct Steering {
    pub target: Vec3,
    pub position: Vec3,
    pub feet_moving: bool,
}

pub(super) fn lich_ground_steer(
    state: &mut Steering,
    normal: &Vec3,
    velocity: &Vec3,
    controlled: bool,
    sliding: bool,
    step: f32,
) {
    let flat = Vec3(normal.0, 0.0, normal.2);
    let slope = flat.dot(flat).sqrt();
    let downhill = flat.normalized();
    let mut target = state.target;
    if slope > 0.9 && controlled && target.dot(downhill) < 0.0 {
        target = target - downhill * target.dot(downhill);
    }
    if slope > 0.6 {
        if controlled && velocity.dot(downhill) > -0.8 {
            target = target - downhill * target.dot(downhill);
            target = target + downhill * slope;
            if !sliding {
                state.feet_moving = true;
            }
        }
        if target.dot(target).sqrt() > 1.0 {
            target = target.normalized();
        }
    }
    if sliding {
        state.position = state.position + downhill * step * 2.0;
    }
    state.target = target;
}

#[repr(C)]
pub struct Stride {
    pub(super) max_speed: f32,
    pub(super) limit: f32,
    pub(super) slope_cost: f32,
    pub(super) acceleration: f32,
    pub(super) phase: f32,
    pub(super) crouch_multiplier: f32,
    pub(super) duck: f32,
    pub(super) plant: f32,
    pub(super) step: f32,
    pub(super) controlled: bool,
    pub(super) wolf: bool,
    pub(super) cat: bool,
}

/// The limit drives subsequent friction. It is not a hard velocity cap.
pub(super) fn lich_ground_stride(velocity: &mut Vec3, tangent: &Vec3, input: &Stride) -> f32 {
    let cost = if input.controlled {
        1.0 - input.slope_cost
    } else {
        mix(1.0, 1.0 - input.slope_cost, 0.7)
    };
    let current = velocity.dot(*velocity).sqrt();
    let mut limit = (current * 0.98)
        .max(input.max_speed * cost)
        .min(input.limit);
    let mut acceleration = 1.0;
    if input.wolf {
        limit *= 1.5;
        acceleration *= 0.8;
    }

    let mut speed = input.acceleration * input.phase;
    let crouch = if input.cat {
        input.duck * 0.5
    } else {
        input.duck
    };
    speed = mix(speed, speed * input.crouch_multiplier, crouch);
    if input.plant > 0.0 {
        speed *= mix(1.0, mix(0.6, 0.9, input.duck), input.plant);
    }
    *velocity = *velocity + *tangent * input.step * speed * acceleration;
    limit
}

#[cfg(test)]
mod tests {
    use super::*;

    const Z: Vec3 = Vec3(0.0, 0.0, 1.0);

    fn inputs() -> Stride {
        Stride {
            max_speed: 8.0,
            limit: 10.0,
            slope_cost: 0.0,
            acceleration: 35.0,
            phase: 1.0,
            crouch_multiplier: 0.4,
            duck: 0.0,
            plant: 0.0,
            step: 1.0 / 120.0,
            controlled: true,
            wolf: false,
            cat: false,
        }
    }

    #[test]
    fn steep_ground_pushes_downhill_unless_running_against_it() {
        let mut steering = Steering {
            target: Z * -1.0,
            position: Vec3::ZERO,
            feet_moving: false,
        };
        let normal = Vec3(0.0, 0.6, 0.8);
        lich_ground_steer(&mut steering, &normal, &(Z * -2.0), true, false, 0.25);
        assert_eq!(steering.target, Z * -1.0);
        lich_ground_steer(&mut steering, &normal, &Vec3::ZERO, true, false, 0.25);
        assert_eq!(steering.target, Z * 0.8);
        assert!(steering.feet_moving);
        steering.feet_moving = false;
        lich_ground_steer(&mut steering, &normal, &Vec3::ZERO, true, true, 0.25);
        assert_eq!(steering.position, Z * 0.5);
        assert!(!steering.feet_moving);
    }

    #[test]
    fn bots_and_players_pay_different_costs_on_inclines() {
        let mut input = inputs();
        input.slope_cost = 0.5;
        let mut v = Vec3::ZERO;
        assert_eq!(lich_ground_stride(&mut v, &Z, &input), 4.0);
        input.controlled = false;
        assert_eq!(lich_ground_stride(&mut v, &Z, &input), 5.2);
        v = Z * 12.0;
        assert_eq!(lich_ground_stride(&mut v, &Vec3::ZERO, &input), 10.0);
        assert_eq!(v, Z * 12.0);
    }

    #[test]
    fn species_and_vegetation_modify_acceleration_separately() {
        let mut input = inputs();
        input.duck = 1.0;
        input.plant = 1.0;
        let mut v = Vec3::ZERO;
        lich_ground_stride(&mut v, &Z, &input);
        assert!((v.2 - 35.0 * 0.4 * 0.9 / 120.0).abs() < 1e-6);
        input.cat = true;
        let mut cat = Vec3::ZERO;
        lich_ground_stride(&mut cat, &Z, &input);
        assert!((cat.2 - 35.0 * 0.7 * 0.9 / 120.0).abs() < 1e-6);
        input.cat = false;
        input.wolf = true;
        let mut wolf = Vec3::ZERO;
        assert_eq!(lich_ground_stride(&mut wolf, &Z, &input), 12.0);
        assert!((wolf.2 - v.2 * 0.8).abs() < 1e-6);
    }
}
