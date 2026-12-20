// ABI storage, native library calls and class dispatch for Physics/bulletobject.
// Game logic lives in ../src/physics/bulletobject.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: bulletobject.cpp
//      Developer: Wolfire Games LLC
//    Description:
//        License: Read below
//-----------------------------------------------------------------------------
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
#include <Physics/bulletobject.h>
#include <Physics/physics.h>

#include <Math/vec3math.h>
#include <Math/vec4math.h>
#include <Math/quaternions.h>

#include <Graphics/geometry.h>
#include <Graphics/graphics.h>

#include <Internal/timer.h>

#if defined(__GNUC__)
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Woverloaded-virtual"
#endif

#include <LinearMath/btTransformUtil.h>

#if defined(__GNUC__)
#pragma GCC diagnostic pop
#endif

#include <Objects/object.h>
#include <Logging/logdata.h>
#include <Utility/assert.h>

#if defined(__GNUC__)
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Woverloaded-virtual"
#endif

#include <btBulletDynamicsCommon.h>

#if defined(__GNUC__)
#pragma GCC diagnostic pop
#endif

extern Timer game_timer;

extern "C" void lich_game_to_gl(const btTransform*,float*);
mat4 SafeGetOpenGLMatrix(const btTransform &t);



// Copyright 2022 Wolfire Games LLC. Apache-2.0. Lichenthrope Bullet adapter.
#include <cstddef>
#include <type_traits>

static_assert(std::is_same<btScalar, float>::value && sizeof(float) == 4 && sizeof(int) == 4,
              "Body interpolation requires single-precision Bullet");
static_assert(std::is_standard_layout<mat4>::value && offsetof(mat4, entries) == 0 &&
              sizeof(mat4) == 16 * sizeof(float), "Unexpected history matrix layout");

extern "C" {
void lich_body_point(const float *, const float *, float *);
void lich_body_apply(const float *, const float *, float *);
void lich_body_origin(const float *, const float *, const float *, float *);
void lich_body_position(const float *, const float *, float *);
void lich_body_display(float *, const float *, const float *);
void lich_body_target_velocity(const float *, const float *, float, int, float *);
float lich_bt_diff_angle(const btTransform *,const btTransform *,btVector3 *);
void lich_body_angular_velocity(const float *, float, float, int, float *);
void lich_body_local_velocity(const float *, const float *, const float *, float *);
void lich_body_add_velocity(const float *, const float *, float *);
float lich_body_inertia(const float *, const float *, const float *, const float *, const float *);
void lich_body_mix_velocity(const float *, const float *, const float *, const float *, float, float *, float *);
int lich_body_mix_origin(const float *, const float *, float, float, float *);
void lich_body_interp_position(const float *, const float *, float, float *);
void lich_body_interp_rotation(const float *, const float *, float, float *);
std::size_t lich_body_history_weight(float, int, int, float, float *);
void lich_body_record(const float *, float *, float *, mat4 *, std::size_t);
}

extern "C" {
void lich_game_from_gl(const float*,const btVector3*,btTransform*);
void lich_game_from_quat(const float*,const btVector3*,btTransform*);
void lich_bt_orientation(const btMatrix3x3*,float*);
void lich_game_restore_inertia(const btVector3*,btVector3*);
int lich_game_awake(int);
}

namespace { namespace check_MAT4_ENTRIES { using lc_type=mat4; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check MAT4_ENTRIES offset"); } }
namespace { namespace check_BULLET_OBJECT_SHAPE { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, shape)==160, "Check BULLET_OBJECT_SHAPE offset"); } }
namespace { namespace check_BULLET_OBJECT_BODY { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, body)==152, "Check BULLET_OBJECT_BODY offset"); } }
namespace { namespace check_PHYSICS_GRAVITY { using lc_type=Physics; static_assert(__builtin_offsetof(lc_type, gravity)==0, "Check PHYSICS_GRAVITY offset"); } }
namespace { namespace check_BULLET_OBJECT_VISIBLE { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, visible)==184, "Check BULLET_OBJECT_VISIBLE offset"); } }
namespace { namespace check_BULLET_OBJECT_TRANSFORM { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, transform)==0, "Check BULLET_OBJECT_TRANSFORM offset"); } }
namespace { namespace check_BULLET_OBJECT_OLD_TRANSFORM { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, old_transform)==64, "Check BULLET_OBJECT_OLD_TRANSFORM offset"); } }
namespace { namespace check_BULLET_OBJECT_TRANSFORM_HISTORY { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, transform_history)==128, "Check BULLET_OBJECT_TRANSFORM_HISTORY offset"); } }
namespace { namespace check_BULLET_OBJECT_SHAPE_DISPOSAL_DATA { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, shape_disposal_data)==176, "Check BULLET_OBJECT_SHAPE_DISPOSAL_DATA offset"); } }
namespace { namespace check_BULLET_OBJECT_COM_OFFSET { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, com_offset)==188, "Check BULLET_OBJECT_COM_OFFSET offset"); } }
namespace { namespace check_BULLET_OBJECT_OWNER_OBJECT { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, owner_object)==208, "Check BULLET_OBJECT_OWNER_OBJECT offset"); } }
namespace { namespace check_BULLET_OBJECT_COLOR { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, color)==216, "Check BULLET_OBJECT_COLOR offset"); } }
namespace { namespace check_BULLET_OBJECT_KEEP_HISTORY { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, keep_history)==229, "Check BULLET_OBJECT_KEEP_HISTORY offset"); } }
namespace { namespace check_SHAPE_DISPOSAL_DATA_FACES { using lc_type=ShapeDisposalData; static_assert(__builtin_offsetof(lc_type, faces)==0, "Check SHAPE_DISPOSAL_DATA_FACES offset"); } }
namespace { namespace check_SHAPE_DISPOSAL_DATA_INDEX_VERT_ARRAY { using lc_type=ShapeDisposalData; static_assert(__builtin_offsetof(lc_type, index_vert_array)==24, "Check SHAPE_DISPOSAL_DATA_INDEX_VERT_ARRAY offset"); } }
namespace { namespace check_SHAPE_DISPOSAL_DATA_TRIANGLE_INFO_MAP { using lc_type=ShapeDisposalData; static_assert(__builtin_offsetof(lc_type, triangle_info_map)==32, "Check SHAPE_DISPOSAL_DATA_TRIANGLE_INFO_MAP offset"); } }
namespace { namespace check_VEC3_ENTRIES { using lc_type=vec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3_ENTRIES offset"); } }
namespace { namespace check_VEC4_ENTRIES { using lc_type=vec4; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC4_ENTRIES offset"); } }
namespace { namespace check_TIMER_TIMESTEP { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, timestep)==8, "Check TIMER_TIMESTEP offset"); } }
namespace { namespace check_QUATERNION_ENTRIES { using lc_type=quaternion; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check QUATERNION_ENTRIES offset"); } }
namespace { namespace check_TIMER_TIMESTEP_ERROR { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, timestep_error)==12, "Check TIMER_TIMESTEP_ERROR offset"); } }

// Storage managed by view/owners.rs.
static_assert(sizeof(std::vector<mat4>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(mat4) == 64, "Element size for mat4");

static_assert(sizeof(vec4) == 16 && sizeof(quaternion) == 16, "Rust construction layout");

static_assert(sizeof(Physics)==16 && offsetof(Physics, gravity)==0 && offsetof(Physics, wind)==12);
