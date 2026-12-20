// ABI storage, native library calls and class dispatch for Scripting/angelscript/lobby_bindings.
// Game logic lives in ../src/scripting/angelscript/lobby_bindings.rs.
#include "support.h"
#include "tree_node.h"
// Local lobby forms and device ownership. Apache-2.0.
#include <Online/local_profiles.h>
#include <Online/host_directory.h>
#include "lobby_bindings.h"
#include <Scripting/angelscript/ascontext.h>
#include <Scripting/angelscript/add_on/scriptarray/scriptarray.h>
#include <Online/online.h>
#include <Online/player_sight.h>
#include <Online/waypoint_hud.h>
#include <Online/pvp_settings.h>
#include <Online/friendly_progression.h>
#include <Online/session_saves.h>
#include <Online/session_mods.h>
#include <Online/online_utility.h>
#include <Main/engine.h>
#include <GUI/player_menu_context.h>
#include <Internal/config.h>
#include <Internal/modloading.h>
#include <UserInput/input.h>
#include <JSON/json.h>
#include <SDL.h>
#include <imgui.h>
#include <imgui_internal.h>
#include <algorithm>
#include <functional>
#include <map>
#include <set>
#include <sstream>
#include <cstdlib>

namespace {
struct LobbyPlayer {
    unsigned id = 0;
    std::string name;
    int local_index = 0;
    bool local = false;
    bool host = false;
    bool leader = false;
    bool bot = false;
    int bot_ai = 0;
    int bot_difficulty = 0;
    int team = 1;
    int lobby_team = 1;
    int next_team = 0;
    int screen = 0;
    bool connected = true;
    bool placeholder = false;
    bool team_reserved = false;
    std::string slot_uid;
    int slot_index = 0;
};

using LobbyOption = ModInstance::LobbySetting;

unsigned MenuLocalPlayer();

struct JoinedDevice { std::string identity; int local = -1; };
static_assert(sizeof(lc::TreeLayout<std::map<int, JoinedDevice>>::Node)==80 && sizeof(lc::TreeLayout<std::map<int, JoinedDevice>>::Value)==48 && __builtin_offsetof(lc::TreeLayout<std::map<int, JoinedDevice>>::Value,second)==8, "Rust Tree entry");
static_assert(sizeof(lc::TreeLayout<std::map<std::string, std::vector<int>>>::Node)==88 && sizeof(lc::TreeLayout<std::map<std::string, std::vector<int>>>::Value)==56 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, std::vector<int>>>::Value,second)==32, "Rust Tree entry");
// Captured at button activation, before network connection or text-entry delays.

static_assert(sizeof(lc::TreeLayout<std::set<int>>::Node)==40 && sizeof(lc::TreeLayout<std::set<int>>::Value)==4, "Rust Tree entry");
struct DeviceProfile { std::string name; std::map<std::string, std::string> settings; };
static_assert(sizeof(lc::TreeLayout<std::map<std::string, DeviceProfile>>::Node)==144 && sizeof(lc::TreeLayout<std::map<std::string, DeviceProfile>>::Value)==112 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, DeviceProfile>>::Value,second)==32, "Rust Tree entry");

}

namespace { namespace check_MOD_INSTANCE_SESSION { using lc_type=ModInstance; static_assert(__builtin_offsetof(lc_type, session)==0, "Check MOD_INSTANCE_SESSION offset"); } }
namespace { namespace check_SESSION_CONTRACT_LOBBY_SETTINGS { using lc_type=ModInstance::SessionContract; static_assert(__builtin_offsetof(lc_type, lobby_settings)==120, "Check SESSION_CONTRACT_LOBBY_SETTINGS offset"); } }
namespace { namespace check_LOBBY_SETTING_KEY { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, key)==0, "Check LOBBY_SETTING_KEY offset"); } }
namespace { namespace check_LOBBY_SETTING_TRAIT { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, trait)==272, "Check LOBBY_SETTING_TRAIT offset"); } }
namespace { namespace check_SESSION_CONTRACT_FEATURE { using lc_type=ModInstance::SessionContract; static_assert(__builtin_offsetof(lc_type, feature)==64, "Check SESSION_CONTRACT_FEATURE offset"); } }
namespace { namespace check_LOBBY_SETTING_PLACEMENT { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, placement)==160, "Check LOBBY_SETTING_PLACEMENT offset"); } }
namespace { namespace check_LOBBY_SETTING_MODES { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, modes)==96, "Check LOBBY_SETTING_MODES offset"); } }
namespace { namespace check_LOBBY_SETTING_DEPENDS_ON { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, depends_on)==128, "Check LOBBY_SETTING_DEPENDS_ON offset"); } }
namespace { namespace check_LOBBY_SETTING_PATH { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, path)==240, "Check LOBBY_SETTING_PATH offset"); } }
namespace { namespace check_LOBBY_SETTING_LABEL { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, label)==32, "Check LOBBY_SETTING_LABEL offset"); } }
namespace { namespace check_LOBBY_SETTING_CHOICES { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, choices)==192, "Check LOBBY_SETTING_CHOICES offset"); } }
namespace { namespace check_PLAYER_STATE_PLAYER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, player_id)==0, "Check PLAYER_STATE_PLAYER_ID offset"); } }
namespace { namespace check_PLAYER_STATE_LOCAL_INDEX { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, local_index)==8, "Check PLAYER_STATE_LOCAL_INDEX offset"); } }
namespace { namespace check_PLAYER_STATE_PEER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, peer_id)==4, "Check PLAYER_STATE_PEER_ID offset"); } }
namespace { namespace check_PEER_PEER_ID { using lc_type=Peer; static_assert(__builtin_offsetof(lc_type, peer_id)==0, "Check PEER_PEER_ID offset"); } }
namespace { namespace check_CONTEXT_LOCAL_INDEX { using lc_type=PlayerMenuUI::Context; static_assert(__builtin_offsetof(lc_type, local_index)==4, "Check CONTEXT_LOCAL_INDEX offset"); } }
namespace { namespace check_ENGINE_CURRENT_ENGINE_STATE { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, current_engine_state_)==368, "Check ENGINE_CURRENT_ENGINE_STATE offset"); } }
namespace { namespace check_ENGINE_STATE_TYPE { using lc_type=EngineState; static_assert(__builtin_offsetof(lc_type, type)==0, "Check ENGINE_STATE_TYPE offset"); } }
namespace { namespace check_ENGINE_CURRENT_MENU_PLAYER { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, current_menu_player)==88, "Check ENGINE_CURRENT_MENU_PLAYER offset"); } }
namespace { namespace check_ENGINE_USER_PAUSED { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, user_paused)==48, "Check ENGINE_USER_PAUSED offset"); } }
namespace { namespace check_PLAYER_STATE_IS_BOT { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, is_bot)==21, "Check PLAYER_STATE_IS_BOT offset"); } }
namespace { namespace check_LOBBY_SLOT_ID { using lc_type=LobbySlot; static_assert(__builtin_offsetof(lc_type, id)==0, "Check LOBBY_SLOT_ID offset"); } }
namespace { namespace check_LOBBY_SLOT_NAME { using lc_type=LobbySlot; static_assert(__builtin_offsetof(lc_type, name)==40, "Check LOBBY_SLOT_NAME offset"); } }
namespace { namespace check_PLAYER_STATE_PLAYERNAME { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, playername)==24, "Check PLAYER_STATE_PLAYERNAME offset"); } }
namespace { namespace check_PLAYER_STATE_TEAM { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, team)==12, "Check PLAYER_STATE_TEAM offset"); } }
namespace { namespace check_LOBBY_SLOT_TEAM { using lc_type=LobbySlot; static_assert(__builtin_offsetof(lc_type, team)==72, "Check LOBBY_SLOT_TEAM offset"); } }
namespace { namespace check_LOBBY_SLOT_IS_BOT { using lc_type=LobbySlot; static_assert(__builtin_offsetof(lc_type, is_bot)==89, "Check LOBBY_SLOT_IS_BOT offset"); } }
namespace { namespace check_LOBBY_SLOT_ORDER { using lc_type=LobbySlot; static_assert(__builtin_offsetof(lc_type, order)==4, "Check LOBBY_SLOT_ORDER offset"); } }
namespace { namespace check_LOBBY_PLAYER_ID { using lc_type=LobbyPlayer; static_assert(__builtin_offsetof(lc_type, id)==0, "Check LOBBY_PLAYER_ID offset"); } }
namespace { namespace check_LOBBY_PLAYER_SLOT_UID { using lc_type=LobbyPlayer; static_assert(__builtin_offsetof(lc_type, slot_uid)==80, "Check LOBBY_PLAYER_SLOT_UID offset"); } }
namespace { namespace check_LOBBY_SLOT_UID { using lc_type=LobbySlot; static_assert(__builtin_offsetof(lc_type, uid)==8, "Check LOBBY_SLOT_UID offset"); } }
namespace { namespace check_LOBBY_PLAYER_SLOT_INDEX { using lc_type=LobbyPlayer; static_assert(__builtin_offsetof(lc_type, slot_index)==112, "Check LOBBY_PLAYER_SLOT_INDEX offset"); } }
namespace { namespace check_LOBBY_SLOT_TEAM_RESERVED { using lc_type=LobbySlot; static_assert(__builtin_offsetof(lc_type, team_reserved)==76, "Check LOBBY_SLOT_TEAM_RESERVED offset"); } }
namespace { namespace check_LOBBY_PLAYER_TEAM_RESERVED { using lc_type=LobbyPlayer; static_assert(__builtin_offsetof(lc_type, team_reserved)==74, "Check LOBBY_PLAYER_TEAM_RESERVED offset"); } }
namespace { namespace check_LOBBY_PLAYER_NAME { using lc_type=LobbyPlayer; static_assert(__builtin_offsetof(lc_type, name)==8, "Check LOBBY_PLAYER_NAME offset"); } }
namespace { namespace check_LOBBY_PLAYER_LOBBY_TEAM { using lc_type=LobbyPlayer; static_assert(__builtin_offsetof(lc_type, lobby_team)==60, "Check LOBBY_PLAYER_LOBBY_TEAM offset"); } }
namespace { namespace check_LOBBY_PLAYER_TEAM { using lc_type=LobbyPlayer; static_assert(__builtin_offsetof(lc_type, team)==56, "Check LOBBY_PLAYER_TEAM offset"); } }
namespace { namespace check_LOBBY_PLAYER_BOT { using lc_type=LobbyPlayer; static_assert(__builtin_offsetof(lc_type, bot)==47, "Check LOBBY_PLAYER_BOT offset"); } }
namespace { namespace check_LOBBY_SLOT_BOT_AI { using lc_type=LobbySlot; static_assert(__builtin_offsetof(lc_type, bot_ai)==92, "Check LOBBY_SLOT_BOT_AI offset"); } }
namespace { namespace check_LOBBY_PLAYER_BOT_AI { using lc_type=LobbyPlayer; static_assert(__builtin_offsetof(lc_type, bot_ai)==48, "Check LOBBY_PLAYER_BOT_AI offset"); } }
namespace { namespace check_LOBBY_SLOT_BOT_DIFFICULTY { using lc_type=LobbySlot; static_assert(__builtin_offsetof(lc_type, bot_difficulty)==96, "Check LOBBY_SLOT_BOT_DIFFICULTY offset"); } }
namespace { namespace check_LOBBY_PLAYER_BOT_DIFFICULTY { using lc_type=LobbyPlayer; static_assert(__builtin_offsetof(lc_type, bot_difficulty)==52, "Check LOBBY_PLAYER_BOT_DIFFICULTY offset"); } }
namespace { namespace check_LOBBY_SLOT_NEXT_TEAM { using lc_type=LobbySlot; static_assert(__builtin_offsetof(lc_type, next_team)==80, "Check LOBBY_SLOT_NEXT_TEAM offset"); } }
namespace { namespace check_LOBBY_PLAYER_NEXT_TEAM { using lc_type=LobbyPlayer; static_assert(__builtin_offsetof(lc_type, next_team)==64, "Check LOBBY_PLAYER_NEXT_TEAM offset"); } }
namespace { namespace check_LOBBY_PLAYER_PLACEHOLDER { using lc_type=LobbyPlayer; static_assert(__builtin_offsetof(lc_type, placeholder)==73, "Check LOBBY_PLAYER_PLACEHOLDER offset"); } }
namespace { namespace check_PLAYER_STATE_CONNECTED { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, connected)==20, "Check PLAYER_STATE_CONNECTED offset"); } }
namespace { namespace check_LOBBY_PLAYER_CONNECTED { using lc_type=LobbyPlayer; static_assert(__builtin_offsetof(lc_type, connected)==72, "Check LOBBY_PLAYER_CONNECTED offset"); } }
namespace { namespace check_LOBBY_PLAYER_LOCAL_INDEX { using lc_type=LobbyPlayer; static_assert(__builtin_offsetof(lc_type, local_index)==40, "Check LOBBY_PLAYER_LOCAL_INDEX offset"); } }
namespace { namespace check_LOBBY_PLAYER_LOCAL { using lc_type=LobbyPlayer; static_assert(__builtin_offsetof(lc_type, local)==44, "Check LOBBY_PLAYER_LOCAL offset"); } }
namespace { namespace check_LOBBY_PLAYER_HOST { using lc_type=LobbyPlayer; static_assert(__builtin_offsetof(lc_type, host)==45, "Check LOBBY_PLAYER_HOST offset"); } }
namespace { namespace check_LOBBY_PLAYER_LEADER { using lc_type=LobbyPlayer; static_assert(__builtin_offsetof(lc_type, leader)==46, "Check LOBBY_PLAYER_LEADER offset"); } }
namespace { namespace check_PLAYER_STATE_OBJECT_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, object_id)==56, "Check PLAYER_STATE_OBJECT_ID offset"); } }
namespace { namespace check_PLAYER_STATE_SCREEN { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, screen)==16, "Check PLAYER_STATE_SCREEN offset"); } }
namespace { namespace check_LOBBY_PLAYER_SCREEN { using lc_type=LobbyPlayer; static_assert(__builtin_offsetof(lc_type, screen)==68, "Check LOBBY_PLAYER_SCREEN offset"); } }
namespace { namespace check_ONLINE_MODE_SETTINGS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, mode_settings_)==5832, "Check ONLINE_MODE_SETTINGS offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const std::string, std::map<std::string, int>>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const std::string, int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const std::string, int>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_IM_GUI_CONTEXT_NAV_ACTIVATE_ID { using lc_type=ImGuiContext; static_assert(__builtin_offsetof(lc_type, NavActivateId)==7712, "Check IM_GUI_CONTEXT_NAV_ACTIVATE_ID offset"); } }
namespace { namespace check_IM_GUI_CONTEXT_LAST_ITEM_DATA { using lc_type=ImGuiContext; static_assert(__builtin_offsetof(lc_type, LastItemData)==7376, "Check IM_GUI_CONTEXT_LAST_ITEM_DATA offset"); } }
namespace { namespace check_IM_GUI_LAST_ITEM_DATA_ID { using lc_type=ImGuiLastItemData; static_assert(__builtin_offsetof(lc_type, ID)==0, "Check IM_GUI_LAST_ITEM_DATA_ID offset"); } }
namespace { namespace check_IM_GUI_CONTEXT_NAV_INPUT_SOURCE { using lc_type=ImGuiContext; static_assert(__builtin_offsetof(lc_type, NavInputSource)==7756, "Check IM_GUI_CONTEXT_NAV_INPUT_SOURCE offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<const int, ReferenceCounter<Input::JoystickStruct>>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_JOYSTICK_STRUCT_JOYSTICK { using lc_type=Input::JoystickStruct; static_assert(__builtin_offsetof(lc_type, joystick)==40, "Check JOYSTICK_STRUCT_JOYSTICK offset"); } }
namespace { namespace check_PAIR_FIRST_2 { using lc_type=std::pair<const int, ReferenceCounter<Input::JoystickStruct>>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_2 offset"); } }
namespace { namespace check_JOYSTICK_STRUCT_SDL_JOYSTICK { using lc_type=Input::JoystickStruct; static_assert(__builtin_offsetof(lc_type, sdl_joystick)==0, "Check JOYSTICK_STRUCT_SDL_JOYSTICK offset"); } }
namespace { namespace check_DEVICE_PROFILE_NAME { using lc_type=DeviceProfile; static_assert(__builtin_offsetof(lc_type, name)==0, "Check DEVICE_PROFILE_NAME offset"); } }
namespace { namespace check_CONFIG_MAP { using lc_type=Config; static_assert(__builtin_offsetof(lc_type, map_)==0, "Check CONFIG_MAP offset"); } }
namespace { namespace check_PAIR_FIRST_3 { using lc_type=std::pair<const std::string, ConfigVal>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_3 offset"); } }
namespace { namespace check_DEVICE_PROFILE_SETTINGS { using lc_type=DeviceProfile; static_assert(__builtin_offsetof(lc_type, settings)==32, "Check DEVICE_PROFILE_SETTINGS offset"); } }
namespace { namespace check_PAIR_SECOND_4 { using lc_type=std::pair<const std::string, ConfigVal>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_4 offset"); } }
namespace { namespace check_CONFIG_VAL_DATA { using lc_type=ConfigVal; static_assert(__builtin_offsetof(lc_type, data)==0, "Check CONFIG_VAL_DATA offset"); } }
namespace { namespace check_PAIR_SECOND_5 { using lc_type=std::pair<const std::string, DeviceProfile>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_5 offset"); } }
namespace { namespace check_PAIR_FIRST_4 { using lc_type=std::pair<const std::string, std::string>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_4 offset"); } }
namespace { namespace check_PAIR_SECOND_6 { using lc_type=std::pair<const std::string, std::string>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_6 offset"); } }
namespace { namespace check_PAIR_SECOND_7 { using lc_type=std::pair<const std::string, std::vector<int>>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_7 offset"); } }
namespace { namespace check_PAIR_FIRST_5 { using lc_type=std::pair<const std::string, std::vector<int>>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_5 offset"); } }
namespace { namespace check_PAIR_SECOND_8 { using lc_type=std::pair<const int, JoinedDevice>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_8 offset"); } }
namespace { namespace check_JOINED_DEVICE_LOCAL { using lc_type=JoinedDevice; static_assert(__builtin_offsetof(lc_type, local)==32, "Check JOINED_DEVICE_LOCAL offset"); } }
namespace { namespace check_JOINED_DEVICE_IDENTITY { using lc_type=JoinedDevice; static_assert(__builtin_offsetof(lc_type, identity)==0, "Check JOINED_DEVICE_IDENTITY offset"); } }
namespace { namespace check_PAIR_FIRST_6 { using lc_type=std::pair<const int, JoinedDevice>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_6 offset"); } }
namespace { namespace check_ONLINE_ONLINE_SESSION { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, online_session)==2736, "Check ONLINE_ONLINE_SESSION offset"); } }
namespace { namespace check_INPUT_LAST_KEYBOARD_EVENT_TIME { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, last_keyboard_event_time)==12, "Check INPUT_LAST_KEYBOARD_EVENT_TIME offset"); } }
namespace { namespace check_INPUT_LAST_MOUSE_EVENT_TIME { using lc_type=Input; static_assert(__builtin_offsetof(lc_type, last_mouse_event_time)==8, "Check INPUT_LAST_MOUSE_EVENT_TIME offset"); } }
namespace { namespace check_JOYSTICK_STRUCT_PLAYER_INPUT { using lc_type=Input::JoystickStruct; static_assert(__builtin_offsetof(lc_type, player_input)==432, "Check JOYSTICK_STRUCT_PLAYER_INPUT offset"); } }
namespace { namespace check_JOYSTICK_BUTTONS_DOWN { using lc_type=Joystick; static_assert(__builtin_offsetof(lc_type, buttons_down_)==208, "Check JOYSTICK_BUTTONS_DOWN offset"); } }
namespace { namespace check_IM_GUI_IO_WANT_TEXT_INPUT { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, WantTextInput)==918, "Check IM_GUI_IO_WANT_TEXT_INPUT offset"); } }
namespace { namespace check_IM_GUI_IO_KEYS_DOWN { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, KeysDown)==324, "Check IM_GUI_IO_KEYS_DOWN offset"); } }
namespace { namespace check_SDL_KEYSYM_SYM { using lc_type=SDL_Keysym; static_assert(__builtin_offsetof(lc_type, sym)==4, "Check SDL_KEYSYM_SYM offset"); } }
namespace { namespace check_SDL_KEYSYM_SCANCODE { using lc_type=SDL_Keysym; static_assert(__builtin_offsetof(lc_type, scancode)==0, "Check SDL_KEYSYM_SCANCODE offset"); } }
namespace { namespace check_LOBBY_SETTING_DESCRIPTION { using lc_type=ModInstance::LobbySetting; static_assert(__builtin_offsetof(lc_type, description)==64, "Check LOBBY_SETTING_DESCRIPTION offset"); } }
static_assert(
    sizeof(LobbyPlayer)==120 &&
    __builtin_offsetof(LobbyPlayer,name)==8 &&
    sizeof(decltype(LobbyPlayer::name))==32 &&
    __builtin_offsetof(LobbyPlayer,team)==56 &&
    sizeof(decltype(LobbyPlayer::team))==4 &&
    __builtin_offsetof(LobbyPlayer,lobby_team)==60 &&
    sizeof(decltype(LobbyPlayer::lobby_team))==4 &&
    __builtin_offsetof(LobbyPlayer,connected)==72 &&
    sizeof(decltype(LobbyPlayer::connected))==1 &&
    __builtin_offsetof(LobbyPlayer,slot_uid)==80 &&
    sizeof(decltype(LobbyPlayer::slot_uid))==32, "Check lobby_player defaults");
static_assert(
    sizeof(LobbyPlayer)==120 &&
    __builtin_offsetof(LobbyPlayer,name)==8 &&
    std::is_same<decltype(LobbyPlayer::name),std::string>::value &&
    __builtin_offsetof(LobbyPlayer,slot_uid)==80 &&
    std::is_same<decltype(LobbyPlayer::slot_uid),std::string>::value, "Check LobbyPlayer destruction");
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
    sizeof(LobbySlot)==104 &&
    __builtin_offsetof(LobbySlot,uid)==8 &&
    std::is_same<decltype(LobbySlot::uid),std::string>::value &&
    __builtin_offsetof(LobbySlot,name)==40 &&
    std::is_same<decltype(LobbySlot::name),std::string>::value, "Check LobbySlot destruction");
static_assert(
    sizeof(LobbySlot)==104 &&
    __builtin_offsetof(LobbySlot,uid)==8 &&
    sizeof(decltype(LobbySlot::uid))==32 &&
    __builtin_offsetof(LobbySlot,name)==40 &&
    sizeof(decltype(LobbySlot::name))==32 &&
    __builtin_offsetof(LobbySlot,team)==72 &&
    sizeof(decltype(LobbySlot::team))==4 &&
    __builtin_offsetof(LobbySlot,switching_body)==84 &&
    sizeof(decltype(LobbySlot::switching_body))==4 &&
    __builtin_offsetof(LobbySlot,is_bot)==89 &&
    sizeof(decltype(LobbySlot::is_bot))==1, "Check lobby_slot defaults");
static_assert(
    sizeof(DeviceProfile)==80 &&
    __builtin_offsetof(DeviceProfile,name)==0 &&
    sizeof(decltype(DeviceProfile::name))==32 &&
    __builtin_offsetof(DeviceProfile,settings)==32 &&
    sizeof(decltype(DeviceProfile::settings))==48, "Check device_profile defaults");
static_assert(
    sizeof(JoinedDevice)==40 &&
    __builtin_offsetof(JoinedDevice,identity)==0 &&
    std::is_same<decltype(JoinedDevice::identity),std::string>::value, "Check JoinedDevice destruction");

// Storage managed by view/owners.rs.
static_assert(sizeof(std::vector<LobbySlot>) == 24, "container ABI");
static_assert(sizeof(std::vector<PlayerState>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(std::pair<int, int>)==8, "Rust element width");
using LcPair0 = std::pair<int, int>;
static_assert(offsetof(LcPair0, first)==0 && offsetof(LcPair0, second)==4, "pair construction layout");

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::map<std::string, DeviceProfile>>::Node)==144 && sizeof(lc::TreeLayout<std::map<std::string, DeviceProfile>>::Value)==112 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, DeviceProfile>>::Value,second)==32, "Rust Tree entry");
static_assert(sizeof(lc::TreeLayout<std::map<std::string, std::vector<int>>>::Node)==88 && sizeof(lc::TreeLayout<std::map<std::string, std::vector<int>>>::Value)==56 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, std::vector<int>>>::Value,second)==32, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::map<int, JoinedDevice>>::Node)==80 && sizeof(lc::TreeLayout<std::map<int, JoinedDevice>>::Value)==48 && __builtin_offsetof(lc::TreeLayout<std::map<int, JoinedDevice>>::Value,second)==8, "Rust Tree entry");
static_assert(sizeof(lc::TreeLayout<std::map<int, JoinedDevice>>::Node)==80 && sizeof(lc::TreeLayout<std::map<int, JoinedDevice>>::Value)==48 && __builtin_offsetof(lc::TreeLayout<std::map<int, JoinedDevice>>::Value,second)==8, "Rust Tree entry");
static_assert(sizeof(ModInstance::LobbySetting)==280, "Rust element width");
static_assert(sizeof(SDL_Keysym) == 16 && alignof(SDL_Keysym) <= 16 &&
              std::is_trivially_copy_constructible<SDL_Keysym>::value && std::is_trivially_destructible<SDL_Keysym>::value);

static_assert(__builtin_offsetof(Joystick, last_menu_press_) == 336 && sizeof(((Joystick*)nullptr)->last_menu_press_) == 8, "Check JOYSTICK_LAST_MENU_PRESS view");

// Check that the class still has the nontrivial members described to the VM.
namespace {
namespace traits_check {
using T=ModInstance::LobbySetting;
static_assert(std::is_class<T>::value);
static_assert(std::is_default_constructible<T>::value && !std::is_trivially_default_constructible<T>::value);
static_assert(std::is_destructible<T>::value && !std::is_trivially_destructible<T>::value);
static_assert(std::is_copy_constructible<T>::value && !std::is_trivially_copy_constructible<T>::value);
static_assert((std::is_copy_assignable<T>::value && !std::is_trivially_copy_assignable<T>::value)==true);
static_assert(asOBJ_APP_CLASS_CDAK==0x1f00);
}
}

// Check that the class still has the nontrivial members described to the VM.
namespace {
namespace traits_2_check {
using T=LobbyPlayer;
static_assert(std::is_class<T>::value);
static_assert(std::is_default_constructible<T>::value && !std::is_trivially_default_constructible<T>::value);
static_assert(std::is_destructible<T>::value && !std::is_trivially_destructible<T>::value);
static_assert(std::is_copy_constructible<T>::value && !std::is_trivially_copy_constructible<T>::value);
static_assert((std::is_copy_assignable<T>::value && !std::is_trivially_copy_assignable<T>::value)==true);
static_assert(asOBJ_APP_CLASS_CDAK==0x1f00);
}
}
