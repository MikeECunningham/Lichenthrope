// ABI storage, native library calls and class dispatch for Asset/assetmanager.
// Game logic lives in ../src/asset/assetmanager.rs.
#include "support.h"
//-----------------------------------------------------------------------------
//           Name: assetmanager.cpp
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
#include "assetmanager.h"

#include <Asset/Asset/actorfile.h>
#include <Asset/Asset/ambientsounds.h>
#include <Asset/Asset/animation.h>
#include <Asset/Asset/animationeffect.h>
#include <Asset/Asset/texture.h>
#include <Asset/Asset/attachmentasset.h>
#include <Asset/Asset/attacks.h>
#include <Asset/Asset/averagecolorasset.h>
#include <Asset/Asset/character.h>
#include <Asset/Asset/decalfile.h>
#include <Asset/Asset/fzx_file.h>
#include <Asset/Asset/hotspotfile.h>
#include <Asset/Asset/image_sampler.h>
#include <Asset/Asset/item.h>
#include <Asset/Asset/levelset.h>
#include <Asset/Asset/lipsyncfile.h>
#include <Asset/Asset/material.h>
#include <Asset/Asset/objectfile.h>
#include <Asset/Asset/particletype.h>
#include <Asset/Asset/reactions.h>
#include <Asset/Asset/skeletonasset.h>
#include <Asset/Asset/songlistfile.h>
#include <Asset/Asset/soundgroup.h>
#include <Asset/Asset/soundgroupinfo.h>
#include <Asset/Asset/spawnpointinfo.h>
#include <Asset/Asset/syncedanimation.h>
#include <Asset/Asset/texturedummy.h>
#include <Asset/Asset/voicefile.h>
#include <Asset/Asset/levelinfo.h>
#include <Asset/Asset/filehash.h>
#include <Asset/assetloaderrors.h>

#include <Logging/logdata.h>
#include <Utility/strings.h>

#include <cstdlib>
#include <stdint.h>
#include <stdio.h>
#include <set>
#include <limits>

#ifdef MEASURE_LOADS
AssetLoadTime::AssetLoadTime(uint64_t time, uint32_t time_ms, const char* asset_type_name, AssetType asset_type) : time(time),
                                                                                                                   time_ms(time_ms),
                                                                                                                   asset_type_name(asset_type_name),
                                                                                                                   asset_type(asset_type) {
}
#endif




#ifdef MEASURE_LOADS
void AssetManager::DumpTimingData() {
    std::set<AssetType> types;

    for (unsigned int i = 0; i < asset_load_times.size(); i++) {
        std::cout << asset_load_times[i].time << " " << asset_load_times[i].time_ms << "ms " << asset_load_times[i].asset_type_name << std::endl;
        types.insert(asset_load_times[i].asset_type);
    }

    std::cout << "Average data" << std::endl;

    std::set<AssetType>::iterator typeit = types.begin();
    for (; typeit != types.end(); typeit++) {
        int count = 0;
        uint64_t sum = 0;
        uint32_t sum_ms = 0;
        const char* name;

        for (unsigned int i = 0; i < asset_load_times.size(); i++) {
            if (asset_load_times[i].asset_type == *typeit) {
                sum += asset_load_times[i].time;
                sum_ms += asset_load_times[i].time_ms;
                count++;
                name = asset_load_times[i].asset_type_name;
            }
        }
        std::cout << sum / count << " " << (float)sum_ms / (float)count << "ms " << name << std::endl;
    }
}
#endif

namespace { namespace check_ASSET_MANAGER_LOAD_WARNING_ACTIVATED { using lc_type=AssetManager; static_assert(__builtin_offsetof(lc_type, load_warning_activated)==0, "Check ASSET_MANAGER_LOAD_WARNING_ACTIVATED offset"); } }
namespace { namespace check_ASSET_MANAGER_LOAD_WARNING_INSTANCES { using lc_type=AssetManager; static_assert(__builtin_offsetof(lc_type, load_warning_instances)==296, "Check ASSET_MANAGER_LOAD_WARNING_INSTANCES offset"); } }
namespace { namespace check_ASSET_MANAGER_ASSET_ID_COUNTER { using lc_type=AssetManager; static_assert(__builtin_offsetof(lc_type, asset_id_counter)==352, "Check ASSET_MANAGER_ASSET_ID_COUNTER offset"); } }
namespace { namespace check_ASSET_MANAGER_ASSET_LIST { using lc_type=AssetManager; static_assert(__builtin_offsetof(lc_type, asset_list)==360, "Check ASSET_MANAGER_ASSET_LIST offset"); } }
namespace { namespace check_ASSET_MANAGER_ASSET_LIST_COUNT { using lc_type=AssetManager; static_assert(__builtin_offsetof(lc_type, asset_list_count)==368, "Check ASSET_MANAGER_ASSET_LIST_COUNT offset"); } }
namespace { namespace check_ASSET_MANAGER_ASSET_LIST_SIZE { using lc_type=AssetManager; static_assert(__builtin_offsetof(lc_type, asset_list_size)==376, "Check ASSET_MANAGER_ASSET_LIST_SIZE offset"); } }
namespace { namespace check_ASSET_MANAGER_LOAD_ID_COUNTER { using lc_type=AssetManager; static_assert(__builtin_offsetof(lc_type, load_id_counter)==384, "Check ASSET_MANAGER_LOAD_ID_COUNTER offset"); } }
namespace { namespace check_ASSET_MANAGER_LOADING_INSTANCES { using lc_type=AssetManager; static_assert(__builtin_offsetof(lc_type, loading_instances)==392, "Check ASSET_MANAGER_LOADING_INSTANCES offset"); } }
namespace { namespace check_ASSET_MANAGER_IO_THREAD_MANAGER { using lc_type=AssetManager; static_assert(__builtin_offsetof(lc_type, io_thread_manager)==416, "Check ASSET_MANAGER_IO_THREAD_MANAGER offset"); } }
namespace { namespace check_ASSET_MANAGER_LOADING_THREAD_MANAGER { using lc_type=AssetManager; static_assert(__builtin_offsetof(lc_type, loading_thread_manager)==512, "Check ASSET_MANAGER_LOADING_THREAD_MANAGER offset"); } }
namespace { namespace check_ASSET_MANAGER_ASSET_WARNING_COUNT { using lc_type=AssetManager; static_assert(__builtin_offsetof(lc_type, asset_warning_count)==736, "Check ASSET_MANAGER_ASSET_WARNING_COUNT offset"); } }
namespace { namespace check_ASSET_MANAGER_ASSET_HOLD_COUNT { using lc_type=AssetManager; static_assert(__builtin_offsetof(lc_type, asset_hold_count)==740, "Check ASSET_MANAGER_ASSET_HOLD_COUNT offset"); } }
namespace { namespace check_ASSET_MANAGER_ASSET_TYPE_COUNT { using lc_type=AssetManager; static_assert(__builtin_offsetof(lc_type, asset_type_count)==608, "Check ASSET_MANAGER_ASSET_TYPE_COUNT offset"); } }
namespace { namespace check_ASSET_INSTANCE_COUNTER_COUNT { using lc_type=AssetInstanceCounter; static_assert(__builtin_offsetof(lc_type, count)==12, "Check ASSET_INSTANCE_COUNTER_COUNT offset"); } }
namespace { namespace check_ASSET_INSTANCE_COUNTER_HOLD_LOAD_MASK { using lc_type=AssetInstanceCounter; static_assert(__builtin_offsetof(lc_type, hold_load_mask)==4, "Check ASSET_INSTANCE_COUNTER_HOLD_LOAD_MASK offset"); } }
namespace { namespace check_ASSET_INSTANCE_COUNTER_DEALLOCATE_ATTEMPTS { using lc_type=AssetInstanceCounter; static_assert(__builtin_offsetof(lc_type, deallocate_attempts)==24, "Check ASSET_INSTANCE_COUNTER_DEALLOCATE_ATTEMPTS offset"); } }
namespace { namespace check_ASSET_INSTANCE_COUNTER_ASSET { using lc_type=AssetInstanceCounter; static_assert(__builtin_offsetof(lc_type, asset)==40, "Check ASSET_INSTANCE_COUNTER_ASSET offset"); } }
namespace { namespace check_ASSET_INSTANCE_COUNTER_REL_NAME { using lc_type=AssetInstanceCounter; static_assert(__builtin_offsetof(lc_type, rel_name)==52, "Check ASSET_INSTANCE_COUNTER_REL_NAME offset"); } }
namespace { namespace check_ASSET_INSTANCE_COUNTER_LOAD_FLAGS { using lc_type=AssetInstanceCounter; static_assert(__builtin_offsetof(lc_type, load_flags)==8, "Check ASSET_INSTANCE_COUNTER_LOAD_FLAGS offset"); } }
namespace { namespace check_ASSET_INSTANCE_COUNTER_ID { using lc_type=AssetInstanceCounter; static_assert(__builtin_offsetof(lc_type, id)==0, "Check ASSET_INSTANCE_COUNTER_ID offset"); } }
namespace { namespace check_ASSET_INSTANCE_COUNTER_LOAD_WARNING { using lc_type=AssetInstanceCounter; static_assert(__builtin_offsetof(lc_type, load_warning)==2100, "Check ASSET_INSTANCE_COUNTER_LOAD_WARNING offset"); } }
namespace { namespace check_ASSET_INSTANCE_COUNTER_TYPE { using lc_type=AssetInstanceCounter; static_assert(__builtin_offsetof(lc_type, type)==28, "Check ASSET_INSTANCE_COUNTER_TYPE offset"); } }
namespace { namespace check_ASSET_OWNER { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, owner)==48, "Check ASSET_OWNER offset"); } }
namespace { namespace check_LOADING_INSTANCE_LOAD_ID { using lc_type=LoadingInstance; static_assert(__builtin_offsetof(lc_type, load_id)==0, "Check LOADING_INSTANCE_LOAD_ID offset"); } }
namespace { namespace check_LOADING_INSTANCE_IN_QUEUE { using lc_type=LoadingInstance; static_assert(__builtin_offsetof(lc_type, in_queue)==24, "Check LOADING_INSTANCE_IN_QUEUE offset"); } }
namespace { namespace check_LOADING_INSTANCE_LOAD_STEP_RESULT { using lc_type=LoadingInstance; static_assert(__builtin_offsetof(lc_type, load_step_result)==32, "Check LOADING_INSTANCE_LOAD_STEP_RESULT offset"); } }
namespace { namespace check_LOADING_INSTANCE_LOADER { using lc_type=LoadingInstance; static_assert(__builtin_offsetof(lc_type, loader)==8, "Check LOADING_INSTANCE_LOADER offset"); } }
namespace { namespace check_LOADING_INSTANCE_ASSET_ID { using lc_type=LoadingInstance; static_assert(__builtin_offsetof(lc_type, asset_id)==4, "Check LOADING_INSTANCE_ASSET_ID offset"); } }
namespace { namespace check_LOADING_INSTANCE_NEXT_STEP_ID { using lc_type=LoadingInstance; static_assert(__builtin_offsetof(lc_type, next_step_id)==28, "Check LOADING_INSTANCE_NEXT_STEP_ID offset"); } }
namespace { namespace check_ASSET_INSTANCE_COUNTER_LOAD_STATE { using lc_type=AssetInstanceCounter; static_assert(__builtin_offsetof(lc_type, load_state)==48, "Check ASSET_INSTANCE_COUNTER_LOAD_STATE offset"); } }
namespace { namespace check_LOADING_INSTANCE_CALLER { using lc_type=LoadingInstance; static_assert(__builtin_offsetof(lc_type, caller)==16, "Check LOADING_INSTANCE_CALLER offset"); } }
namespace { namespace check_LOADING_INSTANCE_ASSET_REF { using lc_type=LoadingInstance; static_assert(__builtin_offsetof(lc_type, asset_ref)==40, "Check LOADING_INSTANCE_ASSET_REF offset"); } }
namespace { namespace check_ASSET_MANAGER_LOAD_WARNING_MODE_NAME { using lc_type=AssetManager; static_assert(__builtin_offsetof(lc_type, load_warning_mode_name)==1, "Check ASSET_MANAGER_LOAD_WARNING_MODE_NAME offset"); } }
namespace { namespace check_ASSET_MANAGER_LOAD_WARNING_LEVEL_NAME { using lc_type=AssetManager; static_assert(__builtin_offsetof(lc_type, load_warning_level_name)==33, "Check ASSET_MANAGER_LOAD_WARNING_LEVEL_NAME offset"); } }
namespace { namespace check_ASSET_LOAD_WARNING_PARSER_ASSET_WARNINGS { using lc_type=AssetLoadWarningParser; static_assert(__builtin_offsetof(lc_type, asset_warnings)==8, "Check ASSET_LOAD_WARNING_PARSER_ASSET_WARNINGS offset"); } }
static_assert(std::has_virtual_destructor<AssetLoaderBase>::value, "Check asset_loader_base delete");
static_assert(std::has_virtual_destructor<Asset>::value, "Check asset delete");
static_assert(std::has_virtual_destructor<AssetRefBase>::value, "Check asset_ref_base delete");

static_assert(sizeof(AssetInstanceCounter) == 2104 && kPathSize == 2048, "asset table stride");
static_assert(__builtin_offsetof(AssetInstanceCounter, modified) == 16, "asset file date");
static_assert(__builtin_offsetof(AssetInstanceCounter, asset_type_name) == 32, "asset type name");
static_assert(__builtin_offsetof(Asset, path_) == 16, "asset path");
static_assert(sizeof(AssetRef<Animation>) == 16, "asset handle layout");

// Allocation sizes, asset type discriminants and handle layout used by
// asset/assetmanager/sync.rs. No second copy of the factory at runtime.
#define CHECK_FACTORY(T, Bytes, Tag, Kind) \
    static_assert(sizeof(T)==Bytes && alignof(T)==8 && std::is_base_of<Asset,T>::value, "asset allocation " #T); \
    static_assert(sizeof(AssetRef<T>)==16 && alignof(AssetRef<T>)==8 && Tag==Kind, "asset handle " #T);
CHECK_FACTORY(ActorFile, 128, ACTOR_FILE_ASSET, 15)
CHECK_FACTORY(AmbientSound, 104, AMBIENT_SOUND_ASSET, 14)
CHECK_FACTORY(Animation, 96, ANIMATION_ASSET, 3)
CHECK_FACTORY(AnimationEffect, 120, ANIMATION_EFFECT_ASSET, 8)
CHECK_FACTORY(Attachment, 128, ATTACHMENT_ASSET, 23)
CHECK_FACTORY(Attack, 448, ATTACK_ASSET, 6)
CHECK_FACTORY(AverageColor, 80, AVERAGE_COLOR_ASSET, 21)
CHECK_FACTORY(Character, 712, CHARACTER_ASSET, 10)
CHECK_FACTORY(DecalFile, 160, DECAL_FILE_ASSET, 12)
CHECK_FACTORY(FZXAsset, 88, FZX_ASSET, 22)
CHECK_FACTORY(FileHashAsset, 80, FILE_HASH_ASSET, 28)
CHECK_FACTORY(HotspotFile, 128, HOTSPOT_FILE_ASSET, 13)
CHECK_FACTORY(ImageSampler, 104, IMAGE_SAMPLER_ASSET, 18)
CHECK_FACTORY(Item, 968, ITEM_ASSET, 16)
CHECK_FACTORY(LevelInfoAsset, 352, LEVEL_INFO_ASSET, 27)
CHECK_FACTORY(LevelSet, 88, LEVEL_SET_ASSET, 17)
CHECK_FACTORY(LipSyncFile, 96, LIP_SYNC_FILE_ASSET, 24)
CHECK_FACTORY(Material, 232, MATERIAL_ASSET, 5)
CHECK_FACTORY(ObjectFile, 824, OBJECT_FILE_ASSET, 4)
CHECK_FACTORY(ParticleType, 800, PARTICLE_TYPE_ASSET, 20)
CHECK_FACTORY(Reaction, 88, REACTION_ASSET, 11)
CHECK_FACTORY(SkeletonAsset, 440, SKELETON_ASSET, 1)
CHECK_FACTORY(SoundGroup, 112, SOUND_GROUP_ASSET, 19)
CHECK_FACTORY(SoundGroupInfo, 72, SOUND_GROUP_INFO_ASSET, 9)
CHECK_FACTORY(SyncedAnimationGroup, 120, SYNCED_ANIMATION_GROUP_ASSET, 2)
CHECK_FACTORY(TextureAsset, 64, TEXTURE_ASSET, 26)
CHECK_FACTORY(TextureDummy, 56, TEXTURE_DUMMY_ASSET, 25)
CHECK_FACTORY(VoiceFile, 136, VOICE_FILE_ASSET, 7)
CHECK_FACTORY(AnimationAsset, 56, ANIMATION_ASSET, 3)
#undef CHECK_FACTORY
static_assert(std::is_trivially_copyable<AssetInstanceCounter>::value,"asset compaction");

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(resources, asset_load_warning_parser_clear, AssetLoadWarningParser, &AssetLoadWarningParser::Clear, LichField::none);
LICH_SLOT(resources, asset_load_warning_parser_load, AssetLoadWarningParser, &AssetLoadWarningParser::Load, LichField::word, LichField::address);
LICH_SLOT(resources, asset_load_warning_parser_save, AssetLoadWarningParser, &AssetLoadWarningParser::Save, LichField::flag, LichField::address);
LICH_SLOT(resources, asset_loaded_callback_interface_asset_failed_load_callback, AssetLoadedCallbackInterface, &AssetLoadedCallbackInterface::AssetFailedLoadCallback, LichField::none, LichField::word, LichField::address);
LICH_SLOT(resources, asset_loaded_callback_interface_asset_loaded_callback, AssetLoadedCallbackInterface, &AssetLoadedCallbackInterface::AssetLoadedCallback, LichField::none, LichField::word, LichField::address);
LICH_SLOT(resources, asset_loader_base_do_load_step, AssetLoaderBase, &AssetLoaderBase::DoLoadStep, LichField::word, LichField::word);
LICH_SLOT(resources, asset_loader_base_do_unload_step, AssetLoaderBase, &AssetLoaderBase::DoUnloadStep, LichField::flag, LichField::word);
LICH_SLOT(resources, asset_loader_base_get_asset_load_step_count, AssetLoaderBase, &AssetLoaderBase::GetAssetLoadStepCount, LichField::word);
LICH_SLOT(resources, asset_loader_base_get_asset_load_steps, AssetLoaderBase, &AssetLoaderBase::GetAssetLoadSteps, LichField::address);
LICH_SLOT(resources, asset_loader_base_get_asset_unload_step_count, AssetLoaderBase, &AssetLoaderBase::GetAssetUnloadStepCount, LichField::word);
LICH_SLOT(resources, asset_loader_base_get_load_error_string, AssetLoaderBase, &AssetLoaderBase::GetLoadErrorString, LichField::address);
LICH_SLOT(resources, asset_loader_base_get_load_error_string_extended, AssetLoaderBase, &AssetLoaderBase::GetLoadErrorStringExtended, LichField::address);
LICH_SLOT(resources, asset_loader_base_get_type_name, AssetLoaderBase, &AssetLoaderBase::GetTypeName, LichField::address);
LICH_SLOT(resources, asset_loader_base_initialize, AssetLoaderBase, &AssetLoaderBase::Initialize, LichField::none, LichField::address, LichField::word, LichField::address);
LICH_SLOT(resources, asset_report_load, Asset, &Asset::ReportLoad, LichField::none);
LICH_SLOT(resources, asset_new_loader, Asset, &Asset::NewLoader, LichField::address);

static_assert(sizeof(LoadingInstance)==48, "request size");
using PendingLoads = SimpleVector<LoadingInstance>;
static_assert(sizeof(PendingLoads)==24 &&
              __builtin_offsetof(PendingLoads,v)==0 &&
              __builtin_offsetof(PendingLoads,v_count)==8 &&
              __builtin_offsetof(PendingLoads,v_size)==12 &&
              __builtin_offsetof(PendingLoads,step)==16, "pending request layout");
