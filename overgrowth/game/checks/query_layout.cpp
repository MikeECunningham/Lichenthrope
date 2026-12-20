// Test the pinned SDK layouts against the Rust query module.
#include <Physics/bulletcollision.h>
#include <Physics/bulletobject.h>
#include <Objects/envobject.h>
#include <type_traits>
static_assert(sizeof(ContactSlideCallback)==56 && sizeof(SweptSlideCallback)==88);
static_assert(sizeof(TriListCallback)==32 && sizeof(MeshCollisionCallback)==72);
static_assert(sizeof(ContactInfoCallback)==56 && sizeof(SimpleRayResultCallbackInfo)==72);
static_assert(sizeof(SimpleRayResultCallback)==48 && sizeof(SimpleRayTriResultCallback)==72);
static_assert(sizeof(SlideCollisionContact)==44 && sizeof(std::_Rb_tree_node<std::pair<int,int>>)==40);
namespace { namespace check_BULLET_OBJECT_OWNER_OBJECT { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, owner_object)==208, "Check BULLET_OBJECT_OWNER_OBJECT offset"); } }
namespace { namespace check_SLIDE_COLLISION_CONTACT_OBJ_ID { using lc_type=SlideCollisionContact; static_assert(__builtin_offsetof(lc_type, obj_id)==36, "Check SLIDE_COLLISION_CONTACT_OBJ_ID offset"); } }
namespace { namespace check_SLIDE_COLLISION_CONTACT_TRI { using lc_type=SlideCollisionContact; static_assert(__builtin_offsetof(lc_type, tri)==40, "Check SLIDE_COLLISION_CONTACT_TRI offset"); } }
namespace { namespace check_ENV_OBJECT_NORMAL_OVERRIDE_CUSTOM { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, normal_override_custom)==1016, "Check ENV_OBJECT_NORMAL_OVERRIDE_CUSTOM offset"); } }
namespace { namespace check_SLIDE_COLLISION_CONTACT_CUSTOM_NORMAL { using lc_type=SlideCollisionContact; static_assert(__builtin_offsetof(lc_type, custom_normal)==24, "Check SLIDE_COLLISION_CONTACT_CUSTOM_NORMAL offset"); } }
namespace { namespace check_CONTACT_SLIDE_CALLBACK_COLLISION_INFO { using lc_type=ContactSlideCallback; static_assert(__builtin_offsetof(lc_type, collision_info)==24, "Check CONTACT_SLIDE_CALLBACK_COLLISION_INFO offset"); } }
namespace { namespace check_SLIDE_COLLISION_INFO_CONTACTS { using lc_type=SlideCollisionInfo; static_assert(__builtin_offsetof(lc_type, contacts)==0, "Check SLIDE_COLLISION_INFO_CONTACTS offset"); } }
namespace { namespace check_CONTACT_SLIDE_CALLBACK_SINGLE_SIDED { using lc_type=ContactSlideCallback; static_assert(__builtin_offsetof(lc_type, single_sided)==48, "Check CONTACT_SLIDE_CALLBACK_SINGLE_SIDED offset"); } }
namespace { namespace check_BT_MANIFOLD_POINT_M_NORMAL_WORLD_ON_B { using lc_type=btManifoldPoint; static_assert(__builtin_offsetof(lc_type, m_normalWorldOnB)==64, "Check BT_MANIFOLD_POINT_M_NORMAL_WORLD_ON_B offset"); } }
namespace { namespace check_BT_MANIFOLD_POINT_M_POSITION_WORLD_ON_B { using lc_type=btManifoldPoint; static_assert(__builtin_offsetof(lc_type, m_positionWorldOnB)==32, "Check BT_MANIFOLD_POINT_M_POSITION_WORLD_ON_B offset"); } }
namespace { namespace check_SLIDE_COLLISION_CONTACT_NORMAL { using lc_type=SlideCollisionContact; static_assert(__builtin_offsetof(lc_type, normal)==12, "Check SLIDE_COLLISION_CONTACT_NORMAL offset"); } }
namespace { namespace check_VEC3_ENTRIES { using lc_type=vec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3_ENTRIES offset"); } }
namespace { namespace check_SLIDE_COLLISION_CONTACT_POINT { using lc_type=SlideCollisionContact; static_assert(__builtin_offsetof(lc_type, point)==0, "Check SLIDE_COLLISION_CONTACT_POINT offset"); } }
namespace { namespace check_SWEPT_SLIDE_CALLBACK_COLLISION_INFO { using lc_type=SweptSlideCallback; static_assert(__builtin_offsetof(lc_type, collision_info)==24, "Check SWEPT_SLIDE_CALLBACK_COLLISION_INFO offset"); } }
namespace { namespace check_LOCAL_CONVEX_RESULT_M_HIT_COLLISION_OBJECT { using lc_type=btCollisionWorld::LocalConvexResult; static_assert(__builtin_offsetof(lc_type, m_hitCollisionObject)==0, "Check LOCAL_CONVEX_RESULT_M_HIT_COLLISION_OBJECT offset"); } }
namespace { namespace check_SWEPT_SLIDE_CALLBACK_SINGLE_SIDED { using lc_type=SweptSlideCallback; static_assert(__builtin_offsetof(lc_type, single_sided)==48, "Check SWEPT_SLIDE_CALLBACK_SINGLE_SIDED offset"); } }
namespace { namespace check_LOCAL_CONVEX_RESULT_M_LOCAL_SHAPE_INFO { using lc_type=btCollisionWorld::LocalConvexResult; static_assert(__builtin_offsetof(lc_type, m_localShapeInfo)==8, "Check LOCAL_CONVEX_RESULT_M_LOCAL_SHAPE_INFO offset"); } }
namespace { namespace check_LOCAL_SHAPE_INFO_M_TRIANGLE_INDEX { using lc_type=btCollisionWorld::LocalShapeInfo; static_assert(__builtin_offsetof(lc_type, m_triangleIndex)==4, "Check LOCAL_SHAPE_INFO_M_TRIANGLE_INDEX offset"); } }
namespace { namespace check_SWEPT_SLIDE_CALLBACK_START_POS { using lc_type=SweptSlideCallback; static_assert(__builtin_offsetof(lc_type, start_pos)==56, "Check SWEPT_SLIDE_CALLBACK_START_POS offset"); } }
namespace { namespace check_SWEPT_SLIDE_CALLBACK_END_POS { using lc_type=SweptSlideCallback; static_assert(__builtin_offsetof(lc_type, end_pos)==72, "Check SWEPT_SLIDE_CALLBACK_END_POS offset"); } }
namespace { namespace check_LOCAL_CONVEX_RESULT_M_HIT_NORMAL_LOCAL { using lc_type=btCollisionWorld::LocalConvexResult; static_assert(__builtin_offsetof(lc_type, m_hitNormalLocal)==16, "Check LOCAL_CONVEX_RESULT_M_HIT_NORMAL_LOCAL offset"); } }
namespace { namespace check_LOCAL_CONVEX_RESULT_M_HIT_POINT_LOCAL { using lc_type=btCollisionWorld::LocalConvexResult; static_assert(__builtin_offsetof(lc_type, m_hitPointLocal)==32, "Check LOCAL_CONVEX_RESULT_M_HIT_POINT_LOCAL offset"); } }
namespace { namespace check_LOCAL_CONVEX_RESULT_M_HIT_FRACTION { using lc_type=btCollisionWorld::LocalConvexResult; static_assert(__builtin_offsetof(lc_type, m_hitFraction)==48, "Check LOCAL_CONVEX_RESULT_M_HIT_FRACTION offset"); } }
namespace { namespace check_SWEPT_SLIDE_CALLBACK_TRUE_CLOSEST_HIT_FRACTION { using lc_type=SweptSlideCallback; static_assert(__builtin_offsetof(lc_type, true_closest_hit_fraction)==52, "Check SWEPT_SLIDE_CALLBACK_TRUE_CLOSEST_HIT_FRACTION offset"); } }
namespace { namespace check_CONVEX_RESULT_CALLBACK_M_CLOSEST_HIT_FRACTION { using lc_type=btCollisionWorld::ConvexResultCallback; static_assert(__builtin_offsetof(lc_type, m_closestHitFraction)==8, "Check CONVEX_RESULT_CALLBACK_M_CLOSEST_HIT_FRACTION offset"); } }
namespace { namespace check_LOCAL_RAY_RESULT_M_LOCAL_SHAPE_INFO { using lc_type=btCollisionWorld::LocalRayResult; static_assert(__builtin_offsetof(lc_type, m_localShapeInfo)==8, "Check LOCAL_RAY_RESULT_M_LOCAL_SHAPE_INFO offset"); } }
namespace { namespace check_LOCAL_RAY_RESULT_M_HIT_FRACTION { using lc_type=btCollisionWorld::LocalRayResult; static_assert(__builtin_offsetof(lc_type, m_hitFraction)==32, "Check LOCAL_RAY_RESULT_M_HIT_FRACTION offset"); } }
namespace { namespace check_RAY_RESULT_CALLBACK_M_CLOSEST_HIT_FRACTION { using lc_type=btCollisionWorld::RayResultCallback; static_assert(__builtin_offsetof(lc_type, m_closestHitFraction)==8, "Check RAY_RESULT_CALLBACK_M_CLOSEST_HIT_FRACTION offset"); } }
namespace { namespace check_LOCAL_RAY_RESULT_M_HIT_NORMAL_LOCAL { using lc_type=btCollisionWorld::LocalRayResult; static_assert(__builtin_offsetof(lc_type, m_hitNormalLocal)==16, "Check LOCAL_RAY_RESULT_M_HIT_NORMAL_LOCAL offset"); } }
namespace { namespace check_SIMPLE_RAY_TRI_RESULT_CALLBACK_M_HIT_NORMAL { using lc_type=SimpleRayTriResultCallback; static_assert(__builtin_offsetof(lc_type, m_hit_normal)==36, "Check SIMPLE_RAY_TRI_RESULT_CALLBACK_M_HIT_NORMAL offset"); } }
namespace { namespace check_LOCAL_RAY_RESULT_M_COLLISION_OBJECT { using lc_type=btCollisionWorld::LocalRayResult; static_assert(__builtin_offsetof(lc_type, m_collisionObject)==0, "Check LOCAL_RAY_RESULT_M_COLLISION_OBJECT offset"); } }
namespace { namespace check_RAY_RESULT_CALLBACK_M_COLLISION_OBJECT { using lc_type=btCollisionWorld::RayResultCallback; static_assert(__builtin_offsetof(lc_type, m_collisionObject)==16, "Check RAY_RESULT_CALLBACK_M_COLLISION_OBJECT offset"); } }
namespace { namespace check_SIMPLE_RAY_TRI_RESULT_CALLBACK_M_TRI { using lc_type=SimpleRayTriResultCallback; static_assert(__builtin_offsetof(lc_type, m_tri)==48, "Check SIMPLE_RAY_TRI_RESULT_CALLBACK_M_TRI offset"); } }
namespace { namespace check_SIMPLE_RAY_TRI_RESULT_CALLBACK_M_OBJECT { using lc_type=SimpleRayTriResultCallback; static_assert(__builtin_offsetof(lc_type, m_object)==64, "Check SIMPLE_RAY_TRI_RESULT_CALLBACK_M_OBJECT offset"); } }
namespace { namespace check_SIMPLE_RAY_RESULT_CALLBACK_M_HIT_NORMAL { using lc_type=SimpleRayResultCallback; static_assert(__builtin_offsetof(lc_type, m_hit_normal)==36, "Check SIMPLE_RAY_RESULT_CALLBACK_M_HIT_NORMAL offset"); } }
namespace { namespace check_CONTACT_INFO_OBJECT { using lc_type=ContactInfo; static_assert(__builtin_offsetof(lc_type, object)==0, "Check CONTACT_INFO_OBJECT offset"); } }
namespace { namespace check_CONTACT_INFO_POINT { using lc_type=ContactInfo; static_assert(__builtin_offsetof(lc_type, point)==8, "Check CONTACT_INFO_POINT offset"); } }
namespace { namespace check_CONTACT_INFO_TRI { using lc_type=ContactInfo; static_assert(__builtin_offsetof(lc_type, tri)==24, "Check CONTACT_INFO_TRI offset"); } }
namespace { namespace check_CONTACT_INFO_CALLBACK_CONTACT_INFO { using lc_type=ContactInfoCallback; static_assert(__builtin_offsetof(lc_type, contact_info)==24, "Check CONTACT_INFO_CALLBACK_CONTACT_INFO offset"); } }
namespace { namespace check_RAY_CONTACT_INFO_OBJECT { using lc_type=RayContactInfo; static_assert(__builtin_offsetof(lc_type, object)==0, "Check RAY_CONTACT_INFO_OBJECT offset"); } }
namespace { namespace check_RAY_CONTACT_INFO_HIT_FRACTION { using lc_type=RayContactInfo; static_assert(__builtin_offsetof(lc_type, hit_fraction)==32, "Check RAY_CONTACT_INFO_HIT_FRACTION offset"); } }
namespace { namespace check_SIMPLE_RAY_RESULT_CALLBACK_INFO_CONTACT_INFO { using lc_type=SimpleRayResultCallbackInfo; static_assert(__builtin_offsetof(lc_type, contact_info)==40, "Check SIMPLE_RAY_RESULT_CALLBACK_INFO_CONTACT_INFO offset"); } }
namespace { namespace check_TRI_LIST_CALLBACK_TRI_LIST { using lc_type=TriListCallback; static_assert(__builtin_offsetof(lc_type, tri_list)==24, "Check TRI_LIST_CALLBACK_TRI_LIST offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<int, int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<int, int>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND offset"); } }
namespace { namespace check_MESH_COLLISION_CALLBACK_TRI_PAIRS { using lc_type=MeshCollisionCallback; static_assert(__builtin_offsetof(lc_type, tri_pairs)==24, "Check MESH_COLLISION_CALLBACK_TRI_PAIRS offset"); } }
static_assert(sizeof(ContactInfo) == 32 && std::is_trivially_copy_constructible<ContactInfo>::value && std::is_trivially_destructible<ContactInfo>::value);
static_assert(sizeof(RayContactInfo) == 40 && std::is_trivially_copy_constructible<RayContactInfo>::value && std::is_trivially_destructible<RayContactInfo>::value);
static_assert(sizeof(btVector3) == 16 && std::is_trivially_copy_constructible<btVector3>::value && std::is_trivially_destructible<btVector3>::value);
static_assert(sizeof(ContactInfo) == 32, "Rust construction layout");
static_assert(sizeof(RayContactInfo) == 40, "Rust construction layout");
