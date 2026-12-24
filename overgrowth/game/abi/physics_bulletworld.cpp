// ABI storage, native library calls and class dispatch for Physics/bulletworld.
// Game logic lives in ../src/physics/bulletworld.rs.
#include "support.h"
#include <cfenv>
static_assert(sizeof(std::fenv_t) == 32 && alignof(std::fenv_t) <= 16, "physics::Floating storage");
//-----------------------------------------------------------------------------
//           Name: bulletworld.cpp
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

#include <Physics/bulletworld.h>
#include <Physics/bullet_jobs.h>
#include <Physics/physics.h>
#include <Physics/bulletobject.h>
#include <Physics/bulletcollision.h>

#include <Graphics/camera.h>
#include <Graphics/geometry.h>
#include <Graphics/particles.h>
#include <Graphics/textures.h>
#include <Graphics/geometry.h>
#include <Graphics/pxdebugdraw.h>
#include <Graphics/model.h>
#include <Graphics/models.h>

#include <Internal/dialogues.h>
#include <Internal/checksum.h>
#include <Internal/filesystem.h>
#include <Internal/profiler.h>
#include <Internal/timer.h>

#include <Sound/sound.h>
#include <UserInput/input.h>
#include <Math/vec3math.h>
#include <GUI/gui.h>
#include <Logging/logdata.h>
#include <Utility/assert.h>

#if defined(__GNUC__)
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Woverloaded-virtual"
#endif

#include <btBulletDynamicsCommon.h>
#include <LinearMath/btGeometryUtil.h>
#include <BulletSoftBody/btSoftBodyHelpers.h>
#include <BulletSoftBody/btSoftBodyRigidBodyCollisionConfiguration.h>
#include <BulletCollision/CollisionDispatch/btInternalEdgeUtility.h>
#include <BulletCollision/CollisionShapes/btShapeHull.h>
#include <BulletCollision/CollisionShapes/btTriangleShape.h>
#include <BulletCollision/Gimpact/btGImpactShape.h>
#include <BulletCollision/Gimpact/btGImpactCollisionAlgorithm.h>
#include <BulletCollision/NarrowPhaseCollision/btRaycastCallback.h>
#include <BulletCollision/CollisionDispatch/btCollisionDispatcherMt.h>
#include <BulletDynamics/Dynamics/btDiscreteDynamicsWorldMt.h>

#if defined(__GNUC__)
#pragma GCC diagnostic pop
#endif

#include <set>

extern bool g_simple_shadows;
extern bool g_level_shadows;
extern Timer game_timer;
// #define ALLOW_SOFTBODY true

#include <Objects/object.h>
#include <cstddef>
#include <type_traits>

static_assert(std::is_same<btScalar, float>::value, "contact math requires single-precision Bullet");

extern ContactAddedCallback gContactAddedCallback;

static_assert(sizeof(int) == 4 && sizeof(float) == 4 &&
              sizeof(vec3) == 12 && offsetof(vec3, entries) == 0, "unexpected vector layout");
static_assert(std::is_standard_layout<SlideCollisionContact>::value &&
              alignof(SlideCollisionContact) == 4 && sizeof(SlideCollisionContact) == 44 &&
              offsetof(SlideCollisionContact, point) == 0 &&
              offsetof(SlideCollisionContact, normal) == 12, "contact layout changed");

#include "Graphics/glstate.h"
#include "Graphics/graphics.h"
#include "Graphics/textures.h"
#include "Graphics/shaders.h"
#include "Graphics/camera.h"
#include "Graphics/sky.h"

void DrawBulletObject(BulletObject &object);

struct CachedShape {
    SharedShapePtr shape;
    ShapeDisposalData disposal_data;
};

typedef std::map<int, CachedShape> CachedMeshShapes;
static_assert(sizeof(CachedShape)==56 && offsetof(CachedShape,disposal_data)==16);

// Adapted from Overgrowth Source/Physics/bulletworld.cpp. Bullet owns
// object storage and virtual operations. See game_bodies.rs for policy.
namespace {
struct BodySettings {
    float friction,restitution,sleepLinear,sleepAngular;
    short group,mask;
};
struct BoneCapsule {
    mat4 transform;
    vec3 center;
    btVector3 points[2];
    float radii[2];
};
struct SlideJoint {
    btTransform frame;
    btVector3 bounds[4];
    float erp,cfm,target,force;
};
static_assert(sizeof(BodySettings)==20 && sizeof(BoneCapsule)==116 &&
              offsetof(BoneCapsule,points)==76 && sizeof(SlideJoint)==144,
              "Review BulletWorld body and constraint layouts");
static_assert(BW_NO_STATIC_COLLISIONS==1 && BW_NO_DYNAMIC_COLLISIONS==2 &&
    BW_STATIC==8 && BW_DECALS_ONLY==16 && BW_ABSTRACT_ITEM==32 &&
    btBroadphaseProxy::DefaultFilter==1 && btBroadphaseProxy::StaticFilter==2 &&
    btBroadphaseProxy::AllFilter==-1 && DecalsOnlyFilter==64, "Review collision layers");
using JointQueue=std::vector<std::pair<BulletObject*,btTypedConstraint*>>;
struct QueueView {btDiscreteDynamicsWorld* world; JointQueue& entries;};
extern "C" {
bool lich_game_body(float,BWFlags,BodySettings*);
float lich_game_primitive(BWFlags,const float*,btVector3*);
void lich_game_bone_matrix(const float*,const float*,float*);
void lich_game_capsule(const float*,const float*,float,BoneCapsule*);
void lich_game_slide_joint(const btTransform*,const float*,const float*,const float*,SlideJoint*);
size_t lich_game_center_hull(float*,size_t,const unsigned*,size_t,float*);
void lich_game_static_entry(const float*,const float*,size_t,const unsigned*,size_t,unsigned,float*,int*);
void lich_game_constraints(QueueView*,BulletObject*,size_t,BulletObject*(*)(QueueView*,size_t),void(*)(QueueView*,size_t));
bool lich_game_link_joint(btDiscreteDynamicsWorld*,btTypedConstraint*,int,btTypedConstraint*(*)(btDiscreteDynamicsWorld*,int));
}
}

// Game constraints keep their C++ owners, registration and activation.
static_assert(sizeof(btScalar) == 4 && sizeof(vec3) == 12 && sizeof(mat4) == 64, "joint scalar ABI");
static_assert(sizeof(btVector3) == 16 && alignof(btVector3) == 4 &&
              sizeof(btMatrix3x3) == 48 && sizeof(btTransform) == 64, "joint transform ABI");
extern "C" {
float lich_joint_ball(const btTransform*, const btTransform*, const float*, btVector3*, btVector3*);
void lich_joint_hinge(const btTransform*, const float*, const float*, btVector3*, btVector3*);
void lich_joint_hinge_range(float, float, float, float*);
void lich_joint_fixed_update(const float*, btMatrix3x3*);
void lich_joint_frames(const btTransform*, const btTransform*, const float*, const float*, const float*,
                       btTransform*, btTransform*);
void lich_joint_angle_axes(const float*, const float*, float (*)[3]);
void lich_joint_torque(const btMatrix3x3*, const btMatrix3x3*, const float*, float, btVector3*, btVector3*);
void lich_joint_anchor(const btTransform*, const float*, float*);
void lich_joint_limits(const float*, const float*, float (*)[3]);
void lich_joint_twist(float, float, const float*, const float*, float (*)[3]);
void lich_joint_strength(float, float*);
void lich_joint_drag(const btTransform*, const float*, const float*, int, btVector3*, btVector3*, float*);
}

namespace {

}

void CenterAtCOMTri(Model &mesh);

namespace { namespace check_VEC3_ENTRIES { using lc_type=vec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3_ENTRIES offset"); } }
namespace { namespace check_BT_MANIFOLD_POINT_M_NORMAL_WORLD_ON_B { using lc_type=btManifoldPoint; static_assert(__builtin_offsetof(lc_type, m_normalWorldOnB)==64, "Check BT_MANIFOLD_POINT_M_NORMAL_WORLD_ON_B offset"); } }
namespace { namespace check_BT_MANIFOLD_POINT_M_COMBINED_FRICTION { using lc_type=btManifoldPoint; static_assert(__builtin_offsetof(lc_type, m_combinedFriction)==84, "Check BT_MANIFOLD_POINT_M_COMBINED_FRICTION offset"); } }
namespace { namespace check_BT_MANIFOLD_POINT_M_COMBINED_RESTITUTION { using lc_type=btManifoldPoint; static_assert(__builtin_offsetof(lc_type, m_combinedRestitution)==96, "Check BT_MANIFOLD_POINT_M_COMBINED_RESTITUTION offset"); } }
namespace { namespace check_BULLET_WORLD_COLLISION_CONFIGURATION { using lc_type=BulletWorld; static_assert(__builtin_offsetof(lc_type, collision_configuration_)==160, "Check BULLET_WORLD_COLLISION_CONFIGURATION offset"); } }
namespace { namespace check_BULLET_WORLD_COLLISION_DISPATCHER { using lc_type=BulletWorld; static_assert(__builtin_offsetof(lc_type, collision_dispatcher_)==144, "Check BULLET_WORLD_COLLISION_DISPATCHER offset"); } }
namespace { namespace check_BULLET_WORLD_BROADPHASE_INTERFACE { using lc_type=BulletWorld; static_assert(__builtin_offsetof(lc_type, broadphase_interface_)==136, "Check BULLET_WORLD_BROADPHASE_INTERFACE offset"); } }
namespace { namespace check_BULLET_WORLD_CONSTRAINT_SOLVER { using lc_type=BulletWorld; static_assert(__builtin_offsetof(lc_type, constraint_solver_)==152, "Check BULLET_WORLD_CONSTRAINT_SOLVER offset"); } }
namespace { namespace check_BULLET_WORLD_DYNAMICS_WORLD { using lc_type=BulletWorld; static_assert(__builtin_offsetof(lc_type, dynamics_world_)==128, "Check BULLET_WORLD_DYNAMICS_WORLD offset"); } }
namespace { namespace check_BULLET_WORLD_SOFT_BODY_WORLD_INFO { using lc_type=BulletWorld; static_assert(__builtin_offsetof(lc_type, soft_body_world_info_)==0, "Check BULLET_WORLD_SOFT_BODY_WORLD_INFO offset"); } }
namespace { namespace check_BT_SOFT_BODY_WORLD_INFO_M_DISPATCHER { using lc_type=btSoftBodyWorldInfo; static_assert(__builtin_offsetof(lc_type, m_dispatcher)==40, "Check BT_SOFT_BODY_WORLD_INFO_M_DISPATCHER offset"); } }
namespace { namespace check_BT_SOFT_BODY_WORLD_INFO_M_BROADPHASE { using lc_type=btSoftBodyWorldInfo; static_assert(__builtin_offsetof(lc_type, m_broadphase)==32, "Check BT_SOFT_BODY_WORLD_INFO_M_BROADPHASE offset"); } }
namespace { namespace check_BT_SOFT_BODY_WORLD_INFO_M_SPARSESDF { using lc_type=btSoftBodyWorldInfo; static_assert(__builtin_offsetof(lc_type, m_sparsesdf)==64, "Check BT_SOFT_BODY_WORLD_INFO_M_SPARSESDF offset"); } }
namespace { namespace check_BT_SOFT_BODY_WORLD_INFO_M_GRAVITY { using lc_type=btSoftBodyWorldInfo; static_assert(__builtin_offsetof(lc_type, m_gravity)==48, "Check BT_SOFT_BODY_WORLD_INFO_M_GRAVITY offset"); } }
namespace { namespace check_BULLET_WORLD_DYNAMIC_OBJECTS { using lc_type=BulletWorld; static_assert(__builtin_offsetof(lc_type, dynamic_objects_)==168, "Check BULLET_WORLD_DYNAMIC_OBJECTS offset"); } }
namespace { namespace check_BULLET_WORLD_STATIC_OBJECTS { using lc_type=BulletWorld; static_assert(__builtin_offsetof(lc_type, static_objects_)==192, "Check BULLET_WORLD_STATIC_OBJECTS offset"); } }
namespace { namespace check_BULLET_WORLD_HULL_SHAPE_CACHE { using lc_type=BulletWorld; static_assert(__builtin_offsetof(lc_type, hull_shape_cache_)==392, "Check BULLET_WORLD_HULL_SHAPE_CACHE offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, btConvexHullShape *>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_BULLET_WORLD_COLLISION_REPORT { using lc_type=BulletWorld; static_assert(__builtin_offsetof(lc_type, collision_report_)==344, "Check BULLET_WORLD_COLLISION_REPORT offset"); } }
namespace { namespace check_BULLET_OBJECT_OWNER_OBJECT { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, owner_object)==208, "Check BULLET_OBJECT_OWNER_OBJECT offset"); } }
namespace { namespace check_MAT4_ENTRIES { using lc_type=mat4; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check MAT4_ENTRIES offset"); } }
namespace { namespace check_SLIDE_COLLISION_INFO_CONTACTS { using lc_type=SlideCollisionInfo; static_assert(__builtin_offsetof(lc_type, contacts)==0, "Check SLIDE_COLLISION_INFO_CONTACTS offset"); } }
namespace { namespace check_CONTACT_RESULT_CALLBACK_M_COLLISION_FILTER_MASK { using lc_type=btCollisionWorld::ContactResultCallback; static_assert(__builtin_offsetof(lc_type, m_collisionFilterMask)==12, "Check CONTACT_RESULT_CALLBACK_M_COLLISION_FILTER_MASK offset"); } }
namespace { namespace check_CONTACT_SLIDE_CALLBACK_COLLISION_INFO { using lc_type=ContactSlideCallback; static_assert(__builtin_offsetof(lc_type, collision_info)==24, "Check CONTACT_SLIDE_CALLBACK_COLLISION_INFO offset"); } }
namespace { namespace check_SWEPT_SLIDE_CALLBACK_START_POS { using lc_type=SweptSlideCallback; static_assert(__builtin_offsetof(lc_type, start_pos)==56, "Check SWEPT_SLIDE_CALLBACK_START_POS offset"); } }
namespace { namespace check_SWEPT_SLIDE_CALLBACK_END_POS { using lc_type=SweptSlideCallback; static_assert(__builtin_offsetof(lc_type, end_pos)==72, "Check SWEPT_SLIDE_CALLBACK_END_POS offset"); } }
namespace { namespace check_CONVEX_RESULT_CALLBACK_M_COLLISION_FILTER_MASK { using lc_type=btCollisionWorld::ConvexResultCallback; static_assert(__builtin_offsetof(lc_type, m_collisionFilterMask)==16, "Check CONVEX_RESULT_CALLBACK_M_COLLISION_FILTER_MASK offset"); } }
namespace { namespace check_SWEPT_SLIDE_CALLBACK_COLLISION_INFO { using lc_type=SweptSlideCallback; static_assert(__builtin_offsetof(lc_type, collision_info)==24, "Check SWEPT_SLIDE_CALLBACK_COLLISION_INFO offset"); } }
namespace { namespace check_BULLET_OBJECT_COLOR { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, color)==216, "Check BULLET_OBJECT_COLOR offset"); } }
namespace { namespace check_BULLET_OBJECT_OLD_TRANSFORM { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, old_transform)==64, "Check BULLET_OBJECT_OLD_TRANSFORM offset"); } }
namespace { namespace check_BULLET_OBJECT_TRANSFORM { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, transform)==0, "Check BULLET_OBJECT_TRANSFORM offset"); } }
namespace { namespace check_BULLET_OBJECT_COM_OFFSET { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, com_offset)==188, "Check BULLET_OBJECT_COM_OFFSET offset"); } }
namespace { namespace check_GL_STATE_BLEND { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend)==2, "Check GL_STATE_BLEND offset"); } }
namespace { namespace check_GL_STATE_CULL_FACE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, cull_face)==1, "Check GL_STATE_CULL_FACE offset"); } }
namespace { namespace check_GL_STATE_DEPTH_TEST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_test)==0, "Check GL_STATE_DEPTH_TEST offset"); } }
namespace { namespace check_GL_STATE_DEPTH_WRITE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_write)==3, "Check GL_STATE_DEPTH_WRITE offset"); } }
namespace { namespace check_CAMERA_BIAS_MATRIX { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, biasMatrix)==1168, "Check CAMERA_BIAS_MATRIX offset"); } }
namespace { namespace check_GRAPHICS_CASCADE_SHADOW_MAT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, cascade_shadow_mat)==652, "Check GRAPHICS_CASCADE_SHADOW_MAT offset"); } }
namespace { namespace check_GRAPHICS_SIMPLE_SHADOW_MAT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, simple_shadow_mat)==908, "Check GRAPHICS_SIMPLE_SHADOW_MAT offset"); } }
namespace { namespace check_SHAPE_DISPOSAL_DATA_FACES { using lc_type=ShapeDisposalData; static_assert(__builtin_offsetof(lc_type, faces)==0, "Check SHAPE_DISPOSAL_DATA_FACES offset"); } }
namespace { namespace check_MODEL_FACES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, faces)==200, "Check MODEL_FACES offset"); } }
namespace { namespace check_MODEL_VERTICES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, vertices)==8, "Check MODEL_VERTICES offset"); } }
namespace { namespace check_SHAPE_DISPOSAL_DATA_INDEX_VERT_ARRAY { using lc_type=ShapeDisposalData; static_assert(__builtin_offsetof(lc_type, index_vert_array)==24, "Check SHAPE_DISPOSAL_DATA_INDEX_VERT_ARRAY offset"); } }
namespace { namespace check_SHAPE_DISPOSAL_DATA_TRIANGLE_INFO_MAP { using lc_type=ShapeDisposalData; static_assert(__builtin_offsetof(lc_type, triangle_info_map)==32, "Check SHAPE_DISPOSAL_DATA_TRIANGLE_INFO_MAP offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const int, CachedShape>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_CACHED_SHAPE_SHAPE { using lc_type=CachedShape; static_assert(__builtin_offsetof(lc_type, shape)==0, "Check CACHED_SHAPE_SHAPE offset"); } }
namespace { namespace check_CACHED_SHAPE_DISPOSAL_DATA { using lc_type=CachedShape; static_assert(__builtin_offsetof(lc_type, disposal_data)==16, "Check CACHED_SHAPE_DISPOSAL_DATA offset"); } }
namespace { namespace check_BULLET_OBJECT_SHAPE_DISPOSAL_DATA { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, shape_disposal_data)==176, "Check BULLET_OBJECT_SHAPE_DISPOSAL_DATA offset"); } }
namespace { namespace check_BULLET_OBJECT_BODY { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, body)==152, "Check BULLET_OBJECT_BODY offset"); } }
namespace { namespace check_BULLET_WORLD_TEMP_CONSTRAINTS { using lc_type=BulletWorld; static_assert(__builtin_offsetof(lc_type, temp_constraints_)==216, "Check BULLET_WORLD_TEMP_CONSTRAINTS offset"); } }
namespace { namespace check_BULLET_WORLD_FIXED_CONSTRAINTS { using lc_type=BulletWorld; static_assert(__builtin_offsetof(lc_type, fixed_constraints_)==240, "Check BULLET_WORLD_FIXED_CONSTRAINTS offset"); } }
namespace { namespace check_BULLET_WORLD_STATIC_ENTRIES { using lc_type=BulletWorld; static_assert(__builtin_offsetof(lc_type, static_entries)==264, "Check BULLET_WORLD_STATIC_ENTRIES offset"); } }
namespace { namespace check_BULLET_WORLD_VERT_INDICES { using lc_type=BulletWorld; static_assert(__builtin_offsetof(lc_type, vert_indices)==288, "Check BULLET_WORLD_VERT_INDICES offset"); } }
namespace { namespace check_BULLET_WORLD_VERTICES { using lc_type=BulletWorld; static_assert(__builtin_offsetof(lc_type, vertices)==312, "Check BULLET_WORLD_VERTICES offset"); } }
namespace { namespace check_QUEUE_VIEW_WORLD { using lc_type=QueueView; static_assert(__builtin_offsetof(lc_type, world)==0, "Check QUEUE_VIEW_WORLD offset"); } }
namespace { namespace check_QUEUE_VIEW_ENTRIES { using lc_type=QueueView; static_assert(__builtin_offsetof(lc_type, entries)==8, "Check QUEUE_VIEW_ENTRIES offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<BulletObject *, btTypedConstraint *>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<BulletObject *, btTypedConstraint *>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_BODY_SETTINGS_FRICTION { using lc_type=BodySettings; static_assert(__builtin_offsetof(lc_type, friction)==0, "Check BODY_SETTINGS_FRICTION offset"); } }
namespace { namespace check_BODY_SETTINGS_RESTITUTION { using lc_type=BodySettings; static_assert(__builtin_offsetof(lc_type, restitution)==4, "Check BODY_SETTINGS_RESTITUTION offset"); } }
namespace { namespace check_BODY_SETTINGS_SLEEP_LINEAR { using lc_type=BodySettings; static_assert(__builtin_offsetof(lc_type, sleepLinear)==8, "Check BODY_SETTINGS_SLEEP_LINEAR offset"); } }
namespace { namespace check_BODY_SETTINGS_SLEEP_ANGULAR { using lc_type=BodySettings; static_assert(__builtin_offsetof(lc_type, sleepAngular)==12, "Check BODY_SETTINGS_SLEEP_ANGULAR offset"); } }
namespace { namespace check_BULLET_OBJECT_VISIBLE { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, visible)==184, "Check BULLET_OBJECT_VISIBLE offset"); } }
namespace { namespace check_BODY_SETTINGS_GROUP { using lc_type=BodySettings; static_assert(__builtin_offsetof(lc_type, group)==16, "Check BODY_SETTINGS_GROUP offset"); } }
namespace { namespace check_BULLET_OBJECT_COLLISION_GROUP { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, collision_group)==200, "Check BULLET_OBJECT_COLLISION_GROUP offset"); } }
namespace { namespace check_BODY_SETTINGS_MASK { using lc_type=BodySettings; static_assert(__builtin_offsetof(lc_type, mask)==18, "Check BODY_SETTINGS_MASK offset"); } }
namespace { namespace check_BULLET_OBJECT_COLLISION_FLAGS { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, collision_flags)==202, "Check BULLET_OBJECT_COLLISION_FLAGS offset"); } }
namespace { namespace check_BULLET_OBJECT_LINKED { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, linked)==228, "Check BULLET_OBJECT_LINKED offset"); } }
namespace { namespace check_BULLET_OBJECT_MEMBERSHIP { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, membership)==230, "Check BULLET_OBJECT_MEMBERSHIP offset"); } }
namespace { namespace check_BONE_CAPSULE_POINTS { using lc_type=BoneCapsule; static_assert(__builtin_offsetof(lc_type, points)==76, "Check BONE_CAPSULE_POINTS offset"); } }
namespace { namespace check_BONE_CAPSULE_RADII { using lc_type=BoneCapsule; static_assert(__builtin_offsetof(lc_type, radii)==108, "Check BONE_CAPSULE_RADII offset"); } }
namespace { namespace check_BONE_CAPSULE_CENTER { using lc_type=BoneCapsule; static_assert(__builtin_offsetof(lc_type, center)==64, "Check BONE_CAPSULE_CENTER offset"); } }
namespace { namespace check_BONE_CAPSULE_TRANSFORM { using lc_type=BoneCapsule; static_assert(__builtin_offsetof(lc_type, transform)==0, "Check BONE_CAPSULE_TRANSFORM offset"); } }
namespace { namespace check_RAY_RESULT_CALLBACK_M_COLLISION_FILTER_MASK { using lc_type=btCollisionWorld::RayResultCallback; static_assert(__builtin_offsetof(lc_type, m_collisionFilterMask)==28, "Check RAY_RESULT_CALLBACK_M_COLLISION_FILTER_MASK offset"); } }
namespace { namespace check_RAY_RESULT_CALLBACK_M_CLOSEST_HIT_FRACTION { using lc_type=btCollisionWorld::RayResultCallback; static_assert(__builtin_offsetof(lc_type, m_closestHitFraction)==8, "Check RAY_RESULT_CALLBACK_M_CLOSEST_HIT_FRACTION offset"); } }
namespace { namespace check_SIMPLE_RAY_RESULT_CALLBACK_M_HIT_NORMAL { using lc_type=SimpleRayResultCallback; static_assert(__builtin_offsetof(lc_type, m_hit_normal)==36, "Check SIMPLE_RAY_RESULT_CALLBACK_M_HIT_NORMAL offset"); } }
namespace { namespace check_RAY_RESULT_CALLBACK_M_COLLISION_OBJECT { using lc_type=btCollisionWorld::RayResultCallback; static_assert(__builtin_offsetof(lc_type, m_collisionObject)==16, "Check RAY_RESULT_CALLBACK_M_COLLISION_OBJECT offset"); } }
namespace { namespace check_RAY_RESULT_CALLBACK_M_FLAGS { using lc_type=btCollisionWorld::RayResultCallback; static_assert(__builtin_offsetof(lc_type, m_flags)==32, "Check RAY_RESULT_CALLBACK_M_FLAGS offset"); } }
namespace { namespace check_BULLET_OBJECT_SHAPE { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, shape)==160, "Check BULLET_OBJECT_SHAPE offset"); } }
namespace { namespace check_SIMPLE_RAY_TRI_RESULT_CALLBACK_M_HIT_NORMAL { using lc_type=SimpleRayTriResultCallback; static_assert(__builtin_offsetof(lc_type, m_hit_normal)==36, "Check SIMPLE_RAY_TRI_RESULT_CALLBACK_M_HIT_NORMAL offset"); } }
namespace { namespace check_SIMPLE_RAY_TRI_RESULT_CALLBACK_M_TRI { using lc_type=SimpleRayTriResultCallback; static_assert(__builtin_offsetof(lc_type, m_tri)==48, "Check SIMPLE_RAY_TRI_RESULT_CALLBACK_M_TRI offset"); } }
namespace { namespace check_BT_ROTATIONAL_LIMIT_MOTOR_M_LO_LIMIT { using lc_type=btRotationalLimitMotor; static_assert(__builtin_offsetof(lc_type, m_loLimit)==0, "Check BT_ROTATIONAL_LIMIT_MOTOR_M_LO_LIMIT offset"); } }
namespace { namespace check_BT_ROTATIONAL_LIMIT_MOTOR_M_HI_LIMIT { using lc_type=btRotationalLimitMotor; static_assert(__builtin_offsetof(lc_type, m_hiLimit)==4, "Check BT_ROTATIONAL_LIMIT_MOTOR_M_HI_LIMIT offset"); } }
namespace { namespace check_BT_POINT2_POINT_CONSTRAINT_M_SETTING { using lc_type=btPoint2PointConstraint; static_assert(__builtin_offsetof(lc_type, m_setting)==372, "Check BT_POINT2_POINT_CONSTRAINT_M_SETTING offset"); } }
namespace { namespace check_BT_CONSTRAINT_SETTING_M_IMPULSE_CLAMP { using lc_type=btConstraintSetting; static_assert(__builtin_offsetof(lc_type, m_impulseClamp)==8, "Check BT_CONSTRAINT_SETTING_M_IMPULSE_CLAMP offset"); } }
namespace { namespace check_BT_CONSTRAINT_SETTING_M_TAU { using lc_type=btConstraintSetting; static_assert(__builtin_offsetof(lc_type, m_tau)==0, "Check BT_CONSTRAINT_SETTING_M_TAU offset"); } }
namespace { namespace check_COLLIDE_INFO_NORMAL { using lc_type=CollideInfo; static_assert(__builtin_offsetof(lc_type, normal)==0, "Check COLLIDE_INFO_NORMAL offset"); } }
namespace { namespace check_COLLIDE_INFO_TRUE_IMPACT { using lc_type=CollideInfo; static_assert(__builtin_offsetof(lc_type, true_impact)==12, "Check COLLIDE_INFO_TRUE_IMPACT offset"); } }
namespace { namespace check_MODEL_OLD_CENTER { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, old_center)==624, "Check MODEL_OLD_CENTER offset"); } }
namespace { namespace check_SWEPT_SLIDE_CALLBACK_TRUE_CLOSEST_HIT_FRACTION { using lc_type=SweptSlideCallback; static_assert(__builtin_offsetof(lc_type, true_closest_hit_fraction)==52, "Check SWEPT_SLIDE_CALLBACK_TRUE_CLOSEST_HIT_FRACTION offset"); } }
namespace { namespace check_SIMPLE_RAY_RESULT_CALLBACK_INFO_CONTACT_INFO { using lc_type=SimpleRayResultCallbackInfo; static_assert(__builtin_offsetof(lc_type, contact_info)==40, "Check SIMPLE_RAY_RESULT_CALLBACK_INFO_CONTACT_INFO offset"); } }
namespace { namespace check_RAY_CONTACT_INFO_POINT { using lc_type=RayContactInfo; static_assert(__builtin_offsetof(lc_type, point)==8, "Check RAY_CONTACT_INFO_POINT offset"); } }
namespace { namespace check_RAY_CONTACT_INFO_HIT_FRACTION { using lc_type=RayContactInfo; static_assert(__builtin_offsetof(lc_type, hit_fraction)==32, "Check RAY_CONTACT_INFO_HIT_FRACTION offset"); } }
namespace { namespace check_SIMPLE_RAY_TRI_RESULT_CALLBACK_M_HIT_POS { using lc_type=SimpleRayTriResultCallback; static_assert(__builtin_offsetof(lc_type, m_hit_pos)==52, "Check SIMPLE_RAY_TRI_RESULT_CALLBACK_M_HIT_POS offset"); } }
namespace { namespace check_PAIR_FIRST_2 { using lc_type=std::pair<int, int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_2 offset"); } }
namespace { namespace check_PAIR_SECOND_4 { using lc_type=std::pair<int, int>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_4 offset"); } }
namespace { namespace check_SLIDE_JOINT_FRAME { using lc_type=SlideJoint; static_assert(__builtin_offsetof(lc_type, frame)==0, "Check SLIDE_JOINT_FRAME offset"); } }
namespace { namespace check_SLIDE_JOINT_BOUNDS { using lc_type=SlideJoint; static_assert(__builtin_offsetof(lc_type, bounds)==64, "Check SLIDE_JOINT_BOUNDS offset"); } }
namespace { namespace check_SLIDE_JOINT_ERP { using lc_type=SlideJoint; static_assert(__builtin_offsetof(lc_type, erp)==128, "Check SLIDE_JOINT_ERP offset"); } }
namespace { namespace check_SLIDE_JOINT_CFM { using lc_type=SlideJoint; static_assert(__builtin_offsetof(lc_type, cfm)==132, "Check SLIDE_JOINT_CFM offset"); } }
namespace { namespace check_BT_TRANSLATIONAL_LIMIT_MOTOR_M_ENABLE_MOTOR { using lc_type=btTranslationalLimitMotor; static_assert(__builtin_offsetof(lc_type, m_enableMotor)==108, "Check BT_TRANSLATIONAL_LIMIT_MOTOR_M_ENABLE_MOTOR offset"); } }
namespace { namespace check_SLIDE_JOINT_TARGET { using lc_type=SlideJoint; static_assert(__builtin_offsetof(lc_type, target)==136, "Check SLIDE_JOINT_TARGET offset"); } }
namespace { namespace check_BT_TRANSLATIONAL_LIMIT_MOTOR_M_TARGET_VELOCITY { using lc_type=btTranslationalLimitMotor; static_assert(__builtin_offsetof(lc_type, m_targetVelocity)==112, "Check BT_TRANSLATIONAL_LIMIT_MOTOR_M_TARGET_VELOCITY offset"); } }
namespace { namespace check_SLIDE_JOINT_FORCE { using lc_type=SlideJoint; static_assert(__builtin_offsetof(lc_type, force)==140, "Check SLIDE_JOINT_FORCE offset"); } }
namespace { namespace check_BT_TRANSLATIONAL_LIMIT_MOTOR_M_MAX_MOTOR_FORCE { using lc_type=btTranslationalLimitMotor; static_assert(__builtin_offsetof(lc_type, m_maxMotorForce)==128, "Check BT_TRANSLATIONAL_LIMIT_MOTOR_M_MAX_MOTOR_FORCE offset"); } }
namespace { namespace check_BT_ROTATIONAL_LIMIT_MOTOR_M_ENABLE_MOTOR { using lc_type=btRotationalLimitMotor; static_assert(__builtin_offsetof(lc_type, m_enableMotor)==44, "Check BT_ROTATIONAL_LIMIT_MOTOR_M_ENABLE_MOTOR offset"); } }
namespace { namespace check_BT_ROTATIONAL_LIMIT_MOTOR_M_TARGET_VELOCITY { using lc_type=btRotationalLimitMotor; static_assert(__builtin_offsetof(lc_type, m_targetVelocity)==8, "Check BT_ROTATIONAL_LIMIT_MOTOR_M_TARGET_VELOCITY offset"); } }
namespace { namespace check_BT_ROTATIONAL_LIMIT_MOTOR_M_MAX_MOTOR_FORCE { using lc_type=btRotationalLimitMotor; static_assert(__builtin_offsetof(lc_type, m_maxMotorForce)==12, "Check BT_ROTATIONAL_LIMIT_MOTOR_M_MAX_MOTOR_FORCE offset"); } }
namespace { namespace check_STATIC_ENTRY_MODEL_ID { using lc_type=BulletWorld::StaticEntry; static_assert(__builtin_offsetof(lc_type, model_id)==0, "Check STATIC_ENTRY_MODEL_ID offset"); } }
namespace { namespace check_STATIC_ENTRY_TRANSFORM { using lc_type=BulletWorld::StaticEntry; static_assert(__builtin_offsetof(lc_type, transform)==4, "Check STATIC_ENTRY_TRANSFORM offset"); } }
namespace { namespace check_BULLET_WORLD_MERGED_OBJ { using lc_type=BulletWorld; static_assert(__builtin_offsetof(lc_type, merged_obj)==336, "Check BULLET_WORLD_MERGED_OBJ offset"); } }
static_assert(sizeof(gContactAddedCallback) == 8, "Global layout of gContactAddedCallback");
static_assert(sizeof(BulletObject)==232, "Check bullet_object delete");
static_assert(sizeof(ShapeDisposalData)==40 && alignof(ShapeDisposalData)<=alignof(long double), "Check ShapeDisposalData allocation");
static_assert(sizeof(BulletObject)==232 && alignof(BulletObject)<=alignof(long double), "Check BulletObject allocation");
static_assert(sizeof(BoneCapsule)==116, "Check BoneCapsule destruction");
static_assert(std::has_virtual_destructor<Model>::value, "Check Model destruction");
static_assert(sizeof(SlideJoint)==144, "Check slide_joint defaults");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<std::pair<BulletObject *, btTypedConstraint *>>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::list<BulletObject *>) == 24, "container ABI");
static_assert(sizeof(std::map<std::string, btConvexHullShape *>) == 48, "container ABI");
static_assert(sizeof(std::vector<BulletWorld::StaticEntry>) == 24, "container ABI");
static_assert(sizeof(std::vector<mat4>) == 24, "container ABI");
static_assert(sizeof(std::vector<std::pair<BulletObject *, btTypedConstraint *>>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(mat4) == 64, "Element size for mat4");
static_assert(sizeof(std::pair<BulletObject *, btTypedConstraint *>)==16, "Rust element width");
static_assert(sizeof(vec3) == 12, "Element size for vec3");
using LcPair0 = std::pair<BulletObject *, btTypedConstraint *>;
static_assert(offsetof(LcPair0, first)==0 && offsetof(LcPair0, second)==8, "pair construction layout");

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::map<void *, std::set<void *>>>::Node)==88 && sizeof(lc::TreeLayout<std::map<void *, std::set<void *>>>::Value)==56 && __builtin_offsetof(lc::TreeLayout<std::map<void *, std::set<void *>>>::Value,second)==8, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::map<std::string, btConvexHullShape *>>::Node)==72 && sizeof(lc::TreeLayout<std::map<std::string, btConvexHullShape *>>::Value)==40 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, btConvexHullShape *>>::Value,second)==32, "Rust Tree node");

static_assert(sizeof(BulletObject *)==8, "Rust element width");

// Only the GNU control block's virtual table crosses into the game. Every
// concrete shape has a virtual destructor. Owners share the same base deleter.
static_assert(sizeof(std::shared_ptr<btCollisionShape>) == 16, "Shape control layout");
static_assert(sizeof(std::_Sp_counted_ptr<btCollisionShape*, __gnu_cxx::_S_atomic>) == 24, "Shape control layout");
static_assert(std::has_virtual_destructor<btCollisionShape>::value, "Shape control layout");
template class std::_Sp_counted_ptr<btCollisionShape*, __gnu_cxx::_S_atomic>;

// The Rust query callbacks read a group / mask pair at these byte offsets.
#define QUERY_FILTER_LAYOUT(Type, Offset) \
    static_assert(__builtin_offsetof(Type, m_collisionFilterGroup) == Offset); \
    static_assert(__builtin_offsetof(Type, m_collisionFilterMask) == Offset + 4)
QUERY_FILTER_LAYOUT(btCollisionWorld::RayResultCallback, 24);
QUERY_FILTER_LAYOUT(btCollisionWorld::ConvexResultCallback, 12);
QUERY_FILTER_LAYOUT(btCollisionWorld::ContactResultCallback, 8);
QUERY_FILTER_LAYOUT(btBroadphaseProxy, 8);
#undef QUERY_FILTER_LAYOUT
