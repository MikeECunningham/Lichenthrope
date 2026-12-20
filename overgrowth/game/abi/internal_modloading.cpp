// ABI storage, native library calls and class dispatch for Internal/modloading.
// Game logic lives in ../src/internal/modloading.rs.
#include "support.h"
#include <utility>
#include <string>
#include <cstddef>
namespace {
using ContractRule = std::pair<const std::string, double>;
static_assert(offsetof(ContractRule, second) == 32, "SessionContract numeric rule");
}
//-----------------------------------------------------------------------------
//           Name: modloading.cpp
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
#include <Online/local_profiles.h>
#include <Online/weapon_categories.h>
#include <Online/pvp_settings.h>
#include "modloading.h"

#include <Internal/filesystem.h>
#include <Internal/config.h>
#include <Internal/common.h>
#include <Internal/modid.h>
#include <Internal/locale.h>
#include <Online/online.h>
#include <Online/session_saves.h>

#include <Utility/strings.h>
#include <Utility/set.h>

#include <Logging/logdata.h>
#include <Version/version.h>
#include <Compat/platformsetup.h>

#if ENABLE_STEAMWORKS
#include <Steam/ugc_item.h>
#include <Steam/ugc.h>
#include <Steam/steamworks.h>
#endif

#include <tinyxml.h>

#include <sstream>
#include <iostream>
#include <algorithm>
#include <cassert>
#include <cmath>
#include <cstdlib>
#include <set>

#define PARSE_ERROR(elem, flag)                                                                                                                 \
    do {                                                                                                                                        \
        TiXmlElement* v = elem;                                                                                                                 \
        if (v) {                                                                                                                                \
            LOGE << "Error when parsing mod.xml for mod " << id << " error " << ModValidityString(flag) << " on row " << v->Row() << std::endl; \
        } else {                                                                                                                                \
            LOGE << "Error when parsing mod.xml for mod " << id << " error " << ModValidityString(flag) << std::endl;                           \
        }                                                                                                                                       \
        valid |= flag;                                                                                                                          \
    } while (0)

#define PARSE_ERROR2(elem, flag, file)                                                                                                                                                 \
    do {                                                                                                                                                                               \
        TiXmlElement* v = elem;                                                                                                                                                        \
        if (v) {                                                                                                                                                                       \
            LOGE << "Error when parsing mod.xml for mod " << id << " error " << ModValidityString(flag) << " on row " << v->Row() << " with the path \"" << file << "\"" << std::endl; \
        } else {                                                                                                                                                                       \
            LOGE << "Error when parsing mod.xml" << std::endl;                                                                                                                         \
        }                                                                                                                                                                              \
        valid |= flag;                                                                                                                                                                 \
    } while (0)

namespace {

}

#if ENABLE_STEAMWORKS
SteamworksUGCItem* ModInstance::GetUGCItem() {
    SteamworksUGC* ugc = Steamworks::Instance()->GetUGC();
    if (ugc) {
        std::vector<SteamworksUGCItem*>::iterator ugc_it = ugc->GetItem(ugc_id);
        if (ugc_it != ugc->GetItemEnd()) {
            return (*ugc_it);
        } else {
            return NULL;
        }
    } else {
        return NULL;
    }
}
#endif

/*
const char* GetStatus() {
    switch(modsource) {
        case LocalModFolder:
            return "Installed";
            break;
        case Steamworks;
            SteamworksUGC* ugc = Steamworks::Instance()->GetUGC();
            std::vector<SteamworksUGCItem*>::iterator ugc_it = ugc->GetItem(ugc_id);
            if( ugc_it != ugc->GetItemEnd() ) {
                return (*ugc_it)->GetStatus();
            } else {
                return "Unknown";
            }
            break;
        default:
            return "Unknown Modsource";
            break;
    }
}
*/

#if ENABLE_STEAMWORKS
ModID ModLoading::CreateSteamworksMod(UGCID ugc_id) {
    LOGI << "Adding steamworks mod: " << ugc_id << std::endl;
    ModInstance* modInstance = new ModInstance(ugc_id);
    mods.push_back(modInstance);
    return modInstance->GetSid();
}
#endif


namespace { namespace check_PARAMETER_NAME { using lc_type=ModInstance::Parameter; static_assert(__builtin_offsetof(lc_type, name)==0, "Check PARAMETER_NAME offset"); } }
namespace { namespace check_PARAMETER_TYPE { using lc_type=ModInstance::Parameter; static_assert(__builtin_offsetof(lc_type, type)==33, "Check PARAMETER_TYPE offset"); } }
namespace { namespace check_PARAMETER_VALUE { using lc_type=ModInstance::Parameter; static_assert(__builtin_offsetof(lc_type, value)==50, "Check PARAMETER_VALUE offset"); } }
namespace { namespace check_PARAMETER_PARAMETERS { using lc_type=ModInstance::Parameter; static_assert(__builtin_offsetof(lc_type, parameters)==184, "Check PARAMETER_PARAMETERS offset"); } }
namespace { namespace check_MOD_INSTANCE_SESSION { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, session)==0, "Check MOD_INSTANCE_SESSION offset"); } }
namespace { namespace check_MOD_INSTANCE_VALID { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, valid)==192, "Check MOD_INSTANCE_VALID offset"); } }
namespace { namespace check_MOD_INSTANCE_ACTIVE { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, active)==209, "Check MOD_INSTANCE_ACTIVE offset"); } }
namespace { namespace check_MOD_INSTANCE_SID { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, sid)==216, "Check MOD_INSTANCE_SID offset"); } }
namespace { namespace check_MOD_INSTANCE_UGC_ID { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, ugc_id)==220, "Check MOD_INSTANCE_UGC_ID offset"); } }
namespace { namespace check_MOD_INSTANCE_INVALID_ITEM_PATHS { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, invalid_item_paths)==232, "Check MOD_INSTANCE_INVALID_ITEM_PATHS offset"); } }
namespace { namespace check_MOD_INSTANCE_MODSOURCE { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, modsource)==256, "Check MOD_INSTANCE_MODSOURCE offset"); } }
namespace { namespace check_MOD_INSTANCE_PATH { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, path)==264, "Check MOD_INSTANCE_PATH offset"); } }
namespace { namespace check_MOD_INSTANCE_ID { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, id)==296, "Check MOD_INSTANCE_ID offset"); } }
namespace { namespace check_MOD_INSTANCE_NAME { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, name)==361, "Check MOD_INSTANCE_NAME offset"); } }
namespace { namespace check_MOD_INSTANCE_CATEGORY { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, category)==490, "Check MOD_INSTANCE_CATEGORY offset"); } }
namespace { namespace check_MOD_INSTANCE_VERSION { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, version)==555, "Check MOD_INSTANCE_VERSION offset"); } }
namespace { namespace check_MOD_INSTANCE_AUTHOR { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, author)==588, "Check MOD_INSTANCE_AUTHOR offset"); } }
namespace { namespace check_MOD_INSTANCE_DESCRIPTION { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, description)==717, "Check MOD_INSTANCE_DESCRIPTION offset"); } }
namespace { namespace check_MOD_INSTANCE_THUMBNAIL { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, thumbnail)==8717, "Check MOD_INSTANCE_THUMBNAIL offset"); } }
namespace { namespace check_MOD_INSTANCE_PREVIEW_IMAGES { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, preview_images)==8848, "Check MOD_INSTANCE_PREVIEW_IMAGES offset"); } }
namespace { namespace check_MOD_INSTANCE_TAGS { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, tags)==8872, "Check MOD_INSTANCE_TAGS offset"); } }
namespace { namespace check_MOD_INSTANCE_SUPPORTED_VERSIONS { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, supported_versions)==8920, "Check MOD_INSTANCE_SUPPORTED_VERSIONS offset"); } }
namespace { namespace check_MOD_INSTANCE_LEVEL_HOOK_FILES { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, level_hook_files)==8944, "Check MOD_INSTANCE_LEVEL_HOOK_FILES offset"); } }
namespace { namespace check_MOD_INSTANCE_MOD_DEPENDENCIES { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, mod_dependencies)==8968, "Check MOD_INSTANCE_MOD_DEPENDENCIES offset"); } }
namespace { namespace check_MOD_INSTANCE_MAIN_MENU_ITEMS { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, main_menu_items)==8992, "Check MOD_INSTANCE_MAIN_MENU_ITEMS offset"); } }
namespace { namespace check_MOD_INSTANCE_ITEMS { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, items)==9016, "Check MOD_INSTANCE_ITEMS offset"); } }
namespace { namespace check_MOD_INSTANCE_LEVELS { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, levels)==9040, "Check MOD_INSTANCE_LEVELS offset"); } }
namespace { namespace check_MOD_INSTANCE_CAMPAIGNS { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, campaigns)==9064, "Check MOD_INSTANCE_CAMPAIGNS offset"); } }
namespace { namespace check_MOD_INSTANCE_POSES { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, poses)==9088, "Check MOD_INSTANCE_POSES offset"); } }
namespace { namespace check_MOD_INSTANCE_OVERLOAD_FILES { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, overload_files)==9112, "Check MOD_INSTANCE_OVERLOAD_FILES offset"); } }
namespace { namespace check_MOD_INSTANCE_MANIFEST { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, manifest)==9136, "Check MOD_INSTANCE_MANIFEST offset"); } }
namespace { namespace check_MOD_INSTANCE_LANGUAGE_DATA { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, language_data)==9160, "Check MOD_INSTANCE_LANGUAGE_DATA offset"); } }
namespace { namespace check_MOD_INSTANCE_HAS_BEEN_ACTIVATED { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, has_been_activated)==224, "Check MOD_INSTANCE_HAS_BEEN_ACTIVATED offset"); } }
namespace { namespace check_MOD_LOADING_ACP { using lc_type=ModLoading; static_assert(__builtin_offsetof(lc_type, acp)==48, "Check MOD_LOADING_ACP offset"); } }
namespace { namespace check_LEVEL_PATH { using lc_type=ModInstance::Level; static_assert(__builtin_offsetof(lc_type, path)==355, "Check LEVEL_PATH offset"); } }
namespace { namespace check_LEVEL_TITLE { using lc_type=ModInstance::Level; static_assert(__builtin_offsetof(lc_type, title)==33, "Check LEVEL_TITLE offset"); } }
namespace { namespace check_LEVEL_ID { using lc_type=ModInstance::Level; static_assert(__builtin_offsetof(lc_type, id)==0, "Check LEVEL_ID offset"); } }
namespace { namespace check_LEVEL_THUMBNAIL { using lc_type=ModInstance::Level; static_assert(__builtin_offsetof(lc_type, thumbnail)==98, "Check LEVEL_THUMBNAIL offset"); } }
namespace { namespace check_LEVEL_SUPPORTS_ONLINE { using lc_type=ModInstance::Level; static_assert(__builtin_offsetof(lc_type, supports_online)==613, "Check LEVEL_SUPPORTS_ONLINE offset"); } }
namespace { namespace check_LEVEL_REQUIRES_ONLINE { using lc_type=ModInstance::Level; static_assert(__builtin_offsetof(lc_type, requires_online)==614, "Check LEVEL_REQUIRES_ONLINE offset"); } }
namespace { namespace check_LEVEL_COMPLETION_OPTIONAL { using lc_type=ModInstance::Level; static_assert(__builtin_offsetof(lc_type, completion_optional)==612, "Check LEVEL_COMPLETION_OPTIONAL offset"); } }
namespace { namespace check_LEVEL_PARAMETER { using lc_type=ModInstance::Level; static_assert(__builtin_offsetof(lc_type, parameter)==616, "Check LEVEL_PARAMETER offset"); } }
namespace { namespace check_SESSION_CONTRACT_NETWORK_VERSION { using lc_type=ModInstance::SessionContract; static_assert(__builtin_offsetof(lc_type, network_version)==0, "Check SESSION_CONTRACT_NETWORK_VERSION offset"); } }
namespace { namespace check_SESSION_CONTRACT_SAVE_VERSION { using lc_type=ModInstance::SessionContract; static_assert(__builtin_offsetof(lc_type, save_version)==32, "Check SESSION_CONTRACT_SAVE_VERSION offset"); } }
namespace { namespace check_SESSION_CONTRACT_FEATURE { using lc_type=ModInstance::SessionContract; static_assert(__builtin_offsetof(lc_type, feature)==64, "Check SESSION_CONTRACT_FEATURE offset"); } }
namespace { namespace check_ONLINE_ADAPTER_MOD_ID { using lc_type=ModInstance::OnlineAdapter; static_assert(__builtin_offsetof(lc_type, mod_id)==0, "Check ONLINE_ADAPTER_MOD_ID offset"); } }
namespace { namespace check_ONLINE_ADAPTER_VERSION { using lc_type=ModInstance::OnlineAdapter; static_assert(__builtin_offsetof(lc_type, version)==32, "Check ONLINE_ADAPTER_VERSION offset"); } }
namespace { namespace check_SESSION_CONTRACT_ADAPTERS { using lc_type=ModInstance::SessionContract; static_assert(__builtin_offsetof(lc_type, adapters)==96, "Check SESSION_CONTRACT_ADAPTERS offset"); } }
namespace { namespace check_ONLINE_ADAPTER_HOST_LEVEL_HOOKS { using lc_type=ModInstance::OnlineAdapter; static_assert(__builtin_offsetof(lc_type, host_level_hooks)==64, "Check ONLINE_ADAPTER_HOST_LEVEL_HOOKS offset"); } }
namespace { namespace check_SESSION_CONTRACT_RULES { using lc_type=ModInstance::SessionContract; static_assert(__builtin_offsetof(lc_type, rules)==144, "Check SESSION_CONTRACT_RULES offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<std::_Rb_tree_iterator<std::pair<const std::string, double>>, bool>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND offset"); } }
namespace { namespace check_LOBBY_SETTING_KEY { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, key)==0, "Check LOBBY_SETTING_KEY offset"); } }
namespace { namespace check_LOBBY_SETTING_LABEL { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, label)==32, "Check LOBBY_SETTING_LABEL offset"); } }
namespace { namespace check_LOBBY_SETTING_PATH { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, path)==240, "Check LOBBY_SETTING_PATH offset"); } }
namespace { namespace check_LOBBY_SETTING_TRAIT { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, trait)==272, "Check LOBBY_SETTING_TRAIT offset"); } }
namespace { namespace check_LOBBY_SETTING_DESCRIPTION { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, description)==64, "Check LOBBY_SETTING_DESCRIPTION offset"); } }
namespace { namespace check_LOBBY_SETTING_MODES { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, modes)==96, "Check LOBBY_SETTING_MODES offset"); } }
namespace { namespace check_LOBBY_SETTING_DEPENDS_ON { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, depends_on)==128, "Check LOBBY_SETTING_DEPENDS_ON offset"); } }
namespace { namespace check_LOBBY_SETTING_PLACEMENT { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, placement)==160, "Check LOBBY_SETTING_PLACEMENT offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<std::_Rb_tree_const_iterator<std::string>, bool>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_LOBBY_SETTING_LIVE { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, live)==232, "Check LOBBY_SETTING_LIVE offset"); } }
namespace { namespace check_LOBBY_SETTING_DEFAULT_VALUE { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, default_value)==224, "Check LOBBY_SETTING_DEFAULT_VALUE offset"); } }
namespace { namespace check_LOBBY_SETTING_CHOICES { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, choices)==192, "Check LOBBY_SETTING_CHOICES offset"); } }
namespace { namespace check_LOBBY_SETTING_ALL_MODE_CHOICES { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, all_mode_choices)==216, "Check LOBBY_SETTING_ALL_MODE_CHOICES offset"); } }
namespace { namespace check_LOBBY_SETTING_EVEN_TEAM_DEFAULT { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, even_team_default)==228, "Check LOBBY_SETTING_EVEN_TEAM_DEFAULT offset"); } }
namespace { namespace check_SESSION_CONTRACT_LOBBY_SETTINGS { using lc_type=ModInstance::SessionContract; static_assert(__builtin_offsetof(lc_type, lobby_settings)==120, "Check SESSION_CONTRACT_LOBBY_SETTINGS offset"); } }
namespace { namespace check_PATHS_NUM_PATHS { using lc_type=Paths; static_assert(__builtin_offsetof(lc_type, num_paths)==525312, "Check PATHS_NUM_PATHS offset"); } }
namespace { namespace check_PATHS_PATHS { using lc_type=Paths; static_assert(__builtin_offsetof(lc_type, paths)==0, "Check PATHS_PATHS offset"); } }
namespace { namespace check_PATH_VALID { using lc_type=Path; static_assert(__builtin_offsetof(lc_type, valid)==4104, "Check PATH_VALID offset"); } }
namespace { namespace check_MENU_ITEM_TITLE { using lc_type=ModInstance::MenuItem; static_assert(__builtin_offsetof(lc_type, title)==0, "Check MENU_ITEM_TITLE offset"); } }
namespace { namespace check_MENU_ITEM_CATEGORY { using lc_type=ModInstance::MenuItem; static_assert(__builtin_offsetof(lc_type, category)==65, "Check MENU_ITEM_CATEGORY offset"); } }
namespace { namespace check_MENU_ITEM_THUMBNAIL { using lc_type=ModInstance::MenuItem; static_assert(__builtin_offsetof(lc_type, thumbnail)==355, "Check MENU_ITEM_THUMBNAIL offset"); } }
namespace { namespace check_MENU_ITEM_PATH { using lc_type=ModInstance::MenuItem; static_assert(__builtin_offsetof(lc_type, path)==98, "Check MENU_ITEM_PATH offset"); } }
namespace { namespace check_CAMPAIGN_ID { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, id)==0, "Check CAMPAIGN_ID offset"); } }
namespace { namespace check_CAMPAIGN_TITLE { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, title)==65, "Check CAMPAIGN_TITLE offset"); } }
namespace { namespace check_CAMPAIGN_THUMBNAIL { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, thumbnail)==130, "Check CAMPAIGN_THUMBNAIL offset"); } }
namespace { namespace check_CAMPAIGN_MENU_SCRIPT { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, menu_script)==387, "Check CAMPAIGN_MENU_SCRIPT offset"); } }
namespace { namespace check_CAMPAIGN_SUPPORTS_ONLINE { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, supports_online)==1160, "Check CAMPAIGN_SUPPORTS_ONLINE offset"); } }
namespace { namespace check_CAMPAIGN_REQUIRES_ONLINE { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, requires_online)==1161, "Check CAMPAIGN_REQUIRES_ONLINE offset"); } }
namespace { namespace check_CAMPAIGN_MAIN_SCRIPT { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, main_script)==644, "Check CAMPAIGN_MAIN_SCRIPT offset"); } }
namespace { namespace check_CAMPAIGN_PARAMETER { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, parameter)==952, "Check CAMPAIGN_PARAMETER offset"); } }
namespace { namespace check_CAMPAIGN_LEVELS { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, levels)==928, "Check CAMPAIGN_LEVELS offset"); } }
namespace { namespace check_ATTRIBUTE_ID { using lc_type=ModInstance::Attribute; static_assert(__builtin_offsetof(lc_type, id)==0, "Check ATTRIBUTE_ID offset"); } }
namespace { namespace check_ATTRIBUTE_VALUE { using lc_type=ModInstance::Attribute; static_assert(__builtin_offsetof(lc_type, value)==33, "Check ATTRIBUTE_VALUE offset"); } }
namespace { namespace check_CAMPAIGN_ATTRIBUTES { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, attributes)==904, "Check CAMPAIGN_ATTRIBUTES offset"); } }
namespace { namespace check_MOD_INSTANCE_NEEDS_RESTART { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, needs_restart)==210, "Check MOD_INSTANCE_NEEDS_RESTART offset"); } }
namespace { namespace check_MOD_ID_ID { using lc_type=ModID; static_assert(__builtin_offsetof(lc_type, id)==0, "Check MOD_ID_ID offset"); } }
namespace { namespace check_MOD_INSTANCE_SUPPORTS_ONLINE { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, supports_online)==211, "Check MOD_INSTANCE_SUPPORTS_ONLINE offset"); } }
namespace { namespace check_MOD_DEPENDENCY_ID { using lc_type=ModInstance::ModDependency; static_assert(__builtin_offsetof(lc_type, id)==0, "Check MOD_DEPENDENCY_ID offset"); } }
namespace { namespace check_MOD_DEPENDENCY_VERSIONS { using lc_type=ModInstance::ModDependency; static_assert(__builtin_offsetof(lc_type, versions)==32, "Check MOD_DEPENDENCY_VERSIONS offset"); } }
namespace { namespace check_ITEM_TITLE { using lc_type=ModInstance::Item; static_assert(__builtin_offsetof(lc_type, title)==0, "Check ITEM_TITLE offset"); } }
namespace { namespace check_ITEM_CATEGORY { using lc_type=ModInstance::Item; static_assert(__builtin_offsetof(lc_type, category)==129, "Check ITEM_CATEGORY offset"); } }
namespace { namespace check_ITEM_PATH { using lc_type=ModInstance::Item; static_assert(__builtin_offsetof(lc_type, path)==258, "Check ITEM_PATH offset"); } }
namespace { namespace check_ITEM_THUMBNAIL { using lc_type=ModInstance::Item; static_assert(__builtin_offsetof(lc_type, thumbnail)==515, "Check ITEM_THUMBNAIL offset"); } }
namespace { namespace check_POSE_NAME { using lc_type=ModInstance::Pose; static_assert(__builtin_offsetof(lc_type, name)==0, "Check POSE_NAME offset"); } }
namespace { namespace check_POSE_COMMAND { using lc_type=ModInstance::Pose; static_assert(__builtin_offsetof(lc_type, command)==33, "Check POSE_COMMAND offset"); } }
namespace { namespace check_POSE_PATH { using lc_type=ModInstance::Pose; static_assert(__builtin_offsetof(lc_type, path)==66, "Check POSE_PATH offset"); } }
namespace { namespace check_LANGUAGE_DATA_LANGUAGE { using lc_type=ModInstance::LanguageData; static_assert(__builtin_offsetof(lc_type, language)==0, "Check LANGUAGE_DATA_LANGUAGE offset"); } }
namespace { namespace check_LANGUAGE_DATA_LOCAL_LANGUAGE { using lc_type=ModInstance::LanguageData; static_assert(__builtin_offsetof(lc_type, local_language)==32, "Check LANGUAGE_DATA_LOCAL_LANGUAGE offset"); } }
namespace { namespace check_LANGUAGE_DATA_PER_LEVEL_DATA { using lc_type=ModInstance::LanguageData; static_assert(__builtin_offsetof(lc_type, per_level_data)==64, "Check LANGUAGE_DATA_PER_LEVEL_DATA offset"); } }
namespace { namespace check_LEVEL_LOCALIZATION_DATA_LOADING_SCREEN_TIP { using lc_type=ModInstance::LevelLocalizationData; static_assert(__builtin_offsetof(lc_type, loading_screen_tip)==32, "Check LEVEL_LOCALIZATION_DATA_LOADING_SCREEN_TIP offset"); } }
namespace { namespace check_LEVEL_LOCALIZATION_DATA_NAME { using lc_type=ModInstance::LevelLocalizationData; static_assert(__builtin_offsetof(lc_type, name)==0, "Check LEVEL_LOCALIZATION_DATA_NAME offset"); } }
namespace { namespace check_MOD_INSTANCE_EXPLICIT_VERSION_SUPPORT { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, explicit_version_support)==212, "Check MOD_INSTANCE_EXPLICIT_VERSION_SUPPORT offset"); } }
namespace { namespace check_MOD_INSTANCE_IS_CORE { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, is_core)==208, "Check MOD_INSTANCE_IS_CORE offset"); } }
namespace { namespace check_MOD_INSTANCE_ACTIVATED { using lc_type=ActiveModsParser::ModInstance; static_assert(__builtin_offsetof(lc_type, activated)==72, "Check MOD_INSTANCE_ACTIVATED offset"); } }
namespace { namespace check_MOD_LOADING_MODS { using lc_type=ModLoading; static_assert(__builtin_offsetof(lc_type, mods)==0, "Check MOD_LOADING_MODS offset"); } }
namespace { namespace check_MOD_LOADING_CALLBACKS { using lc_type=ModLoading; static_assert(__builtin_offsetof(lc_type, callbacks)==24, "Check MOD_LOADING_CALLBACKS offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const std::string, ModInstance::LanguageData>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<const std::string, ModInstance::LanguageData>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_PAIR_FIRST_2 { using lc_type=std::pair<const std::string, ModInstance::LevelLocalizationData>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_2 offset"); } }
namespace { namespace check_PAIR_SECOND_4 { using lc_type=std::pair<const std::string, ModInstance::LevelLocalizationData>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_4 offset"); } }
static_assert(sizeof(ModInstance::kValidityValid) == 16, "Global layout of ModInstance::kValidityValid");
static_assert(sizeof(ModInstance::kValidityBrokenXml) == 16, "Global layout of ModInstance::kValidityBrokenXml");
static_assert(sizeof(ModInstance::kValidityInvalidVersion) == 16, "Global layout of ModInstance::kValidityInvalidVersion");
static_assert(sizeof(ModInstance::kValidityMissingReadRights) == 16, "Global layout of ModInstance::kValidityMissingReadRights");
static_assert(sizeof(ModInstance::kValidityMissingXml) == 16, "Global layout of ModInstance::kValidityMissingXml");
static_assert(sizeof(ModInstance::kValidityUnloaded) == 16, "Global layout of ModInstance::kValidityUnloaded");
static_assert(sizeof(ModInstance::kValidityUnsupportedOvergrowthVersion) == 16, "Global layout of ModInstance::kValidityUnsupportedOvergrowthVersion");
static_assert(sizeof(ModInstance::kValidityNoDataOnDisk) == 16, "Global layout of ModInstance::kValidityNoDataOnDisk");
static_assert(sizeof(ModInstance::kValiditySteamworksError) == 16, "Global layout of ModInstance::kValiditySteamworksError");
static_assert(sizeof(ModInstance::kValidityNotInstalled) == 16, "Global layout of ModInstance::kValidityNotInstalled");
static_assert(sizeof(ModInstance::kValidityNotSubscribed) == 16, "Global layout of ModInstance::kValidityNotSubscribed");
static_assert(sizeof(ModInstance::kValidityIDTooLong) == 16, "Global layout of ModInstance::kValidityIDTooLong");
static_assert(sizeof(ModInstance::kValidityIDMissing) == 16, "Global layout of ModInstance::kValidityIDMissing");
static_assert(sizeof(ModInstance::kValidityIDInvalid) == 16, "Global layout of ModInstance::kValidityIDInvalid");
static_assert(sizeof(ModInstance::kValidityNameTooLong) == 16, "Global layout of ModInstance::kValidityNameTooLong");
static_assert(sizeof(ModInstance::kValidityVersionTooLong) == 16, "Global layout of ModInstance::kValidityVersionTooLong");
static_assert(sizeof(ModInstance::kValidityAuthorTooLong) == 16, "Global layout of ModInstance::kValidityAuthorTooLong");
static_assert(sizeof(ModInstance::kValidityDescriptionTooLong) == 16, "Global layout of ModInstance::kValidityDescriptionTooLong");
static_assert(sizeof(ModInstance::kValidityThumbnailMaxLength) == 16, "Global layout of ModInstance::kValidityThumbnailMaxLength");
static_assert(sizeof(ModInstance::kValidityTagsListTooLong) == 16, "Global layout of ModInstance::kValidityTagsListTooLong");
static_assert(sizeof(ModInstance::kValidityMenuItemTitleTooLong) == 16, "Global layout of ModInstance::kValidityMenuItemTitleTooLong");
static_assert(sizeof(ModInstance::kValidityMenuItemTitleMissing) == 16, "Global layout of ModInstance::kValidityMenuItemTitleMissing");
static_assert(sizeof(ModInstance::kValidityMenuItemCategoryTooLong) == 16, "Global layout of ModInstance::kValidityMenuItemCategoryTooLong");
static_assert(sizeof(ModInstance::kValidityMenuItemCategoryMissing) == 16, "Global layout of ModInstance::kValidityMenuItemCategoryMissing");
static_assert(sizeof(ModInstance::kValidityMenuItemPathTooLong) == 16, "Global layout of ModInstance::kValidityMenuItemPathTooLong");
static_assert(sizeof(ModInstance::kValidityMenuItemPathMissing) == 16, "Global layout of ModInstance::kValidityMenuItemPathMissing");
static_assert(sizeof(ModInstance::kValidityMenuItemPathInvalid) == 16, "Global layout of ModInstance::kValidityMenuItemPathInvalid");
static_assert(sizeof(ModInstance::kValidityInvalidTag) == 16, "Global layout of ModInstance::kValidityInvalidTag");
static_assert(sizeof(ModInstance::kValidityIDCollision) == 16, "Global layout of ModInstance::kValidityIDCollision");
static_assert(sizeof(ModInstance::kValidityActiveModCollision) == 16, "Global layout of ModInstance::kValidityActiveModCollision");
static_assert(sizeof(ModInstance::kValidityMissingName) == 16, "Global layout of ModInstance::kValidityMissingName");
static_assert(sizeof(ModInstance::kValidityMissingAuthor) == 16, "Global layout of ModInstance::kValidityMissingAuthor");
static_assert(sizeof(ModInstance::kValidityMissingDescription) == 16, "Global layout of ModInstance::kValidityMissingDescription");
static_assert(sizeof(ModInstance::kValidityMissingThumbnail) == 16, "Global layout of ModInstance::kValidityMissingThumbnail");
static_assert(sizeof(ModInstance::kValidityMissingThumbnailFile) == 16, "Global layout of ModInstance::kValidityMissingThumbnailFile");
static_assert(sizeof(ModInstance::kValidityMissingVersion) == 16, "Global layout of ModInstance::kValidityMissingVersion");
static_assert(sizeof(ModInstance::kValidityCampaignTitleTooLong) == 16, "Global layout of ModInstance::kValidityCampaignTitleTooLong");
static_assert(sizeof(ModInstance::kValidityCampaignTitleMissing) == 16, "Global layout of ModInstance::kValidityCampaignTitleMissing");
static_assert(sizeof(ModInstance::kValidityCampaignTypeTooLong) == 16, "Global layout of ModInstance::kValidityCampaignTypeTooLong");
static_assert(sizeof(ModInstance::kValidityCampaignTypeMissing) == 16, "Global layout of ModInstance::kValidityCampaignTypeMissing");
static_assert(sizeof(ModInstance::kValidityCampaignIsLinearInvalidEnum) == 16, "Global layout of ModInstance::kValidityCampaignIsLinearInvalidEnum");
static_assert(sizeof(ModInstance::kValidityLevelTitleTooLong) == 16, "Global layout of ModInstance::kValidityLevelTitleTooLong");
static_assert(sizeof(ModInstance::kValidityLevelTitleMissing) == 16, "Global layout of ModInstance::kValidityLevelTitleMissing");
static_assert(sizeof(ModInstance::kValidityLevelPathTooLong) == 16, "Global layout of ModInstance::kValidityLevelPathTooLong");
static_assert(sizeof(ModInstance::kValidityLevelPathMissing) == 16, "Global layout of ModInstance::kValidityLevelPathMissing");
static_assert(sizeof(ModInstance::kValidityLevelPathInvalid) == 16, "Global layout of ModInstance::kValidityLevelPathInvalid");
static_assert(sizeof(ModInstance::kValidityLevelThumbnailTooLong) == 16, "Global layout of ModInstance::kValidityLevelThumbnailTooLong");
static_assert(sizeof(ModInstance::kValidityLevelThumbnailMissing) == 16, "Global layout of ModInstance::kValidityLevelThumbnailMissing");
static_assert(sizeof(ModInstance::kValidityLevelThumbnailInvalid) == 16, "Global layout of ModInstance::kValidityLevelThumbnailInvalid");
static_assert(sizeof(ModInstance::kValidityInvalidPreviewImage) == 16, "Global layout of ModInstance::kValidityInvalidPreviewImage");
static_assert(sizeof(ModInstance::kValidityInvalidSupportedVersion) == 16, "Global layout of ModInstance::kValidityInvalidSupportedVersion");
static_assert(sizeof(ModInstance::kValidityInvalidLevelHookFile) == 16, "Global layout of ModInstance::kValidityInvalidLevelHookFile");
static_assert(sizeof(ModInstance::kValidityInvalidNeedRestart) == 16, "Global layout of ModInstance::kValidityInvalidNeedRestart");
static_assert(sizeof(ModInstance::kValidityItemTitleTooLong) == 16, "Global layout of ModInstance::kValidityItemTitleTooLong");
static_assert(sizeof(ModInstance::kValidityItemTitleMissing) == 16, "Global layout of ModInstance::kValidityItemTitleMissing");
static_assert(sizeof(ModInstance::kValidityItemCategoryTooLong) == 16, "Global layout of ModInstance::kValidityItemCategoryTooLong");
static_assert(sizeof(ModInstance::kValidityItemCategoryMissing) == 16, "Global layout of ModInstance::kValidityItemCategoryMissing");
static_assert(sizeof(ModInstance::kValidityItemPathTooLong) == 16, "Global layout of ModInstance::kValidityItemPathTooLong");
static_assert(sizeof(ModInstance::kValidityItemPathMissing) == 16, "Global layout of ModInstance::kValidityItemPathMissing");
static_assert(sizeof(ModInstance::kValidityItemPathFileMissing) == 16, "Global layout of ModInstance::kValidityItemPathFileMissing");
static_assert(sizeof(ModInstance::kValidityItemThumbnailTooLong) == 16, "Global layout of ModInstance::kValidityItemThumbnailTooLong");
static_assert(sizeof(ModInstance::kValidityItemThumbnailMissing) == 16, "Global layout of ModInstance::kValidityItemThumbnailMissing");
static_assert(sizeof(ModInstance::kValidityItemThumbnailFileMissing) == 16, "Global layout of ModInstance::kValidityItemThumbnailFileMissing");
static_assert(sizeof(ModInstance::kValidityCategoryTooLong) == 16, "Global layout of ModInstance::kValidityCategoryTooLong");
static_assert(sizeof(ModInstance::kValidityCategoryMissing) == 16, "Global layout of ModInstance::kValidityCategoryMissing");
static_assert(sizeof(ModInstance::kValidityCampaignThumbnailMissing) == 16, "Global layout of ModInstance::kValidityCampaignThumbnailMissing");
static_assert(sizeof(ModInstance::kValidityCampaignThumbnailTooLong) == 16, "Global layout of ModInstance::kValidityCampaignThumbnailTooLong");
static_assert(sizeof(ModInstance::kValidityCampaignThumbnailInvalid) == 16, "Global layout of ModInstance::kValidityCampaignThumbnailInvalid");
static_assert(sizeof(ModInstance::kValidityMenuItemThumbnailTooLong) == 16, "Global layout of ModInstance::kValidityMenuItemThumbnailTooLong");
static_assert(sizeof(ModInstance::kValidityMenuItemThumbnailInvalid) == 16, "Global layout of ModInstance::kValidityMenuItemThumbnailInvalid");
static_assert(sizeof(ModInstance::kValidityCampaignMenuMusicTooLong) == 16, "Global layout of ModInstance::kValidityCampaignMenuMusicTooLong");
static_assert(sizeof(ModInstance::kValidityCampaignMenuMusicMissing) == 16, "Global layout of ModInstance::kValidityCampaignMenuMusicMissing");
static_assert(sizeof(ModInstance::kValidityCampaignMenuScriptTooLong) == 16, "Global layout of ModInstance::kValidityCampaignMenuScriptTooLong");
static_assert(sizeof(ModInstance::kValidityMainScriptTooLong) == 16, "Global layout of ModInstance::kValidityMainScriptTooLong");
static_assert(sizeof(ModInstance::kValidityAttributeIdTooLong) == 16, "Global layout of ModInstance::kValidityAttributeIdTooLong");
static_assert(sizeof(ModInstance::kValidityAttributeIdInvalid) == 16, "Global layout of ModInstance::kValidityAttributeIdInvalid");
static_assert(sizeof(ModInstance::kValidityAttributeValueTooLong) == 16, "Global layout of ModInstance::kValidityAttributeValueTooLong");
static_assert(sizeof(ModInstance::kValidityAttributeValueInvalid) == 16, "Global layout of ModInstance::kValidityAttributeValueInvalid");
static_assert(sizeof(ModInstance::kValidityLevelIdTooLong) == 16, "Global layout of ModInstance::kValidityLevelIdTooLong");
static_assert(sizeof(ModInstance::kValidityCampaignIDTooLong) == 16, "Global layout of ModInstance::kValidityCampaignIDTooLong");
static_assert(sizeof(ModInstance::kValidityCampaignIDMissing) == 16, "Global layout of ModInstance::kValidityCampaignIDMissing");
static_assert(sizeof(ModInstance::kValidityLevelParameterNameTooLong) == 16, "Global layout of ModInstance::kValidityLevelParameterNameTooLong");
static_assert(sizeof(ModInstance::kValidityLevelParameterNameMissing) == 16, "Global layout of ModInstance::kValidityLevelParameterNameMissing");
static_assert(sizeof(ModInstance::kValidityLevelParameterValueTooLong) == 16, "Global layout of ModInstance::kValidityLevelParameterValueTooLong");
static_assert(sizeof(ModInstance::kValidityLevelParameterValueMissing) == 16, "Global layout of ModInstance::kValidityLevelParameterValueMissing");
static_assert(sizeof(ModInstance::kValidityLevelParameterTypeTooLong) == 16, "Global layout of ModInstance::kValidityLevelParameterTypeTooLong");
static_assert(
    sizeof(ModInstance::SessionContract)==192 &&
    __builtin_offsetof(ModInstance::SessionContract,network_version)==0 &&
    sizeof(decltype(ModInstance::SessionContract::network_version))==32 &&
    __builtin_offsetof(ModInstance::SessionContract,save_version)==32 &&
    sizeof(decltype(ModInstance::SessionContract::save_version))==32 &&
    __builtin_offsetof(ModInstance::SessionContract,feature)==64 &&
    sizeof(decltype(ModInstance::SessionContract::feature))==32 &&
    __builtin_offsetof(ModInstance::SessionContract,rules)==144 &&
    sizeof(decltype(ModInstance::SessionContract::rules))==48, "Check session_contract defaults");
static_assert(sizeof(ModInstance::sid_counter) == 4, "Global layout of ModInstance::sid_counter");
static_assert(
    sizeof(ModInstance::OnlineAdapter)==72 &&
    __builtin_offsetof(ModInstance::OnlineAdapter,mod_id)==0 &&
    std::is_same<decltype(ModInstance::OnlineAdapter::mod_id),std::string>::value &&
    __builtin_offsetof(ModInstance::OnlineAdapter,version)==32 &&
    std::is_same<decltype(ModInstance::OnlineAdapter::version),std::string>::value, "Check ModInstance::OnlineAdapter destruction");
static_assert(
    sizeof(ModInstance::OnlineAdapter)==72 &&
    __builtin_offsetof(ModInstance::OnlineAdapter,mod_id)==0 &&
    sizeof(decltype(ModInstance::OnlineAdapter::mod_id))==32 &&
    __builtin_offsetof(ModInstance::OnlineAdapter,version)==32 &&
    sizeof(decltype(ModInstance::OnlineAdapter::version))==32, "Check online_adapter defaults");
static_assert(
    sizeof(ModInstance::LobbySetting)==280 &&
    __builtin_offsetof(ModInstance::LobbySetting,key)==0 &&
    std::is_same<decltype(ModInstance::LobbySetting::key),std::string>::value &&
    __builtin_offsetof(ModInstance::LobbySetting,label)==32 &&
    std::is_same<decltype(ModInstance::LobbySetting::label),std::string>::value &&
    __builtin_offsetof(ModInstance::LobbySetting,description)==64 &&
    std::is_same<decltype(ModInstance::LobbySetting::description),std::string>::value &&
    __builtin_offsetof(ModInstance::LobbySetting,modes)==96 &&
    std::is_same<decltype(ModInstance::LobbySetting::modes),std::string>::value &&
    __builtin_offsetof(ModInstance::LobbySetting,depends_on)==128 &&
    std::is_same<decltype(ModInstance::LobbySetting::depends_on),std::string>::value &&
    __builtin_offsetof(ModInstance::LobbySetting,placement)==160 &&
    std::is_same<decltype(ModInstance::LobbySetting::placement),std::string>::value &&
    __builtin_offsetof(ModInstance::LobbySetting,choices)==192 &&
    std::is_same<decltype(ModInstance::LobbySetting::choices),std::vector<std::string>>::value &&
    __builtin_offsetof(ModInstance::LobbySetting,path)==240 &&
    std::is_same<decltype(ModInstance::LobbySetting::path),std::string>::value, "Check ModInstance::LobbySetting destruction");
static_assert(
    sizeof(ModInstance::LobbySetting)==280 &&
    __builtin_offsetof(ModInstance::LobbySetting,key)==0 &&
    sizeof(decltype(ModInstance::LobbySetting::key))==32 &&
    __builtin_offsetof(ModInstance::LobbySetting,label)==32 &&
    sizeof(decltype(ModInstance::LobbySetting::label))==32 &&
    __builtin_offsetof(ModInstance::LobbySetting,description)==64 &&
    sizeof(decltype(ModInstance::LobbySetting::description))==32 &&
    __builtin_offsetof(ModInstance::LobbySetting,modes)==96 &&
    sizeof(decltype(ModInstance::LobbySetting::modes))==32 &&
    __builtin_offsetof(ModInstance::LobbySetting,depends_on)==128 &&
    sizeof(decltype(ModInstance::LobbySetting::depends_on))==32 &&
    __builtin_offsetof(ModInstance::LobbySetting,placement)==160 &&
    sizeof(decltype(ModInstance::LobbySetting::placement))==32 &&
    __builtin_offsetof(ModInstance::LobbySetting,even_team_default)==228 &&
    sizeof(decltype(ModInstance::LobbySetting::even_team_default))==4 &&
    __builtin_offsetof(ModInstance::LobbySetting,path)==240 &&
    sizeof(decltype(ModInstance::LobbySetting::path))==32, "Check lobby_setting defaults");
static_assert(sizeof(ModInstance::MenuItem)==612, "Check menu_item defaults");
static_assert(sizeof(ModInstance::Attribute)==290, "Check attribute defaults");
static_assert(
    sizeof(ModInstance::ModDependency)==56 &&
    __builtin_offsetof(ModInstance::ModDependency,id)==0 &&
    std::is_same<decltype(ModInstance::ModDependency::id),std::string>::value &&
    __builtin_offsetof(ModInstance::ModDependency,versions)==32 &&
    std::is_same<decltype(ModInstance::ModDependency::versions),std::vector<std::string>>::value, "Check ModInstance::ModDependency destruction");
static_assert(
    sizeof(ModInstance::ModDependency)==56 &&
    __builtin_offsetof(ModInstance::ModDependency,id)==0 &&
    sizeof(decltype(ModInstance::ModDependency::id))==32, "Check mod_dependency defaults");
static_assert(sizeof(ModInstance::Item)==772, "Check mod_item defaults");
static_assert(sizeof(ModInstance::Pose)==323, "Check pose defaults");
static_assert(sizeof(ModInstance::kValidityPoseNameTooLong) == 16, "Global layout of ModInstance::kValidityPoseNameTooLong");
static_assert(sizeof(ModInstance::kValidityPoseNameMissing) == 16, "Global layout of ModInstance::kValidityPoseNameMissing");
static_assert(sizeof(ModInstance::kValidityPoseCommandTooLong) == 16, "Global layout of ModInstance::kValidityPoseCommandTooLong");
static_assert(sizeof(ModInstance::kValidityPoseCommandMissing) == 16, "Global layout of ModInstance::kValidityPoseCommandMissing");
static_assert(sizeof(ModInstance::kValidityPosePathTooLong) == 16, "Global layout of ModInstance::kValidityPosePathTooLong");
static_assert(sizeof(ModInstance::kValidityPosePathMissing) == 16, "Global layout of ModInstance::kValidityPosePathMissing");
static_assert(
    sizeof(ModInstance::LanguageData)==112 &&
    __builtin_offsetof(ModInstance::LanguageData,language)==0 &&
    sizeof(decltype(ModInstance::LanguageData::language))==32 &&
    __builtin_offsetof(ModInstance::LanguageData,local_language)==32 &&
    sizeof(decltype(ModInstance::LanguageData::local_language))==32 &&
    __builtin_offsetof(ModInstance::LanguageData,per_level_data)==64 &&
    sizeof(decltype(ModInstance::LanguageData::per_level_data))==48, "Check language_data defaults");
static_assert(sizeof(ModInstance::kValidityActivationBreakingErrorMask) == 16, "Global layout of ModInstance::kValidityActivationBreakingErrorMask");
static_assert(sizeof(ModInstance::kValidityUploadSteamworksBlockingMask) == 16, "Global layout of ModInstance::kValidityUploadSteamworksBlockingMask");
static_assert(sizeof(ModInstance)==9208 && alignof(ModInstance)<=alignof(long double), "Check ModInstance allocation");
static_assert(sizeof(ModLoading::instance) == 88, "Global layout of ModLoading::instance");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<ModID>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<ModInstance *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<ModInstance::Item>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<ModInstance::MenuItem>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<ModInstance::Pose>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::map<std::string, ModInstance::LanguageData>) == 48, "container ABI");
static_assert(sizeof(std::map<std::string, double>) == 48, "container ABI");
static_assert(sizeof(std::vector<ModID>) == 24, "container ABI");
static_assert(sizeof(std::vector<ModInstance *>) == 24, "container ABI");
static_assert(sizeof(std::vector<ModInstance::Campaign>) == 24, "container ABI");
static_assert(sizeof(std::vector<ModInstance::Item>) == 24, "container ABI");
static_assert(sizeof(std::vector<ModInstance::Level>) == 24, "container ABI");
static_assert(sizeof(std::vector<ModInstance::LobbySetting>) == 24, "container ABI");
static_assert(sizeof(std::vector<ModInstance::MenuItem>) == 24, "container ABI");
static_assert(sizeof(std::vector<ModInstance::ModDependency>) == 24, "container ABI");
static_assert(sizeof(std::vector<ModInstance::OnlineAdapter>) == 24, "container ABI");
static_assert(sizeof(std::vector<ModInstance::Parameter>) == 24, "container ABI");
static_assert(sizeof(std::vector<ModInstance::Pose>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(ModInstance *) == 8, "Element size for ModInstance *");
static_assert(sizeof(ModLoadingCallback *) == 8, "Element size for ModLoadingCallback *");
static_assert(sizeof(std::string) == 32, "Element size for std::string");

#include "tree_node.h"
static_assert(sizeof(std::initializer_list<std::string *>)==2*sizeof(void*),"braced range layout");
static_assert(sizeof(std::string *)==8,"braced range stride");

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(resources, active_mods_parser_load, ActiveModsParser, &ActiveModsParser::Load, LichField::word, LichField::address);
LICH_SLOT(resources, active_mods_parser_save, ActiveModsParser, &ActiveModsParser::Save, LichField::flag, LichField::address);
LICH_SLOT(resources, mod_loading_callback_mod_activation_change, ModLoadingCallback, &ModLoadingCallback::ModActivationChange, LichField::none, LichField::address);

static_assert(sizeof(ModValidity) == 16 && std::is_trivially_copyable<ModValidity>::value, "Rust value assignment");

static_assert(sizeof(fixed_string<33>) == 33, "Rust construction layout");
static_assert(sizeof(fixed_string<129>) == 129, "Rust construction layout");
static_assert(sizeof(fixed_string<65>) == 65, "Rust construction layout");
static_assert(sizeof(fixed_string<8000>) == 8000, "Rust construction layout");

// Validated mod.xml metadata is constructed and retired in Rust.
static_assert(MOD_ID_MAX_LENGTH == 65 && MOD_VERSION_MAX_LENGTH == 33, "Mod contract layout");
static_assert(sizeof(ModInstance::SessionContract) == 192, "Mod contract layout");
static_assert(sizeof(ModInstance::LobbySetting) == 280, "Mod contract layout");
static_assert(sizeof(ModInstance::OnlineAdapter) == 72, "Mod contract layout");
using LichRulePair = std::map<std::string, double>::value_type;
static_assert(sizeof(std::_Rb_tree_node<LichRulePair>) == 72, "Mod contract layout");
static_assert(offsetof(LichRulePair, second) == 32, "Mod contract layout");

static_assert(sizeof(ModID) == 4 && sizeof(ModValidity) == 16, "Mod masks and IDs");
static_assert(sizeof(ModInstance::Campaign)==1168, "Campaign stride");

static_assert(sizeof(ModInstance::Level)==824 && sizeof(ModInstance::Parameter)==208);
static_assert(__builtin_offsetof(ModInstance::Level,parameter)==616 && __builtin_offsetof(ModInstance::Parameter,parameters)==184);
static_assert(sizeof(ModInstance::Item)==772 && std::is_trivially_copyable<ModInstance::Item>::value);

static_assert(sizeof(ModID)==4 && std::is_trivially_copyable<ModID>::value &&
    std::is_trivially_copyable<ModInstance::Attribute>::value &&
    std::is_trivially_copyable<ModInstance::MenuItem>::value &&
    std::is_trivially_copyable<ModInstance::Pose>::value, "Catalog inline payloads");
static_assert(sizeof(ModInstance::Campaign)==1168 && sizeof(ModInstance::ModDependency)==56 &&
    offsetof(ModInstance::Campaign, attributes)==904 && offsetof(ModInstance::Campaign, requires_online)==1161,
    "Campaign and dependency layout");

using LocalizedEntry0 = std::map<std::string,ModInstance::LanguageData>::value_type;
static_assert(sizeof(std::_Rb_tree_node<LocalizedEntry0>)==176 && offsetof(LocalizedEntry0,second)==32, "Localized node layout");

using LocalizedEntry1 = std::map<std::string,ModInstance::LevelLocalizationData>::value_type;
static_assert(sizeof(std::_Rb_tree_node<LocalizedEntry1>)==128 && offsetof(LocalizedEntry1,second)==32, "Localized node layout");
