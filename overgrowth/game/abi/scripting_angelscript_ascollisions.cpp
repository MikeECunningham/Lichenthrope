// ABI storage, native library calls and class dispatch for Scripting/angelscript/ascollisions.
// Game logic lives in ../src/scripting/angelscript/ascollisions.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: ascollisions.cpp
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
#include "ascollisions.h"

#include <Physics/bulletworld.h>
#include <Physics/bulletcollision.h>
#include <Physics/bulletcollision.h>

#include <Math/enginemath.h>
#include <Math/vec3math.h>

#include <Scripting/angelscript/ascontext.h>
#include <Main/scenegraph.h>
#include <Objects/object.h>

/*
   Adapted from http://paulbourke.net/geometry/lineline3d/
   Calculate the line segment PaPb that is the shortest route between
   two lines P1P2 and P3P4. Calculate also the values of mua and mub where
      Pa = P1 + mua (P2 - P1)
      Pb = P3 + mub (P4 - P3)
   Return FALSE if no solution exists.
*/


namespace { namespace check_AS_COLLISIONS_AS_COL { using lc_type=ASCollisions; static_assert(__builtin_offsetof(lc_type, as_col)==8, "Check AS_COLLISIONS_AS_COL offset"); } }
namespace { namespace check_SPHERE_COLLISION_POSITION { using lc_type=SphereCollision; static_assert(__builtin_offsetof(lc_type, position)==4, "Check SPHERE_COLLISION_POSITION offset"); } }
namespace { namespace check_SPHERE_COLLISION_RADIUS { using lc_type=SphereCollision; static_assert(__builtin_offsetof(lc_type, radius)==0, "Check SPHERE_COLLISION_RADIUS offset"); } }
namespace { namespace check_CONTACT_RESULT_CALLBACK_M_COLLISION_FILTER_MASK { using lc_type=btCollisionWorld::ContactResultCallback; static_assert(__builtin_offsetof(lc_type, m_collisionFilterMask)==12, "Check CONTACT_RESULT_CALLBACK_M_COLLISION_FILTER_MASK offset"); } }
namespace { namespace check_CONTACT_SLIDE_CALLBACK_SINGLE_SIDED { using lc_type=ContactSlideCallback; static_assert(__builtin_offsetof(lc_type, single_sided)==48, "Check CONTACT_SLIDE_CALLBACK_SINGLE_SIDED offset"); } }
namespace { namespace check_AS_COLLISIONS_SCENEGRAPH { using lc_type=ASCollisions; static_assert(__builtin_offsetof(lc_type, scenegraph)==0, "Check AS_COLLISIONS_SCENEGRAPH offset"); } }
namespace { namespace check_SCENE_GRAPH_BULLET_WORLD { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, bullet_world_)==33400, "Check SCENE_GRAPH_BULLET_WORLD offset"); } }
namespace { namespace check_SPHERE_COLLISION_ADJUSTED_POSITION { using lc_type=SphereCollision; static_assert(__builtin_offsetof(lc_type, adjusted_position)==16, "Check SPHERE_COLLISION_ADJUSTED_POSITION offset"); } }
namespace { namespace check_CONTACT_SLIDE_CALLBACK_COLLISION_INFO { using lc_type=ContactSlideCallback; static_assert(__builtin_offsetof(lc_type, collision_info)==24, "Check CONTACT_SLIDE_CALLBACK_COLLISION_INFO offset"); } }
namespace { namespace check_SCENE_GRAPH_PLANT_BULLET_WORLD { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, plant_bullet_world_)==33416, "Check SCENE_GRAPH_PLANT_BULLET_WORLD offset"); } }
namespace { namespace check_CONVEX_RESULT_CALLBACK_M_COLLISION_FILTER_MASK { using lc_type=btCollisionWorld::ConvexResultCallback; static_assert(__builtin_offsetof(lc_type, m_collisionFilterMask)==16, "Check CONVEX_RESULT_CALLBACK_M_COLLISION_FILTER_MASK offset"); } }
namespace { namespace check_SWEPT_SLIDE_CALLBACK_COLLISION_INFO { using lc_type=SweptSlideCallback; static_assert(__builtin_offsetof(lc_type, collision_info)==24, "Check SWEPT_SLIDE_CALLBACK_COLLISION_INFO offset"); } }
namespace { namespace check_SWEPT_SLIDE_CALLBACK_SINGLE_SIDED { using lc_type=SweptSlideCallback; static_assert(__builtin_offsetof(lc_type, single_sided)==48, "Check SWEPT_SLIDE_CALLBACK_SINGLE_SIDED offset"); } }
namespace { namespace check_SPHERE_COLLISION_CONTACTS { using lc_type=SphereCollision; static_assert(__builtin_offsetof(lc_type, contacts)==32, "Check SPHERE_COLLISION_CONTACTS offset"); } }
namespace { namespace check_SLIDE_COLLISION_INFO_CONTACTS { using lc_type=SlideCollisionInfo; static_assert(__builtin_offsetof(lc_type, contacts)==0, "Check SLIDE_COLLISION_INFO_CONTACTS offset"); } }
namespace { namespace check_COLLISION_POINT_POSITION { using lc_type=CollisionPoint; static_assert(__builtin_offsetof(lc_type, position)==0, "Check COLLISION_POINT_POSITION offset"); } }
namespace { namespace check_SLIDE_COLLISION_CONTACT_POINT { using lc_type=SlideCollisionContact; static_assert(__builtin_offsetof(lc_type, point)==0, "Check SLIDE_COLLISION_CONTACT_POINT offset"); } }
namespace { namespace check_COLLISION_POINT_NORMAL { using lc_type=CollisionPoint; static_assert(__builtin_offsetof(lc_type, normal)==12, "Check COLLISION_POINT_NORMAL offset"); } }
namespace { namespace check_SLIDE_COLLISION_CONTACT_NORMAL { using lc_type=SlideCollisionContact; static_assert(__builtin_offsetof(lc_type, normal)==12, "Check SLIDE_COLLISION_CONTACT_NORMAL offset"); } }
namespace { namespace check_COLLISION_POINT_CUSTOM_NORMAL { using lc_type=CollisionPoint; static_assert(__builtin_offsetof(lc_type, custom_normal)==24, "Check COLLISION_POINT_CUSTOM_NORMAL offset"); } }
namespace { namespace check_SLIDE_COLLISION_CONTACT_CUSTOM_NORMAL { using lc_type=SlideCollisionContact; static_assert(__builtin_offsetof(lc_type, custom_normal)==24, "Check SLIDE_COLLISION_CONTACT_CUSTOM_NORMAL offset"); } }
namespace { namespace check_SLIDE_COLLISION_CONTACT_OBJ_ID { using lc_type=SlideCollisionContact; static_assert(__builtin_offsetof(lc_type, obj_id)==36, "Check SLIDE_COLLISION_CONTACT_OBJ_ID offset"); } }
namespace { namespace check_COLLISION_POINT_ID { using lc_type=CollisionPoint; static_assert(__builtin_offsetof(lc_type, id)==36, "Check COLLISION_POINT_ID offset"); } }
namespace { namespace check_SLIDE_COLLISION_CONTACT_TRI { using lc_type=SlideCollisionContact; static_assert(__builtin_offsetof(lc_type, tri)==40, "Check SLIDE_COLLISION_CONTACT_TRI offset"); } }
namespace { namespace check_COLLISION_POINT_TRI { using lc_type=CollisionPoint; static_assert(__builtin_offsetof(lc_type, tri)==40, "Check COLLISION_POINT_TRI offset"); } }
namespace { namespace check_CONTACT_INFO_CALLBACK_CONTACT_INFO { using lc_type=ContactInfoCallback; static_assert(__builtin_offsetof(lc_type, contact_info)==24, "Check CONTACT_INFO_CALLBACK_CONTACT_INFO offset"); } }
namespace { namespace check_CONTACT_INFO_POINT { using lc_type=ContactInfo; static_assert(__builtin_offsetof(lc_type, point)==8, "Check CONTACT_INFO_POINT offset"); } }
namespace { namespace check_CONTACT_INFO_OBJECT { using lc_type=ContactInfo; static_assert(__builtin_offsetof(lc_type, object)==0, "Check CONTACT_INFO_OBJECT offset"); } }
namespace { namespace check_BULLET_OBJECT_OWNER_OBJECT { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, owner_object)==208, "Check BULLET_OBJECT_OWNER_OBJECT offset"); } }
namespace { namespace check_SIMPLE_RAY_RESULT_CALLBACK_INFO_CONTACT_INFO { using lc_type=SimpleRayResultCallbackInfo; static_assert(__builtin_offsetof(lc_type, contact_info)==40, "Check SIMPLE_RAY_RESULT_CALLBACK_INFO_CONTACT_INFO offset"); } }
namespace { namespace check_RAY_CONTACT_INFO_POINT { using lc_type=RayContactInfo; static_assert(__builtin_offsetof(lc_type, point)==8, "Check RAY_CONTACT_INFO_POINT offset"); } }
namespace { namespace check_RAY_CONTACT_INFO_OBJECT { using lc_type=RayContactInfo; static_assert(__builtin_offsetof(lc_type, object)==0, "Check RAY_CONTACT_INFO_OBJECT offset"); } }
namespace { namespace check_SWEPT_SLIDE_CALLBACK_TRUE_CLOSEST_HIT_FRACTION { using lc_type=SweptSlideCallback; static_assert(__builtin_offsetof(lc_type, true_closest_hit_fraction)==52, "Check SWEPT_SLIDE_CALLBACK_TRUE_CLOSEST_HIT_FRACTION offset"); } }

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<CollisionPoint>>(), "vector element requires destruction or custom allocation");

// Native value semantics used by view/vector.rs.

static_assert(sizeof(SlideCollisionContact)==44 && sizeof(CollisionPoint)==44, "script contact copy stride");
static_assert(sizeof(ContactInfo)==32 && sizeof(RayContactInfo)==40, "query point stride");

static_assert(sizeof(SphereCollision) == 56, "Rust construction layout");

static_assert(sizeof(ASCollisions)==64 && sizeof(SphereCollision)==56);
static_assert(std::is_trivially_destructible<CollisionPoint>::value);
