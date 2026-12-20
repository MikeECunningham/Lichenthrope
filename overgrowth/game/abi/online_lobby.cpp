// ABI storage, native library calls and class dispatch for Online/lobby.
// Game logic lives in ../src/online/lobby.rs.
#include "support.h"
#include "tree_node.h"
// Session roster and pre-game lobby control. Apache-2.0.
#include <Online/character_races.h>
static_assert(CharacterRaces::Mouse == 0 && CharacterRaces::Rabbit == 1 &&
              CharacterRaces::Cat == 2 && CharacterRaces::Dog == 3 &&
              CharacterRaces::Wolf == 4 && CharacterRaces::Count == 5,
              "Check saved tier order against online/races.rs");
#include <Online/match_score.h>
#include <Online/pvp_settings.h>
#include <Online/player_sight.h>
#include <Online/local_profiles.h>
#include <Online/online.h>
#include <Online/session_saves.h>
#include <Game/savefile_script.h>
#include <Online/session_mods.h>
#include <Online/friendly_progression.h>
#include <Online/online_utility.h>
#include <Main/engine.h>
#include <Main/scenegraph.h>
#include <JSON/json.h>
#include <Internal/config.h>
#include <Internal/filesystem.h>
#include <Internal/settings_changes.h>
#include <Graphics/camera.h>
#include <Editors/map_editor.h>
#include <Internal/modloading.h>
#include <Online/host_directory.h>
#include <Game/level.h>
#include <Scripting/angelscript/lobby_bindings.h>
#include <algorithm>
#include <cctype>
#include <chrono>
#include <cmath>
#include <sstream>

namespace {
// SPDX-License-Identifier: Apache-2.0
// Borrowed snapshots never expose C++ container or PlayerState layouts.
static_assert(LobbyAuthority::kMaxSlots == 4096 && LobbyAuthority::InvalidPlayer == UINT32_MAX, "slot limits changed");
static_assert(int(BotAIStyle::Lobby)==0 && int(BotAIStyle::Mode)==1 && int(BotAIStyle::PvP)==3 &&
              int(BotDifficulty::Lobby)==0 && int(BotDifficulty::Casual)==2 && int(BotDifficulty::Expert)==4, "bot schema changed");
using SlotMap = std::map<PlayerID, LobbySlot>;
using PlayerMap = std::map<PlayerID, PlayerState>;
template<class T> struct LobbySpan {
    const T* ptr;
    size_t len;
    LobbySpan(const std::vector<T>& data) : ptr(data.data()), len(data.size()) {}
};
struct LobbyText {
    const char* ptr;
    size_t len;
    LobbyText(const std::string& s);
};
struct LobbySink { void* ctx; void (*emit)(void*, LobbyText); };
struct LobbySeat {
    PlayerID id;
    uint32_t local;
    int team, object, screen;
    PeerID peer;
    bool bot, connected, leader;
    LobbyText name;
};
struct SlotView {
    PlayerID id;
    uint32_t order;
    int team, next_team, difficulty, style;
    bool reserved, bot;
    LobbyText uid, name;
};
struct SlotMeta {
    PlayerID host, next;
    int style;
    bool automatic, late;
};
struct LobbyRoster { LobbySpan<SlotView> slots; LobbySpan<LobbySeat> players; };
struct Roles {
    PlayerID host, leaders[256];
    void apply(LobbyAuthority::State& authority) const;
};
struct JoinRequest {
    LobbySpan<LobbyText> names;
    LobbySpan<int> screens;
    PeerID peer;
    bool waiting, late, automatic, arena;
    int default_team;
};
struct MemberInfo {
    PlayerID id;
    PeerID peer;
    bool human, bot, open, leader, host;
};
struct AccessInfo {
    MemberInfo actor, target;
    bool active, waiting, migrating, host_teams, team_mode;
    int team_change;
};
enum Permission { PromoteHost, PromoteLeader, RenameMember, RemoveMember, SetTeam };
using EmitSlot = void (*)(void*, const SlotView*, PlayerID);

extern "C" {
void lich_lobby_name(LobbyText, unsigned, LobbySink);
void lich_lobby_uid(PlayerID, LobbySink);
int lich_lobby_team_limit(LobbySpan<SlotView>);
int lich_lobby_decode(LobbyText, PlayerID*, void*, EmitSlot);
int lich_lobby_accepts(LobbyText, size_t);
int lich_lobby_stage(LobbyText, LobbyRoster, Roles*, PlayerID*, void*, EmitSlot);
void lich_lobby_save(LobbyRoster, SlotMeta, LobbySink);
void lich_lobby_sync(LobbyRoster, SlotMeta, bool, void*, EmitSlot);
void lich_lobby_authority(LobbySpan<LobbySeat>, Roles*, PlayerID*, ObjectID*, bool, bool, int);
int lich_lobby_join(LobbyRoster, const JoinRequest*, PlayerID*, void*, void (*)(void*,PlayerID,uint32_t,int,int,LobbyText));
int lich_lobby_local_join(LobbyRoster, bool, bool, bool, bool, bool);
PlayerID lich_lobby_new_slot(LobbyRoster, PlayerID*);
void lich_lobby_bot_name(LobbySpan<LobbySeat>, LobbySink);
void lich_lobby_avatar_order(LobbySpan<LobbySeat>, PeerID, PlayerID, void*, void (*)(void*, PlayerID));
int lich_lobby_choose_avatar(LobbySpan<ObjectID>, bool, ObjectID);
void lich_lobby_counts(LobbyRoster, unsigned*, unsigned*);
int lich_lobby_allowed(const AccessInfo*, int);
int lich_lobby_menu(int, PlayerID, PlayerID, bool, bool);
int lich_lobby_style(bool, int, int, bool);
float lich_lobby_difficulty(int, const double*, float);
void lich_lobby_color(int, float*);
int lich_lobby_teams(LobbyText, LobbyText, bool, bool, bool, bool, bool);
int lich_lobby_assigned_team(LobbyText, int, int, bool, bool, int);
int lich_lobby_respawn(bool, bool, int, bool, bool*);
int lich_lobby_screen(LobbySpan<LobbySeat>, PlayerID, PeerID, int, PlayerID*, int*);
int lich_lobby_swap(PlayerID, PlayerID, bool, bool, Roles*);
}

struct RosterSnapshot {
    std::vector<SlotView> slots;
    std::vector<LobbySeat> players;
    LobbyRoster view() const;
};

struct StagedLobby {
    const OnlineSession& current;
    SlotMap& slots;
    PlayerMap& players;
};

static_assert(sizeof(lc::TreeLayout<std::map<PlayerID, ObjectID>>::Node)==40 && sizeof(lc::TreeLayout<std::map<PlayerID, ObjectID>>::Value)==8 && __builtin_offsetof(lc::TreeLayout<std::map<PlayerID, ObjectID>>::Value,second)==4, "Rust Tree entry");

// Role and powerup changes can happen mid-life. SwitchCharacter heals the
// fighter and drops their gear, so use the replicated rig swap on every peer.

}

namespace {
}

// A reusable ruleset includes difficulty and game rules. The host's room
// permissions, roster, profiles and save policy belong to the session.

// Campaign level IDs drive story saves and chapter transitions. Arena and
// sandbox entries without an ID use their authored XML path instead.

namespace {
    struct Output {
        const SlotMap& current;
        std::vector<LobbySlot> rows;
    };
}

namespace { namespace check_LOBBY_TEXT_PTR { using lc_type=LobbyText; static_assert(__builtin_offsetof(lc_type, ptr)==0, "Check LOBBY_TEXT_PTR offset"); } }
namespace { namespace check_LOBBY_TEXT_LEN { using lc_type=LobbyText; static_assert(__builtin_offsetof(lc_type, len)==8, "Check LOBBY_TEXT_LEN offset"); } }
namespace { namespace check_LOBBY_SINK_CTX { using lc_type=LobbySink; static_assert(__builtin_offsetof(lc_type, ctx)==0, "Check LOBBY_SINK_CTX offset"); } }
namespace { namespace check_LOBBY_SINK_EMIT { using lc_type=LobbySink; static_assert(__builtin_offsetof(lc_type, emit)==8, "Check LOBBY_SINK_EMIT offset"); } }
namespace { namespace check_ROLES_HOST { using lc_type=Roles; static_assert(__builtin_offsetof(lc_type, host)==0, "Check ROLES_HOST offset"); } }
namespace { namespace check_STATE_HOST { using lc_type=LobbyAuthority::State; static_assert(__builtin_offsetof(lc_type, host)==0, "Check STATE_HOST offset"); } }
namespace { namespace check_ROLES_LEADERS { using lc_type=Roles; static_assert(__builtin_offsetof(lc_type, leaders)==4, "Check ROLES_LEADERS offset"); } }
namespace { namespace check_STATE_LEADERS { using lc_type=LobbyAuthority::State; static_assert(__builtin_offsetof(lc_type, leaders)==8, "Check STATE_LEADERS offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const unsigned char, unsigned int>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const unsigned char, unsigned int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_ROSTER_SNAPSHOT_SLOTS { using lc_type=RosterSnapshot; static_assert(__builtin_offsetof(lc_type, slots)==0, "Check ROSTER_SNAPSHOT_SLOTS offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const unsigned int, LobbySlot>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_SLOT_VIEW_ID { using lc_type=SlotView; static_assert(__builtin_offsetof(lc_type, id)==0, "Check SLOT_VIEW_ID offset"); } }
namespace { namespace check_PAIR_FIRST_2 { using lc_type=std::pair<const unsigned int, LobbySlot>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_2 offset"); } }
namespace { namespace check_SLOT_VIEW_ORDER { using lc_type=SlotView; static_assert(__builtin_offsetof(lc_type, order)==4, "Check SLOT_VIEW_ORDER offset"); } }
namespace { namespace check_LOBBY_SLOT_ORDER { using lc_type=LobbySlot; static_assert(__builtin_offsetof(lc_type, order)==4, "Check LOBBY_SLOT_ORDER offset"); } }
namespace { namespace check_SLOT_VIEW_TEAM { using lc_type=SlotView; static_assert(__builtin_offsetof(lc_type, team)==8, "Check SLOT_VIEW_TEAM offset"); } }
namespace { namespace check_LOBBY_SLOT_TEAM { using lc_type=LobbySlot; static_assert(__builtin_offsetof(lc_type, team)==72, "Check LOBBY_SLOT_TEAM offset"); } }
namespace { namespace check_SLOT_VIEW_NEXT_TEAM { using lc_type=SlotView; static_assert(__builtin_offsetof(lc_type, next_team)==12, "Check SLOT_VIEW_NEXT_TEAM offset"); } }
namespace { namespace check_LOBBY_SLOT_NEXT_TEAM { using lc_type=LobbySlot; static_assert(__builtin_offsetof(lc_type, next_team)==80, "Check LOBBY_SLOT_NEXT_TEAM offset"); } }
namespace { namespace check_SLOT_VIEW_DIFFICULTY { using lc_type=SlotView; static_assert(__builtin_offsetof(lc_type, difficulty)==16, "Check SLOT_VIEW_DIFFICULTY offset"); } }
namespace { namespace check_LOBBY_SLOT_BOT_DIFFICULTY { using lc_type=LobbySlot; static_assert(__builtin_offsetof(lc_type, bot_difficulty)==96, "Check LOBBY_SLOT_BOT_DIFFICULTY offset"); } }
namespace { namespace check_SLOT_VIEW_STYLE { using lc_type=SlotView; static_assert(__builtin_offsetof(lc_type, style)==20, "Check SLOT_VIEW_STYLE offset"); } }
namespace { namespace check_LOBBY_SLOT_BOT_AI { using lc_type=LobbySlot; static_assert(__builtin_offsetof(lc_type, bot_ai)==92, "Check LOBBY_SLOT_BOT_AI offset"); } }
namespace { namespace check_SLOT_VIEW_RESERVED { using lc_type=SlotView; static_assert(__builtin_offsetof(lc_type, reserved)==24, "Check SLOT_VIEW_RESERVED offset"); } }
namespace { namespace check_LOBBY_SLOT_TEAM_RESERVED { using lc_type=LobbySlot; static_assert(__builtin_offsetof(lc_type, team_reserved)==76, "Check LOBBY_SLOT_TEAM_RESERVED offset"); } }
namespace { namespace check_SLOT_VIEW_BOT { using lc_type=SlotView; static_assert(__builtin_offsetof(lc_type, bot)==25, "Check SLOT_VIEW_BOT offset"); } }
namespace { namespace check_LOBBY_SLOT_IS_BOT { using lc_type=LobbySlot; static_assert(__builtin_offsetof(lc_type, is_bot)==89, "Check LOBBY_SLOT_IS_BOT offset"); } }
namespace { namespace check_SLOT_VIEW_UID { using lc_type=SlotView; static_assert(__builtin_offsetof(lc_type, uid)==32, "Check SLOT_VIEW_UID offset"); } }
namespace { namespace check_LOBBY_SLOT_UID { using lc_type=LobbySlot; static_assert(__builtin_offsetof(lc_type, uid)==8, "Check LOBBY_SLOT_UID offset"); } }
namespace { namespace check_SLOT_VIEW_NAME { using lc_type=SlotView; static_assert(__builtin_offsetof(lc_type, name)==48, "Check SLOT_VIEW_NAME offset"); } }
namespace { namespace check_LOBBY_SLOT_NAME { using lc_type=LobbySlot; static_assert(__builtin_offsetof(lc_type, name)==40, "Check LOBBY_SLOT_NAME offset"); } }
namespace { namespace check_ROSTER_SNAPSHOT_PLAYERS { using lc_type=RosterSnapshot; static_assert(__builtin_offsetof(lc_type, players)==24, "Check ROSTER_SNAPSHOT_PLAYERS offset"); } }
namespace { namespace check_ONLINE_SESSION_PLAYER_STATES { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, player_states)==448, "Check ONLINE_SESSION_PLAYER_STATES offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<const unsigned int, PlayerState>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_PLAYER_STATE_PEER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, peer_id)==4, "Check PLAYER_STATE_PEER_ID offset"); } }
namespace { namespace check_PAIR_FIRST_3 { using lc_type=std::pair<const unsigned int, PlayerState>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_3 offset"); } }
namespace { namespace check_LOBBY_SEAT_ID { using lc_type=LobbySeat; static_assert(__builtin_offsetof(lc_type, id)==0, "Check LOBBY_SEAT_ID offset"); } }
namespace { namespace check_LOBBY_SEAT_LOCAL { using lc_type=LobbySeat; static_assert(__builtin_offsetof(lc_type, local)==4, "Check LOBBY_SEAT_LOCAL offset"); } }
namespace { namespace check_PLAYER_STATE_LOCAL_INDEX { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, local_index)==8, "Check PLAYER_STATE_LOCAL_INDEX offset"); } }
namespace { namespace check_LOBBY_SEAT_TEAM { using lc_type=LobbySeat; static_assert(__builtin_offsetof(lc_type, team)==8, "Check LOBBY_SEAT_TEAM offset"); } }
namespace { namespace check_PLAYER_STATE_TEAM { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, team)==12, "Check PLAYER_STATE_TEAM offset"); } }
namespace { namespace check_LOBBY_SEAT_OBJECT { using lc_type=LobbySeat; static_assert(__builtin_offsetof(lc_type, object)==12, "Check LOBBY_SEAT_OBJECT offset"); } }
namespace { namespace check_PLAYER_STATE_OBJECT_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, object_id)==56, "Check PLAYER_STATE_OBJECT_ID offset"); } }
namespace { namespace check_LOBBY_SEAT_SCREEN { using lc_type=LobbySeat; static_assert(__builtin_offsetof(lc_type, screen)==16, "Check LOBBY_SEAT_SCREEN offset"); } }
namespace { namespace check_PLAYER_STATE_SCREEN { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, screen)==16, "Check PLAYER_STATE_SCREEN offset"); } }
namespace { namespace check_LOBBY_SEAT_PEER { using lc_type=LobbySeat; static_assert(__builtin_offsetof(lc_type, peer)==20, "Check LOBBY_SEAT_PEER offset"); } }
namespace { namespace check_LOBBY_SEAT_BOT { using lc_type=LobbySeat; static_assert(__builtin_offsetof(lc_type, bot)==21, "Check LOBBY_SEAT_BOT offset"); } }
namespace { namespace check_PLAYER_STATE_IS_BOT { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, is_bot)==21, "Check PLAYER_STATE_IS_BOT offset"); } }
namespace { namespace check_LOBBY_SEAT_CONNECTED { using lc_type=LobbySeat; static_assert(__builtin_offsetof(lc_type, connected)==22, "Check LOBBY_SEAT_CONNECTED offset"); } }
namespace { namespace check_PLAYER_STATE_CONNECTED { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, connected)==20, "Check PLAYER_STATE_CONNECTED offset"); } }
namespace { namespace check_LOBBY_SEAT_LEADER { using lc_type=LobbySeat; static_assert(__builtin_offsetof(lc_type, leader)==23, "Check LOBBY_SEAT_LEADER offset"); } }
namespace { namespace check_LOBBY_SEAT_NAME { using lc_type=LobbySeat; static_assert(__builtin_offsetof(lc_type, name)==24, "Check LOBBY_SEAT_NAME offset"); } }
namespace { namespace check_PLAYER_STATE_PLAYERNAME { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, playername)==24, "Check PLAYER_STATE_PLAYERNAME offset"); } }
namespace { namespace check_LOBBY_ROSTER_SLOTS { using lc_type=LobbyRoster; static_assert(__builtin_offsetof(lc_type, slots)==0, "Check LOBBY_ROSTER_SLOTS offset"); } }
namespace { namespace check_LOBBY_ROSTER_PLAYERS { using lc_type=LobbyRoster; static_assert(__builtin_offsetof(lc_type, players)==16, "Check LOBBY_ROSTER_PLAYERS offset"); } }
namespace { namespace check_MEMBER_INFO_ID { using lc_type=MemberInfo; static_assert(__builtin_offsetof(lc_type, id)==0, "Check MEMBER_INFO_ID offset"); } }
namespace { namespace check_MEMBER_INFO_PEER { using lc_type=MemberInfo; static_assert(__builtin_offsetof(lc_type, peer)==4, "Check MEMBER_INFO_PEER offset"); } }
namespace { namespace check_MEMBER_INFO_HUMAN { using lc_type=MemberInfo; static_assert(__builtin_offsetof(lc_type, human)==5, "Check MEMBER_INFO_HUMAN offset"); } }
namespace { namespace check_MEMBER_INFO_BOT { using lc_type=MemberInfo; static_assert(__builtin_offsetof(lc_type, bot)==6, "Check MEMBER_INFO_BOT offset"); } }
namespace { namespace check_MEMBER_INFO_OPEN { using lc_type=MemberInfo; static_assert(__builtin_offsetof(lc_type, open)==7, "Check MEMBER_INFO_OPEN offset"); } }
namespace { namespace check_MEMBER_INFO_LEADER { using lc_type=MemberInfo; static_assert(__builtin_offsetof(lc_type, leader)==8, "Check MEMBER_INFO_LEADER offset"); } }
namespace { namespace check_MEMBER_INFO_HOST { using lc_type=MemberInfo; static_assert(__builtin_offsetof(lc_type, host)==9, "Check MEMBER_INFO_HOST offset"); } }
namespace { namespace check_ACCESS_INFO_ACTOR { using lc_type=AccessInfo; static_assert(__builtin_offsetof(lc_type, actor)==0, "Check ACCESS_INFO_ACTOR offset"); } }
namespace { namespace check_ACCESS_INFO_TARGET { using lc_type=AccessInfo; static_assert(__builtin_offsetof(lc_type, target)==12, "Check ACCESS_INFO_TARGET offset"); } }
namespace { namespace check_ACCESS_INFO_ACTIVE { using lc_type=AccessInfo; static_assert(__builtin_offsetof(lc_type, active)==24, "Check ACCESS_INFO_ACTIVE offset"); } }
namespace { namespace check_ACCESS_INFO_WAITING { using lc_type=AccessInfo; static_assert(__builtin_offsetof(lc_type, waiting)==25, "Check ACCESS_INFO_WAITING offset"); } }
namespace { namespace check_ACCESS_INFO_MIGRATING { using lc_type=AccessInfo; static_assert(__builtin_offsetof(lc_type, migrating)==26, "Check ACCESS_INFO_MIGRATING offset"); } }
namespace { namespace check_ACCESS_INFO_HOST_TEAMS { using lc_type=AccessInfo; static_assert(__builtin_offsetof(lc_type, host_teams)==27, "Check ACCESS_INFO_HOST_TEAMS offset"); } }
namespace { namespace check_ACCESS_INFO_TEAM_MODE { using lc_type=AccessInfo; static_assert(__builtin_offsetof(lc_type, team_mode)==28, "Check ACCESS_INFO_TEAM_MODE offset"); } }
namespace { namespace check_ACCESS_INFO_TEAM_CHANGE { using lc_type=AccessInfo; static_assert(__builtin_offsetof(lc_type, team_change)==32, "Check ACCESS_INFO_TEAM_CHANGE offset"); } }
namespace { namespace check_LOBBY_SLOT_ID { using lc_type=LobbySlot; static_assert(__builtin_offsetof(lc_type, id)==0, "Check LOBBY_SLOT_ID offset"); } }
namespace { namespace check_STAGED_LOBBY_SLOTS { using lc_type=StagedLobby; static_assert(__builtin_offsetof(lc_type, slots)==8, "Check STAGED_LOBBY_SLOTS offset"); } }
namespace { namespace check_STAGED_LOBBY_PLAYERS { using lc_type=StagedLobby; static_assert(__builtin_offsetof(lc_type, players)==16, "Check STAGED_LOBBY_PLAYERS offset"); } }
namespace { namespace check_PLAYER_STATE_CAMERA_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, camera_id)==68, "Check PLAYER_STATE_CAMERA_ID offset"); } }
namespace { namespace check_PLAYER_STATE_CONTROLLER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, controller_id)==64, "Check PLAYER_STATE_CONTROLLER_ID offset"); } }
namespace { namespace check_STAGED_LOBBY_CURRENT { using lc_type=StagedLobby; static_assert(__builtin_offsetof(lc_type, current)==0, "Check STAGED_LOBBY_CURRENT offset"); } }
namespace { namespace check_PLAYER_STATE_PLAYER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, player_id)==0, "Check PLAYER_STATE_PLAYER_ID offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_RIG_CHARACTER_PATH { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, rig_character_path)==2120, "Check MOVEMENT_OBJECT_RIG_CHARACTER_PATH offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_AS_CONTEXT { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, as_context)==1056, "Check MOVEMENT_OBJECT_AS_CONTEXT offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_PROFILE_OUTFIT { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, profile_outfit)==2072, "Check MOVEMENT_OBJECT_PROFILE_OUTFIT offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CAMERA_ID { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, camera_id)==1212, "Check MOVEMENT_OBJECT_CAMERA_ID offset"); } }
namespace { namespace check_CAMERA_M_CAMERA_OBJECT { using lc_type=Camera; static_assert(__builtin_offsetof(lc_type, m_camera_object)==1240, "Check CAMERA_M_CAMERA_OBJECT offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_POSITION { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, position)==1492, "Check MOVEMENT_OBJECT_POSITION offset"); } }
namespace { namespace check_ONLINE_ONLINE_SESSION { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, online_session)==2736, "Check ONLINE_ONLINE_SESSION offset"); } }
namespace { namespace check_ONLINE_SESSION_LOCAL_PLAYER_ID { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, local_player_id)==0, "Check ONLINE_SESSION_LOCAL_PLAYER_ID offset"); } }
namespace { namespace check_SEAT_ID { using lc_type=LobbyAuthority::Seat; static_assert(__builtin_offsetof(lc_type, id)==0, "Check SEAT_ID offset"); } }
namespace { namespace check_SEAT_PEER { using lc_type=LobbyAuthority::Seat; static_assert(__builtin_offsetof(lc_type, peer)==4, "Check SEAT_PEER offset"); } }
namespace { namespace check_SEAT_LOCAL_INDEX { using lc_type=LobbyAuthority::Seat; static_assert(__builtin_offsetof(lc_type, local_index)==8, "Check SEAT_LOCAL_INDEX offset"); } }
namespace { namespace check_ONLINE_LOBBY_SLOTS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, lobby_slots_)==6936, "Check ONLINE_LOBBY_SLOTS offset"); } }
namespace { namespace check_ONLINE_LOBBY_AUTHORITY { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, lobby_authority_)==6600, "Check ONLINE_LOBBY_AUTHORITY offset"); } }
namespace { namespace check_ONLINE_LOCAL_LOBBY_PROFILES { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, local_lobby_profiles_)==6552, "Check ONLINE_LOCAL_LOBBY_PROFILES offset"); } }
namespace { namespace check_ONLINE_MIGRATION_SAVED_PLAYERS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, migration_saved_players_)==6656, "Check ONLINE_MIGRATION_SAVED_PLAYERS offset"); } }
namespace { namespace check_ONLINE_CAMPAIGN_MAIN_PLAYER_ID { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, campaign_main_player_id_)==6580, "Check ONLINE_CAMPAIGN_MAIN_PLAYER_ID offset"); } }
namespace { namespace check_ONLINE_LOBBY_FORCE_TEAMS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, lobby_force_teams_)==6597, "Check ONLINE_LOBBY_FORCE_TEAMS offset"); } }
namespace { namespace check_ONLINE_CAMPAIGN_MAIN_AVATAR_ID { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, campaign_main_avatar_id_)==6584, "Check ONLINE_CAMPAIGN_MAIN_AVATAR_ID offset"); } }
namespace { namespace check_LOCAL_LOBBY_PROFILE_NAME { using lc_type=Online::LocalLobbyProfile; static_assert(__builtin_offsetof(lc_type, name)==0, "Check LOCAL_LOBBY_PROFILE_NAME offset"); } }
namespace { namespace check_LOCAL_LOBBY_PROFILE_SCREEN { using lc_type=Online::LocalLobbyProfile; static_assert(__builtin_offsetof(lc_type, screen)==32, "Check LOCAL_LOBBY_PROFILE_SCREEN offset"); } }
namespace { namespace check_ONLINE_LOBBY_WAITING { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, lobby_waiting_)==6576, "Check ONLINE_LOBBY_WAITING offset"); } }
namespace { namespace check_ONLINE_MODE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, mode)==4017, "Check ONLINE_MODE offset"); } }
namespace { namespace check_ONLINE_SINGLE_PLAYER_RUN { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, single_player_run_)==6578, "Check ONLINE_SINGLE_PLAYER_RUN offset"); } }
namespace { namespace check_ONLINE_SINGLE_PLAYER_SETUP { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, single_player_setup_)==6577, "Check ONLINE_SINGLE_PLAYER_SETUP offset"); } }
namespace { namespace check_ONLINE_LOBBY_MODE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, lobby_mode_)==6824, "Check ONLINE_LOBBY_MODE offset"); } }
namespace { namespace check_ONLINE_LOBBY_CAMPAIGN { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, lobby_campaign_)==6856, "Check ONLINE_LOBBY_CAMPAIGN offset"); } }
namespace { namespace check_ONLINE_LOBBY_MAP { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, lobby_map_)==6888, "Check ONLINE_LOBBY_MAP offset"); } }
namespace { namespace check_ONLINE_LOBBY_LAYOUT { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, lobby_layout_)==6920, "Check ONLINE_LOBBY_LAYOUT offset"); } }
namespace { namespace check_ONLINE_LOBBY_HONOUR_MODE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, lobby_honour_mode_)==6596, "Check ONLINE_LOBBY_HONOUR_MODE offset"); } }
namespace { namespace check_ONLINE_LOBBY_ALLOW_ALL_PAUSE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, lobby_allow_all_pause_)==6589, "Check ONLINE_LOBBY_ALLOW_ALL_PAUSE offset"); } }
namespace { namespace check_ONLINE_LOBBY_BUILD { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, lobby_build_)==6816, "Check ONLINE_LOBBY_BUILD offset"); } }
namespace { namespace check_ONLINE_LOBBY_HOST_CONTROLS_TEAMS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, lobby_host_controls_teams_)==6598, "Check ONLINE_LOBBY_HOST_CONTROLS_TEAMS offset"); } }
namespace { namespace check_ONLINE_MODE_SETTINGS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, mode_settings_)==5832, "Check ONLINE_MODE_SETTINGS offset"); } }
namespace { namespace check_ONLINE_LOBBY_VARIANTS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, lobby_variants_)==5880, "Check ONLINE_LOBBY_VARIANTS offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level)==40, "Check SCENE_GRAPH_LEVEL offset"); } }
namespace { namespace check_ENGINE_CURRENT_ENGINE_STATE { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, current_engine_state_)==368, "Check ENGINE_CURRENT_ENGINE_STATE offset"); } }
namespace { namespace check_ENGINE_STATE_TYPE { using lc_type=EngineState; static_assert(__builtin_offsetof(lc_type, type)==0, "Check ENGINE_STATE_TYPE offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_MAP_EDITOR_STATE { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, state_)==0, "Check MAP_EDITOR_STATE offset"); } }
namespace { namespace check_ONLINE_LOCAL_ONLY_SESSION { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, local_only_session_)==6579, "Check ONLINE_LOCAL_ONLY_SESSION offset"); } }
namespace { namespace check_ONLINE_LOADING { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, loading)==4036, "Check ONLINE_LOADING offset"); } }
namespace { namespace check_ONLINE_LOBBY_START_PENDING { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, lobby_start_pending_)==6588, "Check ONLINE_LOBBY_START_PENDING offset"); } }
namespace { namespace check_ONLINE_CAMPAIGN_ID { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, campaign_id)==2696, "Check ONLINE_CAMPAIGN_ID offset"); } }
namespace { namespace check_ONLINE_LEVEL_NAME { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, level_name)==2624, "Check ONLINE_LEVEL_NAME offset"); } }
namespace { namespace check_ONLINE_MODE_TEAMS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, mode_teams_)==6760, "Check ONLINE_MODE_TEAMS offset"); } }
namespace { namespace check_ONLINE_LOBBY_AUTO_ADMISSION { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, lobby_auto_admission_)==6984, "Check ONLINE_LOBBY_AUTO_ADMISSION offset"); } }
namespace { namespace check_ONLINE_LOBBY_ALLOW_LATECOMERS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, lobby_allow_latecomers_)==6985, "Check ONLINE_LOBBY_ALLOW_LATECOMERS offset"); } }
namespace { namespace check_ONLINE_NEXT_LOCAL_PLAYER_ID { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, next_local_player_id_)==6928, "Check ONLINE_NEXT_LOCAL_PLAYER_ID offset"); } }
namespace { namespace check_JOIN_REQUEST_NAMES { using lc_type=JoinRequest; static_assert(__builtin_offsetof(lc_type, names)==0, "Check JOIN_REQUEST_NAMES offset"); } }
namespace { namespace check_JOIN_REQUEST_SCREENS { using lc_type=JoinRequest; static_assert(__builtin_offsetof(lc_type, screens)==16, "Check JOIN_REQUEST_SCREENS offset"); } }
namespace { namespace check_JOIN_REQUEST_PEER { using lc_type=JoinRequest; static_assert(__builtin_offsetof(lc_type, peer)==32, "Check JOIN_REQUEST_PEER offset"); } }
namespace { namespace check_JOIN_REQUEST_WAITING { using lc_type=JoinRequest; static_assert(__builtin_offsetof(lc_type, waiting)==33, "Check JOIN_REQUEST_WAITING offset"); } }
namespace { namespace check_JOIN_REQUEST_LATE { using lc_type=JoinRequest; static_assert(__builtin_offsetof(lc_type, late)==34, "Check JOIN_REQUEST_LATE offset"); } }
namespace { namespace check_JOIN_REQUEST_AUTOMATIC { using lc_type=JoinRequest; static_assert(__builtin_offsetof(lc_type, automatic)==35, "Check JOIN_REQUEST_AUTOMATIC offset"); } }
namespace { namespace check_JOIN_REQUEST_ARENA { using lc_type=JoinRequest; static_assert(__builtin_offsetof(lc_type, arena)==36, "Check JOIN_REQUEST_ARENA offset"); } }
namespace { namespace check_JOIN_REQUEST_DEFAULT_TEAM { using lc_type=JoinRequest; static_assert(__builtin_offsetof(lc_type, default_team)==40, "Check JOIN_REQUEST_DEFAULT_TEAM offset"); } }
namespace { namespace check_ONLINE_SESSION_FREE_AVATARS { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, free_avatars)==792, "Check ONLINE_SESSION_FREE_AVATARS offset"); } }
namespace { namespace check_ONLINE_SESSION_TAKEN_AVATARS { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, taken_avatars)==816, "Check ONLINE_SESSION_TAKEN_AVATARS offset"); } }
namespace { namespace check_LOBBY_SLOT_SWITCHING_BODY { using lc_type=LobbySlot; static_assert(__builtin_offsetof(lc_type, switching_body)==84, "Check LOBBY_SLOT_SWITCHING_BODY offset"); } }
namespace { namespace check_LOBBY_SLOT_OBSERVED_DOWN { using lc_type=LobbySlot; static_assert(__builtin_offsetof(lc_type, observed_down)==88, "Check LOBBY_SLOT_OBSERVED_DOWN offset"); } }
namespace { namespace check_SLOT_META_HOST { using lc_type=SlotMeta; static_assert(__builtin_offsetof(lc_type, host)==0, "Check SLOT_META_HOST offset"); } }
namespace { namespace check_SLOT_META_NEXT { using lc_type=SlotMeta; static_assert(__builtin_offsetof(lc_type, next)==4, "Check SLOT_META_NEXT offset"); } }
namespace { namespace check_SLOT_META_STYLE { using lc_type=SlotMeta; static_assert(__builtin_offsetof(lc_type, style)==8, "Check SLOT_META_STYLE offset"); } }
namespace { namespace check_ONLINE_LOBBY_AI_STYLE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, lobby_ai_style_)==6592, "Check ONLINE_LOBBY_AI_STYLE offset"); } }
namespace { namespace check_SLOT_META_AUTOMATIC { using lc_type=SlotMeta; static_assert(__builtin_offsetof(lc_type, automatic)==12, "Check SLOT_META_AUTOMATIC offset"); } }
namespace { namespace check_SLOT_META_LATE { using lc_type=SlotMeta; static_assert(__builtin_offsetof(lc_type, late)==13, "Check SLOT_META_LATE offset"); } }
namespace { namespace check_ONLINE_SESSION_PLAYER_INPUTS { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, player_inputs)==504, "Check ONLINE_SESSION_PLAYER_INPUTS offset"); } }
namespace { namespace check_SESSION_CONTRACT_RULES { using lc_type=ModInstance::SessionContract; static_assert(__builtin_offsetof(lc_type, rules)==144, "Check SESSION_CONTRACT_RULES offset"); } }
namespace { namespace check_PAIR_SECOND_4 { using lc_type=std::pair<const std::string, double>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_4 offset"); } }
namespace { namespace check_ONLINE_REMOTE_LOBBY_SAVE_SLOT { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, remote_lobby_save_slot_)==6924, "Check ONLINE_REMOTE_LOBBY_SAVE_SLOT offset"); } }
namespace { namespace check_ONLINE_HOST_STARTED_LEVEL { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, host_started_level)==2728, "Check ONLINE_HOST_STARTED_LEVEL offset"); } }
namespace { namespace check_PAIR_FIRST_4 { using lc_type=std::pair<const int, int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_4 offset"); } }
namespace { namespace check_PAIR_SECOND_5 { using lc_type=std::pair<const int, int>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_5 offset"); } }
namespace { namespace check_ONLINE_TIME_FROZEN { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, time_frozen_)==4480, "Check ONLINE_TIME_FROZEN offset"); } }
namespace { namespace check_CONFIG_MAP { using lc_type=Config; static_assert(__builtin_offsetof(lc_type, map_)==0, "Check CONFIG_MAP offset"); } }
namespace { namespace check_CONFIG_VAL_DATA { using lc_type=ConfigVal; static_assert(__builtin_offsetof(lc_type, data)==0, "Check CONFIG_VAL_DATA offset"); } }
namespace { namespace check_ONLINE_DEFAULT_HOT_JOIN_CHARACTE_PATH { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, default_hot_join_characte_path)==4120, "Check ONLINE_DEFAULT_HOT_JOIN_CHARACTE_PATH offset"); } }
namespace { namespace check_ONLINE_MIGRATION_SAVED_AUTHORITY { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, migration_saved_authority_)==6704, "Check ONLINE_MIGRATION_SAVED_AUTHORITY offset"); } }
namespace { namespace check_ONLINE_COOP_CUTSCENE_PLAYERS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, coop_cutscene_players)==6072, "Check ONLINE_COOP_CUTSCENE_PLAYERS offset"); } }
namespace { namespace check_ONLINE_COOP_HIDDEN { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, coop_hidden)==6048, "Check ONLINE_COOP_HIDDEN offset"); } }
namespace { namespace check_ONLINE_SESSION_CONNECTED_PEERS { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, connected_peers)==208, "Check ONLINE_SESSION_CONNECTED_PEERS offset"); } }
namespace { namespace check_PEER_PEER_ID { using lc_type=Peer; static_assert(__builtin_offsetof(lc_type, peer_id)==0, "Check PEER_PEER_ID offset"); } }
namespace { namespace check_PEER_CONN_ID { using lc_type=Peer; static_assert(__builtin_offsetof(lc_type, conn_id)==1, "Check PEER_CONN_ID offset"); } }
namespace { namespace check_PLAYER_INPUT_ENABLED { using lc_type=PlayerInput; static_assert(__builtin_offsetof(lc_type, enabled)==0, "Check PLAYER_INPUT_ENABLED offset"); } }
namespace { namespace check_PLAYER_INPUT_KEY_DOWN { using lc_type=PlayerInput; static_assert(__builtin_offsetof(lc_type, key_down)==8, "Check PLAYER_INPUT_KEY_DOWN offset"); } }
namespace { namespace check_ONLINE_MENU_PAUSERS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, menu_pausers_)==4432, "Check ONLINE_MENU_PAUSERS offset"); } }
namespace { namespace check_ONLINE_BUILD_SESSION { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, build_session_)==4808, "Check ONLINE_BUILD_SESSION offset"); } }
namespace { namespace check_ONLINE_BUILD_ON_LOAD { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, build_on_load_)==4752, "Check ONLINE_BUILD_ON_LOAD offset"); } }
namespace { namespace check_ONLINE_PRELOADED_LEVEL { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, preloaded_level)==2656, "Check ONLINE_PRELOADED_LEVEL offset"); } }
namespace { namespace check_ONLINE_PRELOAD_LOADED { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, preload_loaded)==2688, "Check ONLINE_PRELOAD_LOADED offset"); } }
namespace { namespace check_ONLINE_OWN_CHARACTER_APPLIED { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, own_character_applied)==6504, "Check ONLINE_OWN_CHARACTER_APPLIED offset"); } }
namespace { namespace check_ONLINE_HELD_HITS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, held_hits)==6448, "Check ONLINE_HELD_HITS offset"); } }
namespace { namespace check_ONLINE_PENDING_REVIVES { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, pending_revives)==6376, "Check ONLINE_PENDING_REVIVES offset"); } }
namespace { namespace check_ONLINE_PENDING_AVATAR_CHARACTERS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, pending_avatar_characters)==6480, "Check ONLINE_PENDING_AVATAR_CHARACTERS offset"); } }
namespace { namespace check_ONLINE_PENDING_UNSTICKS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, pending_unsticks)==5768, "Check ONLINE_PENDING_UNSTICKS offset"); } }
namespace { namespace check_ONLINE_PENDING_DROP_ORDERS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, pending_drop_orders)==5744, "Check ONLINE_PENDING_DROP_ORDERS offset"); } }
namespace { namespace check_ONLINE_PENDING_ITEM_LAUNCHES { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, pending_item_launches)==5704, "Check ONLINE_PENDING_ITEM_LAUNCHES offset"); } }
namespace { namespace check_ONLINE_OWNER_OVERRIDES { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, owner_overrides)==2440, "Check ONLINE_OWNER_OVERRIDES offset"); } }
namespace { namespace check_ONLINE_HANDED_BACK_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, handed_back_ms)==2496, "Check ONLINE_HANDED_BACK_MS offset"); } }
namespace { namespace check_ONLINE_STREAM_LATEST { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, stream_latest)==2208, "Check ONLINE_STREAM_LATEST offset"); } }
namespace { namespace check_ONLINE_STREAM_SENT { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, stream_sent)==2264, "Check ONLINE_STREAM_SENT offset"); } }
namespace { namespace check_ONLINE_STREAM_OWNED { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, stream_owned)==2312, "Check ONLINE_STREAM_OWNED offset"); } }
namespace { namespace check_ONLINE_STREAM_NEXT_CAPTURE_MS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, stream_next_capture_ms)==2368, "Check ONLINE_STREAM_NEXT_CAPTURE_MS offset"); } }
namespace { namespace check_ONLINE_CLIENT_PLAYER_KEY_STATES { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, client_player_key_states_)==4216, "Check ONLINE_CLIENT_PLAYER_KEY_STATES offset"); } }
namespace { namespace check_ONLINE_LAST_SAFE_GROUND { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, last_safe_ground)==6184, "Check ONLINE_LAST_SAFE_GROUND offset"); } }
namespace { namespace check_ONLINE_COOP_CUTSCENE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, coop_cutscene)==6041, "Check ONLINE_COOP_CUTSCENE offset"); } }
namespace { namespace check_ONLINE_REMOTE_CUTSCENE_ACTIVE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, remote_cutscene_active_)==6040, "Check ONLINE_REMOTE_CUTSCENE_ACTIVE offset"); } }
namespace { namespace check_ONLINE_SESSION_PEER_QUEUED_LEVEL_UPDATES { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, peer_queued_level_updates)==8, "Check ONLINE_SESSION_PEER_QUEUED_LEVEL_UPDATES offset"); } }
namespace { namespace check_ONLINE_SESSION_PEER_QUEUED_SYNC_UPDATES { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, peer_queued_sync_updates)==88, "Check ONLINE_SESSION_PEER_QUEUED_SYNC_UPDATES offset"); } }
namespace { namespace check_ONLINE_SESSION_STATE_PACKAGES_LOCK { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, state_packages_lock)==288, "Check ONLINE_SESSION_STATE_PACKAGES_LOCK offset"); } }
namespace { namespace check_ONLINE_SESSION_STATE_PACKAGES { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, state_packages)==328, "Check ONLINE_SESSION_STATE_PACKAGES offset"); } }
namespace { namespace check_ONLINE_SCRIPT_API_OUTGOING { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, script_api_outgoing)==4280, "Check ONLINE_SCRIPT_API_OUTGOING offset"); } }
namespace { namespace check_ONLINE_SCRIPT_API_DELIVERIES { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, script_api_deliveries)==4304, "Check ONLINE_SCRIPT_API_DELIVERIES offset"); } }
namespace { namespace check_ONLINE_SESSION_OUTGOING_MESSAGES_LOCK { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, outgoing_messages_lock)==560, "Check ONLINE_SESSION_OUTGOING_MESSAGES_LOCK offset"); } }
namespace { namespace check_ONLINE_MESSAGE_BASE_CAT { using lc_type=OnlineMessageBase; static_assert(__builtin_offsetof(lc_type, cat)==4, "Check ONLINE_MESSAGE_BASE_CAT offset"); } }
namespace { namespace check_ONLINE_SESSION_OUTGOING_MESSAGES { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, outgoing_messages)==600, "Check ONLINE_SESSION_OUTGOING_MESSAGES offset"); } }
namespace { namespace check_OUTGOING_MESSAGE_MESSAGE { using lc_type=OnlineSession::OutgoingMessage; static_assert(__builtin_offsetof(lc_type, message)==4, "Check OUTGOING_MESSAGE_MESSAGE offset"); } }
namespace { namespace check_ONLINE_SESSION_PERSISTENT_OUTGOING_MESSAGES { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, persistent_outgoing_messages)==624, "Check ONLINE_SESSION_PERSISTENT_OUTGOING_MESSAGES offset"); } }
namespace { namespace check_ONLINE_SESSION_CLIENT_CONNECTION_MANAGER { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, client_connection_manager)==232, "Check ONLINE_SESSION_CLIENT_CONNECTION_MANAGER offset"); } }
namespace { namespace check_VEC3_ENTRIES { using lc_type=vec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3_ENTRIES offset"); } }
namespace { namespace check_LABELED_COLOR_LABEL { using lc_type=LabeledColor; static_assert(__builtin_offsetof(lc_type, label)==0, "Check LABELED_COLOR_LABEL offset"); } }
namespace { namespace check_LABELED_COLOR_COLOR { using lc_type=LabeledColor; static_assert(__builtin_offsetof(lc_type, color)==32, "Check LABELED_COLOR_COLOR offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CHARACTER_PATH { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, character_path)==856, "Check MOVEMENT_OBJECT_CHARACTER_PATH offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CHARACTER_SCRIPT_GETTER { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, character_script_getter)==968, "Check MOVEMENT_OBJECT_CHARACTER_SCRIPT_GETTER offset"); } }
namespace { namespace check_SELECTED_VARIANT_NAME { using lc_type=Online::SelectedVariant; static_assert(__builtin_offsetof(lc_type, name)==0, "Check SELECTED_VARIANT_NAME offset"); } }
namespace { namespace check_SELECTED_VARIANT_DESCRIPTION { using lc_type=Online::SelectedVariant; static_assert(__builtin_offsetof(lc_type, description)==32, "Check SELECTED_VARIANT_DESCRIPTION offset"); } }
namespace { namespace check_PAIR_FIRST_5 { using lc_type=std::pair<int, int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_5 offset"); } }
namespace { namespace check_PAIR_SECOND_6 { using lc_type=std::pair<int, int>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_6 offset"); } }
namespace { namespace check_CAMPAIGN_LEVELS { using lc_type=ModInstance::Campaign; static_assert(__builtin_offsetof(lc_type, levels)==928, "Check CAMPAIGN_LEVELS offset"); } }
namespace { namespace check_LEVEL_PATH { using lc_type=ModInstance::Level; static_assert(__builtin_offsetof(lc_type, path)==355, "Check LEVEL_PATH offset"); } }
namespace { namespace check_LEVEL_ID { using lc_type=ModInstance::Level; static_assert(__builtin_offsetof(lc_type, id)==0, "Check LEVEL_ID offset"); } }
namespace { namespace check_ENGINE_SAVE_FILE { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, save_file_)==256, "Check ENGINE_SAVE_FILE offset"); } }
namespace { namespace check_ONLINE_DIRECT_ADDRESS { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, direct_address_)==6272, "Check ONLINE_DIRECT_ADDRESS offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_IS_PLAYER { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, is_player)==1488, "Check MOVEMENT_OBJECT_IS_PLAYER offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CONTROLLED { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, controlled)==792, "Check MOVEMENT_OBJECT_CONTROLLED offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CONTROLLER_ID { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, controller_id)==1208, "Check MOVEMENT_OBJECT_CONTROLLER_ID offset"); } }
static_assert(
    sizeof(RosterSnapshot)==48 &&
    __builtin_offsetof(RosterSnapshot,slots)==0 &&
    std::is_trivially_destructible<decltype(RosterSnapshot::slots)::value_type>::value &&
    sizeof(decltype(RosterSnapshot::slots))==24 &&
    alignof(decltype(RosterSnapshot::slots)::value_type)<=alignof(long double) &&
    __builtin_offsetof(RosterSnapshot,players)==24 &&
    std::is_trivially_destructible<decltype(RosterSnapshot::players)::value_type>::value &&
    sizeof(decltype(RosterSnapshot::players))==24 &&
    alignof(decltype(RosterSnapshot::players)::value_type)<=alignof(long double), "Check RosterSnapshot destruction");
static_assert(
    sizeof(Online::LocalLobbyProfile)==40 &&
    __builtin_offsetof(Online::LocalLobbyProfile,name)==0 &&
    std::is_same<decltype(Online::LocalLobbyProfile::name),std::string>::value, "Check Online::LocalLobbyProfile destruction");
static_assert(
    sizeof(Online::LocalLobbyProfile)==40 &&
    __builtin_offsetof(Online::LocalLobbyProfile,name)==0 &&
    sizeof(decltype(Online::LocalLobbyProfile::name))==32 &&
    __builtin_offsetof(Online::LocalLobbyProfile,screen)==32 &&
    sizeof(decltype(Online::LocalLobbyProfile::screen))==4, "Check local_lobby_profile defaults");
static_assert(
    sizeof(LobbyAuthority::State)==56 &&
    __builtin_offsetof(LobbyAuthority::State,host)==0 &&
    sizeof(decltype(LobbyAuthority::State::host))==4 &&
    __builtin_offsetof(LobbyAuthority::State,leaders)==8 &&
    sizeof(decltype(LobbyAuthority::State::leaders))==48, "Check lobby_authority defaults");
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
    sizeof(Output)==32 &&
    __builtin_offsetof(Output,rows)==8 &&
    std::is_same<decltype(Output::rows),std::vector<LobbySlot>>::value, "Check Output destruction");
static_assert(
    sizeof(Online::SelectedVariant)==64 &&
    __builtin_offsetof(Online::SelectedVariant,name)==0 &&
    std::is_same<decltype(Online::SelectedVariant::name),std::string>::value &&
    __builtin_offsetof(Online::SelectedVariant,description)==32 &&
    std::is_same<decltype(Online::SelectedVariant::description),std::string>::value, "Check Online::SelectedVariant destruction");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<LobbyAuthority::Seat>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<LobbyText>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<Online::PendingRevive>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::map<unsigned int, LobbySlot>) == 48, "container ABI");
static_assert(sizeof(std::map<unsigned int, PlayerState>) == 48, "container ABI");
static_assert(sizeof(std::unordered_map<int, int>) == 56, "container ABI");
static_assert(sizeof(std::vector<LobbyAuthority::Seat>) == 24, "container ABI");
static_assert(sizeof(std::vector<LobbySlot>) == 24, "container ABI");
static_assert(sizeof(std::vector<LobbyText>) == 24, "container ABI");
static_assert(sizeof(std::vector<PlayerState>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(LabeledColor)==48, "Rust element width");
static_assert(sizeof(LobbyAuthority::Seat)==12, "Rust element width");
static_assert(sizeof(LobbySeat)==40, "Rust element width");
static_assert(sizeof(LobbyText)==16, "Rust element width");
static_assert(sizeof(Online::HeldHit)==16, "Rust element width");
static_assert(sizeof(Online::LocalLobbyProfile)==40, "Rust element width");
static_assert(sizeof(Online::ScriptApiDelivery)==72, "Rust element width");
static_assert(sizeof(Online::ScriptApiOutgoing)==72, "Rust element width");
static_assert(sizeof(SlotView)==64, "Rust element width");

#include "tree_node.h"
static_assert(sizeof(Online::SelectedVariant)==64 && alignof(Online::SelectedVariant)==8,"Session record layout");
static_assert(sizeof(LobbySlot)==104 && alignof(LobbySlot)==8,"Session record layout");
static_assert(sizeof(PlayerState)==72 && alignof(PlayerState)==8,"Session record layout");
static_assert(sizeof(Online::CutscenePlayerState)==56 && alignof(Online::CutscenePlayerState)==8,"Session record layout");
static_assert(sizeof(lc::TreeLayout<std::map<unsigned int, int>>::Node)==40 && sizeof(lc::TreeLayout<std::map<unsigned int, int>>::Value)==8 && __builtin_offsetof(lc::TreeLayout<std::map<unsigned int, int>>::Value,second)==4, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::map<std::string, KeyState>>::Node)==80 && sizeof(lc::TreeLayout<std::map<std::string, KeyState>>::Value)==48 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, KeyState>>::Value,second)==32, "Rust Tree entry");
static_assert(sizeof(lc::TreeLayout<std::map<unsigned int, std::map<std::string, KeyState>>>::Node)==88 && sizeof(lc::TreeLayout<std::map<unsigned int, std::map<std::string, KeyState>>>::Value)==56 && __builtin_offsetof(lc::TreeLayout<std::map<unsigned int, std::map<std::string, KeyState>>>::Value,second)==8, "Rust Tree entry");
static_assert(sizeof(lc::TreeLayout<std::map<std::string, std::map<std::string, int>>>::Node)==112 && sizeof(lc::TreeLayout<std::map<std::string, std::map<std::string, int>>>::Value)==80 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, std::map<std::string, int>>>::Value,second)==32, "Rust Tree node");

#include "hash_node.h"
static_assert(sizeof(lc::HashLayout<std::unordered_map<int, int>>::Node)==16 && sizeof(lc::HashLayout<std::unordered_map<int, int>>::Value)==8 && __builtin_offsetof(lc::HashLayout<std::unordered_map<int, int>>::Value,second)==4, "Rust Hash node");
static_assert(sizeof(lc::HashLayout<std::unordered_map<int, vec3>>::Node)==24 && sizeof(lc::HashLayout<std::unordered_map<int, vec3>>::Value)==16 && __builtin_offsetof(lc::HashLayout<std::unordered_map<int, vec3>>::Value,second)==4, "Rust Hash node");
static_assert(sizeof(AngelScriptUpdate)==32 && alignof(AngelScriptUpdate)==8,"Session record layout");

static_assert(sizeof(unsigned int) == 4, "Element size for unsigned int");
static_assert(sizeof(std::unique_ptr<ASContext>)==1*sizeof(void*),"deleter layout");

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(world, movement_object_apply_palette, MovementObject, &MovementObject::ApplyPalette, LichField::none, LichField::address, LichField::flag);

static_assert(__builtin_offsetof(Online, build_on_load_) == 4752 && sizeof(((Online*)nullptr)->build_on_load_) == 1, "Check ONLINE_BUILD_ON_LOAD view");

static_assert(sizeof(Roles)==1028 && sizeof(LobbySeat)==40 && sizeof(SlotView)==64);
static_assert(sizeof(LobbyText)==16 && sizeof(LobbySpan<int>)==16);
static_assert(sizeof(std::_Rb_tree_node<std::map<PeerID,PlayerID>::value_type>)==40);

static_assert(sizeof(LobbySlot)==104 && __builtin_offsetof(LobbySlot,bot_difficulty)==96 &&
    sizeof(Online::SelectedVariant)==64 && __builtin_offsetof(Online::SelectedVariant,description)==32, "Lobby copy fields");
