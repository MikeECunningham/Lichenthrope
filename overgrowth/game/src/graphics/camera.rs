//! Graphics/camera from Overdone. Modified and translated to Rust.
//-----------------------------------------------------------------------------
//           Name: camera.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
//
//
//   Copyright 2022 Wolfire Games LLC
//
//   Licensed under the Apache License, Version 2.0 (the "License");
//   you may not use this file except in compliance with the License.
//   You may obtain a copy of the License at
//
//       http://www.apache.org/licenses/LICENSE-2.0
//
//   Unless required by applicable law or agreed to in writing, software
//   distributed under the License is distributed on an "AS IS" BASIS,
//   WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//   See the License for the specific language governing permissions and
//   limitations under the License.
//
//-----------------------------------------------------------------------------

#[rustfmt::skip]
#[path = "bindings/camera.rs"]
mod ffi;
pub(crate) mod active;
pub mod spectator;
use crate::{OnceValue, Ptr, Storage, array_element, c_text, copy_bytes, view, zero_bytes};

const CAMERA_FACING: usize = 4;
const CAMERA_FLAT_FACING: usize = 16;
const CAMERA_VIEW_LOCKED: usize = 0;
const CAMERA_CHASE_DISTANCE: usize = 40;
const CAMERA_OLD_CHASE_DISTANCE: usize = 44;
const CAMERA_Y_ROTATION: usize = 112;
const CAMERA_OLD_Y_ROTATION: usize = 124;
const CAMERA_X_ROTATION: usize = 116;
const CAMERA_OLD_X_ROTATION: usize = 128;
const CAMERA_OLD_POS: usize = 88;
const CAMERA_POS: usize = 76;
const CAMERA_Z_ROTATION: usize = 120;
const CAMERA_OLD_Z_ROTATION: usize = 132;
const CAMERA_INTERP_CHASE_DISTANCE: usize = 48;
const CAMERA_NEAR_SHARP_DIST: usize = 668;
const CAMERA_FAR_SHARP_DIST: usize = 672;
const CAMERA_NEAR_BLUR_TRANSITION_SIZE: usize = 676;
const CAMERA_FAR_BLUR_TRANSITION_SIZE: usize = 680;
const CAMERA_M_CAMERA_OBJECT: usize = 1240;
const CAMERA_MODELVIEW_MATRIX: usize = 404;
const CAMERA_PROJECTION_MATRIX: usize = 468;
const CAMERA_UP: usize = 64;
const VEC3_ENTRIES: usize = 0;
const CAMERA_INTERP_POS: usize = 100;
const CAMERA_MOUSERAY: usize = 392;
const CAMERA_NEAR_PLANE: usize = 32;
const CAMERA_FAR_PLANE: usize = 36;
const CAMERA_TARGET_HORZ_FOV: usize = 28;
const CAMERA_INVERSE_CAMERA_VIEW_MATRIX: usize = 200;
const CAMERA_CAMERA_VIEW_MATRIX: usize = 136;
const CAMERA_LIGHT_PROJECTION_MATRIX: usize = 264;
const CAMERA_LIGHT_VIEW_MATRIX: usize = 328;
const MAT4_ENTRIES: usize = 0;
const LICH_CAMERA_SAMPLE_CENTER: usize = 0;
const LICH_CAMERA_SAMPLE_PITCH: usize = 12;
const LICH_CAMERA_SAMPLE_YAW: usize = 16;
const LICH_CAMERA_SAMPLE_ROLL: usize = 20;
const LICH_CAMERA_SAMPLE_CHASE: usize = 24;
const CAMERA_VIEWPORT: usize = 540;
const GRAPHICS_WINDOW_DIMS: usize = 1748;
const MOUSE_POS: usize = 144;
const GRAPHICS_VIEWPORT_DIM: usize = 1088;
const CAMERA_FLEXIBLE_FOV: usize = 1232;
const GL_STATE_BLEND: usize = 2;
const GL_STATE_CULL_FACE: usize = 1;
const GL_STATE_DEPTH_TEST: usize = 0;
const GL_STATE_DEPTH_WRITE: usize = 3;
const CAMERA_FRUSTUM_PLANES: usize = 684;

/// SAFETY: the active camera is live and has finished updating all six planes.
pub(crate) unsafe fn frustum(camera: Ptr) -> [[f32; 4]; 6] {
    unsafe {
        camera
            .add(CAMERA_FRUSTUM_PLANES)
            .cast::<[[f32; 4]; 6]>()
            .read()
    }
}
const CAMERA_SIMD_FRUSTUM_PLANES: usize = 784;
const SIMD_PLANE_NORMAL_X: usize = 0;
const SIMD_PLANE_NORMAL_Y: usize = 16;
const SIMD_PLANE_NORMAL_Z: usize = 32;
const SIMD_PLANE_D: usize = 48;
const CAMERA_VELOCITY: usize = 52;
const CAMERA_INTERP_STEPS: usize = 556;
const CAMERA_INTERP_PROGRESS: usize = 560;
const CAMERA_FLAGS: usize = 568;
const CAMERA_JITTER: usize = 532;
const CAMERA_AUTO_CAMERA: usize = 564;
const TIMER_SIMULATIONS_PER_SECOND: usize = 32;
const K_VBO_DYNAMIC: u32 = 8u32;
const K_VBO_FLOAT: u32 = 2u32;

// Camera::GetFacing
pub(crate) unsafe extern "C" fn camera_get_facing(this: Ptr) -> Ptr {
    unsafe { this.add(CAMERA_FACING) }
}

// Camera::GetFlatFacing
pub(crate) unsafe extern "C" fn camera_get_flat_facing(this: Ptr) -> Ptr {
    unsafe { this.add(CAMERA_FLAT_FACING) }
}

// Camera::SetFlatFacing
pub(crate) unsafe extern "C" fn camera_set_flat_facing(this: Ptr, v: Ptr) {
    unsafe {
        if *this.add(CAMERA_VIEW_LOCKED).cast::<bool>() {
            return;
        }
        view::Components::<3>::load(v).store(this.add(CAMERA_FLAT_FACING));
    }
}

// Camera::FixDiscontinuity
pub(crate) unsafe extern "C" fn camera_fix_discontinuity(this: Ptr) {
    unsafe {
        *this.add(CAMERA_OLD_CHASE_DISTANCE).cast::<f32>() =
            *this.add(CAMERA_CHASE_DISTANCE).cast::<f32>();
        *this.add(CAMERA_OLD_Y_ROTATION).cast::<f32>() = *this.add(CAMERA_Y_ROTATION).cast::<f32>();
        *this.add(CAMERA_OLD_X_ROTATION).cast::<f32>() = *this.add(CAMERA_X_ROTATION).cast::<f32>();
        view::Components::<3>::load(this.add(CAMERA_POS)).store(this.add(CAMERA_OLD_POS));
        *this.add(CAMERA_OLD_Z_ROTATION).cast::<f32>() = *this.add(CAMERA_Z_ROTATION).cast::<f32>();
    }
}

const CAMERA_SIZE: usize = 1248;

/// Copy all camera state, including interpolation and visibility planes.
/// Pointers to camera objects are borrowed. The new seat detaches from
/// the old seat's scripted camera immediately after taking this snapshot.
pub(crate) unsafe fn clone_view(destination: Ptr, source: Ptr) {
    unsafe {
        std::ptr::copy(source, destination, CAMERA_SIZE);
    }
}
const CAMERA_PREVIOUS_VIEW: usize = 596;
const CAMERA_BIAS_MATRIX: usize = 1168;

// Camera has no owned pointers. Both a local list node and an unrendered
// split view need deterministic initial frustum and interpolation state,
// even if a device never supplies matrices for this particular seat.
pub(crate) unsafe extern "C" fn create_camera(this: Ptr) {
    unsafe {
        this.write_bytes(0, CAMERA_SIZE);
        for at in [
            CAMERA_CAMERA_VIEW_MATRIX,
            CAMERA_INVERSE_CAMERA_VIEW_MATRIX,
            CAMERA_LIGHT_PROJECTION_MATRIX,
            CAMERA_LIGHT_VIEW_MATRIX,
            CAMERA_PREVIOUS_VIEW,
        ] {
            let matrix = this.add(at).cast::<f32>();
            for i in [0, 5, 10, 15] {
                matrix.add(i).write(1.0);
            }
        }
        // Reversed depth is already in [0,1]. Bias only the other two axes.
        this.add(CAMERA_BIAS_MATRIX).cast::<[f32; 16]>().write([
            0.5, 0., 0., 0., 0., 0.5, 0., 0., 0., 0., 1., 0., 0.5, 0.5, 0., 1.,
        ]);
        this.add(CAMERA_NEAR_SHARP_DIST).cast::<f32>().write(3.0);
        this.add(CAMERA_FAR_SHARP_DIST)
            .cast::<f32>()
            .write(ffi::std_pow(5.0, 0.5));
        this.add(CAMERA_NEAR_BLUR_TRANSITION_SIZE)
            .cast::<f32>()
            .write(1.0);
        this.add(CAMERA_FAR_BLUR_TRANSITION_SIZE)
            .cast::<f32>()
            .write(2.0);
        camera_reset(this);
    }
}

// Camera::LockView
pub(crate) unsafe extern "C" fn camera_lock_view(this: Ptr, eye: Ptr, target: Ptr, fov: f32) {
    unsafe {
        *this.add(CAMERA_VIEW_LOCKED).cast::<bool>() = false;
        {
            let mut i: i32 = 0i32;
            while i < 2i32 {
                {
                    ffi::camera_set_pos(this, eye);
                    ffi::camera_look_at(this, target);
                    ffi::camera_set_z_rotation(this, 0.0f32);
                    ffi::camera_set_distance(this, 0.0f32);
                }
                i = i.wrapping_add(1i32);
            }
        }
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            ffi::camera_set_velocity(
                this,
                tmp.create(|dst| {
                    (view::Components::<3>::splat(0.0f32)).store(dst);
                }),
            );
        }
        if fov > 0.0f32 {
            ffi::camera_set_fov(this, fov);
        }
        *this.add(CAMERA_VIEW_LOCKED).cast::<bool>() = true;
    }
}

// Camera::UnlockView
pub(crate) unsafe extern "C" fn camera_unlock_view(this: Ptr) {
    unsafe {
        *this.add(CAMERA_VIEW_LOCKED).cast::<bool>() = false;
    }
}

// Camera::SetDistance
pub(crate) unsafe extern "C" fn camera_set_distance(this: Ptr, new_val: f32) {
    unsafe {
        if *this.add(CAMERA_VIEW_LOCKED).cast::<bool>() {
            return;
        }
        *this.add(CAMERA_OLD_CHASE_DISTANCE).cast::<f32>() =
            *this.add(CAMERA_CHASE_DISTANCE).cast::<f32>();
        *this.add(CAMERA_CHASE_DISTANCE).cast::<f32>() = new_val;
    }
}

// Camera::SetYRotation
pub(crate) unsafe extern "C" fn camera_set_y_rotation(this: Ptr, new_val: f32) {
    unsafe {
        if *this.add(CAMERA_VIEW_LOCKED).cast::<bool>() {
            return;
        }
        *this.add(CAMERA_OLD_Y_ROTATION).cast::<f32>() =
            ffi::lich_camera_previous_yaw(*this.add(CAMERA_Y_ROTATION).cast::<f32>(), new_val);
        *this.add(CAMERA_Y_ROTATION).cast::<f32>() = new_val;
    }
}

// Camera::SetXRotation
pub(crate) unsafe extern "C" fn camera_set_x_rotation(this: Ptr, new_val: f32) {
    unsafe {
        if *this.add(CAMERA_VIEW_LOCKED).cast::<bool>() {
            return;
        }
        *this.add(CAMERA_OLD_X_ROTATION).cast::<f32>() = *this.add(CAMERA_X_ROTATION).cast::<f32>();
        *this.add(CAMERA_X_ROTATION).cast::<f32>() = new_val;
    }
}

// Camera::SetFacing
pub(crate) unsafe extern "C" fn camera_set_facing(this: Ptr, facing: Ptr) {
    unsafe {
        if *this.add(CAMERA_VIEW_LOCKED).cast::<bool>() {
            return;
        }
        view::Components::<3>::load(facing).store(this.add(CAMERA_FACING));
    }
}

// Camera::SetUp
pub(crate) unsafe extern "C" fn camera_set_up(this: Ptr, up: Ptr) {
    unsafe {
        if *this.add(CAMERA_VIEW_LOCKED).cast::<bool>() {
            return;
        }
        view::Components::<3>::load(up).store(this.add(CAMERA_UP));
    }
}

// Camera::SetZRotation
pub(crate) unsafe extern "C" fn camera_set_z_rotation(this: Ptr, new_val: f32) {
    unsafe {
        if *this.add(CAMERA_VIEW_LOCKED).cast::<bool>() {
            return;
        }
        *this.add(CAMERA_OLD_Z_ROTATION).cast::<f32>() = *this.add(CAMERA_Z_ROTATION).cast::<f32>();
        *this.add(CAMERA_Z_ROTATION).cast::<f32>() = new_val;
    }
}

// Camera::SetPos
pub(crate) unsafe extern "C" fn camera_set_pos(this: Ptr, new_val: Ptr) {
    unsafe {
        if *this.add(CAMERA_VIEW_LOCKED).cast::<bool>() {
            return;
        }
        view::Components::<3>::load(this.add(CAMERA_POS)).store(this.add(CAMERA_OLD_POS));
        view::Components::<3>::load(new_val).store(this.add(CAMERA_POS));
    }
}

// Camera::LookAt
pub(crate) unsafe extern "C" fn camera_look_at(this: Ptr, new_val: Ptr) {
    unsafe {
        let mut yaw: f32 = 0i32 as f32;
        let mut pitch: f32 = 0i32 as f32;
        ffi::lich_camera_angles(
            this.add(CAMERA_POS).add(VEC3_ENTRIES),
            new_val.add(VEC3_ENTRIES),
            (&raw mut yaw).cast::<u8>(),
            (&raw mut pitch).cast::<u8>(),
        );
        ffi::camera_set_y_rotation(this, yaw);
        ffi::camera_set_x_rotation(this, pitch);
    }
}

// Camera::GetYRotation
pub(crate) unsafe extern "C" fn camera_get_y_rotation(this: Ptr) -> f32 {
    unsafe {
        ffi::lich_camera_mix(
            *this.add(CAMERA_OLD_Y_ROTATION).cast::<f32>(),
            *this.add(CAMERA_Y_ROTATION).cast::<f32>(),
            ffi::camera_get_interp_weight(this),
        )
    }
}

// Camera::GetChaseDistance
pub(crate) unsafe extern "C" fn camera_get_chase_distance(this: Ptr) -> f32 {
    unsafe {
        ffi::lich_camera_mix(
            *this.add(CAMERA_OLD_CHASE_DISTANCE).cast::<f32>(),
            *this.add(CAMERA_CHASE_DISTANCE).cast::<f32>(),
            ffi::camera_get_interp_weight(this),
        )
    }
}

// Camera::GetXRotation
pub(crate) unsafe extern "C" fn camera_get_x_rotation(this: Ptr) -> f32 {
    unsafe {
        ffi::lich_camera_mix(
            *this.add(CAMERA_OLD_X_ROTATION).cast::<f32>(),
            *this.add(CAMERA_X_ROTATION).cast::<f32>(),
            ffi::camera_get_interp_weight(this),
        )
    }
}

// Camera::GetZRotation
pub(crate) unsafe extern "C" fn camera_get_z_rotation(this: Ptr) -> f32 {
    unsafe {
        ffi::lich_camera_mix(
            *this.add(CAMERA_OLD_Z_ROTATION).cast::<f32>(),
            *this.add(CAMERA_Z_ROTATION).cast::<f32>(),
            ffi::camera_get_interp_weight(this),
        )
    }
}

// Camera::GetPos
pub(crate) unsafe extern "C" fn camera_get_pos(this: Ptr) -> crate::view::Components<3> {
    unsafe {
        let eye_storage = std::pin::pin!(Storage::<12>::new(None));
        let eye = eye_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        ffi::lich_camera_position(
            this.add(CAMERA_INTERP_POS).add(VEC3_ENTRIES),
            this.add(CAMERA_FACING).add(VEC3_ENTRIES),
            *this.add(CAMERA_INTERP_CHASE_DISTANCE).cast::<f32>(),
            eye.add(VEC3_ENTRIES),
        );
        crate::view::Components::<3>::load(eye)
    }
}

// Camera::GetMouseRay
pub(crate) unsafe extern "C" fn camera_get_mouse_ray(this: Ptr) -> Ptr {
    unsafe { this.add(CAMERA_MOUSERAY) }
}

// Camera::GetUpVector
pub(crate) unsafe extern "C" fn camera_get_up_vector(this: Ptr) -> Ptr {
    unsafe { this.add(CAMERA_UP) }
}

// Camera::GetNearPlane
pub(crate) unsafe extern "C" fn camera_get_near_plane(this: Ptr) -> Ptr {
    unsafe { this.add(CAMERA_NEAR_PLANE) }
}

// Camera::GetFarPlane
pub(crate) unsafe extern "C" fn camera_get_far_plane(this: Ptr) -> Ptr {
    unsafe { this.add(CAMERA_FAR_PLANE) }
}

// Camera::GetFOV
pub(crate) unsafe extern "C" fn camera_get_fov(this: Ptr) -> Ptr {
    unsafe { this.add(CAMERA_TARGET_HORZ_FOV) }
}

// Camera::applyShadowViewpoint
pub(crate) unsafe extern "C" fn camera_apply_shadow_viewpoint(
    this: Ptr,
    mut direction: crate::view::Components<3>,
    mut center: crate::view::Components<3>,
    scale: f32,
    mut proj_matrix: Ptr,
    mut view_matrix: Ptr,
    far_back: f32,
) {
    let direction = (&raw mut direction).cast::<u8>();
    let center = (&raw mut center).cast::<u8>();
    unsafe {
        if proj_matrix.is_null() {
            proj_matrix = this.add(CAMERA_LIGHT_PROJECTION_MATRIX);
        }
        if view_matrix.is_null() {
            view_matrix = this.add(CAMERA_LIGHT_VIEW_MATRIX);
        }
        ffi::lich_camera_shadow(
            direction.add(VEC3_ENTRIES),
            center.add(VEC3_ENTRIES),
            scale,
            far_back,
            this.add(CAMERA_FACING).add(VEC3_ENTRIES),
            proj_matrix.add(MAT4_ENTRIES),
            view_matrix.add(MAT4_ENTRIES),
        );
        ffi::camera_calc_frustum_planes(this, proj_matrix, view_matrix);
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<12>::new(None));
            view::Components::<3>::load(tmp_3.create(|dst| {
                ffi::mix(
                    dst,
                    tmp.create(|dst| {
                        copy_bytes(this.add(CAMERA_OLD_POS), dst, 12);
                    }),
                    tmp_2.create(|dst| {
                        copy_bytes(this.add(CAMERA_POS), dst, 12);
                    }),
                    ffi::camera_get_interp_weight(this),
                );
            }))
            .store(this.add(CAMERA_INTERP_POS));
        }
    }
}

// Camera::applyViewpoint

// Apply the camera viewpoint to the view matrix
pub(crate) unsafe extern "C" fn camera_apply_viewpoint(this: Ptr) {
    unsafe {
        ffi::online_instance();
        let gi: Ptr = ffi::graphics_instance();
        let projection_storage = std::pin::pin!(Storage::<64>::new(None));
        let projection = projection_storage.create(|dst| {
            ffi::camera_get_perspective_matrix(dst, this);
        });
        let samples_storage = std::pin::pin!(Storage::<56>::new(None));
        let samples = samples_storage.create(|dst| {
            {
                zero_bytes(dst, 56);
                {
                    zero_bytes(dst.add(0), 28);
                    {
                        zero_bytes(dst.add(0).add(LICH_CAMERA_SAMPLE_CENTER), 12);
                        *dst.add(0)
                            .add(LICH_CAMERA_SAMPLE_CENTER)
                            .add(0)
                            .cast::<f32>() = *(this
                            .add(CAMERA_OLD_POS)
                            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                        .cast::<f32>();
                        *dst.add(0)
                            .add(LICH_CAMERA_SAMPLE_CENTER)
                            .add(4)
                            .cast::<f32>() = *(this
                            .add(CAMERA_OLD_POS)
                            .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                        .cast::<f32>();
                        *dst.add(0)
                            .add(LICH_CAMERA_SAMPLE_CENTER)
                            .add(8)
                            .cast::<f32>() = *(this
                            .add(CAMERA_OLD_POS)
                            .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                        .cast::<f32>();
                    };
                    *dst.add(0).add(LICH_CAMERA_SAMPLE_PITCH).cast::<f32>() =
                        *this.add(CAMERA_OLD_X_ROTATION).cast::<f32>();
                    *dst.add(0).add(LICH_CAMERA_SAMPLE_YAW).cast::<f32>() =
                        *this.add(CAMERA_OLD_Y_ROTATION).cast::<f32>();
                    *dst.add(0).add(LICH_CAMERA_SAMPLE_ROLL).cast::<f32>() =
                        *this.add(CAMERA_OLD_Z_ROTATION).cast::<f32>();
                    *dst.add(0).add(LICH_CAMERA_SAMPLE_CHASE).cast::<f32>() =
                        *this.add(CAMERA_OLD_CHASE_DISTANCE).cast::<f32>();
                };
                {
                    zero_bytes(dst.add(28), 28);
                    {
                        zero_bytes(dst.add(28).add(LICH_CAMERA_SAMPLE_CENTER), 12);
                        *dst.add(28)
                            .add(LICH_CAMERA_SAMPLE_CENTER)
                            .add(0)
                            .cast::<f32>() = *(this
                            .add(CAMERA_POS)
                            .wrapping_offset((0i32 as isize).wrapping_mul(4)))
                        .cast::<f32>();
                        *dst.add(28)
                            .add(LICH_CAMERA_SAMPLE_CENTER)
                            .add(4)
                            .cast::<f32>() = *(this
                            .add(CAMERA_POS)
                            .wrapping_offset((1i32 as isize).wrapping_mul(4)))
                        .cast::<f32>();
                        *dst.add(28)
                            .add(LICH_CAMERA_SAMPLE_CENTER)
                            .add(8)
                            .cast::<f32>() = *(this
                            .add(CAMERA_POS)
                            .wrapping_offset((2i32 as isize).wrapping_mul(4)))
                        .cast::<f32>();
                    };
                    *dst.add(28).add(LICH_CAMERA_SAMPLE_PITCH).cast::<f32>() =
                        *this.add(CAMERA_X_ROTATION).cast::<f32>();
                    *dst.add(28).add(LICH_CAMERA_SAMPLE_YAW).cast::<f32>() =
                        *this.add(CAMERA_Y_ROTATION).cast::<f32>();
                    *dst.add(28).add(LICH_CAMERA_SAMPLE_ROLL).cast::<f32>() =
                        *this.add(CAMERA_Z_ROTATION).cast::<f32>();
                    *dst.add(28).add(LICH_CAMERA_SAMPLE_CHASE).cast::<f32>() =
                        *this.add(CAMERA_CHASE_DISTANCE).cast::<f32>();
                };
            };
        });
        ffi::lich_camera_frame(
            samples,
            ffi::camera_get_interp_weight(this),
            this.add(CAMERA_FACING).add(VEC3_ENTRIES),
            this.add(CAMERA_FLAT_FACING).add(VEC3_ENTRIES),
            this.add(CAMERA_UP).add(VEC3_ENTRIES),
            this.add(CAMERA_INTERP_POS).add(VEC3_ENTRIES),
            this.add(CAMERA_INTERP_CHASE_DISTANCE),
            this.add(CAMERA_CAMERA_VIEW_MATRIX).add(MAT4_ENTRIES),
            this.add(CAMERA_INVERSE_CAMERA_VIEW_MATRIX)
                .add(MAT4_ENTRIES),
        );
        ffi::camera_calc_frustum_planes(this, projection, this.add(CAMERA_CAMERA_VIEW_MATRIX));
        let input: Ptr = ffi::input_instance();
        ffi::std_copy_n(
            this.add(CAMERA_CAMERA_VIEW_MATRIX).add(MAT4_ENTRIES),
            16i32,
            this.add(CAMERA_MODELVIEW_MATRIX),
        );
        ffi::std_copy_n(
            projection.add(MAT4_ENTRIES),
            16i32,
            this.add(CAMERA_PROJECTION_MATRIX),
        );
        *this.add(CAMERA_VIEWPORT).cast::<i32>() = {
            let place = this.add(CAMERA_VIEWPORT).wrapping_add(4);
            *place.cast::<i32>() = 0i32;
            *place.cast::<i32>()
        };
        *this.add(CAMERA_VIEWPORT).wrapping_add(8).cast::<i32>() =
            *gi.add(GRAPHICS_WINDOW_DIMS).cast::<i32>();
        *this.add(CAMERA_VIEWPORT).wrapping_add(12).cast::<i32>() =
            *gi.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4).cast::<i32>();
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            ffi::lich_camera_mouse(
                this.add(CAMERA_MODELVIEW_MATRIX),
                this.add(CAMERA_PROJECTION_MATRIX),
                this.add(CAMERA_VIEWPORT),
                *ffi::input_get_mouse(input).add(MOUSE_POS).cast::<i32>() as f32,
                ((*ffi::input_get_mouse(input)
                    .add(MOUSE_POS)
                    .wrapping_add(4)
                    .cast::<i32>())
                .wrapping_mul(1i32.wrapping_neg()))
                .wrapping_add(*gi.add(GRAPHICS_WINDOW_DIMS).wrapping_add(4).cast::<i32>())
                    as f32,
                this.add(CAMERA_INTERP_POS).add(VEC3_ENTRIES),
                (tmp.create(|dst| {
                    ffi::camera_get_pos(this).store(dst);
                }))
                .add(VEC3_ENTRIES),
                this.add(CAMERA_MOUSERAY).add(VEC3_ENTRIES),
            );
        }
    }
}

// Camera::GetRayThroughPixel
pub(crate) unsafe extern "C" fn camera_get_ray_through_pixel(
    this: Ptr,
    x: i32,
    y: i32,
) -> crate::view::Components<3> {
    unsafe {
        let ray_storage = std::pin::pin!(Storage::<12>::new(None));
        let ray = ray_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            let tmp_2 = std::pin::pin!(Storage::<12>::new(None));
            ffi::lich_camera_ray(
                (tmp.create(|dst| {
                    ffi::camera_un_project_pixel(this, x, y).store(dst);
                }))
                .add(VEC3_ENTRIES),
                (tmp_2.create(|dst| {
                    ffi::camera_get_pos(this).store(dst);
                }))
                .add(VEC3_ENTRIES),
                ray.add(VEC3_ENTRIES),
            );
        }
        crate::view::Components::<3>::load(ray)
    }
}

// Camera::UnProjectPixel
pub(crate) unsafe extern "C" fn camera_un_project_pixel(
    this: Ptr,
    x: i32,
    y: i32,
) -> crate::view::Components<3> {
    unsafe {
        let point_storage = std::pin::pin!(Storage::<12>::new(None));
        let point = point_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        ffi::lich_camera_unproject(
            this.add(CAMERA_MODELVIEW_MATRIX),
            this.add(CAMERA_PROJECTION_MATRIX),
            this.add(CAMERA_VIEWPORT),
            x as f32,
            y as f32,
            point.add(VEC3_ENTRIES),
        );
        crate::view::Components::<3>::load(point)
    }
}

// Camera::ProjectPoint
pub(crate) unsafe extern "C" fn camera_project_point(
    this: Ptr,
    point: Ptr,
) -> crate::view::Components<3> {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<12>::new(None));
        let result_2 = result_2_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        ffi::lich_camera_project(
            this.add(CAMERA_MODELVIEW_MATRIX),
            this.add(CAMERA_PROJECTION_MATRIX),
            this.add(CAMERA_VIEWPORT),
            point.add(VEC3_ENTRIES),
            result_2.add(VEC3_ENTRIES),
        );
        crate::view::Components::<3>::load(result_2)
    }
}

// Camera::ProjectPoint
pub(crate) unsafe extern "C" fn camera_project_point_2(
    this: Ptr,
    x: f32,
    y: f32,
    z: f32,
) -> crate::view::Components<3> {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            ffi::camera_project_point(
                this,
                tmp.create(|dst| {
                    (view::Components::<3>([x, y, z])).store(dst);
                }),
            )
        }
    }
}

// Camera::worldToScreen

// Transform from world coordinates to screen coordinates
pub(crate) unsafe extern "C" fn camera_world_to_screen(
    this: Ptr,
    mut point: crate::view::Components<3>,
) -> crate::view::Components<3> {
    let point = (&raw mut point).cast::<u8>();

    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<12>::new(None));
        let result_2 = result_2_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        ffi::lich_camera_project(
            this.add(CAMERA_MODELVIEW_MATRIX),
            this.add(CAMERA_PROJECTION_MATRIX),
            this.add(CAMERA_VIEWPORT),
            point.add(VEC3_ENTRIES),
            result_2.add(VEC3_ENTRIES),
        );
        crate::view::Components::<3>::load(result_2)
    }
}

// GetAspectRatio
pub(crate) unsafe extern "C" fn get_aspect_ratio() -> f32 {
    unsafe {
        let gi: Ptr = ffi::graphics_instance();
        (*gi.add(GRAPHICS_VIEWPORT_DIM).wrapping_add(8).cast::<i32>() as f32)
            / (*gi.add(GRAPHICS_VIEWPORT_DIM).wrapping_add(12).cast::<i32>() as f32)
    }
}

// Camera::GetPerspectiveMatrix
pub(crate) unsafe extern "C" fn camera_get_perspective_matrix(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let result_2_storage = std::pin::pin!(Storage::<64>::new(None));
        let result_2 = result_2_storage.create(|dst| {
            ffi::init_mat4(dst);
        });
        ffi::lich_camera_perspective(
            *this.add(CAMERA_TARGET_HORZ_FOV).cast::<f32>(),
            ffi::get_aspect_ratio(),
            *this.add(CAMERA_NEAR_PLANE).cast::<f32>(),
            *this.add(CAMERA_FLEXIBLE_FOV).cast::<bool>(),
            result_2.add(MAT4_ENTRIES),
        );
        ffi::init_mat4_2(output, result_2);
        output
    }
}

// Camera::SetFOV

// Set the camera field of view
pub(crate) unsafe extern "C" fn camera_set_fov(this: Ptr, degrees: f32) {
    unsafe {
        if *this.add(CAMERA_VIEW_LOCKED).cast::<bool>() {
            return;
        }
        *this.add(CAMERA_TARGET_HORZ_FOV).cast::<f32>() = degrees;
    }
}

// Camera::DrawSafeZone
pub(crate) unsafe extern "C" fn camera_draw_safe_zone(this: Ptr) {
    unsafe {
        let _p353 = crate::graphics::frame_timers::gpu_zone(c"DrawSafeZone");
        let gl_state_storage = std::pin::pin!(Storage::<20>::new(None));
        let gl_state = gl_state_storage.create(|dst| {
            ffi::init_gl_state(dst);
        });
        *gl_state.add(GL_STATE_BLEND).cast::<bool>() = true;
        *gl_state.add(GL_STATE_CULL_FACE).cast::<bool>() = false;
        *gl_state.add(GL_STATE_DEPTH_TEST).cast::<bool>() = false;
        *gl_state.add(GL_STATE_DEPTH_WRITE).cast::<bool>() = false;
        ffi::graphics_set_gl_state(ffi::graphics_instance(), gl_state);
        let shader_id: i32 = {
            let tmp = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_return_program(
                ffi::shaders_instance(),
                tmp.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"simple_2d"));
                }),
            )
        };
        ffi::shaders_set_program(ffi::shaders_instance(), shader_id);
        let proj_storage = std::pin::pin!(Storage::<64>::new(None));
        let proj = {
            let tmp_2 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_3 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_4 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_5 = std::pin::pin!(Storage::<4>::new(None));
            let tmp_6 = std::pin::pin!(Storage::<64>::new(None));
            proj_storage.create(|dst| {
                ffi::reverse_z(
                    dst,
                    tmp_6.create(|dst| {
                        ffi::glm_ortho(
                            dst,
                            tmp_2.put(-1.0f32),
                            tmp_3.put(1.0f32),
                            tmp_4.put(-1.0f32),
                            tmp_5.put(1.0f32),
                        );
                    }),
                );
            })
        };
        {
            let tmp_7 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            ffi::shaders_set_uniform_mat4(
                ffi::shaders_instance(),
                tmp_7.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"mvp_mat"));
                }),
                proj,
            );
        }
        {
            let tmp_8 = std::pin::pin!(Storage::<32>::new(Some(ffi::drop_basic_string)));
            let tmp_9 = std::pin::pin!(Storage::<16>::new(None));
            ffi::shaders_set_uniform_vec4(
                ffi::shaders_instance(),
                tmp_8.create(|dst| {
                    ffi::init_basic_string(dst, c_text(c"color"));
                }),
                tmp_9.create(|dst| {
                    (view::Components::<4>::splat(1.0f32)).store(dst);
                }),
            );
        }
        ffi::graphics_set_line_width(ffi::graphics_instance(), 1i32);
        let data_storage = std::pin::pin!(Storage::<216>::new(None));
        let data = data_storage.create(|dst| {
            zero_bytes(dst, 216);
        });
        ffi::lich_camera_safe_zone(
            *this.add(CAMERA_TARGET_HORZ_FOV).cast::<f32>(),
            ffi::get_aspect_ratio(),
            *this.add(CAMERA_NEAR_PLANE).cast::<f32>(),
            data,
        );
        static ONCE_SAFE_ZONE_VBO: OnceValue<20> = OnceValue::new(Some(ffi::drop_vbo_container));
        let safe_zone_vbo = ONCE_SAFE_ZONE_VBO.get(|dst| {
            ffi::init_vbo_container(dst);
        });
        ffi::vbo_container_fill(
            safe_zone_vbo,
            ((K_VBO_DYNAMIC as i32) | (K_VBO_FLOAT as i32)) as i8,
            216u64 as u32,
            data,
        );
        // Overgrowth Online (GL 4.6 stage 2.4): the safe zone's lines (positions only)
        static ONCE_LAYOUT: OnceValue<96> = OnceValue::new(Some(ffi::drop_vertex_layout));
        let layout = ONCE_LAYOUT.get(|dst| {
            ffi::init_vertex_layout(dst);
        });
        if ffi::vertex_layout_count(layout) == 0i32 {
            ffi::vertex_layout_add(layout, c_text(c"vert_coord"), 0i32 as u32, 3i32);
        }
        let vbos_storage = std::pin::pin!(Storage::<8>::new(None));
        let vbos = vbos_storage.create(|dst| {
            {
                zero_bytes(dst, 8);
                *dst.add(0).cast::<Ptr>() = safe_zone_vbo;
            };
        });
        ffi::graphics_begin_vertex_layout(
            ffi::graphics_instance(),
            layout,
            shader_id,
            vbos,
            0i32 as u32,
        );
        ffi::graphics_draw_arrays(ffi::graphics_instance(), 1i32 as u32, 0i32, 16i32 as u32);
        ffi::graphics_draw_arrays(ffi::graphics_instance(), 1i32 as u32, 16i32, 2i32 as u32);
        ffi::graphics_end_vertex_layout(ffi::graphics_instance());
        ffi::graphics_reset_vertex_attrib_arrays(ffi::graphics_instance());
    }
}

// Camera::CalcFacing

// Calculate camera forward vector
pub(crate) unsafe extern "C" fn camera_calc_facing(this: Ptr) {
    unsafe {
        ffi::lich_camera_facing(
            ffi::camera_get_x_rotation(this),
            ffi::camera_get_y_rotation(this),
            this.add(CAMERA_FACING).add(VEC3_ENTRIES),
            this.add(CAMERA_FLAT_FACING).add(VEC3_ENTRIES),
        );
    }
}

// Camera::calcUp

// Calculate camera up vector
pub(crate) unsafe extern "C" fn camera_calc_up(this: Ptr) {
    unsafe {
        ffi::lich_camera_up(
            ffi::camera_get_x_rotation(this),
            ffi::camera_get_y_rotation(this),
            ffi::camera_get_z_rotation(this),
            this.add(CAMERA_UP).add(VEC3_ENTRIES),
        );
    }
}

// Camera::calcFrustumPlanes

// Calculate the view frustum planes
pub(crate) unsafe extern "C" fn camera_calc_frustum_planes(this: Ptr, p: Ptr, mv: Ptr) {
    unsafe {
        let planes_storage = std::pin::pin!(Storage::<96>::new(None));
        let planes = planes_storage.create(|dst| {
            zero_bytes(dst, 96);
        });
        ffi::lich_camera_frustum(p.add(MAT4_ENTRIES), mv.add(MAT4_ENTRIES), planes);
        ffi::memcpy(this.add(CAMERA_FRUSTUM_PLANES), planes, 96u64);
        // Keep Camera's public replicated planes valid for native consumers.
        {
            let mut i: i32 = 0i32;
            while i < 6i32 {
                {
                    (array_element::<64>(this.add(CAMERA_SIMD_FRUSTUM_PLANES), i as isize))
                        .add(SIMD_PLANE_NORMAL_X)
                        .cast::<[f32; 4]>()
                        .write([*(array_element::<16>(planes, i as isize)).cast::<f32>(); 4]);
                    (array_element::<64>(this.add(CAMERA_SIMD_FRUSTUM_PLANES), i as isize))
                        .add(SIMD_PLANE_NORMAL_Y)
                        .cast::<[f32; 4]>()
                        .write(
                            [*((array_element::<16>(planes, i as isize)).wrapping_add(4))
                                .cast::<f32>(); 4],
                        );
                    (array_element::<64>(this.add(CAMERA_SIMD_FRUSTUM_PLANES), i as isize))
                        .add(SIMD_PLANE_NORMAL_Z)
                        .cast::<[f32; 4]>()
                        .write(
                            [*((array_element::<16>(planes, i as isize)).wrapping_add(8))
                                .cast::<f32>(); 4],
                        );
                    (array_element::<64>(this.add(CAMERA_SIMD_FRUSTUM_PLANES), i as isize))
                        .add(SIMD_PLANE_D)
                        .cast::<[f32; 4]>()
                        .write(
                            [*((array_element::<16>(planes, i as isize)).wrapping_add(12))
                                .cast::<f32>(); 4],
                        );
                }
                i = i.wrapping_add(1i32);
            }
        }
    }
}

// Camera::checkSphereInFrustum

// Check if a sphere is visible
pub(crate) unsafe extern "C" fn camera_check_sphere_in_frustum(
    this: Ptr,
    mut where_value: crate::view::Components<3>,
    radius: f32,
) -> i32 {
    let where_value = (&raw mut where_value).cast::<u8>();
    unsafe {
        ffi::lich_camera_sphere(
            this.add(CAMERA_FRUSTUM_PLANES),
            where_value.add(VEC3_ENTRIES),
            radius,
        )
    }
}

// Camera::checkSpheresInFrustum
pub(crate) unsafe extern "C" fn camera_check_spheres_in_frustum(
    this: Ptr,
    count: i32,
    where_x: Ptr,
    where_y: Ptr,
    where_z: Ptr,
    radius: f32,
    cull_distance_squared: f32,
    is_visible_result: Ptr,
) {
    unsafe {
        {
            let tmp = std::pin::pin!(Storage::<12>::new(None));
            ffi::lich_camera_spheres(
                this.add(CAMERA_FRUSTUM_PLANES),
                (tmp.create(|dst| {
                    ffi::camera_get_pos(this).store(dst);
                }))
                .add(VEC3_ENTRIES),
                count,
                where_x,
                where_y,
                where_z,
                radius,
                cull_distance_squared,
                is_visible_result,
            );
        }
    }
}

// Camera::checkBoxInFrustum

// Check if a box is visible
pub(crate) unsafe extern "C" fn camera_check_box_in_frustum(
    this: Ptr,
    mut start: crate::view::Components<3>,
    mut end: crate::view::Components<3>,
) -> i32 {
    let start = (&raw mut start).cast::<u8>();
    let end = (&raw mut end).cast::<u8>();
    unsafe {
        ffi::lich_camera_box(
            this.add(CAMERA_FRUSTUM_PLANES),
            start.add(VEC3_ENTRIES),
            end.add(VEC3_ENTRIES),
        )
    }
}

// Camera::GetVelocity
pub(crate) unsafe extern "C" fn camera_get_velocity(this: Ptr) -> Ptr {
    unsafe { this.add(CAMERA_VELOCITY) }
}

// Camera::SetVelocity
pub(crate) unsafe extern "C" fn camera_set_velocity(this: Ptr, vel: Ptr) {
    unsafe {
        if *this.add(CAMERA_VIEW_LOCKED).cast::<bool>() {
            return;
        }
        view::Components::<3>::load(vel).store(this.add(CAMERA_VELOCITY));
    }
}

// Camera::reset
pub(crate) unsafe extern "C" fn camera_reset(this: Ptr) {
    unsafe {
        *this.add(CAMERA_TARGET_HORZ_FOV).cast::<f32>() = 90.0f32;
        *this.add(CAMERA_NEAR_PLANE).cast::<f32>() = 0.1_f32;
        *this.add(CAMERA_FAR_PLANE).cast::<f32>() = 1000.0f32;
        *this.add(CAMERA_CHASE_DISTANCE).cast::<f32>() = 0.0f32;
        *this.add(CAMERA_OLD_CHASE_DISTANCE).cast::<f32>() = 0.0f32;
        *this.add(CAMERA_Y_ROTATION).cast::<f32>() = 0.0f32;
        *this.add(CAMERA_X_ROTATION).cast::<f32>() = 0.0f32;
        *this.add(CAMERA_Z_ROTATION).cast::<f32>() = 0.0f32;
        *this.add(CAMERA_OLD_Y_ROTATION).cast::<f32>() = 0.0f32;
        *this.add(CAMERA_OLD_X_ROTATION).cast::<f32>() = 0.0f32;
        *this.add(CAMERA_OLD_Z_ROTATION).cast::<f32>() = 0.0f32;
        *this.add(CAMERA_INTERP_STEPS).cast::<i32>() = 1i32;
        *this.add(CAMERA_INTERP_PROGRESS).cast::<i32>() = 0i32;
        *this.add(CAMERA_FLAGS).cast::<i32>() = 0i32;
        *this.add(CAMERA_FLEXIBLE_FOV).cast::<bool>() = true;
    }
}

// Camera::SetInterpSteps
pub(crate) unsafe extern "C" fn camera_set_interp_steps(this: Ptr, num_steps: i32) {
    unsafe {
        *this.add(CAMERA_INTERP_STEPS).cast::<i32>() = num_steps;
        *this.add(CAMERA_INTERP_PROGRESS).cast::<i32>() = 0i32;
    }
}

// Camera::IncrementProgress
pub(crate) unsafe extern "C" fn camera_increment_progress(this: Ptr) {
    unsafe {
        *this.add(CAMERA_INTERP_PROGRESS).cast::<i32>() = ffi::lich_camera_advance(
            *this.add(CAMERA_INTERP_PROGRESS).cast::<i32>(),
            *this.add(CAMERA_INTERP_STEPS).cast::<i32>(),
        );
    }
}

// Camera::GetViewMatrix
pub(crate) unsafe extern "C" fn camera_get_view_matrix(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let view_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let view_mat = view_mat_storage.create(|dst| {
            ffi::init_mat4(dst);
        });
        {
            let mut i: i32 = 0i32;
            while i < 16i32 {
                {
                    *(array_element::<4>(view_mat.add(MAT4_ENTRIES), i as isize)).cast::<f32>() =
                        *(array_element::<4>(this.add(CAMERA_MODELVIEW_MATRIX), i as isize))
                            .cast::<f32>();
                }
                i = i.wrapping_add(1i32);
            }
        }
        ffi::init_mat4_2(output, view_mat);
        output
    }
}

// Camera::GetProjMatrix
pub(crate) unsafe extern "C" fn camera_get_proj_matrix(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let projection_storage = std::pin::pin!(Storage::<64>::new(None));
        let projection = projection_storage.create(|dst| {
            ffi::camera_get_unjittered_proj_matrix(dst, this);
        });
        ffi::lich_camera_jitter(
            projection.add(MAT4_ENTRIES),
            *this.add(CAMERA_JITTER).cast::<f32>(),
            *this.add(CAMERA_JITTER).wrapping_add(4).cast::<f32>(),
        );
        ffi::init_mat4_2(output, projection);
        output
    }
}

// Camera::GetUnjitteredProjMatrix
pub(crate) unsafe extern "C" fn camera_get_unjittered_proj_matrix(output: Ptr, this: Ptr) -> Ptr {
    unsafe {
        let proj_mat_storage = std::pin::pin!(Storage::<64>::new(None));
        let proj_mat = proj_mat_storage.create(|dst| {
            ffi::init_mat4(dst);
        });
        {
            let mut i: i32 = 0i32;
            while i < 16i32 {
                {
                    *(array_element::<4>(proj_mat.add(MAT4_ENTRIES), i as isize)).cast::<f32>() =
                        *(array_element::<4>(this.add(CAMERA_PROJECTION_MATRIX), i as isize))
                            .cast::<f32>();
                }
                i = i.wrapping_add(1i32);
            }
        }
        ffi::init_mat4_2(output, proj_mat);
        output
    }
}

// Camera::SetJitter
pub(crate) unsafe extern "C" fn camera_set_jitter(this: Ptr, clip_x: f32, clip_y: f32) {
    unsafe {
        *this.add(CAMERA_JITTER).cast::<f32>() = clip_x;
        *this.add(CAMERA_JITTER).wrapping_add(4).cast::<f32>() = clip_y;
    }
}

// Camera::SetAutoCamera
pub(crate) unsafe extern "C" fn camera_set_auto_camera(this: Ptr, val: bool) {
    unsafe {
        *this.add(CAMERA_AUTO_CAMERA).cast::<bool>() = val;
    }
}

// Camera::GetAutoCamera
pub(crate) unsafe extern "C" fn camera_get_auto_camera(this: Ptr) -> bool {
    unsafe { *this.add(CAMERA_AUTO_CAMERA).cast::<bool>() }
}

// Camera::GetInterpWeight
pub(crate) unsafe extern "C" fn camera_get_interp_weight(this: Ptr) -> f32 {
    unsafe {
        ffi::timer_get_interp_weight_x(
            ffi::global_game_timer(),
            *this.add(CAMERA_INTERP_STEPS).cast::<i32>(),
            *this.add(CAMERA_INTERP_PROGRESS).cast::<i32>(),
        )
    }
}

// Camera::GetCenterVel
pub(crate) unsafe extern "C" fn camera_get_center_vel(this: Ptr) -> crate::view::Components<3> {
    unsafe {
        let velocity_storage = std::pin::pin!(Storage::<12>::new(None));
        let velocity = velocity_storage.create(|dst| {
            (view::Components::<3>::splat(0.0)).store(dst);
        });
        ffi::lich_camera_velocity(
            this.add(CAMERA_OLD_POS).add(VEC3_ENTRIES),
            this.add(CAMERA_POS).add(VEC3_ENTRIES),
            *ffi::global_game_timer()
                .add(TIMER_SIMULATIONS_PER_SECOND)
                .cast::<i32>() as f32,
            *this.add(CAMERA_INTERP_STEPS).cast::<i32>() as f32,
            velocity.add(VEC3_ENTRIES),
        );
        crate::view::Components::<3>::load(velocity)
    }
}

// Camera::GetFlags
pub(crate) unsafe extern "C" fn camera_get_flags(this: Ptr) -> i32 {
    unsafe { *this.add(CAMERA_FLAGS).cast::<i32>() }
}

// Camera::SetFlags
pub(crate) unsafe extern "C" fn camera_set_flags(this: Ptr, val: i32) {
    unsafe {
        *this.add(CAMERA_FLAGS).cast::<i32>() = val;
    }
}

pub(crate) unsafe fn attach(camera: Ptr, owner: Ptr) {
    unsafe {
        camera_reset(camera);
        camera
            .add(CAMERA_M_CAMERA_OBJECT)
            .cast::<Ptr>()
            .write(owner);
    }
}
