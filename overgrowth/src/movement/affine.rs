// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
//! The engine's mat4 arithmetic, shared by the camera, skinning, animation,
//! ragdoll and prop code. Preserve rounding and signed zeros at bind poses.

use super::Vec3;
use std::array::from_fn;

pub type Matrix = [f32; 16];
pub const IDENTITY: Matrix = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

// Convert between authored and game axes. Overgrowth's vec4 * scalar
// scales xyz only, so the two homogeneous components swap without changing sign.
pub fn swap_axes(m: &mut Matrix, to_file: bool) {
    for i in 4..7 {
        (m[i], m[i + 4]) = if to_file {
            (-m[i + 4], m[i])
        } else {
            (m[i + 4], -m[i])
        };
    }
    m.swap(7, 11);
}

pub fn translated(mut m: Matrix, Vec3(x, y, z): Vec3) -> Matrix {
    m[12..15].copy_from_slice(&[x, y, z]);
    m
}

// Match the two fast paths in mat4::operator*. The last row may differ
// slightly from (0,0,0,1) after computing the full inverse of a bind pose.
pub fn product(a: &Matrix, b: &Matrix) -> Matrix {
    let affine = |m: &Matrix| m[3] == 0.0 && m[7] == 0.0 && m[11] == 0.0 && m[15] == 1.0;
    // Work by column so the compiler can multiply the four rows in
    // parallel. Keep the sum order and the two affine shortcuts exactly:
    // adding even a zero fourth product changes some signed zeros.
    let mut result = [0.0; 16];
    let right = affine(b);
    for (col, dst) in result.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let i = col * 4;
        let xyz: [f32; 4] = from_fn(|r| a[r] * b[i] + a[4 + r] * b[i + 1] + a[8 + r] * b[i + 2]);
        *dst = if !right {
            from_fn(|r| xyz[r] + a[12 + r] * b[i + 3])
        } else if col == 3 {
            from_fn(|r| xyz[r] + a[12 + r])
        } else {
            xyz
        };
    }
    if affine(a) {
        for i in [3, 7, 11, 15] {
            result[i] = b[i];
        }
    }
    result
}

pub fn point(m: &Matrix, Vec3(x, y, z): Vec3) -> Vec3 {
    let row = |i: usize| m[i] * x + m[i + 4] * y + m[i + 8] * z + m[i + 12];
    Vec3(row(0), row(1), row(2))
}

// Match mat4::GetInverseTranspose, including products with the bottom row:
// simplifying those to zero changes signed zeros at axis-aligned viewpoints.
fn cofactor_row(
    [a, b, c, d]: [f32; 4],
    [e, f, g, h]: [f32; 4],
    [i, j, k, l]: [f32; 4],
) -> [f32; 4] {
    [
        g * l * b + h * j * c + f * k * d - h * k * b - f * l * c - g * j * d,
        h * k * a + e * l * c + g * i * d - g * l * a - h * i * c - e * k * d,
        f * l * a + h * i * b + e * j * d - h * j * a - e * l * b - f * i * d,
        g * j * a + e * k * b + f * i * c - f * k * a - g * i * b - e * j * c,
    ]
}

pub fn inverse_view(view: Matrix) -> Matrix {
    let (cols, _) = view.as_chunks::<4>();
    let [a, b, c, d, e, f, g, h, i, j, k, l, ..] = view;
    let rows = [
        cofactor_row(cols[1], cols[2], cols[3]),
        cofactor_row(cols[0], cols[3], cols[2]),
        cofactor_row(cols[3], cols[0], cols[1]),
        // The native fourth row sums the same products in a different order.
        [
            b * h * k + c * f * l + d * g * j - b * g * l - c * h * j - d * f * k,
            a * g * l + c * h * i + d * e * k - a * h * k - c * e * l - d * g * i,
            a * h * j + b * e * l + d * f * i - a * f * l - b * h * i - d * e * j,
            a * f * k + b * g * i + c * e * j - a * g * j - b * e * k - c * f * i,
        ],
    ];
    let [x, y, z, w] = rows[0];
    let det = a * x + b * y + c * z + d * w;
    if det == 0.0 {
        return IDENTITY;
    }
    let mut inverse: Matrix = from_fn(|index| rows[index % 4][index / 4]);
    if det != 1.0 {
        let reciprocal = 1.0 / det;
        inverse = inverse.map(|v| v * reciprocal);
    }
    inverse
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn column_product_matches_scalar_affine_and_projective_paths_bit_for_bit() {
        // Include negative zeros and near-affine transforms. They reach both
        // animation and the fixed-step physics witness.
        let a = [
            0.0, 0.5, -1., -0., 2., -1., -0., 0., -4., 7.1, -0., 0., -0., 0., 0., 1.,
        ];
        let b = [
            -0., 2., 0., 0., 1., -1., -0., -0., 3., -0., 9., 0., 3.8, -0., 7., 1.,
        ];
        for left in [false, true] {
            for right in [false, true] {
                let (mut a, mut b) = (a, b);
                if !left {
                    a[15] = 1. + f32::EPSILON;
                }
                if !right {
                    b[7] = f32::EPSILON;
                }
                let expected: Matrix = from_fn(|i| {
                    let row = i % 4;
                    let col = i - row;
                    if row == 3 && left {
                        return b[i];
                    }
                    let xyz = a[row] * b[col] + a[4 + row] * b[col + 1] + a[8 + row] * b[col + 2];
                    if !right {
                        xyz + a[12 + row] * b[col + 3]
                    } else if col == 12 {
                        xyz + a[12 + row]
                    } else {
                        xyz
                    }
                });
                assert_eq!(
                    product(&a, &b).map(f32::to_bits),
                    expected.map(f32::to_bits)
                );
            }
        }
    }
}
