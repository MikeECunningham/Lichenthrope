// ABI storage, native library calls and class dispatch for Graphics/skeleton.
// Game logic lives in ../src/graphics/skeleton.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: skeleton.cpp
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
#include "skeleton.h"

#include <Internal/filesystem.h>
#include <Internal/timer.h>
#include <Internal/snprintf.h>

#include <Graphics/model.h>
#include <Graphics/models.h>
#include <Graphics/camera.h>
#include <Graphics/pxdebugdraw.h>

#include <Physics/bulletworld.h>
#include <Physics/bulletobject.h>
#include <Physics/physics.h>

#include <Utility/compiler_macros.h>
#include <Utility/assert.h>

#include <Math/vec3math.h>
#include <Math/enginemath.h>

#include <Asset/Asset/skeletonasset.h>
#include <Scripting/angelscript/ascollisions.h>
#include <GUI/gui.h>
#include <Logging/logdata.h>
#include <Main/engine.h>

#if defined(__GNUC__)
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Woverloaded-virtual"
#endif

#include <btBulletDynamicsCommon.h>

#if defined(__GNUC__)
#pragma GCC diagnostic pop
#endif

#include <cmath>
#include <set>

struct SelectedJoint {
    std::vector<int> bones;
};

// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
// The asset manager and Bullet retain ownership of the objects borrowed below.
#include <algorithm>
#include <cstddef>
#include <type_traits>



namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<std::string, SimpleIKBone>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<std::string, SimpleIKBone>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_SIMPLE_IK_BONE_BONE_ID { using lc_type=SimpleIKBone; static_assert(__builtin_offsetof(lc_type, bone_id)==0, "Check SIMPLE_IK_BONE_BONE_ID offset"); } }
namespace { namespace check_SIMPLE_IK_BONE_CHAIN_LENGTH { using lc_type=SimpleIKBone; static_assert(__builtin_offsetof(lc_type, chain_length)==4, "Check SIMPLE_IK_BONE_CHAIN_LENGTH offset"); } }
namespace { namespace check_SKELETON_BONES { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, bones)==184, "Check SKELETON_BONES offset"); } }
namespace { namespace check_SELECTED_JOINT_BONES { using lc_type=SelectedJoint; static_assert(__builtin_offsetof(lc_type, bones)==0, "Check SELECTED_JOINT_BONES offset"); } }
namespace { namespace check_BONE_POINTS { using lc_type=Bone; static_assert(__builtin_offsetof(lc_type, points)==0, "Check BONE_POINTS offset"); } }
namespace { namespace check_SKELETON_PARENTS { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, parents)==88, "Check SKELETON_PARENTS offset"); } }
namespace { namespace check_SKELETON_POINTS { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, points)==160, "Check SKELETON_POINTS offset"); } }
namespace { namespace check_SKELETON_BULLET_WORLD { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, bullet_world)==0, "Check SKELETON_BULLET_WORLD offset"); } }
namespace { namespace check_SKELETON_PHYSICS_JOINTS { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, physics_joints)==136, "Check SKELETON_PHYSICS_JOINTS offset"); } }
namespace { namespace check_PHYSICS_JOINT_TYPE { using lc_type=PhysicsJoint; static_assert(__builtin_offsetof(lc_type, type)==0, "Check PHYSICS_JOINT_TYPE offset"); } }
namespace { namespace check_PHYSICS_JOINT_ANCHOR { using lc_type=PhysicsJoint; static_assert(__builtin_offsetof(lc_type, anchor)==100, "Check PHYSICS_JOINT_ANCHOR offset"); } }
namespace { namespace check_PHYSICS_JOINT_BT_JOINT { using lc_type=PhysicsJoint; static_assert(__builtin_offsetof(lc_type, bt_joint)==8, "Check PHYSICS_JOINT_BT_JOINT offset"); } }
namespace { namespace check_PHYSICS_JOINT_FIXED_JOINT { using lc_type=PhysicsJoint; static_assert(__builtin_offsetof(lc_type, fixed_joint)==16, "Check PHYSICS_JOINT_FIXED_JOINT offset"); } }
namespace { namespace check_PHYSICS_JOINT_BT_BONE { using lc_type=PhysicsJoint; static_assert(__builtin_offsetof(lc_type, bt_bone)==32, "Check PHYSICS_JOINT_BT_BONE offset"); } }
namespace { namespace check_PHYSICS_JOINT_STOP_ANGLE { using lc_type=PhysicsJoint; static_assert(__builtin_offsetof(lc_type, stop_angle)==48, "Check PHYSICS_JOINT_STOP_ANGLE offset"); } }
namespace { namespace check_PHYSICS_JOINT_INITIAL_AXIS { using lc_type=PhysicsJoint; static_assert(__builtin_offsetof(lc_type, initial_axis)==76, "Check PHYSICS_JOINT_INITIAL_AXIS offset"); } }
namespace { namespace check_SKELETON_SIMPLE_IK_BONES { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, simple_ik_bones)==272, "Check SKELETON_SIMPLE_IK_BONES offset"); } }
namespace { namespace check_SKELETON_SKELETON_ASSET_REF { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, skeleton_asset_ref)==344, "Check SKELETON_SKELETON_ASSET_REF offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_SYMMETRY { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, symmetry)==296, "Check SKELETON_FILE_DATA_SYMMETRY offset"); } }
namespace { namespace check_FZX_ASSET_OBJECTS { using lc_type=FZXAsset; static_assert(__builtin_offsetof(lc_type, objects)==56, "Check FZX_ASSET_OBJECTS offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_OLD_MODEL_CENTER { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, old_model_center)==320, "Check SKELETON_FILE_DATA_OLD_MODEL_CENTER offset"); } }
namespace { namespace check_FZX_OBJECT_SCALE { using lc_type=FZXObject; static_assert(__builtin_offsetof(lc_type, scale)==44, "Check FZX_OBJECT_SCALE offset"); } }
namespace { namespace check_FZX_OBJECT_LOCATION { using lc_type=FZXObject; static_assert(__builtin_offsetof(lc_type, location)==32, "Check FZX_OBJECT_LOCATION offset"); } }
namespace { namespace check_FZX_OBJECT_ROTATION { using lc_type=FZXObject; static_assert(__builtin_offsetof(lc_type, rotation)==56, "Check FZX_OBJECT_ROTATION offset"); } }
namespace { namespace check_FZX_OBJECT_LABEL { using lc_type=FZXObject; static_assert(__builtin_offsetof(lc_type, label)==0, "Check FZX_OBJECT_LABEL offset"); } }
namespace { namespace check_SKELETON_CHILD_SHAPES { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, child_shapes)==56, "Check SKELETON_CHILD_SHAPES offset"); } }
namespace { namespace check_SKELETON_PHYSICS_BONES { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, physics_bones)==112, "Check SKELETON_PHYSICS_BONES offset"); } }
namespace { namespace check_PHYSICS_BONE_BULLET_OBJECT { using lc_type=PhysicsBone; static_assert(__builtin_offsetof(lc_type, bullet_object)==8, "Check PHYSICS_BONE_BULLET_OBJECT offset"); } }
namespace { namespace check_PHYSICS_BONE_PHYSICS_MASS { using lc_type=PhysicsBone; static_assert(__builtin_offsetof(lc_type, physics_mass)==104, "Check PHYSICS_BONE_PHYSICS_MASS offset"); } }
namespace { namespace check_BULLET_OBJECT_COLOR { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, color)==216, "Check BULLET_OBJECT_COLOR offset"); } }
namespace { namespace check_BULLET_OBJECT_COM_OFFSET { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, com_offset)==188, "Check BULLET_OBJECT_COM_OFFSET offset"); } }
namespace { namespace check_PHYSICS_BONE_BONE { using lc_type=PhysicsBone; static_assert(__builtin_offsetof(lc_type, bone)==0, "Check PHYSICS_BONE_BONE offset"); } }
namespace { namespace check_PHYSICS_BONE_INITIAL_POSITION { using lc_type=PhysicsBone; static_assert(__builtin_offsetof(lc_type, initial_position)==28, "Check PHYSICS_BONE_INITIAL_POSITION offset"); } }
namespace { namespace check_PHYSICS_BONE_INITIAL_ROTATION { using lc_type=PhysicsBone; static_assert(__builtin_offsetof(lc_type, initial_rotation)==40, "Check PHYSICS_BONE_INITIAL_ROTATION offset"); } }
namespace { namespace check_SKELETON_NULL_CONSTRAINTS { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, null_constraints)==208, "Check SKELETON_NULL_CONSTRAINTS offset"); } }
namespace { namespace check_BULLET_OBJECT_COLLISION_GROUP { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, collision_group)==200, "Check BULLET_OBJECT_COLLISION_GROUP offset"); } }
namespace { namespace check_BULLET_OBJECT_COLLISION_FLAGS { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, collision_flags)==202, "Check BULLET_OBJECT_COLLISION_FLAGS offset"); } }
namespace { namespace check_SKELETON_FIXED_OBJ { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, fixed_obj)==304, "Check SKELETON_FIXED_OBJ offset"); } }
namespace { namespace check_SKELETON_HAS_VERTS_ASSIGNED { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, has_verts_assigned)==232, "Check SKELETON_HAS_VERTS_ASSIGNED offset"); } }
namespace { namespace check_PHYSICS_JOINT_FIXED_JOINT_ENABLED { using lc_type=PhysicsJoint; static_assert(__builtin_offsetof(lc_type, fixed_joint_enabled)==24, "Check PHYSICS_JOINT_FIXED_JOINT_ENABLED offset"); } }
namespace { namespace check_PHYSICS_JOINT_INITIAL_ANGLE { using lc_type=PhysicsJoint; static_assert(__builtin_offsetof(lc_type, initial_angle)==72, "Check PHYSICS_JOINT_INITIAL_ANGLE offset"); } }
namespace { namespace check_SKELETON_PHYS_ID { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, phys_id)==8, "Check SKELETON_PHYS_ID offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_HIER_PARENTS { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, hier_parents)==48, "Check SKELETON_FILE_DATA_HIER_PARENTS offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_MODEL_BONE_IDS { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, model_bone_ids)==272, "Check SKELETON_FILE_DATA_MODEL_BONE_IDS offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_MODEL_BONE_WEIGHTS { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, model_bone_weights)==248, "Check SKELETON_FILE_DATA_MODEL_BONE_WEIGHTS offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_JOINTS { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, joints)==192, "Check SKELETON_FILE_DATA_JOINTS offset"); } }
namespace { namespace check_JOINT_DATA_TYPE { using lc_type=JointData; static_assert(__builtin_offsetof(lc_type, type)==0, "Check JOINT_DATA_TYPE offset"); } }
namespace { namespace check_JOINT_DATA_BONE_ID { using lc_type=JointData; static_assert(__builtin_offsetof(lc_type, bone_id)==4, "Check JOINT_DATA_BONE_ID offset"); } }
namespace { namespace check_BONE_MASS { using lc_type=Bone; static_assert(__builtin_offsetof(lc_type, mass)==8, "Check BONE_MASS offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_RIGGING_STAGE { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, rigging_stage)==332, "Check SKELETON_FILE_DATA_RIGGING_STAGE offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_POINTS { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, points)==0, "Check SKELETON_FILE_DATA_POINTS offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_BONE_ENDS { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, bone_ends)==24, "Check SKELETON_FILE_DATA_BONE_ENDS offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_BONE_MASS { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, bone_mass)==120, "Check SKELETON_FILE_DATA_BONE_MASS offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_BONE_COM { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, bone_com)==144, "Check SKELETON_FILE_DATA_BONE_COM offset"); } }
namespace { namespace check_BONE_CENTER_OF_MASS { using lc_type=Bone; static_assert(__builtin_offsetof(lc_type, center_of_mass)==12, "Check BONE_CENTER_OF_MASS offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_SIMPLE_IK_BONES { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, simple_ik_bones)==216, "Check SKELETON_FILE_DATA_SIMPLE_IK_BONES offset"); } }
namespace { namespace check_SKELETON_COL_BULLET_WORLD { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, col_bullet_world)==80, "Check SKELETON_COL_BULLET_WORLD offset"); } }
namespace { namespace check_JOINT_DATA_AXIS { using lc_type=JointData; static_assert(__builtin_offsetof(lc_type, axis)==36, "Check JOINT_DATA_AXIS offset"); } }
namespace { namespace check_JOINT_DATA_STOP_ANGLE { using lc_type=JointData; static_assert(__builtin_offsetof(lc_type, stop_angle)==12, "Check JOINT_DATA_STOP_ANGLE offset"); } }
namespace { namespace check_PHYSICS_JOINT_INITIAL_AXIS2 { using lc_type=PhysicsJoint; static_assert(__builtin_offsetof(lc_type, initial_axis2)==88, "Check PHYSICS_JOINT_INITIAL_AXIS2 offset"); } }
namespace { namespace check_PHYSICS_BONE_COL_BULLET_OBJECT { using lc_type=PhysicsBone; static_assert(__builtin_offsetof(lc_type, col_bullet_object)==16, "Check PHYSICS_BONE_COL_BULLET_OBJECT offset"); } }
namespace { namespace check_MODEL_FACES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, faces)==200, "Check MODEL_FACES offset"); } }
namespace { namespace check_MODEL_VERTICES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, vertices)==8, "Check MODEL_VERTICES offset"); } }
namespace { namespace check_BULLET_OBJECT_OWNER_OBJECT { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, owner_object)==208, "Check BULLET_OBJECT_OWNER_OBJECT offset"); } }
namespace { namespace check_SPHERE_COLLISION_ADJUSTED_POSITION { using lc_type=SphereCollision; static_assert(__builtin_offsetof(lc_type, adjusted_position)==16, "Check SPHERE_COLLISION_ADJUSTED_POSITION offset"); } }
namespace { namespace check_SWEPT_SLIDE_CALLBACK_COLLISION_INFO { using lc_type=SweptSlideCallback; static_assert(__builtin_offsetof(lc_type, collision_info)==24, "Check SWEPT_SLIDE_CALLBACK_COLLISION_INFO offset"); } }
namespace { namespace check_SWEPT_SLIDE_CALLBACK_TRUE_CLOSEST_HIT_FRACTION { using lc_type=SweptSlideCallback; static_assert(__builtin_offsetof(lc_type, true_closest_hit_fraction)==52, "Check SWEPT_SLIDE_CALLBACK_TRUE_CLOSEST_HIT_FRACTION offset"); } }
namespace { namespace check_SIMPLE_RAY_RESULT_CALLBACK_INFO_CONTACT_INFO { using lc_type=SimpleRayResultCallbackInfo; static_assert(__builtin_offsetof(lc_type, contact_info)==40, "Check SIMPLE_RAY_RESULT_CALLBACK_INFO_CONTACT_INFO offset"); } }
namespace { namespace check_RAY_CONTACT_INFO_OBJECT { using lc_type=RayContactInfo; static_assert(__builtin_offsetof(lc_type, object)==0, "Check RAY_CONTACT_INFO_OBJECT offset"); } }
namespace { namespace check_RAY_CONTACT_INFO_POINT { using lc_type=RayContactInfo; static_assert(__builtin_offsetof(lc_type, point)==8, "Check RAY_CONTACT_INFO_POINT offset"); } }
namespace { namespace check_PHYSICS_BONE_DISPLAY_SCALE { using lc_type=PhysicsBone; static_assert(__builtin_offsetof(lc_type, display_scale)==24, "Check PHYSICS_BONE_DISPLAY_SCALE offset"); } }
static_assert(sizeof(BulletWorld)==440 && alignof(BulletWorld)<=alignof(long double), "Check BulletWorld allocation");
static_assert(
    sizeof(SelectedJoint)==24 &&
    __builtin_offsetof(SelectedJoint,bones)==0 &&
    std::is_trivially_destructible<decltype(SelectedJoint::bones)::value_type>::value &&
    sizeof(decltype(SelectedJoint::bones))==24 &&
    alignof(decltype(SelectedJoint::bones)::value_type)<=alignof(long double), "Check SelectedJoint destruction");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<Bone>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<BulletObject *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<PhysicsJoint>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<btConvexShape *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<btTypedConstraint *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<vec3>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::vector<float>) == 24, "container ABI");
static_assert(sizeof(std::vector<std::vector<int>>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(Bone)==24, "Rust element width");
static_assert(sizeof(BulletObject *) == 8, "Element size for BulletObject *");
static_assert(sizeof(PhysicsBone)==112, "Rust element width");
static_assert(sizeof(PhysicsJoint)==112, "Rust element width");
static_assert(sizeof(btConvexShape *) == 8, "Element size for btConvexShape *");
static_assert(sizeof(btTypedConstraint *) == 8, "Element size for btTypedConstraint *");
static_assert(sizeof(std::vector<int>)==24, "Rust element width");
static_assert(sizeof(std::vector<vec3>)==24, "Rust element width");
static_assert(sizeof(vec3) == 12, "Element size for vec3");

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::map<BulletObject *, int>>::Node)==48 && sizeof(lc::TreeLayout<std::map<BulletObject *, int>>::Value)==16 && __builtin_offsetof(lc::TreeLayout<std::map<BulletObject *, int>>::Value,second)==8, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::map<int, std::set<int>>>::Node)==88 && sizeof(lc::TreeLayout<std::map<int, std::set<int>>>::Value)==56 && __builtin_offsetof(lc::TreeLayout<std::map<int, std::set<int>>>::Value,second)==8, "Rust Tree node");
static_assert(sizeof(std::unique_ptr<BulletWorld>)==1*sizeof(void*),"deleter layout");

static_assert(sizeof(SelectedJoint) == 24, "Rust construction layout");

static_assert(sizeof(Skeleton)==360 && alignof(Skeleton)==8, "Skeleton storage");
static_assert(sizeof(PhysicsJoint)==112 && sizeof(PhysicsBone)==112 && sizeof(Bone)==24, "Skeleton arrays");
