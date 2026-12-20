// ABI storage, native library calls and class dispatch for Asset/Asset/syncedanimation.
// Game logic lives in ../src/asset/asset/syncedanimation.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: syncedanimation.cpp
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
#include "syncedanimation.h"

#include <Internal/timer.h>
#include <Internal/filesystem.h>
#include <Internal/error.h>
#include <Internal/profiler.h>

#include <Graphics/animationclient.h>
#include <Math/enginemath.h>
#include <Physics/physics.h>
#include <Logging/logdata.h>
#include <Utility/assert.h>
#include <Main/engine.h>

#include <tinyxml.h>

#include <cmath>

extern AnimationConfig animation_config;

struct BlendCoordSorter {
    bool operator()(const SyncedAnimation& a, const SyncedAnimation& b);
};



/* This old forced order disposal of assets will not be necessary anymore due to the new reference counting delete method in asset manager
 * which will remove from the top, going down, removing remaining references.
void SyncedAnimationGroups::Dispose() {
    typedef std::list<SyncedAnimationGroup> SAGlist;
    SAGlist &animations = assets_;
    while(!animations.empty()){
        bool deleted_something = false;
        for(SAGlist::iterator iter = animations.begin(); iter != animations.end();){
            SyncedAnimationGroup& group = *iter;
            if(group.ref_count_ == 0){
                iter = animations.erase(iter);
                deleted_something = true;
            } else {
                ++iter;
            }
        }
        if(!deleted_something) {
            FatalError("Error", "Possible circular reference in Synced Animation Groups");
        }
    }
    AssetContainer<SyncedAnimationGroup>::Dispose();
}
*/

namespace { namespace check_SYNCED_ANIMATION_BLEND_COORD { using lc_type=SyncedAnimation; static_assert(__builtin_offsetof(lc_type, blend_coord)==16, "Check SYNCED_ANIMATION_BLEND_COORD offset"); } }
namespace { namespace check_SYNCED_ANIMATION_GROUP_ANIMATIONS { using lc_type=SyncedAnimationGroup; static_assert(__builtin_offsetof(lc_type, animations)==56, "Check SYNCED_ANIMATION_GROUP_ANIMATIONS offset"); } }
namespace { namespace check_SYNCED_ANIMATION_ANIMATION { using lc_type=SyncedAnimation; static_assert(__builtin_offsetof(lc_type, animation)==0, "Check SYNCED_ANIMATION_ANIMATION offset"); } }
namespace { namespace check_SYNCED_ANIMATION_GROUP_LOOPING { using lc_type=SyncedAnimationGroup; static_assert(__builtin_offsetof(lc_type, looping)==112, "Check SYNCED_ANIMATION_GROUP_LOOPING offset"); } }
namespace { namespace check_SYNCED_ANIMATION_GROUND_SPEED { using lc_type=SyncedAnimation; static_assert(__builtin_offsetof(lc_type, ground_speed)==20, "Check SYNCED_ANIMATION_GROUND_SPEED offset"); } }
namespace { namespace check_SYNCED_ANIMATION_RUN_BOUNCE { using lc_type=SyncedAnimation; static_assert(__builtin_offsetof(lc_type, run_bounce)==24, "Check SYNCED_ANIMATION_RUN_BOUNCE offset"); } }
namespace { namespace check_SYNCED_ANIMATION_TIME_COORD_LABEL { using lc_type=SyncedAnimation; static_assert(__builtin_offsetof(lc_type, time_coord_label)==32, "Check SYNCED_ANIMATION_TIME_COORD_LABEL offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, float>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_ANIM_OUTPUT_CENTER_OFFSET { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, center_offset)==272, "Check ANIM_OUTPUT_CENTER_OFFSET offset"); } }
namespace { namespace check_ANIM_INPUT_BLENDMAP { using lc_type=AnimInput; static_assert(__builtin_offsetof(lc_type, blendmap)==0, "Check ANIM_INPUT_BLENDMAP offset"); } }
namespace { namespace check_PHYSICS_GRAVITY { using lc_type=Physics; static_assert(__builtin_offsetof(lc_type, gravity)==0, "Check PHYSICS_GRAVITY offset"); } }
namespace { namespace check_ANIMATION_CONFIG_K_DISABLE_MODIFIERS { using lc_type=AnimationConfig; static_assert(__builtin_offsetof(lc_type, kDisableModifiers)==1, "Check ANIMATION_CONFIG_K_DISABLE_MODIFIERS offset"); } }
namespace { namespace check_ANIMATION_CONFIG_K_DISABLE_ANIMATION_MIX { using lc_type=AnimationConfig; static_assert(__builtin_offsetof(lc_type, kDisableAnimationMix)==5, "Check ANIMATION_CONFIG_K_DISABLE_ANIMATION_MIX offset"); } }
namespace { namespace check_ANIM_OUTPUT_OLD_PATH { using lc_type=AnimOutput; static_assert(__builtin_offsetof(lc_type, old_path)==240, "Check ANIM_OUTPUT_OLD_PATH offset"); } }
namespace { namespace check_SYNCED_ANIMATION_GROUP_OVERSHOOT { using lc_type=SyncedAnimationGroup; static_assert(__builtin_offsetof(lc_type, overshoot)==113, "Check SYNCED_ANIMATION_GROUP_OVERSHOOT offset"); } }
namespace { namespace check_SYNCED_ANIMATION_GROUP_IN_AIR { using lc_type=SyncedAnimationGroup; static_assert(__builtin_offsetof(lc_type, in_air)==114, "Check SYNCED_ANIMATION_GROUP_IN_AIR offset"); } }
namespace { namespace check_PREV_NEXT_PREV_INDEX { using lc_type=PrevNext; static_assert(__builtin_offsetof(lc_type, prev_index)==0, "Check PREV_NEXT_PREV_INDEX offset"); } }
namespace { namespace check_PREV_NEXT_NEXT_INDEX { using lc_type=PrevNext; static_assert(__builtin_offsetof(lc_type, next_index)==4, "Check PREV_NEXT_NEXT_INDEX offset"); } }
namespace { namespace check_SYNCED_ANIMATION_GROUP_COORD_LABEL { using lc_type=SyncedAnimationGroup; static_assert(__builtin_offsetof(lc_type, coord_label)==80, "Check SYNCED_ANIMATION_GROUP_COORD_LABEL offset"); } }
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
static_assert(sizeof(SyncedAnimation)==64, "Rust element width");

static_assert(sizeof(SyncedAnimationGroup)==120 && alignof(SyncedAnimationGroup)==8,"asset object storage");
