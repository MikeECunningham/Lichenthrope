// ABI storage, native library calls and class dispatch for Objects/movementobject.
// Game logic lives in ../src/objects/movementobject.rs.
#include <cstdarg>
#include <type_traits>
using LichVaElement=std::remove_extent<std::va_list>::type;
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: movementobject.cpp
//      Developer: Wolfire Games LLC
//    Modified By: Overgrowth Online (crxhvrd)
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
#include "movementobject.h"

#include <Objects/riggedobject.h>
#include <Objects/itemobject.h>
#include <Objects/pathpointobject.h>
#include <Objects/group.h>
#include <Objects/hotspot.h>

#include <Graphics/pxdebugdraw.h>
#include <Graphics/particles.h>
#include <Graphics/models.h>
#include <Graphics/text.h>

#include <Asset/Asset/material.h>
#include <Asset/Asset/voicefile.h>

#include <Internal/common.h>
#include <Internal/filesystem.h>
#include <Internal/memwrite.h>
#include <Internal/comma_separated_list.h>
#include <Internal/checksum.h>
#include <Internal/profiler.h>

#include <Math/vec2math.h>
#include <Math/vec3math.h>
#include <Math/vec4math.h>

#include <Editors/mem_read_entity_description.h>
#include <Editors/actors_editor.h>
#include <Editors/map_editor.h>

#include <Sound/sound.h>
#include <Sound/threaded_sound_wrapper.h>

#include <Asset/Asset/objectfile.h>
#include <Asset/Asset/actorfile.h>

#include <Online/online.h>
#include <Online/friendly_progression.h>
#include <Online/local_profiles.h>
#include <Online/online_utility.h>
#include <Online/Message/set_object_enabled_message.h>
#include <Online/online_datastructures.h>

#include <Main/scenegraph.h>
#include <Main/engine.h>

#include <Scripting/angelscript/add_on/scriptarray/scriptarray.h>
#include <Scripting/angelscript/asfuncs.h>

#include <Game/level.h>
#include <Logging/logdata.h>
#include <UserInput/input.h>
#include <AI/navmesh.h>

#include <angelscript.h>
#include <SDL.h>
#include <algorithm>

extern "C" int lich_pose_rand();
extern "C" float lich_pose_range(float, float);

#include <cstddef>
struct LichMassSegment {
    BoneTransform base, tip;
    vec3 base_point, tip_point;
    float mass;
};
struct LichHipInput {
    BoneTransform hip, feet[2];
    vec3 hip_points[2], foot_points[2], root, velocity;
    float lengths[2];
    vec3 old_offset;
};
static_assert(sizeof(vec3) == 12 && sizeof(quaternion) == 16 &&
              sizeof(BoneTransform) == 28 && offsetof(BoneTransform, origin) == 16 &&
              sizeof(LichMassSegment) == 84 && sizeof(LichHipInput) == 176,
              "Update movement.rs for this engine's data layout");
extern "C" {
    void lich_movement_before_pose(vec3*, const vec3*, bool, float, float, float, vec3*);
    bool lich_movement_after_pose(vec3*, const vec3*, float, const float*, float*);
    bool lich_movement_rotation(const vec3*, float*);
    void lich_movement_facing(const float*, vec3*);
    void lich_movement_editor_facing(const float*, vec3*);
    void lich_movement_center_of_mass(const LichMassSegment*, vec3*);
    void lich_movement_hip_ik(const LichHipInput*, int, vec3*, quaternion*);
}
namespace {
extern "C" {
int lich_pick_look(const float*,size_t,float);
}
}
namespace {
}
namespace {
}
#include <Scripting/angelscript/ascollisions.h>
static_assert(sizeof(CollisionPoint)==44 && offsetof(CollisionPoint, normal)==12 &&
              offsetof(CollisionPoint, custom_normal)==24 && offsetof(CollisionPoint, id)==36);
// AngelScript stores character state. Copy temporary arrays and sweep results
// at the call boundary. No pointer into a script array survives a callback.
#include <Scripting/angelscript/ascollisions.h>
namespace {
using LedgeCast = const CollisionPoint* (*)(ASCollisions*, int, const vec3&, const vec3&, float, vec3&,
                                            size_t&);
struct LedgeQuery {
    ASCollisions* scene;
    LedgeCast cast;
};
struct LedgeCandidate {
    vec3 direction, closest;
    bool down;
};
struct LedgeMotion {
    vec3 position, velocity;
    float leg;
};
struct LedgeShimmy {
    vec3 target[4], grip[4], arc[4];
    float weight[4];
    vec3 pos, velocity, dir, lag, origin;
    float leg, ik, height, transition;
    vec3 last[2], old[2], shift, body;
};
static_assert(sizeof(LedgeShimmy) == 308 && sizeof(LedgeCandidate) == 28 && sizeof(LedgeMotion) == 28 &&
              sizeof(CollisionPoint) == 44);
extern "C" {
bool lich_ledge_probe(LedgeQuery&, const vec3&, float, LedgeCandidate&);
bool lich_ledge_height(LedgeQuery&, const vec3&, const vec3&, float, float&);
int lich_ledge_depth(LedgeQuery&, const vec3&, const vec3&, float, float, float);
void lich_grip_lead(const vec3&, const vec3&, vec3&);
void lich_grip_sample(const vec3&, const vec3&, float, float, float, float, const vec3*, vec3&);
float lich_grip_speed(const vec3&, vec3&, int);
void lich_ledge_ik(LedgeQuery&, LedgeShimmy&);
float lich_ledge_spring(LedgeMotion&, const vec3&, float, float, bool, bool, float, int);
void lich_ledge_steer(vec3&, const vec3&, const vec3&, float, float, float, float, int, bool);
}
} // namespace

extern AnimationConfig animation_config;
extern std::string script_dir_path;
extern Timer game_timer;

extern bool g_perform_occlusion_query;

extern bool g_debug_runtime_disable_movement_object_draw;
extern bool g_debug_runtime_disable_movement_object_draw_depth_map;
extern bool g_debug_runtime_disable_movement_object_pre_draw_camera;
extern bool g_debug_runtime_disable_movement_object_pre_draw_frame;

//-----------------------------------------------------------------------------
// Functions
//-----------------------------------------------------------------------------


int GetStateID(std::vector<MovementObject::OcclusionState>& occlusion_states, int cam_id);

// Interpolate the network data.

// Overgrowth Online: show a pose from the owner's stream. The physics bones and
// the collision sphere follow it too: scripts here (AI sight, hits) look at them.

// Overgrowth Online: from now on run here (false) or show the owner's stream
// (true). Running it again, its script brings the body in line with the game
// state that was streamed into it (OnNetworkResume: a ragdoll stays a ragdoll).

// Overgrowth Online: the script variables that carry a character's game state

// Bleeding and fire can still injure an otherwise full-health character.

// Proxy health from Source/Objects/movementobject.cpp, Overgrowth Online (crxhvrd).
// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
static_assert(CharSnapshot::kVitalOnGround == 1 && CharSnapshot::kVitalStartled == 2 &&
              CharSnapshot::kVitalBlocking == 4 && CharSnapshot::kVitalHasWound == 8 &&
              CharSnapshot::kVitalRestorePhase == 16 && CharSnapshot::kVitalRestoreSucceeded == 32 &&
              CharSnapshot::kVitalUnaware == 64, "Review snapshot.rs flag bits");

// Overgrowth Online: a proxy holds what its owner says it holds. Slots 0-3 are
// the hands and the sheaths (aschar.as weapon_slots); anything attached here
// that the owner no longer lists is let go. The host settles races: an item
// already in someone else's hand there is not taken, its claimant's machine
// is told to drop it.

// Overgrowth Online: the pose we stream for a character we simulate

struct GridCellInfo {
    bool solid;
    bool walkable;
    bool boundary;
    vec3 avg_collide;
};

static_assert(sizeof(GridCellInfo)==16, "Rust element width");
const int _grid_size = 11;

int GridIndexFromCoord(int x, int y, int z);

// static btSoftBody* soft_body = NULL;
// static btRigidBody* soft_body_attach = NULL;

// Overgrowth Online (perf C4): split again only when the text changed (an empty list splits to
// nothing, so the empty start is right)

namespace {

enum ChainPointLabels { kHandPoint,
                        kWristPoint,
                        kElbowPoint,
                        kShoulderPoint,
                        kCollarTipPoint,
                        kCollarPoint,
                        kNumArmPoints };
enum IKLabel { kLeftArmIK,
               kRightArmIK,
               kLeftLegIK,
               kRightLegIK,
               kHeadIK,
               kLeftEarIK,
               kRightEarIK,
               kTorsoIK,
               kTailIK,
               kNumIK };
enum IdleType { _stand,
                _active,
                _combat };

// Key transform enums
const int kHeadKey = 0;
const int kLeftArmKey = 1;
const int kRightArmKey = 2;
const int kLeftLegKey = 3;
const int kRightLegKey = 4;
const int kChestKey = 5;
const int kHipKey = 6;
const int kNumKeys = 7;

enum Species {
    _rabbit = 0,
    _wolf = 1,
    _dog = 2,
    _rat = 3,
    _cat = 4
};

template <typename T>
class CScriptArrayWrapper {
   public:
    CScriptArray* c_script_array_;
};

#define rigged_object_SetFrameMatrix(A, B) (rigged_object.animation_frame_bone_matrices[A] = B)
#define rigged_object_GetFrameMatrix(A) (rigged_object.animation_frame_bone_matrices[A])
#define rigged_object_GetTransformedBonePoint(A, B) (GetTransformedBonePoint(&rigged_object, A, B))
#define rigged_object_RotateBoneToMatchVec(A, B, C) (RotateBoneToMatchVec(&rigged_object, A, B, C))

#define skeleton_GetParent(A) (skeleton.parents[A])

typedef enum {
    kLeftEye,
    kRightEye
} WhichEye;

#undef rigged_object_SetFrameMatrix
#undef rigged_object_GetFrameMatrix
#undef rigged_object_GetTransformedBonePoint
#undef rigged_object_RotateBoneToMatchVec
#undef skeleton_GetParent

}  // namespace

extern std::stack<ASContext*> active_context_stack;
static void ItemObjectError(int which) __attribute__((noreturn));


// Attack asset access stays at the existing ownership boundary.
extern "C" {
void lich_forget_fighter(void*);
bool lich_attack_recorded(void*);
float lich_attack_history(void*,bool,float,const std::string*,int,int,bool);
}

namespace { namespace check_SPHERE_COLLISION_CONTACTS { using lc_type=SphereCollision; static_assert(__builtin_offsetof(lc_type, contacts)==32, "Check SPHERE_COLLISION_CONTACTS offset"); } }
namespace { namespace check_AS_COLLISIONS_AS_COL { using lc_type=ASCollisions; static_assert(__builtin_offsetof(lc_type, as_col)==8, "Check AS_COLLISIONS_AS_COL offset"); } }
namespace { namespace check_SPHERE_COLLISION_POSITION { using lc_type=SphereCollision; static_assert(__builtin_offsetof(lc_type, position)==4, "Check SPHERE_COLLISION_POSITION offset"); } }
namespace { namespace check_LEDGE_QUERY_SCENE { using lc_type=LedgeQuery; static_assert(__builtin_offsetof(lc_type, scene)==0, "Check LEDGE_QUERY_SCENE offset"); } }
namespace { namespace check_LEDGE_QUERY_CAST { using lc_type=LedgeQuery; static_assert(__builtin_offsetof(lc_type, cast)==8, "Check LEDGE_QUERY_CAST offset"); } }
namespace { namespace check_LEDGE_CANDIDATE_DIRECTION { using lc_type=LedgeCandidate; static_assert(__builtin_offsetof(lc_type, direction)==0, "Check LEDGE_CANDIDATE_DIRECTION offset"); } }
namespace { namespace check_LEDGE_CANDIDATE_CLOSEST { using lc_type=LedgeCandidate; static_assert(__builtin_offsetof(lc_type, closest)==12, "Check LEDGE_CANDIDATE_CLOSEST offset"); } }
namespace { namespace check_LEDGE_CANDIDATE_DOWN { using lc_type=LedgeCandidate; static_assert(__builtin_offsetof(lc_type, down)==24, "Check LEDGE_CANDIDATE_DOWN offset"); } }
namespace { namespace check_LEDGE_SHIMMY_TARGET { using lc_type=LedgeShimmy; static_assert(__builtin_offsetof(lc_type, target)==0, "Check LEDGE_SHIMMY_TARGET offset"); } }
namespace { namespace check_LEDGE_SHIMMY_GRIP { using lc_type=LedgeShimmy; static_assert(__builtin_offsetof(lc_type, grip)==48, "Check LEDGE_SHIMMY_GRIP offset"); } }
namespace { namespace check_LEDGE_SHIMMY_ARC { using lc_type=LedgeShimmy; static_assert(__builtin_offsetof(lc_type, arc)==96, "Check LEDGE_SHIMMY_ARC offset"); } }
namespace { namespace check_LEDGE_SHIMMY_WEIGHT { using lc_type=LedgeShimmy; static_assert(__builtin_offsetof(lc_type, weight)==144, "Check LEDGE_SHIMMY_WEIGHT offset"); } }
namespace { namespace check_LEDGE_SHIMMY_POS { using lc_type=LedgeShimmy; static_assert(__builtin_offsetof(lc_type, pos)==160, "Check LEDGE_SHIMMY_POS offset"); } }
namespace { namespace check_LEDGE_SHIMMY_VELOCITY { using lc_type=LedgeShimmy; static_assert(__builtin_offsetof(lc_type, velocity)==172, "Check LEDGE_SHIMMY_VELOCITY offset"); } }
namespace { namespace check_LEDGE_SHIMMY_DIR { using lc_type=LedgeShimmy; static_assert(__builtin_offsetof(lc_type, dir)==184, "Check LEDGE_SHIMMY_DIR offset"); } }
namespace { namespace check_LEDGE_SHIMMY_LAG { using lc_type=LedgeShimmy; static_assert(__builtin_offsetof(lc_type, lag)==196, "Check LEDGE_SHIMMY_LAG offset"); } }
namespace { namespace check_LEDGE_SHIMMY_ORIGIN { using lc_type=LedgeShimmy; static_assert(__builtin_offsetof(lc_type, origin)==208, "Check LEDGE_SHIMMY_ORIGIN offset"); } }
namespace { namespace check_LEDGE_SHIMMY_LEG { using lc_type=LedgeShimmy; static_assert(__builtin_offsetof(lc_type, leg)==220, "Check LEDGE_SHIMMY_LEG offset"); } }
namespace { namespace check_LEDGE_SHIMMY_IK { using lc_type=LedgeShimmy; static_assert(__builtin_offsetof(lc_type, ik)==224, "Check LEDGE_SHIMMY_IK offset"); } }
namespace { namespace check_LEDGE_SHIMMY_HEIGHT { using lc_type=LedgeShimmy; static_assert(__builtin_offsetof(lc_type, height)==228, "Check LEDGE_SHIMMY_HEIGHT offset"); } }
namespace { namespace check_LEDGE_SHIMMY_TRANSITION { using lc_type=LedgeShimmy; static_assert(__builtin_offsetof(lc_type, transition)==232, "Check LEDGE_SHIMMY_TRANSITION offset"); } }
namespace { namespace check_LEDGE_SHIMMY_LAST { using lc_type=LedgeShimmy; static_assert(__builtin_offsetof(lc_type, last)==236, "Check LEDGE_SHIMMY_LAST offset"); } }
namespace { namespace check_LEDGE_SHIMMY_OLD { using lc_type=LedgeShimmy; static_assert(__builtin_offsetof(lc_type, old)==260, "Check LEDGE_SHIMMY_OLD offset"); } }
namespace { namespace check_LEDGE_SHIMMY_SHIFT { using lc_type=LedgeShimmy; static_assert(__builtin_offsetof(lc_type, shift)==284, "Check LEDGE_SHIMMY_SHIFT offset"); } }
namespace { namespace check_LEDGE_SHIMMY_BODY { using lc_type=LedgeShimmy; static_assert(__builtin_offsetof(lc_type, body)==296, "Check LEDGE_SHIMMY_BODY offset"); } }
namespace { namespace check_LEDGE_MOTION_POSITION { using lc_type=LedgeMotion; static_assert(__builtin_offsetof(lc_type, position)==0, "Check LEDGE_MOTION_POSITION offset"); } }
namespace { namespace check_LEDGE_MOTION_VELOCITY { using lc_type=LedgeMotion; static_assert(__builtin_offsetof(lc_type, velocity)==12, "Check LEDGE_MOTION_VELOCITY offset"); } }
namespace { namespace check_LEDGE_MOTION_LEG { using lc_type=LedgeMotion; static_assert(__builtin_offsetof(lc_type, leg)==24, "Check LEDGE_MOTION_LEG offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CONTROLLED { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, controlled)==792, "Check MOVEMENT_OBJECT_CONTROLLED offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_REMOTE { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, remote)==793, "Check MOVEMENT_OBJECT_REMOTE offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_WAS_CONTROLLED { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, was_controlled)==794, "Check MOVEMENT_OBJECT_WAS_CONTROLLED offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_STATIC_CHAR { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, static_char)==795, "Check MOVEMENT_OBJECT_STATIC_CHAR offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_VOICE_SOUND { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, voice_sound)==800, "Check MOVEMENT_OBJECT_VOICE_SOUND offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CONNECTED_PATHPOINT_ID { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, connected_pathpoint_id)==1088, "Check MOVEMENT_OBJECT_CONNECTED_PATHPOINT_ID offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_DO_CONNECTION_FINALIZATION_REMAP { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, do_connection_finalization_remap)==1168, "Check MOVEMENT_OBJECT_DO_CONNECTION_FINALIZATION_REMAP offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CONTROLLER_ID { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, controller_id)==1208, "Check MOVEMENT_OBJECT_CONTROLLER_ID offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CAMERA_ID { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, camera_id)==1212, "Check MOVEMENT_OBJECT_CAMERA_ID offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_VISIBLE { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, visible)==1216, "Check MOVEMENT_OBJECT_VISIBLE offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NO_GRAB { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, no_grab)==1220, "Check MOVEMENT_OBJECT_NO_GRAB offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_FOCUSED_CHARACTER { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, focused_character)==1224, "Check MOVEMENT_OBJECT_FOCUSED_CHARACTER offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_IS_PLAYER { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, is_player)==1488, "Check MOVEMENT_OBJECT_IS_PLAYER offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_RESET_TIME { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, reset_time)==1532, "Check MOVEMENT_OBJECT_RESET_TIME offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CHAR_SPHERE { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, char_sphere)==2280, "Check MOVEMENT_OBJECT_CHAR_SPHERE offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_SHADER { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, shader)==2528, "Check MOVEMENT_OBJECT_SHADER offset"); } }
namespace { namespace check_OBJECT_BOX { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, box_)==64, "Check OBJECT_BOX offset"); } }
namespace { namespace check_BOX_DIMS { using lc_type=Box; static_assert(__builtin_offsetof(lc_type, dims)==12, "Check BOX_DIMS offset"); } }
namespace { namespace check_OBJECT_CREATED_ON_THE_FLY { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, created_on_the_fly)==225, "Check OBJECT_CREATED_ON_THE_FLY offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_ENV_OBJECT_ATTACH_DATA { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, env_object_attach_data)==1464, "Check MOVEMENT_OBJECT_ENV_OBJECT_ATTACH_DATA offset"); } }
namespace { namespace check_ATTACHED_ENV_OBJECT_DIRECT_PTR { using lc_type=AttachedEnvObject; static_assert(__builtin_offsetof(lc_type, direct_ptr)==8, "Check ATTACHED_ENV_OBJECT_DIRECT_PTR offset"); } }
namespace { namespace check_AS_ARG_TYPE { using lc_type=ASArg; static_assert(__builtin_offsetof(lc_type, type)==0, "Check AS_ARG_TYPE offset"); } }
namespace { namespace check_AS_ARG_DATA { using lc_type=ASArg; static_assert(__builtin_offsetof(lc_type, data)==8, "Check AS_ARG_DATA offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_AS_CONTEXT { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, as_context)==1056, "Check MOVEMENT_OBJECT_AS_CONTEXT offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_AS_FUNCS { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, as_funcs)==2368, "Check MOVEMENT_OBJECT_AS_FUNCS offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NEEDS_PREDRAW_UPDATE { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, needs_predraw_update)==1528, "Check MOVEMENT_OBJECT_NEEDS_PREDRAW_UPDATE offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_RIGGED_OBJECT { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, rigged_object_)==2208, "Check MOVEMENT_OBJECT_RIGGED_OBJECT offset"); } }
namespace { namespace check_RIGGED_OBJECT_CHILDREN { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, children)==6120, "Check RIGGED_OBJECT_CHILDREN offset"); } }
namespace { namespace check_OBJECT_SCENEGRAPH { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, scenegraph_)==344, "Check OBJECT_SCENEGRAPH offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_ATTACHED_ENV_OBJECT_BONE_CONNECTION_DIRTY { using lc_type=AttachedEnvObject; static_assert(__builtin_offsetof(lc_type, bone_connection_dirty)==0, "Check ATTACHED_ENV_OBJECT_BONE_CONNECTION_DIRTY offset"); } }
namespace { namespace check_ATTACHED_ENV_OBJECT_BONE_CONNECTS { using lc_type=AttachedEnvObject; static_assert(__builtin_offsetof(lc_type, bone_connects)==20, "Check ATTACHED_ENV_OBJECT_BONE_CONNECTS offset"); } }
namespace { namespace check_BONE_CONNECT_BONE_ID { using lc_type=BoneConnect; static_assert(__builtin_offsetof(lc_type, bone_id)==0, "Check BONE_CONNECT_BONE_ID offset"); } }
namespace { namespace check_RIGGED_OBJECT_DISPLAY_BONE_TRANSFORMS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, display_bone_transforms)==2472, "Check RIGGED_OBJECT_DISPLAY_BONE_TRANSFORMS offset"); } }
namespace { namespace check_BONE_CONNECT_REL_MAT { using lc_type=BoneConnect; static_assert(__builtin_offsetof(lc_type, rel_mat)==8, "Check BONE_CONNECT_REL_MAT offset"); } }
namespace { namespace check_OBJECT_ONLINE_TRANSFORM_DIRTY { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, online_transform_dirty)==132, "Check OBJECT_ONLINE_TRANSFORM_DIRTY offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NAMETAG_STRING { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, nametag_string)==1296, "Check MOVEMENT_OBJECT_NAMETAG_STRING offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NAMETAG_LAST_POSITION { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, nametag_last_position)==1328, "Check MOVEMENT_OBJECT_NAMETAG_LAST_POSITION offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_POSITION { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, position)==1492, "Check MOVEMENT_OBJECT_POSITION offset"); } }
namespace { namespace check_TIMER_GAME_TIME { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, game_time)==16, "Check TIMER_GAME_TIME offset"); } }
namespace { namespace check_PLAYER_STATE_IS_BOT { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, is_bot)==21, "Check PLAYER_STATE_IS_BOT offset"); } }
namespace { namespace check_PLAYER_STATE_PLAYERNAME { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, playername)==24, "Check PLAYER_STATE_PLAYERNAME offset"); } }
namespace { namespace check_OCCLUSION_STATE_CAM_ID { using lc_type=MovementObject::OcclusionState; static_assert(__builtin_offsetof(lc_type, cam_id)==0, "Check OCCLUSION_STATE_CAM_ID offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_OCCLUSION_STATES { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, occlusion_states)==744, "Check MOVEMENT_OBJECT_OCCLUSION_STATES offset"); } }
namespace { namespace check_OCCLUSION_STATE_OCCLUDED { using lc_type=MovementObject::OcclusionState; static_assert(__builtin_offsetof(lc_type, occluded)==4, "Check OCCLUSION_STATE_OCCLUDED offset"); } }
namespace { namespace check_OBJECT_ENABLED { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, enabled_)==45, "Check OBJECT_ENABLED offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_OCCLUSION_QUERIES { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, occlusion_queries)==768, "Check MOVEMENT_OBJECT_OCCLUSION_QUERIES offset"); } }
namespace { namespace check_OCCLUSION_QUERY_IN_PROGRESS { using lc_type=MovementObject::OcclusionQuery; static_assert(__builtin_offsetof(lc_type, in_progress)==4, "Check OCCLUSION_QUERY_IN_PROGRESS offset"); } }
namespace { namespace check_OCCLUSION_QUERY_ID { using lc_type=MovementObject::OcclusionQuery; static_assert(__builtin_offsetof(lc_type, id)==0, "Check OCCLUSION_QUERY_ID offset"); } }
namespace { namespace check_OCCLUSION_QUERY_CAM_ID { using lc_type=MovementObject::OcclusionQuery; static_assert(__builtin_offsetof(lc_type, cam_id)==8, "Check OCCLUSION_QUERY_CAM_ID offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NETWORK_PROXY { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, network_proxy)==1584, "Check MOVEMENT_OBJECT_NETWORK_PROXY offset"); } }
namespace { namespace check_FRAME_POSITION { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, position)==12, "Check FRAME_POSITION offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_VELOCITY { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, velocity)==1504, "Check MOVEMENT_OBJECT_VELOCITY offset"); } }
namespace { namespace check_FRAME_VELOCITY { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, velocity)==24, "Check FRAME_VELOCITY offset"); } }
namespace { namespace check_FRAME_FACING { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, facing)==36, "Check FRAME_FACING offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_FACING { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, facing)==2172, "Check MOVEMENT_OBJECT_FACING offset"); } }
namespace { namespace check_RIGGED_OBJECT_SKELETON { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, skeleton_)==2744, "Check RIGGED_OBJECT_SKELETON offset"); } }
namespace { namespace check_SKELETON_PHYSICS_BONES { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, physics_bones)==112, "Check SKELETON_PHYSICS_BONES offset"); } }
namespace { namespace check_FRAME_BONES { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, bones)==48, "Check FRAME_BONES offset"); } }
namespace { namespace check_RIGGED_OBJECT_NETWORK_DISPLAY_BONE_MATRICES { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, network_display_bone_matrices)==2304, "Check RIGGED_OBJECT_NETWORK_DISPLAY_BONE_MATRICES offset"); } }
namespace { namespace check_PHYSICS_BONE_BULLET_OBJECT { using lc_type=PhysicsBone; static_assert(__builtin_offsetof(lc_type, bullet_object)==8, "Check PHYSICS_BONE_BULLET_OBJECT offset"); } }
namespace { namespace check_PHYSICS_BONE_DISPLAY_SCALE { using lc_type=PhysicsBone; static_assert(__builtin_offsetof(lc_type, display_scale)==24, "Check PHYSICS_BONE_DISPLAY_SCALE offset"); } }
namespace { namespace check_BULLET_OBJECT_COM_OFFSET { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, com_offset)==188, "Check BULLET_OBJECT_COM_OFFSET offset"); } }
namespace { namespace check_BONE_ROTATION { using lc_type=CharSnapshot::Bone; static_assert(__builtin_offsetof(lc_type, rotation)==0, "Check BONE_ROTATION offset"); } }
namespace { namespace check_BONE_TRANSLATION { using lc_type=CharSnapshot::Bone; static_assert(__builtin_offsetof(lc_type, translation)==16, "Check BONE_TRANSLATION offset"); } }
namespace { namespace check_BULLET_OBJECT_BODY { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, body)==152, "Check BULLET_OBJECT_BODY offset"); } }
namespace { namespace check_RIGGED_OBJECT_NETWORK_PROXY { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, network_proxy)==2328, "Check RIGGED_OBJECT_NETWORK_PROXY offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NET_BUFFER { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, net_buffer)==1592, "Check MOVEMENT_OBJECT_NET_BUFFER offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NET_SLOTS_SRC_MS { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, net_slots_src_ms)==2164, "Check MOVEMENT_OBJECT_NET_SLOTS_SRC_MS offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NET_LOCAL_SINCE_MS { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, net_local_since_ms)==2104, "Check MOVEMENT_OBJECT_NET_LOCAL_SINCE_MS offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NET_RESTORE_PENDING { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, net_restore_pending)==2058, "Check MOVEMENT_OBJECT_NET_RESTORE_PENDING offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NET_RESTORE_PHASE { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, net_restore_phase)==2056, "Check MOVEMENT_OBJECT_NET_RESTORE_PHASE offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NET_RESTORE_FRACTION { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, net_restore_fraction)==2060, "Check MOVEMENT_OBJECT_NET_RESTORE_FRACTION offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_RIG_CHARACTER_PATH { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, rig_character_path)==2120, "Check MOVEMENT_OBJECT_RIG_CHARACTER_PATH offset"); } }
namespace { namespace check_RIGGED_OBJECT_ATTACHED_ITEMS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, attached_items)==2512, "Check RIGGED_OBJECT_ATTACHED_ITEMS offset"); } }
namespace { namespace check_ATTACHED_ITEMS_ITEMS { using lc_type=AttachedItems; static_assert(__builtin_offsetof(lc_type, items)==0, "Check ATTACHED_ITEMS_ITEMS offset"); } }
namespace { namespace check_ATTACHED_ITEM_ITEM { using lc_type=AttachedItem; static_assert(__builtin_offsetof(lc_type, item)==8, "Check ATTACHED_ITEM_ITEM offset"); } }
namespace { namespace check_ITEM_CONNECTION_ID { using lc_type=ItemConnection; static_assert(__builtin_offsetof(lc_type, id)==0, "Check ITEM_CONNECTION_ID offset"); } }
namespace { namespace check_ITEM_CONNECTION_ATTACHMENT_TYPE { using lc_type=ItemConnection; static_assert(__builtin_offsetof(lc_type, attachment_type)==4, "Check ITEM_CONNECTION_ATTACHMENT_TYPE offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, attachment_type)==96, "Check ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE offset"); } }
namespace { namespace check_ITEM_CONNECTION_ATTACHMENT_REF { using lc_type=ItemConnection; static_assert(__builtin_offsetof(lc_type, attachment_ref)==8, "Check ITEM_CONNECTION_ATTACHMENT_REF offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_REF { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, attachment_ref)==104, "Check ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_REF offset"); } }
namespace { namespace check_ITEM_CONNECTION_MIRRORED { using lc_type=ItemConnection; static_assert(__builtin_offsetof(lc_type, mirrored)==24, "Check ITEM_CONNECTION_MIRRORED offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_MIRROR { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, attachment_mirror)==120, "Check ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_MIRROR offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NET_VITALS_SUPPORT { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, net_vitals_support)==2168, "Check MOVEMENT_OBJECT_NET_VITALS_SUPPORT offset"); } }
static_assert(sizeof(MovementObject::HealthRestoreState) == 12 &&
              alignof(MovementObject::HealthRestoreState) == 4 &&
              std::is_trivially_copyable<MovementObject::HealthRestoreState>::value);
namespace { namespace check_HEALTH_RESTORE_STATE_AVAILABLE { using lc_type=MovementObject::HealthRestoreState; static_assert(__builtin_offsetof(lc_type, available)==0, "Check HEALTH_RESTORE_STATE_AVAILABLE offset"); } }
namespace { namespace check_HEALTH_RESTORE_STATE_DAMAGE { using lc_type=MovementObject::HealthRestoreState; static_assert(__builtin_offsetof(lc_type, damage)==4, "Check HEALTH_RESTORE_STATE_DAMAGE offset"); } }
namespace { namespace check_HEALTH_RESTORE_STATE_ONGOING_INJURY { using lc_type=MovementObject::HealthRestoreState; static_assert(__builtin_offsetof(lc_type, ongoing_injury)==8, "Check HEALTH_RESTORE_STATE_ONGOING_INJURY offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NET_HAS_WOUND { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, net_has_wound)==2064, "Check MOVEMENT_OBJECT_NET_HAS_WOUND offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NET_RESTORE_SUCCEEDED { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, net_restore_succeeded)==2057, "Check MOVEMENT_OBJECT_NET_RESTORE_SUCCEEDED offset"); } }
namespace { namespace check_VITALS_VALID { using lc_type=CharSnapshot::Vitals; static_assert(__builtin_offsetof(lc_type, valid)==0, "Check VITALS_VALID offset"); } }
namespace { namespace check_VITALS_KNOCKED_OUT { using lc_type=CharSnapshot::Vitals; static_assert(__builtin_offsetof(lc_type, knocked_out)==1, "Check VITALS_KNOCKED_OUT offset"); } }
namespace { namespace check_VITALS_STATE { using lc_type=CharSnapshot::Vitals; static_assert(__builtin_offsetof(lc_type, state)==2, "Check VITALS_STATE offset"); } }
namespace { namespace check_VITALS_FLAGS { using lc_type=CharSnapshot::Vitals; static_assert(__builtin_offsetof(lc_type, flags)==3, "Check VITALS_FLAGS offset"); } }
namespace { namespace check_VITALS_KO_SHIELD { using lc_type=CharSnapshot::Vitals; static_assert(__builtin_offsetof(lc_type, ko_shield)==4, "Check VITALS_KO_SHIELD offset"); } }
namespace { namespace check_VITALS_TEMP_HEALTH { using lc_type=CharSnapshot::Vitals; static_assert(__builtin_offsetof(lc_type, temp_health)==8, "Check VITALS_TEMP_HEALTH offset"); } }
namespace { namespace check_VITALS_PERMANENT_HEALTH { using lc_type=CharSnapshot::Vitals; static_assert(__builtin_offsetof(lc_type, permanent_health)==12, "Check VITALS_PERMANENT_HEALTH offset"); } }
namespace { namespace check_VITALS_BLOOD_HEALTH { using lc_type=CharSnapshot::Vitals; static_assert(__builtin_offsetof(lc_type, blood_health)==16, "Check VITALS_BLOOD_HEALTH offset"); } }
namespace { namespace check_VITALS_BLOCK_HEALTH { using lc_type=CharSnapshot::Vitals; static_assert(__builtin_offsetof(lc_type, block_health)==20, "Check VITALS_BLOCK_HEALTH offset"); } }
namespace { namespace check_VITALS_DUCK_AMOUNT { using lc_type=CharSnapshot::Vitals; static_assert(__builtin_offsetof(lc_type, duck_amount)==24, "Check VITALS_DUCK_AMOUNT offset"); } }
namespace { namespace check_VITALS_TARGET_ID { using lc_type=CharSnapshot::Vitals; static_assert(__builtin_offsetof(lc_type, target_id)==28, "Check VITALS_TARGET_ID offset"); } }
namespace { namespace check_VITALS_TETHERED { using lc_type=CharSnapshot::Vitals; static_assert(__builtin_offsetof(lc_type, tethered)==32, "Check VITALS_TETHERED offset"); } }
namespace { namespace check_VITALS_TETHER_ID { using lc_type=CharSnapshot::Vitals; static_assert(__builtin_offsetof(lc_type, tether_id)==36, "Check VITALS_TETHER_ID offset"); } }
namespace { namespace check_VITALS_BLOCK_STUNNED { using lc_type=CharSnapshot::Vitals; static_assert(__builtin_offsetof(lc_type, block_stunned)==40, "Check VITALS_BLOCK_STUNNED offset"); } }
namespace { namespace check_VITALS_BLOCK_STUNNED_BY { using lc_type=CharSnapshot::Vitals; static_assert(__builtin_offsetof(lc_type, block_stunned_by)==44, "Check VITALS_BLOCK_STUNNED_BY offset"); } }
namespace { namespace check_VITALS_ATTACKED_BY { using lc_type=CharSnapshot::Vitals; static_assert(__builtin_offsetof(lc_type, attacked_by)==48, "Check VITALS_ATTACKED_BY offset"); } }
namespace { namespace check_VITALS_PRIMARY_SLOT { using lc_type=CharSnapshot::Vitals; static_assert(__builtin_offsetof(lc_type, primary_slot)==52, "Check VITALS_PRIMARY_SLOT offset"); } }
namespace { namespace check_VITALS_SLOTS { using lc_type=CharSnapshot::Vitals; static_assert(__builtin_offsetof(lc_type, slots)==56, "Check VITALS_SLOTS offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NET_UNAWARE { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, net_unaware)==2065, "Check MOVEMENT_OBJECT_NET_UNAWARE offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level)==40, "Check SCENE_GRAPH_LEVEL offset"); } }
namespace { namespace check_ITEM_OBJECT_NET_RELEASED_MS { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, net_released_ms)==648, "Check ITEM_OBJECT_NET_RELEASED_MS offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NET_DROP_ORDER_MS { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, net_drop_order_ms)==2152, "Check MOVEMENT_OBJECT_NET_DROP_ORDER_MS offset"); } }
namespace { namespace check_FRAME_ID { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, id)==0, "Check FRAME_ID offset"); } }
namespace { namespace check_RIGGED_OBJECT_NETWORK_SKELETON_ID { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, network_skeleton_id)==2388, "Check RIGGED_OBJECT_NETWORK_SKELETON_ID offset"); } }
namespace { namespace check_FRAME_SKELETON { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, skeleton)==8, "Check FRAME_SKELETON offset"); } }
namespace { namespace check_BULLET_OBJECT_TRANSFORM { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, transform)==0, "Check BULLET_OBJECT_TRANSFORM offset"); } }
namespace { namespace check_FRAME_VITALS { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, vitals)==108, "Check FRAME_VITALS offset"); } }
namespace { namespace check_RIGGED_OBJECT_MORPH_TARGETS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, morph_targets)==6096, "Check RIGGED_OBJECT_MORPH_TARGETS offset"); } }
namespace { namespace check_FRAME_HAS_MORPHS { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, has_morphs)==72, "Check FRAME_HAS_MORPHS offset"); } }
namespace { namespace check_FRAME_MORPHS { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, morphs)==80, "Check FRAME_MORPHS offset"); } }
namespace { namespace check_MORPH_INDEX { using lc_type=CharSnapshot::Morph; static_assert(__builtin_offsetof(lc_type, index)==0, "Check MORPH_INDEX offset"); } }
namespace { namespace check_MORPH_TARGET_DISP_WEIGHT { using lc_type=MorphTarget; static_assert(__builtin_offsetof(lc_type, disp_weight)==68, "Check MORPH_TARGET_DISP_WEIGHT offset"); } }
namespace { namespace check_MORPH_DISP_WEIGHT { using lc_type=CharSnapshot::Morph; static_assert(__builtin_offsetof(lc_type, disp_weight)==4, "Check MORPH_DISP_WEIGHT offset"); } }
namespace { namespace check_MORPH_TARGET_MOD_WEIGHT { using lc_type=MorphTarget; static_assert(__builtin_offsetof(lc_type, mod_weight)==80, "Check MORPH_TARGET_MOD_WEIGHT offset"); } }
namespace { namespace check_MORPH_MOD_WEIGHT { using lc_type=CharSnapshot::Morph; static_assert(__builtin_offsetof(lc_type, mod_weight)==8, "Check MORPH_MOD_WEIGHT offset"); } }
namespace { namespace check_GL_STATE_BLEND { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend)==2, "Check GL_STATE_BLEND offset"); } }
namespace { namespace check_GL_STATE_CULL_FACE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, cull_face)==1, "Check GL_STATE_CULL_FACE offset"); } }
namespace { namespace check_GL_STATE_DEPTH_TEST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_test)==0, "Check GL_STATE_DEPTH_TEST offset"); } }
namespace { namespace check_GL_STATE_DEPTH_WRITE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_write)==3, "Check GL_STATE_DEPTH_WRITE offset"); } }
namespace { namespace check_SCENE_GRAPH_LIGHT_PROBE_COLLECTION { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, light_probe_collection)==272, "Check SCENE_GRAPH_LIGHT_PROBE_COLLECTION offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_PROBE_MODEL_ID { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, probe_model_id)==296, "Check LIGHT_PROBE_COLLECTION_PROBE_MODEL_ID offset"); } }
namespace { namespace check_MODEL_VBO_LOADED { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, vbo_loaded)==404, "Check MODEL_VBO_LOADED offset"); } }
namespace { namespace check_MODEL_VBO_VERTICES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_vertices)==408, "Check MODEL_VBO_VERTICES offset"); } }
namespace { namespace check_MODEL_VBO_FACES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_faces)==548, "Check MODEL_VBO_FACES offset"); } }
namespace { namespace check_MODEL_FACES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, faces)==200, "Check MODEL_FACES offset"); } }
namespace { namespace check_MAP_EDITOR_STATE { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, state_)==0, "Check MAP_EDITOR_STATE offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_ITEM_CONNECTIONS { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, item_connections)==1176, "Check MOVEMENT_OBJECT_ITEM_CONNECTIONS offset"); } }
namespace { namespace check_OBJECT_BOX_COLOR { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, box_color)==48, "Check OBJECT_BOX_COLOR offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_OCCLUSION_POSITION { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, occlusion_position)==12, "Check SOUND_GROUP_PLAY_INFO_OCCLUSION_POSITION offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_CREATED_BY_ID { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, created_by_id)==144, "Check SOUND_GROUP_PLAY_INFO_CREATED_BY_ID offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_ATTACHED_SOUNDS { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, attached_sounds)==832, "Check MOVEMENT_OBJECT_ATTACHED_SOUNDS offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_PATH { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, path)==48, "Check SOUND_PLAY_INFO_PATH offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_POSITION { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, position)==0, "Check SOUND_PLAY_INFO_POSITION offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_OCCLUSION_POSITION { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, occlusion_position)==12, "Check SOUND_PLAY_INFO_OCCLUSION_POSITION offset"); } }
namespace { namespace check_SOUND_PLAY_INFO_CREATED_BY_ID { using lc_type=SoundPlayInfo; static_assert(__builtin_offsetof(lc_type, created_by_id)==80, "Check SOUND_PLAY_INFO_CREATED_BY_ID offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CHARACTER_PATH { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, character_path)==856, "Check MOVEMENT_OBJECT_CHARACTER_PATH offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_VOICE_QUEUE { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, voice_queue)==808, "Check MOVEMENT_OBJECT_VOICE_QUEUE offset"); } }
namespace { namespace check_OBJECT_SP { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, sp)==360, "Check OBJECT_SP offset"); } }
namespace { namespace check_CONTACT_SLIDE_CALLBACK_SINGLE_SIDED { using lc_type=ContactSlideCallback; static_assert(__builtin_offsetof(lc_type, single_sided)==48, "Check CONTACT_SLIDE_CALLBACK_SINGLE_SIDED offset"); } }
namespace { namespace check_CONTACT_SLIDE_CALLBACK_COLLISION_INFO { using lc_type=ContactSlideCallback; static_assert(__builtin_offsetof(lc_type, collision_info)==24, "Check CONTACT_SLIDE_CALLBACK_COLLISION_INFO offset"); } }
namespace { namespace check_SLIDE_COLLISION_INFO_CONTACTS { using lc_type=SlideCollisionInfo; static_assert(__builtin_offsetof(lc_type, contacts)==0, "Check SLIDE_COLLISION_INFO_CONTACTS offset"); } }
namespace { namespace check_GRID_CELL_INFO_SOLID { using lc_type=GridCellInfo; static_assert(__builtin_offsetof(lc_type, solid)==0, "Check GRID_CELL_INFO_SOLID offset"); } }
namespace { namespace check_GRID_CELL_INFO_WALKABLE { using lc_type=GridCellInfo; static_assert(__builtin_offsetof(lc_type, walkable)==1, "Check GRID_CELL_INFO_WALKABLE offset"); } }
namespace { namespace check_GRID_CELL_INFO_BOUNDARY { using lc_type=GridCellInfo; static_assert(__builtin_offsetof(lc_type, boundary)==2, "Check GRID_CELL_INFO_BOUNDARY offset"); } }
namespace { namespace check_ONLINE_OWNED_SCRIPT_DEPTH { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, owned_script_depth)==6436, "Check ONLINE_OWNED_SCRIPT_DEPTH offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_MESSAGE_QUEUE { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, message_queue)==664, "Check MOVEMENT_OBJECT_MESSAGE_QUEUE offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_ANGLE_SCRIPT_READY { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, angle_script_ready)==656, "Check MOVEMENT_OBJECT_ANGLE_SCRIPT_READY offset"); } }
namespace { namespace check_VOICE_QUEUE_DELAY { using lc_type=VoiceQueue; static_assert(__builtin_offsetof(lc_type, delay)==32, "Check VOICE_QUEUE_DELAY offset"); } }
namespace { namespace check_VOICE_QUEUE_PATH { using lc_type=VoiceQueue; static_assert(__builtin_offsetof(lc_type, path)==0, "Check VOICE_QUEUE_PATH offset"); } }
namespace { namespace check_RIGGED_OBJECT_LIPSYNC_READER { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, lipsync_reader)==6304, "Check RIGGED_OBJECT_LIPSYNC_READER offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_SPECIFIC_PATH { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, specific_path)==80, "Check SOUND_GROUP_PLAY_INFO_SPECIFIC_PATH offset"); } }
namespace { namespace check_VOICE_QUEUE_PITCH { using lc_type=VoiceQueue; static_assert(__builtin_offsetof(lc_type, pitch)==36, "Check VOICE_QUEUE_PITCH offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_PITCH_SHIFT { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, pitch_shift)==36, "Check SOUND_GROUP_PLAY_INFO_PITCH_SHIFT offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_PRIORITY { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, priority)==149, "Check SOUND_GROUP_PLAY_INFO_PRIORITY offset"); } }
namespace { namespace check_RIGGED_OBJECT_ANIMATED { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, animated)==5896, "Check RIGGED_OBJECT_ANIMATED offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_UPDATE_SCRIPT_COUNTER { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, update_script_counter)==1200, "Check MOVEMENT_OBJECT_UPDATE_SCRIPT_COUNTER offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_UPDATE_SCRIPT_PERIOD { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, update_script_period)==1204, "Check MOVEMENT_OBJECT_UPDATE_SCRIPT_PERIOD offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_ANGELSCRIPT_UPDATE { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, angelscript_update)==2184, "Check MOVEMENT_OBJECT_ANGELSCRIPT_UPDATE offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<unsigned int, std::vector<unsigned int>>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<unsigned int, std::vector<unsigned int>>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_INCOMING_CUT_LINES { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, incoming_cut_lines)==1560, "Check MOVEMENT_OBJECT_INCOMING_CUT_LINES offset"); } }
namespace { namespace check_CUT_LINE_NORMAL { using lc_type=OnlineMessages::CutLine; static_assert(__builtin_offsetof(lc_type, normal)==60, "Check CUT_LINE_NORMAL offset"); } }
namespace { namespace check_CUT_LINE_POS { using lc_type=OnlineMessages::CutLine; static_assert(__builtin_offsetof(lc_type, pos)==48, "Check CUT_LINE_POS offset"); } }
namespace { namespace check_CUT_LINE_DIR { using lc_type=OnlineMessages::CutLine; static_assert(__builtin_offsetof(lc_type, dir)==72, "Check CUT_LINE_DIR offset"); } }
namespace { namespace check_CUT_LINE_TYPE { using lc_type=OnlineMessages::CutLine; static_assert(__builtin_offsetof(lc_type, type)==84, "Check CUT_LINE_TYPE offset"); } }
namespace { namespace check_CUT_LINE_DEPTH { using lc_type=OnlineMessages::CutLine; static_assert(__builtin_offsetof(lc_type, depth)==88, "Check CUT_LINE_DEPTH offset"); } }
namespace { namespace check_CUT_LINE_HIT_LIST { using lc_type=OnlineMessages::CutLine; static_assert(__builtin_offsetof(lc_type, hit_list)==96, "Check CUT_LINE_HIT_LIST offset"); } }
namespace { namespace check_CUT_LINE_POINTS { using lc_type=OnlineMessages::CutLine; static_assert(__builtin_offsetof(lc_type, points)==12, "Check CUT_LINE_POINTS offset"); } }
namespace { namespace check_RIGGED_OBJECT_BLOOD_SURFACE { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, blood_surface)==6568, "Check RIGGED_OBJECT_BLOOD_SURFACE offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_INCOMING_MATERIAL_SOUND_EVENTS { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, incoming_material_sound_events)==1536, "Check MOVEMENT_OBJECT_INCOMING_MATERIAL_SOUND_EVENTS offset"); } }
namespace { namespace check_MATERIAL_SOUND_EVENT_EVENT_NAME { using lc_type=OnlineMessages::MaterialSoundEvent; static_assert(__builtin_offsetof(lc_type, event_name)==16, "Check MATERIAL_SOUND_EVENT_EVENT_NAME offset"); } }
namespace { namespace check_MATERIAL_SOUND_EVENT_POS { using lc_type=OnlineMessages::MaterialSoundEvent; static_assert(__builtin_offsetof(lc_type, pos)==48, "Check MATERIAL_SOUND_EVENT_POS offset"); } }
namespace { namespace check_MATERIAL_SOUND_EVENT_GAIN { using lc_type=OnlineMessages::MaterialSoundEvent; static_assert(__builtin_offsetof(lc_type, gain)==60, "Check MATERIAL_SOUND_EVENT_GAIN offset"); } }
namespace { namespace check_BLOOD_SURFACE_SLEEP_TIME { using lc_type=BloodSurface; static_assert(__builtin_offsetof(lc_type, sleep_time)==12, "Check BLOOD_SURFACE_SLEEP_TIME offset"); } }
namespace { namespace check_RIGGED_OBJECT_FLOOR_HEIGHT { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, floor_height)==6752, "Check RIGGED_OBJECT_FLOOR_HEIGHT offset"); } }
namespace { namespace check_RIGGED_OBJECT_STATIC_CHAR { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, static_char)==852, "Check RIGGED_OBJECT_STATIC_CHAR offset"); } }
namespace { namespace check_RIGGED_OBJECT_ANIM_CLIENT { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, anim_client)==3104, "Check RIGGED_OBJECT_ANIM_CLIENT offset"); } }
namespace { namespace check_MAT4_ENTRIES { using lc_type=mat4; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check MAT4_ENTRIES offset"); } }
namespace { namespace check_SCENE_GRAPH_HOTSPOTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, hotspots_)==13432, "Check SCENE_GRAPH_HOTSPOTS offset"); } }
namespace { namespace check_OBJECT_OBJ_FILE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, obj_file)==144, "Check OBJECT_OBJ_FILE offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CONNECTION_FINALIZATION_REMAP { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, connection_finalization_remap)==1120, "Check MOVEMENT_OBJECT_CONNECTION_FINALIZATION_REMAP offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CHARACTER_SCRIPT_GETTER { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, character_script_getter)==968, "Check MOVEMENT_OBJECT_CHARACTER_SCRIPT_GETTER offset"); } }
namespace { namespace check_QUATERNION_ENTRIES { using lc_type=quaternion; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check QUATERNION_ENTRIES offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NET_PLAYING_REMOTE_EVENT { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, net_playing_remote_event)==2160, "Check MOVEMENT_OBJECT_NET_PLAYING_REMOTE_EVENT offset"); } }
namespace { namespace check_MATERIAL_EVENT_SOUNDGROUP { using lc_type=MaterialEvent; static_assert(__builtin_offsetof(lc_type, soundgroup)==8, "Check MATERIAL_EVENT_SOUNDGROUP offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_TOUCHED_SURFACE_REFS { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, touched_surface_refs)==1368, "Check MOVEMENT_OBJECT_TOUCHED_SURFACE_REFS offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_GAIN { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, gain)==24, "Check SOUND_GROUP_PLAY_INFO_GAIN offset"); } }
namespace { namespace check_MATERIAL_EVENT_MAX_DISTANCE { using lc_type=MaterialEvent; static_assert(__builtin_offsetof(lc_type, max_distance)==0, "Check MATERIAL_EVENT_MAX_DISTANCE offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_MAX_DISTANCE { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, max_distance)==196, "Check SOUND_GROUP_PLAY_INFO_MAX_DISTANCE offset"); } }
namespace { namespace check_MATERIAL_EVENT_ATTACHED { using lc_type=MaterialEvent; static_assert(__builtin_offsetof(lc_type, attached)==40, "Check MATERIAL_EVENT_ATTACHED offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CLOTHING_REFS { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, clothing_refs)==1416, "Check MOVEMENT_OBJECT_CLOTHING_REFS offset"); } }
namespace { namespace check_SKELETON_SIMPLE_IK_BONES { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, simple_ik_bones)==272, "Check SKELETON_SIMPLE_IK_BONES offset"); } }
namespace { namespace check_SIMPLE_IK_BONE_BONE_ID { using lc_type=SimpleIKBone; static_assert(__builtin_offsetof(lc_type, bone_id)==0, "Check SIMPLE_IK_BONE_BONE_ID offset"); } }
namespace { namespace check_MATERIAL_PARTICLE_PARTICLE_PATH { using lc_type=MaterialParticle; static_assert(__builtin_offsetof(lc_type, particle_path)==0, "Check MATERIAL_PARTICLE_PARTICLE_PATH offset"); } }
namespace { namespace check_SCENE_GRAPH_PARTICLE_SYSTEM { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, particle_system)==256, "Check SCENE_GRAPH_PARTICLE_SYSTEM offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_PALETTE { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, palette)==1064, "Check MOVEMENT_OBJECT_PALETTE offset"); } }
namespace { namespace check_RIGGED_OBJECT_CHAR_ID { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, char_id)==6504, "Check RIGGED_OBJECT_CHAR_ID offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_PROFILE_OUTFIT { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, profile_outfit)==2072, "Check MOVEMENT_OBJECT_PROFILE_OUTFIT offset"); } }
namespace { namespace check_LABELED_COLOR_LABEL { using lc_type=LabeledColor; static_assert(__builtin_offsetof(lc_type, label)==0, "Check LABELED_COLOR_LABEL offset"); } }
namespace { namespace check_LABELED_COLOR_COLOR { using lc_type=LabeledColor; static_assert(__builtin_offsetof(lc_type, color)==32, "Check LABELED_COLOR_COLOR offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CURRENT_CONTROL_SCRIPT_PATH { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, current_control_script_path)==2216, "Check MOVEMENT_OBJECT_CURRENT_CONTROL_SCRIPT_PATH offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_TEAMS_SOURCE { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, teams_source_)==2536, "Check MOVEMENT_OBJECT_TEAMS_SOURCE offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_TEAMS { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, teams_)==2568, "Check MOVEMENT_OBJECT_TEAMS offset"); } }
namespace { namespace check_RIGGED_OBJECT_ANIMATION_FRAME_BONE_MATRICES { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, animation_frame_bone_matrices)==5904, "Check RIGGED_OBJECT_ANIMATION_FRAME_BONE_MATRICES offset"); } }
namespace { namespace check_BONE_TRANSFORM_ROTATION { using lc_type=BoneTransform; static_assert(__builtin_offsetof(lc_type, rotation)==0, "Check BONE_TRANSFORM_ROTATION offset"); } }
namespace { namespace check_SKELETON_POINTS { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, points)==160, "Check SKELETON_POINTS offset"); } }
namespace { namespace check_SKELETON_BONES { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, bones)==184, "Check SKELETON_BONES offset"); } }
namespace { namespace check_BONE_POINTS { using lc_type=Bone; static_assert(__builtin_offsetof(lc_type, points)==0, "Check BONE_POINTS offset"); } }
namespace { namespace check_TIMER_TIMESTEP { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, timestep)==8, "Check TIMER_TIMESTEP offset"); } }
namespace { namespace check_AS_CONTEXT_MODULE { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, module)==4488, "Check AS_CONTEXT_MODULE offset"); } }
namespace { namespace check_RIGGED_OBJECT_DISPLAY_BONE_MATRICES { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, display_bone_matrices)==2392, "Check RIGGED_OBJECT_DISPLAY_BONE_MATRICES offset"); } }
namespace { namespace check_BONE_TRANSFORM_ORIGIN { using lc_type=BoneTransform; static_assert(__builtin_offsetof(lc_type, origin)==16, "Check BONE_TRANSFORM_ORIGIN offset"); } }
namespace { namespace check_LICH_MASS_SEGMENT_BASE { using lc_type=LichMassSegment; static_assert(__builtin_offsetof(lc_type, base)==0, "Check LICH_MASS_SEGMENT_BASE offset"); } }
namespace { namespace check_LICH_MASS_SEGMENT_TIP { using lc_type=LichMassSegment; static_assert(__builtin_offsetof(lc_type, tip)==28, "Check LICH_MASS_SEGMENT_TIP offset"); } }
namespace { namespace check_LICH_MASS_SEGMENT_BASE_POINT { using lc_type=LichMassSegment; static_assert(__builtin_offsetof(lc_type, base_point)==56, "Check LICH_MASS_SEGMENT_BASE_POINT offset"); } }
namespace { namespace check_LICH_MASS_SEGMENT_TIP_POINT { using lc_type=LichMassSegment; static_assert(__builtin_offsetof(lc_type, tip_point)==68, "Check LICH_MASS_SEGMENT_TIP_POINT offset"); } }
namespace { namespace check_LICH_MASS_SEGMENT_MASS { using lc_type=LichMassSegment; static_assert(__builtin_offsetof(lc_type, mass)==80, "Check LICH_MASS_SEGMENT_MASS offset"); } }
namespace { namespace check_SPHERE_COLLISION_ADJUSTED_POSITION { using lc_type=SphereCollision; static_assert(__builtin_offsetof(lc_type, adjusted_position)==16, "Check SPHERE_COLLISION_ADJUSTED_POSITION offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_AS_COLLISIONS { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, as_collisions)==1344, "Check MOVEMENT_OBJECT_AS_COLLISIONS offset"); } }
namespace { namespace check_LICH_HIP_INPUT_HIP { using lc_type=LichHipInput; static_assert(__builtin_offsetof(lc_type, hip)==0, "Check LICH_HIP_INPUT_HIP offset"); } }
namespace { namespace check_LICH_HIP_INPUT_FEET { using lc_type=LichHipInput; static_assert(__builtin_offsetof(lc_type, feet)==28, "Check LICH_HIP_INPUT_FEET offset"); } }
namespace { namespace check_LICH_HIP_INPUT_FOOT_POINTS { using lc_type=LichHipInput; static_assert(__builtin_offsetof(lc_type, foot_points)==108, "Check LICH_HIP_INPUT_FOOT_POINTS offset"); } }
namespace { namespace check_LICH_HIP_INPUT_HIP_POINTS { using lc_type=LichHipInput; static_assert(__builtin_offsetof(lc_type, hip_points)==84, "Check LICH_HIP_INPUT_HIP_POINTS offset"); } }
namespace { namespace check_LICH_HIP_INPUT_LENGTHS { using lc_type=LichHipInput; static_assert(__builtin_offsetof(lc_type, lengths)==156, "Check LICH_HIP_INPUT_LENGTHS offset"); } }
namespace { namespace check_SKELETON_PARENTS { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, parents)==88, "Check SKELETON_PARENTS offset"); } }
namespace { namespace check_LICH_HIP_INPUT_ROOT { using lc_type=LichHipInput; static_assert(__builtin_offsetof(lc_type, root)==132, "Check LICH_HIP_INPUT_ROOT offset"); } }
namespace { namespace check_LICH_HIP_INPUT_VELOCITY { using lc_type=LichHipInput; static_assert(__builtin_offsetof(lc_type, velocity)==144, "Check LICH_HIP_INPUT_VELOCITY offset"); } }
namespace { namespace check_LICH_HIP_INPUT_OLD_OFFSET { using lc_type=LichHipInput; static_assert(__builtin_offsetof(lc_type, old_offset)==164, "Check LICH_HIP_INPUT_OLD_OFFSET offset"); } }
namespace { namespace check_C_SCRIPT_ARRAY_WRAPPER_C_SCRIPT_ARRAY { using lc_type=CScriptArrayWrapper<int>; static_assert(__builtin_offsetof(lc_type, c_script_array_)==0, "Check C_SCRIPT_ARRAY_WRAPPER_C_SCRIPT_ARRAY offset"); } }
namespace { namespace check_C_SCRIPT_ARRAY_WRAPPER_C_SCRIPT_ARRAY_2 { using lc_type=CScriptArrayWrapper<BoneTransform>; static_assert(__builtin_offsetof(lc_type, c_script_array_)==0, "Check C_SCRIPT_ARRAY_WRAPPER_C_SCRIPT_ARRAY_2 offset"); } }
namespace { namespace check_C_SCRIPT_ARRAY_WRAPPER_C_SCRIPT_ARRAY_3 { using lc_type=CScriptArrayWrapper<vec3>; static_assert(__builtin_offsetof(lc_type, c_script_array_)==0, "Check C_SCRIPT_ARRAY_WRAPPER_C_SCRIPT_ARRAY_3 offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<std::string, SimpleIKBone>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_C_SCRIPT_ARRAY_WRAPPER_C_SCRIPT_ARRAY_4 { using lc_type=CScriptArrayWrapper<asIScriptObject *>; static_assert(__builtin_offsetof(lc_type, c_script_array_)==0, "Check C_SCRIPT_ARRAY_WRAPPER_C_SCRIPT_ARRAY_4 offset"); } }
namespace { namespace check_OBJECT_UPDATE_LIST_ENTRY { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, update_list_entry)==232, "Check OBJECT_UPDATE_LIST_ENTRY offset"); } }
namespace { namespace check_SCENE_GRAPH_ABSTRACT_BULLET_WORLD { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, abstract_bullet_world_)==33408, "Check SCENE_GRAPH_ABSTRACT_BULLET_WORLD offset"); } }
namespace { namespace check_ONLINE_HOTSPOT_EVENT_DEPTH { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, hotspot_event_depth)==2152, "Check ONLINE_HOTSPOT_EVENT_DEPTH offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NET_REVIVE_GRACE_MS { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, net_revive_grace_ms)==2112, "Check MOVEMENT_OBJECT_NET_REVIVE_GRACE_MS offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_ALWAYS_IGNORE { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, always_ignore)==0, "Check SDL_ASSERT_DATA_ALWAYS_IGNORE offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_TRIGGER_COUNT { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, trigger_count)==4, "Check SDL_ASSERT_DATA_TRIGGER_COUNT offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_CONDITION { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, condition)==8, "Check SDL_ASSERT_DATA_CONDITION offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_FILENAME { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, filename)==16, "Check SDL_ASSERT_DATA_FILENAME offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_LINENUM { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, linenum)==24, "Check SDL_ASSERT_DATA_LINENUM offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_FUNCTION { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, function)==32, "Check SDL_ASSERT_DATA_FUNCTION offset"); } }
namespace { namespace check_SDL_ASSERT_DATA_NEXT { using lc_type=SDL_AssertData; static_assert(__builtin_offsetof(lc_type, next)==40, "Check SDL_ASSERT_DATA_NEXT offset"); } }
namespace { namespace check_AS_DATA_SCENEGRAPH { using lc_type=ASData; static_assert(__builtin_offsetof(lc_type, scenegraph)==0, "Check AS_DATA_SCENEGRAPH offset"); } }
namespace { namespace check_MAP_EDITOR_GUI { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, gui)==8, "Check MAP_EDITOR_GUI offset"); } }
namespace { namespace check_AS_DATA_GUI { using lc_type=ASData; static_assert(__builtin_offsetof(lc_type, gui)==8, "Check AS_DATA_GUI offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_REACTION_SCRIPT_GETTER { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, reaction_script_getter)==888, "Check MOVEMENT_OBJECT_REACTION_SCRIPT_GETTER offset"); } }
namespace { namespace check_BULLET_OBJECT_OWNER_OBJECT { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, owner_object)==208, "Check BULLET_OBJECT_OWNER_OBJECT offset"); } }
namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }
namespace { namespace check_COLLIDE_INFO_TRUE_IMPACT { using lc_type=CollideInfo; static_assert(__builtin_offsetof(lc_type, true_impact)==12, "Check COLLIDE_INFO_TRUE_IMPACT offset"); } }
namespace { namespace check_OBJECT_PARENT { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, parent)==240, "Check OBJECT_PARENT offset"); } }
namespace { namespace check_RIGGED_OBJECT_STUCK_ITEMS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, stuck_items)==2536, "Check RIGGED_OBJECT_STUCK_ITEMS offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_ITEM_CONNECTION_VEC { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, item_connection_vec)==1096, "Check MOVEMENT_OBJECT_ITEM_CONNECTION_VEC offset"); } }
namespace { namespace check_ATTACHED_ENV_OBJECT_LEGACY_OBJ_ID { using lc_type=AttachedEnvObject; static_assert(__builtin_offsetof(lc_type, legacy_obj_id)==16, "Check ATTACHED_ENV_OBJECT_LEGACY_OBJ_ID offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_OBJECT_NPC_SCRIPT_PATH { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, object_npc_script_path)==1232, "Check MOVEMENT_OBJECT_OBJECT_NPC_SCRIPT_PATH offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_OBJECT_PC_SCRIPT_PATH { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, object_pc_script_path)==1264, "Check MOVEMENT_OBJECT_OBJECT_PC_SCRIPT_PATH offset"); } }
namespace { namespace check_ITEM_CONNECTION_DATA_ID { using lc_type=ItemConnectionData; static_assert(__builtin_offsetof(lc_type, id)==0, "Check ITEM_CONNECTION_DATA_ID offset"); } }
namespace { namespace check_ITEM_CONNECTION_DATA_ATTACHMENT_TYPE { using lc_type=ItemConnectionData; static_assert(__builtin_offsetof(lc_type, attachment_type)==4, "Check ITEM_CONNECTION_DATA_ATTACHMENT_TYPE offset"); } }
namespace { namespace check_ITEM_CONNECTION_DATA_MIRRORED { using lc_type=ItemConnectionData; static_assert(__builtin_offsetof(lc_type, mirrored)==40, "Check ITEM_CONNECTION_DATA_MIRRORED offset"); } }
namespace { namespace check_ITEM_CONNECTION_DATA_ATTACHMENT_STR { using lc_type=ItemConnectionData; static_assert(__builtin_offsetof(lc_type, attachment_str)==8, "Check ITEM_CONNECTION_DATA_ATTACHMENT_STR offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_CHILDREN { using lc_type=EntityDescription; static_assert(__builtin_offsetof(lc_type, children)==0, "Check ENTITY_DESCRIPTION_CHILDREN offset"); } }
namespace { namespace check_OBJECT_TRANSFORM { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, transform_)==416, "Check OBJECT_TRANSFORM offset"); } }
namespace { namespace check_RIGGED_OBJECT_AS_CONTEXT { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, as_context)==6224, "Check RIGGED_OBJECT_AS_CONTEXT offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_ATTACK_HISTORY { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, attack_history)==2288, "Check MOVEMENT_OBJECT_ATTACK_HISTORY offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELDS { using lc_type=EntityDescription; static_assert(__builtin_offsetof(lc_type, fields)==24, "Check ENTITY_DESCRIPTION_FIELDS offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_TYPE { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, type)==0, "Check ENTITY_DESCRIPTION_FIELD_TYPE offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_ACTOR_FILE_REF { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, actor_file_ref)==1352, "Check MOVEMENT_OBJECT_ACTOR_FILE_REF offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_ACTOR_SCRIPT_PATH { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, actor_script_path)==2248, "Check MOVEMENT_OBJECT_ACTOR_SCRIPT_PATH offset"); } }
namespace { namespace check_ACTOR_FILE_SCRIPT { using lc_type=ActorFile; static_assert(__builtin_offsetof(lc_type, script)==56, "Check ACTOR_FILE_SCRIPT offset"); } }
namespace { namespace check_ACTOR_FILE_CHARACTER { using lc_type=ActorFile; static_assert(__builtin_offsetof(lc_type, character)==88, "Check ACTOR_FILE_CHARACTER offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_DATA { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, data)==8, "Check ENTITY_DESCRIPTION_FIELD_DATA offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_OBJ { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, obj)==8, "Check ITEM_OBJECT_SCRIPT_READER_OBJ offset"); } }
namespace { namespace check_ATTACK_HEIGHT { using lc_type=Attack; static_assert(__builtin_offsetof(lc_type, height)==248, "Check ATTACK_HEIGHT offset"); } }
namespace { namespace check_ATTACK_DIRECTION { using lc_type=Attack; static_assert(__builtin_offsetof(lc_type, direction)==252, "Check ATTACK_DIRECTION offset"); } }
static_assert(
    sizeof(VoiceQueue)==40 &&
    __builtin_offsetof(VoiceQueue,path)==0 &&
    std::is_same<decltype(VoiceQueue::path),std::string>::value, "Check VoiceQueue destruction");
static_assert(sizeof(RiggedObject)==7216 && alignof(RiggedObject)<=alignof(long double), "Check RiggedObject allocation");
static_assert(
    sizeof(CSLIterator)==40 &&
    __builtin_offsetof(CSLIterator,str_)==0 &&
    std::is_same<decltype(CSLIterator::str_),std::string>::value, "Check CSLIterator destruction");
static_assert(sizeof(mat3)==36, "Check mat3 destruction");
static_assert(sizeof(active_context_stack) == 80, "Global layout of active_context_stack");
static_assert(
    sizeof(ItemConnectionData)==48 &&
    __builtin_offsetof(ItemConnectionData,attachment_str)==8 &&
    std::is_same<decltype(ItemConnectionData::attachment_str),std::string>::value, "Check ItemConnectionData destruction");
static_assert(
    sizeof(ItemConnectionData)==48 &&
    __builtin_offsetof(ItemConnectionData,attachment_str)==8 &&
    sizeof(decltype(ItemConnectionData::attachment_str))==32, "Check item_connection_data defaults");

// Checkpoint equipment readers. Recheck offsets when changing the host ABI.
static_assert(__builtin_offsetof(ItemObjectScriptReader, velocity) == 24);
static_assert(__builtin_offsetof(ItemObjectScriptReader, just_created) == 88);
static_assert(__builtin_offsetof(AttachedItem, bone_id) == 152);
static_assert(__builtin_offsetof(AttachedItem, rel_mat) == 156);

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<MovementObject::OcclusionQuery>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::vector<AttachedEnvObject>) == 24, "container ABI");
static_assert(sizeof(std::vector<ItemConnection>) == 24, "container ABI");
static_assert(sizeof(std::vector<ItemConnectionData>) == 24, "container ABI");
static_assert(sizeof(std::vector<LabeledColor>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(EntityDescription) == 48, "Element size for EntityDescription");
static_assert(sizeof(LabeledColor)==48, "Rust element width");
static_assert(sizeof(MovementObject::OcclusionQuery)==12, "Rust element width");
static_assert(sizeof(MovementObject::OcclusionState)==8, "Rust element width");
static_assert(sizeof(Object *) == 8, "Element size for Object *");
static_assert(sizeof(mat4) == 64, "Element size for mat4");
static_assert(sizeof(std::pair<unsigned int, std::vector<unsigned int>>)==32, "Rust element width");
static_assert(sizeof(unsigned long) == 8, "Element size for unsigned long");

#include "tree_node.h"


static_assert(sizeof(ASContext *)==8, "Rust element width");
static_assert(sizeof(std::unique_ptr<ASCollisions>)==1*sizeof(void*),"deleter layout");
static_assert(sizeof(std::unique_ptr<ASContext>)==1*sizeof(void*),"deleter layout");
static_assert(sizeof(std::unique_ptr<RiggedObject>)==1*sizeof(void*),"deleter layout");

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(world, item_object_reset, ItemObject, &ItemObject::Reset, LichField::none);
LICH_SLOT(world, rigged_object_get_shader_names, RiggedObject, &RiggedObject::GetShaderNames, LichField::none, LichField::address);
LICH_SLOT(world, rigged_object_initialize, RiggedObject, &RiggedObject::Initialize, LichField::flag);
LICH_SLOT(world, rigged_object_pre_draw_camera, RiggedObject, &RiggedObject::PreDrawCamera, LichField::none, LichField::scalar);
LICH_SLOT(world, rigged_object_pre_draw_frame, RiggedObject, &RiggedObject::PreDrawFrame, LichField::none, LichField::scalar);

static_assert(sizeof(BoneTransform) == 28 && offsetof(BoneTransform, origin) == 16, "Rust bone transform");

static_assert(__builtin_offsetof(AttackScriptGetter, mirror_) == 16 && sizeof(((AttackScriptGetter*)nullptr)->mirror_) == 1, "Check ATTACK_SCRIPT_GETTER_MIRROR view");

static_assert(sizeof(vec4) == 16 && sizeof(quaternion) == 16, "Rust construction layout");
static_assert(ITEM_ASSET == 16, "Item asset type");
static_assert(__builtin_offsetof(AttackScriptGetter, attack_ref_)==0, "Borrowed attack asset");

static_assert(sizeof(mat4) == 64 && alignof(mat4)<=alignof(float), "Animation root");

static_assert(sizeof(AttachedEnvObject)==312 && __builtin_offsetof(AttachedEnvObject,bone_connects)==20 && sizeof(BoneConnect)==72 && __builtin_offsetof(BoneConnect,rel_mat)==8);

static_assert(sizeof(ItemConnection)==32 && offsetof(ItemConnection,attachment_ref)==8);

static_assert(sizeof(MovementObject) == 2592 && _movement_object == 21, "Rust MovementObject");

static_assert(sizeof(MovementObject::OcclusionState)==8 &&
                   sizeof(MovementObject::OcclusionQuery)==12 &&
                   sizeof(ReactionScriptGetter)==80 &&
                   sizeof(CharacterScriptGetter)==88 &&
                   __builtin_offsetof(ReactionScriptGetter,path)==24 &&
                   __builtin_offsetof(ReactionScriptGetter,items)==56 &&
                   __builtin_offsetof(CharacterScriptGetter,items)==16 &&
                   __builtin_offsetof(CharacterScriptGetter,char_anim_overrides_)==40 &&
                   __builtin_offsetof(MovementObject,mp_time)==648, "actor storage");
