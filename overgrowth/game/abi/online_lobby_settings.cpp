// ABI storage, native library calls and class dispatch for Online/lobby_settings.
// Game logic lives in ../src/online/lobby_settings.rs.
#include "support.h"
// C++ UniformRandomBitGenerator facade. Keep libstdc++'s original choice
// of distributions and shuffling algorithm. Each engine owns its Rust state.
#include <cstdint>
#include <mutex>

// Host-owned per-mode settings declared by active mods. Apache-2.0.
#include <Online/online.h>
#include <Online/pvp_settings.h>
#include <Internal/modloading.h>
#include <JSON/json.h>

namespace {
// Keep legacy PvP saves readable, but never use their old co-op settings.
}

namespace { namespace check_LOBBY_SETTING_KEY { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, key)==0, "Check LOBBY_SETTING_KEY offset"); } }
namespace { namespace check_LOBBY_SETTING_LABEL { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, label)==32, "Check LOBBY_SETTING_LABEL offset"); } }
namespace { namespace check_LOBBY_SETTING_DESCRIPTION { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, description)==64, "Check LOBBY_SETTING_DESCRIPTION offset"); } }
namespace { namespace check_LOBBY_SETTING_MODES { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, modes)==96, "Check LOBBY_SETTING_MODES offset"); } }
namespace { namespace check_LOBBY_SETTING_DEPENDS_ON { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, depends_on)==128, "Check LOBBY_SETTING_DEPENDS_ON offset"); } }
namespace { namespace check_LOBBY_SETTING_PLACEMENT { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, placement)==160, "Check LOBBY_SETTING_PLACEMENT offset"); } }
namespace { namespace check_LOBBY_SETTING_CHOICES { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, choices)==192, "Check LOBBY_SETTING_CHOICES offset"); } }
namespace { namespace check_LOBBY_SETTING_ALL_MODE_CHOICES { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, all_mode_choices)==216, "Check LOBBY_SETTING_ALL_MODE_CHOICES offset"); } }
namespace { namespace check_LOBBY_SETTING_DEFAULT_VALUE { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, default_value)==224, "Check LOBBY_SETTING_DEFAULT_VALUE offset"); } }
namespace { namespace check_LOBBY_SETTING_EVEN_TEAM_DEFAULT { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, even_team_default)==228, "Check LOBBY_SETTING_EVEN_TEAM_DEFAULT offset"); } }
namespace { namespace check_LOBBY_SETTING_LIVE { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, live)==232, "Check LOBBY_SETTING_LIVE offset"); } }
namespace { namespace check_LOBBY_SETTING_PATH { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, path)==240, "Check LOBBY_SETTING_PATH offset"); } }
namespace { namespace check_LOBBY_SETTING_TRAIT { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, trait)==272, "Check LOBBY_SETTING_TRAIT offset"); } }
namespace { namespace check_MOD_INSTANCE_SESSION { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, session)==0, "Check MOD_INSTANCE_SESSION offset"); } }
namespace { namespace check_SESSION_CONTRACT_LOBBY_SETTINGS { using lc_type=ModInstance::SessionContract; static_assert(__builtin_offsetof(lc_type, lobby_settings)==120, "Check SESSION_CONTRACT_LOBBY_SETTINGS offset"); } }
namespace { namespace check_ONLINE_MODE_SETTINGS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, mode_settings_)==5832, "Check ONLINE_MODE_SETTINGS offset"); } }
namespace { namespace check_ONLINE_LOBBY_BUILD { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, lobby_build_)==6816, "Check ONLINE_LOBBY_BUILD offset"); } }
namespace { namespace check_ONLINE_LOBBY_MODE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, lobby_mode_)==6824, "Check ONLINE_LOBBY_MODE offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, std::map<std::string, int>>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const std::string, int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const std::string, int>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_PAIR_FIRST_2 { using lc_type=std::pair<const std::string, std::map<std::string, int>>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_2 offset"); } }
namespace { namespace check_ONLINE_LOBBY_VARIANTS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, lobby_variants_)==5880, "Check ONLINE_LOBBY_VARIANTS offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<const std::string, Online::SelectedVariant>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_SELECTED_VARIANT_NAME { using lc_type=Online::SelectedVariant; static_assert(__builtin_offsetof(lc_type, name)==0, "Check SELECTED_VARIANT_NAME offset"); } }
namespace { namespace check_PAIR_FIRST_3 { using lc_type=std::pair<const std::string, Online::SelectedVariant>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_3 offset"); } }
namespace { namespace check_SELECTED_VARIANT_DESCRIPTION { using lc_type=Online::SelectedVariant; static_assert(__builtin_offsetof(lc_type, description)==32, "Check SELECTED_VARIANT_DESCRIPTION offset"); } }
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
    sizeof(Online::SelectedVariant)==64 &&
    __builtin_offsetof(Online::SelectedVariant,name)==0 &&
    std::is_same<decltype(Online::SelectedVariant::name),std::string>::value &&
    __builtin_offsetof(Online::SelectedVariant,description)==32 &&
    std::is_same<decltype(Online::SelectedVariant::description),std::string>::value, "Check Online::SelectedVariant destruction");

// Storage managed by view/owners.rs.
static_assert(sizeof(std::map<std::string, Online::SelectedVariant>) == 48, "container ABI");
static_assert(sizeof(std::map<std::string, std::map<std::string, int>>) == 48, "container ABI");

#include "tree_node.h"

static_assert(sizeof(std::_Rb_tree_node<std::pair<const std::string, std::map<std::string, int>>>) == 112,
              "Mode setting group node");
static_assert(sizeof(std::_Rb_tree_node<std::pair<const std::string, int>>) == 72,
              "Mode setting node");
static_assert(sizeof(std::_Rb_tree_node<std::pair<const std::string, Online::SelectedVariant>>) == 128,
              "Mode variant node");
