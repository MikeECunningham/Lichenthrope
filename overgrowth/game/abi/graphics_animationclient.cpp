// ABI storage, native library calls and class dispatch for Graphics/animationclient.
// Game logic lives in ../src/graphics/animationclient.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: animationclient.cpp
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
#include "animationclient.h"

#include <Graphics/retargetfile.h>
#include <Graphics/skeleton.h>

#include <Math/enginemath.h>
#include <Math/vec3math.h>

#include <Internal/timer.h>
#include <Internal/profiler.h>

#include <Asset/Asset/syncedanimation.h>
#include <Scripting/angelscript/ascontext.h>
#include <Logging/logdata.h>
#include <Utility/assert.h>

#include <cassert>

extern AnimationConfig animation_config;
extern Timer game_timer;



namespace { namespace check_ANIMATION_LAYER_ID { using lc_type=AnimationLayer; static_assert(__builtin_offsetof(lc_type, id)==276, "Check ANIMATION_LAYER_ID offset"); } }
namespace { namespace check_ANIMATION_LAYER_READER { using lc_type=AnimationLayer; static_assert(__builtin_offsetof(lc_type, reader)==24, "Check ANIMATION_LAYER_READER offset"); } }
namespace { namespace check_ANIMATION_LAYER_FADE_OPAC { using lc_type=AnimationLayer; static_assert(__builtin_offsetof(lc_type, fade_opac)==256, "Check ANIMATION_LAYER_FADE_OPAC offset"); } }
namespace { namespace check_ANIMATION_LAYER_OPAC { using lc_type=AnimationLayer; static_assert(__builtin_offsetof(lc_type, opac)==260, "Check ANIMATION_LAYER_OPAC offset"); } }
namespace { namespace check_ANIMATION_LAYER_OPAC_MULT { using lc_type=AnimationLayer; static_assert(__builtin_offsetof(lc_type, opac_mult)==264, "Check ANIMATION_LAYER_OPAC_MULT offset"); } }
namespace { namespace check_ANIMATION_LAYER_FADE_SPEED { using lc_type=AnimationLayer; static_assert(__builtin_offsetof(lc_type, fade_speed)==268, "Check ANIMATION_LAYER_FADE_SPEED offset"); } }
namespace { namespace check_ANIMATION_LAYER_FADING { using lc_type=AnimationLayer; static_assert(__builtin_offsetof(lc_type, fading)==272, "Check ANIMATION_LAYER_FADING offset"); } }
namespace { namespace check_ANIMATION_CLIENT_CURRENT_ANIM { using lc_type=AnimationClient; static_assert(__builtin_offsetof(lc_type, current_anim)==2584, "Check ANIMATION_CLIENT_CURRENT_ANIM offset"); } }
namespace { namespace check_ANIMATION_CLIENT_READER { using lc_type=AnimationClient; static_assert(__builtin_offsetof(lc_type, reader)==2304, "Check ANIMATION_CLIENT_READER offset"); } }
namespace { namespace check_ANIMATION_CLIENT_FLAGS { using lc_type=AnimationClient; static_assert(__builtin_offsetof(lc_type, flags)==2744, "Check ANIMATION_CLIENT_FLAGS offset"); } }
namespace { namespace check_ANIMATION_CLIENT_FADE_OUT { using lc_type=AnimationClient; static_assert(__builtin_offsetof(lc_type, fade_out)==2256, "Check ANIMATION_CLIENT_FADE_OUT offset"); } }
namespace { namespace check_ANIMATION_CLIENT_BLENDMAP { using lc_type=AnimationClient; static_assert(__builtin_offsetof(lc_type, blendmap)==2536, "Check ANIMATION_CLIENT_BLENDMAP offset"); } }
namespace { namespace check_ANIMATION_CONFIG_K_FORCE_IDLE_ANIM { using lc_type=AnimationConfig; static_assert(__builtin_offsetof(lc_type, kForceIdleAnim)==8, "Check ANIMATION_CONFIG_K_FORCE_IDLE_ANIM offset"); } }
namespace { namespace check_ANIMATION_CLIENT_LAYERS { using lc_type=AnimationClient; static_assert(__builtin_offsetof(lc_type, layers)==2280, "Check ANIMATION_CLIENT_LAYERS offset"); } }
namespace { namespace check_ANIMATION_CLIENT_AS_CONTEXT { using lc_type=AnimationClient; static_assert(__builtin_offsetof(lc_type, as_context)==2728, "Check ANIMATION_CLIENT_AS_CONTEXT offset"); } }
namespace { namespace check_ANIMATION_LAYER_FADE_OUT { using lc_type=AnimationLayer; static_assert(__builtin_offsetof(lc_type, fade_out)==0, "Check ANIMATION_LAYER_FADE_OUT offset"); } }
namespace { namespace check_ANIM_INPUT_RETARGET_NEW { using lc_type=AnimInput; static_assert(__builtin_offsetof(lc_type, retarget_new)==24, "Check ANIM_INPUT_RETARGET_NEW offset"); } }
namespace { namespace check_ANIMATION_CLIENT_RETARGET_NEW { using lc_type=AnimationClient; static_assert(__builtin_offsetof(lc_type, retarget_new)==2752, "Check ANIMATION_CLIENT_RETARGET_NEW offset"); } }
namespace { namespace check_ANIMATION_CLIENT_ANG_ANIM_OUTPUT { using lc_type=AnimationClient; static_assert(__builtin_offsetof(lc_type, ang_anim_output)==0, "Check ANIMATION_CLIENT_ANG_ANIM_OUTPUT offset"); } }
namespace { namespace check_ANIM_OUTPUT_DELTA_OFFSET { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, delta_offset)==360, "Check ANIM_OUTPUT_DELTA_OFFSET offset"); } }
namespace { namespace check_ANIM_OUTPUT_DELTA_ROTATION { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, delta_rotation)==372, "Check ANIM_OUTPUT_DELTA_ROTATION offset"); } }
namespace { namespace check_ANIMATION_CLIENT_DELTA_OFFSET_OVERFLOW { using lc_type=AnimationClient; static_assert(__builtin_offsetof(lc_type, delta_offset_overflow)==2704, "Check ANIMATION_CLIENT_DELTA_OFFSET_OVERFLOW offset"); } }
namespace { namespace check_ANIMATION_CLIENT_DELTA_ROTATION_OVERFLOW { using lc_type=AnimationClient; static_assert(__builtin_offsetof(lc_type, delta_rotation_overflow)==2716, "Check ANIMATION_CLIENT_DELTA_ROTATION_OVERFLOW offset"); } }
namespace { namespace check_ANIMATION_CLIENT_SPECIAL_ROTATION { using lc_type=AnimationClient; static_assert(__builtin_offsetof(lc_type, special_rotation)==2720, "Check ANIMATION_CLIENT_SPECIAL_ROTATION offset"); } }
namespace { namespace check_ANIMATION_CLIENT_ROTATION_MATRIX { using lc_type=AnimationClient; static_assert(__builtin_offsetof(lc_type, rotation_matrix)==2616, "Check ANIMATION_CLIENT_ROTATION_MATRIX offset"); } }
namespace { namespace check_ANIMATION_CONFIG_K_DISABLE_ANIMATION_TRANSITION { using lc_type=AnimationConfig; static_assert(__builtin_offsetof(lc_type, kDisableAnimationTransition)==6, "Check ANIMATION_CONFIG_K_DISABLE_ANIMATION_TRANSITION offset"); } }
namespace { namespace check_ANIMATION_CONFIG_K_DISABLE_ANIMATION_LAYERS { using lc_type=AnimationConfig; static_assert(__builtin_offsetof(lc_type, kDisableAnimationLayers)==4, "Check ANIMATION_CONFIG_K_DISABLE_ANIMATION_LAYERS offset"); } }
namespace { namespace check_ANIMATION_CLIENT_TEMP_ANG_ANIM_OUTPUT { using lc_type=AnimationClient; static_assert(__builtin_offsetof(lc_type, temp_ang_anim_output)==376, "Check ANIMATION_CLIENT_TEMP_ANG_ANIM_OUTPUT offset"); } }
namespace { namespace check_FADE_COLLECTION_FADE_OUT { using lc_type=FadeCollection; static_assert(__builtin_offsetof(lc_type, fade_out)==0, "Check FADE_COLLECTION_FADE_OUT offset"); } }
namespace { namespace check_ANIMATION_CLIENT_TEMP_ANG_ANIM_OUTPUT2 { using lc_type=AnimationClient; static_assert(__builtin_offsetof(lc_type, temp_ang_anim_output2)==752, "Check ANIMATION_CLIENT_TEMP_ANG_ANIM_OUTPUT2 offset"); } }
namespace { namespace check_ANIM_OUTPUT_MATRICES { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, matrices)==120, "Check ANIM_OUTPUT_MATRICES offset"); } }
namespace { namespace check_ANIM_OUTPUT_WEAPON_MATRICES { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, weapon_matrices)==0, "Check ANIM_OUTPUT_WEAPON_MATRICES offset"); } }
namespace { namespace check_ANIM_OUTPUT_WEAP_ANIM_INFO_MAP { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, weap_anim_info_map)==288, "Check ANIM_OUTPUT_WEAP_ANIM_INFO_MAP offset"); } }
namespace { namespace check_ANIM_OUTPUT_IK_BONES { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, ik_bones)==168, "Check ANIM_OUTPUT_IK_BONES offset"); } }
namespace { namespace check_BLENDED_BONE_PATH_UNMODIFIED_TRANSFORM { using lc_type=BlendedBonePath; static_assert(__builtin_offsetof(lc_type, unmodified_transform)==88, "Check BLENDED_BONE_PATH_UNMODIFIED_TRANSFORM offset"); } }
namespace { namespace check_BLENDED_BONE_PATH_TRANSFORM { using lc_type=BlendedBonePath; static_assert(__builtin_offsetof(lc_type, transform)==60, "Check BLENDED_BONE_PATH_TRANSFORM offset"); } }
namespace { namespace check_ANIM_OUTPUT_UNMODIFIED_MATRICES { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, unmodified_matrices)==336, "Check ANIM_OUTPUT_UNMODIFIED_MATRICES offset"); } }
namespace { namespace check_ANIM_OUTPUT_WEAPON_WEIGHTS { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, weapon_weights)==48, "Check ANIM_OUTPUT_WEAPON_WEIGHTS offset"); } }
namespace { namespace check_ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, weapon_weight_weights)==24, "Check ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS offset"); } }
namespace { namespace check_ANIM_OUTPUT_WEAPON_RELATIVE_IDS { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, weapon_relative_ids)==96, "Check ANIM_OUTPUT_WEAPON_RELATIVE_IDS offset"); } }
namespace { namespace check_ANIM_OUTPUT_WEAPON_RELATIVE_WEIGHTS { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, weapon_relative_weights)==72, "Check ANIM_OUTPUT_WEAPON_RELATIVE_WEIGHTS offset"); } }
namespace { namespace check_ANIM_OUTPUT_PHYSICS_WEIGHTS { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, physics_weights)==144, "Check ANIM_OUTPUT_PHYSICS_WEIGHTS offset"); } }
namespace { namespace check_ANIM_OUTPUT_SHAPE_KEYS { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, shape_keys)==192, "Check ANIM_OUTPUT_SHAPE_KEYS offset"); } }
namespace { namespace check_ANIM_OUTPUT_STATUS_KEYS { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, status_keys)==216, "Check ANIM_OUTPUT_STATUS_KEYS offset"); } }
namespace { namespace check_ANIM_OUTPUT_CENTER_OFFSET { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, center_offset)==272, "Check ANIM_OUTPUT_CENTER_OFFSET offset"); } }
namespace { namespace check_ANIM_OUTPUT_ROTATION { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, rotation)==284, "Check ANIM_OUTPUT_ROTATION offset"); } }
namespace { namespace check_ANIMATION_CLIENT_BONE_MASSES { using lc_type=AnimationClient; static_assert(__builtin_offsetof(lc_type, bone_masses)==2680, "Check ANIMATION_CLIENT_BONE_MASSES offset"); } }
namespace { namespace check_ANIMATION_FADE_OUT_READER { using lc_type=AnimationFadeOut; static_assert(__builtin_offsetof(lc_type, reader)==0, "Check ANIMATION_FADE_OUT_READER offset"); } }
namespace { namespace check_ANIMATION_FADE_OUT_OPAC { using lc_type=AnimationFadeOut; static_assert(__builtin_offsetof(lc_type, opac)==232, "Check ANIMATION_FADE_OUT_OPAC offset"); } }
namespace { namespace check_ANIMATION_FADE_OUT_FADE_SPEED { using lc_type=AnimationFadeOut; static_assert(__builtin_offsetof(lc_type, fade_speed)==288, "Check ANIMATION_FADE_OUT_FADE_SPEED offset"); } }
namespace { namespace check_ANIMATION_FADE_OUT_BLENDMAP { using lc_type=AnimationFadeOut; static_assert(__builtin_offsetof(lc_type, blendmap)==240, "Check ANIMATION_FADE_OUT_BLENDMAP offset"); } }
namespace { namespace check_ANIMATION_FADE_OUT_OVERSHOOT { using lc_type=AnimationFadeOut; static_assert(__builtin_offsetof(lc_type, overshoot)==292, "Check ANIMATION_FADE_OUT_OVERSHOOT offset"); } }
namespace { namespace check_ANIMATION_CLIENT_AS_FUNCS { using lc_type=AnimationClient; static_assert(__builtin_offsetof(lc_type, as_funcs)==2784, "Check ANIMATION_CLIENT_AS_FUNCS offset"); } }
namespace { namespace check_ANIMATION_CLIENT_SKELETON { using lc_type=AnimationClient; static_assert(__builtin_offsetof(lc_type, skeleton)==2736, "Check ANIMATION_CLIENT_SKELETON offset"); } }
namespace { namespace check_TIMER_TIMESTEP { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, timestep)==8, "Check TIMER_TIMESTEP offset"); } }
static_assert(
    sizeof(AnimInput)==56 &&
    __builtin_offsetof(AnimInput,retarget_new)==24 &&
    std::is_same<decltype(AnimInput::retarget_new),std::string>::value, "Check AnimInput destruction");
static_assert(sizeof(game_timer) == 336, "Global layout of game_timer");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<BoneTransform>>(), "vector element requires destruction or custom allocation");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(AnimationFadeOut)==296, "Rust element width");
static_assert(sizeof(AnimationLayer)==280, "Rust element width");

#include "tree_node.h"

static_assert(sizeof(AnimationEvent)==40, "Rust element width");

static_assert(sizeof(BoneTransform) == 28 && offsetof(BoneTransform, origin) == 16, "Rust bone transform");

static_assert(sizeof(AnimInput)==56 && __builtin_offsetof(AnimInput,mirrored)==16 && __builtin_offsetof(AnimInput,retarget_new)==24);

static_assert(sizeof(AnimationClient)==2792 &&
              __builtin_offsetof(AnimationClient,fade_out)==6*sizeof(AnimOutput) &&
              __builtin_offsetof(AnimationClient,reader)==2304 &&
              sizeof(AnimationReader)==232, "Rust animation client storage");
