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

#[path = "game_bodies.rs"]
pub(super) mod game_bodies;

use super::collision::{cross, dot, normalize, sub};
use super::dynamics::{
    Basis, Matrix, Transform, V, Vector, add, apply, inverse, multiply, rows, scale, transpose,
};
use super::scalar;
use std::{
    f32::consts::{PI, TAU},
    mem::MaybeUninit,
};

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

#[unsafe(no_mangle)]
extern "C" fn lich_joint_ball(
    a: &Transform,
    b: &Transform,
    anchor: Option<&V>,
    out_a: &mut MaybeUninit<Vector>,
    out_b: &mut MaybeUninit<Vector>,
) -> f32 {
    let point = anchor
        .copied()
        .unwrap_or_else(|| scale(add(a.origin.xyz, b.origin.xyz), 0.5));
    out_a.write(Vector::new(pivot(a, point)));
    out_b.write(Vector::new(pivot(b, point)));
    // Only null constraints use this clamp. Ball joints keep Bullet defaults.
    if anchor.is_none() { 0.000001 } else { 0.0 }
}

#[unsafe(no_mangle)]
extern "C" fn lich_joint_hinge(
    t: &Transform,
    anchor: &V,
    axis: &V,
    out_point: &mut MaybeUninit<Vector>,
    out_axis: &mut MaybeUninit<Vector>,
) {
    out_point.write(Vector::new(pivot(t, *anchor)));
    out_axis.write(Vector::new(apply(transpose(rows(&t.basis)), *axis)));
}

#[unsafe(no_mangle)]
extern "C" fn lich_joint_hinge_range(
    angle: f32,
    low: f32,
    high: f32,
    out: &mut MaybeUninit<[f32; 2]>,
) {
    out.write([low + angle, high + angle]);
}

#[unsafe(no_mangle)]
extern "C" fn lich_joint_fixed_update(columns: &Basis, out: &mut MaybeUninit<Basis>) {
    // OpenGL storage is column-major. Taking the inverse of the resulting
    // transform transposes its basis back. Leave the old frame origin alone.
    out.write(multiply(rows(columns), IDENTITY).map(Vector::new));
}

fn unit(v: V) -> V {
    scale(v, 1.0 / scalar::sqrt(dot(v, v)))
}

#[unsafe(no_mangle)]
extern "C" fn lich_joint_frames(
    a: &Transform,
    b: &Transform,
    anchor: &V,
    parent: Option<&V>,
    child: Option<&V>,
    out_a: &mut MaybeUninit<Transform>,
    out_b: &mut MaybeUninit<Transform>,
) {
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
    out_a.write(frame(a, *anchor, basis));
    out_b.write(frame(b, *anchor, basis));
}

#[unsafe(no_mangle)]
extern "C" fn lich_joint_angle_axes(display: &V, anchor: &V, out: &mut MaybeUninit<Matrix>) {
    // Game vec3 normalization uses component-wise division, including a
    // zero-length check, before Bullet normalizes the two supplied axes.
    let axis = normalize(sub(*display, *anchor));
    let right = normalize(cross(axis, [0.0001, 1.0001, 0.000003]));
    let up = normalize(cross(axis, right));
    out.write([axis, normalize(cross(axis, up)), up]);
}

#[unsafe(no_mangle)]
extern "C" fn lich_joint_torque(
    a: &Basis,
    b: &Basis,
    axis: &V,
    amount: f32,
    out_a: &mut MaybeUninit<Vector>,
    out_b: &mut MaybeUninit<Vector>,
) {
    // The original torque path uses the true matrix inverse on each body.
    // The native Linux build negates the product for body B. Keep that
    // sign operation even when coincident axes produced an undefined torque.
    let torque = scale(*axis, amount);
    out_a.write(Vector::new(apply(inverse(rows(a)), torque)));
    out_b.write(Vector::new(apply(inverse(rows(b)), torque.map(|x| -x))));
}

#[unsafe(no_mangle)]
extern "C" fn lich_joint_anchor(t: &Transform, local: &V, out: &mut MaybeUninit<V>) {
    out.write(add(apply(rows(&t.basis), *local), t.origin.xyz));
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

#[unsafe(no_mangle)]
extern "C" fn lich_joint_limits(low: &V, high: &V, out: &mut MaybeUninit<[V; 2]>) {
    out.write([low.map(wrap), high.map(wrap)]);
}

#[unsafe(no_mangle)]
extern "C" fn lich_joint_twist(
    current: f32,
    delta: f32,
    low: &V,
    high: &V,
    out: &mut MaybeUninit<[V; 2]>,
) {
    let angle = current + delta;
    let mut bounds = [*low, *high];
    for bound in &mut bounds {
        bound[0] = angle;
        *bound = bound.map(wrap);
    }
    out.write(bounds);
}

#[unsafe(no_mangle)]
extern "C" fn lich_joint_strength(strength: f32, out: &mut MaybeUninit<[f32; 2]>) {
    out.write([0.2 * strength, 1.0 - strength]);
}

#[unsafe(no_mangle)]
extern "C" fn lich_joint_drag(
    t: &Transform,
    from: &V,
    to: &V,
    temporary: i32,
    local: &mut MaybeUninit<Vector>,
    target: &mut MaybeUninit<Vector>,
    settings: &mut MaybeUninit<[f32; 2]>,
) {
    local.write(Vector::new(pivot(t, *from)));
    target.write(Vector::new(*to));
    // Persistent constraints retain their constructor's tau.
    settings.write(if temporary != 0 {
        [3., 0.001]
    } else {
        [0.5, 0.]
    });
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
        let mut pa = MaybeUninit::uninit();
        let mut pb = MaybeUninit::uninit();
        assert_eq!(lich_joint_ball(&a, &b, Some(&world), &mut pa, &mut pb), 0.);
        assert_eq!(unsafe { pa.assume_init() }.xyz, [4., -1., 5.]);
        assert_eq!(unsafe { pb.assume_init() }.xyz, [-1., -2., 7.]);

        let mut axis = MaybeUninit::uninit();
        lich_joint_hinge(&a, &world, &[1., 0., 0.], &mut pa, &mut axis);
        assert_eq!(unsafe { axis.assume_init() }.xyz, [0., -1., 0.]);
        let mut anchor = MaybeUninit::uninit();
        lich_joint_anchor(&a, &unsafe { pa.assume_init() }.xyz, &mut anchor);
        assert_eq!(unsafe { anchor.assume_init() }, world);

        assert_eq!(lich_joint_ball(&a, &b, None, &mut pa, &mut pb), 0.000001);
        assert_eq!(unsafe { pa.assume_init() }.xyz, [3., -1., -1.]);
        assert_eq!(unsafe { pb.assume_init() }.xyz, [-1., -3., 1.]);
    }

    #[test]
    fn fixed_and_angular_stops_have_distinct_basis_conventions() {
        let a = body(IDENTITY, [0.; 3]);
        let b = body(TURN, [0.; 3]);
        let mut fa = MaybeUninit::uninit();
        let mut fb = MaybeUninit::uninit();
        lich_joint_frames(&a, &b, &[0.; 3], None, None, &mut fa, &mut fb);
        let fixed = [[0., 0., 1.], [1., 0., 0.], [0., 1., 0.]];
        assert_eq!(rows(&unsafe { fa.assume_init() }.basis), fixed);
        assert_eq!(
            rows(&unsafe { fb.assume_init() }.basis),
            multiply(transpose(TURN), fixed)
        );

        lich_joint_frames(
            &a,
            &b,
            &[0.; 3],
            Some(&[2., 0., 0.]),
            Some(&[3., 4., 0.]),
            &mut fa,
            &mut fb,
        );
        let angular = rows(&unsafe { fa.assume_init() }.basis);
        assert_eq!(angular, [[1., 0.6, 0.], [0., 0.8, 0.], [0., 0., 0.8]]);

        let mut updated = MaybeUninit::uninit();
        lich_joint_fixed_update(&TURN.map(Vector::new), &mut updated);
        assert_eq!(rows(&unsafe { updated.assume_init() }), TURN);
    }

    #[test]
    fn display_axes_handle_coinciding_points_and_preserve_handedness() {
        let mut axes = MaybeUninit::uninit();
        lich_joint_angle_axes(&[1.; 3], &[1.; 3], &mut axes);
        assert_eq!(unsafe { axes.assume_init() }, [[0.; 3]; 3]);
        lich_joint_angle_axes(&[2., 3., 4.], &[1., 3., 4.], &mut axes);
        let [axis, right, up] = unsafe { axes.assume_init() };
        assert_eq!(axis, [1., 0., 0.]);
        assert!(right[2] < -0.999 && up[1] < -0.999);
        assert!(dot(axis, right).abs() < 1e-6 && dot(up, right).abs() < 1e-6);
    }

    #[test]
    fn opposite_torques_use_full_inverse_even_for_scaled_bases() {
        let scaled = [[2., 0., 0.], [0., 4., 0.], [0., 0., 0.5]].map(Vector::new);
        let mut a = MaybeUninit::uninit();
        let mut b = MaybeUninit::uninit();
        lich_joint_torque(
            &scaled,
            &TURN.map(Vector::new),
            &[1., -1., 2.],
            4.,
            &mut a,
            &mut b,
        );
        assert_eq!(unsafe { a.assume_init() }.xyz, [2., -1., 16.]);
        assert_eq!(unsafe { b.assume_init() }.xyz, [4., 4., -8.]);
    }

    #[test]
    fn twist_locks_only_first_axis_and_preserves_signed_half_turns() {
        let low = [1., -PI, -0.5];
        let high = [-1., PI, 0.25];
        let mut out = MaybeUninit::uninit();
        lich_joint_twist(TAU, 0.25, &low, &high, &mut out);
        assert_eq!(
            unsafe { out.assume_init() },
            [[0.25, -PI, -0.5], [0.25, PI, 0.25]]
        );
        assert_eq!(wrap(-TAU).to_bits(), (-0.0_f32).to_bits());
        let mut params = MaybeUninit::uninit();
        lich_joint_strength(1.25, &mut params);
        assert_eq!(unsafe { params.assume_init() }, [0.25, -0.25]);
        lich_joint_hinge_range(-0.25, -1., 1., &mut params);
        assert_eq!(unsafe { params.assume_init() }, [-1.25, 0.75]);
    }

    #[test]
    fn drag_and_bone_clamps_share_the_local_pivot() {
        let t = body(TURN, [3., 1., 2.]);
        let mut a = MaybeUninit::uninit();
        let mut b = MaybeUninit::uninit();
        let mut settings = MaybeUninit::uninit();
        for (temporary, expected) in [(0, [0.5, 0.]), (1, [3., 0.001])] {
            lich_joint_drag(
                &t,
                &[4., 5., 7.],
                &[9.; 3],
                temporary,
                &mut a,
                &mut b,
                &mut settings,
            );
            assert_eq!(unsafe { a.assume_init() }.xyz, [4., -1., 5.]);
            assert_eq!(unsafe { b.assume_init() }.xyz, [9.; 3]);
            assert_eq!(unsafe { settings.assume_init() }, expected);
        }
    }
}
