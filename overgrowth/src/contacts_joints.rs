// Port of the joint setup in Overgrowth Source/Physics/bulletworld.cpp.
// Copyright 2022 Wolfire Games LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

/*
Bullet Continuous Collision Detection and Physics Library
Copyright (c) 2003-2006 Erwin Coumans  http://continuousphysics.com/Bullet/

This software is provided 'as-is', without any express or implied warranty.
In no event will the authors be held liable for any damages arising from the use of this software.
Permission is granted to anyone to use this software for any purpose,
including commercial applications, and to alter it and redistribute it freely,
subject to the following restrictions:

1. The origin of this software must not be misrepresented; you must not claim that you wrote the original software. If you use this software in a product, an acknowledgment in the product documentation would be appreciated but is not required.
2. Altered source versions must be plainly marked as such, and must not be misrepresented as being the original software.
3. This notice may not be removed or altered from any source distribution.
*/

//! Game joint frames, pivots, angular limits and torque. Includes altered
//! scalar Bullet transform and angle operations. The game owns the actual
//! constraints, activation and removal from the dynamics world.

#![cfg_attr(feature = "game", forbid(unsafe_code))]

#[cfg(not(feature = "game"))]
#[path = "contacts_joints_reference.rs"]
mod reference;

#[path = "game_bodies.rs"]
pub(super) mod game_bodies;

use super::collision::{cross, dot, normalize, sub};
use super::dynamics::{
    Basis, Matrix, Transform, V, Vector, add, apply, inverse, multiply, rows, scale, transpose,
};
use super::scalar;
use std::f32::consts::{PI, TAU};

const IDENTITY: Matrix = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];

fn pivot(t: &Transform, point: V) -> V {
    let rotation = transpose(rows(&t.basis));
    // The two dot products round separately in t.inverse() * point.
    let translation = apply(rotation, t.origin.xyz.map(|p| -p));
    add(apply(rotation, point), translation)
}

fn frame(t: &Transform, point: V, basis: Matrix) -> Transform {
    Transform {
        basis: multiply(transpose(rows(&t.basis)), basis).map(Vector::new),
        origin: Vector::new(pivot(t, point)),
    }
}

pub fn ball_joint(a: &Transform, b: &Transform, anchor: Option<&V>) -> (Vector, Vector, f32) {
    let point = anchor
        .copied()
        .unwrap_or_else(|| scale(add(a.origin.xyz, b.origin.xyz), 0.5));
    let out_a = Vector::new(pivot(a, point));
    let out_b = Vector::new(pivot(b, point));
    // Only null constraints use this clamp. Ball joints keep Bullet defaults.
    let result = if anchor.is_none() { 0.000001 } else { 0.0 };
    (out_a, out_b, result)
}

pub fn hinge_joint(t: &Transform, anchor: &V, axis: &V) -> (Vector, Vector) {
    let out_point = Vector::new(pivot(t, *anchor));
    let out_axis = Vector::new(apply(transpose(rows(&t.basis)), *axis));
    (out_point, out_axis)
}

pub fn hinge_range(angle: f32, low: f32, high: f32) -> [f32; 2] {
    [low + angle, high + angle]
}

pub fn fixed_basis(columns: &Basis) -> Basis {
    // OpenGL storage is column-major. Taking the inverse of the resulting
    // transform transposes its basis back. Leave the old frame origin alone.
    multiply(rows(columns), IDENTITY).map(Vector::new)
}

fn unit(v: V) -> V {
    scale(v, 1.0 / scalar::sqrt(dot(v, v)))
}

pub fn joint_frames(
    a: &Transform,
    b: &Transform,
    anchor: &V,
    parent: Option<&V>,
    child: Option<&V>,
) -> (Transform, Transform) {
    let columns = match (parent, child) {
        (Some(parent), Some(child)) => {
            let x = unit(*parent);
            let y = unit(*child);
            // AddAngularStop uses only its first two axes. The cross product
            // is deliberately left at its original length.
            [x, y, cross(x, y)]
        }
        _ => {
            let z = [1., 0., 0.];
            let y = [0., 0., 1.];
            [cross(y, z), y, z]
        }
    };
    let basis = transpose(columns);
    let out_a = frame(a, *anchor, basis);
    let out_b = frame(b, *anchor, basis);
    (out_a, out_b)
}

pub fn angle_axes(display: &V, anchor: &V) -> Matrix {
    // Game vec3 normalization uses component-wise division, including a
    // zero-length check, before Bullet normalizes the two supplied axes.
    let axis = normalize(sub(*display, *anchor));
    let right = normalize(cross(axis, [0.0001, 1.0001, 0.000003]));
    let up = normalize(cross(axis, right));
    [axis, normalize(cross(axis, up)), up]
}

pub fn torque(a: &Basis, b: &Basis, axis: &V, amount: f32) -> (Vector, Vector) {
    // The original torque path uses the true matrix inverse on each body.
    // The native Linux build negates the product for body B. Keep that
    // sign operation even when coincident axes produced an undefined torque.
    let torque = scale(*axis, amount);
    let out_a = Vector::new(apply(inverse(rows(a)), torque));
    let out_b = Vector::new(apply(inverse(rows(b)), torque.map(|x| -x)));
    (out_a, out_b)
}

pub fn anchor(t: &Transform, local: &V) -> V {
    add(apply(rows(&t.basis), *local), t.origin.xyz)
}

fn wrap(angle: f32) -> f32 {
    let a = scalar::fmod(angle, TAU);
    if a < -PI {
        a + TAU
    } else if a > PI {
        a - TAU
    } else {
        a
    }
}

pub fn angular_limits(low: &V, high: &V) -> [V; 2] {
    [low.map(wrap), high.map(wrap)]
}

pub fn twist(current: f32, delta: f32, low: &V, high: &V) -> [V; 2] {
    let angle = current + delta;
    let mut bounds = [*low, *high];
    for bound in &mut bounds {
        bound[0] = angle;
        *bound = bound.map(wrap);
    }
    bounds
}

pub fn joint_strength(strength: f32) -> [f32; 2] {
    [0.2 * strength, 1.0 - strength]
}

pub fn drag_joint(t: &Transform, from: &V, to: &V, temporary: bool) -> (Vector, Vector, [f32; 2]) {
    let local = Vector::new(pivot(t, *from));
    let target = Vector::new(*to);
    // Persistent constraints retain their constructor's tau.
    let settings = if temporary { [3., 0.001] } else { [0.5, 0.] };
    (local, target, settings)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TURN: Matrix = [[0., -1., 0.], [1., 0., 0.], [0., 0., 1.]];

    fn body(basis: Matrix, origin: V) -> Transform {
        Transform {
            basis: basis.map(Vector::new),
            origin: Vector::new(origin),
        }
    }

    #[test]
    fn hinge_axis_excludes_translation_and_local_pivots_reconstruct_the_anchor() {
        let a = body(TURN, [3., 1., 2.]);
        let b = body(IDENTITY, [5., 7., 0.]);
        let world = [4., 5., 7.];
        let (pa, pb, clamp) = ball_joint(&a, &b, Some(&world));
        assert_eq!(clamp, 0.);
        assert_eq!(pa.xyz, [4., -1., 5.]);
        assert_eq!(pb.xyz, [-1., -2., 7.]);

        let (pa, axis) = hinge_joint(&a, &world, &[1., 0., 0.]);
        assert_eq!(axis.xyz, [0., -1., 0.]);
        let anchor = anchor(&a, &pa.xyz);
        assert_eq!(anchor, world);

        let (pa, pb, clamp) = ball_joint(&a, &b, None);
        assert_eq!(clamp, 0.000001);
        assert_eq!(pa.xyz, [3., -1., -1.]);
        assert_eq!(pb.xyz, [-1., -3., 1.]);
    }

    #[test]
    fn fixed_and_angular_stops_have_distinct_basis_conventions() {
        let a = body(IDENTITY, [0.; 3]);
        let b = body(TURN, [0.; 3]);
        let (fa, fb) = joint_frames(&a, &b, &[0.; 3], None, None);
        let fixed = [[0., 0., 1.], [1., 0., 0.], [0., 1., 0.]];
        assert_eq!(rows(&fa.basis), fixed);
        assert_eq!(rows(&fb.basis), multiply(transpose(TURN), fixed));

        let (fa, _) = joint_frames(&a, &b, &[0.; 3], Some(&[2., 0., 0.]), Some(&[3., 4., 0.]));
        let angular = rows(&fa.basis);
        assert_eq!(angular, [[1., 0.6, 0.], [0., 0.8, 0.], [0., 0., 0.8]]);

        let updated = fixed_basis(&TURN.map(Vector::new));
        assert_eq!(rows(&updated), TURN);
    }

    #[test]
    fn display_axes_handle_coinciding_points_and_preserve_handedness() {
        let axes = angle_axes(&[1.; 3], &[1.; 3]);
        assert_eq!(axes, [[0.; 3]; 3]);
        let axes = angle_axes(&[2., 3., 4.], &[1., 3., 4.]);
        let [axis, right, up] = axes;
        assert_eq!(axis, [1., 0., 0.]);
        assert!(right[2] < -0.999 && up[1] < -0.999);
        assert!(dot(axis, right).abs() < 1e-6 && dot(up, right).abs() < 1e-6);
    }

    #[test]
    fn opposite_torques_use_full_inverse_even_for_scaled_bases() {
        let scaled = [[2., 0., 0.], [0., 4., 0.], [0., 0., 0.5]].map(Vector::new);
        let (a, b) = torque(&scaled, &TURN.map(Vector::new), &[1., -1., 2.], 4.);
        assert_eq!(a.xyz, [2., -1., 16.]);
        assert_eq!(b.xyz, [4., 4., -8.]);
    }

    #[test]
    fn twist_locks_only_first_axis_and_preserves_signed_half_turns() {
        let low = [1., -PI, -0.5];
        let high = [-1., PI, 0.25];
        let out = twist(TAU, 0.25, &low, &high);
        assert_eq!(out, [[0.25, -PI, -0.5], [0.25, PI, 0.25]]);
        assert_eq!(wrap(-TAU).to_bits(), (-0.0_f32).to_bits());
        let params = joint_strength(1.25);
        assert_eq!(params, [0.25, -0.25]);
        let params = hinge_range(-0.25, -1., 1.);
        assert_eq!(params, [-1.25, 0.75]);
    }

    #[test]
    fn drag_and_bone_clamps_share_the_local_pivot() {
        let t = body(TURN, [3., 1., 2.]);
        for (temporary, expected) in [(false, [0.5, 0.]), (true, [3., 0.001])] {
            let (a, b, settings) = drag_joint(&t, &[4., 5., 7.], &[9.; 3], temporary);
            assert_eq!(a.xyz, [4., -1., 5.]);
            assert_eq!(b.xyz, [9.; 3]);
            assert_eq!(settings, expected);
        }
    }
}
