// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
//! RiggedObject pose scheduling, root motion, physical bone handoff and
//! transitions. The prepare and commit calls run on the scene thread. A
//! worker can sample the prepared pose with only character-local storage.

use super::relative_rotation;
use crate::movement::rotation::matrix_from_quaternion;
use crate::movement::{BoneTransform, Quaternion, Vec3};
use crate::physics::scalar;

const NONE: u8 = 0;
const ANIMATED: u8 = 1;
const RAGDOLL: u8 = 2;

#[derive(Debug, PartialEq, Clone, Copy)]
pub(crate) struct Clock {
    pub until: i32,
    pub current: i32,
    pub previous: i32,
    pub period: i32,
}
#[derive(Debug, PartialEq)]
pub(crate) struct Plan {
    pub clock: Clock,
    pub step: u8,
    pub twist: bool,
    pub sample: bool,
    pub recent: bool,
}

/// A fixed simulation does not skip a pose just because the local
/// renderer did not draw it. Ordinary play retains the one-second test.
pub(crate) fn recent(now: f32, last_draw: Option<f32>) -> bool {
    last_draw.is_none_or(|last| last > now - 1.0)
}

pub(crate) fn prepare(
    mut clock: Clock,
    animated: bool,
    first: bool,
    twist_done: bool,
    static_char: bool,
    cached: bool,
    recent: bool,
) -> Plan {
    clock.until = clock.until.saturating_sub(1);
    clock.current = clock.current.saturating_sub(1);
    clock.previous = clock.previous.saturating_sub(1);
    let step = if clock.until > 0 {
        NONE
    } else if animated {
        ANIMATED
    } else {
        RAGDOLL
    };
    let sample = step != NONE && (!animated || !cached || recent || !static_char);
    Plan {
        clock,
        step,
        twist: !animated && !first && !twist_done,
        sample,
        recent,
    }
}

pub(crate) fn commit(step: u8, animated: bool) -> u8 {
    // Another character may have knocked us out or helped us up since
    // prepare. Applying a stale pose here would wipe out the first impulse.
    if (animated && step == ANIMATED) || (!animated && step == RAGDOLL) {
        step
    } else {
        NONE
    }
}
pub(crate) fn finish(current: i32, period: i32) -> Clock {
    Clock {
        current: 0,
        previous: current,
        until: period,
        period,
    }
}

/// Apply root motion exclusively on animated frames. A ragdoll path
/// supplies no delta, so it never depends on unused animation outputs.
/// A partial frame only touches the prefix present in both buffers.
pub(crate) fn apply(
    local: &mut [BoneTransform],
    out: &mut [BoneTransform],
    scale: f32,
    offset: &mut Vec3,
    yaw: &mut f32,
    motion: Option<(Vec3, f32)>,
) -> BoneTransform {
    let mut world = BoneTransform::IDENTITY;
    if let Some((delta, turn)) = motion {
        *offset = *offset + delta * scale;
        *yaw += turn;
        // rotmat4 * transform implicitly converts rotmat4 to BoneTransform.
        // Retain this round trip (including quaternion sign and normalization).
        let q = Quaternion {
            axis: Vec3::UP * scalar::sin(*yaw / 2.0),
            w: scalar::cos(*yaw / 2.0),
        };
        world.rotation = relative_rotation(&matrix_from_quaternion(q));
        world.origin = *offset;
    }
    for (sample, dest) in local.iter_mut().zip(out) {
        sample.origin = sample.origin * scale;
        *dest = if motion.is_some() {
            world.compose(*sample)
        } else {
            *sample
        };
    }
    world
}

pub(crate) fn attach(
    world: &BoneTransform,
    bone: &mut BoneTransform,
    scale: f32,
    relative: Option<&mut [f32; 16]>,
) {
    if let Some(matrix) = relative {
        // Bone-relative equipment stays local for the attached item pass.
        *matrix = bone.matrix();
    } else {
        bone.origin = bone.origin * scale;
        *bone = world.compose(*bone);
    }
}

pub(crate) fn key(value: &mut f32, weight: f32, opacity: f32, ragdoll: bool, strength: f32) {
    let target = weight * opacity;
    *value = if ragdoll {
        *value * (1.0 - strength) + target * strength
    } else {
        target
    };
}

/// Scene operations used at an animated / physics handoff. The driver lives
/// for the duration of one transition. A missing physics body is normal for
/// virtual bones. Pose interpolation and game RNG stay on the scene thread.
pub(crate) trait Driver {
    type Body: Copy;
    fn bones(&self) -> usize;
    fn joints(&self) -> usize;
    fn body(&self, i: usize) -> Option<Self::Body>;
    fn velocity(&self, body: Self::Body, transform: &BoneTransform, elapsed: i32);
    fn rotate(&self, body: Self::Body, rotation: &Quaternion);
    fn position(&self, body: Self::Body, origin: &Vec3);
    fn discontinuity(&self, body: Self::Body);
    fn advance(&self, body: Self::Body);
    fn activate(&self, body: Self::Body);
    fn history(&self, body: Self::Body, period: i32, elapsed: i32);
    fn damp(&self, body: Self::Body, amount: f32);
    fn sleep(&self, body: Self::Body);
    fn sleep_items(&self);
    fn constrain_items(&self, add: bool);
    fn link(&self, enabled: bool);
    fn relax(&self, joint: usize);
    fn reset(&self);
    fn set_animated(&self, value: bool);
    fn twist(&self);
    fn draw(&self) -> i32;
    fn bodies(&self) -> impl Iterator<Item = Self::Body> {
        (0..self.bones()).filter_map(|index| self.body(index))
    }
}

pub(crate) fn drive(ctx: &impl Driver, frame: &[BoneTransform], current: i32, snap: bool) {
    for (i, bone) in frame.iter().take(ctx.bones()).enumerate() {
        let Some(body) = ctx.body(i) else { continue };
        // Compute velocities from the previous transform before moving.
        ctx.velocity(body, bone, current.saturating_neg());
        ctx.rotate(body, &bone.rotation);
        ctx.position(body, &bone.origin);
        if snap {
            ctx.discontinuity(body);
            ctx.position(body, &bone.origin);
        }
        ctx.advance(body);
    }
}

pub(crate) fn activate(
    ctx: &impl Driver,
    animated: bool,
    refresh: bool,
    period: i32,
    elapsed: i32,
) {
    if refresh == animated {
        return;
    }
    if animated {
        ctx.set_animated(false);
    }
    for body in ctx.bodies() {
        ctx.activate(body);
        if animated {
            ctx.history(body, period, elapsed.saturating_add(1));
        }
    }
    if animated {
        ctx.link(true);
        for i in 0..ctx.joints() {
            ctx.relax(i);
        }
        ctx.constrain_items(true);
    }
}

pub(crate) fn damping(ctx: &impl Driver, amount: f32) {
    for body in ctx.bodies() {
        ctx.damp(body, amount);
        if amount >= 1.0 {
            ctx.sleep(body);
        }
    }
    if amount >= 1.0 {
        ctx.sleep_items();
    }
}

pub(crate) fn recover(ctx: &impl Driver, animated: bool, period: i32, until: i32) -> i32 {
    if animated {
        return until;
    }
    ctx.constrain_items(false);
    ctx.reset();
    ctx.set_animated(true);
    ctx.link(false);
    ctx.twist();
    // Draw exactly once and at the same point in the seeded stream as the
    // original. Keep the negative phase, so the next update is due at once.
    let period = period.max(1);
    ctx.draw() % period - period
}

#[doc(hidden)]
pub use tests::CHECKS;
mod tests {
    crate::diagnostics::suite!(
        "Ragdoll transition",
        pose_clock_handles_cache_visibility_and_state_changes,
        scale_root_and_ik_but_preserve_local_item_and_ragdoll_frames,
        velocity_precedes_final_transform_and_history_correction,
        ragdoll_entry_carries_history_once_and_recovery_draws_once,
        fixed_pose_survives_render_culling_and_a_short_frame,
    );
    #[cfg_attr(test, test)]
    fn fixed_pose_survives_render_culling_and_a_short_frame() {
        let clock = finish(0, 1);
        let plan = prepare(clock, true, false, false, true, true, recent(40.0, None));
        assert!(plan.sample && plan.recent);
        let mut root = Vec3::ZERO;
        let mut turn = 0.0;
        let mut local = [BoneTransform::IDENTITY; 2];
        local[1].origin = Vec3::UP;
        let mut out = [BoneTransform::IDENTITY];
        apply(
            &mut local,
            &mut out,
            2.0,
            &mut root,
            &mut turn,
            Some((Vec3::UP, 0.0)),
        );
        assert_eq!(out[0].origin, Vec3(0., 2., 0.));
        assert_eq!(local[1].origin, Vec3::UP);
    }
    use super::*;
    use std::cell::RefCell;

    #[cfg_attr(test, test)]
    fn pose_clock_handles_cache_visibility_and_state_changes() {
        let clock = finish(-2, 2);
        let skip = prepare(
            clock,
            true,
            false,
            false,
            true,
            true,
            recent(3.0, Some(2.0)),
        );
        assert_eq!(skip.step, NONE);
        assert_eq!(skip.clock.current, -1);
        let stale = prepare(
            skip.clock,
            true,
            false,
            false,
            true,
            true,
            recent(3.0, Some(2.0)),
        );
        assert_eq!(stale.step, ANIMATED);
        assert!(!stale.sample);
        assert_eq!(commit(stale.step, false), NONE);
        let active = prepare(
            skip.clock,
            true,
            false,
            false,
            true,
            true,
            recent(3.0, Some(2.01)),
        );
        assert!(active.sample);
        assert_eq!(active.clock.current, -2);
        let hit = prepare(
            skip.clock,
            false,
            true,
            false,
            true,
            true,
            recent(3.0, Some(2.0)),
        );
        assert!(hit.sample && !hit.twist);
        assert_eq!(commit(hit.step, true), NONE);
        assert_eq!(commit(hit.step, false), RAGDOLL);
        assert!(
            prepare(
                clock,
                false,
                false,
                false,
                false,
                false,
                recent(3.0, Some(2.0))
            )
            .twist
        );
        assert!(
            !prepare(
                clock,
                false,
                false,
                true,
                false,
                false,
                recent(3.0, Some(2.0))
            )
            .twist
        );
    }

    #[cfg_attr(test, test)]
    fn scale_root_and_ik_but_preserve_local_item_and_ragdoll_frames() {
        let mut root = Vec3(1.0, 0.0, 0.0);
        let mut yaw = 0.0;
        let basis = BoneTransform {
            origin: Vec3::UP,
            ..BoneTransform::IDENTITY
        };
        let mut sample = basis;
        let mut frame = BoneTransform::IDENTITY;
        let world = apply(
            std::slice::from_mut(&mut sample),
            std::slice::from_mut(&mut frame),
            2.0,
            &mut root,
            &mut yaw,
            Some((Vec3::UP, 0.)),
        );
        assert_eq!(sample.origin, Vec3(0.0, 2.0, 0.0));
        assert_eq!(frame.origin, Vec3(1.0, 4.0, 0.0));
        let mut attachment = basis;
        let mut matrix = [0.0; 16];
        attach(&world, &mut attachment, 2.0, Some(&mut matrix));
        assert_eq!(&matrix[12..], [0.0, 1.0, 0.0, 1.0]);
        assert_eq!(attachment.origin, basis.origin);
        attach(&world, &mut attachment, 2.0, None);
        assert_eq!(attachment.origin, frame.origin);
        apply(
            std::slice::from_mut(&mut sample),
            std::slice::from_mut(&mut frame),
            3.0,
            &mut root,
            &mut yaw,
            None,
        );
        assert_eq!(frame.origin, Vec3(0.0, 6.0, 0.0));
        assert_eq!(root, Vec3(1.0, 2.0, 0.0));
        assert_eq!(yaw, 0.0);
    }

    #[derive(Default)]
    struct Probe(RefCell<Vec<(&'static str, usize)>>);
    impl Probe {
        fn record(&self, name: &'static str, n: usize) {
            self.0.borrow_mut().push((name, n));
        }
    }
    impl Driver for Probe {
        type Body = usize;
        fn bones(&self) -> usize {
            3
        }
        fn joints(&self) -> usize {
            2
        }
        fn body(&self, i: usize) -> Option<usize> {
            (i != 1 && i < 3).then_some(i + 1)
        }
        fn velocity(&self, _: usize, _: &BoneTransform, dt: i32) {
            self.record("velocity", dt as usize);
        }
        fn rotate(&self, b: usize, _: &Quaternion) {
            self.record("rotate", b);
        }
        fn position(&self, b: usize, _: &Vec3) {
            self.record("position", b);
        }
        fn discontinuity(&self, b: usize) {
            self.record("snap", b);
        }
        fn advance(&self, b: usize) {
            self.record("advance", b);
        }
        fn activate(&self, b: usize) {
            self.record("activate", b);
        }
        fn history(&self, _: usize, p: i32, e: i32) {
            self.record("history", (10 * p + e) as usize);
        }
        fn damp(&self, b: usize, _: f32) {
            self.record("damp", b);
        }
        fn sleep(&self, b: usize) {
            self.record("sleep", b);
        }
        fn sleep_items(&self) {
            self.record("sleep_items", 0);
        }
        fn constrain_items(&self, b: bool) {
            self.record("items", b as usize);
        }
        fn link(&self, b: bool) {
            self.record("link", b as usize);
        }
        fn relax(&self, i: usize) {
            self.record("relax", i);
        }
        fn reset(&self) {
            self.record("reset", 0);
        }
        fn set_animated(&self, b: bool) {
            self.record("animated", b as usize);
        }
        fn twist(&self) {
            self.record("twist", 0);
        }
        fn draw(&self) -> i32 {
            self.record("draw", 0);
            5
        }
    }
    #[cfg_attr(test, test)]
    fn velocity_precedes_final_transform_and_history_correction() {
        let ctx = Probe::default();
        drive(&ctx, &[BoneTransform::IDENTITY; 2], -4, true);
        assert_eq!(
            ctx.0.take(),
            [
                ("velocity", 4),
                ("rotate", 1),
                ("position", 1),
                ("snap", 1),
                ("position", 1),
                ("advance", 1)
            ]
        );
    }

    #[cfg_attr(test, test)]
    fn ragdoll_entry_carries_history_once_and_recovery_draws_once() {
        let ctx = Probe::default();
        activate(&ctx, true, false, 3, 1);
        activate(&ctx, false, false, 3, 1);
        assert_eq!(
            ctx.0.take(),
            [
                ("animated", 0),
                ("activate", 1),
                ("history", 32),
                ("activate", 3),
                ("history", 32),
                ("link", 1),
                ("relax", 0),
                ("relax", 1),
                ("items", 1)
            ]
        );
        activate(&ctx, false, true, 3, 1);
        assert_eq!(ctx.0.take(), [("activate", 1), ("activate", 3)]);
        damping(&ctx, 1.0);
        assert_eq!(
            ctx.0.take(),
            [
                ("damp", 1),
                ("sleep", 1),
                ("damp", 3),
                ("sleep", 3),
                ("sleep_items", 0)
            ]
        );
        assert_eq!(recover(&ctx, false, 3, 0), -1);
        assert_eq!(recover(&ctx, true, 3, -1), -1);
        assert_eq!(
            ctx.0.take(),
            [
                ("items", 0),
                ("reset", 0),
                ("animated", 1),
                ("link", 0),
                ("twist", 0),
                ("draw", 0)
            ]
        );
    }
}
