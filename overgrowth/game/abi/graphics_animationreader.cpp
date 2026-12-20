// ABI storage, native library calls and class dispatch for Graphics/animationreader.
// Game logic lives in ../src/graphics/animationreader.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: animationreader.cpp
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
#include "animationreader.h"

#include <Internal/timer.h>
#include <Internal/error.h>

#include <Graphics/pxdebugdraw.h>
#include <Math/vec3math.h>
#include <Logging/logdata.h>

#include <algorithm>

namespace { namespace check_NORMALIZED_ANIMATION_EVENT_TIME { using lc_type=NormalizedAnimationEvent; static_assert(__builtin_offsetof(lc_type, time)==40, "Check NORMALIZED_ANIMATION_EVENT_TIME offset"); } }
namespace { namespace check_NORMALIZED_ANIMATION_EVENT_ANIM_ID { using lc_type=NormalizedAnimationEvent; static_assert(__builtin_offsetof(lc_type, anim_id)==44, "Check NORMALIZED_ANIMATION_EVENT_ANIM_ID offset"); } }
namespace { namespace check_NORMALIZED_ANIMATION_EVENT_EVENT { using lc_type=NormalizedAnimationEvent; static_assert(__builtin_offsetof(lc_type, event)==0, "Check NORMALIZED_ANIMATION_EVENT_EVENT offset"); } }
namespace { namespace check_ANIMATION_EVENT_EVENT_STRING { using lc_type=AnimationEvent; static_assert(__builtin_offsetof(lc_type, event_string)==8, "Check ANIMATION_EVENT_EVENT_STRING offset"); } }
namespace { namespace check_ANIM_OUTPUT_MATRICES { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, matrices)==120, "Check ANIM_OUTPUT_MATRICES offset"); } }
namespace { namespace check_BONE_TRANSFORM_ORIGIN { using lc_type=BoneTransform; static_assert(__builtin_offsetof(lc_type, origin)==16, "Check BONE_TRANSFORM_ORIGIN offset"); } }
namespace { namespace check_VEC3_ENTRIES { using lc_type=vec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3_ENTRIES offset"); } }
namespace { namespace check_ANIM_OUTPUT_IK_BONES { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, ik_bones)==168, "Check ANIM_OUTPUT_IK_BONES offset"); } }
namespace { namespace check_BLENDED_BONE_PATH_TRANSFORM { using lc_type=BlendedBonePath; static_assert(__builtin_offsetof(lc_type, transform)==60, "Check BLENDED_BONE_PATH_TRANSFORM offset"); } }
namespace { namespace check_ANIMATION_READER_ANIM { using lc_type=AnimationReader; static_assert(__builtin_offsetof(lc_type, anim)==0, "Check ANIMATION_READER_ANIM offset"); } }
namespace { namespace check_ANIMATION_READER_SPEED_MULT { using lc_type=AnimationReader; static_assert(__builtin_offsetof(lc_type, speed_mult)==176, "Check ANIMATION_READER_SPEED_MULT offset"); } }
namespace { namespace check_ANIMATION_READER_EVENTS { using lc_type=AnimationReader; static_assert(__builtin_offsetof(lc_type, events)==40, "Check ANIMATION_READER_EVENTS offset"); } }
namespace { namespace check_ANIMATION_READER_ACTIVE_EVENTS { using lc_type=AnimationReader; static_assert(__builtin_offsetof(lc_type, active_events)==72, "Check ANIMATION_READER_ACTIVE_EVENTS offset"); } }
namespace { namespace check_ANIMATION_READER_NEXT_EVENT { using lc_type=AnimationReader; static_assert(__builtin_offsetof(lc_type, next_event)==64, "Check ANIMATION_READER_NEXT_EVENT offset"); } }
namespace { namespace check_ANIMATION_READER_NORMALIZED_TIME { using lc_type=AnimationReader; static_assert(__builtin_offsetof(lc_type, normalized_time)==32, "Check ANIMATION_READER_NORMALIZED_TIME offset"); } }
namespace { namespace check_ANIMATION_READER_SKIP_OFFSET { using lc_type=AnimationReader; static_assert(__builtin_offsetof(lc_type, skip_offset)==172, "Check ANIMATION_READER_SKIP_OFFSET offset"); } }
namespace { namespace check_ANIMATION_READER_MIRRORED { using lc_type=AnimationReader; static_assert(__builtin_offsetof(lc_type, mirrored)==154, "Check ANIMATION_READER_MIRRORED offset"); } }
namespace { namespace check_ANIM_INPUT_MIRRORED { using lc_type=AnimInput; static_assert(__builtin_offsetof(lc_type, mirrored)==16, "Check ANIM_INPUT_MIRRORED offset"); } }
namespace { namespace check_ANIM_OUTPUT_OLD_PATH { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, old_path)==240, "Check ANIM_OUTPUT_OLD_PATH offset"); } }
namespace { namespace check_ANIM_OUTPUT_CENTER_OFFSET { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, center_offset)==272, "Check ANIM_OUTPUT_CENTER_OFFSET offset"); } }
namespace { namespace check_ANIM_OUTPUT_ROTATION { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, rotation)==284, "Check ANIM_OUTPUT_ROTATION offset"); } }
namespace { namespace check_ANIMATION_READER_LAST_OFFSET { using lc_type=AnimationReader; static_assert(__builtin_offsetof(lc_type, last_offset)==156, "Check ANIMATION_READER_LAST_OFFSET offset"); } }
namespace { namespace check_ANIMATION_READER_LAST_ROTATION { using lc_type=AnimationReader; static_assert(__builtin_offsetof(lc_type, last_rotation)==168, "Check ANIMATION_READER_LAST_ROTATION offset"); } }
namespace { namespace check_ANIM_OUTPUT_DELTA_OFFSET { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, delta_offset)==360, "Check ANIM_OUTPUT_DELTA_OFFSET offset"); } }
namespace { namespace check_ANIM_OUTPUT_DELTA_ROTATION { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, delta_rotation)==372, "Check ANIM_OUTPUT_DELTA_ROTATION offset"); } }
namespace { namespace check_ANIMATION_READER_BLEND_ANIM { using lc_type=AnimationReader; static_assert(__builtin_offsetof(lc_type, blend_anim)==16, "Check ANIMATION_READER_BLEND_ANIM offset"); } }
namespace { namespace check_ANIM_OUTPUT_WEAPON_MATRICES { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, weapon_matrices)==0, "Check ANIM_OUTPUT_WEAPON_MATRICES offset"); } }
namespace { namespace check_ANIMATION_READER_ANIMATED_ITEM_IDS { using lc_type=AnimationReader; static_assert(__builtin_offsetof(lc_type, animated_item_ids)==216, "Check ANIMATION_READER_ANIMATED_ITEM_IDS offset"); } }
namespace { namespace check_ANIM_OUTPUT_WEAP_ANIM_INFO_MAP { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, weap_anim_info_map)==288, "Check ANIM_OUTPUT_WEAP_ANIM_INFO_MAP offset"); } }
namespace { namespace check_WEAP_ANIM_INFO_BONE_TRANSFORM { using lc_type=WeapAnimInfo; static_assert(__builtin_offsetof(lc_type, bone_transform)==12, "Check WEAP_ANIM_INFO_BONE_TRANSFORM offset"); } }
namespace { namespace check_ANIM_OUTPUT_WEAPON_WEIGHTS { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, weapon_weights)==48, "Check ANIM_OUTPUT_WEAPON_WEIGHTS offset"); } }
namespace { namespace check_ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, weapon_weight_weights)==24, "Check ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS offset"); } }
namespace { namespace check_WEAP_ANIM_INFO_WEIGHT { using lc_type=WeapAnimInfo; static_assert(__builtin_offsetof(lc_type, weight)==8, "Check WEAP_ANIM_INFO_WEIGHT offset"); } }
namespace { namespace check_ANIM_OUTPUT_WEAPON_RELATIVE_IDS { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, weapon_relative_ids)==96, "Check ANIM_OUTPUT_WEAPON_RELATIVE_IDS offset"); } }
namespace { namespace check_WEAP_ANIM_INFO_RELATIVE_ID { using lc_type=WeapAnimInfo; static_assert(__builtin_offsetof(lc_type, relative_id)==0, "Check WEAP_ANIM_INFO_RELATIVE_ID offset"); } }
namespace { namespace check_ANIM_OUTPUT_WEAPON_RELATIVE_WEIGHTS { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, weapon_relative_weights)==72, "Check ANIM_OUTPUT_WEAPON_RELATIVE_WEIGHTS offset"); } }
namespace { namespace check_WEAP_ANIM_INFO_RELATIVE_WEIGHT { using lc_type=WeapAnimInfo; static_assert(__builtin_offsetof(lc_type, relative_weight)==4, "Check WEAP_ANIM_INFO_RELATIVE_WEIGHT offset"); } }
namespace { namespace check_ANIM_INPUT_PARENTS { using lc_type=AnimInput; static_assert(__builtin_offsetof(lc_type, parents)==8, "Check ANIM_INPUT_PARENTS offset"); } }
namespace { namespace check_ANIMATION_READER_SUPER_MOBILE { using lc_type=AnimationReader; static_assert(__builtin_offsetof(lc_type, super_mobile)==153, "Check ANIMATION_READER_SUPER_MOBILE offset"); } }
namespace { namespace check_ANIMATION_READER_MOBILE { using lc_type=AnimationReader; static_assert(__builtin_offsetof(lc_type, mobile)==152, "Check ANIMATION_READER_MOBILE offset"); } }
namespace { namespace check_ANIMATION_READER_CALLBACK_STRING { using lc_type=AnimationReader; static_assert(__builtin_offsetof(lc_type, callback_string)==184, "Check ANIMATION_READER_CALLBACK_STRING offset"); } }
namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }
static_assert(
    sizeof(AnimOutput)==376 &&
    __builtin_offsetof(AnimOutput,old_path)==240 &&
    sizeof(decltype(AnimOutput::old_path))==32 &&
    __builtin_offsetof(AnimOutput,weap_anim_info_map)==288 &&
    sizeof(decltype(AnimOutput::weap_anim_info_map))==48, "Check anim_output defaults");

// Storage managed by view/owners.rs.
static_assert(sizeof(std::vector<NormalizedAnimationEvent>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(int) == 4, "Element size for int");
static_assert(offsetof(NormalizedAnimationEvent,time)==40, "event time");

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(resources, animation_asset_absolute_time_from_normalized, AnimationAsset, &AnimationAsset::AbsoluteTimeFromNormalized, LichField::scalar, LichField::scalar);
LICH_SLOT(resources, animation_asset_get_active_id, AnimationAsset, &AnimationAsset::GetActiveID, LichField::word, LichField::address, LichField::address);
LICH_SLOT(resources, animation_asset_get_frequency, AnimationAsset, &AnimationAsset::GetFrequency, LichField::scalar, LichField::address);
LICH_SLOT(resources, animation_asset_get_matrices, AnimationAsset, &AnimationAsset::GetMatrices, LichField::none, LichField::scalar, LichField::address, LichField::address);
LICH_SLOT(resources, animation_asset_is_looping, AnimationAsset, &AnimationAsset::IsLooping, LichField::flag);

static_assert(sizeof(BoneTransform) == 28 && offsetof(BoneTransform, origin) == 16, "Rust bone transform");
LICH_SLOT(resources, animation_asset_get_ground_speed, AnimationAsset, &AnimationAsset::GetGroundSpeed, LichField::scalar, LichField::address);

static_assert(sizeof(NormalizedAnimationEvent)==48 && __builtin_offsetof(AnimationEvent,event_string)==8 && __builtin_offsetof(NormalizedAnimationEvent,time)==40 && __builtin_offsetof(NormalizedAnimationEvent,anim_id)==44);
