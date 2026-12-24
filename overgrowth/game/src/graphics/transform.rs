//! Column-major operations shared by the display passes and the math adapters.
//! Keep the original product order and affine fast paths.
// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
#![forbid(unsafe_code)]
use std::array::from_fn;
pub(crate) type M = [f32; 16];
pub(crate) type V = [f32; 3];
pub(crate) type V4 = [f32; 4];
pub(crate) fn identity() -> M {
    from_fn(|i| if i % 5 == 0 { 1. } else { 0. })
}
pub(crate) fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub(crate) fn column(m: &M, c: usize) -> V {
    from_fn(|i| m[c * 4 + i])
}
pub(crate) fn row(m: &M, r: usize) -> V {
    from_fn(|i| m[r + 4 * i])
}
pub(crate) fn affine(m: &M) -> bool {
    m[3] == 0. && m[7] == 0. && m[11] == 0. && m[15] == 1.
}
pub(crate) fn multiply(a: &M, b: &M) -> M {
    let left = affine(a);
    let right = affine(b);
    from_fn(|i| {
        let (r, c) = (i % 4, i / 4);
        if left && r == 3 {
            return if !right {
                b[i]
            } else if c == 3 {
                1.
            } else {
                0.
            };
        }
        let v = dot(row(a, r), column(b, c));
        if !right {
            v + a[12 + r] * b[4 * c + 3]
        } else if c == 3 {
            v + a[12 + r]
        } else {
            v
        }
    })
}
pub(crate) fn point(out: &mut V4, m: &M, v: &V4) {
    let is_affine = affine(m);
    *out = from_fn(|i| {
        if i == 3 && is_affine {
            v[3]
        } else {
            dot(row(m, i), [v[0], v[1], v[2]]) + m[i + 12] * v[3]
        }
    });
}

/// Reject a rigid item only if its entire sphere is outside a side plane.
/// Test in model space so mirroring, scale and shear keep conservative
/// bounds. Leave the near/far clip convention to the display backend.
pub(crate) fn outside_item(view: &M, model: &M, center: V, radius: f32) -> bool {
    if !affine(model) || !radius.is_finite() || radius <= 0.0 {
        return false;
    }
    let clip = multiply(view, model);
    let r = radius + 0.05;
    for axis in 0..2 {
        for sign in [-1.0, 1.0] {
            // Keep a margin for projection jitter and rounding near the edge.
            let component = |i: usize| clip[i + 3] * 1.02 + sign * clip[i + axis];
            let plane = [component(0), component(4), component(8)];
            let d = dot(plane, center) + component(12);
            if d < 0.0 && d * d > r * r * dot(plane, plane) {
                return true;
            }
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn item_bounds_follow_the_model_and_keep_blade_tips() {
        let mut model = identity();
        model[12] = 2.0;
        let outside = |m: &M, r| outside_item(&identity(), m, [0.0; 3], r);
        assert!(outside(&model, 0.5));
        assert!(!outside(&model, 0.95));
        assert!(!outside_item(&identity(), &model, [-1.2, 0.0, 0.0], 0.1));
        model[0] = -3.0;
        assert!(!outside(&model, 0.5));
        model[0] = 1.0;
        model[4] = 3.0;
        assert!(!outside(&model, 0.5));
        assert!(!outside(&model, 0.0));
        assert!(!outside(&model, f32::NAN));
        model[7] = 0.4;
        assert!(!outside(&model, 0.1));
    }

    #[test]
    fn the_same_item_can_be_visible_in_a_second_view() {
        let mut view = identity();
        view[11] = -1.0;
        view[15] = 0.0;
        let outside = |v: &M, p| outside_item(v, &identity(), p, 0.2);
        assert!(outside(&view, [0.0, 0.0, 5.0]));
        assert!(outside(&view, [0.0, 6.0, -5.0]));
        assert!(!outside(&view, [0.0, 5.2, -5.0]));
        view[5] = 0.5;
        assert!(!outside(&view, [0.0, 6.0, -5.0]));
    }
}
