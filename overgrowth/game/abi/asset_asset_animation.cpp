// ABI storage, native library calls and class dispatch for Asset/Asset/animation.
// Game logic lives in ../src/asset/asset/animation.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: animation.cpp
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
#include "animation.h"

#include <Asset/Asset/skeletonasset.h>
#include <Asset/Asset/syncedanimation.h>

#include <Compat/fileio.h>
#include <Compat/filepath.h>

#include <Internal/filesystem.h>
#include <Internal/memwrite.h>
#include <Internal/profiler.h>
#include <Internal/timer.h>
#include <Internal/error.h>
#include <Internal/checksum.h>

#include <Math/enginemath.h>
#include <Math/vec3math.h>
#include <Math/vec4math.h>

#include <Graphics/retargetfile.h>
#include <Graphics/models.h>

#include <Logging/logdata.h>
#include <Main/engine.h>
#include <Utility/assert.h>

#include <algorithm>
#include <cmath>
#include <cassert>
#include <sstream>
#include <unordered_map>
#include <shared_mutex>

using std::endl;
using std::map;
using std::ostringstream;
using std::sort;
using std::string;
using std::swap;
using std::vector;

static const int _anm_cache_version = 17;



// Overgrowth Online: a skeleton by its path, loaded once. Every pose evaluation
// retargets, and LoadSync scans the whole asset list by name (and counts references)
// each time; the few skeletons stay loaded for the session (never freed: at exit
// the asset manager is gone before statics would let go of their references)
// (perf B5: poses are computed on workers, so the cache has a lock: shared to read, and only
// a first sight writes, which PrepareRetargetSkeletons does ahead on the main thread; a worker
// that still misses one is logged by LoadSync's job guard)

// Copyright 2022 Wolfire Games LLC. SPDX-License-Identifier: Apache-2.0
static_assert(_animation_version == 11 && sizeof(mat4) == 64 && sizeof(bool) == 1 &&
              sizeof(Keyframe) == 376 && sizeof(IKBone) == 56 && sizeof(AnimationEvent) == 40 &&
              sizeof(ShapeKey) == 40 && sizeof(StatusKey) == 40, "Review animation/file.rs layout");
// Adapted from Source/Asset/Asset/animation.cpp, Copyright 2022 Wolfire Games LLC.
// SPDX-License-Identifier: Apache-2.0
#include <cstddef>
#include <type_traits>

static_assert(std::is_standard_layout<BoneTransform>::value &&
              sizeof(vec3) == 12 && sizeof(quaternion) == 16 &&
              sizeof(BoneTransform) == 28 && offsetof(BoneTransform, origin) == 16,
              "Update blend.rs for this engine's transform layout");

/*
void Animation::SaveCache(unsigned short checksum) {
    FILE *file = my_fopen((GetWritePath(CoreGameModID)+path_+".anmcache2").c_str(), "wb");
    fwrite(&checksum, sizeof(unsigned short), 1, file);
    fwrite(&_anm_cache_version, sizeof(int), 1, file);
    WriteToFile(file);
    fclose(file);
}
bool Animation::LoadCache(unsigned short checksum) {

    PROFILER_ZONE(g_profiler_ctx, "Loading cache");
    FILE *file = my_fopen((GetWritePath(CoreGameModID)+path_+".anmcache2").c_str(), "rb");
    if(!file){
        return false;
    }
    //
    //fclose(file);
    //return false;
    //
    unsigned short file_checksum;
    fread(&file_checksum, sizeof(unsigned short), 1, file);
    if(file_checksum != checksum){
        fclose(file);
        return false;
    }
    int cache_version;
    fread(&cache_version, sizeof(int), 1, file);
    if(cache_version != _anm_cache_version){
        fclose(file);
        return false;
    }
    ReadFromFile(file);
    fclose(file);
    return true;
}
*/



namespace { namespace check_ANIMATION_SUB_ERROR { using lc_type=Animation; static_assert(__builtin_offsetof(lc_type, sub_error)==56, "Check ANIMATION_SUB_ERROR offset"); } }
namespace { namespace check_ANIMATION_KEYFRAMES { using lc_type=Animation; static_assert(__builtin_offsetof(lc_type, keyframes)==64, "Check ANIMATION_KEYFRAMES offset"); } }
namespace { namespace check_KEYFRAME_BONE_MATS { using lc_type=Keyframe; static_assert(__builtin_offsetof(lc_type, bone_mats)==0, "Check KEYFRAME_BONE_MATS offset"); } }
namespace { namespace check_KEYFRAME_USES_IK { using lc_type=Keyframe; static_assert(__builtin_offsetof(lc_type, uses_ik)==48, "Check KEYFRAME_USES_IK offset"); } }
namespace { namespace check_KEYFRAME_IK_BONES { using lc_type=Keyframe; static_assert(__builtin_offsetof(lc_type, ik_bones)==184, "Check KEYFRAME_IK_BONES offset"); } }
namespace { namespace check_IK_BONE_BONE_PATH { using lc_type=IKBone; static_assert(__builtin_offsetof(lc_type, bone_path)==0, "Check IK_BONE_BONE_PATH offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, AssetRef<SkeletonAsset>>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<std::__detail::_Node_iterator<std::pair<const std::string, AssetRef<SkeletonAsset>>, false, true>, bool>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_KEYFRAME_TIME { using lc_type=Keyframe; static_assert(__builtin_offsetof(lc_type, time)==368, "Check KEYFRAME_TIME offset"); } }
namespace { namespace check_KEYFRAME_ROTATION { using lc_type=Keyframe; static_assert(__builtin_offsetof(lc_type, rotation)==336, "Check KEYFRAME_ROTATION offset"); } }
namespace { namespace check_KEYFRAME_CENTER_OFFSET { using lc_type=Keyframe; static_assert(__builtin_offsetof(lc_type, center_offset)==324, "Check KEYFRAME_CENTER_OFFSET offset"); } }
namespace { namespace check_KEYFRAME_USE_MOBILITY { using lc_type=Keyframe; static_assert(__builtin_offsetof(lc_type, use_mobility)==256, "Check KEYFRAME_USE_MOBILITY offset"); } }
namespace { namespace check_KEYFRAME_MOBILITY_MAT { using lc_type=Keyframe; static_assert(__builtin_offsetof(lc_type, mobility_mat)==260, "Check KEYFRAME_MOBILITY_MAT offset"); } }
namespace { namespace check_KEYFRAME_INVERT_BONE_MATS { using lc_type=Keyframe; static_assert(__builtin_offsetof(lc_type, invert_bone_mats)==24, "Check KEYFRAME_INVERT_BONE_MATS offset"); } }
namespace { namespace check_KEYFRAME_WEIGHTS { using lc_type=Keyframe; static_assert(__builtin_offsetof(lc_type, weights)==88, "Check KEYFRAME_WEIGHTS offset"); } }
namespace { namespace check_KEYFRAME_WEAPON_MATS { using lc_type=Keyframe; static_assert(__builtin_offsetof(lc_type, weapon_mats)==112, "Check KEYFRAME_WEAPON_MATS offset"); } }
namespace { namespace check_KEYFRAME_WEAPON_RELATIVE_ID { using lc_type=Keyframe; static_assert(__builtin_offsetof(lc_type, weapon_relative_id)==136, "Check KEYFRAME_WEAPON_RELATIVE_ID offset"); } }
namespace { namespace check_KEYFRAME_WEAPON_RELATIVE_WEIGHT { using lc_type=Keyframe; static_assert(__builtin_offsetof(lc_type, weapon_relative_weight)==160, "Check KEYFRAME_WEAPON_RELATIVE_WEIGHT offset"); } }
namespace { namespace check_KEYFRAME_EVENTS { using lc_type=Keyframe; static_assert(__builtin_offsetof(lc_type, events)==344, "Check KEYFRAME_EVENTS offset"); } }
namespace { namespace check_ANIMATION_EVENT_WHICH_BONE { using lc_type=AnimationEvent; static_assert(__builtin_offsetof(lc_type, which_bone)==0, "Check ANIMATION_EVENT_WHICH_BONE offset"); } }
namespace { namespace check_ANIMATION_EVENT_EVENT_STRING { using lc_type=AnimationEvent; static_assert(__builtin_offsetof(lc_type, event_string)==8, "Check ANIMATION_EVENT_EVENT_STRING offset"); } }
namespace { namespace check_IK_BONE_LABEL { using lc_type=IKBone; static_assert(__builtin_offsetof(lc_type, label)==24, "Check IK_BONE_LABEL offset"); } }
namespace { namespace check_KEYFRAME_SHAPE_KEYS { using lc_type=Keyframe; static_assert(__builtin_offsetof(lc_type, shape_keys)==208, "Check KEYFRAME_SHAPE_KEYS offset"); } }
namespace { namespace check_SHAPE_KEY_WEIGHT { using lc_type=ShapeKey; static_assert(__builtin_offsetof(lc_type, weight)==0, "Check SHAPE_KEY_WEIGHT offset"); } }
namespace { namespace check_SHAPE_KEY_LABEL { using lc_type=ShapeKey; static_assert(__builtin_offsetof(lc_type, label)==8, "Check SHAPE_KEY_LABEL offset"); } }
namespace { namespace check_KEYFRAME_STATUS_KEYS { using lc_type=Keyframe; static_assert(__builtin_offsetof(lc_type, status_keys)==232, "Check KEYFRAME_STATUS_KEYS offset"); } }
namespace { namespace check_STATUS_KEY_WEIGHT { using lc_type=StatusKey; static_assert(__builtin_offsetof(lc_type, weight)==0, "Check STATUS_KEY_WEIGHT offset"); } }
namespace { namespace check_STATUS_KEY_LABEL { using lc_type=StatusKey; static_assert(__builtin_offsetof(lc_type, label)==8, "Check STATUS_KEY_LABEL offset"); } }
namespace { namespace check_ANIMATION_LENGTH { using lc_type=Animation; static_assert(__builtin_offsetof(lc_type, length)==60, "Check ANIMATION_LENGTH offset"); } }
namespace { namespace check_ANIMATION_LOOPING { using lc_type=Animation; static_assert(__builtin_offsetof(lc_type, looping)==88, "Check ANIMATION_LOOPING offset"); } }
namespace { namespace check_ANIM_OUTPUT_MATRICES { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, matrices)==120, "Check ANIM_OUTPUT_MATRICES offset"); } }
namespace { namespace check_ANIM_OUTPUT_PHYSICS_WEIGHTS { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, physics_weights)==144, "Check ANIM_OUTPUT_PHYSICS_WEIGHTS offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_SIMPLE_IK_BONES { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, simple_ik_bones)==216, "Check SKELETON_FILE_DATA_SIMPLE_IK_BONES offset"); } }
namespace { namespace check_SIMPLE_IK_BONE_BONE_ID { using lc_type=SimpleIKBone; static_assert(__builtin_offsetof(lc_type, bone_id)==0, "Check SIMPLE_IK_BONE_BONE_ID offset"); } }
namespace { namespace check_SIMPLE_IK_BONE_CHAIN_LENGTH { using lc_type=SimpleIKBone; static_assert(__builtin_offsetof(lc_type, chain_length)==4, "Check SIMPLE_IK_BONE_CHAIN_LENGTH offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<std::string, SimpleIKBone>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_ANIM_INPUT_RETARGET_NEW { using lc_type=AnimInput; static_assert(__builtin_offsetof(lc_type, retarget_new)==24, "Check ANIM_INPUT_RETARGET_NEW offset"); } }
namespace { namespace check_ANIM_OUTPUT_WEAPON_MATRICES { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, weapon_matrices)==0, "Check ANIM_OUTPUT_WEAPON_MATRICES offset"); } }
namespace { namespace check_ANIM_OUTPUT_WEAPON_RELATIVE_IDS { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, weapon_relative_ids)==96, "Check ANIM_OUTPUT_WEAPON_RELATIVE_IDS offset"); } }
namespace { namespace check_ANIM_OUTPUT_IK_BONES { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, ik_bones)==168, "Check ANIM_OUTPUT_IK_BONES offset"); } }
namespace { namespace check_BLENDED_BONE_PATH_IK_BONE { using lc_type=BlendedBonePath; static_assert(__builtin_offsetof(lc_type, ik_bone)==0, "Check BLENDED_BONE_PATH_IK_BONE offset"); } }
namespace { namespace check_BLENDED_BONE_PATH_TRANSFORM { using lc_type=BlendedBonePath; static_assert(__builtin_offsetof(lc_type, transform)==60, "Check BLENDED_BONE_PATH_TRANSFORM offset"); } }
namespace { namespace check_ANIM_INPUT_PARENTS { using lc_type=AnimInput; static_assert(__builtin_offsetof(lc_type, parents)==8, "Check ANIM_INPUT_PARENTS offset"); } }
namespace { namespace check_ANIM_INPUT_MIRRORED { using lc_type=AnimInput; static_assert(__builtin_offsetof(lc_type, mirrored)==16, "Check ANIM_INPUT_MIRRORED offset"); } }
namespace { namespace check_ANIM_OUTPUT_STATUS_KEYS { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, status_keys)==216, "Check ANIM_OUTPUT_STATUS_KEYS offset"); } }
namespace { namespace check_STATUS_KEY_BLEND_LABEL { using lc_type=StatusKeyBlend; static_assert(__builtin_offsetof(lc_type, label)==8, "Check STATUS_KEY_BLEND_LABEL offset"); } }
namespace { namespace check_ANIM_OUTPUT_SHAPE_KEYS { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, shape_keys)==192, "Check ANIM_OUTPUT_SHAPE_KEYS offset"); } }
namespace { namespace check_SHAPE_KEY_BLEND_LABEL { using lc_type=ShapeKeyBlend; static_assert(__builtin_offsetof(lc_type, label)==8, "Check SHAPE_KEY_BLEND_LABEL offset"); } }
namespace { namespace check_ANIM_OUTPUT_DELTA_ROTATION { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, delta_rotation)==372, "Check ANIM_OUTPUT_DELTA_ROTATION offset"); } }
namespace { namespace check_ANIM_OUTPUT_ROTATION { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, rotation)==284, "Check ANIM_OUTPUT_ROTATION offset"); } }
namespace { namespace check_ANIM_OUTPUT_CENTER_OFFSET { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, center_offset)==272, "Check ANIM_OUTPUT_CENTER_OFFSET offset"); } }
namespace { namespace check_BONE_TRANSFORM_ROTATION { using lc_type=BoneTransform; static_assert(__builtin_offsetof(lc_type, rotation)==0, "Check BONE_TRANSFORM_ROTATION offset"); } }
namespace { namespace check_ANIM_OUTPUT_DELTA_OFFSET { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, delta_offset)==360, "Check ANIM_OUTPUT_DELTA_OFFSET offset"); } }
namespace { namespace check_ANIM_OUTPUT_WEAPON_WEIGHTS { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, weapon_weights)==48, "Check ANIM_OUTPUT_WEAPON_WEIGHTS offset"); } }
namespace { namespace check_ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, weapon_weight_weights)==24, "Check ANIM_OUTPUT_WEAPON_WEIGHT_WEIGHTS offset"); } }
namespace { namespace check_ANIM_OUTPUT_WEAPON_RELATIVE_WEIGHTS { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, weapon_relative_weights)==72, "Check ANIM_OUTPUT_WEAPON_RELATIVE_WEIGHTS offset"); } }
namespace { namespace check_BLENDED_BONE_PATH_WEIGHT { using lc_type=BlendedBonePath; static_assert(__builtin_offsetof(lc_type, weight)==56, "Check BLENDED_BONE_PATH_WEIGHT offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<const std::string, BlendedBonePath>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_SHAPE_KEY_BLEND_WEIGHT_WEIGHT { using lc_type=ShapeKeyBlend; static_assert(__builtin_offsetof(lc_type, weight_weight)==4, "Check SHAPE_KEY_BLEND_WEIGHT_WEIGHT offset"); } }
namespace { namespace check_SHAPE_KEY_BLEND_WEIGHT { using lc_type=ShapeKeyBlend; static_assert(__builtin_offsetof(lc_type, weight)==0, "Check SHAPE_KEY_BLEND_WEIGHT offset"); } }
namespace { namespace check_PAIR_SECOND_4 { using lc_type=std::pair<const std::string, ShapeKeyBlend>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_4 offset"); } }
namespace { namespace check_STATUS_KEY_BLEND_WEIGHT_WEIGHT { using lc_type=StatusKeyBlend; static_assert(__builtin_offsetof(lc_type, weight_weight)==4, "Check STATUS_KEY_BLEND_WEIGHT_WEIGHT offset"); } }
namespace { namespace check_STATUS_KEY_BLEND_WEIGHT { using lc_type=StatusKeyBlend; static_assert(__builtin_offsetof(lc_type, weight)==0, "Check STATUS_KEY_BLEND_WEIGHT offset"); } }
namespace { namespace check_PAIR_SECOND_5 { using lc_type=std::pair<const std::string, StatusKeyBlend>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_5 offset"); } }
namespace { namespace check_ANIM_OUTPUT_WEAP_ANIM_INFO_MAP { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, weap_anim_info_map)==288, "Check ANIM_OUTPUT_WEAP_ANIM_INFO_MAP offset"); } }
namespace { namespace check_PAIR_FIRST_2 { using lc_type=std::pair<const int, WeapAnimInfo>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_2 offset"); } }
namespace { namespace check_PAIR_SECOND_6 { using lc_type=std::pair<const int, WeapAnimInfo>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_6 offset"); } }
namespace { namespace check_WEAP_ANIM_INFO_WEIGHT { using lc_type=WeapAnimInfo; static_assert(__builtin_offsetof(lc_type, weight)==8, "Check WEAP_ANIM_INFO_WEIGHT offset"); } }
namespace { namespace check_WEAP_ANIM_INFO_BONE_TRANSFORM { using lc_type=WeapAnimInfo; static_assert(__builtin_offsetof(lc_type, bone_transform)==12, "Check WEAP_ANIM_INFO_BONE_TRANSFORM offset"); } }
namespace { namespace check_WEAP_ANIM_INFO_RELATIVE_ID { using lc_type=WeapAnimInfo; static_assert(__builtin_offsetof(lc_type, relative_id)==0, "Check WEAP_ANIM_INFO_RELATIVE_ID offset"); } }
namespace { namespace check_WEAP_ANIM_INFO_RELATIVE_WEIGHT { using lc_type=WeapAnimInfo; static_assert(__builtin_offsetof(lc_type, relative_weight)==4, "Check WEAP_ANIM_INFO_RELATIVE_WEIGHT offset"); } }
namespace { namespace check_ANIMATION_CONFIG_K_DISABLE_INTERPOLATION { using lc_type=AnimationConfig; static_assert(__builtin_offsetof(lc_type, kDisableInterpolation)==3, "Check ANIMATION_CONFIG_K_DISABLE_INTERPOLATION offset"); } }
namespace { namespace check_ANIM_OUTPUT_OLD_PATH { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, old_path)==240, "Check ANIM_OUTPUT_OLD_PATH offset"); } }
namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }
namespace { namespace check_ANIMATION_MODSOURCE { using lc_type=Animation; static_assert(__builtin_offsetof(lc_type, modsource_)==92, "Check ANIMATION_MODSOURCE offset"); } }
namespace { namespace check_NORMALIZED_ANIMATION_EVENT_EVENT { using lc_type=NormalizedAnimationEvent; static_assert(__builtin_offsetof(lc_type, event)==0, "Check NORMALIZED_ANIMATION_EVENT_EVENT offset"); } }
namespace { namespace check_NORMALIZED_ANIMATION_EVENT_ANIM_ID { using lc_type=NormalizedAnimationEvent; static_assert(__builtin_offsetof(lc_type, anim_id)==44, "Check NORMALIZED_ANIMATION_EVENT_ANIM_ID offset"); } }
namespace { namespace check_NORMALIZED_ANIMATION_EVENT_TIME { using lc_type=NormalizedAnimationEvent; static_assert(__builtin_offsetof(lc_type, time)==40, "Check NORMALIZED_ANIMATION_EVENT_TIME offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_SYMMETRY { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, symmetry)==296, "Check SKELETON_FILE_DATA_SYMMETRY offset"); } }
namespace { namespace check_ANIMATION_CONFIG_K_DISABLE_IK { using lc_type=AnimationConfig; static_assert(__builtin_offsetof(lc_type, kDisableIK)==0, "Check ANIMATION_CONFIG_K_DISABLE_IK offset"); } }
namespace { namespace check_ANIMATION_CONFIG_K_DISABLE_MODIFIERS { using lc_type=AnimationConfig; static_assert(__builtin_offsetof(lc_type, kDisableModifiers)==1, "Check ANIMATION_CONFIG_K_DISABLE_MODIFIERS offset"); } }
namespace { namespace check_ANIMATION_CONFIG_K_DISABLE_SOFT_ANIMATION { using lc_type=AnimationConfig; static_assert(__builtin_offsetof(lc_type, kDisableSoftAnimation)==2, "Check ANIMATION_CONFIG_K_DISABLE_SOFT_ANIMATION offset"); } }
namespace { namespace check_ANIMATION_CONFIG_K_DISABLE_ANIMATION_LAYERS { using lc_type=AnimationConfig; static_assert(__builtin_offsetof(lc_type, kDisableAnimationLayers)==4, "Check ANIMATION_CONFIG_K_DISABLE_ANIMATION_LAYERS offset"); } }
namespace { namespace check_ANIMATION_CONFIG_K_DISABLE_ANIMATION_MIX { using lc_type=AnimationConfig; static_assert(__builtin_offsetof(lc_type, kDisableAnimationMix)==5, "Check ANIMATION_CONFIG_K_DISABLE_ANIMATION_MIX offset"); } }
namespace { namespace check_ANIMATION_CONFIG_K_DISABLE_ANIMATION_TRANSITION { using lc_type=AnimationConfig; static_assert(__builtin_offsetof(lc_type, kDisableAnimationTransition)==6, "Check ANIMATION_CONFIG_K_DISABLE_ANIMATION_TRANSITION offset"); } }
namespace { namespace check_ANIMATION_CONFIG_K_DISABLE_PHYSICS_INTERPOLATION { using lc_type=AnimationConfig; static_assert(__builtin_offsetof(lc_type, kDisablePhysicsInterpolation)==7, "Check ANIMATION_CONFIG_K_DISABLE_PHYSICS_INTERPOLATION offset"); } }
namespace { namespace check_ANIMATION_CONFIG_K_FORCE_IDLE_ANIM { using lc_type=AnimationConfig; static_assert(__builtin_offsetof(lc_type, kForceIdleAnim)==8, "Check ANIMATION_CONFIG_K_FORCE_IDLE_ANIM offset"); } }
static_assert(
    sizeof(AnimOutput)==376 &&
    __builtin_offsetof(AnimOutput,old_path)==240 &&
    sizeof(decltype(AnimOutput::old_path))==32 &&
    __builtin_offsetof(AnimOutput,weap_anim_info_map)==288 &&
    sizeof(decltype(AnimOutput::weap_anim_info_map))==48, "Check anim_output defaults");
static_assert(sizeof(WeapAnimInfo)==104, "Check WeapAnimInfo destruction");
static_assert(sizeof(AnimationConfig) == 9, "Global layout of animation_config");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(sizeof(std::map<std::string, BlendedBonePath>) == 48, "container ABI");
static_assert(sizeof(std::map<std::string, ShapeKeyBlend>) == 48, "container ABI");
static_assert(sizeof(std::map<std::string, StatusKeyBlend>) == 48, "container ABI");
static_assert(sizeof(std::vector<Keyframe>) == 24, "container ABI");
static_assert(sizeof(std::vector<NormalizedAnimationEvent>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(Keyframe)==376, "Rust element width");

#include "tree_node.h"

static_assert(sizeof(BoneTransform) == 28 && offsetof(BoneTransform, origin) == 16, "Rust bone transform");
static_assert(sizeof(ModID) == 4 && std::is_trivially_copyable<ModID>::value, "Rust value assignment");

#include "method.h"
using AnimationEvents = std::vector<NormalizedAnimationEvent> (AnimationAsset::*)(int&, bool) const;
extern "C" constexpr AnimationEvents lich_vmethod_values_animation_events = &AnimationAsset::GetEvents;
static_assert(sizeof(AnimationEvents) == 2 * sizeof(void*) && alignof(AnimationEvents) == alignof(void*), "Animation events");

// Rust owns AnimOutput samples and its nested channels.
namespace {
using WeaponNode = std::_Rb_tree_node<std::pair<const int,WeapAnimInfo>>;
using PathNode = std::_Rb_tree_node<std::pair<const std::string,BlendedBonePath>>;
using ShapeNode = std::_Rb_tree_node<std::pair<const std::string,ShapeKeyBlend>>;
using StatusNode = std::_Rb_tree_node<std::pair<const std::string,StatusKeyBlend>>;
using WeaponPair = std::pair<const int,WeapAnimInfo>;
static_assert(sizeof(WeaponNode)==144 && offsetof(WeaponPair,second)==4, "Weapon map");
static_assert(sizeof(PathNode)==184 && sizeof(ShapeNode)==104 && sizeof(StatusNode)==104, "Animation maps");
static_assert(sizeof(BlendedBonePath)==120 && offsetof(BlendedBonePath,unmodified_transform)==88, "IK");
static_assert(offsetof(IKBone,label)==24 && offsetof(IKBone,bone_path)==0, "IK path");
static_assert(sizeof(ShapeKeyBlend)==40 && sizeof(StatusKeyBlend)==40, "Named channels");
static_assert(sizeof(WeapAnimInfo)==104 && offsetof(WeapAnimInfo,matrix)==40, "Weapon frame");
static_assert(sizeof(AnimOutput)==376 && offsetof(AnimOutput,old_path)==240 &&
        offsetof(AnimOutput,unmodified_matrices)==336 && offsetof(AnimOutput,delta_offset)==360, "Animation sample");
}

static_assert(sizeof(Animation)==96 && alignof(Animation)==8,"asset object storage");
