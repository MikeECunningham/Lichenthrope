// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
//! Accumulate sparse body and UV offsets in the original channel order before
//! GPU skinning. A fur mesh can duplicate vertices with different UV seams.

/// One indexed expression in a character snapshot. The packet codec
/// writes only these three fields, never the alignment bytes.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Morph {
    pub index: u8,
    pub display: f32,
    pub modifier: f32,
}

const _: () = {
    assert!(size_of::<Morph>() == 12);
    assert!(std::mem::offset_of!(Morph, display) == 4);
    assert!(std::mem::offset_of!(Morph, modifier) == 8);
};

/// Dirty deltas accumulate against the last published value, not the last
/// animation sample. A series of small changes will eventually be visible.
pub(crate) fn changed(last: [f32; 2], next: [f32; 2]) -> bool {
    (next[0] - last[0]).abs() > 1.0e-4 || (last[1] - next[1]).abs() > 1.0e-4
}

pub(crate) struct Channel<'a> {
    pub values: &'a [f32],
    pub indices: &'a [i32],
}
pub(crate) struct Source<'a> {
    pub uv: Channel<'a>,
    pub position: Channel<'a>,
    pub weight: f32,
}

pub(crate) fn active(weight: f32, anim: f32, script: f32, influence: f32) -> bool {
    weight > 0.0 || (anim > 0.0 && influence < 1.0) || (script > 0.0 && influence > 0.0)
}

fn add<const N: usize>(target: &mut [[f32; N]], source: &Channel<'_>, weight: f32) {
    let Channel { values, indices } = *source;
    for &id in indices {
        let i = id as usize;
        if i >= values.len() / N {
            continue;
        }
        if let Some(vertex) = target.get_mut(i) {
            for (dst, value) in vertex.iter_mut().zip(&values[i * N..i * N + N]) {
                *dst += value * weight;
            }
        }
    }
}

pub(crate) fn accumulate(
    uv: &mut [[f32; 2]],
    vertices: &mut [[f32; 3]],
    sources: &[Source<'_>],
    fur: &mut [[f32; 3]],
    ids: &[i32],
) {
    if vertices.is_empty() {
        return;
    }
    uv.fill([0.; 2]);
    vertices.fill([0.; 3]);
    for source in sources {
        add(uv, &source.uv, source.weight);
        add(vertices, &source.position, source.weight);
    }
    for (out, &id) in fur.iter_mut().zip(ids) {
        *out = vertices.get(id as usize).copied().unwrap_or_default();
    }
}

pub(crate) struct Pose {
    pub weight: f32,
    pub display: f32,
    pub alpha: f32,
    pub start: i32,
    pub end: i32,
}

#[allow(clippy::manual_clamp)] // Input NaNs map to zero in the simulation.
pub(crate) fn mix(anim: f32, script: f32, weight: f32, limit: bool) -> f32 {
    let value = anim * (1.0 - weight) + script * weight;
    if limit {
        value.max(0.0).min(1.0)
    } else {
        value
    }
}

#[allow(clippy::manual_clamp)] // The display path applies min before max, giving one on NaN.
pub(crate) fn pose(old: f32, weight: f32, t: f32, count: i32, remote: Option<f32>) -> Pose {
    // A remote rig may be waiting for its first local animation tick.
    let t = if t.is_finite() { t.clamp(0., 1.) } else { 1. };
    let interp = mix(old, weight, t, false) * count.max(1) as f32;
    let display = interp.min(1.0).max(0.0);
    let local = (interp - 1.0).max(0.0);
    let last = (count - 1).max(0);
    // Use the same sample for the expression keys and the fraction between them.
    let value = remote.unwrap_or(local).max(0.).min(last as f32);
    let start = value as i32;
    let alpha = value - start as f32;
    let end = (start + 1).min(last);
    Pose {
        weight: value,
        display,
        alpha,
        start,
        end,
    }
}

// The final key may be both inputs. Copy the exact endpoint when
// possible so an unused NaN cannot propagate via multiplication by zero.
pub(crate) fn blend<const N: usize>(
    out: &mut [f32],
    a: &[f32],
    b: &[f32],
    modified: &[i32],
    weight: f32,
) {
    let count = out.len().min(a.len()).min(b.len());
    let width = N;
    for &index in modified {
        let i = index as usize;
        if i >= count / width {
            continue;
        }
        let range = i * width..i * width + width;
        if weight == 0.0 || weight == 1.0 {
            let source = if weight == 0.0 { a } else { b };
            out[range.clone()].copy_from_slice(&source[range]);
        } else {
            for j in range {
                out[j] = a[j] * (1.0 - weight) + b[j] * weight;
            }
        }
    }
}

#[doc(hidden)]
pub use tests::CHECKS;
mod tests {
    use super::*;
    crate::diagnostics::suite!(
        "Morph animation",
        remote_morph_selects_both_keys_and_their_fraction,
        fur_copies_combined_body_offsets_at_seams_and_channels_reset_each_frame,
        script_blend_keeps_simulation_and_display_clamp_order,
        updates_accumulate_below_wire_threshold,
    );
    #[cfg_attr(test, test)]
    fn updates_accumulate_below_wire_threshold() {
        assert!(!changed([0.; 2], [1.0e-4, 1.0e-4]));
        assert!(changed([0.; 2], [0.00011, 0.0]));
        assert!(changed([0.; 2], [0.0, 0.00011]));
        let mut previous = [0.; 2];
        let mut changes = Vec::new();
        for i in 1..=5 {
            let next = [0.0, i as f32 * 0.00006];
            if changed(previous, next) {
                changes.push(i);
                previous = next;
            }
        }
        assert_eq!(changes, [2, 4]);
    }
    fn channel<'a>(values: &'a [f32], indices: &'a [i32]) -> Channel<'a> {
        Channel { values, indices }
    }
    #[cfg_attr(test, test)]
    fn script_blend_keeps_simulation_and_display_clamp_order() {
        assert_eq!(mix(f32::NAN, 0., 1., true), 0.);
        assert_eq!(pose(f32::NAN, 0., 1., 0, None).display, 1.);
        assert!(!active(0., 0., 1., 0.));
        assert!(active(0., 1., 0., 0.));
    }
    #[cfg_attr(test, test)]
    fn remote_morph_selects_both_keys_and_their_fraction() {
        let result = pose(0.25, 0.5, 0.5, 4, Some(2.25));
        assert_eq!(
            (result.start, result.end, result.weight, result.alpha),
            (2, 3, 2.25, 0.25)
        );
        let a = [0.0, 1.0, 2.0, 3.0];
        let b = [1.0, 2.0, 3.0, 4.0];
        let mut out = [-1.0; 4];
        let indices = [1, -1, 2];
        blend::<2>(&mut out, &a, &b, &indices, result.alpha);
        assert_eq!(out, [-1.0, -1.0, 2.25, 3.25]);
        for t in [f32::INFINITY, f32::NAN, -2., 100.] {
            let sample = pose(0., 1., t, 4, Some(1.75));
            assert_eq!((sample.start, sample.end, sample.alpha), (1, 2, 0.75));
            let end = pose(0., 1., t, 4, Some(32.767));
            assert_eq!((end.start, end.end, end.alpha), (3, 3, 0.));
        }
        assert_eq!(mix(1.25, 0.75, 0.25, true), 1.0);
    }
    #[cfg_attr(test, test)]
    fn fur_copies_combined_body_offsets_at_seams_and_channels_reset_each_frame() {
        let mut uv = [[7.; 2]; 2];
        let mut body = [[7.; 3]; 2];
        let mut fur = [[7.; 3]; 3];
        let mapping = [1, 0, 1];
        let first = [0., 0., 0., 1., 2., 3.];
        let last = [0., 0., 0., 2., 2., 2.];
        let coords = [1., 4.];
        let ids = [1, -1, 3];
        let sources = [
            Source {
                uv: channel(&coords, &[0]),
                position: channel(&first, &ids),
                weight: 0.5,
            },
            Source {
                uv: channel(&[], &[]),
                position: channel(&last, &ids),
                weight: 0.25,
            },
        ];
        accumulate(&mut uv, &mut body, &sources, &mut fur, &mapping);
        assert_eq!(uv, [[0.5, 2.], [0., 0.]]);
        assert_eq!(body, [[0.; 3], [1., 1.5, 2.]]);
        assert_eq!(fur, [body[1], body[0], body[1]]);
    }
}
