// ABI storage, native library calls and class dispatch for Objects/itemobject.
// Game logic lives in ../src/objects/itemobject.rs.
#include <cstdarg>
#include <type_traits>
using LichVaElement=std::remove_extent<std::va_list>::type;
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: itemobject.cpp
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
#include "itemobject.h"

#include <Graphics/shaders.h>
#include <Graphics/models.h>
#include <Graphics/sky.h>
#include <Graphics/particles.h>
#include <Graphics/camera.h>
#include <Graphics/temporal.h>
#include <Graphics/pxdebugdraw.h>
#include <Graphics/flares.h>

#include <Objects/itemobjectscriptreader.h>
#include <Objects/movementobject.h>
#include <Objects/lightvolume.h>
#include <Objects/group.h>

#include <Physics/bulletworld.h>
#include <Physics/bulletobject.h>

#include <Internal/timer.h>
#include <Internal/profiler.h>
#include <Internal/common.h>

#include <Math/vec4math.h>
#include <Math/vec3math.h>

#include <Scripting/angelscript/ascontext.h>
#include <Main/scenegraph.h>
#include <Main/engine.h>
#include <XML/level_loader.h>
#include <Asset/Asset/material.h>
#include <Sound/sound.h>
#include <Utility/compiler_macros.h>
#include <Logging/logdata.h>
#include <Threading/sdl_wrapper.h>
#include <Online/online.h>

#if defined(__GNUC__)
#pragma GCC diagnostic push
#pragma GCC diagnostic ignored "-Woverloaded-virtual"
#endif

#include <btBulletDynamicsCommon.h>

#if defined(__GNUC__)
#pragma GCC diagnostic pop
#endif

//-----------------------------------------------------------------------------
// Functions
//-----------------------------------------------------------------------------

extern bool g_simple_shadows;
extern bool g_level_shadows;
extern char* global_shader_suffix;
extern bool g_no_decals;
extern Timer game_timer;
extern bool g_no_reflection_capture;

extern bool g_debug_runtime_disable_item_object_draw;
extern bool g_debug_runtime_disable_item_object_draw_depth_map;
extern bool g_debug_runtime_disable_item_object_pre_draw_frame;

// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
namespace {
static_assert(sizeof(mat4) == 64 && sizeof(vec3) == 12 && sizeof(quaternion) == 16,
              "Review item geometry ABI");
} // namespace



// The glint that runs along a blade now and then. Its flare starts as a
// "distant" one at full strength (a sun): this keeps it hidden between glints

const bool _debug_draw_collision = false;

// Overgrowth Online: held, sheathed or stuck in a character that is hidden
// (MovementObject::visible: the guests in co-op cutscenes)

namespace {
static const int _AS_collectable = _collectable;
static const int _AS_misc = _misc;
static const int _AS_weapon = _weapon;
static const int _AS_item_no_type = _item_no_type;

/*
const std::string & GetPath(ItemObject* io) {
    return io->item_ref()->path_;
}
*/

/*
bool HasAnimBlend(ItemObject* io, const std::string &anim) {
    return io->item_ref()->HasAnimBlend(anim);
}

const std::string &GetAnimBlend(ItemObject* io, const std::string &anim)
{
    return io->item_ref()->GetAnimBlend(anim);
}
*/

}  // namespace

namespace { namespace check_ITEM_OBJECT_BULLET_OBJECT { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, bullet_object_)==3440, "Check ITEM_OBJECT_BULLET_OBJECT offset"); } }
namespace { namespace check_ITEM_OBJECT_ITEM_REF { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, item_ref_)==3368, "Check ITEM_OBJECT_ITEM_REF offset"); } }
namespace { namespace check_ITEM_OBJECT_STUCK_IN_ENVIRONMENT { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, stuck_in_environment_)==3576, "Check ITEM_OBJECT_STUCK_IN_ENVIRONMENT offset"); } }
namespace { namespace check_ITEM_OBJECT_THROWN { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, thrown_)==916, "Check ITEM_OBJECT_THROWN offset"); } }
namespace { namespace check_OBJECT_SCENEGRAPH { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, scenegraph_)==344, "Check OBJECT_SCENEGRAPH offset"); } }
namespace { namespace check_ITEM_OBJECT_OLD_LIN_VEL { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, old_lin_vel_)==3552, "Check ITEM_OBJECT_OLD_LIN_VEL offset"); } }
namespace { namespace check_COLLIDE_INFO_NORMAL { using lc_type=CollideInfo; static_assert(__builtin_offsetof(lc_type, normal)==0, "Check COLLIDE_INFO_NORMAL offset"); } }
namespace { namespace check_COLLIDE_INFO_TRUE_IMPACT { using lc_type=CollideInfo; static_assert(__builtin_offsetof(lc_type, true_impact)==12, "Check COLLIDE_INFO_TRUE_IMPACT offset"); } }
namespace { namespace check_ITEM_OBJECT_IMPACT_SOUND_DELAY { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, impact_sound_delay_)==3416, "Check ITEM_OBJECT_IMPACT_SOUND_DELAY offset"); } }
namespace { namespace check_MATERIAL_PARTICLE_PARTICLE_PATH { using lc_type=MaterialParticle; static_assert(__builtin_offsetof(lc_type, particle_path)==0, "Check MATERIAL_PARTICLE_PARTICLE_PATH offset"); } }
namespace { namespace check_SCENE_GRAPH_PARTICLE_SYSTEM { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, particle_system)==256, "Check SCENE_GRAPH_PARTICLE_SYSTEM offset"); } }
namespace { namespace check_MATERIAL_EVENT_SOUNDGROUP { using lc_type=MaterialEvent; static_assert(__builtin_offsetof(lc_type, soundgroup)==8, "Check MATERIAL_EVENT_SOUNDGROUP offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_GAIN { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, gain)==24, "Check SOUND_GROUP_PLAY_INFO_GAIN offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_PITCH_SHIFT { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, pitch_shift)==36, "Check SOUND_GROUP_PLAY_INFO_PITCH_SHIFT offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_PLAY_PAST_TICK { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, play_past_tick)==200, "Check SOUND_GROUP_PLAY_INFO_PLAY_PAST_TICK offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_OCCLUSION_POSITION { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, occlusion_position)==12, "Check SOUND_GROUP_PLAY_INFO_OCCLUSION_POSITION offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_MAX_GAIN { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, max_gain)==28, "Check SOUND_GROUP_PLAY_INFO_MAX_GAIN offset"); } }
namespace { namespace check_MATERIAL_EVENT_ATTACHED { using lc_type=MaterialEvent; static_assert(__builtin_offsetof(lc_type, attached)==40, "Check MATERIAL_EVENT_ATTACHED offset"); } }
namespace { namespace check_ITEM_OBJECT_ATTACHED_SOUNDS { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, attached_sounds_)==3392, "Check ITEM_OBJECT_ATTACHED_SOUNDS offset"); } }
namespace { namespace check_SOUND_GROUP_PLAY_INFO_FILTER_INFO { using lc_type=SoundGroupPlayInfo; static_assert(__builtin_offsetof(lc_type, filter_info)==152, "Check SOUND_GROUP_PLAY_INFO_FILTER_INFO offset"); } }
namespace { namespace check_FILTER_INFO_PATH { using lc_type=FilterInfo; static_assert(__builtin_offsetof(lc_type, path)==0, "Check FILTER_INFO_PATH offset"); } }
namespace { namespace check_FILTER_INFO_TYPE { using lc_type=FilterInfo; static_assert(__builtin_offsetof(lc_type, type)==36, "Check FILTER_INFO_TYPE offset"); } }
namespace { namespace check_SCENE_GRAPH_BULLET_WORLD { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, bullet_world_)==33400, "Check SCENE_GRAPH_BULLET_WORLD offset"); } }
namespace { namespace check_ITEM_OBJECT_OFC { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, ofc_)==3352, "Check ITEM_OBJECT_OFC offset"); } }
namespace { namespace check_OBJECT_FILE_MODEL_NAME { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, model_name)==56, "Check OBJECT_FILE_MODEL_NAME offset"); } }
namespace { namespace check_ITEM_OBJECT_DISPLAY_PHYS_OFFSET { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, display_phys_offset_)==3468, "Check ITEM_OBJECT_DISPLAY_PHYS_OFFSET offset"); } }
namespace { namespace check_BULLET_OBJECT_KEEP_HISTORY { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, keep_history)==229, "Check BULLET_OBJECT_KEEP_HISTORY offset"); } }
namespace { namespace check_ITEM_OBJECT_MODEL_ID { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, model_id_)==3348, "Check ITEM_OBJECT_MODEL_ID offset"); } }
namespace { namespace check_ITEM_OBJECT_PHYS_OFFSET { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, phys_offset_)==3456, "Check ITEM_OBJECT_PHYS_OFFSET offset"); } }
namespace { namespace check_MODEL_OLD_CENTER { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, old_center)==624, "Check MODEL_OLD_CENTER offset"); } }
namespace { namespace check_BULLET_OBJECT_OWNER_OBJECT { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, owner_object)==208, "Check BULLET_OBJECT_OWNER_OBJECT offset"); } }
namespace { namespace check_BULLET_OBJECT_BODY { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, body)==152, "Check BULLET_OBJECT_BODY offset"); } }
namespace { namespace check_SCENE_GRAPH_ABSTRACT_BULLET_WORLD { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, abstract_bullet_world_)==33408, "Check SCENE_GRAPH_ABSTRACT_BULLET_WORLD offset"); } }
namespace { namespace check_ITEM_OBJECT_ABSTRACT_BULLET_OBJECT { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, abstract_bullet_object_)==3448, "Check ITEM_OBJECT_ABSTRACT_BULLET_OBJECT offset"); } }
namespace { namespace check_OBJECT_UPDATE_LIST_ENTRY { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, update_list_entry)==232, "Check OBJECT_UPDATE_LIST_ENTRY offset"); } }
namespace { namespace check_SCENE_GRAPH_FLARES { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, flares)==56, "Check SCENE_GRAPH_FLARES offset"); } }
namespace { namespace check_ITEM_OBJECT_FLARE { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, flare_)==3680, "Check ITEM_OBJECT_FLARE offset"); } }
namespace { namespace check_MODEL_MIN_COORDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, min_coords)==368, "Check MODEL_MIN_COORDS offset"); } }
namespace { namespace check_MODEL_MAX_COORDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, max_coords)==380, "Check MODEL_MAX_COORDS offset"); } }
namespace { namespace check_OBJECT_BOX { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, box_)==64, "Check OBJECT_BOX offset"); } }
namespace { namespace check_BOX_CENTER { using lc_type=Box; static_assert(__builtin_offsetof(lc_type, center)==0, "Check BOX_CENTER offset"); } }
namespace { namespace check_BOX_DIMS { using lc_type=Box; static_assert(__builtin_offsetof(lc_type, dims)==12, "Check BOX_DIMS offset"); } }
namespace { namespace check_MODEL_VERTICES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, vertices)==8, "Check MODEL_VERTICES offset"); } }
namespace { namespace check_ITEM_OBJECT_LAST_HELD_CHAR_ID { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, last_held_char_id_)==656, "Check ITEM_OBJECT_LAST_HELD_CHAR_ID offset"); } }
namespace { namespace check_ITEM_OBJECT_ACTIVE_TIME { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, active_time_)==920, "Check ITEM_OBJECT_ACTIVE_TIME offset"); } }
namespace { namespace check_ITEM_OBJECT_SUN_RAY_CLEAR { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, sun_ray_clear_)==924, "Check ITEM_OBJECT_SUN_RAY_CLEAR offset"); } }
namespace { namespace check_ITEM_OBJECT_NEW_CLEAR { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, new_clear_)==928, "Check ITEM_OBJECT_NEW_CLEAR offset"); } }
namespace { namespace check_ITEM_OBJECT_SHADOW_GROUP_ID { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, shadow_group_id_)==1144, "Check ITEM_OBJECT_SHADOW_GROUP_ID offset"); } }
namespace { namespace check_ITEM_OBJECT_WHOOSH_SOUND_HANDLE { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, whoosh_sound_handle_)==3384, "Check ITEM_OBJECT_WHOOSH_SOUND_HANDLE offset"); } }
namespace { namespace check_ITEM_OBJECT_WHOOSH_SOUND_DELAY { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, whoosh_sound_delay_)==3420, "Check ITEM_OBJECT_WHOOSH_SOUND_DELAY offset"); } }
namespace { namespace check_ITEM_OBJECT_WHOOSH_VOLUME { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, whoosh_volume_)==3424, "Check ITEM_OBJECT_WHOOSH_VOLUME offset"); } }
namespace { namespace check_ITEM_OBJECT_WHOOSH_PITCH { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, whoosh_pitch_)==3428, "Check ITEM_OBJECT_WHOOSH_PITCH offset"); } }
namespace { namespace check_ITEM_OBJECT_USING_PHYSICS { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, using_physics_)==3432, "Check ITEM_OBJECT_USING_PHYSICS offset"); } }
namespace { namespace check_ITEM_OBJECT_INTERP_COUNT { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, interp_count_)==3480, "Check ITEM_OBJECT_INTERP_COUNT offset"); } }
namespace { namespace check_ITEM_OBJECT_INTERP_PERIOD { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, interp_period_)==3484, "Check ITEM_OBJECT_INTERP_PERIOD offset"); } }
namespace { namespace check_ITEM_OBJECT_STICKING_COLLISION_OCCURED { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, sticking_collision_occured_)==3577, "Check ITEM_OBJECT_STICKING_COLLISION_OCCURED offset"); } }
namespace { namespace check_ITEM_OBJECT_FLASHING { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, flashing_)==3688, "Check ITEM_OBJECT_FLASHING offset"); } }
namespace { namespace check_ITEM_OBJECT_FLASH_PROGRESS { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, flash_progress_)==3692, "Check ITEM_OBJECT_FLASH_PROGRESS offset"); } }
namespace { namespace check_ITEM_OBJECT_FLASH_DELAY { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, flash_delay_)==3696, "Check ITEM_OBJECT_FLASH_DELAY offset"); } }
namespace { namespace check_ITEM_OBJECT_CHAR_IMPACT_DELAY { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, char_impact_delay_)==3728, "Check ITEM_OBJECT_CHAR_IMPACT_DELAY offset"); } }
namespace { namespace check_OBJECT_CREATED_ON_THE_FLY { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, created_on_the_fly)==225, "Check OBJECT_CREATED_ON_THE_FLY offset"); } }
namespace { namespace check_OBJECT_PERMISSION_FLAGS { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, permission_flags)==40, "Check OBJECT_PERMISSION_FLAGS offset"); } }
namespace { namespace check_ITEM_OBJECT_BATCH { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, batch_)==1176, "Check ITEM_OBJECT_BATCH offset"); } }
namespace { namespace check_DRAW_BATCH_GL_STATE { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, gl_state)==660, "Check DRAW_BATCH_GL_STATE offset"); } }
namespace { namespace check_GL_STATE_DEPTH_TEST { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_test)==0, "Check GL_STATE_DEPTH_TEST offset"); } }
namespace { namespace check_GL_STATE_CULL_FACE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, cull_face)==1, "Check GL_STATE_CULL_FACE offset"); } }
namespace { namespace check_GL_STATE_DEPTH_WRITE { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, depth_write)==3, "Check GL_STATE_DEPTH_WRITE offset"); } }
namespace { namespace check_GL_STATE_BLEND { using lc_type=GLState; static_assert(__builtin_offsetof(lc_type, blend)==2, "Check GL_STATE_BLEND offset"); } }
namespace { namespace check_ITEM_OBJECT_DEPTH_BATCH { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, depth_batch_)==2256, "Check ITEM_OBJECT_DEPTH_BATCH offset"); } }
namespace { namespace check_DRAW_BATCH_USE_CAM_POS { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, use_cam_pos)==656, "Check DRAW_BATCH_USE_CAM_POS offset"); } }
namespace { namespace check_DRAW_BATCH_USE_LIGHT { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, use_light)==658, "Check DRAW_BATCH_USE_LIGHT offset"); } }
namespace { namespace check_DRAW_BATCH_TEXTURE_REF { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, texture_ref)==920, "Check DRAW_BATCH_TEXTURE_REF offset"); } }
namespace { namespace check_ITEM_OBJECT_TEXTURE_SPATTERDECAL { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, texture_spatterdecal_)==3736, "Check ITEM_OBJECT_TEXTURE_SPATTERDECAL offset"); } }
namespace { namespace check_ITEM_OBJECT_BLOOD_SURFACE { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, blood_surface_)==960, "Check ITEM_OBJECT_BLOOD_SURFACE offset"); } }
namespace { namespace check_OBJECT_ENABLED { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, enabled_)==45, "Check OBJECT_ENABLED offset"); } }
namespace { namespace check_FLARE_VISIBLE_MULT { using lc_type=Flare; static_assert(__builtin_offsetof(lc_type, visible_mult)==96, "Check FLARE_VISIBLE_MULT offset"); } }
namespace { namespace check_FLARE_POSITION { using lc_type=Flare; static_assert(__builtin_offsetof(lc_type, position)==24, "Check FLARE_POSITION offset"); } }
namespace { namespace check_FLARE_SIZE_MULT { using lc_type=Flare; static_assert(__builtin_offsetof(lc_type, size_mult)==92, "Check FLARE_SIZE_MULT offset"); } }
namespace { namespace check_FLARE_DISTANT { using lc_type=Flare; static_assert(__builtin_offsetof(lc_type, distant)==56, "Check FLARE_DISTANT offset"); } }
namespace { namespace check_FLARE_COLOR { using lc_type=Flare; static_assert(__builtin_offsetof(lc_type, color)==68, "Check FLARE_COLOR offset"); } }
namespace { namespace check_ITEM_OBJECT_NETWORK_ITEM_BUFFER { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, network_item_buffer_)==3784, "Check ITEM_OBJECT_NETWORK_ITEM_BUFFER offset"); } }
namespace { namespace check_ITEM_OBJECT_HAVE_NETWORK_ITEM_FRAME { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, have_network_item_frame_)==4248, "Check ITEM_OBJECT_HAVE_NETWORK_ITEM_FRAME offset"); } }
namespace { namespace check_ITEM_OBJECT_NETWORK_ITEM_LAST_SRC { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, network_item_last_src_)==4252, "Check ITEM_OBJECT_NETWORK_ITEM_LAST_SRC offset"); } }
namespace { namespace check_ITEM_OBJECT_NETWORK_ITEM_LAST_POSITION { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, network_item_last_position_)==4256, "Check ITEM_OBJECT_NETWORK_ITEM_LAST_POSITION offset"); } }
namespace { namespace check_FRAME_SRC_MS { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, src_ms)==4, "Check FRAME_SRC_MS offset"); } }
namespace { namespace check_FRAME_POSITION { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, position)==12, "Check FRAME_POSITION offset"); } }
namespace { namespace check_FRAME_VELOCITY { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, velocity)==24, "Check FRAME_VELOCITY offset"); } }
namespace { namespace check_FRAME_BONES { using lc_type=CharSnapshot::Frame; static_assert(__builtin_offsetof(lc_type, bones)==48, "Check FRAME_BONES offset"); } }
namespace { namespace check_BONE_TRANSLATION { using lc_type=CharSnapshot::Bone; static_assert(__builtin_offsetof(lc_type, translation)==16, "Check BONE_TRANSLATION offset"); } }
namespace { namespace check_BONE_ROTATION { using lc_type=CharSnapshot::Bone; static_assert(__builtin_offsetof(lc_type, rotation)==0, "Check BONE_ROTATION offset"); } }
namespace { namespace check_ITEM_OBJECT_TRANSFORM { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, transform)==672, "Check ITEM_OBJECT_TRANSFORM offset"); } }
namespace { namespace check_ITEM_OBJECT_OLD_ANG_VEL { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, old_ang_vel_)==3564, "Check ITEM_OBJECT_OLD_ANG_VEL offset"); } }
namespace { namespace check_ITEM_OBJECT_STUCK_POS { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, stuck_pos_)==3580, "Check ITEM_OBJECT_STUCK_POS offset"); } }
namespace { namespace check_ITEM_OBJECT_STUCK_VERT { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, stuck_vert_)==3592, "Check ITEM_OBJECT_STUCK_VERT offset"); } }
namespace { namespace check_ITEM_OBJECT_STUCK_COLLIDE_INFO { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, stuck_collide_info_)==3660, "Check ITEM_OBJECT_STUCK_COLLIDE_INFO offset"); } }
namespace { namespace check_ITEM_OBJECT_OLD_TRANSFORM { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, old_transform_)==3488, "Check ITEM_OBJECT_OLD_TRANSFORM offset"); } }
namespace { namespace check_MODEL_VBO_LOADED { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, vbo_loaded)==404, "Check MODEL_VBO_LOADED offset"); } }
namespace { namespace check_MODEL_VBO_VERTICES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_vertices)==408, "Check MODEL_VBO_VERTICES offset"); } }
namespace { namespace check_MODEL_VBO_TEX_COORDS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_tex_coords)==488, "Check MODEL_VBO_TEX_COORDS offset"); } }
namespace { namespace check_MODEL_VBO_NORMALS { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_normals)==428, "Check MODEL_VBO_NORMALS offset"); } }
namespace { namespace check_MODEL_VBO_FACES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, VBO_faces)==548, "Check MODEL_VBO_FACES offset"); } }
namespace { namespace check_MODEL_FACES { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, faces)==200, "Check MODEL_FACES offset"); } }
namespace { namespace check_SCENE_GRAPH_SKY { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, sky)==48, "Check SCENE_GRAPH_SKY offset"); } }
namespace { namespace check_ITEM_OBJECT_LAST_SUN_CHECKED { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, last_sun_checked_)==932, "Check ITEM_OBJECT_LAST_SUN_CHECKED offset"); } }
namespace { namespace check_SCENE_GRAPH_PRIMARY_LIGHT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, primary_light)==0, "Check SCENE_GRAPH_PRIMARY_LIGHT offset"); } }
namespace { namespace check_SCENE_LIGHT_POS { using lc_type=SceneLight; static_assert(__builtin_offsetof(lc_type, pos)==0, "Check SCENE_LIGHT_POS offset"); } }
namespace { namespace check_TIMER_UPDATES_SINCE_LAST_FRAME { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, updates_since_last_frame)==28, "Check TIMER_UPDATES_SINCE_LAST_FRAME offset"); } }
namespace { namespace check_ITEM_OBJECT_READERS { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, readers_)==3704, "Check ITEM_OBJECT_READERS offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_HOLDING { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, holding)==89, "Check ITEM_OBJECT_SCRIPT_READER_HOLDING offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_STUCK { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, stuck)==90, "Check ITEM_OBJECT_SCRIPT_READER_STUCK offset"); } }
namespace { namespace check_OBJECT_OBJ_FILE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, obj_file)==144, "Check OBJECT_OBJ_FILE offset"); } }
namespace { namespace check_ITEM_OBJECT_COLOR_TINT_COMPONENT { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, color_tint_component_)==880, "Check ITEM_OBJECT_COLOR_TINT_COMPONENT offset"); } }
namespace { namespace check_ITEM_OBJECT_STUCK_TRANSFORM { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, stuck_transform_)==3596, "Check ITEM_OBJECT_STUCK_TRANSFORM offset"); } }
namespace { namespace check_MODEL_AUX { using lc_type=Model; static_assert(__builtin_offsetof(lc_type, aux)==176, "Check MODEL_AUX offset"); } }
namespace { namespace check_CONTACT_INFO_CALLBACK_CONTACT_INFO { using lc_type=ContactInfoCallback; static_assert(__builtin_offsetof(lc_type, contact_info)==24, "Check CONTACT_INFO_CALLBACK_CONTACT_INFO offset"); } }
namespace { namespace check_CONTACT_INFO_OBJECT { using lc_type=ContactInfo; static_assert(__builtin_offsetof(lc_type, object)==0, "Check CONTACT_INFO_OBJECT offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_CONSTRAINT { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, constraint)==16, "Check ITEM_OBJECT_SCRIPT_READER_CONSTRAINT offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_CHAR_ID { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, char_id)==92, "Check ITEM_OBJECT_SCRIPT_READER_CHAR_ID offset"); } }
namespace { namespace check_GRAPHICS_CONFIG { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, config_)==100, "Check GRAPHICS_CONFIG offset"); } }
namespace { namespace check_ITEM_OBJECT_STATE { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, state_)==912, "Check ITEM_OBJECT_STATE offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NETWORK_PROXY { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, network_proxy)==1584, "Check MOVEMENT_OBJECT_NETWORK_PROXY offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_VISIBLE { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, visible)==1216, "Check MOVEMENT_OBJECT_VISIBLE offset"); } }
namespace { namespace check_ITEM_OBJECT_USE_TANGENT { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, use_tangent_)==873, "Check ITEM_OBJECT_USE_TANGENT offset"); } }
namespace { namespace check_GRAPHICS_STATIC_SHADOW_DEPTH_REF { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, static_shadow_depth_ref)==300, "Check GRAPHICS_STATIC_SHADOW_DEPTH_REF offset"); } }
namespace { namespace check_GRAPHICS_CASCADE_SHADOW_DEPTH_REF { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, cascade_shadow_depth_ref)==304, "Check GRAPHICS_CASCADE_SHADOW_DEPTH_REF offset"); } }
namespace { namespace check_DRAW_BATCH_SHADER_ID { using lc_type=DrawBatch; static_assert(__builtin_offsetof(lc_type, shader_id)==916, "Check DRAW_BATCH_SHADER_ID offset"); } }
namespace { namespace check_BLOOD_SURFACE_BLOOD_TEX { using lc_type=BloodSurface; static_assert(__builtin_offsetof(lc_type, blood_tex)==4, "Check BLOOD_SURFACE_BLOOD_TEX offset"); } }
namespace { namespace check_COLOR_TINT_COMPONENT_TINT { using lc_type=ColorTintComponent; static_assert(__builtin_offsetof(lc_type, tint_)==12, "Check COLOR_TINT_COMPONENT_TINT offset"); } }
namespace { namespace check_SCENE_GRAPH_HAZE_MULT { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, haze_mult)==704, "Check SCENE_GRAPH_HAZE_MULT offset"); } }
namespace { namespace check_CAMERA_BIAS_MATRIX { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, biasMatrix)==1168, "Check CAMERA_BIAS_MATRIX offset"); } }
namespace { namespace check_GRAPHICS_CASCADE_SHADOW_MAT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, cascade_shadow_mat)==652, "Check GRAPHICS_CASCADE_SHADOW_MAT offset"); } }
namespace { namespace check_GRAPHICS_SIMPLE_SHADOW_MAT { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, simple_shadow_mat)==908, "Check GRAPHICS_SIMPLE_SHADOW_MAT offset"); } }
namespace { namespace check_SCENE_GRAPH_LIGHT_PROBE_COLLECTION { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, light_probe_collection)==272, "Check SCENE_GRAPH_LIGHT_PROBE_COLLECTION offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_LIGHT_PROBE_TEXTURE_BUFFER { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, light_probe_texture_buffer)==136, "Check LIGHT_PROBE_COLLECTION_LIGHT_PROBE_TEXTURE_BUFFER offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_GRID_LOOKUP { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, grid_lookup)==224, "Check LIGHT_PROBE_COLLECTION_GRID_LOOKUP offset"); } }
namespace { namespace check_GRID_LOOKUP_BOUNDS { using lc_type=GridLookup; static_assert(__builtin_offsetof(lc_type, bounds)==0, "Check GRID_LOOKUP_BOUNDS offset"); } }
namespace { namespace check_GRID_LOOKUP_SUBDIVISIONS { using lc_type=GridLookup; static_assert(__builtin_offsetof(lc_type, subdivisions)==24, "Check GRID_LOOKUP_SUBDIVISIONS offset"); } }
namespace { namespace check_SCENE_GRAPH_REF_CAP_MATRIX { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, ref_cap_matrix)==616, "Check SCENE_GRAPH_REF_CAP_MATRIX offset"); } }
namespace { namespace check_SCENE_GRAPH_REF_CAP_MATRIX_INVERSE { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, ref_cap_matrix_inverse)==640, "Check SCENE_GRAPH_REF_CAP_MATRIX_INVERSE offset"); } }
namespace { namespace check_SCENE_GRAPH_LIGHT_VOLUME_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, light_volume_objects_)==13528, "Check SCENE_GRAPH_LIGHT_VOLUME_OBJECTS offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, light_volume_enabled)==292, "Check LIGHT_PROBE_COLLECTION_LIGHT_VOLUME_ENABLED offset"); } }
namespace { namespace check_LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX { using lc_type=LightProbeCollection; static_assert(__builtin_offsetof(lc_type, ambient_3d_tex)==4, "Check LIGHT_PROBE_COLLECTION_AMBIENT_3D_TEX offset"); } }
namespace { namespace check_SCENE_GRAPH_CUBEMAPS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, cubemaps)==664, "Check SCENE_GRAPH_CUBEMAPS offset"); } }
namespace { namespace check_ITEM_OBJECT_TAA_TRANSFORM_FRAME { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, taa_transform_frame_)==864, "Check ITEM_OBJECT_TAA_TRANSFORM_FRAME offset"); } }
namespace { namespace check_ITEM_OBJECT_TAA_HAVE_PREV { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, taa_have_prev_)==872, "Check ITEM_OBJECT_TAA_HAVE_PREV offset"); } }
namespace { namespace check_ITEM_OBJECT_TAA_TRANSFORMS { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, taa_transforms_)==736, "Check ITEM_OBJECT_TAA_TRANSFORMS offset"); } }
namespace { namespace check_BULLET_OBJECT_TRANSFORM { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, transform)==0, "Check BULLET_OBJECT_TRANSFORM offset"); } }
namespace { namespace check_BULLET_OBJECT_OLD_TRANSFORM { using lc_type=BulletObject; static_assert(__builtin_offsetof(lc_type, old_transform)==64, "Check BULLET_OBJECT_OLD_TRANSFORM offset"); } }
namespace { namespace check_TIMER_GAME_TIME { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, game_time)==16, "Check TIMER_GAME_TIME offset"); } }
namespace { namespace check_OBJECT_SP { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, sp)==360, "Check OBJECT_SP offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELDS { using lc_type=EntityDescription; static_assert(__builtin_offsetof(lc_type, fields)==24, "Check ENTITY_DESCRIPTION_FIELDS offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_TYPE { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, type)==0, "Check ENTITY_DESCRIPTION_FIELD_TYPE offset"); } }
namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }
namespace { namespace check_COLOR_TINT_COMPONENT_OVERBRIGHT { using lc_type=ColorTintComponent; static_assert(__builtin_offsetof(lc_type, overbright_)==24, "Check COLOR_TINT_COMPONENT_OVERBRIGHT offset"); } }
namespace { namespace check_ITEM_OBJECT_TEXTURES { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, textures_)==1152, "Check ITEM_OBJECT_TEXTURES offset"); } }
namespace { namespace check_OBJECT_FILE_SHADER_NAME { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, shader_name)==184, "Check OBJECT_FILE_SHADER_NAME offset"); } }
namespace { namespace check_OBJECT_FILE_COLOR_MAP { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, color_map)==88, "Check OBJECT_FILE_COLOR_MAP offset"); } }
namespace { namespace check_OBJECT_FILE_NORMAL_MAP { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, normal_map)==120, "Check OBJECT_FILE_NORMAL_MAP offset"); } }
namespace { namespace check_OBJECT_FILE_SHARPNESS_MAP { using lc_type=ObjectFile; static_assert(__builtin_offsetof(lc_type, sharpness_map)==248, "Check OBJECT_FILE_SHARPNESS_MAP offset"); } }
namespace { namespace check_ITEM_OBJECT_SHADER { using lc_type=ItemObject; static_assert(__builtin_offsetof(lc_type, shader)==3752, "Check ITEM_OBJECT_SHADER offset"); } }
namespace { namespace check_ITEM_OBJECT_BLOOD_SURFACE_TRANSFORMED_VERTEX_GETTER_ITEM_OBJECT { using lc_type=ItemObjectBloodSurfaceTransformedVertexGetter; static_assert(__builtin_offsetof(lc_type, item_object)==8, "Check ITEM_OBJECT_BLOOD_SURFACE_TRANSFORMED_VERTEX_GETTER_ITEM_OBJECT offset"); } }
static_assert(sizeof(mat3)==36, "Check mat3 destruction");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(sizeof(std::list<ItemObjectScriptReader *>) == 24, "container ABI");
static_assert(sizeof(std::vector<mat4>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(mat4) == 64, "Element size for mat4");

static_assert(sizeof(ItemObjectScriptReader *)==8, "Rust element width");
static_assert(__builtin_offsetof(ItemObject, batch_.texture_ref[0])==2096,"ITEM_OBJECT_COLOR_TEXTURE_REF");

static_assert(sizeof(GLState) == 20 && std::is_trivially_copyable<GLState>::value, "Rust value assignment");

// Defining this key method here makes the SDK emit the embedded sampler's
// virtual table and RTTI. Vertex evaluation lives in the Rust object.

static_assert(sizeof(CollideInfo)==16, "Plain assignment for CollideInfo");

static_assert(sizeof(ItemObject) == 4272 && _item_object == 32, "Rust ItemObject");

static_assert(__builtin_offsetof(ItemObject, net_released_ms)==648 &&
              __builtin_offsetof(ItemObject, blood_surface_getter_)==944 &&
              sizeof(CharSnapshot::Buffer)==464, "item storage");
