// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
// Rust port of Source/Asset/Asset/syncedanimation.cpp for Lichenthrope.

//! Sampling and timing for XML animation groups. Each child can itself be a
//! group. The engine owns the sorted assets and named blend map. A recursive
//! sample has its own borrowed input and output, with no shared scratch state.

const UNSET: f32 = -1.0;

#[derive(Clone, Copy)]
pub struct Track {
    pub coordinate: f32,
    pub ground_speed: f32,
    pub run_bounce: f32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pair {
    pub first: i32,
    pub second: i32,
}

pub struct Sample {
    pub pair: Pair,
    pub weight: f32,
    pub clear_center: bool,
}

pub struct Merge {
    pub weight: f32,
    pub retarget_first: bool,
    pub retarget_second: bool,
    pub retargeted: bool,
}

// Read through the owning clip. A nested animation can evaluate another
// group on the same thread without overwriting its parent’s selection.
pub struct Group<F> {
    pub count: usize,
    pub read: F,
}

impl<F: Fn(usize) -> Track> Group<F> {
    fn track(&self, index: usize) -> Track {
        (self.read)(index)
    }
    pub fn pair(&self, coordinate: f32) -> Pair {
        // This is a strict comparison. At an exact upper key, still sample
        // both neighbors with weight 1. The first key alone has no predecessor.
        let mut first = -1;
        for i in 0..self.count {
            if coordinate > self.track(i).coordinate {
                first = i as i32;
            }
        }
        Pair {
            first: first.max(0),
            second: (first + 1).min(self.count as i32 - 1),
        }
    }

    pub fn weight(&self, pair: Pair, coordinate: f32) -> f32 {
        if pair.first == pair.second
            || pair.first as usize >= self.count
            || pair.second as usize >= self.count
        {
            return 0.0;
        }
        let a = self.track(pair.first as usize).coordinate;
        let b = self.track(pair.second as usize).coordinate;
        if a == b {
            0.0
        } else {
            (coordinate - a) / (b - a)
        }
    }

    pub fn nearest(&self, coordinate: f32) -> Option<usize> {
        let mut closest = None;
        let mut distance = 0.0;
        for i in 0..self.count {
            let delta = (coordinate - self.track(i).coordinate).abs();
            if closest.is_none() || delta < distance {
                closest = Some(i);
                distance = delta;
            }
        }
        closest
    }

    pub fn nearest_index(&self, coordinate: f32) -> u32 {
        self.nearest(coordinate).map_or(u32::MAX, |i| i as u32)
    }

    pub fn sample(&self, coordinate: f32, overshoot: bool, in_air: bool) -> Sample {
        let mut pair = self.pair(coordinate);
        // Extrapolation is for poses only. Cadence still uses the nearest
        // endpoint when the requested coordinate falls outside the key range.
        if overshoot && self.count > 1 && pair.first == pair.second {
            if pair.first == 0 {
                pair.second = 1;
            } else {
                pair.first -= 1;
            }
        }
        Sample {
            pair,
            weight: self.weight(pair, coordinate),
            clear_center: in_air,
        }
    }

    pub fn frequency(
        &self,
        coordinate: f32,
        speed: Option<f32>,
        inferred_ground: impl Fn(usize) -> f32,
        frequency: impl Fn(usize) -> f32,
    ) -> f32 {
        if self.count == 0 {
            return 0.0;
        }
        let pair = self.pair(coordinate);
        let weight = self.weight(pair, coordinate);
        let (first, second) = (pair.first as usize, pair.second as usize);
        let ground = |index| {
            let authored = self.track(index).ground_speed;
            if authored == UNSET {
                inferred_ground(index)
            } else {
                authored
            }
        };
        let ground_a = ground(first);
        let ground_b = ground(second);
        // The source checks the first track for *both* multipliers. Preserve
        // this for nested groups with mixed authored and inferred stride speeds.
        let scale = self.track(first).ground_speed != UNSET;
        let multiplier = |ground| {
            if scale {
                ground_speed(speed) / ground
            } else {
                1.0
            }
        };
        let a = frequency(first) * multiplier(ground_a);
        let b = frequency(second) * multiplier(ground_b);
        a * (1.0 - weight) + b * weight
    }

    pub fn active(&self, coordinate: f32, mut child: impl FnMut(usize) -> i32) -> i32 {
        let Some(active) = self.nearest(coordinate) else {
            return -1;
        };
        // Recursing into preceding groups advances the event cursor by their
        // number of leaves, which need not equal the parent track index.
        for index in 0..active {
            child(index);
        }
        child(active)
    }
}

pub fn ground_speed(speed: Option<f32>) -> f32 {
    speed.unwrap_or(0.5)
}

pub fn period(frequency: f32) -> f32 {
    1.0 / frequency
}

pub fn merge(
    weight: f32,
    disable_mix: bool,
    same_path: bool,
    first_ready: bool,
    second_ready: bool,
) -> Merge {
    Merge {
        weight: if disable_mix {
            (weight + 0.5).floor()
        } else {
            weight
        },
        retarget_first: !same_path && !first_ready,
        retarget_second: !same_path && !second_ready,
        retargeted: !same_path,
    }
}

pub struct Playback {
    pub time: f32,
    pub override_time: Option<f32>,
    pub disable_modifiers: bool,
}

/// The child animation has its own local clock. In particular the jump
/// clip carrying up_coord samples the vertical phase instead of game time.
/// Only call the recursive frequency and speed lookups for bouncing clips.
pub fn read(
    track: Track,
    playback: Playback,
    sample: impl FnOnce(f32) -> f32,
    frequency: impl FnOnce() -> f32,
    ground: impl FnOnce() -> Option<f32>,
    gravity: impl FnOnce() -> f32,
) -> f32 {
    let mut phase = playback.override_time.unwrap_or(playback.time);
    let center_y = sample(phase);
    if track.run_bounce == UNSET || playback.disable_modifiers {
        return center_y;
    }
    let mut speed = frequency();
    if track.ground_speed != UNSET {
        speed *= ground_speed(ground()) / track.ground_speed;
    }
    if speed < 2.0 {
        speed = 2.0;
    }
    let gravity = gravity();
    let half_stride = (1.0 / speed) * 0.5;
    let launch = -half_stride * gravity;
    if phase > 0.5 {
        phase -= 0.5;
    }
    let t = phase / speed;
    center_y + (launch * t + t * t * gravity) * track.run_bounce
}

#[doc(hidden)]
pub use tests::CHECKS;
mod tests {
    crate::diagnostics::suite!(
        "Pose",
        exact_keys_ties_and_extrapolation_follow_the_authored_order,
        duplicate_coordinates_and_empty_groups_avoid_invalid_track_reads,
        mixing_retargets_only_different_source_skeletons,
        jump_can_sample_vertical_phase_without_advancing_the_tuck,
        running_bounce_has_two_strides_per_loop_and_clamps_low_speeds,
        first_track_controls_stride_scaling_for_both_children,
        active_animation_advances_past_every_leaf_of_the_preceding_group,
    );
    use super::*;
    fn track(coordinate: f32, ground_speed: f32) -> Track {
        Track {
            coordinate,
            ground_speed,
            run_bounce: UNSET,
        }
    }

    fn group(tracks: &[Track]) -> Group<impl Fn(usize) -> Track + '_> {
        Group {
            count: tracks.len(),
            read: |i| tracks[i],
        }
    }

    #[cfg_attr(test, test)]
    fn exact_keys_ties_and_extrapolation_follow_the_authored_order() {
        let keys = [track(0., UNSET), track(1.5, 2.2), track(5.5, 4.)];
        let group = group(&keys);
        let first = group.sample(0., false, false);
        assert_eq!(
            first.pair,
            Pair {
                first: 0,
                second: 0
            }
        );
        let walk = group.sample(1.5, false, false);
        assert_eq!(
            walk.pair,
            Pair {
                first: 0,
                second: 1
            }
        );
        assert_eq!(walk.weight, 1.);
        assert_eq!(group.nearest_index(3.5), 1);
        let low = group.sample(-0.75, true, false);
        assert_eq!(
            low.pair,
            Pair {
                first: 0,
                second: 1
            }
        );
        assert_eq!(low.weight, -0.5);
        let high = group.sample(6.5, true, false);
        assert_eq!(
            high.pair,
            Pair {
                first: 1,
                second: 2
            }
        );
        assert_eq!(high.weight, 1.25);
        assert_eq!(
            group.pair(6.5),
            Pair {
                first: 2,
                second: 2
            }
        );
    }

    #[cfg_attr(test, test)]
    fn duplicate_coordinates_and_empty_groups_avoid_invalid_track_reads() {
        let duplicate = [track(1., 2.), track(1., 3.)];
        let at = group(&duplicate).sample(1., true, false);
        assert_eq!(at.weight, 0.);
        let empty = group(&[]);
        assert_eq!(
            empty.pair(0.),
            Pair {
                first: 0,
                second: -1
            }
        );
        assert_eq!(empty.nearest_index(0.), u32::MAX);
        let one = [track(1., 1.)];
        let at = group(&one).sample(4., true, false);
        assert_eq!(
            at.pair,
            Pair {
                first: 0,
                second: 0
            }
        );
    }

    #[cfg_attr(test, test)]
    fn mixing_retargets_only_different_source_skeletons() {
        let mode = merge(0.5, true, false, true, false);
        assert_eq!(mode.weight, 1.);
        assert!(mode.retargeted && !mode.retarget_first && mode.retarget_second);
        let mode = merge(-0.5, true, true, false, false);
        assert_eq!(mode.weight, 0.);
        assert!(!mode.retargeted && !mode.retarget_first && !mode.retarget_second);
        let mode = merge(1.25, false, false, false, false);
        assert_eq!(mode.weight, 1.25);
        assert!(mode.retarget_first && mode.retarget_second);
    }

    fn height_for(track: Track, time: f32, phase: Option<f32>, disabled: bool) -> f32 {
        read(
            track,
            Playback {
                time,
                override_time: phase,
                disable_modifiers: disabled,
            },
            |t| t,
            || 2.,
            || Some(8.),
            || -16.,
        )
    }

    #[cfg_attr(test, test)]
    fn jump_can_sample_vertical_phase_without_advancing_the_tuck() {
        let clips = [track(0., UNSET), track(1., UNSET)];
        let sample = group(&clips).sample(0.95, false, true);
        assert!(sample.clear_center);
        assert_eq!(sample.weight, 0.95);
        assert_eq!(height_for(clips[0], 0.8, Some(0.), false), 0.);
        assert_eq!(height_for(clips[1], 0.8, None, false), 0.8);
    }

    #[cfg_attr(test, test)]
    fn running_bounce_has_two_strides_per_loop_and_clamps_low_speeds() {
        let mut run = track(5.5, 4.);
        run.run_bounce = 0.5;
        let height = |clip, time, off| height_for(clip, time, None, off);
        // 2 cycles/s scaled by 8/4. Both steps meet the ground at half time.
        assert_eq!(height(run, 0.25, false), 0.25 + 0.03125);
        assert_eq!(height(run, 0.75, false), 0.75 + 0.03125);
        assert_eq!(height(run, 0.5, false), 0.5);
        assert_eq!(height(run, 0.25, true), 0.25);
        run.ground_speed = 32.;
        assert_eq!(height(run, 0.25, false), 0.25 + 0.125);
    }

    #[cfg_attr(test, test)]
    fn first_track_controls_stride_scaling_for_both_children() {
        let freq = |a, b| {
            let tracks = [track(0., a), track(1., b)];
            group(&tracks).frequency(0.5, Some(8.), |_| 4., |i| if i == 0 { 2. } else { 4. })
        };
        assert_eq!(freq(UNSET, 2.), 3.);
        assert_eq!(freq(2., UNSET), 8.);
        assert_eq!(period(freq(2., UNSET)), 0.125);
        assert_eq!(ground_speed(None), 0.5);
        assert_eq!(ground_speed(Some(0.)), 0.);
    }

    #[cfg_attr(test, test)]
    fn active_animation_advances_past_every_leaf_of_the_preceding_group() {
        let tracks = [track(0., UNSET), track(1., UNSET), track(2., UNSET)];
        let mut cursor = 5;
        let active = group(&tracks).active(1.1, |index| {
            let previous = cursor;
            cursor += if index == 0 { 2 } else { 1 };
            previous
        });
        assert_eq!(active, 7);
        assert_eq!(cursor, 8);
    }
}
