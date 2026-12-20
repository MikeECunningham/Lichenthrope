// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
// Rust port of Source/Graphics/animationclient.cpp for Lichenthrope.

//! Character animation layers and transitions. The engine invokes the script
//! callbacks and erases each expired reader synchronously before advancing the
//! next reader. No script runs while Rust borrows a layer or a transform array.

use crate::movement::{BoneTransform, Vec3};
use std::f32::consts::{PI, TAU};

/// Swapping clears the old name. Calling SetAnimation with the SWAP flag
/// still uses the ordinary duplicate-name check. A missing file leaves the
/// current reader alone, while an invalid clip falls back to idle.
pub(super) fn select<T>(
    state: &mut T,
    flags: u8,
    force_idle: bool,
    clear: impl FnOnce(&mut T),
    same: impl FnOnce(&T) -> bool,
    exists: impl FnOnce() -> bool,
    mut load: impl FnMut(&mut T, bool) -> bool,
) -> bool {
    if flags & 16 != 0 {
        clear(state);
    }
    if same(state) || (!force_idle && !exists()) {
        return false;
    }
    (!force_idle && load(state, false)) || load(state, true)
}
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub(super) struct Motion {
    offset: Vec3,
    pub(super) turn: f32,
}

/// Crossfades are applied from the newest to the oldest, each using its
/// captured blend map. Additive layers then use the client's live blend map.
pub(super) fn blend<T>(
    state: &mut T,
    count: usize,
    transitions: bool,
    layers: bool,
    crossfade: impl FnOnce(&mut T),
    mut overlay: impl FnMut(&mut T, usize),
) {
    if transitions {
        crossfade(state);
    }
    if layers {
        for index in (0..count).rev() {
            overlay(state, index);
        }
    }
}
pub(super) struct Flags {
    pub(super) swap: bool,
    pub(super) mobile: bool,
    pub(super) super_mobile: bool,
    pub(super) mirrored: bool,
}

pub(super) fn flags(flags: u8, mobile: bool, super_mobile: bool, mirrored: bool) -> Flags {
    let swap = flags & 4 != 0;
    if swap {
        Flags {
            swap,
            mobile,
            super_mobile,
            mirrored,
        }
    } else {
        Flags {
            swap,
            mobile: flags & 1 != 0,
            super_mobile: flags & 8 != 0,
            mirrored: flags & 2 != 0,
        }
    }
}

pub(super) struct Fade {
    pub(super) opacity: f32,
    pub(super) speed: f32,
    pub(super) overshoot: bool,
}

pub(super) fn fade_start(speed: f32) -> Fade {
    let overshoot = speed < 0.0;
    Fade {
        opacity: 1.0,
        speed: if overshoot { speed * -0.33 } else { speed },
        overshoot,
    }
}

pub(super) fn fade_tick(opacity: &mut f32, speed: f32, timestep: f32) -> bool {
    *opacity -= timestep * speed;
    *opacity <= 0.0
}

#[allow(clippy::approx_constant)] // These rounded coefficients are part of the transition curve.
pub(super) fn fade_weight(opacity: f32, overshoot: bool) -> f32 {
    if !overshoot {
        return opacity;
    }
    let weight = crate::precision::sinf(opacity * 4.7124 + 3.1416) * opacity;
    if weight < 0.0 { weight * 0.3 } else { weight }
}

pub(super) fn fade_remaining(fades: impl Iterator<Item = f32>) -> f32 {
    // Root motion uses the raw opacity, even when the pose overshoots.
    fades.fold(1.0, |value, opacity| value * (1.0 - opacity))
}

pub(super) struct Layer {
    pub(super) fade: f32,
    pub(super) opacity: f32,
    pub(super) multiplier: f32,
    pub(super) speed: f32,
    pub(super) id: i32,
    pub(super) fading: bool,
}

pub(super) fn new(ids: impl Iterator<Item = i32> + Clone, speed: f32, step: f32) -> Layer {
    // IDs fill holes. Surviving layers keep their IDs when the vector compacts.
    let mut id = 0;
    loop {
        let before = id;
        for value in ids.clone() {
            if value == id {
                id += 1;
            }
        }
        if id == before {
            break;
        }
    }
    // AddLayer seeds opacity with one game tick before the first update.
    let fade = speed * step;
    Layer {
        fade,
        opacity: fade,
        multiplier: 1.0,
        speed,
        id,
        fading: false,
    }
}

pub(super) fn index(
    mut ids: impl ExactSizeIterator<Item = i32> + DoubleEndedIterator,
    id: i32,
) -> Option<usize> {
    ids.rposition(|key| key == id)
}

pub(super) fn multiplier(value: f32) -> f32 {
    value.clamp(0.00001, 1.0)
}

pub(super) fn tick(layer: &mut Layer, timestep: f32, finished: bool) -> bool {
    if finished || layer.fading {
        layer.fade -= timestep * layer.speed;
    } else {
        layer.fade = (layer.fade + timestep * layer.speed).min(1.0);
    }
    layer.opacity = layer.fade * layer.multiplier;
    // Deletion depends on the fade itself, independent of script opacity.
    layer.fade <= 0.0
}

pub(super) fn event(mut time: f32, events: impl Iterator<Item = f32>) -> f32 {
    for candidate in events {
        if candidate != -1.0 && (time == -1.0 || candidate < time) {
            time = candidate;
        }
    }
    time
}

fn transform(matrix: &[f32; 16], point: Vec3) -> Vec3 {
    let row = |i: usize| {
        matrix[i] * point.0 + matrix[i + 4] * point.1 + matrix[i + 8] * point.2 + matrix[i + 12]
    };
    Vec3(row(0), row(1), row(2))
}

// This is mat4::GetInverseTranspose followed by transpose, restricted to
// the three rows consumed by mat4 * vec3. Retain the fork's float summation
// order. A transpose-only shortcut drifts for non-unit basis vectors.
fn inverse_transform(m: &[f32; 16], point: Vec3) -> Vec3 {
    fn pairs(m: &[f32]) -> [f32; 12] {
        [
            m[2] * m[7],
            m[3] * m[6],
            m[1] * m[7],
            m[3] * m[5],
            m[1] * m[6],
            m[2] * m[5],
            m[0] * m[7],
            m[3] * m[4],
            m[0] * m[6],
            m[2] * m[4],
            m[0] * m[5],
            m[1] * m[4],
        ]
    }
    fn even(p: &[f32; 12], m: &[f32]) -> [f32; 4] {
        [
            p[0] * m[1] + p[3] * m[2] + p[4] * m[3] - p[1] * m[1] - p[2] * m[2] - p[5] * m[3],
            p[1] * m[0] + p[6] * m[2] + p[9] * m[3] - p[0] * m[0] - p[7] * m[2] - p[8] * m[3],
            p[2] * m[0] + p[7] * m[1] + p[10] * m[3] - p[3] * m[0] - p[6] * m[1] - p[11] * m[3],
            p[5] * m[0] + p[8] * m[1] + p[11] * m[2] - p[4] * m[0] - p[9] * m[1] - p[10] * m[2],
        ]
    }
    let p = pairs(&m[8..]);
    let x = even(&p, &m[4..]);
    let determinant = m[0] * x[0] + m[1] * x[1] + m[2] * x[2] + m[3] * x[3];
    if determinant == 0.0 {
        return point;
    }
    let y = [
        p[1] * m[1] + p[2] * m[2] + p[5] * m[3] - p[0] * m[1] - p[3] * m[2] - p[4] * m[3],
        p[0] * m[0] + p[7] * m[2] + p[8] * m[3] - p[1] * m[0] - p[6] * m[2] - p[9] * m[3],
        p[3] * m[0] + p[6] * m[1] + p[11] * m[3] - p[2] * m[0] - p[7] * m[1] - p[10] * m[3],
        p[4] * m[0] + p[9] * m[1] + p[10] * m[2] - p[5] * m[0] - p[8] * m[1] - p[11] * m[2],
    ];
    let z = even(&pairs(m), &m[12..]);
    let reciprocal = 1.0 / determinant;
    let row = |basis: [f32; 4]| {
        basis[0] * reciprocal * point.0
            + basis[1] * reciprocal * point.1
            + basis[2] * reciprocal * point.2
            + basis[3] * reciprocal
    };
    Vec3(row(x), row(y), row(z))
}

pub(super) fn add_offset(overflow: &mut Vec3, offset: &Vec3) {
    *overflow = *overflow + *offset;
}

pub(super) fn add_rotation(overflow: &mut f32, special: &mut f32, offset: f32) {
    // Rotation accumulates, but only the last requested angle is applied
    // directly to the next local translation.
    *overflow += offset;
    *special = offset;
}

pub(super) fn extract(
    delta: &mut Vec3,
    turn: &mut f32,
    offset_overflow: &mut Vec3,
    turn_overflow: &mut f32,
    special: &mut f32,
    matrix: &[f32; 16],
    opacity: f32,
) -> Motion {
    layer_motion(
        delta,
        turn,
        offset_overflow,
        turn_overflow,
        special,
        matrix,
        opacity,
    );
    // The incoming clip's motion already carries the opacity factor. Exclude
    // it from the pose mixes to avoid applying the transition weight twice.
    Motion {
        offset: std::mem::take(delta),
        turn: std::mem::take(turn),
    }
}

pub(super) fn restore(delta: &mut Vec3, turn: &mut f32, current: Motion) {
    *delta = *delta + current.offset;
    *turn += current.turn;
}

pub(super) fn world_motion(
    matrix: &[f32; 16],
    center: &Vec3,
    delta: &Vec3,
    world_center: &mut Vec3,
    world_delta: &mut Vec3,
) {
    *world_center = transform(matrix, *center);
    *world_delta = transform(matrix, *delta);
}

/// Blend the portion of the current root motion visible this tick and retain
/// the rest in world space. The next tick may use a different rotation matrix.
fn layer_motion(
    delta: &mut Vec3,
    turn: &mut f32,
    offset_overflow: &mut Vec3,
    turn_overflow: &mut f32,
    special: &mut f32,
    matrix: &[f32; 16],
    opacity: f32,
) {
    if *special != 0.0 {
        let (s, c) = crate::precision::sin_cos(*special);
        let rotation = [
            c, 0.0, -s, 0.0, 0.0, 1.0, 0.0, 0.0, s, 0.0, c, 0.0, 0.0, 0.0, 0.0, 1.0,
        ];
        *delta = transform(&rotation, *delta);
        *special = 0.0;
    }
    *delta = *delta + inverse_transform(matrix, *offset_overflow);
    *turn += *turn_overflow;
    if *turn > PI {
        *turn -= TAU;
    }
    if *turn < -PI {
        *turn += TAU;
    }
    *offset_overflow = transform(matrix, *delta * (1.0 - opacity));
    *turn_overflow = *turn * (1.0 - opacity);
    *delta = *delta * opacity;
    *turn *= opacity;
}

/// Accumulate parent rotations in the same root-to-leaf order as
/// ApplyParentRotations. Reuse earlier results for ordered skeletons.
/// A parent with a higher index only needs a temporary path to a known root.
pub(super) fn world_pose(local: &[BoneTransform], parents: &[i32], result: &mut [BoneTransform]) {
    let mut path = Vec::new();
    for i in 0..local.len() {
        result[i] =
            crate::movement::rotation::world_bone(local, parents, i, &result[..i], &mut path);
    }
}

pub(super) fn center(bones: &[BoneTransform], masses: &[f32], result: &mut Vec3) -> f32 {
    let mut center = Vec3::ZERO;
    let mut total = 0.;
    for (bone, &mass) in bones.iter().zip(masses) {
        center = center + bone.origin * mass;
        total += mass;
    }
    *result = center / total;
    total
}
#[doc(hidden)]
pub use tests::CHECKS;
mod tests {
    crate::diagnostics::suite!(
        "Layers",
        swaps_preserve_previous_mobility_and_mirroring,
        id_holes_and_missing_events_are_independent_of_order,
        initial_tick_and_expiration_use_unscaled_fade,
        overshoot_affects_pose_but_leaves_motion_weight_positive,
        root_motion_is_carried_once_and_turn_wraps_before_fade,
        parent_indices_can_come_after_their_children,
        clip_change_distinguishes_repeats_restarts_missing_and_invalid_assets,
        pose_layers_run_in_reverse_after_transitions,
        facing_change_keeps_deferred_motion_in_world_space,
        inverse_handles_nonunit_bases_and_singular_fallback,
        special_turn_uses_last_request_but_accumulates_total_angle,
    );
    use super::*;

    #[cfg_attr(test, test)]
    fn swaps_preserve_previous_mobility_and_mirroring() {
        let mode = flags(4 | 8, true, false, true);
        assert!(mode.swap && mode.mobile && !mode.super_mobile && mode.mirrored);
        let mode = flags(8 | 2, true, false, false);
        assert!(!mode.swap && !mode.mobile && mode.super_mobile && mode.mirrored);
    }

    #[cfg_attr(test, test)]
    fn id_holes_and_missing_events_are_independent_of_order() {
        let ids = [1, 3, 0];
        let times = [-1., 0.25, 0.5];
        assert_eq!(new(ids.into_iter(), 1., 0.1).id, 2);
        assert_eq!(index(ids.into_iter(), 0), Some(2));
        assert_eq!(index(ids.into_iter(), 2), None);
        assert_eq!(event(-1., times.into_iter()), 0.25);
        assert_eq!(event(0.1, times.into_iter()), 0.1);
    }

    #[cfg_attr(test, test)]
    fn initial_tick_and_expiration_use_unscaled_fade() {
        let mut layer = new(std::iter::empty(), 2.0, 0.25);
        assert_eq!(layer.opacity, 0.5);
        layer.multiplier = multiplier(0.0);
        assert!(!tick(&mut layer, 1.0, false));
        assert_eq!(layer.opacity, 0.00001);
        assert!(!tick(&mut layer, 0.25, true));
        assert_eq!(layer.fade, 0.5);
        layer.fading = true;
        assert!(tick(&mut layer, 0.25, false));
        assert_eq!(layer.opacity, 0.0);
        assert_eq!(multiplier(2.0), 1.0);
    }

    #[cfg_attr(test, test)]
    fn overshoot_affects_pose_but_leaves_motion_weight_positive() {
        let mut fade = fade_start(-2.0);
        assert!(fade.overshoot);
        assert_eq!(fade.speed, 0.66);
        assert!(!fade_tick(&mut fade.opacity, fade.speed, 1.0));
        assert!(fade_weight(fade.opacity, fade.overshoot) < 0.0);
        assert_eq!(fade_weight(fade.opacity, false), fade.opacity);
        let fades = [0.5_f32, 0.25];
        assert_eq!(fade_remaining(fades.into_iter()), 0.375);
        assert!(fade_tick(&mut fade.opacity, fade.speed, 1.0));
    }

    #[cfg_attr(test, test)]
    fn root_motion_is_carried_once_and_turn_wraps_before_fade() {
        let identity = [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ];
        let (mut delta, mut turn) = (Vec3(3.0, 0.0, 0.0), PI);
        let (mut offset, mut overflow, mut special) = (Vec3(1.0, 0.0, 0.0), 0.5, 0.0);
        layer_motion(
            &mut delta,
            &mut turn,
            &mut offset,
            &mut overflow,
            &mut special,
            &identity,
            0.25,
        );
        assert_eq!(delta.0, 1.0);
        assert_eq!(offset.0, 3.0);
        assert_eq!(turn, (PI + 0.5 - TAU) * 0.25);
        delta = Vec3::ZERO;
        turn = 0.0;
        layer_motion(
            &mut delta,
            &mut turn,
            &mut offset,
            &mut overflow,
            &mut special,
            &identity,
            1.0,
        );
        assert_eq!(delta.0, 3.0);
        assert_eq!(offset, Vec3::ZERO);
        assert_eq!(turn, (PI + 0.5 - TAU) * 0.75);
        assert_eq!(overflow, 0.0);
    }

    #[cfg_attr(test, test)]
    fn parent_indices_can_come_after_their_children() {
        use crate::movement::Quaternion;
        let rotation = Quaternion {
            axis: Vec3::ZERO,
            w: 1.0,
        };
        let bones = [1.0, 2.0, 4.0, 8.0].map(|x| BoneTransform {
            origin: Vec3(x, 0.0, 0.0),
            rotation,
        });
        let mut world = bones;
        world_pose(&bones, &[2, 0, 3, -1], &mut world);
        assert_eq!(world.map(|bone| bone.origin.0), [13.0, 15.0, 12.0, 8.0]);
        let mut center = Vec3::ZERO;
        let masses = [1.0, 2.0, 1.0, 0.0];
        let total = super::center(&world, &masses, &mut center);
        assert_eq!(total, 4.0);
        assert_eq!(center.0, 13.75);
    }

    #[cfg_attr(test, test)]
    fn clip_change_distinguishes_repeats_restarts_missing_and_invalid_assets() {
        #[derive(Default)]
        struct Reader {
            current: u8,
            loads: Vec<u8>,
            faded: usize,
            applied: usize,
        }
        let mut reader = Reader {
            current: 1,
            ..Reader::default()
        };
        let request = |state: &mut Reader, path: u8, flags, forced| {
            if select(
                state,
                flags,
                forced,
                |s| s.current = 0,
                |s| s.current == path,
                || path != 2,
                |s, idle| {
                    let id = if idle { 0 } else { path };
                    s.loads.push(id);
                    id != 3
                },
            ) {
                state.faded += 1;
                state.applied += 1;
                state.current = path;
            }
        };
        request(&mut reader, 1, 4, false); // SetAnimation with _ANM_SWAP still checks names.
        request(&mut reader, 2, 0, false);
        assert!(reader.loads.is_empty());
        assert_eq!(reader.current, 1);
        request(&mut reader, 1, 16, false);
        request(&mut reader, 3, 0, false);
        assert_eq!(reader.loads, [1, 3, 0]);
        assert_eq!(reader.current, 3);
        request(&mut reader, 2, 0, true);
        assert_eq!(reader.loads, [1, 3, 0, 0]);
        assert_eq!(reader.current, 2);
        assert_eq!((reader.applied, reader.faded), (3, 3));
    }

    #[cfg_attr(test, test)]
    fn pose_layers_run_in_reverse_after_transitions() {
        let mut order = Vec::new();
        let mut run = |count, transitions, layers| {
            blend(
                &mut order,
                count,
                transitions,
                layers,
                |o| o.push(99),
                |o, i| o.push(i),
            )
        };
        run(3, true, true);
        run(2, false, true);
        run(3, true, false);
        assert_eq!(order, [99, 2, 1, 0, 1, 0, 99]);
    }

    #[cfg_attr(test, test)]
    fn facing_change_keeps_deferred_motion_in_world_space() {
        let yaw = [
            0., 0., -1., 0., 0., 1., 0., 0., 1., 0., 0., 0., 0., 0., 0., 1.,
        ];
        let pitch = [
            1., 0., 0., 0., 0., 0., 1., 0., 0., -1., 0., 0., 0., 0., 0., 1.,
        ];
        let mut overflow = Vec3::ZERO;
        let (mut carry, mut special) = (0., 0.);
        let (mut delta, mut turn) = (Vec3(4., 0., 0.), 2.);
        let saved = extract(
            &mut delta,
            &mut turn,
            &mut overflow,
            &mut carry,
            &mut special,
            &yaw,
            0.25,
        );
        assert_eq!((delta, turn), (Vec3::ZERO, 0.));
        assert_eq!((overflow, carry), (Vec3(0., 0., -3.), 1.5));
        // The outgoing clip is moving too. The saved motion gets added once.
        delta = Vec3(2., 0., 0.);
        turn = 0.75;
        restore(&mut delta, &mut turn, saved);
        assert_eq!((delta, turn), (Vec3(3., 0., 0.), 1.25));

        let mut next = Vec3::ZERO;
        let mut turn = 0.;
        let saved = extract(
            &mut next,
            &mut turn,
            &mut overflow,
            &mut carry,
            &mut special,
            &pitch,
            1.,
        );
        restore(&mut next, &mut turn, saved);
        let (mut center, mut world) = (Vec3::ZERO, Vec3::ZERO);
        world_motion(&pitch, &Vec3::UP, &next, &mut center, &mut world);
        assert_eq!(center, Vec3(0., 0., 1.));
        assert_eq!((world, turn), (Vec3(0., 0., -3.), 1.5));
        assert_eq!((overflow, carry), (Vec3::ZERO, 0.));
    }

    #[cfg_attr(test, test)]
    fn inverse_handles_nonunit_bases_and_singular_fallback() {
        let matrix = [
            2., 0., 0., 0., 0., 0., 4., 0., 0., -2., 0., 0., 4., 6., 8., 1.,
        ];
        let point = Vec3(1., 3., 4.);
        assert_eq!(inverse_transform(&matrix, transform(&matrix, point)), point);
        assert_eq!(inverse_transform(&[0.; 16], point), point);
    }

    #[cfg_attr(test, test)]
    fn special_turn_uses_last_request_but_accumulates_total_angle() {
        let (mut carry, mut special) = (0., 0.);
        add_rotation(&mut carry, &mut special, 0.25);
        add_rotation(&mut carry, &mut special, -0.75);
        assert_eq!((carry, special), (-0.5, -0.75));
        let identity = [
            1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
        ];
        let mut overflow = Vec3::ZERO;
        add_offset(&mut overflow, &Vec3::UP);
        let mut delta = Vec3(1., 0., 0.);
        let mut turn = 0.;
        let motion = extract(
            &mut delta,
            &mut turn,
            &mut overflow,
            &mut carry,
            &mut special,
            &identity,
            1.,
        );
        assert_eq!(motion.offset, Vec3(0.75_f32.cos(), 1., 0.75_f32.sin()));
        assert_eq!((motion.turn, special, carry), (-0.5, 0., 0.));
    }
}
