// ABI storage, native library calls and class dispatch for Online/local_profiles.
// Game logic lives in ../src/online/local_profiles.rs.
#include "support.h"
#include <Online/local_profiles.h>
#include <Online/friendly_progression.h>
#include <Online/weapon_categories.h>
#include <Online/online.h>
#include <Online/online_utility.h>
#include <Internal/modloading.h>
#include <Internal/filesystem.h>
#include <Compat/fileio.h>
#include <Logging/logdata.h>
#include <tinyxml.h>

// SPDX-License-Identifier: Apache-2.0
// Only native handles (catalogs, XML, online session and script-visible
// Json::Value objects) cross this boundary. Rust owns the archive and seats.
namespace LocalProfiles {
namespace {
using J = Json::Value;
extern "C" {
unsigned lich_profile_revision();
int lich_profile_call(const char*,const char*,size_t,void*,void(*)(void*,const char*,size_t));
}
struct Result {
    std::string text;
    bool ok;
    J json() const;
};
}

} // namespace LocalProfiles

namespace { namespace check_RESULT_OK { using lc_type=LocalProfiles::Result; static_assert(__builtin_offsetof(lc_type, ok)==32, "Check RESULT_OK offset"); } }
namespace { namespace check_RESULT_TEXT { using lc_type=LocalProfiles::Result; static_assert(__builtin_offsetof(lc_type, text)==0, "Check RESULT_TEXT offset"); } }
namespace { namespace check_MOD_ID_ID { using lc_type=ModID; static_assert(__builtin_offsetof(lc_type, id)==0, "Check MOD_ID_ID offset"); } }
namespace { namespace check_MOD_INSTANCE_ID { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, id)==296, "Check MOD_INSTANCE_ID offset"); } }
namespace { namespace check_MOD_INSTANCE_NAME { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, name)==361, "Check MOD_INSTANCE_NAME offset"); } }
namespace { namespace check_CATEGORY_ID { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, id)==0, "Check CATEGORY_ID offset"); } }
namespace { namespace check_CATEGORY_LABEL { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, label)==32, "Check CATEGORY_LABEL offset"); } }
namespace { namespace check_CATEGORY_SKINS { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, skins)==112, "Check CATEGORY_SKINS offset"); } }
namespace { namespace check_SKIN_ID { using lc_type=WeaponCategories::Skin; static_assert(__builtin_offsetof(lc_type, id)==0, "Check SKIN_ID offset"); } }
namespace { namespace check_SKIN_LABEL { using lc_type=WeaponCategories::Skin; static_assert(__builtin_offsetof(lc_type, label)==32, "Check SKIN_LABEL offset"); } }
namespace { namespace check_SKIN_ARTWORK { using lc_type=WeaponCategories::Skin; static_assert(__builtin_offsetof(lc_type, artwork)==64, "Check SKIN_ARTWORK offset"); } }
namespace { namespace check_SKIN_RARITY { using lc_type=WeaponCategories::Skin; static_assert(__builtin_offsetof(lc_type, rarity)==128, "Check SKIN_RARITY offset"); } }
namespace { namespace check_UPGRADE_DEFINITION_ID { using lc_type=FriendlyProgression::UpgradeDefinition; static_assert(__builtin_offsetof(lc_type, id)==0, "Check UPGRADE_DEFINITION_ID offset"); } }
namespace { namespace check_UPGRADE_DEFINITION_LABEL { using lc_type=FriendlyProgression::UpgradeDefinition; static_assert(__builtin_offsetof(lc_type, label)==32, "Check UPGRADE_DEFINITION_LABEL offset"); } }
namespace { namespace check_UPGRADE_DEFINITION_ARTWORK { using lc_type=FriendlyProgression::UpgradeDefinition; static_assert(__builtin_offsetof(lc_type, artwork)==64, "Check UPGRADE_DEFINITION_ARTWORK offset"); } }
namespace { namespace check_UPGRADE_DEFINITION_PREREQUISITE { using lc_type=FriendlyProgression::UpgradeDefinition; static_assert(__builtin_offsetof(lc_type, prerequisite)==96, "Check UPGRADE_DEFINITION_PREREQUISITE offset"); } }
namespace { namespace check_UPGRADE_DEFINITION_RARITY { using lc_type=FriendlyProgression::UpgradeDefinition; static_assert(__builtin_offsetof(lc_type, rarity)==128, "Check UPGRADE_DEFINITION_RARITY offset"); } }
namespace { namespace check_PLAYER_STATE_PLAYER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, player_id)==0, "Check PLAYER_STATE_PLAYER_ID offset"); } }
namespace { namespace check_PLAYER_STATE_IS_BOT { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, is_bot)==21, "Check PLAYER_STATE_IS_BOT offset"); } }
namespace { namespace check_PLAYER_STATE_PLAYERNAME { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, playername)==24, "Check PLAYER_STATE_PLAYERNAME offset"); } }
namespace { namespace check_PLAYER_STATE_PEER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, peer_id)==4, "Check PLAYER_STATE_PEER_ID offset"); } }
namespace { namespace check_PLAYER_STATE_OBJECT_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, object_id)==56, "Check PLAYER_STATE_OBJECT_ID offset"); } }
namespace { namespace check_PLAYER_STATE_CONNECTED { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, connected)==20, "Check PLAYER_STATE_CONNECTED offset"); } }
namespace { namespace check_ONLINE_ONLINE_SESSION { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, online_session)==2736, "Check ONLINE_ONLINE_SESSION offset"); } }
namespace { namespace check_ONLINE_SESSION_PLAYER_STATES { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, player_states)==448, "Check ONLINE_SESSION_PLAYER_STATES offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const unsigned int, PlayerState>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND offset"); } }
namespace { namespace check_LOBBY_SLOT_ID { using lc_type=LobbySlot; static_assert(__builtin_offsetof(lc_type, id)==0, "Check LOBBY_SLOT_ID offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const unsigned int, PlayerState>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
static_assert(
    sizeof(LocalProfiles::Result)==40 &&
    __builtin_offsetof(LocalProfiles::Result,text)==0 &&
    std::is_same<decltype(LocalProfiles::Result::text),std::string>::value, "Check LocalProfiles::Result destruction");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(FriendlyProgression::UpgradeDefinition)==136, "Rust element width");
