// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
// Rust port of Source/Asset/Asset/animation.cpp, Graphics/bonetransform.cpp
// and Math/{enginemath.h,quaternions.cpp} for Lichenthrope.

//! Keyframe sampling and skeletal animation layers. The native asset owns
//! the vectors. All transforms and weights are borrowed for one sample only.

#[cfg(test)]
use crate::movement::Quaternion;
use crate::movement::{BoneTransform, Vec3};
#[path = "clip_file.rs"]
pub(crate) mod clip_file;
#[path = "retarget.rs"]
pub(crate) mod retarget;

pub(crate) fn local(time: f32, length_ms: i32) -> f32 {
    time * length_ms as f32
}

pub(crate) fn normalized(local: f32, length_ms: i32) -> f32 {
    if length_ms == 0 {
        0.0
    } else {
        local / length_ms as f32
    }
}

pub(crate) fn period(length_ms: i32) -> f32 {
    length_ms as f32 / 1000.0
}

pub(crate) fn frequency(length_ms: i32) -> f32 {
    1.0 / period(length_ms)
}

pub fn spline(t: f32) -> [f32; 4] {
    let t2 = t * t;
    let t3 = t2 * t;
    [
        0.5 * (-t3 + 2.0 * t2 - t),
        0.5 * (3.0 * t3 - 5.0 * t2 + 2.0),
        0.5 * (-3.0 * t3 + 4.0 * t2 + t),
        0.5 * (t3 - t2),
    ]
}

#[derive(Debug, Default)]
pub(crate) struct Sample {
    pub frames: [usize; 4],
    pub interp: f32,
    pub weights: [f32; 4],
}

/// Select four keys in reverse search order. Reading the source times
/// in place keeps the hot path independent of the clip's storage format.
pub(crate) fn window(
    count: usize,
    read_time: impl Fn(usize) -> i32,
    local: f32,
    length_ms: i32,
    looping: bool,
    disable_interp: bool,
) -> Sample {
    if count == 0 {
        return Sample::default();
    }
    let time = |i| read_time(i) as f32;
    // Find the last frame at or before the playhead, including duplicate
    // timestamps. Assets do not have to place a key at time zero.
    let previous = (0..count)
        .rfind(|&i| time(i) <= local)
        .map_or(-1, |i| i as isize);
    let frames = std::array::from_fn(|i| {
        let index = previous + i as isize - 1;
        if looping {
            index.rem_euclid(count as isize) as usize
        } else {
            index.clamp(0, count as isize - 1) as usize
        }
    });

    let mut interp = 0.0;
    if frames[1] != frames[2] {
        let mut begin = time(frames[1]);
        let mut end = time(frames[2]);
        if begin > local {
            begin -= length_ms as f32;
        }
        if end < local {
            end += length_ms as f32;
        }
        // Same order as std::max(0, std::min(1, t)), even for coincident
        // endpoints at the loop seam, where 0/0 maps to the next key.
        let at = ((local - begin) / (end - begin)).min(1.0);
        interp = if at > 0.0 { at } else { 0.0 };
    }
    let weights = if disable_interp {
        interp = if interp < 0.5 { 0.0 } else { 1.0 };
        [0.0, 1.0 - interp, interp, 0.0]
    } else {
        spline(interp)
    };
    Sample {
        frames,
        interp,
        weights,
    }
}

fn mix(a: f32, b: f32, t: f32) -> f32 {
    a * (1.0 - t) + b * t
}

pub(crate) fn four(bones: &[BoneTransform; 4], weights: &[f32; 4]) -> BoneTransform {
    // Spline weights can be negative. Only blend while the running sum
    // is positive, in the original order, so intermediate rotations agree.
    let mut bone = BoneTransform::IDENTITY;
    let mut total = weights[0] + weights[1];
    if total > 0.0 {
        bone = bones[0].blend(bones[1], weights[1] / total);
    }
    for i in 2..4 {
        total += weights[i];
        if total > 0.0 {
            bone = bone.blend(bones[i], weights[i] / total);
        }
    }
    bone
}

pub(crate) struct Frame<'a> {
    pub bones: &'a [BoneTransform],
    pub inverse: &'a [BoneTransform],
    pub physics: &'a [f32],
    pub center: Vec3,
    pub rotation: f32,
}

#[derive(Clone, Copy)]
pub(crate) struct Pose<'a> {
    pub bones: &'a [BoneTransform],
    pub physics: &'a [f32],
}
pub(crate) struct PoseMut<'a> {
    pub bones: &'a mut [BoneTransform],
    pub physics: &'a mut [f32],
}

pub(crate) fn evaluate(
    sample: &Sample,
    frames: &[Frame<'_>; 4],
    parents: &[i32],
    output: PoseMut<'_>,
    center: &mut Vec3,
) -> f32 {
    let PoseMut {
        bones,
        physics: joints,
    } = output;
    for (i, bone) in bones.iter_mut().enumerate() {
        let parent = parents.get(i).and_then(|&id| usize::try_from(id).ok());
        let transforms = std::array::from_fn(|j| {
            let f = &frames[j];
            let child = f.bones.get(i).copied().unwrap_or(BoneTransform::IDENTITY);
            match parent.and_then(|p| f.inverse.get(p)) {
                Some(inverse) => inverse.compose(child),
                None => child,
            }
        });
        *bone = four(&transforms, &sample.weights);
    }
    for (i, weight) in joints.iter_mut().enumerate() {
        *weight = 0.0;
        for (frame, factor) in frames.iter().zip(sample.weights) {
            *weight += frame.physics.get(i).copied().unwrap_or(0.0) * factor;
        }
    }
    let t = sample.interp;
    *center = frames[1].center * (1.0 - t) + frames[2].center * t;
    mix(frames[1].rotation, frames[2].rotation, t)
}

pub(crate) fn interpolate(
    a: Pose<'_>,
    b: Pose<'_>,
    alpha: f32,
    additive: bool,
    output: PoseMut<'_>,
) {
    let PoseMut {
        bones,
        physics: joints,
    } = output;
    let weights_a = a.physics;
    let weights_b = b.physics;
    let pairs = a.bones.iter().zip(b.bones);
    for (i, (bone, (&left, &right))) in bones.iter_mut().zip(pairs).enumerate() {
        let amount = if additive {
            alpha * weights_b.get(i).copied().unwrap_or(1.0)
        } else {
            alpha
        };
        *bone = left.blend(right, amount);
    }

    // Only the physics weights clamp additive alpha. Missing entire tracks
    // fade from zero for additive layers and from one for ordinary crossfades.
    let (alpha, default) = if additive {
        (alpha.clamp(0.0, 1.0), 0.0)
    } else {
        (alpha, 1.0)
    };
    for (i, weight) in joints.iter_mut().enumerate() {
        *weight = match (weights_a.get(i), weights_b.get(i)) {
            (Some(&a), Some(&b)) if additive => {
                let scaled = b * alpha;
                if a < scaled { scaled } else { a }
            }
            (Some(&a), Some(&b)) => mix(a, b, alpha),
            (None, Some(&b)) if weights_a.is_empty() => mix(default, b, alpha),
            (Some(&a), None) if weights_b.is_empty() => mix(a, default, alpha),
            // Unequal nonempty tracks leave the tail initialized by resize().
            _ => continue,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(times: &[i32], local: f32, looping: bool, stepped: bool) -> Sample {
        window(times.len(), |i| times[i], local, 1000, looping, stepped)
    }

    #[test]
    fn clock_uses_milliseconds_and_a_zero_length_guard() {
        assert_eq!(normalized(8.0, 0), 0.0);
        assert_eq!(normalized(100.0, 400), 0.25);
        assert_eq!(frequency(400), 2.5);
        assert_eq!(local(0.25, 400), 100.0);
    }

    #[test]
    fn four_frame_window_wraps_at_the_loop_seam() {
        let times = [100, 300, 500, 900];
        let start = sample(&times, 0.0, true, false);
        let end = sample(&times, 1000.0, true, false);
        assert_eq!(start.frames, [2, 3, 0, 1]);
        assert_eq!(start.frames, end.frames);
        assert_eq!(start.interp, 0.5);
        assert_eq!(start.weights, [-0.0625, 0.5625, 0.5625, -0.0625]);
        assert_eq!(start.weights, end.weights);
        assert_eq!(sample(&times, 0.0, false, false).frames, [0, 0, 0, 1]);
        assert_eq!(sample(&times, 1000.0, false, false).frames, [2, 3, 3, 3]);
    }

    #[test]
    fn discrete_keys_and_duplicate_times_keep_source_tie_breaks() {
        let times = [0, 250, 250, 750, 1000];
        assert_eq!(sample(&times, 250.0, false, false).frames, [1, 2, 3, 4]);
        assert_eq!(
            sample(&times, 499.0, false, true).weights,
            [0.0, 1.0, 0.0, 0.0]
        );
        assert_eq!(
            sample(&times, 500.0, false, true).weights,
            [0.0, 0.0, 1.0, 0.0]
        );
        assert_eq!(sample(&times, 1000.0, true, false).interp, 1.0);
        assert_eq!(sample(&[100], 0.0, true, false).frames, [0; 4]);
    }

    fn translated(x: f32) -> BoneTransform {
        BoneTransform {
            origin: Vec3(x, 0.0, 0.0),
            ..BoneTransform::IDENTITY
        }
    }

    #[test]
    fn rotations_use_shortest_arc_and_preserve_nearly_parallel_scale() {
        let q = BoneTransform::IDENTITY.rotation;
        let opposite = Quaternion {
            axis: Vec3::ZERO,
            w: -1.0,
        };
        assert_eq!(q.slerp(opposite, 0.5), q);
        let near = Quaternion {
            axis: Vec3(0.01, 0.0, 0.0),
            w: 1.0,
        };
        assert_eq!(q.slerp(near, 0.5).axis.0, 0.005);
        let half_turn = Quaternion {
            axis: Vec3(0.0, 1.0, 0.0),
            w: 0.0,
        };
        let quarter = q.slerp(half_turn, 0.5);
        assert!((quarter.w - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-6);
        assert_eq!(quarter.w, quarter.axis.1);
    }

    #[test]
    fn sample_bones_relative_to_parents_but_keep_linear_center() {
        let bones = [translated(3.0), translated(4.0)];
        let inverse = [translated(-3.0)];
        let frames = std::array::from_fn(|i| Frame {
            bones: &bones,
            inverse: &inverse,
            physics: &[0.25],
            center: Vec3(i as f32, 0.0, 0.0),
            rotation: i as f32,
        });
        let mut center = Vec3::ZERO;
        let mut result = [BoneTransform::IDENTITY; 2];
        let mut physics = [0.0];
        let output = PoseMut {
            bones: &mut result,
            physics: &mut physics,
        };
        let s = sample(&[0, 100, 200, 300], 150.0, false, false);
        let turn = evaluate(&s, &frames, &[-1, 0], output, &mut center);
        assert_eq!(turn, 1.5);
        assert_eq!(center.0, 1.5);
        assert_eq!(physics, [0.25]);
        assert!((result[0].origin.0 - 3.0).abs() < 1e-6);
        assert!((result[1].origin.0 - 1.0).abs() < 1e-6);
    }

    #[test]
    fn additive_layers_clamp_physics_but_can_extrapolate_bones() {
        let left = [translated(0.0); 2];
        let right = [translated(2.0); 2];
        let a = Pose {
            bones: &left,
            physics: &[],
        };
        let b = Pose {
            bones: &right,
            physics: &[0.25],
        };
        let mut bones = left;
        let mut joints = [1.0];
        interpolate(
            a,
            b,
            2.0,
            true,
            PoseMut {
                bones: &mut bones,
                physics: &mut joints,
            },
        );
        assert_eq!(bones[0].origin.0, 1.0);
        assert_eq!(bones[1].origin.0, 4.0);
        assert_eq!(joints, [0.25]);
        interpolate(
            a,
            b,
            0.5,
            false,
            PoseMut {
                bones: &mut bones,
                physics: &mut joints,
            },
        );
        assert_eq!(bones[0].origin.0, 1.0);
        assert_eq!(joints, [0.625]);
    }
}
