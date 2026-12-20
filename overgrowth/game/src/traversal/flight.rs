// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// Rust port for Lichenthrope. SPDX-License-Identifier: Apache-2.0
//! Airborne contact handling and pose coordinates from aschar.as and
//! aircontrols.as. A collision may run game callbacks before floor selection.
//! Keep the two queries separate and never hold references across that gap.

use crate::movement::Vec3;
use crate::traversal::{Pair, mix};

#[repr(C)]
#[derive(Default)]
pub struct Shape {
    pub(super) offset: Vec3,
    pub(super) scale: Vec3,
    pub(super) radius: f32,
}

pub(super) fn lich_collision_shape(
    grounded: bool,
    duck: f32,
    tuck: f32,
    bumper: f32,
    leg: f32,
    out: &mut Shape,
) {
    let (height, stretch, radius) = if grounded {
        (mix(0.3, 0.15, duck), mix(1.4, 0.6, duck), bumper)
    } else {
        (mix(0.2, 0.35, tuck), mix(1.25, 1.0, tuck), leg)
    };
    *out = Shape {
        offset: Vec3(0.0, height, 0.0),
        scale: Vec3(1.0, stretch, 1.0),
        radius,
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Contact {
    position: Vec3,
    normal: Vec3,
    custom: Vec3,
    id: i32,
    triangle: i32,
}

impl Contact {
    fn kind(&self) -> i32 {
        self.custom.1 as i32
    }
}

#[repr(C)]
pub struct Impact {
    pub(super) velocity: Vec3,
    pub(super) fuel: f32,
    pub(super) ragdoll: bool,
    pub(super) death: bool,
}

pub(super) fn resolve(impact: &mut Impact, contacts: &[Contact], mut correction: Vec3, step: f32) {
    let mut use_slide = true;
    for contact in contacts {
        match contact.kind() {
            7 => {
                impact.velocity.1 = impact.velocity.1.min(0.0);
                impact.fuel = 0.0;
            }
            10 | 11 => {
                impact.ragdoll = true;
                impact.death |= contact.kind() == 11;
            }
            4..=6 => {
                // Remove only the part moving *into* the wall. This allows
                // running along it and leaves motion away from it alone.
                let mut normal = contact.normal;
                normal.1 *= 0.1;
                let normal = normal.normalized();
                let inward = (-impact.velocity.dot(normal)).max(0.0);
                impact.velocity = impact.velocity + normal * inward;
            }
            1..=3 => {}
            _ => continue,
        }
        use_slide = false;
    }
    if use_slide {
        correction.1 = correction.1.min(0.0);
        impact.velocity = impact.velocity + correction / step;
    }
}

#[repr(C)]
#[derive(Default)]
pub struct Support {
    pub(super) point: Vec3,
    pub(super) landing_normal: Vec3,
    pub(super) landing: bool,
    pub(super) wall_run: bool,
}

pub(super) fn support(
    contacts: &[Contact],
    position: Vec3,
    threshold: f32,
    vertical: f32,
    air_time: f32,
) -> Support {
    let mut result = Support::default();
    let mut nearest = -1.0;
    // Preserve HitGround's two-pass rule. A ground label enables the
    // manifold, and the first walkable surface supplies the normal.
    let eligible = air_time > 0.1 && contacts.iter().any(|c| matches!(c.kind(), 0..=3 | 9));
    for contact in contacts {
        if contact.normal.1 < threshold {
            let offset = contact.position - position;
            let distance = offset.dot(offset);
            if nearest == -1.0 || distance < nearest {
                nearest = distance;
                result.point = contact.position;
                result.wall_run = matches!(contact.kind(), 0 | 4 | 6 | 9);
            }
        }
        if eligible
            && !result.landing
            && (contact.normal.1 > threshold
                || (vertical < 0.0 && contact.normal.1 > 0.2)
                || (1.0..4.0).contains(&contact.custom.1))
        {
            result.landing = true;
            result.landing_normal = contact.normal;
        }
    }
    result
}

// The adapter always provides storage owned by the active ASCollisions
// context. A zero length vector is allowed to have a null data pointer.
pub(super) unsafe fn borrow_contacts<'a>(data: *const Contact, count: usize) -> &'a [Contact] {
    if count == 0 {
        &[]
    } else {
        // SAFETY: C++ checks the CollisionPoint layout. During this single
        // call the backing vector is stable and no script callback runs.
        unsafe { std::slice::from_raw_parts(data, count) }
    }
}

pub(super) extern "C" fn lich_air_flail(velocity: &Vec3) -> f32 {
    ((velocity.dot(*velocity).sqrt() - 10.0) * 0.05).clamp(0.3, 1.0)
}

pub(super) fn lich_air_pose(velocity: &Vec3, lift: f32, launch: f32, time: f32) -> Pair {
    let up = (velocity.1 / lift.max(0.001) + 0.5).min(1.5) + launch * 0.5;
    let flail = (0.6 + crate::physics::scalar::sin(time * 2.0) * 0.2).min(lich_air_flail(velocity));
    Pair(up * -0.5 + 0.5, flail)
}

pub use tests::CHECKS;
mod tests {
    crate::diagnostics::suite!(
        "Flight",
        wall_slide_and_ceiling_cancel_only_blocked_axes,
        default_slide_never_adds_lift_or_overrides_surface_events,
        landing_waits_for_grace_period_and_walkable_manifold,
        nearest_wall_controls_wall_run_even_when_a_more_distant_wall_allows_it,
        airborne_tuck_reshapes_collider_without_planar_shift,
        jump_pose_blends_launch_and_caps_flail,
    );
    use super::*;

    fn hit(kind: i32, normal: Vec3) -> Contact {
        Contact {
            position: normal * -1.0,
            normal,
            custom: Vec3(0.0, kind as f32, 0.0),
            id: 0,
            triangle: 0,
        }
    }

    fn runner() -> Impact {
        Impact {
            velocity: Vec3(8.0, 4.0, -3.0),
            fuel: 1.0,
            ragdoll: false,
            death: false,
        }
    }

    #[cfg_attr(test, test)]
    fn wall_slide_and_ceiling_cancel_only_blocked_axes() {
        let mut p = runner();
        let wall = hit(4, Vec3(-1.0, 0.0, 0.0));
        let ceiling = hit(7, Vec3::UP * -1.0);
        resolve(&mut p, &[wall, ceiling], Vec3(4.0, 4.0, 4.0), 0.01);
        assert_eq!(p.velocity, Vec3(0.0, 0.0, -3.0));
        assert_eq!(p.fuel, 0.0);
        assert!(!p.ragdoll);
        p.velocity = Vec3(-2.0, -5.0, 3.0);
        resolve(&mut p, &[wall, ceiling], Vec3::ZERO, 0.01);
        assert_eq!(p.velocity, Vec3(-2.0, -5.0, 3.0));
    }

    #[cfg_attr(test, test)]
    fn default_slide_never_adds_lift_or_overrides_surface_events() {
        let mut p = runner();
        resolve(&mut p, &[hit(0, Vec3::UP)], Vec3(-0.125, 0.25, 0.0), 0.125);
        assert_eq!(p.velocity, Vec3(7.0, 4.0, -3.0));
        let before = p.velocity;
        resolve(
            &mut p,
            &[hit(11, Vec3::UP), hit(10, Vec3::UP)],
            Vec3::UP * -1.0,
            0.125,
        );
        assert_eq!(p.velocity, before);
        assert!(p.ragdoll && p.death);
    }

    #[cfg_attr(test, test)]
    fn landing_waits_for_grace_period_and_walkable_manifold() {
        let floor = hit(0, Vec3::UP);
        let ramp = hit(4, Vec3(0.8, 0.6, 0.0));
        let query = |contacts: &[Contact], y, t| support(contacts, Vec3::ZERO, 0.7, y, t);
        assert!(!query(&[floor], -1.0, 0.1).landing);
        assert!(!query(&[ramp], -1.0, 0.3).landing);
        assert_eq!(query(&[ramp, floor], -1.0, 0.3).landing_normal, ramp.normal);
        assert_eq!(query(&[ramp, floor], 1.0, 0.3).landing_normal, floor.normal);
        assert!(query(&[hit(2, Vec3(1.0, 0.0, 0.0))], 1.0, 0.3).landing);
    }

    #[cfg_attr(test, test)]
    fn nearest_wall_controls_wall_run_even_when_a_more_distant_wall_allows_it() {
        let wall = hit(4, Vec3(1.0, 0.0, 0.0));
        let mut barrier = hit(5, wall.normal);
        let query = |contacts: &[Contact]| support(contacts, Vec3::ZERO, 0.7, 0.0, 1.0);
        assert!(query(&[wall, barrier]).wall_run);
        barrier.position = barrier.position * 0.5;
        assert!(!query(&[wall, barrier]).wall_run);
    }

    #[cfg_attr(test, test)]
    fn airborne_tuck_reshapes_collider_without_planar_shift() {
        let mut shape = Shape {
            offset: Vec3::ZERO,
            scale: Vec3::ZERO,
            radius: 0.0,
        };
        lich_collision_shape(false, 0.0, 1.0, 0.4, 0.3, &mut shape);
        assert_eq!(shape.offset, Vec3(0.0, 0.35, 0.0));
        assert_eq!(shape.scale, Vec3(1.0, 1.0, 1.0));
        assert_eq!(shape.radius, 0.3);
        lich_collision_shape(true, 0.0, 1.0, 0.4, 0.3, &mut shape);
        assert_eq!(shape.scale, Vec3(1.0, 1.4, 1.0));
        assert_eq!(shape.radius, 0.4);
    }

    #[cfg_attr(test, test)]
    fn jump_pose_blends_launch_and_caps_flail() {
        assert_eq!(
            lich_air_pose(&Vec3(0.0, 7.0, 0.0), 5.0, 1.0, 0.0),
            Pair(-0.5, 0.3)
        );
        assert_eq!(lich_air_flail(&Vec3(0.0, -45.0, 0.0)), 1.0);
        assert_eq!(lich_air_pose(&Vec3(0.0, -45.0, 0.0), 5.0, 0.0, 0.0).1, 0.6);
    }
}
