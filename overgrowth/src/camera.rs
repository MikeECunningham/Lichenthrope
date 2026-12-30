// Port of Source/Graphics/camera.cpp and the camera math in Math/enginemath.cpp
// and Math/mat4.cpp. Includes Overgrowth Online's reversed-Z and TAA changes.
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

//! Camera orientation, projection, picking and visibility. Matrices use the
//! engine's column-major layout. Picking and clipping use unjittered matrices.

#[cfg(lich_client)]
use crate::precision;
#[cfg(not(lich_client))]
#[rustfmt::skip]
#[path = "../tests/support/native_math.rs"]
mod precision;

use crate::collision::{cross, dot, normalize, sub};
use std::array::from_fn;

type V = [f32; 3];
type Matrix = [f32; 16];
type Planes = [[f32; 4]; 6];
const DEG_TO_RAD: f32 = (std::f64::consts::PI / 180.0) as f32;
const RAD_TO_DEG: f32 = (180.0 / std::f64::consts::PI) as f32;
const FORWARD: V = [0.0, 0.0, -1.0];
const UP: V = [0.0, 1.0, 0.0];
use crate::movement::affine::IDENTITY;
use crate::movement::affine::inverse_view;

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_camera_advance(progress: i32, steps: i32) -> i32 {
    let next = progress.saturating_add(1);
    if next >= steps { 0 } else { next }
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_camera_mix(old: f32, new: f32, weight: f32) -> f32 {
    old * (1.0 - weight) + new * weight
}

// Maintain a continuous orbit through 0 degrees. Half turns choose the
// positive side because the original does both adjustments in this order.
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_camera_previous_yaw(mut old: f32, yaw: f32) -> f32 {
    while old >= yaw + 180.0 {
        old -= 360.0;
    }
    while old <= yaw - 180.0 {
        old += 360.0;
    }
    old
}

// Match the two historical degree conversions, including their different
// approximations of pi, so scripted camera targets keep their exact framing.
#[allow(clippy::approx_constant)]
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_camera_angles(pos: &V, target: &V, yaw: &mut f32, pitch: &mut f32) {
    let [x, y, z] = normalize(sub(*target, *pos));
    let horizontal = normalize([x, 0.0, z]);
    let angle = horizontal[2].acos() / 3.1415 * 180.0;
    *yaw = (if horizontal[0] < 0.0 { -angle } else { angle }) + 180.0;
    *pitch = y.asin() / 3.14 * 180.0;
}

fn rotate(mut v: V, axis: usize, degrees: f32) -> V {
    let radians = degrees * DEG_TO_RAD;
    if radians != 0.0 {
        let (i, j) = [(1, 2), (2, 0), (0, 1)][axis];
        let (sin, cos) = precision::sin_cos(radians);
        (v[i], v[j]) = (v[i] * cos - v[j] * sin, v[i] * sin + v[j] * cos);
    }
    v
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_camera_facing(pitch: f32, yaw: f32, facing: &mut V, flat: &mut V) {
    *facing = rotate(rotate(FORWARD, 0, pitch), 1, yaw);
    *flat = rotate(FORWARD, 1, yaw);
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_camera_up(pitch: f32, yaw: f32, roll: f32, up: &mut V) {
    *up = rotate(rotate(rotate(UP, 2, roll), 0, pitch), 1, yaw);
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_camera_relative(
    point: &V,
    eye: &V,
    pitch: f32,
    yaw: f32,
    roll: f32,
    out: &mut V,
) {
    let v = rotate(sub(*point, *eye), 1, -yaw);
    *out = rotate(rotate(v, 0, -pitch), 2, -roll);
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_camera_position(center: &V, facing: &V, distance: f32, eye: &mut V) {
    *eye = from_fn(|i| center[i] - facing[i] * distance);
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_camera_velocity(old: &V, pos: &V, rate: f32, steps: f32, out: &mut V) {
    *out = from_fn(|i| (pos[i] - old[i]) * rate / steps);
}

fn view_matrix(eye: V, target: V, up: V) -> Matrix {
    let dir = normalize(sub(target, eye));
    let right = normalize(cross(dir, up));
    let corrected_up = normalize(cross(right, dir));
    let mut matrix = [0.0; 16];
    // The native affine multiply uses three terms per column and adds the
    // homogeneous translation separately.
    let columns = [[1.0, 0.0, 0.0], UP, [0.0, 0.0, 1.0], eye.map(|x| -x)];
    for (row, axis) in [right, corrected_up, dir.map(|v| -v)]
        .into_iter()
        .enumerate()
    {
        for col in 0..4 {
            matrix[4 * col + row] = dot(axis, columns[col]);
        }
        matrix[12 + row] += 0.0;
    }
    matrix[15] = 1.0;
    matrix
}

/// Values written by the character or editor camera on two simulation ticks.
/// SetYRotation has already wrapped the previous yaw onto the shortest arc.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct CameraSample {
    center: V,
    pitch: f32,
    yaw: f32,
    roll: f32,
    chase: f32,
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_camera_frame(
    samples: &[CameraSample; 2],
    weight: f32,
    facing: &mut V,
    flat: &mut V,
    up: &mut V,
    center: &mut V,
    chase: &mut f32,
    view: &mut Matrix,
    inverse: &mut Matrix,
) {
    let [old, new] = *samples;
    let mix = |a, b| lich_camera_mix(a, b, weight);
    let pitch = mix(old.pitch, new.pitch);
    let yaw = mix(old.yaw, new.yaw);
    let roll = mix(old.roll, new.roll);
    lich_camera_facing(pitch, yaw, facing, flat);
    lich_camera_up(pitch, yaw, roll, up);
    *center = from_fn(|i| mix(old.center[i], new.center[i]));
    *chase = mix(old.chase, new.chase);
    let mut eye = [0.0; 3];
    lich_camera_position(center, facing, *chase, &mut eye);
    *view = view_matrix(eye, from_fn(|i| eye[i] + facing[i]), *up);
    *inverse = inverse_view(*view);
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_camera_shadow(
    direction: &V,
    center: &V,
    scale: f32,
    far_back: f32,
    facing: &mut V,
    projection: &mut Matrix,
    view: &mut Matrix,
) {
    let low = -scale * 0.5;
    let high = scale * 0.5;
    *projection = [0.0; 16];
    projection[0] = 2.0 / (high - low);
    projection[5] = projection[0];
    projection[10] = 1.0 / (2000.0 - 10.0);
    projection[12] = -(high + low) / (high - low);
    projection[13] = projection[12];
    projection[14] = 2000.0 / (2000.0 - 10.0);
    projection[15] = 1.0;
    *facing = normalize(*direction).map(|v| -v);
    let eye = from_fn(|i| center[i] + direction[i] * far_back);
    *view = view_matrix(eye, sub(*center, *direction), UP);
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_camera_min_fov(horizontal: f32) -> f32 {
    horizontal / (4.0 / 3.0)
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub extern "C" fn lich_camera_vertical_fov(horizontal: f32, aspect: f32) -> f32 {
    let unit = precision::tanf(horizontal * DEG_TO_RAD * 0.5) / aspect;
    let angle = precision::atanf(unit) * 2.0 * RAD_TO_DEG;
    let minimum = lich_camera_min_fov(horizontal);
    if angle < minimum { minimum } else { angle }
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_camera_perspective(
    fov: f32,
    aspect: f32,
    near: f32,
    flexible: bool,
    out: &mut Matrix,
) {
    let vertical = if flexible {
        lich_camera_vertical_fov(fov, aspect)
    } else {
        fov
    };
    let scale = 1.0 / precision::tanf(vertical * (std::f32::consts::PI / 180.0) * 0.5);
    *out = [0.0; 16];
    out[0] = scale / aspect;
    out[5] = scale;
    out[11] = -1.0;
    out[14] = near; // Reversed depth is near / distance, with infinity at zero.
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_camera_jitter(matrix: &mut Matrix, x: f32, y: f32) {
    if x != 0.0 || y != 0.0 {
        for column in matrix.as_chunks_mut::<4>().0 {
            column[0] += x * column[3];
            column[1] += y * column[3];
        }
    }
}

fn transform(matrix: &Matrix, [x, y, z, w]: [f32; 4]) -> [f32; 4] {
    from_fn(|i| matrix[i] * x + matrix[i + 4] * y + matrix[i + 8] * z + matrix[i + 12] * w)
}

// DrawSafeZone always uses the flexible projection, including when the scene
// uses a fixed vertical FOV. The overlay takes xyz directly, without w division.
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_camera_safe_zone(
    horizontal: f32,
    aspect: f32,
    near: f32,
    lines: &mut [V; 18],
) {
    let mut projection = [0.0; 16];
    lich_camera_perspective(horizontal, aspect, near, true, &mut projection);
    let extent = |angle: f32| precision::tanf(angle * std::f32::consts::PI / 180.0 * 0.45);
    let [x, y, z, _] = transform(
        &projection,
        [
            extent(horizontal),
            extent(lich_camera_min_fov(horizontal)),
            1.0,
            1.0,
        ],
    );
    let (corners, guide) = lines.as_chunks_mut::<4>();
    for (corner, [sx, sy]) in corners.iter_mut().zip([[x, y], [-x, y], [x, -y], [-x, -y]]) {
        *corner = [
            [sx, sy, z],
            [sx * 0.8, sy, z],
            [sx, sy, z],
            [sx, sy * 0.8, z],
        ];
    }
    guide[0] = [-x * 2.0, -y * 0.5, z];
    guide[1] = [x * 2.0, -y * 0.5, z];
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_camera_project(
    view: &Matrix,
    projection: &Matrix,
    viewport: &[i32; 4],
    point: &V,
    result: &mut V,
) {
    let eye = transform(view, [point[0], point[1], point[2], 1.0]);
    let clip = transform(projection, eye);
    let window = clip.map(|x| x / clip[3] * 0.5 + 0.5);
    // GLM 0.9.4's window conversion and the fork's [0, 1] depth correction.
    *result = [
        window[0] * viewport[2] as f32 + viewport[0] as f32,
        window[1] * viewport[3] as f32 + viewport[1] as f32,
        window[2] * 2.0 - 1.0,
    ];
}

// Picking uses GLM 0.9.4's general inverse for projection * view. This path
// factors the 2x2 minors and divides each component by the determinant. Keep
// those operations separate from the engine's view inverse above.
fn inverse_clip(view: &Matrix, projection: &Matrix) -> Matrix {
    let (columns, _) = view.as_chunks::<4>();
    let clip: [[f32; 4]; 4] = from_fn(|i| transform(projection, columns[i]));
    let mut adj = [0.0; 16];
    // Removing each column of the input gives one row of the adjugate.
    for (row, [p, q, r]) in [[1, 2, 3], [0, 2, 3], [0, 1, 3], [0, 1, 2]]
        .into_iter()
        .enumerate()
    {
        let [a, b, c, d] = clip[p];
        let [e, f, g, h] = clip[q];
        let [i, j, k, l] = clip[r];
        let xy = e * j - i * f;
        let xz = e * k - i * g;
        let xw = e * l - i * h;
        let yz = f * k - j * g;
        let yw = f * l - j * h;
        let zw = g * l - k * h;
        let sign = if row % 2 == 0 { 1.0 } else { -1.0 };
        adj[row] = sign * (b * zw - c * yw + d * yz);
        adj[row + 4] = -sign * (a * zw - c * xw + d * xz);
        adj[row + 8] = sign * (a * yw - b * xw + d * xy);
        adj[row + 12] = -sign * (a * yz - b * xz + c * xy);
    }
    let [x, y, z, w] = clip[0];
    let det = x * adj[0] + y * adj[4] + z * adj[8] + w * adj[12];
    adj.map(|v| v / det)
}

fn unproject(inverse: &Matrix, viewport: &[i32; 4], x: f32, y: f32) -> V {
    // A window depth of 0.75 selects clip depth 0.5, two near planes out.
    let px = (x - viewport[0] as f32) / viewport[2] as f32;
    let py = (y - viewport[1] as f32) / viewport[3] as f32;
    let world = transform(inverse, [px * 2.0 - 1.0, py * 2.0 - 1.0, 0.5, 1.0]);
    from_fn(|i| world[i] / world[3])
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_camera_unproject(
    view: &Matrix,
    projection: &Matrix,
    viewport: &[i32; 4],
    x: f32,
    y: f32,
    out: &mut V,
) {
    *out = unproject(&inverse_clip(view, projection), viewport, x, y);
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_camera_ray(point: &V, eye: &V, out: &mut V) {
    *out = normalize(sub(*point, *eye));
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_camera_mouse(
    view: &Matrix,
    projection: &Matrix,
    viewport: &[i32; 4],
    x: f32,
    y: f32,
    center: &V,
    eye: &V,
    out: &mut V,
) {
    let inverse = inverse_clip(view, projection);
    let mouse = unproject(&inverse, viewport, x, y);
    let mid = unproject(
        &inverse,
        viewport,
        viewport[2] as f32 / 2.0,
        viewport[3] as f32 / 2.0,
    );
    // The mouse ray is scaled by center-ray length from the chase target.
    let delta = sub(mid, *center);
    let length = dot(delta, delta).sqrt();
    *out = sub(mouse, *eye).map(|v| v / length);
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_camera_frustum(proj: &Matrix, view: &Matrix, planes: &mut Planes) {
    // Transform columns independently, then combine rows in engine order.
    for (i, col) in view.as_chunks::<4>().0.iter().enumerate() {
        let [x, y, z, w] = transform(proj, *col);
        for (plane, coeff) in planes
            .iter_mut()
            .zip([w - x, w + x, w + y, w - y, w - z, z])
        {
            plane[i] = coeff;
        }
    }
    for (i, plane) in planes.iter_mut().enumerate() {
        let [a, b, c, _] = *plane;
        let length = (a * a + b * b + c * c).sqrt();
        if i == 5 && length < 1.0e-6 {
            // An infinite reversed-Z projection has no far clipping plane.
            *plane = [0.0, 0.0, 0.0, 1.0];
        } else {
            *plane = plane.map(|v| v / length);
        }
    }
}

fn distance([x, y, z, d]: [f32; 4], point: V) -> f32 {
    dot([x, y, z], point) + d
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_camera_sphere(planes: &Planes, center: &V, radius: f32) -> i32 {
    let mut result = 2;
    for &plane in planes {
        let d = distance(plane, *center);
        if d <= -radius {
            return 0;
        }
        if d < radius {
            result = 1;
        }
    }
    result
}

#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) extern "C" fn lich_camera_box(planes: &Planes, low: &V, high: &V) -> i32 {
    let mut result = 2;
    for &plane in planes {
        let mut outside = 0;
        for &x in &[low[0], high[0]] {
            for &y in &[low[1], high[1]] {
                for &z in &[low[2], high[2]] {
                    outside += i32::from(distance(plane, [x, y, z]) < 0.0);
                }
            }
        }
        if outside == 8 {
            return 0;
        }
        if outside != 0 {
            result = 1;
        }
    }
    result
}

/// Batch culling for detail instances. Keep the four-wide SSE result format
/// and the distinct mask used by the scalar tail in the native code.
///
/// # Safety
/// For positive count, x/y/z each reference count initialized floats. The
/// output contains count writable u32 slots and overlaps none of the inputs.
#[cfg_attr(not(lich_client), unsafe(no_mangle))]
pub(crate) unsafe extern "C" fn lich_camera_spheres(
    planes: &Planes,
    eye: &V,
    count: i32,
    x: *const f32,
    y: *const f32,
    z: *const f32,
    radius: f32,
    range_squared: f32,
    output: *mut u32,
) {
    if count <= 0 {
        return;
    }
    let n = count as usize;
    // SAFETY: Camera::checkSpheresInFrustum passes the three coordinate
    // buffers and an independent vector of results with exactly n elements.
    let (xs, ys, zs, results) = unsafe {
        (
            std::slice::from_raw_parts(x, n),
            std::slice::from_raw_parts(y, n),
            std::slice::from_raw_parts(z, n),
            std::slice::from_raw_parts_mut(output.cast::<std::mem::MaybeUninit<u32>>(), n),
        )
    };
    let (batches, tail) = results.as_chunks_mut::<4>();
    let (xx, xr) = xs.as_chunks::<4>();
    let (yy, yr) = ys.as_chunks::<4>();
    let (zz, zr) = zs.as_chunks::<4>();
    // _mm_set1_ps((float)0xFFFFFFFF) converts the integer before masking.
    let mask = (u32::MAX as f32).to_bits();
    for (i, slots) in batches.iter_mut().enumerate() {
        let (x, y, z) = (xx[i], yy[i], zz[i]);
        let mut visible: [u32; 4] = from_fn(|j| {
            let delta = sub([x[j], y[j], z[j]], *eye);
            if dot(delta, delta) < range_squared {
                mask
            } else {
                0
            }
        });
        // Bitwise AND lets LLVM evaluate all four lanes without branches.
        for &plane in planes {
            for j in 0..4 {
                let inside = distance(plane, [x[j], y[j], z[j]]) > -radius;
                if !inside {
                    visible[j] = 0;
                }
            }
        }
        for (slot, value) in slots.iter_mut().zip(visible) {
            slot.write(value);
        }
    }
    for (i, slot) in tail.iter_mut().enumerate() {
        let center = [xr[i], yr[i], zr[i]];
        let delta = sub(center, *eye);
        let inside = dot(delta, delta) < range_squared
            && planes.iter().all(|&p| distance(p, center) > -radius);
        slot.write(if inside { u32::MAX } else { 0 });
    }
}

#[cfg(lich_client)]
pub use tests::CHECKS;
#[cfg(any(lich_client, test))]
mod tests {
    #[cfg(lich_client)]
    crate::diagnostics::suite!(
        "Camera",
        camera_progress_cycles_at_the_script_update_period,
        yaw_wraps_across_zero_and_roll_does_not_change_facing,
        chase_interpolates_target_and_distance_before_computing_view,
        rolling_camera_round_trips_pixels_while_climbing_and_turning,
        inverse_rounding_matches_engine_and_glm_reference_values,
        degenerate_view_and_projection_have_distinct_legacy_fallbacks,
        safe_zone_uses_four_mirrored_corners_and_lower_guide,
        infinite_depth_projection_and_jitter_are_separate,
        batch_visibility_keeps_sse_masks_and_scalar_tail,
    );
    use super::*;

    const ZERO: V = [0.0; 3];
    const STILL: CameraSample = CameraSample {
        center: ZERO,
        pitch: 0.0,
        yaw: 0.0,
        roll: 0.0,
        chase: 1.0,
    };

    #[cfg_attr(test, test)]
    fn camera_progress_cycles_at_the_script_update_period() {
        let mut tick = 0;
        for expected in [1, 2, 3, 0, 1, 2] {
            tick = lich_camera_advance(tick, 4);
            assert_eq!(tick, expected);
        }
        assert_eq!(lich_camera_advance(0, 1), 0);
        assert_eq!(lich_camera_advance(2, 2), 0);
    }

    #[cfg_attr(test, test)]
    fn yaw_wraps_across_zero_and_roll_does_not_change_facing() {
        assert_eq!(lich_camera_previous_yaw(359.0, 1.0), -1.0);
        assert_eq!(lich_camera_previous_yaw(-180.0, 0.0), 180.0);
        let (mut facing, mut flat, mut up) = (ZERO, ZERO, ZERO);
        lich_camera_facing(30.0, 90.0, &mut facing, &mut flat);
        lich_camera_up(30.0, 90.0, 20.0, &mut up);
        assert!((facing[1] - 0.5).abs() < 1.0e-6);
        assert_eq!(flat[1], 0.0);
        assert!(dot(facing, up).abs() < 1.0e-6);
    }

    #[cfg_attr(test, test)]
    fn chase_interpolates_target_and_distance_before_computing_view() {
        let next = CameraSample {
            center: [2.0, 4.0, 0.0],
            chase: 5.0,
            ..STILL
        };
        let (mut center, mut chase, mut view, mut inverse) = (ZERO, 0.0, IDENTITY, IDENTITY);
        let (mut facing, mut flat, mut up) = (ZERO, ZERO, ZERO);
        lich_camera_frame(
            &[STILL, next],
            0.5,
            &mut facing,
            &mut flat,
            &mut up,
            &mut center,
            &mut chase,
            &mut view,
            &mut inverse,
        );
        assert_eq!(center, [1.0, 2.0, 0.0]);
        assert_eq!(chase, 3.0);
        assert_eq!(&view[12..], &[-1.0, -2.0, -3.0, 1.0]);
        assert_eq!(&inverse[12..], &[1.0, 2.0, 3.0, 1.0]);
    }

    #[cfg_attr(test, test)]
    fn rolling_camera_round_trips_pixels_while_climbing_and_turning() {
        let old = CameraSample {
            yaw: lich_camera_previous_yaw(350.0, 10.0),
            ..STILL
        };
        let new = CameraSample {
            center: [3.0, 4.0, -2.0],
            pitch: 50.0,
            yaw: 10.0,
            roll: 125.0,
            chase: 2.5,
        };
        let viewport = [0, 0, 1600, 900];
        let (mut center, mut chase, mut view, mut inverse) = (ZERO, 0.0, IDENTITY, IDENTITY);
        let (mut facing, mut flat, mut up, mut projection) = (ZERO, ZERO, ZERO, IDENTITY);
        lich_camera_perspective(100.0, 16.0 / 9.0, 0.1, true, &mut projection);
        for w in [0.0, 0.125, 0.5, 0.875, 1.0] {
            lich_camera_frame(
                &[old, new],
                w,
                &mut facing,
                &mut flat,
                &mut up,
                &mut center,
                &mut chase,
                &mut view,
                &mut inverse,
            );
            assert!(flat[2] < -0.98);
            assert!((facing[1] - (50.0 * w * DEG_TO_RAD).sin()).abs() < 1e-6);
            assert!(
                (up[1] - (125.0 * w * DEG_TO_RAD).cos() * (50.0 * w * DEG_TO_RAD).cos()).abs()
                    < 1e-6
            );
            let mut eye = ZERO;
            lich_camera_position(&center, &facing, chase, &mut eye);
            for i in 0..3 {
                assert!((inverse[i + 12] - eye[i]).abs() < 1e-5);
            }
            let (mut pixel, mut world, mut mouse) = (ZERO, ZERO, ZERO);
            lich_camera_unproject(&view, &projection, &viewport, 132.0, 524.0, &mut world);
            lich_camera_project(&view, &projection, &viewport, &world, &mut pixel);
            assert!((pixel[0] - 132.0).abs() < 0.005);
            assert!((pixel[1] - 524.0).abs() < 0.005);
            assert!((pixel[2] - 0.5).abs() < 1e-5);
            lich_camera_mouse(
                &view,
                &projection,
                &viewport,
                800.0,
                450.0,
                &center,
                &eye,
                &mut mouse,
            );
            let expected = 0.2 / (chase - 0.2);
            for i in 0..3 {
                assert!((mouse[i] - facing[i] * expected).abs() < 1e-5);
            }
        }
    }

    #[cfg_attr(test, test)]
    fn inverse_rounding_matches_engine_and_glm_reference_values() {
        // Stock mat4::invert(view) and glm::inverse(projection * view).
        // Rotation is orthogonal in real arithmetic. The rounded result still
        // differs from a transpose, including at the homogeneous coordinate.
        let view = [
            0.36, 0.48, -0.8, 0.0, -0.8, 0.6, 0.0, 0.0, 0.48, 0.64, 0.6, 0.0, 143.1, -50.225,
            227.75, 1.0,
        ];
        let projection = [
            1.15, 0.0, 0.0, 0.0, 0.0, 1.6, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.1, 0.0,
        ];
        assert_eq!(
            inverse_view(view).map(f32::to_bits),
            [
                0x3eb851ec, 0xbf4cccce, 0x3ef5c290, 0, 0x3ef5c290, 0x3f19999a, 0x3f23d70b, 0,
                0xbf4cccce, 0xb2800000, 0x3f19999a, 0, 0x431acac0, 0x43109d72, 0xc32d31ab,
                0x3f800001,
            ]
        );
        assert_eq!(
            inverse_clip(&view, &projection).map(f32::to_bits),
            [
                0x3ea0473c, 0xbf321642, 0x3ed5b451, 0x80000000, 0x3e999999, 0x3ec00000, 0x3ecccccc,
                0x80000000, 0x44c17d70, 0x44b4c4cc, 0xc4d87e14, 0x41200000, 0x3f4ccccd, 0x32ade9bc,
                0xbf199999, 0,
            ]
        );
    }

    #[cfg_attr(test, test)]
    fn degenerate_view_and_projection_have_distinct_legacy_fallbacks() {
        assert_eq!(inverse_view(view_matrix(ZERO, ZERO, UP)), IDENTITY);
        assert!(
            inverse_clip(&[0.0; 16], &IDENTITY)
                .iter()
                .all(|v| v.is_nan())
        );
    }

    #[cfg_attr(test, test)]
    fn safe_zone_uses_four_mirrored_corners_and_lower_guide() {
        let mut lines = [ZERO; 18];
        lich_camera_safe_zone(90.0, 16.0 / 9.0, 0.1, &mut lines);
        let [x, y, z] = lines[0];
        assert!(x > 0.7 && x < 0.75 && y > 0.85 && y < 0.9);
        assert_eq!(z, 0.1);
        assert_eq!(lines[1], [0.8 * x, y, z]);
        assert_eq!(lines[7], [-x, 0.8 * y, z]);
        assert_eq!(lines[8], [x, -y, z]);
        assert_eq!(lines[12], [-x, -y, z]);
        assert_eq!(lines[16], [-x * 2.0, -y * 0.5, z]);
        assert_eq!(lines[17], [x * 2.0, -y * 0.5, z]);
    }

    #[cfg_attr(test, test)]
    fn infinite_depth_projection_and_jitter_are_separate() {
        let mut projection = IDENTITY;
        lich_camera_perspective(90.0, 2.0, 0.5, true, &mut projection);
        assert_eq!(lich_camera_vertical_fov(90.0, 2.0), 67.5);
        let mut screen = ZERO;
        lich_camera_project(
            &IDENTITY,
            &projection,
            &[0, 0, 800, 600],
            &FORWARD,
            &mut screen,
        );
        assert_eq!(screen, [400.0, 300.0, 0.5]);
        let mut planes = [[0.0; 4]; 6];
        lich_camera_frustum(&projection, &IDENTITY, &mut planes);
        assert_eq!(planes[4], [0.0, 0.0, -1.0, -0.5]);
        assert_eq!(planes[5], [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(lich_camera_sphere(&planes, &ZERO, 0.5), 0);
        assert_eq!(lich_camera_sphere(&planes, &FORWARD, 0.1), 2);
        assert_eq!(lich_camera_box(&planes, &FORWARD, &ZERO), 1);
        lich_camera_jitter(&mut projection, 0.125, -0.25);
        assert_eq!(&projection[8..10], &[-0.125, 0.25]);
    }

    #[cfg_attr(test, test)]
    fn batch_visibility_keeps_sse_masks_and_scalar_tail() {
        let mut planes = [[0.0; 4]; 6];
        lich_camera_frustum(&IDENTITY, &IDENTITY, &mut planes);
        let zeros = [0.0; 6];
        let z = [0.5, 1.5, 0.5, 0.0, 0.5, 2.0];
        let mut output = [7; 6];
        // SAFETY: independent output and three readable six-float inputs.
        unsafe {
            lich_camera_spheres(
                &planes,
                &ZERO,
                6,
                zeros.as_ptr(),
                zeros.as_ptr(),
                z.as_ptr(),
                0.1,
                2.0,
                output.as_mut_ptr(),
            );
        }
        assert_eq!(output, [0x4f800000, 0, 0x4f800000, 0x4f800000, u32::MAX, 0]);
    }
}
