// ABI storage, native library calls and class dispatch for Online/pvp_settings.
// Game logic lives in ../src/online/pvp_settings.rs.
#include "support.h"
// One declaration drives option menus, network validation and gameplay values.
#include <Online/character_races.h>
#include <Online/pvp_settings.h>
#include <Online/online.h>
#include <Online/weapon_categories.h>
#include <algorithm>
#include <limits>
#include <numeric>

// SPDX-License-Identifier: Apache-2.0
#include <memory>
#include <JSON/json.h>

namespace PvPRules {
namespace {
using std::string;
static_assert(CharacterRaces::Count == 5 && CharacterRaces::Rabbit == 1 && CharacterRaces::Wolf == 4,
              "Competitive option order must follow the playable race list");
}
}  // namespace PvPRules

namespace { namespace check_CATEGORY_SHOP { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, shop)==100, "Check CATEGORY_SHOP offset"); } }
namespace { namespace check_CATEGORY_SKINS { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, skins)==112, "Check CATEGORY_SKINS offset"); } }
namespace { namespace check_CATEGORY_LABEL { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, label)==32, "Check CATEGORY_LABEL offset"); } }
namespace { namespace check_CATEGORY_CAN_SHEATHE { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, can_sheathe)==108, "Check CATEGORY_CAN_SHEATHE offset"); } }
namespace { namespace check_MOD_INSTANCE_SESSION { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, session)==0, "Check MOD_INSTANCE_SESSION offset"); } }
namespace { namespace check_SESSION_CONTRACT_LOBBY_SETTINGS { using lc_type=ModInstance::SessionContract; static_assert(__builtin_offsetof(lc_type, lobby_settings)==120, "Check SESSION_CONTRACT_LOBBY_SETTINGS offset"); } }
namespace { namespace check_LOBBY_SETTING_TRAIT { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, trait)==272, "Check LOBBY_SETTING_TRAIT offset"); } }
namespace { namespace check_LOBBY_SETTING_ALL_MODE_CHOICES { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, all_mode_choices)==216, "Check LOBBY_SETTING_ALL_MODE_CHOICES offset"); } }
namespace { namespace check_LOBBY_SETTING_CHOICES { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, choices)==192, "Check LOBBY_SETTING_CHOICES offset"); } }
namespace { namespace check_LOBBY_SETTING_KEY { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, key)==0, "Check LOBBY_SETTING_KEY offset"); } }
namespace { namespace check_LOBBY_SETTING_LABEL { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, label)==32, "Check LOBBY_SETTING_LABEL offset"); } }
namespace { namespace check_LOBBY_SETTING_PATH { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, path)==240, "Check LOBBY_SETTING_PATH offset"); } }
namespace { namespace check_LOBBY_SETTING_DESCRIPTION { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, description)==64, "Check LOBBY_SETTING_DESCRIPTION offset"); } }
namespace { namespace check_LOBBY_SETTING_MODES { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, modes)==96, "Check LOBBY_SETTING_MODES offset"); } }
namespace { namespace check_LOBBY_SETTING_DEFAULT_VALUE { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, default_value)==224, "Check LOBBY_SETTING_DEFAULT_VALUE offset"); } }
namespace { namespace check_ONLINE_MODE_SETTINGS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, mode_settings_)==5832, "Check ONLINE_MODE_SETTINGS offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, std::map<std::string, int>>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const std::string, int>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_SKIN_PATH { using lc_type=WeaponCategories::Skin; static_assert(__builtin_offsetof(lc_type, path)==96, "Check SKIN_PATH offset"); } }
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

// Native value semantics used by view/vector.rs.
static_assert(sizeof(ModInstance::LobbySetting)==280, "Rust element width");
static_assert(sizeof(std::string) == 32, "Element size for std::string");

static_assert(sizeof(ModInstance::LobbySetting)==280 && sizeof(WeaponCategories::Category)==136 && sizeof(WeaponCategories::Skin)==136);
