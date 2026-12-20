// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// Rust port for Lichenthrope. SPDX-License-Identifier: Apache-2.0
//! Movement equations from aschar.as, aircontrols.as and fliproll.as.
//! Script owns the current actor, inputs, contact events and animation callbacks.
//! The functions below update that one actor at the original points in the tick.
//! Keep the order of float operations, in particular when AI batches frames.

mod flight;
pub(crate) mod script;
mod stride;
#[doc(hidden)]
pub use flight::CHECKS;

use crate::movement::Vec3;
use crate::physics::scalar;
use std::f32::consts::E;

const FORWARD: Vec3 = Vec3(0.0, 0.0, 1.0);

/// Blend weights in the order used by enginemath.h.
pub(crate) fn mix(x: f32, y: f32, alpha: f32) -> f32 {
    x * (1.0 - alpha) + y * alpha
}

/// aschar.as samples the target at the end of anticipation. A neutral
/// target launches vertically even if the runner was moving a tick ago.
fn lich_takeoff(input: &Vec3, velocity: &Vec3, max_speed: f32, out: &mut Vec3) {
    let gain = if max_speed > 0.0 {
        (velocity.dot(*velocity).sqrt() / max_speed + 0.2).min(1.0)
    } else {
        0.0
    };
    *out = *input * gain;
}

fn jump_velocity(target: Vec3, normal: Vec3, speed: f32, lift: f32) -> Vec3 {
    let mut velocity = target * speed;
    velocity.1 = lift;
    // A launch directed into a steep incline follows the slope. Use
    // the unprojected speed, even for diagonal or analog movement.
    if velocity.normalized().dot(normal) < 0.3 {
        let direction = if target.dot(target) == 0.0 {
            FORWARD
        } else {
            target
        };
        let mut right = normal.cross(direction);
        right.1 = 0.0;
        let right = right.normalized();
        let front = right.cross(normal).normalized();
        let up = front.cross(right).normalized();
        velocity = right * 0.0 + up * lift + front * (target.dot(target).sqrt() * speed);
    }
    if velocity.1 > lift {
        velocity.1 = lift;
    }
    velocity
}

fn ground_space(world: Vec3, normal: Vec3, controlled: bool) -> Vec3 {
    let right = normal.cross(FORWARD).normalized();
    let front = right.cross(normal).normalized();
    let mut ground = right * world.0 + front * world.2 + normal * world.1;
    if !controlled {
        // Navigation asks for a horizontal heading. Keep it through slopes.
        let flat = world.normalized() * (ground.0 * ground.0 + ground.2 * ground.2).sqrt();
        ground.0 = flat.0;
        ground.2 = flat.2;
    }
    ground
}

#[repr(C)]
#[derive(Debug, PartialEq)]
pub struct JumpThrust {
    vertical: f32,
    fuel: f32,
    down: f32,
}

/// Releasing jump consumes the remaining boost permanently. Both impulses
/// get their whole final step, even when that leaves a negative fuel balance.
/// There is deliberately no planar velocity input to this calculation.
fn lich_jump_thrust(
    vertical: f32,
    fuel: f32,
    down: f32,
    held: bool,
    burn: f32,
    step: f32,
) -> JumpThrust {
    let amount = burn * step;
    let mut result = JumpThrust {
        vertical,
        fuel,
        down,
    };
    if held {
        if fuel > 0.0 && vertical > 0.0 {
            result.fuel -= amount;
            result.vertical += amount;
        }
    } else {
        result.fuel = 0.0;
        if down > 0.0 {
            result.down -= amount;
            result.vertical -= amount;
        }
    }
    result
}

// The C++ adapter copies inputs before writing any script output. Even when
// script arguments alias each other there is no overlapping Rust borrow.

fn lich_add_acceleration(velocity: &mut Vec3, direction: &Vec3, first: f32, second: f32) {
    *velocity = *velocity + *direction * first * second;
}

/// Ground friction uses one base timestep for the exponential, then raises
/// that multiplier to the number of physics frames being advanced.
pub(super) extern "C" fn lich_ground_friction(
    velocity: &mut Vec3,
    moving: bool,
    speed: f32,
    limit: f32,
    accel: f32,
    timestep: f32,
    frames: i32,
) -> f32 {
    let mut speed = speed;
    let coefficient = if moving {
        if speed == 0.0 {
            speed = limit;
        }
        let exponent = -(accel * timestep) / speed.max(0.001);
        scalar::pow(E, exponent)
    } else {
        0.95
    };
    *velocity = *velocity * scalar::pow(coefficient, frames as f32);
    speed
}

pub(super) extern "C" fn lich_flip_start(angle: f32) -> f32 {
    let phase = angle - angle.floor();
    if phase > 0.5 { phase - 1.0 } else { phase }
}

#[repr(C)]
#[derive(Debug, PartialEq)]
pub struct Phase {
    progress: f32,
    active: bool,
    flipped: bool,
}

fn lich_flip_progress(
    progress: f32,
    active: bool,
    flipped: bool,
    roll: bool,
    speed: f32,
    step: f32,
) -> Phase {
    let progress = if active || roll {
        progress + speed * step
    } else {
        progress
    };
    Phase {
        progress,
        active: active && progress <= 1.0,
        flipped: flipped || (active && !roll && progress > 0.5),
    }
}

#[repr(C)]
#[derive(Debug, PartialEq)]
pub struct Pair(pub(crate) f32, pub(crate) f32);

fn lich_flip_tuck(velocity: f32, progress: f32, active: bool, tuck: f32, inertia: f32) -> Pair {
    let mut target = velocity.clamp(0.0, 1.0);
    if active {
        // Exact angle constant authored in UpdateFlipTuckAmount.
        target = scalar::sin(progress * 3.1417_f32).max(target);
    }
    Pair(target, mix(target, tuck, inertia))
}

/// Only the angular velocity of the flip is damped by angular inertia.
fn lich_flip_angle(
    angle: f32,
    velocity: f32,
    target: f32,
    step: f32,
    frames: i32,
    acceleration: f32,
    inertia: f32,
) -> Pair {
    let velocity = velocity + (target - angle) * step * acceleration;
    Pair(
        angle + velocity * step,
        velocity * scalar::pow(inertia, frames as f32),
    )
}

fn lich_roll_angle(angle: f32, target: f32, step: f32, frames: i32) -> Pair {
    let next = mix(target, angle, scalar::pow(0.8_f32, frames as f32));
    Pair(next, (next - angle) / step)
}

fn lich_roll_motion(velocity: &mut Vec3, direction: &Vec3, speed: f32, frames: i32) {
    let alpha = scalar::pow(0.95_f32, frames as f32);
    *velocity = *direction * speed * (1.0 - alpha) + *velocity * alpha;
}

#[repr(C)]
pub struct Duck {
    target: f32,
    velocity: f32,
    amount: f32,
}

fn lich_roll_duck(progress: f32, target: f32, velocity: f32, amount: f32) -> Duck {
    Duck {
        target: if progress < 0.8 { 1.0 } else { target },
        velocity: if progress < 0.95 { 2.5 } else { velocity },
        amount: amount.min(1.25),
    }
}

pub(super) extern "C" fn lich_flip_landing(angle: f32) -> bool {
    (angle - 0.5).abs() < 0.3
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 120.0;

    #[test]
    fn takeoff_uses_direction_at_liftoff() {
        let v = Vec3(-0.0210366, 0.551962, -5.05511);
        let launch = |input, speed| {
            let mut direction = Vec3::ZERO;
            lich_takeoff(&input, &v, speed, &mut direction);
            jump_velocity(direction, Vec3::UP, 8.0, 5.0)
        };
        assert_eq!(launch(Vec3::ZERO, 8.0), Vec3(0., 5., 0.));
        assert_eq!(launch(FORWARD, 0.0), Vec3(0., 5., 0.));
        assert_eq!(launch(FORWARD, 4.0), Vec3(0., 5., 8.));
        assert_eq!(launch(FORWARD, 8.0).2, v.dot(v).sqrt() + 1.6);
    }

    #[test]
    fn steep_slope_constrains_vertical_velocity() {
        let normal = Vec3(0.0, 0.8, -0.6);
        let v = jump_velocity(FORWARD, normal, 8.0, 5.0);
        assert_eq!(v.1, 5.0);
        assert!((v.2 - 3.4).abs() < 1e-6);
        assert_eq!(
            jump_velocity(FORWARD, Vec3::UP, 8.0, 5.0),
            Vec3(0.0, 5.0, 8.0)
        );
        assert_eq!(
            jump_velocity(Vec3::ZERO, Vec3::UP, 8.0, 5.0),
            Vec3(0.0, 5.0, 0.0)
        );
    }

    #[test]
    fn ground_projection_keeps_ai_heading() {
        let normal = Vec3(0.6, 0.8, 0.0);
        let world = Vec3(1.0, 0.0, 1.0);
        let human = ground_space(world, normal, true);
        let bot = ground_space(world, normal, false);
        assert_eq!(human, Vec3(0.8, -0.6, 1.0));
        assert_eq!(bot.0, bot.2);
        assert_eq!(bot.1, human.1);
    }

    #[test]
    fn no_reset_on_steering_or_turning_in_air() {
        let mut v = Vec3(8.0, 7.0, -3.0);
        for _ in 0..96 {
            lich_add_acceleration(&mut v, &Vec3::ZERO, 3.0, DT);
            lich_add_acceleration(&mut v, &Vec3(0.0, -9.8, 0.0), DT, 1.0);
            assert_eq!((v.0, v.2), (8.0, -3.0));
        }
        let old_y = v.1;
        lich_add_acceleration(&mut v, &FORWARD, 3.0, DT);
        assert_eq!(v, Vec3(8.0, old_y, -2.975));
    }

    #[test]
    fn jump_release_is_one_way_and_does_not_clamp_last_impulse() {
        let held = lich_jump_thrust(4.0, 0.05, 0.1, true, 30.0, DT);
        assert_eq!(
            held,
            JumpThrust {
                vertical: 4.25,
                fuel: -0.2,
                down: 0.1
            }
        );
        let released = lich_jump_thrust(4.0, 2.0, 0.1, false, 30.0, DT);
        assert_eq!(
            released,
            JumpThrust {
                vertical: 3.75,
                fuel: 0.0,
                down: -0.15
            }
        );
        assert_eq!(
            lich_jump_thrust(3.75, released.fuel, released.down, true, 30.0, DT),
            released
        );
        assert_eq!(
            lich_jump_thrust(-1.0, 2.0, 0.1, true, 30.0, DT).vertical,
            -1.0
        );
    }

    #[test]
    fn flip_and_roll_have_distinct_timing() {
        assert_eq!(lich_flip_start(0.75), -0.25);
        assert_eq!(lich_flip_start(-0.5), 0.5);
        let halfway = lich_flip_progress(0.25, true, false, false, 2.5, 0.1);
        assert!(halfway.active && !halfway.flipped);
        let full = lich_flip_progress(0.75, true, false, false, 2.5, 0.1);
        assert!(full.active && full.flipped);
        let done = lich_flip_progress(1.0, true, false, true, 2.5, DT);
        assert!(!done.active && !done.flipped);
        assert!(lich_flip_landing(0.5));
        assert!(!lich_flip_landing(0.8));
        assert!(!lich_flip_landing(0.0));
    }

    #[test]
    fn red_hills_running_flip_matches_angular_trace() {
        let (mut phase, mut angle, mut velocity, mut tuck) = (0.0, 0.0, -2.0, 0.0);
        for _ in 0..25 {
            phase = lich_flip_progress(phase, true, false, false, 2.5, DT).progress;
            tuck = lich_flip_tuck(velocity, phase, true, tuck, 0.7).1;
            let Pair(a, v) = lich_flip_angle(angle, velocity, 1.0, DT, 1, 50.0, 0.89);
            angle = a;
            velocity = v;
        }
        assert!((angle - 0.368267).abs() < 1e-6);
        assert!((tuck - 0.999024).abs() < 1e-6);
    }

    #[test]
    fn grounded_roll_uses_ground_velocity_and_duck_thresholds() {
        let mut v = Vec3(0.0, 0.0, 8.0);
        lich_roll_motion(&mut v, &FORWARD, 10.0, 2);
        assert!((v.2 - 8.195).abs() < 1e-6);
        let duck = lich_roll_duck(0.8, 0.0, 0.0, 2.0);
        assert_eq!((duck.target, duck.velocity, duck.amount), (0.0, 2.5, 1.25));
        assert_eq!(lich_roll_duck(0.95, 0.0, 0.0, 0.0).velocity, 0.0);
        let Pair(angle, rate) = lich_roll_angle(0.0, 1.0, DT, 1);
        assert_eq!(rate, angle / DT);
    }

    #[test]
    fn ground_friction_respects_batched_frames_and_speed_fallback() {
        let mut v = FORWARD;
        assert_eq!(
            lich_ground_friction(&mut v, false, 0.0, 8.0, 35.0, DT, 3),
            0.0
        );
        assert_eq!(v.2, 0.95_f32.powf(3.0));
        v = FORWARD;
        assert_eq!(
            lich_ground_friction(&mut v, true, 0.0, 8.0, 35.0, DT, 3),
            8.0
        );
        let mut single = FORWARD;
        for _ in 0..3 {
            lich_ground_friction(&mut single, true, 8.0, 8.0, 35.0, DT, 1);
        }
        assert!((single.2 - v.2).abs() < 1e-6);
    }
}
