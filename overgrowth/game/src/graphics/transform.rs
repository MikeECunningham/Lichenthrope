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
