// ABI storage, native library calls and class dispatch for Objects/riggedobject.
// Game logic lives in ../src/objects/riggedobject.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: riggedobject.cpp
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
#include "riggedobject.h"

#include <map>

#include <Graphics/vboringcontainer.h>
#include <Graphics/graphics.h>
#include <Graphics/temporal.h>
#include <Graphics/particles.h>
#include <Graphics/camera.h>
#include <Graphics/shaders.h>
#include <Graphics/textures.h>
#include <Graphics/models.h>
#include <Graphics/particles.h>
#include <Graphics/sky.h>
#include <Graphics/palette.h>
#include <Graphics/pxdebugdraw.h>
#include <Graphics/simplify.hpp>

#include <Internal/timer.h>
#include <Internal/datemodified.h>
#include <Internal/collisiondetection.h>

#include <Objects/group.h>
#include <Objects/attachment_pose.h>
#include <Objects/movementobject.h>
#include <Objects/itemobject.h>
#include <Objects/envobject.h>
#include <Objects/decalobject.h>
#include <Objects/lightvolume.h>

#include <XML/xml_helper.h>
#include <XML/level_loader.h>

#include <Scripting/angelscript/ascontext.h>
#include <Scripting/angelscript/add_on/scriptarray/scriptarray.h>

#include <Physics/bulletobject.h>
#include <Physics/bulletworld.h>
#include <Physics/physics.h>

#include <Asset/Asset/skeletonasset.h>
#include <Asset/Asset/fzx_file.h>
#include <Asset/Asset/material.h>
#include <Asset/Asset/attacks.h>

#include <GUI/gui.h>
#include <GUI/IMUI/imui.h>

#include <Internal/varstring.h>
#include <Internal/checksum.h>
#include <Internal/memwrite.h>
#include <Internal/filesystem.h>
#include <Internal/profiler.h>
#include <Internal/common.h>
#include <Internal/filesystem.h>

#include <Math/vec2math.h>
#include <Math/vec3math.h>
#include <Math/vec4math.h>

#include <Timing/timingevent.h>
#include <Timing/intel_gl_perf.h>

#include <Main/engine.h>
#include <Main/scenegraph.h>

#include <Online/online.h>
#include <Online/pvp_rules.h>
#include <Online/online_datastructures.h>

#include <Compat/fileio.h>
#include <Logging/logdata.h>
#include <Utility/assert.h>
#include <Threading/thread_sanity.h>
#include <Sound/sound.h>
#include <Editors/map_editor.h>
#include <Memory/allocation.h>

#include <tinyxml.h>

#include <forward_list>
#include <cmath>
#include <sstream>
#include <cmath>

#ifdef PLATFORM_LINUX
#include <malloc.h>
#endif
const bool _draw_char_collision_world = false;

extern AnimationConfig animation_config;
extern bool g_simple_shadows;
extern bool g_level_shadows;
extern char* global_shader_suffix;
extern bool g_no_decals;
extern bool g_no_reflection_capture;
extern bool g_character_decals_enabled;

extern bool g_debug_runtime_disable_morph_target_pre_draw_camera;
extern bool g_debug_runtime_disable_rigged_object_draw;
extern bool g_debug_runtime_disable_rigged_object_pre_draw_camera;
extern bool g_debug_runtime_disable_rigged_object_pre_draw_frame;

const int kMaxBones = 200;

//-----------------------------------------------------------------------------
// Functions
//-----------------------------------------------------------------------------


// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
namespace {
static_assert(offsetof(BoneConnect, rel_mat)==8);
static_assert(kMaxBoneConnects == 4 && sizeof(BoneConnect) == 72 && sizeof(vec4) == 16,
              "Check display attachment layout");
static_assert(sizeof(vec2) == 8 && sizeof(vec3) == 12, "Review morph vertex layout");
} // namespace

extern "C" bool lich_fixed_simulation();

// RiggedObject pose scheduling and ragdoll handoff.
// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
namespace {
static_assert(RiggedObject::kPoseNone == 0 && RiggedObject::kPoseAnimated == 1 &&
              RiggedObject::kPoseRagdoll == 2);
} // namespace



extern Timer game_timer;

static_assert(sizeof(NetworkBone) == 64 && offsetof(NetworkBone, rotation0) == 28 &&
              sizeof(CharSnapshot::BoneLink) == 28, "Check network_rig.rs layouts");

// Find the closest points between line segments ab and cd
// Based on the theory described at: http://stackoverflow.com/questions/627563/calculating-the-shortest-distance-between-two-lines-line-segments-in-3d/702174#702174
void ClosestPointsBetweenTwoLineSegments(const vec3& a, const vec3& b, const vec3& c, const vec3& d, vec3* ab_closest, vec3* cd_closest);

const int kOcclusionRadius = 2;

// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
int GetAttachmentBone(const Skeleton& rig, const std::string& label, int depth);
int GetIKAttachBone(const Skeleton& rig, const std::string& name);

void UpdateAttachedItemRagdoll(AttachedItem& stuck_item, const Skeleton& skeleton, const std::map<int, mat4>& weapon_offset);

// (Overgrowth Online, perf B5: may run on a worker; the twist bones' bodies are this
// character's own, positioned from its other bones)

// (Overgrowth Online, perf B5: may run on a worker. It writes only this object's own fields;
// the animation assets it reads are const)

namespace {
struct BoneInfo {
    int id;
    float weight;
};
}  // namespace

// Overgrowth Online (GL 4.6 stage 2.4): the character vertex format, one binding
// per attribute (each in its own buffer)
enum {
    kRAVertex,
    kRATangent,
    kRABitangent,
    kRANormal,
    kRATexCoord,
    kRABoneIds,
    kRABoneWeights,
    kRAMorphOffsets,
    kRAMatA,
    kRAMatB,
    kRAMatC,
    kRAMorphTexOffset,
    kRAFurTexCoord,
    kRAVel,
    kRACount
};

const float _item_blend_fade_speed = 5.0f;

void UpdateAttachedItem(AttachedItem& attached_item, const Skeleton& skeleton, float char_scale, const std::map<int, mat4> weapon_offset, const WeapAnimInfoMap& weap_anim_info_map, const std::map<int, mat4>& weapon_offset_retarget);

void UpdateStuckItem(AttachedItem& stuck_item, const Skeleton& skeleton, bool animated);


enum LogReadStage { _deleted_faces,
                    _first_vert,
                    _second_vert,
                    _offset_x,
                    _offset_y,
                    _offset_z,
                    _modified_faces };

static const int simp_cache_vers = 11;

// Overgrowth Online: an item another machine stuck in this character, on the
// same bone at the same place on it (this machine shows the body elsewhere)

extern std::stack<ASContext*> active_context_stack;

void DrawAvailableAttachmentSlot(const ItemRef& item_ref, AttachmentType type, const Skeleton& skeleton, bool mirrored, std::list<AttachmentSlot>* list);

void DrawAvailableAttachment(const AttachmentRef attachment_ref, const Skeleton& skeleton, bool mirrored, AttachmentSlotList* list);

void DrawAvailableAttachmentSlots(const ItemRef& item_ref, AttachmentType type, const Skeleton& skeleton, AttachmentSlotList* list);

namespace { namespace check_GL_STATE_DEPTH_TEST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_test)==0, "Check GL_STATE_DEPTH_TEST offset"); } }
namespace { namespace check_GL_STATE_CULL_FACE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, cull_face)==1, "Check GL_STATE_CULL_FACE offset"); } }
namespace { namespace check_GL_STATE_DEPTH_WRITE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_write)==3, "Check GL_STATE_DEPTH_WRITE offset"); } }
namespace { namespace check_GL_STATE_BLEND { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend)==2, "Check GL_STATE_BLEND offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_JUST_CREATED { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, just_created)==88, "Check ITEM_OBJECT_SCRIPT_READER_JUST_CREATED offset"); } }
namespace { namespace check_RIGGED_OBJECT_SKELETON { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, skeleton_)==2744, "Check RIGGED_OBJECT_SKELETON offset"); } }
namespace { namespace check_SKELETON_PHYSICS_BONES { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, physics_bones)==112, "Check SKELETON_PHYSICS_BONES offset"); } }
namespace { namespace check_SKELETON_PHYSICS_JOINTS { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, physics_joints)==136, "Check SKELETON_PHYSICS_JOINTS offset"); } }
namespace { namespace check_RIGGED_OBJECT_ANIMATION_FRAME_BONE_MATRICES { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, animation_frame_bone_matrices)==5904, "Check RIGGED_OBJECT_ANIMATION_FRAME_BONE_MATRICES offset"); } }
namespace { namespace check_RIGGED_OBJECT_POSE_OUTPUT { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, pose_output_)==6776, "Check RIGGED_OBJECT_POSE_OUTPUT offset"); } }
namespace { namespace check_ANIM_OUTPUT_PHYSICS_WEIGHTS { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, physics_weights)==144, "Check ANIM_OUTPUT_PHYSICS_WEIGHTS offset"); } }
namespace { namespace check_PHYSICS_BONE_BULLET_OBJECT { using lc_type=PhysicsBone; static_assert(__builtin_offsetof(lc_type, bullet_object)==8, "Check PHYSICS_BONE_BULLET_OBJECT offset"); } }
namespace { namespace check_PHYSICS_JOINT_BT_BONE { using lc_type=PhysicsJoint; static_assert(__builtin_offsetof(lc_type, bt_bone)==32, "Check PHYSICS_JOINT_BT_BONE offset"); } }
namespace { namespace check_SKELETON_FIXED_OBJ { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, fixed_obj)==304, "Check SKELETON_FIXED_OBJ offset"); } }
namespace { namespace check_VEC3_ENTRIES { using lc_type=vec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3_ENTRIES offset"); } }
namespace { namespace check_PHYSICS_BONE_INITIAL_ROTATION { using lc_type=PhysicsBone; static_assert(__builtin_offsetof(lc_type, initial_rotation)==40, "Check PHYSICS_BONE_INITIAL_ROTATION offset"); } }
namespace { namespace check_MAT4_ENTRIES { using lc_type=mat4; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check MAT4_ENTRIES offset"); } }
namespace { namespace check_QUATERNION_ENTRIES { using lc_type=quaternion; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check QUATERNION_ENTRIES offset"); } }
namespace { namespace check_BONE_TRANSFORM_ORIGIN { using lc_type=BoneTransform; static_assert(__builtin_offsetof(lc_type, origin)==16, "Check BONE_TRANSFORM_ORIGIN offset"); } }
namespace { namespace check_SKELETON_BONES { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, bones)==184, "Check SKELETON_BONES offset"); } }
namespace { namespace check_BONE_MASS { using lc_type=Bone; static_assert(__builtin_offsetof(lc_type, mass)==8, "Check BONE_MASS offset"); } }
namespace { namespace check_BULLET_OBJECT_OLD_TRANSFORM { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, old_transform)==64, "Check BULLET_OBJECT_OLD_TRANSFORM offset"); } }
namespace { namespace check_RIGGED_OBJECT_STUCK_ITEMS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, stuck_items)==2536, "Check RIGGED_OBJECT_STUCK_ITEMS offset"); } }
namespace { namespace check_ATTACHED_ITEMS_ITEMS { using lc_type=AttachedItems; static_assert(__builtin_offsetof(lc_type, items)==0, "Check ATTACHED_ITEMS_ITEMS offset"); } }
namespace { namespace check_ATTACHED_ITEM_ITEM { using lc_type=AttachedItem; static_assert(__builtin_offsetof(lc_type, item)==8, "Check ATTACHED_ITEM_ITEM offset"); } }
namespace { namespace check_ATTACHED_ITEM_BONE_ID { using lc_type=AttachedItem; static_assert(__builtin_offsetof(lc_type, bone_id)==152, "Check ATTACHED_ITEM_BONE_ID offset"); } }
namespace { namespace check_RIGGED_OBJECT_ANIM_CLIENT { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, anim_client)==3104, "Check RIGGED_OBJECT_ANIM_CLIENT offset"); } }
namespace { namespace check_RIGGED_OBJECT_ANIMATED { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, animated)==5896, "Check RIGGED_OBJECT_ANIMATED offset"); } }
namespace { namespace check_RIGGED_OBJECT_FIRST_RAGDOLL_FRAME { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, first_ragdoll_frame)==2736, "Check RIGGED_OBJECT_FIRST_RAGDOLL_FRAME offset"); } }
namespace { namespace check_RIGGED_OBJECT_TIME_UNTIL_NEXT_ANIM_UPDATE { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, time_until_next_anim_update)==6200, "Check RIGGED_OBJECT_TIME_UNTIL_NEXT_ANIM_UPDATE offset"); } }
namespace { namespace check_RIGGED_OBJECT_CURR_ANIM_UPDATE_TIME { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, curr_anim_update_time)==6204, "Check RIGGED_OBJECT_CURR_ANIM_UPDATE_TIME offset"); } }
namespace { namespace check_RIGGED_OBJECT_PREV_ANIM_UPDATE_TIME { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, prev_anim_update_time)==6208, "Check RIGGED_OBJECT_PREV_ANIM_UPDATE_TIME offset"); } }
namespace { namespace check_RIGGED_OBJECT_MAX_TIME_UNTIL_NEXT_ANIM_UPDATE { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, max_time_until_next_anim_update)==6196, "Check RIGGED_OBJECT_MAX_TIME_UNTIL_NEXT_ANIM_UPDATE offset"); } }
namespace { namespace check_ANIM_OUTPUT_MATRICES { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, matrices)==120, "Check ANIM_OUTPUT_MATRICES offset"); } }
namespace { namespace check_RIGGED_OBJECT_TOTAL_CENTER_OFFSET { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, total_center_offset)==6056, "Check RIGGED_OBJECT_TOTAL_CENTER_OFFSET offset"); } }
namespace { namespace check_RIGGED_OBJECT_TOTAL_ROTATION { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, total_rotation)==6068, "Check RIGGED_OBJECT_TOTAL_ROTATION offset"); } }
namespace { namespace check_ANIM_OUTPUT_DELTA_OFFSET { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, delta_offset)==360, "Check ANIM_OUTPUT_DELTA_OFFSET offset"); } }
namespace { namespace check_ANIM_OUTPUT_DELTA_ROTATION { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, delta_rotation)==372, "Check ANIM_OUTPUT_DELTA_ROTATION offset"); } }
namespace { namespace check_RIGGED_OBJECT_MORPH_TARGETS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, morph_targets)==6096, "Check RIGGED_OBJECT_MORPH_TARGETS offset"); } }
namespace { namespace check_MORPH_TARGET_NAME { using lc_type=MorphTarget; static_assert(__builtin_offsetof(lc_type, name)==0, "Check MORPH_TARGET_NAME offset"); } }
namespace { namespace check_ANIM_OUTPUT_SHAPE_KEYS { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, shape_keys)==192, "Check ANIM_OUTPUT_SHAPE_KEYS offset"); } }
namespace { namespace check_SHAPE_KEY_BLEND_LABEL { using lc_type=ShapeKeyBlend; static_assert(__builtin_offsetof(lc_type, label)==8, "Check SHAPE_KEY_BLEND_LABEL offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, MorphTarget *>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_MORPH_TARGET_ANIM_WEIGHT { using lc_type=MorphTarget; static_assert(__builtin_offsetof(lc_type, anim_weight)==56, "Check MORPH_TARGET_ANIM_WEIGHT offset"); } }
namespace { namespace check_SHAPE_KEY_BLEND_WEIGHT { using lc_type=ShapeKeyBlend; static_assert(__builtin_offsetof(lc_type, weight)==0, "Check SHAPE_KEY_BLEND_WEIGHT offset"); } }
namespace { namespace check_SHAPE_KEY_BLEND_WEIGHT_WEIGHT { using lc_type=ShapeKeyBlend; static_assert(__builtin_offsetof(lc_type, weight_weight)==4, "Check SHAPE_KEY_BLEND_WEIGHT_WEIGHT offset"); } }
namespace { namespace check_RIGGED_OBJECT_ANIM_UPDATE_PERIOD { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, anim_update_period)==6192, "Check RIGGED_OBJECT_ANIM_UPDATE_PERIOD offset"); } }
namespace { namespace check_RIGGED_OBJECT_VELOCITY { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, velocity)==732, "Check RIGGED_OBJECT_VELOCITY offset"); } }
namespace { namespace check_RIGGED_OBJECT_DISPLAY_BONE_MATRICES { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, display_bone_matrices)==2392, "Check RIGGED_OBJECT_DISPLAY_BONE_MATRICES offset"); } }
namespace { namespace check_RIGGED_OBJECT_STATIC_CHAR { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, static_char)==852, "Check RIGGED_OBJECT_STATIC_CHAR offset"); } }
namespace { namespace check_RIGGED_OBJECT_LAST_DRAW_TIME { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, last_draw_time)==856, "Check RIGGED_OBJECT_LAST_DRAW_TIME offset"); } }
namespace { namespace check_RIGGED_OBJECT_UPDATE_CAMERA_POS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, update_camera_pos)==2292, "Check RIGGED_OBJECT_UPDATE_CAMERA_POS offset"); } }
namespace { namespace check_RIGGED_OBJECT_PRIMARY_WEAPON_ID { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, primary_weapon_id)==2704, "Check RIGGED_OBJECT_PRIMARY_WEAPON_ID offset"); } }
namespace { namespace check_RIGGED_OBJECT_CHARACTER_SCRIPT_GETTER { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, character_script_getter)==6216, "Check RIGGED_OBJECT_CHARACTER_SCRIPT_GETTER offset"); } }
namespace { namespace check_RIGGED_OBJECT_AS_CONTEXT { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, as_context)==6224, "Check RIGGED_OBJECT_AS_CONTEXT offset"); } }
namespace { namespace check_RIGGED_OBJECT_CHAR_ID { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, char_id)==6504, "Check RIGGED_OBJECT_CHAR_ID offset"); } }
namespace { namespace check_RIGGED_OBJECT_LOD_LEVEL { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, lod_level)==6560, "Check RIGGED_OBJECT_LOD_LEVEL offset"); } }
namespace { namespace check_RIGGED_OBJECT_SHADOW_GROUP_ID { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, shadow_group_id)==6564, "Check RIGGED_OBJECT_SHADOW_GROUP_ID offset"); } }
namespace { namespace check_RIGGED_OBJECT_CHAR_SCALE { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, char_scale)==7192, "Check RIGGED_OBJECT_CHAR_SCALE offset"); } }
namespace { namespace check_RIGGED_OBJECT_WATER_CUBE { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, water_cube)==7200, "Check RIGGED_OBJECT_WATER_CUBE offset"); } }
namespace { namespace check_RIGGED_OBJECT_WATER_CUBE_EXPAND { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, water_cube_expand)==7208, "Check RIGGED_OBJECT_WATER_CUBE_EXPAND offset"); } }
namespace { namespace check_RIGGED_OBJECT_TRANSFORM_VEC_VBO0 { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, transform_vec_vbo0)==1864, "Check RIGGED_OBJECT_TRANSFORM_VEC_VBO0 offset"); } }
namespace { namespace check_RIGGED_OBJECT_TRANSFORM_VEC_VBO1 { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, transform_vec_vbo1)==1896, "Check RIGGED_OBJECT_TRANSFORM_VEC_VBO1 offset"); } }
namespace { namespace check_RIGGED_OBJECT_TRANSFORM_VEC_VBO2 { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, transform_vec_vbo2)==1928, "Check RIGGED_OBJECT_TRANSFORM_VEC_VBO2 offset"); } }
namespace { namespace check_RIGGED_OBJECT_TEX_TRANSFORM_VBO { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, tex_transform_vbo)==1960, "Check RIGGED_OBJECT_TEX_TRANSFORM_VBO offset"); } }
namespace { namespace check_RIGGED_OBJECT_NEED_VBO_UPDATE { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, need_vbo_update)==1792, "Check RIGGED_OBJECT_NEED_VBO_UPDATE offset"); } }
namespace { namespace check_RIGGED_OBJECT_PALETTE_COLORS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, palette_colors)==6456, "Check RIGGED_OBJECT_PALETTE_COLORS offset"); } }
namespace { namespace check_RIGGED_OBJECT_PALETTE_COLORS_SRGB { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, palette_colors_srgb)==6480, "Check RIGGED_OBJECT_PALETTE_COLORS_SRGB offset"); } }
namespace { namespace check_RIGGED_OBJECT_MODEL_ID { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, model_id)==1044, "Check RIGGED_OBJECT_MODEL_ID offset"); } }
namespace { namespace check_OBJECT_COLLIDABLE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, collidable)==224, "Check OBJECT_COLLIDABLE offset"); } }
namespace { namespace check_RIGGED_OBJECT_STAB_TEXTURE { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, stab_texture)==960, "Check RIGGED_OBJECT_STAB_TEXTURE offset"); } }
namespace { namespace check_RIGGED_OBJECT_ATTACHED_ITEMS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, attached_items)==2512, "Check RIGGED_OBJECT_ATTACHED_ITEMS offset"); } }
namespace { namespace check_RIGGED_OBJECT_SIMD_BONE_MATS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, simd_bone_mats)==2496, "Check RIGGED_OBJECT_SIMD_BONE_MATS offset"); } }
namespace { namespace check_RIGGED_OBJECT_BLOOD_SURFACE { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, blood_surface)==6568, "Check RIGGED_OBJECT_BLOOD_SURFACE offset"); } }
namespace { namespace check_PHYSICS_BONE_INITIAL_POSITION { using lc_type=PhysicsBone; static_assert(__builtin_offsetof(lc_type, initial_position)==28, "Check PHYSICS_BONE_INITIAL_POSITION offset"); } }
namespace { namespace check_RIGGED_OBJECT_OLD_ROOT_BONE { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, old_root_bone)==668, "Check RIGGED_OBJECT_OLD_ROOT_BONE offset"); } }
namespace { namespace check_RIGGED_OBJECT_OLD_TIME { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, old_time)==736, "Check RIGGED_OBJECT_OLD_TIME offset"); } }
namespace { namespace check_RIGGED_OBJECT_NETWORK_RIG { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, network_rig)==2336, "Check RIGGED_OBJECT_NETWORK_RIG offset"); } }
namespace { namespace check_RIGGED_OBJECT_NETWORK_RIG_SCALE { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, network_rig_scale)==2384, "Check RIGGED_OBJECT_NETWORK_RIG_SCALE offset"); } }
namespace { namespace check_RIGGED_OBJECT_MODEL_CHAR_SCALE { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, model_char_scale)==7196, "Check RIGGED_OBJECT_MODEL_CHAR_SCALE offset"); } }
namespace { namespace check_BONE_POINTS { using lc_type=Bone; static_assert(__builtin_offsetof(lc_type, points)==0, "Check BONE_POINTS offset"); } }
namespace { namespace check_RIG_LINKS { using lc_type=CharSnapshot::Rig; static_assert(__builtin_offsetof(lc_type, links)==0, "Check RIG_LINKS offset"); } }
namespace { namespace check_RIG_ORDER { using lc_type=CharSnapshot::Rig; static_assert(__builtin_offsetof(lc_type, order)==24, "Check RIG_ORDER offset"); } }
namespace { namespace check_SKELETON_POINTS { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, points)==160, "Check SKELETON_POINTS offset"); } }
namespace { namespace check_RIGGED_OBJECT_NETWORK_PROXY { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, network_proxy)==2328, "Check RIGGED_OBJECT_NETWORK_PROXY offset"); } }
namespace { namespace check_RIGGED_OBJECT_AS_FUNCS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, as_funcs)==648, "Check RIGGED_OBJECT_AS_FUNCS offset"); } }
namespace { namespace check_RIGGED_OBJECT_DISPLAY_BONE_TRANSFORMS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, display_bone_transforms)==2472, "Check RIGGED_OBJECT_DISPLAY_BONE_TRANSFORMS offset"); } }
namespace { namespace check_PHYSICS_BONE_DISPLAY_SCALE { using lc_type=PhysicsBone; static_assert(__builtin_offsetof(lc_type, display_scale)==24, "Check PHYSICS_BONE_DISPLAY_SCALE offset"); } }
namespace { namespace check_RIGGED_OBJECT_TEXTURE_REF { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, texture_ref)==976, "Check RIGGED_OBJECT_TEXTURE_REF offset"); } }
namespace { namespace check_RIGGED_OBJECT_CHILDREN { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, children)==6120, "Check RIGGED_OBJECT_CHILDREN offset"); } }
namespace { namespace check_ATTACHED_ENV_OBJECT_DIRECT_PTR { using lc_type=AttachedEnvObject; static_assert(__builtin_offsetof(lc_type, direct_ptr)==8, "Check ATTACHED_ENV_OBJECT_DIRECT_PTR offset"); } }
namespace { namespace check_OBJECT_SCENEGRAPH { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, scenegraph_)==344, "Check OBJECT_SCENEGRAPH offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_ATTACHED_ENV_OBJECT_BONE_CONNECTS { using lc_type=AttachedEnvObject; static_assert(__builtin_offsetof(lc_type, bone_connects)==20, "Check ATTACHED_ENV_OBJECT_BONE_CONNECTS offset"); } }
namespace { namespace check_BONE_CONNECT_NUM_CONNECTIONS { using lc_type=BoneConnect; static_assert(__builtin_offsetof(lc_type, num_connections)==4, "Check BONE_CONNECT_NUM_CONNECTIONS offset"); } }
namespace { namespace check_RIGGED_OBJECT_NETWORK_BONES { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, network_bones)==744, "Check RIGGED_OBJECT_NETWORK_BONES offset"); } }
namespace { namespace check_RIGGED_OBJECT_NETWORK_BONES_HOST_WALLTIME { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, network_bones_host_walltime)==848, "Check RIGGED_OBJECT_NETWORK_BONES_HOST_WALLTIME offset"); } }
namespace { namespace check_NETWORK_BONE_TRANSLATION0 { using lc_type=NetworkBone; static_assert(__builtin_offsetof(lc_type, translation0)==4, "Check NETWORK_BONE_TRANSLATION0 offset"); } }
namespace { namespace check_NETWORK_BONE_MODEL_CHAR_SCALE { using lc_type=NetworkBone; static_assert(__builtin_offsetof(lc_type, model_char_scale)==60, "Check NETWORK_BONE_MODEL_CHAR_SCALE offset"); } }
namespace { namespace check_NETWORK_BONE_ROTATION0 { using lc_type=NetworkBone; static_assert(__builtin_offsetof(lc_type, rotation0)==28, "Check NETWORK_BONE_ROTATION0 offset"); } }
namespace { namespace check_NETWORK_BONE_ROTATION1 { using lc_type=NetworkBone; static_assert(__builtin_offsetof(lc_type, rotation1)==44, "Check NETWORK_BONE_ROTATION1 offset"); } }
namespace { namespace check_BULLET_OBJECT_TRANSFORM { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, transform)==0, "Check BULLET_OBJECT_TRANSFORM offset"); } }
namespace { namespace check_NETWORK_BONE_TRANSLATION1 { using lc_type=NetworkBone; static_assert(__builtin_offsetof(lc_type, translation1)==16, "Check NETWORK_BONE_TRANSLATION1 offset"); } }
namespace { namespace check_NETWORK_BONE_SCALE { using lc_type=NetworkBone; static_assert(__builtin_offsetof(lc_type, scale)==0, "Check NETWORK_BONE_SCALE offset"); } }
namespace { namespace check_RIGGED_OBJECT_NETWORK_MORPHS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, network_morphs)==768, "Check RIGGED_OBJECT_NETWORK_MORPHS offset"); } }
namespace { namespace check_MORPH_TARGET_STATE_STORAGE_NAME { using lc_type=MorphTargetStateStorage; static_assert(__builtin_offsetof(lc_type, name)==16, "Check MORPH_TARGET_STATE_STORAGE_NAME offset"); } }
namespace { namespace check_MORPH_TARGET_DISP_WEIGHT { using lc_type=MorphTarget; static_assert(__builtin_offsetof(lc_type, disp_weight)==68, "Check MORPH_TARGET_DISP_WEIGHT offset"); } }
namespace { namespace check_MORPH_TARGET_STATE_STORAGE_DISP_WEIGHT { using lc_type=MorphTargetStateStorage; static_assert(__builtin_offsetof(lc_type, disp_weight)==0, "Check MORPH_TARGET_STATE_STORAGE_DISP_WEIGHT offset"); } }
namespace { namespace check_MORPH_TARGET_STATE_STORAGE_DIRTY { using lc_type=MorphTargetStateStorage; static_assert(__builtin_offsetof(lc_type, dirty)==8, "Check MORPH_TARGET_STATE_STORAGE_DIRTY offset"); } }
namespace { namespace check_MORPH_TARGET_MOD_WEIGHT { using lc_type=MorphTarget; static_assert(__builtin_offsetof(lc_type, mod_weight)==80, "Check MORPH_TARGET_MOD_WEIGHT offset"); } }
namespace { namespace check_MORPH_TARGET_STATE_STORAGE_MOD_WEIGHT { using lc_type=MorphTargetStateStorage; static_assert(__builtin_offsetof(lc_type, mod_weight)==4, "Check MORPH_TARGET_STATE_STORAGE_MOD_WEIGHT offset"); } }
namespace { namespace check_RIGGED_OBJECT_NETWORK_DISPLAY_BONE_MATRICES { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, network_display_bone_matrices)==2304, "Check RIGGED_OBJECT_NETWORK_DISPLAY_BONE_MATRICES offset"); } }
namespace { namespace check_TIMER_GAME_TIME { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, game_time)==16, "Check TIMER_GAME_TIME offset"); } }
namespace { namespace check_SKELETON_COL_BULLET_WORLD { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, col_bullet_world)==80, "Check SKELETON_COL_BULLET_WORLD offset"); } }
namespace { namespace check_SCENE_GRAPH_SKY { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, sky)==48, "Check SCENE_GRAPH_SKY offset"); } }
namespace { namespace check_RIGGED_OBJECT_OFC { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, ofc)==7160, "Check RIGGED_OBJECT_OFC offset"); } }
namespace { namespace check_OBJECT_FILE_SHADER_NAME { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, shader_name)==184, "Check OBJECT_FILE_SHADER_NAME offset"); } }
namespace { namespace check_ALLOCATION_PTR { using lc_type=FrameRing::Allocation; static_assert(__builtin_offsetof(lc_type, ptr)==8, "Check ALLOCATION_PTR offset"); } }
namespace { namespace check_ALLOCATION_OFFSET { using lc_type=FrameRing::Allocation; static_assert(__builtin_offsetof(lc_type, offset)==4, "Check ALLOCATION_OFFSET offset"); } }
namespace { namespace check_RIGGED_OBJECT_TAA_BONES_FRAME { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, taa_bones_frame_)==2464, "Check RIGGED_OBJECT_TAA_BONES_FRAME offset"); } }
namespace { namespace check_RIGGED_OBJECT_TAA_BONES { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, taa_bones_)==2416, "Check RIGGED_OBJECT_TAA_BONES offset"); } }
namespace { namespace check_MODEL_PATH { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, path)==664, "Check MODEL_PATH offset"); } }
namespace { namespace check_BLOOD_SURFACE_BLOOD_TEX_MIPMAP_DIRTY { using lc_type=BloodSurface; static_assert(__builtin_offsetof(lc_type, blood_tex_mipmap_dirty)==0, "Check BLOOD_SURFACE_BLOOD_TEX_MIPMAP_DIRTY offset"); } }
namespace { namespace check_BLOOD_SURFACE_BLOOD_TEX { using lc_type=BloodSurface; static_assert(__builtin_offsetof(lc_type, blood_tex)==4, "Check BLOOD_SURFACE_BLOOD_TEX offset"); } }
namespace { namespace check_CAMERA_BIAS_MATRIX { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, biasMatrix)==1168, "Check CAMERA_BIAS_MATRIX offset"); } }
namespace { namespace check_GRAPHICS_CASCADE_SHADOW_MAT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, cascade_shadow_mat)==652, "Check GRAPHICS_CASCADE_SHADOW_MAT offset"); } }
namespace { namespace check_GRAPHICS_SIMPLE_SHADOW_MAT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, simple_shadow_mat)==908, "Check GRAPHICS_SIMPLE_SHADOW_MAT offset"); } }
namespace { namespace check_SCENE_GRAPH_PRIMARY_LIGHT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, primary_light)==0, "Check SCENE_GRAPH_PRIMARY_LIGHT offset"); } }
namespace { namespace check_SCENE_LIGHT_POS { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, pos)==0, "Check SCENE_LIGHT_POS offset"); } }
namespace { namespace check_SCENE_LIGHT_COLOR { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, color)==12, "Check SCENE_LIGHT_COLOR offset"); } }
namespace { namespace check_SCENE_LIGHT_INTENSITY { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, intensity)==24, "Check SCENE_LIGHT_INTENSITY offset"); } }
namespace { namespace check_GRAPHICS_CONFIG { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, config_)==100, "Check GRAPHICS_CONFIG offset"); } }
namespace { namespace check_RIGGED_OBJECT_AMBIENT_CUBE_COLOR { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, ambient_cube_color)==860, "Check RIGGED_OBJECT_AMBIENT_CUBE_COLOR offset"); } }
namespace { namespace check_SCENE_GRAPH_LIGHT_PROBE_COLLECTION { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, light_probe_collection)==272, "Check SCENE_GRAPH_LIGHT_PROBE_COLLECTION offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_PROBE_LIGHTING_ENABLED { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, probe_lighting_enabled)==291, "Check LIGHT_PROBE_COLLECTION_PROBE_LIGHTING_ENABLED offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_LIGHT_PROBE_TEXTURE_BUFFER { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, light_probe_texture_buffer)==136, "Check LIGHT_PROBE_COLLECTION_LIGHT_PROBE_TEXTURE_BUFFER offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_GRID_LOOKUP { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, grid_lookup)==224, "Check LIGHT_PROBE_COLLECTION_GRID_LOOKUP offset"); } }
namespace { namespace check_GRID_LOOKUP_BOUNDS { using lc_type=GridLookup; static_assert(__builtin_offsetof(lc_type, bounds)==0, "Check GRID_LOOKUP_BOUNDS offset"); } }
namespace { namespace check_GRID_LOOKUP_SUBDIVISIONS { using lc_type=GridLookup; static_assert(__builtin_offsetof(lc_type, subdivisions)==24, "Check GRID_LOOKUP_SUBDIVISIONS offset"); } }
namespace { namespace check_SCENE_GRAPH_REF_CAP_MATRIX { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, ref_cap_matrix)==616, "Check SCENE_GRAPH_REF_CAP_MATRIX offset"); } }
namespace { namespace check_SCENE_GRAPH_REF_CAP_MATRIX_INVERSE { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, ref_cap_matrix_inverse)==640, "Check SCENE_GRAPH_REF_CAP_MATRIX_INVERSE offset"); } }
namespace { namespace check_SCENE_GRAPH_HAZE_MULT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, haze_mult)==704, "Check SCENE_GRAPH_HAZE_MULT offset"); } }
namespace { namespace check_SCENE_GRAPH_LIGHT_VOLUME_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, light_volume_objects_)==13528, "Check SCENE_GRAPH_LIGHT_VOLUME_OBJECTS offset"); } }
namespace { namespace check_SCENE_GRAPH_CUBEMAPS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, cubemaps)==664, "Check SCENE_GRAPH_CUBEMAPS offset"); } }
namespace { namespace check_RIGGED_OBJECT_NORMAL_TEXTURE_REF { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, normal_texture_ref)==992, "Check RIGGED_OBJECT_NORMAL_TEXTURE_REF offset"); } }
namespace { namespace check_GRAPHICS_DRAWING_SHADOW { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, drawing_shadow)==1004, "Check GRAPHICS_DRAWING_SHADOW offset"); } }
namespace { namespace check_GRAPHICS_STATIC_SHADOW_DEPTH_REF { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, static_shadow_depth_ref)==300, "Check GRAPHICS_STATIC_SHADOW_DEPTH_REF offset"); } }
namespace { namespace check_GRAPHICS_CASCADE_SHADOW_DEPTH_REF { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, cascade_shadow_depth_ref)==304, "Check GRAPHICS_CASCADE_SHADOW_DEPTH_REF offset"); } }
namespace { namespace check_RIGGED_OBJECT_CUBE_MAP { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, cube_map)==1040, "Check RIGGED_OBJECT_CUBE_MAP offset"); } }
namespace { namespace check_RIGGED_OBJECT_PALETTE_TEXTURE_REF { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, palette_texture_ref)==1008, "Check RIGGED_OBJECT_PALETTE_TEXTURE_REF offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, light_volume_enabled)==292, "Check LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, ambient_3d_tex)==4, "Check LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX offset"); } }
namespace { namespace check_GRAPHICS_SCREEN_COLOR_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, screen_color_tex)==1404, "Check GRAPHICS_SCREEN_COLOR_TEX offset"); } }
namespace { namespace check_GRAPHICS_SCREEN_DEPTH_TEX { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, screen_depth_tex)==1412, "Check GRAPHICS_SCREEN_DEPTH_TEX offset"); } }
namespace { namespace check_MODEL_VERTICES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, vertices)==8, "Check MODEL_VERTICES offset"); } }
namespace { namespace check_RIGGED_OBJECT_FUR_MODEL { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, fur_model)==1088, "Check RIGGED_OBJECT_FUR_MODEL offset"); } }
namespace { namespace check_MODEL_BONE_IDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, bone_ids)==248, "Check MODEL_BONE_IDS offset"); } }
namespace { namespace check_MODEL_BONE_WEIGHTS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, bone_weights)==224, "Check MODEL_BONE_WEIGHTS offset"); } }
namespace { namespace check_MODEL_FACES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, faces)==200, "Check MODEL_FACES offset"); } }
namespace { namespace check_RIGGED_OBJECT_FUR_TRANSFORM_VEC_VBO0 { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, fur_transform_vec_vbo0)==1992, "Check RIGGED_OBJECT_FUR_TRANSFORM_VEC_VBO0 offset"); } }
namespace { namespace check_RIGGED_OBJECT_FUR_TRANSFORM_VEC_VBO1 { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, fur_transform_vec_vbo1)==2056, "Check RIGGED_OBJECT_FUR_TRANSFORM_VEC_VBO1 offset"); } }
namespace { namespace check_MODEL_MORPH_TRANSFORM_VEC { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, morph_transform_vec)==296, "Check MODEL_MORPH_TRANSFORM_VEC offset"); } }
namespace { namespace check_GRAPHICS_CONFIG_MOTION_BLUR_AMOUNT { using lc_type=GraphicsConfig; static_assert(__builtin_offsetof(lc_type, motion_blur_amount_)==4, "Check GRAPHICS_CONFIG_MOTION_BLUR_AMOUNT offset"); } }
namespace { namespace check_SKELETON_PARENTS { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, parents)==88, "Check SKELETON_PARENTS offset"); } }
namespace { namespace check_RIGGED_OBJECT_VEL_VBO { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, vel_vbo)==1800, "Check RIGGED_OBJECT_VEL_VBO offset"); } }
namespace { namespace check_MODEL_TEX_TRANSFORM_VEC { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, tex_transform_vec)==272, "Check MODEL_TEX_TRANSFORM_VEC offset"); } }
namespace { namespace check_RIGGED_OBJECT_FUR_TRANSFORM_VEC_VBO2 { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, fur_transform_vec_vbo2)==2120, "Check RIGGED_OBJECT_FUR_TRANSFORM_VEC_VBO2 offset"); } }
namespace { namespace check_RIGGED_OBJECT_FUR_TEX_TRANSFORM_VBO { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, fur_tex_transform_vbo)==2184, "Check RIGGED_OBJECT_FUR_TEX_TRANSFORM_VBO offset"); } }
namespace { namespace check_PHYSICS_BONE_BONE { using lc_type=PhysicsBone; static_assert(__builtin_offsetof(lc_type, bone)==0, "Check PHYSICS_BONE_BONE offset"); } }
namespace { namespace check_SKELETON_SKELETON_ASSET_REF { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, skeleton_asset_ref)==344, "Check SKELETON_SKELETON_ASSET_REF offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_POINTS { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, points)==0, "Check SKELETON_FILE_DATA_POINTS offset"); } }
namespace { namespace check_SKELETON_HAS_VERTS_ASSIGNED { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, has_verts_assigned)==232, "Check SKELETON_HAS_VERTS_ASSIGNED offset"); } }
namespace { namespace check_ATTACHED_ENV_OBJECT_BONE_CONNECTION_DIRTY { using lc_type=AttachedEnvObject; static_assert(__builtin_offsetof(lc_type, bone_connection_dirty)==0, "Check ATTACHED_ENV_OBJECT_BONE_CONNECTION_DIRTY offset"); } }
namespace { namespace check_BONE_CONNECT_BONE_ID { using lc_type=BoneConnect; static_assert(__builtin_offsetof(lc_type, bone_id)==0, "Check BONE_CONNECT_BONE_ID offset"); } }
namespace { namespace check_SKELETON_SIMPLE_IK_BONES { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, simple_ik_bones)==272, "Check SKELETON_SIMPLE_IK_BONES offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<std::string, SimpleIKBone>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_SIMPLE_IK_BONE_BONE_ID { using lc_type=SimpleIKBone; static_assert(__builtin_offsetof(lc_type, bone_id)==0, "Check SIMPLE_IK_BONE_BONE_ID offset"); } }
namespace { namespace check_SIMPLE_IK_BONE_CHAIN_LENGTH { using lc_type=SimpleIKBone; static_assert(__builtin_offsetof(lc_type, chain_length)==4, "Check SIMPLE_IK_BONE_CHAIN_LENGTH offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<const int, mat4>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_BLOOD_SURFACE_SLEEP_TIME { using lc_type=BloodSurface; static_assert(__builtin_offsetof(lc_type, sleep_time)==12, "Check BLOOD_SURFACE_SLEEP_TIME offset"); } }
namespace { namespace check_RIGGED_OBJECT_TWIST_DONE { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, twist_done_)==7152, "Check RIGGED_OBJECT_TWIST_DONE offset"); } }
namespace { namespace check_RIGGED_OBJECT_CACHED_ANIMATION_FRAME_BONE_MATRICES { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, cached_animation_frame_bone_matrices)==5928, "Check RIGGED_OBJECT_CACHED_ANIMATION_FRAME_BONE_MATRICES offset"); } }
namespace { namespace check_RIGGED_OBJECT_WEAPON_OFFSET { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, weapon_offset)==2608, "Check RIGGED_OBJECT_WEAPON_OFFSET offset"); } }
namespace { namespace check_RIGGED_OBJECT_POSE_STEP { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, pose_step_)==6768, "Check RIGGED_OBJECT_POSE_STEP offset"); } }
namespace { namespace check_RIGGED_OBJECT_POSE_COMPUTE { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, pose_compute_)==6769, "Check RIGGED_OBJECT_POSE_COMPUTE offset"); } }
namespace { namespace check_RIGGED_OBJECT_POSE_DRAWN_RECENTLY { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, pose_drawn_recently_)==6770, "Check RIGGED_OBJECT_POSE_DRAWN_RECENTLY offset"); } }
namespace { namespace check_RIGGED_OBJECT_WEAP_ANIM_INFO_MAP { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, weap_anim_info_map)==2560, "Check RIGGED_OBJECT_WEAP_ANIM_INFO_MAP offset"); } }
namespace { namespace check_ANIM_OUTPUT_WEAP_ANIM_INFO_MAP { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, weap_anim_info_map)==288, "Check ANIM_OUTPUT_WEAP_ANIM_INFO_MAP offset"); } }
namespace { namespace check_RIGGED_OBJECT_UNMODIFIED_TRANSFORMS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, unmodified_transforms)==5952, "Check RIGGED_OBJECT_UNMODIFIED_TRANSFORMS offset"); } }
namespace { namespace check_ANIM_OUTPUT_UNMODIFIED_MATRICES { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, unmodified_matrices)==336, "Check ANIM_OUTPUT_UNMODIFIED_MATRICES offset"); } }
namespace { namespace check_ANIM_OUTPUT_IK_BONES { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, ik_bones)==168, "Check ANIM_OUTPUT_IK_BONES offset"); } }
namespace { namespace check_BLENDED_BONE_PATH_TRANSFORM { using lc_type=BlendedBonePath; static_assert(__builtin_offsetof(lc_type, transform)==60, "Check BLENDED_BONE_PATH_TRANSFORM offset"); } }
namespace { namespace check_PAIR_SECOND_4 { using lc_type=std::pair<const int, WeapAnimInfo>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_4 offset"); } }
namespace { namespace check_WEAP_ANIM_INFO_BONE_TRANSFORM { using lc_type=WeapAnimInfo; static_assert(__builtin_offsetof(lc_type, bone_transform)==12, "Check WEAP_ANIM_INFO_BONE_TRANSFORM offset"); } }
namespace { namespace check_WEAP_ANIM_INFO_RELATIVE_ID { using lc_type=WeapAnimInfo; static_assert(__builtin_offsetof(lc_type, relative_id)==0, "Check WEAP_ANIM_INFO_RELATIVE_ID offset"); } }
namespace { namespace check_WEAP_ANIM_INFO_MATRIX { using lc_type=WeapAnimInfo; static_assert(__builtin_offsetof(lc_type, matrix)==40, "Check WEAP_ANIM_INFO_MATRIX offset"); } }
namespace { namespace check_RIGGED_OBJECT_STATUS_KEYS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, status_keys)==6144, "Check RIGGED_OBJECT_STATUS_KEYS offset"); } }
namespace { namespace check_ANIM_OUTPUT_STATUS_KEYS { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, status_keys)==216, "Check ANIM_OUTPUT_STATUS_KEYS offset"); } }
namespace { namespace check_STATUS_KEY_BLEND_LABEL { using lc_type=StatusKeyBlend; static_assert(__builtin_offsetof(lc_type, label)==8, "Check STATUS_KEY_BLEND_LABEL offset"); } }
namespace { namespace check_STATUS_KEY_BLEND_WEIGHT { using lc_type=StatusKeyBlend; static_assert(__builtin_offsetof(lc_type, weight)==0, "Check STATUS_KEY_BLEND_WEIGHT offset"); } }
namespace { namespace check_STATUS_KEY_BLEND_WEIGHT_WEIGHT { using lc_type=StatusKeyBlend; static_assert(__builtin_offsetof(lc_type, weight_weight)==4, "Check STATUS_KEY_BLEND_WEIGHT_WEIGHT offset"); } }
namespace { namespace check_RIGGED_OBJECT_BLENDED_BONE_PATHS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, blended_bone_paths)==6072, "Check RIGGED_OBJECT_BLENDED_BONE_PATHS offset"); } }
namespace { namespace check_RIGGED_OBJECT_RAGDOLL_STRENGTH { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, ragdoll_strength)==2740, "Check RIGGED_OBJECT_RAGDOLL_STRENGTH offset"); } }
namespace { namespace check_ANIMATION_CONFIG_K_DISABLE_PHYSICS_INTERPOLATION { using lc_type=AnimationConfig; static_assert(__builtin_offsetof(lc_type, kDisablePhysicsInterpolation)==7, "Check ANIMATION_CONFIG_K_DISABLE_PHYSICS_INTERPOLATION offset"); } }
namespace { namespace check_BONE_INFO_ID { using lc_type=BoneInfo; static_assert(__builtin_offsetof(lc_type, id)==0, "Check BONE_INFO_ID offset"); } }
namespace { namespace check_BONE_INFO_WEIGHT { using lc_type=BoneInfo; static_assert(__builtin_offsetof(lc_type, weight)==4, "Check BONE_INFO_WEIGHT offset"); } }
namespace { namespace check_SIMPLIFY_MODEL_VERTICES { using lc_type=WOLFIRE_SIMPLIFY::SimplifyModel; static_assert(__builtin_offsetof(lc_type, vertices)==0, "Check SIMPLIFY_MODEL_VERTICES offset"); } }
namespace { namespace check_SIMPLIFY_MODEL_TEX_COORDS { using lc_type=WOLFIRE_SIMPLIFY::SimplifyModel; static_assert(__builtin_offsetof(lc_type, tex_coords)==24, "Check SIMPLIFY_MODEL_TEX_COORDS offset"); } }
namespace { namespace check_PARENT_RECORD_WEIGHT { using lc_type=WOLFIRE_SIMPLIFY::ParentRecord; static_assert(__builtin_offsetof(lc_type, weight)==4, "Check PARENT_RECORD_WEIGHT offset"); } }
namespace { namespace check_SIMPLIFY_MODEL_OLD_VERT_ID { using lc_type=WOLFIRE_SIMPLIFY::SimplifyModel; static_assert(__builtin_offsetof(lc_type, old_vert_id)==96, "Check SIMPLIFY_MODEL_OLD_VERT_ID offset"); } }
namespace { namespace check_PARENT_RECORD_ID { using lc_type=WOLFIRE_SIMPLIFY::ParentRecord; static_assert(__builtin_offsetof(lc_type, id)==0, "Check PARENT_RECORD_ID offset"); } }
namespace { namespace check_SIMPLIFY_MODEL_OLD_TEX_ID { using lc_type=WOLFIRE_SIMPLIFY::SimplifyModel; static_assert(__builtin_offsetof(lc_type, old_tex_id)==120, "Check SIMPLIFY_MODEL_OLD_TEX_ID offset"); } }
namespace { namespace check_MODEL_TEX_COORDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, tex_coords)==128, "Check MODEL_TEX_COORDS offset"); } }
namespace { namespace check_SIMPLIFY_MODEL_VERT_INDICES { using lc_type=WOLFIRE_SIMPLIFY::SimplifyModel; static_assert(__builtin_offsetof(lc_type, vert_indices)==48, "Check SIMPLIFY_MODEL_VERT_INDICES offset"); } }
namespace { namespace check_SIMPLIFY_MODEL_TEX_INDICES { using lc_type=WOLFIRE_SIMPLIFY::SimplifyModel; static_assert(__builtin_offsetof(lc_type, tex_indices)==72, "Check SIMPLIFY_MODEL_TEX_INDICES offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_BONE_PARENTS { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, bone_parents)==96, "Check SKELETON_FILE_DATA_BONE_PARENTS offset"); } }
namespace { namespace check_OBJECT_FILE_MODEL_NAME { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, model_name)==56, "Check OBJECT_FILE_MODEL_NAME offset"); } }
namespace { namespace check_OBJECT_FILE_COLOR_MAP { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, color_map)==88, "Check OBJECT_FILE_COLOR_MAP offset"); } }
namespace { namespace check_OBJECT_FILE_NORMAL_MAP { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, normal_map)==120, "Check OBJECT_FILE_NORMAL_MAP offset"); } }
namespace { namespace check_OBJECT_FILE_PALETTE_MAP_PATH { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, palette_map_path)==376, "Check OBJECT_FILE_PALETTE_MAP_PATH offset"); } }
namespace { namespace check_OBJECT_FILE_PALETTE_LABEL { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, palette_label)==408, "Check OBJECT_FILE_PALETTE_LABEL offset"); } }
namespace { namespace check_LABELED_COLOR_LABEL { using lc_type=LabeledColor; static_assert(__builtin_offsetof(lc_type, label)==0, "Check LABELED_COLOR_LABEL offset"); } }
namespace { namespace check_LABELED_COLOR_CHANNEL { using lc_type=LabeledColor; static_assert(__builtin_offsetof(lc_type, channel)==44, "Check LABELED_COLOR_CHANNEL offset"); } }
namespace { namespace check_LABELED_COLOR_COLOR { using lc_type=LabeledColor; static_assert(__builtin_offsetof(lc_type, color)==32, "Check LABELED_COLOR_COLOR offset"); } }
namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }
namespace { namespace check_MODEL_MIN_COORDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, min_coords)==368, "Check MODEL_MIN_COORDS offset"); } }
namespace { namespace check_RIGGED_OBJECT_FLOOR_HEIGHT { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, floor_height)==6752, "Check RIGGED_OBJECT_FLOOR_HEIGHT offset"); } }
namespace { namespace check_SCENE_GRAPH_BULLET_WORLD { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, bullet_world_)==33400, "Check SCENE_GRAPH_BULLET_WORLD offset"); } }
namespace { namespace check_RIGGED_OBJECT_NETWORK_SKELETON_ID { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, network_skeleton_id)==2388, "Check RIGGED_OBJECT_NETWORK_SKELETON_ID offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_MODEL_BONE_WEIGHTS { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, model_bone_weights)==248, "Check SKELETON_FILE_DATA_MODEL_BONE_WEIGHTS offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_MODEL_BONE_IDS { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, model_bone_ids)==272, "Check SKELETON_FILE_DATA_MODEL_BONE_IDS offset"); } }
namespace { namespace check_RIGGED_OBJECT_IK_OFFSET { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, ik_offset)==6024, "Check RIGGED_OBJECT_IK_OFFSET offset"); } }
namespace { namespace check_RIGGED_OBJECT_TOTAL_IK_OFFSET { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, total_ik_offset)==6048, "Check RIGGED_OBJECT_TOTAL_IK_OFFSET offset"); } }
namespace { namespace check_RIGGED_OBJECT_IK_ENABLED { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, ik_enabled)==6052, "Check RIGGED_OBJECT_IK_ENABLED offset"); } }
namespace { namespace check_RIGGED_OBJECT_LIPSYNC_READER { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, lipsync_reader)==6304, "Check RIGGED_OBJECT_LIPSYNC_READER offset"); } }
namespace { namespace check_RIGGED_OBJECT_HEAD_CHAIN { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, head_chain)==5976, "Check RIGGED_OBJECT_HEAD_CHAIN offset"); } }
namespace { namespace check_MORPH_INFO_LABEL { using lc_type=MorphInfo; static_assert(__builtin_offsetof(lc_type, label)==0, "Check MORPH_INFO_LABEL offset"); } }
namespace { namespace check_MORPH_INFO_NUM_STEPS { using lc_type=MorphInfo; static_assert(__builtin_offsetof(lc_type, num_steps)==32, "Check MORPH_INFO_NUM_STEPS offset"); } }
namespace { namespace check_MORPH_TARGET_SCRIPT_WEIGHT_WEIGHT { using lc_type=MorphTarget; static_assert(__builtin_offsetof(lc_type, script_weight_weight)==64, "Check MORPH_TARGET_SCRIPT_WEIGHT_WEIGHT offset"); } }
namespace { namespace check_MORPH_TARGET_SCRIPT_WEIGHT { using lc_type=MorphTarget; static_assert(__builtin_offsetof(lc_type, script_weight)==60, "Check MORPH_TARGET_SCRIPT_WEIGHT offset"); } }
namespace { namespace check_SIMPLIFY_MODEL_INPUT_VERTICES { using lc_type=WOLFIRE_SIMPLIFY::SimplifyModelInput; static_assert(__builtin_offsetof(lc_type, vertices)==0, "Check SIMPLIFY_MODEL_INPUT_VERTICES offset"); } }
namespace { namespace check_SIMPLIFY_MODEL_INPUT_OLD_VERT_ID { using lc_type=WOLFIRE_SIMPLIFY::SimplifyModelInput; static_assert(__builtin_offsetof(lc_type, old_vert_id)==48, "Check SIMPLIFY_MODEL_INPUT_OLD_VERT_ID offset"); } }
namespace { namespace check_SIMPLIFY_MODEL_INPUT_TEX_COORDS { using lc_type=WOLFIRE_SIMPLIFY::SimplifyModelInput; static_assert(__builtin_offsetof(lc_type, tex_coords)==24, "Check SIMPLIFY_MODEL_INPUT_TEX_COORDS offset"); } }
namespace { namespace check_SIMPLIFY_MODEL_INPUT_OLD_TEX_ID { using lc_type=WOLFIRE_SIMPLIFY::SimplifyModelInput; static_assert(__builtin_offsetof(lc_type, old_tex_id)==72, "Check SIMPLIFY_MODEL_INPUT_OLD_TEX_ID offset"); } }
namespace { namespace check_MORPH_MODEL_MODEL { using lc_type=WOLFIRE_SIMPLIFY::MorphModel; static_assert(__builtin_offsetof(lc_type, model)==0, "Check MORPH_MODEL_MODEL offset"); } }
namespace { namespace check_MORPH_TARGET_MORPH_TARGETS { using lc_type=MorphTarget; static_assert(__builtin_offsetof(lc_type, morph_targets)==472, "Check MORPH_TARGET_MORPH_TARGETS offset"); } }
namespace { namespace check_MORPH_TARGET_MODEL_ID { using lc_type=MorphTarget; static_assert(__builtin_offsetof(lc_type, model_id)==32, "Check MORPH_TARGET_MODEL_ID offset"); } }
namespace { namespace check_MORPH_TARGET_MODEL_COPY { using lc_type=MorphTarget; static_assert(__builtin_offsetof(lc_type, model_copy)==48, "Check MORPH_TARGET_MODEL_COPY offset"); } }
namespace { namespace check_RIGGED_OBJECT_FUR_TEX { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, fur_tex)==1024, "Check RIGGED_OBJECT_FUR_TEX offset"); } }
namespace { namespace check_MODEL_OLD_CENTER { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, old_center)==624, "Check MODEL_OLD_CENTER offset"); } }
namespace { namespace check_RIGGED_OBJECT_CACHED_SKELETON_INFO { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, cached_skeleton_info_)==936, "Check RIGGED_OBJECT_CACHED_SKELETON_INFO offset"); } }
namespace { namespace check_CACHED_SKELETON_INFO_BIND_MATRICES { using lc_type=CachedSkeletonInfo; static_assert(__builtin_offsetof(lc_type, bind_matrices)==0, "Check CACHED_SKELETON_INFO_BIND_MATRICES offset"); } }
namespace { namespace check_RIGGED_OBJECT_CHAR_ANIM { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, char_anim)==6264, "Check RIGGED_OBJECT_CHAR_ANIM offset"); } }
namespace { namespace check_ANIM_OUTPUT_WEAPON_MATRICES { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, weapon_matrices)==0, "Check ANIM_OUTPUT_WEAPON_MATRICES offset"); } }
namespace { namespace check_ANIM_OUTPUT_CENTER_OFFSET { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, center_offset)==272, "Check ANIM_OUTPUT_CENTER_OFFSET offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_SYMMETRY { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, symmetry)==296, "Check SKELETON_FILE_DATA_SYMMETRY offset"); } }
namespace { namespace check_ANIM_INPUT_MIRRORED { using lc_type=AnimInput; static_assert(__builtin_offsetof(lc_type, mirrored)==16, "Check ANIM_INPUT_MIRRORED offset"); } }
namespace { namespace check_BONE_TRANSFORM_ROTATION { using lc_type=BoneTransform; static_assert(__builtin_offsetof(lc_type, rotation)==0, "Check BONE_TRANSFORM_ROTATION offset"); } }
namespace { namespace check_RIGGED_OBJECT_WEAPON_OFFSET_RETARGET { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, weapon_offset_retarget)==2656, "Check RIGGED_OBJECT_WEAPON_OFFSET_RETARGET offset"); } }
namespace { namespace check_ATTACHED_ITEM_REL_MAT { using lc_type=AttachedItem; static_assert(__builtin_offsetof(lc_type, rel_mat)==156, "Check ATTACHED_ITEM_REL_MAT offset"); } }
namespace { namespace check_ATTACHMENT_ANIM { using lc_type=Attachment; static_assert(__builtin_offsetof(lc_type, anim)==56, "Check ATTACHMENT_ANIM offset"); } }
namespace { namespace check_ATTACHMENT_IK_CHAIN_LABEL { using lc_type=Attachment; static_assert(__builtin_offsetof(lc_type, ik_chain_label)==88, "Check ATTACHMENT_IK_CHAIN_LABEL offset"); } }
namespace { namespace check_ATTACHMENT_IK_CHAIN_BONE { using lc_type=Attachment; static_assert(__builtin_offsetof(lc_type, ik_chain_bone)==120, "Check ATTACHMENT_IK_CHAIN_BONE offset"); } }
namespace { namespace check_RIGGED_OBJECT_INCOMING_NETWORK_MORPHS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, incoming_network_morphs)==792, "Check RIGGED_OBJECT_INCOMING_NETWORK_MORPHS offset"); } }
namespace { namespace check_PAIR_SECOND_5 { using lc_type=std::pair<const std::string, MorphTargetStateStorage>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_5 offset"); } }
namespace { namespace check_MORPH_TARGET_WEIGHT { using lc_type=MorphTarget; static_assert(__builtin_offsetof(lc_type, weight)==72, "Check MORPH_TARGET_WEIGHT offset"); } }
namespace { namespace check_MORPH_TARGET_MODIFIED_TC { using lc_type=MorphTarget; static_assert(__builtin_offsetof(lc_type, modified_tc)==280, "Check MORPH_TARGET_MODIFIED_TC offset"); } }
namespace { namespace check_MORPH_TARGET_MODIFIED_VERTS { using lc_type=MorphTarget; static_assert(__builtin_offsetof(lc_type, modified_verts)==88, "Check MORPH_TARGET_MODIFIED_VERTS offset"); } }
namespace { namespace check_RIGGED_OBJECT_FUR_BASE_VERTEX_IDS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, fur_base_vertex_ids)==1064, "Check RIGGED_OBJECT_FUR_BASE_VERTEX_IDS offset"); } }
namespace { namespace check_MODEL_VBO_LOADED { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, vbo_loaded)==404, "Check MODEL_VBO_LOADED offset"); } }
namespace { namespace check_SHADERS_BOUND_PROGRAM { using lc_type=Shaders; static_assert(__builtin_offsetof(lc_type, bound_program)==48, "Check SHADERS_BOUND_PROGRAM offset"); } }
namespace { namespace check_MODEL_VBO_VERTICES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_vertices)==408, "Check MODEL_VBO_VERTICES offset"); } }
namespace { namespace check_MODEL_VBO_TANGENTS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_tangents)==448, "Check MODEL_VBO_TANGENTS offset"); } }
namespace { namespace check_MODEL_VBO_BITANGENTS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_bitangents)==468, "Check MODEL_VBO_BITANGENTS offset"); } }
namespace { namespace check_MODEL_VBO_NORMALS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_normals)==428, "Check MODEL_VBO_NORMALS offset"); } }
namespace { namespace check_MODEL_VBO_TEX_COORDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_tex_coords)==488, "Check MODEL_VBO_TEX_COORDS offset"); } }
namespace { namespace check_MODEL_VBO_FACES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_faces)==548, "Check MODEL_VBO_FACES offset"); } }
namespace { namespace check_GRAPHICS_USE_SAMPLE_ALPHA_TO_COVERAGE { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, use_sample_alpha_to_coverage)==1496, "Check GRAPHICS_USE_SAMPLE_ALPHA_TO_COVERAGE offset"); } }
namespace { namespace check_MODEL_VBO_TEX_COORDS2 { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_tex_coords2)==508, "Check MODEL_VBO_TEX_COORDS2 offset"); } }
namespace { namespace check_TIMER_TIMESTEP { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, timestep)==8, "Check TIMER_TIMESTEP offset"); } }
namespace { namespace check_BLENDED_BONE_PATH_IK_BONE { using lc_type=BlendedBonePath; static_assert(__builtin_offsetof(lc_type, ik_bone)==0, "Check BLENDED_BONE_PATH_IK_BONE offset"); } }
namespace { namespace check_IK_BONE_LABEL { using lc_type=IKBone; static_assert(__builtin_offsetof(lc_type, label)==24, "Check IK_BONE_LABEL offset"); } }
namespace { namespace check_BLENDED_BONE_PATH_WEIGHT { using lc_type=BlendedBonePath; static_assert(__builtin_offsetof(lc_type, weight)==56, "Check BLENDED_BONE_PATH_WEIGHT offset"); } }
namespace { namespace check_BLENDED_BONE_PATH_UNMODIFIED_TRANSFORM { using lc_type=BlendedBonePath; static_assert(__builtin_offsetof(lc_type, unmodified_transform)==88, "Check BLENDED_BONE_PATH_UNMODIFIED_TRANSFORM offset"); } }
namespace { namespace check_IK_BONE_BONE_PATH { using lc_type=IKBone; static_assert(__builtin_offsetof(lc_type, bone_path)==0, "Check IK_BONE_BONE_PATH offset"); } }
namespace { namespace check_MORPH_TARGET_VERTS_MODIFIED { using lc_type=MorphTarget; static_assert(__builtin_offsetof(lc_type, verts_modified)==184, "Check MORPH_TARGET_VERTS_MODIFIED offset"); } }
namespace { namespace check_MORPH_TARGET_TC_MODIFIED { using lc_type=MorphTarget; static_assert(__builtin_offsetof(lc_type, tc_modified)==376, "Check MORPH_TARGET_TC_MODIFIED offset"); } }
namespace { namespace check_MORPH_TARGET_OLD_WEIGHT { using lc_type=MorphTarget; static_assert(__builtin_offsetof(lc_type, old_weight)==76, "Check MORPH_TARGET_OLD_WEIGHT offset"); } }
namespace { namespace check_MORPH_TARGET_CHECKSUM { using lc_type=MorphTarget; static_assert(__builtin_offsetof(lc_type, checksum)==84, "Check MORPH_TARGET_CHECKSUM offset"); } }
namespace { namespace check_BULLET_OBJECT_OWNER_OBJECT { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, owner_object)==208, "Check BULLET_OBJECT_OWNER_OBJECT offset"); } }
namespace { namespace check_ANIMATION_EVENT_WHICH_BONE { using lc_type=AnimationEvent; static_assert(__builtin_offsetof(lc_type, which_bone)==0, "Check ANIMATION_EVENT_WHICH_BONE offset"); } }
namespace { namespace check_ANIMATION_EVENT_EVENT_STRING { using lc_type=AnimationEvent; static_assert(__builtin_offsetof(lc_type, event_string)==8, "Check ANIMATION_EVENT_EVENT_STRING offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const std::string, float>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PAIR_SECOND_6 { using lc_type=std::pair<const std::string, float>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_6 offset"); } }
namespace { namespace check_RIGGED_OBJECT_CHAR_ANIM_OVERRIDE { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, char_anim_override)==6232, "Check RIGGED_OBJECT_CHAR_ANIM_OVERRIDE offset"); } }
namespace { namespace check_RIGGED_OBJECT_CHAR_ANIM_FLAGS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, char_anim_flags)==6296, "Check RIGGED_OBJECT_CHAR_ANIM_FLAGS offset"); } }
namespace { namespace check_SCENE_GRAPH_PARTICLE_SYSTEM { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, particle_system)==256, "Check SCENE_GRAPH_PARTICLE_SYSTEM offset"); } }
namespace { namespace check_WEAP_ANIM_INFO_WEIGHT { using lc_type=WeapAnimInfo; static_assert(__builtin_offsetof(lc_type, weight)==8, "Check WEAP_ANIM_INFO_WEIGHT offset"); } }
namespace { namespace check_BLOOD_SURFACE_BLOOD_WORK_TEX { using lc_type=BloodSurface; static_assert(__builtin_offsetof(lc_type, blood_work_tex)==8, "Check BLOOD_SURFACE_BLOOD_WORK_TEX offset"); } }
namespace { namespace check_SCENE_GRAPH_DECAL_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, decal_objects_)==13312, "Check SCENE_GRAPH_DECAL_OBJECTS offset"); } }
namespace { namespace check_DECAL_OBJECT_DECAL_FILE_REF { using lc_type=DecalObject; static_assert(__builtin_offsetof(lc_type, decal_file_ref)==704, "Check DECAL_OBJECT_DECAL_FILE_REF offset"); } }
namespace { namespace check_DECAL_FILE_SPECIAL_TYPE { using lc_type=DecalFile; static_assert(__builtin_offsetof(lc_type, special_type)==152, "Check DECAL_FILE_SPECIAL_TYPE offset"); } }
namespace { namespace check_PHYSICS_BONE_COL_BULLET_OBJECT { using lc_type=PhysicsBone; static_assert(__builtin_offsetof(lc_type, col_bullet_object)==16, "Check PHYSICS_BONE_COL_BULLET_OBJECT offset"); } }
namespace { namespace check_BULLET_OBJECT_BODY { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, body)==152, "Check BULLET_OBJECT_BODY offset"); } }
namespace { namespace check_BULLET_OBJECT_SHAPE { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, shape)==160, "Check BULLET_OBJECT_SHAPE offset"); } }
namespace { namespace check_MODEL_CHECKSUM { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, checksum)==406, "Check MODEL_CHECKSUM offset"); } }
namespace { namespace check_PAIR_SECOND_7 { using lc_type=std::pair<const vec3, std::vector<int>>; static_assert(__builtin_offsetof(lc_type, second)==16, "Check PAIR_SECOND_7 offset"); } }
namespace { namespace check_PAIR_FIRST_2 { using lc_type=std::pair<int, int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_2 offset"); } }
namespace { namespace check_PAIR_SECOND_8 { using lc_type=std::pair<int, int>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_8 offset"); } }
namespace { namespace check_PAIR_FIRST_3 { using lc_type=std::pair<const std::pair<int, int>, std::pair<int, int>>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_3 offset"); } }
namespace { namespace check_PAIR_SECOND_9 { using lc_type=std::pair<const std::pair<int, int>, std::set<int>>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_9 offset"); } }
namespace { namespace check_PAIR_SECOND_10 { using lc_type=std::pair<const std::pair<int, int>, std::pair<int, int>>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_10 offset"); } }
namespace { namespace check_MODEL_TEX_COORDS2 { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, tex_coords2)==152, "Check MODEL_TEX_COORDS2 offset"); } }
namespace { namespace check_PAIR_SECOND_11 { using lc_type=std::pair<const int, int>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_11 offset"); } }
namespace { namespace check_PAIR_FIRST_4 { using lc_type=std::pair<const int, int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_4 offset"); } }
namespace { namespace check_MODEL_NORMALS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, normals)==32, "Check MODEL_NORMALS offset"); } }
namespace { namespace check_MODEL_TANGENTS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, tangents)==56, "Check MODEL_TANGENTS offset"); } }
namespace { namespace check_MODEL_BITANGENTS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, bitangents)==80, "Check MODEL_BITANGENTS offset"); } }
namespace { namespace check_ATTACHMENT_SLOT_POS { using lc_type=AttachmentSlot; static_assert(__builtin_offsetof(lc_type, pos)==0, "Check ATTACHMENT_SLOT_POS offset"); } }
namespace { namespace check_ATTACHMENT_SLOT_TYPE { using lc_type=AttachmentSlot; static_assert(__builtin_offsetof(lc_type, type)==12, "Check ATTACHMENT_SLOT_TYPE offset"); } }
namespace { namespace check_ATTACHMENT_SLOT_MIRRORED { using lc_type=AttachmentSlot; static_assert(__builtin_offsetof(lc_type, mirrored)==32, "Check ATTACHMENT_SLOT_MIRRORED offset"); } }
namespace { namespace check_ATTACHMENT_SLOT_ATTACHMENT_REF { using lc_type=AttachmentSlot; static_assert(__builtin_offsetof(lc_type, attachment_ref)==16, "Check ATTACHMENT_SLOT_ATTACHMENT_REF offset"); } }
namespace { namespace check_ATTACHMENT_MIRROR_ALLOWED { using lc_type=Attachment; static_assert(__builtin_offsetof(lc_type, mirror_allowed)==124, "Check ATTACHMENT_MIRROR_ALLOWED offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_CHAR_ID { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, char_id)==92, "Check ITEM_OBJECT_SCRIPT_READER_CHAR_ID offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_HOLDING { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, holding)==89, "Check ITEM_OBJECT_SCRIPT_READER_HOLDING offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, attachment_type)==96, "Check ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_MIRROR { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, attachment_mirror)==120, "Check ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_MIRROR offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_REF { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, attachment_ref)==104, "Check ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_REF offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_STUCK { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, stuck)==90, "Check ITEM_OBJECT_SCRIPT_READER_STUCK offset"); } }
namespace { namespace check_RIGGED_TRANSFORMED_VERTEX_GETTER_RIGGED_OBJECT { using lc_type=RiggedTransformedVertexGetter; static_assert(__builtin_offsetof(lc_type, rigged_object)==8, "Check RIGGED_TRANSFORMED_VERTEX_GETTER_RIGGED_OBJECT offset"); } }
static_assert(sizeof(VBORingContainer)==64 && alignof(VBORingContainer)<=alignof(long double), "Check VBORingContainer allocation");
static_assert(sizeof(VBORingContainer)==64, "Check vbo_ring_container delete");
static_assert(sizeof(BoneConnect)==72, "Check BoneConnect destruction");
static_assert(
    sizeof(AnimOutput)==376 &&
    __builtin_offsetof(AnimOutput,old_path)==240 &&
    sizeof(decltype(AnimOutput::old_path))==32 &&
    __builtin_offsetof(AnimOutput,weap_anim_info_map)==288 &&
    sizeof(decltype(AnimOutput::weap_anim_info_map))==48, "Check anim_output defaults");
static_assert(
    sizeof(LabeledColor)==48 &&
    __builtin_offsetof(LabeledColor,label)==0 &&
    std::is_same<decltype(LabeledColor::label),std::string>::value, "Check LabeledColor destruction");
static_assert(sizeof(LabeledColor)==48 && __builtin_offsetof(LabeledColor,label)==0 && sizeof(decltype(LabeledColor::label))==32, "Check labeled_color defaults");
static_assert(sizeof(MorphTarget)==496 && __builtin_offsetof(MorphTarget,name)==0 && sizeof(decltype(MorphTarget::name))==32, "Check morph_target defaults");
static_assert(
    sizeof(WOLFIRE_SIMPLIFY::SimplifyModelInput)==96 &&
    __builtin_offsetof(WOLFIRE_SIMPLIFY::SimplifyModelInput,vertices)==0 &&
    std::is_trivially_destructible<decltype(WOLFIRE_SIMPLIFY::SimplifyModelInput::vertices)::value_type>::value &&
    sizeof(decltype(WOLFIRE_SIMPLIFY::SimplifyModelInput::vertices))==24 &&
    alignof(decltype(WOLFIRE_SIMPLIFY::SimplifyModelInput::vertices)::value_type)<=alignof(long double) &&
    __builtin_offsetof(WOLFIRE_SIMPLIFY::SimplifyModelInput,tex_coords)==24 &&
    std::is_trivially_destructible<decltype(WOLFIRE_SIMPLIFY::SimplifyModelInput::tex_coords)::value_type>::value &&
    sizeof(decltype(WOLFIRE_SIMPLIFY::SimplifyModelInput::tex_coords))==24 &&
    alignof(decltype(WOLFIRE_SIMPLIFY::SimplifyModelInput::tex_coords)::value_type)<=alignof(long double) &&
    __builtin_offsetof(WOLFIRE_SIMPLIFY::SimplifyModelInput,old_vert_id)==48 &&
    std::is_trivially_destructible<decltype(WOLFIRE_SIMPLIFY::SimplifyModelInput::old_vert_id)::value_type>::value &&
    sizeof(decltype(WOLFIRE_SIMPLIFY::SimplifyModelInput::old_vert_id))==24 &&
    alignof(decltype(WOLFIRE_SIMPLIFY::SimplifyModelInput::old_vert_id)::value_type)<=alignof(long double) &&
    __builtin_offsetof(WOLFIRE_SIMPLIFY::SimplifyModelInput,old_tex_id)==72 &&
    std::is_trivially_destructible<decltype(WOLFIRE_SIMPLIFY::SimplifyModelInput::old_tex_id)::value_type>::value &&
    sizeof(decltype(WOLFIRE_SIMPLIFY::SimplifyModelInput::old_tex_id))==24 &&
    alignof(decltype(WOLFIRE_SIMPLIFY::SimplifyModelInput::old_tex_id)::value_type)<=alignof(long double), "Check WOLFIRE_SIMPLIFY::SimplifyModelInput destruction");
static_assert(sizeof(WOLFIRE_SIMPLIFY::SimplifyModelInput)==96, "Check simplify_model_input defaults");
static_assert(
    sizeof(AnimInput)==56 &&
    __builtin_offsetof(AnimInput,retarget_new)==24 &&
    std::is_same<decltype(AnimInput::retarget_new),std::string>::value, "Check AnimInput destruction");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<BoneInfo>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<MorphTarget *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<std::vector<int> *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<vec3>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<vec4>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::map<std::pair<int, int>, std::pair<int, int>>) == 48, "container ABI");
static_assert(sizeof(std::map<std::pair<int, int>, std::set<int>>) == 48, "container ABI");
static_assert(sizeof(std::map<std::string, MorphTarget *>) == 48, "container ABI");
static_assert(sizeof(std::map<vec3, std::vector<int>>) == 48, "container ABI");
static_assert(sizeof(std::vector<AssetRef<Item>>) == 24, "container ABI");
static_assert(sizeof(std::vector<BoneInfo>) == 24, "container ABI");
static_assert(sizeof(std::vector<MorphTarget *>) == 24, "container ABI");
static_assert(sizeof(std::vector<mat4>) == 24, "container ABI");
static_assert(sizeof(std::vector<vec3>) == 24, "container ABI");
static_assert(sizeof(std::vector<vec4>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(BoneInfo)==8, "Rust element width");
static_assert(sizeof(LabeledColor)==48, "Rust element width");
static_assert(sizeof(MorphTarget)==496, "Rust element width");
static_assert(sizeof(MorphTarget *) == 8, "Element size for MorphTarget *");
static_assert(sizeof(NetworkBone)==64, "Rust element width");
static_assert(sizeof(mat4) == 64, "Element size for mat4");
static_assert(sizeof(std::list<WOLFIRE_SIMPLIFY::ParentRecord>)==24, "Rust element width");
static_assert(sizeof(std::map<int, int>)==48, "Rust element width");
static_assert(sizeof(std::set<int>)==48, "Rust element width");
static_assert(sizeof(std::vector<int> *)==8, "Rust element width");
static_assert(sizeof(vec2) == 8, "Element size for vec2");
static_assert(sizeof(vec3) == 12, "Element size for vec3");
static_assert(sizeof(vec4) == 16, "Element size for vec4");

#include "tree_node.h"
static_assert(sizeof(mat4)==64,"Engine record layout");
static_assert(sizeof(lc::TreeLayout<std::map<vec3, std::vector<int>>>::Node)==72 && sizeof(lc::TreeLayout<std::map<vec3, std::vector<int>>>::Value)==40 && __builtin_offsetof(lc::TreeLayout<std::map<vec3, std::vector<int>>>::Value,second)==16, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::map<std::pair<int, int>, std::pair<int, int>>>::Node)==48 && sizeof(lc::TreeLayout<std::map<std::pair<int, int>, std::pair<int, int>>>::Value)==16 && __builtin_offsetof(lc::TreeLayout<std::map<std::pair<int, int>, std::pair<int, int>>>::Value,second)==8, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::map<std::pair<int, int>, std::set<int>>>::Node)==88 && sizeof(lc::TreeLayout<std::map<std::pair<int, int>, std::set<int>>>::Value)==56 && __builtin_offsetof(lc::TreeLayout<std::map<std::pair<int, int>, std::set<int>>>::Value,second)==8, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::set<BulletObject *>>::Node)==40 && sizeof(lc::TreeLayout<std::set<BulletObject *>>::Value)==8, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::set<int>>::Node)==40 && sizeof(lc::TreeLayout<std::set<int>>::Value)==4, "Rust Tree node");

static_assert(sizeof(WOLFIRE_SIMPLIFY::ParentRecord)==8, "Rust element width");
static_assert(sizeof(AttachedItem)==224, "Rust element width");

static_assert(sizeof(MorphTarget *)==8, "Rust element width");
static_assert(sizeof(vec3)==12,"point ABI");
static_assert(sizeof(std::unique_ptr<BulletWorld>)==1*sizeof(void*),"deleter layout");

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(resources, animation_get_matrices, Animation, &Animation::GetMatrices, LichField::none, LichField::scalar, LichField::address, LichField::address);

static_assert(sizeof(BoneInfo) == 8 && std::is_trivially_copyable<BoneInfo>::value, "Rust value assignment");
static_assert(sizeof(BoneTransform) == 28 && offsetof(BoneTransform, origin) == 16, "Rust bone transform");

static_assert(__builtin_offsetof(AnimationClient, retarget_new) == 2752, "Check ANIMATION_CLIENT_RETARGET_NEW view");

static_assert(sizeof(std::vector<std::list<WOLFIRE_SIMPLIFY::ParentRecord>>[5]) == 120, "Rust construction layout");
static_assert(sizeof(vec4) == 16 && sizeof(quaternion) == 16, "Rust construction layout");

// Defining this key method here makes the SDK emit the embedded sampler's
// virtual table and RTTI. Vertex evaluation lives in the Rust object.

static_assert(sizeof(WOLFIRE_SIMPLIFY::MorphModel)==192 && sizeof(WOLFIRE_SIMPLIFY::SimplifyModel)==144 && sizeof(std::vector<int>)==24 && sizeof(std::vector<float>)==24, "Rust fixed array layout");

static_assert(sizeof(RiggedObject) == 7216 && _rigged_object == 30, "Rust RiggedObject");

static_assert(__builtin_offsetof(RiggedObject, soft_ik_bones)==2712 &&
             __builtin_offsetof(RiggedObject, last_decal)==6512 &&
             __builtin_offsetof(RiggedObject, transformed_vertex_getter_)==7176 &&
             sizeof(SoftIKBone)==104 && __builtin_offsetof(SoftIKBone,extra)==80 &&
             sizeof(NetworkBone)==64 && sizeof(WeapAnimInfo)==104 &&
             sizeof(KeyWeight)==8 && sizeof(LipSyncFileReader)==152 &&
             sizeof(VBORingContainer)==64 && sizeof(CachedSkeletonInfo)==24, "rig storage");
