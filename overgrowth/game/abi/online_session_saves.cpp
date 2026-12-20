// ABI storage, native library calls and class dispatch for Online/session_saves.
// Game logic lives in ../src/online/session_saves.rs.
#include "support.h"
// Host-local session saves. The manifest is replaced only after the thumbnail
// and the complete replacement manifest have been written successfully.
#include <Online/session_saves.h>
#include <Online/session_mods.h>
#include <Online/match_score.h>
#include <Online/pvp_settings.h>
#include <Online/online.h>
#include <Online/friendly_progression.h>
#include <Online/challenge_scaling.h>
#include <Online/weapon_inventory.h>
#include <Online/Message/set_object_enabled_message.h>
#include <Main/engine.h>
#include <Main/scenegraph.h>
#include <Game/scriptablecampaign.h>
#include <Game/level.h>
#include <Editors/map_editor.h>
#include <Graphics/graphics.h>
#include <Images/stbimage_wrapper.h>
#include <Internal/modloading.h>
#include <Graphics/local_viewport.h>
#include <UserInput/input.h>
#include <Internal/filesystem.h>
#include <Compat/fileio.h>
#include <Objects/hotspot.h>
#include <Objects/movementobject.h>
#include <JSON/json.h>
#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdio>
#include <ctime>
#include <set>

namespace SessionSaves {
namespace {
constexpr int kWidth = 256, kHeight = 144;
constexpr size_t kMaxBytes = 16 * 1024 * 1024;
static_assert(kWidth == 256 && kHeight == 144, "thumbnail dimensions changed");
static_assert(kSlots == 7 && Online::Original == 0 && Online::PvPWeapons == 3, "save schema changed");
static_assert(ChallengeScaling::kRetryReliefCap == .25 && ChallengeScaling::kPressureCap == 1.5 &&
              LobbyAuthority::kMaxSlots == 4096, "save limits changed");
}  // namespace

}  // namespace SessionSaves

namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<std::_Rb_tree_const_iterator<int>, bool>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level)==40, "Check SCENE_GRAPH_LEVEL offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_MAP_EDITOR_STATE { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, state_)==0, "Check MAP_EDITOR_STATE offset"); } }
namespace { namespace check_PLAYER_STATE_PLAYER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, player_id)==0, "Check PLAYER_STATE_PLAYER_ID offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CONTROLLED { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, controlled)==792, "Check MOVEMENT_OBJECT_CONTROLLED offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CONTROLLER_ID { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, controller_id)==1208, "Check MOVEMENT_OBJECT_CONTROLLER_ID offset"); } }
namespace { namespace check_OBJECT_EXCLUDE_FROM_SAVE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, exclude_from_save)==228, "Check OBJECT_EXCLUDE_FROM_SAVE offset"); } }
namespace { namespace check_OBJECT_CREATED_ON_THE_FLY { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, created_on_the_fly)==225, "Check OBJECT_CREATED_ON_THE_FLY offset"); } }
namespace { namespace check_SCENE_GRAPH_HOTSPOTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, hotspots_)==13432, "Check SCENE_GRAPH_HOTSPOTS offset"); } }
namespace { namespace check_SCENE_GRAPH_MOVEMENT_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, movement_objects_)==13336, "Check SCENE_GRAPH_MOVEMENT_OBJECTS offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_POSITION { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, position)==1492, "Check MOVEMENT_OBJECT_POSITION offset"); } }
namespace { namespace check_OBJECT_ENABLED { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, enabled_)==45, "Check OBJECT_ENABLED offset"); } }
namespace { namespace check_SAVED_VITALS_KNOCKED_OUT { using lc_type=Online::SavedVitals; static_assert(__builtin_offsetof(lc_type, knocked_out)==0, "Check SAVED_VITALS_KNOCKED_OUT offset"); } }
namespace { namespace check_SAVED_VITALS_TEMP_HEALTH { using lc_type=Online::SavedVitals; static_assert(__builtin_offsetof(lc_type, temp_health)==4, "Check SAVED_VITALS_TEMP_HEALTH offset"); } }
namespace { namespace check_SAVED_VITALS_BLOOD_HEALTH { using lc_type=Online::SavedVitals; static_assert(__builtin_offsetof(lc_type, blood_health)==8, "Check SAVED_VITALS_BLOOD_HEALTH offset"); } }
namespace { namespace check_SAVED_VITALS_PERMANENT_HEALTH { using lc_type=Online::SavedVitals; static_assert(__builtin_offsetof(lc_type, permanent_health)==12, "Check SAVED_VITALS_PERMANENT_HEALTH offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_VELOCITY { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, velocity)==1504, "Check MOVEMENT_OBJECT_VELOCITY offset"); } }
namespace { namespace check_PLAYER_STATE_IS_BOT { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, is_bot)==21, "Check PLAYER_STATE_IS_BOT offset"); } }
namespace { namespace check_BUILD_RECRUITED { using lc_type=FriendlyProgression::Build; static_assert(__builtin_offsetof(lc_type, recruited)==244, "Check BUILD_RECRUITED offset"); } }
namespace { namespace check_CAMPAIGN_ID { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, id)==0, "Check CAMPAIGN_ID offset"); } }
namespace { namespace check_CAMPAIGN_LEVELS { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, levels)==928, "Check CAMPAIGN_LEVELS offset"); } }
namespace { namespace check_LEVEL_ID { using lc_type=ModInstance::Level; static_assert(__builtin_offsetof(lc_type, id)==0, "Check LEVEL_ID offset"); } }
namespace { namespace check_ENGINE_WAITING_FOR_INPUT { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, waiting_for_input_)==6648, "Check ENGINE_WAITING_FOR_INPUT offset"); } }
namespace { namespace check_ONLINE_HOST_STARTED_LEVEL { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, host_started_level)==2728, "Check ONLINE_HOST_STARTED_LEVEL offset"); } }
namespace { namespace check_PLAYER_STATE_CONNECTED { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, connected)==20, "Check PLAYER_STATE_CONNECTED offset"); } }
namespace { namespace check_PLAYER_STATE_OBJECT_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, object_id)==56, "Check PLAYER_STATE_OBJECT_ID offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_AS_CONTEXT { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, as_context)==1056, "Check MOVEMENT_OBJECT_AS_CONTEXT offset"); } }
namespace { namespace check_ONLINE_PENDING_REVIVES { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, pending_revives)==6376, "Check ONLINE_PENDING_REVIVES offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<MovementObject *, Json::Value>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_GRAPHICS_WINDOW_DIMS { using lc_type=Graphics; static_assert(__builtin_offsetof(lc_type, window_dims)==1748, "Check GRAPHICS_WINDOW_DIMS offset"); } }
namespace { namespace check_PLAYER_STATE_SCREEN { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, screen)==16, "Check PLAYER_STATE_SCREEN offset"); } }
namespace { namespace check_RECT_LEFT { using lc_type=LocalViewports::Rect; static_assert(__builtin_offsetof(lc_type, left)==0, "Check RECT_LEFT offset"); } }
namespace { namespace check_RECT_BOTTOM { using lc_type=LocalViewports::Rect; static_assert(__builtin_offsetof(lc_type, bottom)==4, "Check RECT_BOTTOM offset"); } }
namespace { namespace check_RECT_RIGHT { using lc_type=LocalViewports::Rect; static_assert(__builtin_offsetof(lc_type, right)==8, "Check RECT_RIGHT offset"); } }
namespace { namespace check_RECT_TOP { using lc_type=LocalViewports::Rect; static_assert(__builtin_offsetof(lc_type, top)==12, "Check RECT_TOP offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL_NAME { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level_name_)==4824, "Check SCENE_GRAPH_LEVEL_NAME offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<std::string, std::string>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_CAMPAIGN_TITLE { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, title)==65, "Check CAMPAIGN_TITLE offset"); } }
namespace { namespace check_LEVEL_TITLE { using lc_type=ModInstance::Level; static_assert(__builtin_offsetof(lc_type, title)==33, "Check LEVEL_TITLE offset"); } }
static_assert(
    sizeof(Online::SavedVitals)==16 &&
    __builtin_offsetof(Online::SavedVitals,knocked_out)==0 &&
    sizeof(decltype(Online::SavedVitals::knocked_out))==4 &&
    __builtin_offsetof(Online::SavedVitals,temp_health)==4 &&
    sizeof(decltype(Online::SavedVitals::temp_health))==4 &&
    __builtin_offsetof(Online::SavedVitals,blood_health)==8 &&
    sizeof(decltype(Online::SavedVitals::blood_health))==4 &&
    __builtin_offsetof(Online::SavedVitals,permanent_health)==12 &&
    sizeof(decltype(Online::SavedVitals::permanent_health))==4, "Check saved_vitals defaults");
static_assert(
    sizeof(FriendlyProgression::Build)==256 &&
    __builtin_offsetof(FriendlyProgression::Build,weapons)==80 &&
    std::is_same<decltype(FriendlyProgression::Build::weapons),std::array<FriendlyProgression::AssignedWeapon,4>>::value, "Check FriendlyProgression::Build destruction");

// Storage managed by view/owners.rs.
static_assert(sizeof(std::vector<std::pair<MovementObject *, Json::Value>>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(std::pair<MovementObject *, Json::Value>)==32, "Rust element width");
static_assert(sizeof(unsigned char) == 1, "Element size for unsigned char");
using LcPair0 = std::pair<MovementObject *, Json::Value>;
static_assert(offsetof(LcPair0, first)==0 && offsetof(LcPair0, second)==8, "pair construction layout");
static_assert(sizeof(std::unique_ptr<ASContext>)==1*sizeof(void*),"deleter layout");
