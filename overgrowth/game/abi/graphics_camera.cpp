// ABI storage, native library calls and class dispatch for Graphics/camera.
// Game logic lives in ../src/graphics/camera.rs.
#include "support.h"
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
#include "camera.h"

#include <Graphics/reversez.h>
#include <Graphics/graphics.h>
#include <Graphics/vbocontainer.h>
#include <Graphics/shaders.h>

#include <Internal/timer.h>
#include <Internal/profiler.h>

#include <UserInput/input.h>
#include <Math/vec3math.h>
#include <Wrappers/glm.h>
#include <Main/engine.h>
#include <Online/online.h>

#include <cstring>
#include <cmath>

using CameraInput = const float *;
using CameraPlanes = const float (*)[4];
struct LichCameraSample {
    float center[3];
    float pitch, yaw, roll, chase;
};
static_assert(sizeof(LichCameraSample) == 7 * sizeof(float), "Unexpected camera sample ABI");
extern "C" {
int lich_camera_advance(int, int);
float lich_camera_mix(float, float, float);
float lich_camera_previous_yaw(float, float);
void lich_camera_angles(CameraInput, CameraInput, float *, float *);
void lich_camera_facing(float, float, float *, float *);
void lich_camera_up(float, float, float, float *);
void lich_camera_relative(CameraInput, CameraInput, float, float, float, float *);
void lich_camera_position(CameraInput, CameraInput, float, float *);
void lich_camera_velocity(CameraInput, CameraInput, float, float, float *);
void lich_camera_frame(const LichCameraSample *, float, float *, float *, float *,
                       float *, float *, float *, float *);
void lich_camera_shadow(CameraInput, CameraInput, float, float, float *, float *, float *);
float lich_camera_min_fov(float);
float lich_camera_vertical_fov(float, float);
void lich_camera_perspective(float, float, float, bool, float *);
void lich_camera_jitter(float *, float, float);
void lich_camera_safe_zone(float, float, float, float (*)[3]);
void lich_camera_project(CameraInput, CameraInput, const int *, CameraInput, float *);
void lich_camera_unproject(CameraInput, CameraInput, const int *, float, float, float *);
void lich_camera_ray(CameraInput, CameraInput, float *);
void lich_camera_mouse(CameraInput, CameraInput, const int *, float, float, CameraInput, CameraInput, float *);
void lich_camera_frustum(CameraInput, CameraInput, float (*)[4]);
int lich_camera_sphere(CameraPlanes, CameraInput, float);
int lich_camera_box(CameraPlanes, CameraInput, CameraInput);
void lich_camera_spheres(CameraPlanes, CameraInput, int, CameraInput, CameraInput, CameraInput,
                         float, float, uint32_t *);
}

//-----------------------------------------------------------------------------
// Functions
//-----------------------------------------------------------------------------

extern Timer game_timer;

// Apply the camera viewpoint to the view matrix

// Transform from world coordinates to screen coordinates

float GetAspectRatio();

float TargetVertFovFromHorz(float target_horz_fov);

float VertFOVFromHorz(float target_horz_fov, float aspect_ratio);

// Set the camera field of view

// Calculate camera forward vector

// Calculate camera up vector

// Calculate the view frustum planes

// Check if a sphere is visible

// Check if a box is visible

/*
void Camera::PrintDifferences( const Camera& cam )
{
    LOGI << "Following things are different" << std::endl;

    if( facing != cam.facing )
    {
        LOGI << "facing" << std::endl;
    }

    if( flat_facing != cam.flat_facing )
    {
        LOGI << "flat_facing" << std::endl;
    }

    if( target_horz_fov != cam.target_horz_fov )
    {
        LOGI << "target_horz_fov" << std::endl;
    }

    if( near_plane != cam.near_plane )
    {
        LOGI << "near_plane" << std::endl;
    }

    if( far_plane != cam.far_plane )
    {
        LOGI << "far_plane" << std::endl;
    }

    if( chase_distance != cam.chase_distance )
    {
        LOGI << "chase_distance" << std::endl;
    }

    if( old_chase_distance != cam.old_chase_distance )
    {
        LOGI << "old_chase_distance" << std::endl;
    }

    if( interp_chase_distance != cam.interp_chase_distance )
    {
        LOGI << "interp_chase_distance" << std::endl;
    }

    if( velocity != cam.velocity )
    {
        LOGI << "velocity" << std::endl;
    }

    if( up != cam.up )
    {
        LOGI << "up" << std::endl;
    }

    if( shake_facing != cam.shake_facing )
    {
        LOGI << "shake_facing" << std::endl;
    }

    if( pos != cam.pos )
    {
        LOGI << "pos" << std::endl;
    }

    if( old_pos != cam.old_pos )
    {
        LOGI << "old_pos" << std::endl;
    }

    if( interp_pos != cam.interp_pos )
    {
        LOGI << "interp_pos" << std::endl;
    }

    if( x_rotation != cam.x_rotation )
    {
        LOGI << "x_rotation" << std::endl;
    }

    if( y_rotation != cam.y_rotation )
    {
        LOGI << "y_rotation" << std::endl;
    }

    if( z_rotation != cam.z_rotation )
    {
        LOGI << "z_rotation" << std::endl;
    }

    if( old_x_rotation != cam.old_x_rotation )
    {
        LOGI << "old_x_rotation" << std::endl;
    }

    if( old_y_rotation != cam.old_y_rotation )
    {
        LOGI << "old_y_rotation" << std::endl;
    }

    if( old_z_rotation != cam.old_z_rotation )
    {
        LOGI << "old_z_rotation" << std::endl;
    }

    if( collision_detection != cam.collision_detection )
    {
        LOGI << "collision_detection" << std::endl;
    }

    if( shake_amount != cam.shake_amount )
    {
        LOGI << "shake_amount" << std::endl;
    }

    if( cameraViewMatrix != cam.cameraViewMatrix )
    {
        LOGI << "cameraViewMatrix" << std::endl;
    }

    if( inverseCameraViewMatrix != cam.inverseCameraViewMatrix )
    {
        LOGI << "inverseCameraViewMatrix" << std::endl;
    }

    if( lightProjectionMatrix != cam.lightProjectionMatrix )
    {
        LOGI << "lightProjectionMatrix" << std::endl;
    }

    if( lightViewMatrix != cam.lightViewMatrix )
    {
        LOGI << "lightViewMatrix" << std::endl;
    }

    if( mouseray != cam.mouseray )
    {
        LOGI << "mouseray" << std::endl;
    }

    //modelview_matrix[16];
    //projection_matrix[16];
    //viewport[4];

    if( interp_steps != cam.interp_steps )
    {
        LOGI << "interp_steps" << std::endl;
    }

    if( interp_progress != cam.interp_progress )
    {
        LOGI << "interp_progress" << std::endl;
    }

    if( auto_camera != cam.auto_camera )
    {
        LOGI << "auto_camera" << std::endl;
    }

    if( flags_ != cam.flags_ )
    {
        LOGI << "flags_" << std::endl;
    }

    if( prev_view_mat != cam.prev_view_mat )
    {
        LOGI << "prev_view_mat" << std::endl;
    }

    if( near_blur_amount != cam.near_blur_amount )
    {
        LOGI << "near_blur_amount" << std::endl;
    }

    if( far_blur_amount != cam.far_blur_amount )
    {
        LOGI << "far_blur_amount" << std::endl;
    }

    if( near_sharp_dist != cam.near_sharp_dist )
    {
        LOGI << "near_sharp_dist" << std::endl;
    }

    if( far_sharp_dist != cam.far_sharp_dist )
    {
        LOGI << "far_sharp_dist" << std::endl;
    }

    if( near_blur_transition_size != cam.near_blur_transition_size )
    {
        LOGI << "near_blur_transition_size" << std::endl;
    }

    if( far_blur_transition_size != cam.far_blur_transition_size )
    {
        LOGI << "far_blur_transition_size" << std::endl;
    }

    //frustumPlanes[6][4];

    if( biasMatrix != cam.biasMatrix )
    {
        LOGI << "biasMatrix" << std::endl;
    }

    if( flexible_fov != cam.flexible_fov )
    {
        LOGI << "flexible_fov" << std::endl;
    }

    LOGI << "end camera diff" << std::endl;
}
*/

namespace { namespace check_CAMERA_FACING { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, facing)==4, "Check CAMERA_FACING offset"); } }
namespace { namespace check_CAMERA_FLAT_FACING { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, flat_facing)==16, "Check CAMERA_FLAT_FACING offset"); } }
namespace { namespace check_CAMERA_VIEW_LOCKED { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, view_locked_)==0, "Check CAMERA_VIEW_LOCKED offset"); } }
namespace { namespace check_CAMERA_CHASE_DISTANCE { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, chase_distance)==40, "Check CAMERA_CHASE_DISTANCE offset"); } }
namespace { namespace check_CAMERA_OLD_CHASE_DISTANCE { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, old_chase_distance)==44, "Check CAMERA_OLD_CHASE_DISTANCE offset"); } }
namespace { namespace check_CAMERA_Y_ROTATION { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, y_rotation)==112, "Check CAMERA_Y_ROTATION offset"); } }
namespace { namespace check_CAMERA_OLD_Y_ROTATION { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, old_y_rotation)==124, "Check CAMERA_OLD_Y_ROTATION offset"); } }
namespace { namespace check_CAMERA_X_ROTATION { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, x_rotation)==116, "Check CAMERA_X_ROTATION offset"); } }
namespace { namespace check_CAMERA_OLD_X_ROTATION { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, old_x_rotation)==128, "Check CAMERA_OLD_X_ROTATION offset"); } }
namespace { namespace check_CAMERA_OLD_POS { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, old_pos)==88, "Check CAMERA_OLD_POS offset"); } }
namespace { namespace check_CAMERA_POS { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, pos)==76, "Check CAMERA_POS offset"); } }
namespace { namespace check_CAMERA_Z_ROTATION { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, z_rotation)==120, "Check CAMERA_Z_ROTATION offset"); } }
namespace { namespace check_CAMERA_OLD_Z_ROTATION { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, old_z_rotation)==132, "Check CAMERA_OLD_Z_ROTATION offset"); } }
namespace { namespace check_CAMERA_INTERP_CHASE_DISTANCE { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, interp_chase_distance)==48, "Check CAMERA_INTERP_CHASE_DISTANCE offset"); } }
namespace { namespace check_CAMERA_NEAR_BLUR_AMOUNT { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, near_blur_amount)==660, "Check CAMERA_NEAR_BLUR_AMOUNT offset"); } }
namespace { namespace check_CAMERA_FAR_BLUR_AMOUNT { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, far_blur_amount)==664, "Check CAMERA_FAR_BLUR_AMOUNT offset"); } }
namespace { namespace check_CAMERA_NEAR_SHARP_DIST { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, near_sharp_dist)==668, "Check CAMERA_NEAR_SHARP_DIST offset"); } }
namespace { namespace check_CAMERA_FAR_SHARP_DIST { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, far_sharp_dist)==672, "Check CAMERA_FAR_SHARP_DIST offset"); } }
namespace { namespace check_CAMERA_NEAR_BLUR_TRANSITION_SIZE { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, near_blur_transition_size)==676, "Check CAMERA_NEAR_BLUR_TRANSITION_SIZE offset"); } }
namespace { namespace check_CAMERA_FAR_BLUR_TRANSITION_SIZE { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, far_blur_transition_size)==680, "Check CAMERA_FAR_BLUR_TRANSITION_SIZE offset"); } }
namespace { namespace check_CAMERA_M_CAMERA_OBJECT { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, m_camera_object)==1240, "Check CAMERA_M_CAMERA_OBJECT offset"); } }
namespace { namespace check_CAMERA_MODELVIEW_MATRIX { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, modelview_matrix)==404, "Check CAMERA_MODELVIEW_MATRIX offset"); } }
namespace { namespace check_CAMERA_PROJECTION_MATRIX { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, projection_matrix)==468, "Check CAMERA_PROJECTION_MATRIX offset"); } }
namespace { namespace check_CAMERA_UP { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, up)==64, "Check CAMERA_UP offset"); } }
namespace { namespace check_VEC3_ENTRIES { using lc_type=vec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3_ENTRIES offset"); } }
namespace { namespace check_CAMERA_INTERP_POS { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, interp_pos)==100, "Check CAMERA_INTERP_POS offset"); } }
namespace { namespace check_CAMERA_MOUSERAY { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, mouseray)==392, "Check CAMERA_MOUSERAY offset"); } }
namespace { namespace check_CAMERA_NEAR_PLANE { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, near_plane)==32, "Check CAMERA_NEAR_PLANE offset"); } }
namespace { namespace check_CAMERA_FAR_PLANE { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, far_plane)==36, "Check CAMERA_FAR_PLANE offset"); } }
namespace { namespace check_CAMERA_TARGET_HORZ_FOV { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, target_horz_fov)==28, "Check CAMERA_TARGET_HORZ_FOV offset"); } }
namespace { namespace check_CAMERA_INVERSE_CAMERA_VIEW_MATRIX { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, inverseCameraViewMatrix)==200, "Check CAMERA_INVERSE_CAMERA_VIEW_MATRIX offset"); } }
namespace { namespace check_CAMERA_CAMERA_VIEW_MATRIX { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, cameraViewMatrix)==136, "Check CAMERA_CAMERA_VIEW_MATRIX offset"); } }
namespace { namespace check_CAMERA_LIGHT_PROJECTION_MATRIX { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, lightProjectionMatrix)==264, "Check CAMERA_LIGHT_PROJECTION_MATRIX offset"); } }
namespace { namespace check_CAMERA_LIGHT_VIEW_MATRIX { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, lightViewMatrix)==328, "Check CAMERA_LIGHT_VIEW_MATRIX offset"); } }
namespace { namespace check_MAT4_ENTRIES { using lc_type=mat4; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check MAT4_ENTRIES offset"); } }
namespace { namespace check_LICH_CAMERA_SAMPLE_CENTER { using lc_type=LichCameraSample; static_assert(__builtin_offsetof(lc_type, center)==0, "Check LICH_CAMERA_SAMPLE_CENTER offset"); } }
namespace { namespace check_LICH_CAMERA_SAMPLE_PITCH { using lc_type=LichCameraSample; static_assert(__builtin_offsetof(lc_type, pitch)==12, "Check LICH_CAMERA_SAMPLE_PITCH offset"); } }
namespace { namespace check_LICH_CAMERA_SAMPLE_YAW { using lc_type=LichCameraSample; static_assert(__builtin_offsetof(lc_type, yaw)==16, "Check LICH_CAMERA_SAMPLE_YAW offset"); } }
namespace { namespace check_LICH_CAMERA_SAMPLE_ROLL { using lc_type=LichCameraSample; static_assert(__builtin_offsetof(lc_type, roll)==20, "Check LICH_CAMERA_SAMPLE_ROLL offset"); } }
namespace { namespace check_LICH_CAMERA_SAMPLE_CHASE { using lc_type=LichCameraSample; static_assert(__builtin_offsetof(lc_type, chase)==24, "Check LICH_CAMERA_SAMPLE_CHASE offset"); } }
namespace { namespace check_CAMERA_VIEWPORT { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, viewport)==540, "Check CAMERA_VIEWPORT offset"); } }
namespace { namespace check_GRAPHICS_WINDOW_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, window_dims)==1748, "Check GRAPHICS_WINDOW_DIMS offset"); } }
namespace { namespace check_MOUSE_POS { using lc_type=Mouse; static_assert(__builtin_offsetof(lc_type, pos_)==144, "Check MOUSE_POS offset"); } }
namespace { namespace check_GRAPHICS_VIEWPORT_DIM { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, viewport_dim)==1088, "Check GRAPHICS_VIEWPORT_DIM offset"); } }
namespace { namespace check_CAMERA_FLEXIBLE_FOV { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, flexible_fov)==1232, "Check CAMERA_FLEXIBLE_FOV offset"); } }
namespace { namespace check_GL_STATE_BLEND { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend)==2, "Check GL_STATE_BLEND offset"); } }
namespace { namespace check_GL_STATE_CULL_FACE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, cull_face)==1, "Check GL_STATE_CULL_FACE offset"); } }
namespace { namespace check_GL_STATE_DEPTH_TEST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_test)==0, "Check GL_STATE_DEPTH_TEST offset"); } }
namespace { namespace check_GL_STATE_DEPTH_WRITE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_write)==3, "Check GL_STATE_DEPTH_WRITE offset"); } }
namespace { namespace check_CAMERA_FRUSTUM_PLANES { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, frustumPlanes)==684, "Check CAMERA_FRUSTUM_PLANES offset"); } }
namespace { namespace check_CAMERA_SIMD_FRUSTUM_PLANES { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, simdFrustumPlanes)==784, "Check CAMERA_SIMD_FRUSTUM_PLANES offset"); } }
namespace { namespace check_SIMD_PLANE_NORMAL_X { using lc_type=Camera::SIMDPlane; static_assert(__builtin_offsetof(lc_type, normal_x)==0, "Check SIMD_PLANE_NORMAL_X offset"); } }
namespace { namespace check_SIMD_PLANE_NORMAL_Y { using lc_type=Camera::SIMDPlane; static_assert(__builtin_offsetof(lc_type, normal_y)==16, "Check SIMD_PLANE_NORMAL_Y offset"); } }
namespace { namespace check_SIMD_PLANE_NORMAL_Z { using lc_type=Camera::SIMDPlane; static_assert(__builtin_offsetof(lc_type, normal_z)==32, "Check SIMD_PLANE_NORMAL_Z offset"); } }
namespace { namespace check_SIMD_PLANE_D { using lc_type=Camera::SIMDPlane; static_assert(__builtin_offsetof(lc_type, d)==48, "Check SIMD_PLANE_D offset"); } }
namespace { namespace check_CAMERA_VELOCITY { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, velocity)==52, "Check CAMERA_VELOCITY offset"); } }
namespace { namespace check_CAMERA_INTERP_STEPS { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, interp_steps)==556, "Check CAMERA_INTERP_STEPS offset"); } }
namespace { namespace check_CAMERA_INTERP_PROGRESS { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, interp_progress)==560, "Check CAMERA_INTERP_PROGRESS offset"); } }
namespace { namespace check_CAMERA_FLAGS { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, flags_)==568, "Check CAMERA_FLAGS offset"); } }
namespace { namespace check_CAMERA_JITTER { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, jitter_)==532, "Check CAMERA_JITTER offset"); } }
namespace { namespace check_CAMERA_AUTO_CAMERA { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, auto_camera)==564, "Check CAMERA_AUTO_CAMERA offset"); } }
namespace { namespace check_TIMER_SIMULATIONS_PER_SECOND { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, simulations_per_second)==32, "Check TIMER_SIMULATIONS_PER_SECOND offset"); } }

// The Rust constructor initializes both embedded and independent cameras.
static_assert(sizeof(Camera) == 1248 && alignof(Camera) == 16 &&
              offsetof(Camera, prev_view_mat) == 596 &&
              offsetof(Camera, biasMatrix) == 1168 &&
              !std::is_polymorphic<Camera>::value &&
              sizeof(std::_List_node<Camera>) == 1264 &&
              sizeof(ActiveCameras) == 1360 &&
              offsetof(ActiveCameras, virtual_cameras) == 0 &&
              offsetof(ActiveCameras, free_virtual_cameras) == 24 &&
              offsetof(ActiveCameras, cameras) == 48 &&
              offsetof(ActiveCameras, camera_ptrs) == 72 &&
              offsetof(ActiveCameras, preview_camera) == 96 &&
              offsetof(ActiveCameras, active) == 1344 &&
              offsetof(ActiveCameras, active_id) == 1352 &&
              ActiveCameras::kVirtualCameraBase == (1 << 30) &&
              ActiveCameras::kPreviewCameraId == -2, "camera table layout");
