// ABI storage, native library calls and class dispatch for Online/match_score.
// Game logic lives in ../src/online/match_score.rs.
#include "support.h"
extern "C" void lich_online_match_score_rust_initialize_score_layout_score_layout(void*, void*);
// C++ UniformRandomBitGenerator facade. Keep libstdc++'s original choice
// of distributions and shuffling algorithm. Each engine owns its Rust state.
#include <random>
#include <cstdint>
#include <mutex>

// Host-authoritative combat scores, competitive rounds and deployment. Apache-2.0.
#include <Online/match_score.h>
#include <Online/pvp_settings.h>
#include <Online/player_sight.h>
#include <Online/weapon_inventory.h>
#include <Online/Message/create_entity.h>
#include <Online/Message/attach_to_message.h>
#include <Objects/itemobject.h>
#include <Objects/envobject.h>
#include <Physics/bulletworld.h>
#include <random>
#include <limits>
// Competitive spawn influences shared by deathmatch and capture the flag. Apache-2.0.

#include <Math/vec3math.h>
#include <algorithm>
#include <cmath>
#include <limits>
#include <vector>

class SceneGraph;
namespace CompetitiveSpawn {
// Walkable perimeter clamped to the authored part of the level. Returns an
// empty list and the original center when there is no connected navmesh.
std::vector<vec3> Perimeter(SceneGraph* graph, const vec3& origin, vec3& center, vec3& half_extent);

// Friendly fields attract a spawn. Any hostile field vetoes the location,
// including places covered by several friendly fields or another team's base.
struct Field { vec3 pos; float radius; bool friendly, base; bool contested = false; };
static_assert(sizeof(vec3)==12 && sizeof(Field)==20 && offsetof(Field, contested)==18);
} // namespace CompetitiveSpawn

#include <Online/friendly_progression.h>
#include <Online/session_saves.h>
#include <Online/online.h>
#include <Main/engine.h>
#include <Main/scenegraph.h>
#include <Game/level.h>
#include <AI/navmesh.h>
#include <Objects/movementobject.h>
#include <Internal/timer.h>
#include <Editors/map_editor.h>
#include <deque>
#include <UserInput/input.h>
#include <GUI/dimgui/dimgui.h>
#include <GUI/dimgui/imgui_impl_sdl_gl3.h>
#include <imgui.h>
#include <algorithm>
#include <cmath>
#include <set>
#include <map>

extern Timer game_timer;

namespace MatchScore {
namespace {
using PvPRules::Rule;
constexpr float kRoundRecapSeconds = 9.f;
struct Stats {
    int kills = 0, deaths = 0, assists = 0, captures = 0, returns = 0;
};
struct Life {
    int avatar = -1;
    float spawn_at = 0;
    bool down = false, held = false, awaiting_placement = false;
    int searches = 0;
    float placed_at = -100;
    vec3 spawn{0.f};
};
struct Base { int team; vec3 pos; float radius; };
struct Zone {
    vec3 pos{0.f};
    int owner = 0, claimant = 0;
    float progress = 0, radius = 4;
    bool locked = false;
};
struct Blade {
    vec3 home{0.f}, pos{0.f};
    int id = -1, team = 0, carrier = -1, target = -1, planted_by = -1;
    float timer = 0, arming = 0, disarming = 0;
    bool planted = false, moved = false;
};
struct Objectives {
    float started = -1, last = 0, tick = 0, move = 0, overtime = -1, next_jug = 0;
    int current = 0, jug = -1, jug_pending = -1, first_infected = -1, defender = -1;
    bool moving = false, pressures = false, entered = false;
    std::vector<Zone> zones;
    std::vector<Blade> blades;
    std::map<int,int> vip, conversions, vip_wait;
    std::map<int,int> points, streaks, penalties, control;
    std::set<int> alphas, last_bonus, carriers, respawn_now, vip_at_goal;
    std::vector<int> betrayals;
    Json::Value markers{Json::arrayValue};
};
struct State {
    Objectives game;
    std::vector<int> next_alpha;
    float saved_elapsed = 0;
    std::map<PlayerID, Stats> scores;
    std::map<int, int> round_points, round_wins, team_captures;
    std::map<PlayerID, int> round_deaths;
    std::vector<Base> bases;
    std::vector<vec3> markers;
    std::vector<PlayerID> pending_deaths;
    int round = 1, round_winner = -1;
    bool teams_ready = false, bases_ready = false, final = false, pending_finish = false;
    bool round_shop_offered = false;
    std::map<PlayerID, Life> lives;
    std::set<int> defeated;
    std::string winner, objective;
    std::deque<std::pair<float, std::string>> feed;
    std::map<PlayerID, int> ping;
    float finished = 0, next_publish = 0, next_update = 0;
    bool initialized = false, score_changed = false;
};
// PvP objective simulation, included in MatchScore's private namespace.
// Defeat callbacks may run under the peer lock. Queue changes to the roster,
// world and role assignments here and apply them on the host update instead.
using RosterRows = std::vector<PlayerState>;
using TeamSeats = std::map<int, std::vector<int>>;

static_assert(sizeof(Zone)==32 && sizeof(Blade)==60);

// Anchor the layout to the playable area, not the campaign entry point. CTF
// and the PVP Weapons variant use this same connected perimeter. Project the
// interior positions down onto terrain and validate the route in both directions.
class ObjectiveSites {
    SceneGraph* graph;
    NavMesh* nav;
    NavPoint start;
    vec3 origin, mid, extent;
    std::vector<vec3> samples;
    bool Reachable(vec3 point, vec3& ground);
    void Project(vec3 p, float height);
   public:
    ObjectiveSites(SceneGraph* scene, vec3 entry);
    std::vector<Zone> Locations(int count, bool center, bool bases, const std::vector<Zone>& keep_clear = {});
};

// Pickup and drop use the game's normal item ownership protocol. Only the
// host advances an arm/disarm timer, accepts a carrier or removes the item.

}  // namespace

// Draw from the same authoritative score and marker snapshot on every peer.
// Team cards stay in a stable order even when the lead changes hands.
struct ScoreLayout {
    float scale, width;
    bool sides;
    unsigned columns;
    explicit ScoreLayout(ImVec2 screen) {lich_online_match_score_rust_initialize_score_layout_score_layout(lc::pointer(this), lc::address(screen));}
};

}  // namespace MatchScore

namespace { namespace check_OBJECT_ENABLED { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, enabled_)==45, "Check OBJECT_ENABLED offset"); } }
namespace { namespace check_OBJECT_EXCLUDE_FROM_SAVE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, exclude_from_save)==228, "Check OBJECT_EXCLUDE_FROM_SAVE offset"); } }
namespace { namespace check_ENV_OBJECT_BULLET_OBJECT { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, bullet_object_)==680, "Check ENV_OBJECT_BULLET_OBJECT offset"); } }
namespace { namespace check_ENV_OBJECT_NO_NAVMESH { using lc_type=EnvObject; static_assert(__builtin_offsetof(lc_type, no_navmesh)==800, "Check ENV_OBJECT_NO_NAVMESH offset"); } }
namespace { namespace check_OBJECT_BOX { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, box_)==64, "Check OBJECT_BOX offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_MAP_EDITOR_STATE { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, state_)==0, "Check MAP_EDITOR_STATE offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CONTROLLED { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, controlled)==792, "Check MOVEMENT_OBJECT_CONTROLLED offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CONTROLLER_ID { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, controller_id)==1208, "Check MOVEMENT_OBJECT_CONTROLLER_ID offset"); } }
namespace { namespace check_PLAYER_STATE_PLAYER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, player_id)==0, "Check PLAYER_STATE_PLAYER_ID offset"); } }
namespace { namespace check_PLAYER_STATE_OBJECT_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, object_id)==56, "Check PLAYER_STATE_OBJECT_ID offset"); } }
namespace { namespace check_PLAYER_STATE_PLAYERNAME { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, playername)==24, "Check PLAYER_STATE_PLAYERNAME offset"); } }
namespace { namespace check_SCENE_GRAPH_MOVEMENT_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, movement_objects_)==13336, "Check SCENE_GRAPH_MOVEMENT_OBJECTS offset"); } }
namespace { namespace check_STATE_ROUND { using lc_type=MatchScore::State; static_assert(__builtin_offsetof(lc_type, round)==1064, "Check STATE_ROUND offset"); } }
namespace { namespace check_PLAYER_STATE_TEAM { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, team)==12, "Check PLAYER_STATE_TEAM offset"); } }
namespace { namespace check_STATE_WINNER { using lc_type=MatchScore::State; static_assert(__builtin_offsetof(lc_type, winner)==1176, "Check STATE_WINNER offset"); } }
namespace { namespace check_STATE_INITIALIZED { using lc_type=MatchScore::State; static_assert(__builtin_offsetof(lc_type, initialized)==1380, "Check STATE_INITIALIZED offset"); } }
namespace { namespace check_STATE_TEAMS_READY { using lc_type=MatchScore::State; static_assert(__builtin_offsetof(lc_type, teams_ready)==1072, "Check STATE_TEAMS_READY offset"); } }
namespace { namespace check_STATE_FINAL { using lc_type=MatchScore::State; static_assert(__builtin_offsetof(lc_type, final)==1074, "Check STATE_FINAL offset"); } }
namespace { namespace check_STATE_OBJECTIVE { using lc_type=MatchScore::State; static_assert(__builtin_offsetof(lc_type, objective)==1208, "Check STATE_OBJECTIVE offset"); } }
namespace { namespace check_STATE_GAME { using lc_type=MatchScore::State; static_assert(__builtin_offsetof(lc_type, game)==0, "Check STATE_GAME offset"); } }
namespace { namespace check_OBJECTIVES_MARKERS { using lc_type=MatchScore::Objectives; static_assert(__builtin_offsetof(lc_type, markers)==696, "Check OBJECTIVES_MARKERS offset"); } }
namespace { namespace check_STATE_FEED { using lc_type=MatchScore::State; static_assert(__builtin_offsetof(lc_type, feed)==1240, "Check STATE_FEED offset"); } }
namespace { namespace check_TIMER_WALL_TIME { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, wall_time)==20, "Check TIMER_WALL_TIME offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<float, std::string>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<float, std::string>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND offset"); } }
namespace { namespace check_STATE_ROUND_POINTS { using lc_type=MatchScore::State; static_assert(__builtin_offsetof(lc_type, round_points)==800, "Check STATE_ROUND_POINTS offset"); } }
namespace { namespace check_PAIR_FIRST_2 { using lc_type=std::pair<const int, int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_2 offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const int, int>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_STATE_ROUND_WINS { using lc_type=MatchScore::State; static_assert(__builtin_offsetof(lc_type, round_wins)==848, "Check STATE_ROUND_WINS offset"); } }
namespace { namespace check_STATE_TEAM_CAPTURES { using lc_type=MatchScore::State; static_assert(__builtin_offsetof(lc_type, team_captures)==896, "Check STATE_TEAM_CAPTURES offset"); } }
namespace { namespace check_STATE_SCORES { using lc_type=MatchScore::State; static_assert(__builtin_offsetof(lc_type, scores)==752, "Check STATE_SCORES offset"); } }
namespace { namespace check_PAIR_FIRST_3 { using lc_type=std::pair<const unsigned int, MatchScore::Stats>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_3 offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<const unsigned int, MatchScore::Stats>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_STATS_KILLS { using lc_type=MatchScore::Stats; static_assert(__builtin_offsetof(lc_type, kills)==0, "Check STATS_KILLS offset"); } }
namespace { namespace check_STATS_DEATHS { using lc_type=MatchScore::Stats; static_assert(__builtin_offsetof(lc_type, deaths)==4, "Check STATS_DEATHS offset"); } }
namespace { namespace check_STATS_ASSISTS { using lc_type=MatchScore::Stats; static_assert(__builtin_offsetof(lc_type, assists)==8, "Check STATS_ASSISTS offset"); } }
namespace { namespace check_STATE_PING { using lc_type=MatchScore::State; static_assert(__builtin_offsetof(lc_type, ping)==1320, "Check STATE_PING offset"); } }
namespace { namespace check_PAIR_SECOND_4 { using lc_type=std::pair<const unsigned int, int>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_4 offset"); } }
namespace { namespace check_STATS_CAPTURES { using lc_type=MatchScore::Stats; static_assert(__builtin_offsetof(lc_type, captures)==12, "Check STATS_CAPTURES offset"); } }
namespace { namespace check_STATS_RETURNS { using lc_type=MatchScore::Stats; static_assert(__builtin_offsetof(lc_type, returns)==16, "Check STATS_RETURNS offset"); } }
namespace { namespace check_OBJECTIVES_POINTS { using lc_type=MatchScore::Objectives; static_assert(__builtin_offsetof(lc_type, points)==240, "Check OBJECTIVES_POINTS offset"); } }
namespace { namespace check_STATE_SCORE_CHANGED { using lc_type=MatchScore::State; static_assert(__builtin_offsetof(lc_type, score_changed)==1381, "Check STATE_SCORE_CHANGED offset"); } }
namespace { namespace check_STATE_ROUND_WINNER { using lc_type=MatchScore::State; static_assert(__builtin_offsetof(lc_type, round_winner)==1068, "Check STATE_ROUND_WINNER offset"); } }
namespace { namespace check_STATE_FINISHED { using lc_type=MatchScore::State; static_assert(__builtin_offsetof(lc_type, finished)==1368, "Check STATE_FINISHED offset"); } }
namespace { namespace check_STATE_PENDING_FINISH { using lc_type=MatchScore::State; static_assert(__builtin_offsetof(lc_type, pending_finish)==1075, "Check STATE_PENDING_FINISH offset"); } }
namespace { namespace check_STATE_ROUND_SHOP_OFFERED { using lc_type=MatchScore::State; static_assert(__builtin_offsetof(lc_type, round_shop_offered)==1076, "Check STATE_ROUND_SHOP_OFFERED offset"); } }
namespace { namespace check_PLAYER_STATE_CONNECTED { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, connected)==20, "Check PLAYER_STATE_CONNECTED offset"); } }
namespace { namespace check_PLAYER_STATE_IS_BOT { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, is_bot)==21, "Check PLAYER_STATE_IS_BOT offset"); } }
namespace { namespace check_PAIR_FIRST_4 { using lc_type=std::pair<const int, std::vector<int>>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_4 offset"); } }
namespace { namespace check_PAIR_SECOND_5 { using lc_type=std::pair<const int, std::vector<int>>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_5 offset"); } }
namespace { namespace check_STATE_LIVES { using lc_type=MatchScore::State; static_assert(__builtin_offsetof(lc_type, lives)==1080, "Check STATE_LIVES offset"); } }
namespace { namespace check_LIFE_DOWN { using lc_type=MatchScore::Life; static_assert(__builtin_offsetof(lc_type, down)==8, "Check LIFE_DOWN offset"); } }
namespace { namespace check_STATE_DEFEATED { using lc_type=MatchScore::State; static_assert(__builtin_offsetof(lc_type, defeated)==1128, "Check STATE_DEFEATED offset"); } }
namespace { namespace check_OBJECTIVES_RESPAWN_NOW { using lc_type=MatchScore::Objectives; static_assert(__builtin_offsetof(lc_type, respawn_now)==576, "Check OBJECTIVES_RESPAWN_NOW offset"); } }
namespace { namespace check_OBJECTIVES_ZONES { using lc_type=MatchScore::Objectives; static_assert(__builtin_offsetof(lc_type, zones)==48, "Check OBJECTIVES_ZONES offset"); } }
namespace { namespace check_OBJECTIVES_CURRENT { using lc_type=MatchScore::Objectives; static_assert(__builtin_offsetof(lc_type, current)==24, "Check OBJECTIVES_CURRENT offset"); } }
namespace { namespace check_OBJECTIVES_ENTERED { using lc_type=MatchScore::Objectives; static_assert(__builtin_offsetof(lc_type, entered)==46, "Check OBJECTIVES_ENTERED offset"); } }
namespace { namespace check_OBJECTIVES_VIP_AT_GOAL { using lc_type=MatchScore::Objectives; static_assert(__builtin_offsetof(lc_type, vip_at_goal)==624, "Check OBJECTIVES_VIP_AT_GOAL offset"); } }
namespace { namespace check_TIMER_GAME_TIME { using lc_type=Timer; static_assert(__builtin_offsetof(lc_type, game_time)==16, "Check TIMER_GAME_TIME offset"); } }
namespace { namespace check_OBJECTIVES_MOVE { using lc_type=MatchScore::Objectives; static_assert(__builtin_offsetof(lc_type, move)==12, "Check OBJECTIVES_MOVE offset"); } }
namespace { namespace check_OBJECTIVES_JUG { using lc_type=MatchScore::Objectives; static_assert(__builtin_offsetof(lc_type, jug)==28, "Check OBJECTIVES_JUG offset"); } }
namespace { namespace check_OBJECTIVES_JUG_PENDING { using lc_type=MatchScore::Objectives; static_assert(__builtin_offsetof(lc_type, jug_pending)==32, "Check OBJECTIVES_JUG_PENDING offset"); } }
namespace { namespace check_OBJECTIVES_NEXT_JUG { using lc_type=MatchScore::Objectives; static_assert(__builtin_offsetof(lc_type, next_jug)==20, "Check OBJECTIVES_NEXT_JUG offset"); } }
namespace { namespace check_OBJECTIVES_VIP { using lc_type=MatchScore::Objectives; static_assert(__builtin_offsetof(lc_type, vip)==96, "Check OBJECTIVES_VIP offset"); } }
namespace { namespace check_OBJECTIVES_STREAKS { using lc_type=MatchScore::Objectives; static_assert(__builtin_offsetof(lc_type, streaks)==288, "Check OBJECTIVES_STREAKS offset"); } }
namespace { namespace check_STATE_ROUND_DEATHS { using lc_type=MatchScore::State; static_assert(__builtin_offsetof(lc_type, round_deaths)==944, "Check STATE_ROUND_DEATHS offset"); } }
namespace { namespace check_OBJECTIVES_CARRIERS { using lc_type=MatchScore::Objectives; static_assert(__builtin_offsetof(lc_type, carriers)==528, "Check OBJECTIVES_CARRIERS offset"); } }
namespace { namespace check_OBJECTIVES_CONVERSIONS { using lc_type=MatchScore::Objectives; static_assert(__builtin_offsetof(lc_type, conversions)==144, "Check OBJECTIVES_CONVERSIONS offset"); } }
namespace { namespace check_OBJECTIVES_PENALTIES { using lc_type=MatchScore::Objectives; static_assert(__builtin_offsetof(lc_type, penalties)==336, "Check OBJECTIVES_PENALTIES offset"); } }
namespace { namespace check_OBJECTIVES_BETRAYALS { using lc_type=MatchScore::Objectives; static_assert(__builtin_offsetof(lc_type, betrayals)==672, "Check OBJECTIVES_BETRAYALS offset"); } }
namespace { namespace check_OBJECTIVES_FIRST_INFECTED { using lc_type=MatchScore::Objectives; static_assert(__builtin_offsetof(lc_type, first_infected)==36, "Check OBJECTIVES_FIRST_INFECTED offset"); } }
namespace { namespace check_OBJECTIVES_VIP_WAIT { using lc_type=MatchScore::Objectives; static_assert(__builtin_offsetof(lc_type, vip_wait)==192, "Check OBJECTIVES_VIP_WAIT offset"); } }
namespace { namespace check_OBJECTIVES_MOVING { using lc_type=MatchScore::Objectives; static_assert(__builtin_offsetof(lc_type, moving)==44, "Check OBJECTIVES_MOVING offset"); } }
namespace { namespace check_STATE_SAVED_ELAPSED { using lc_type=MatchScore::State; static_assert(__builtin_offsetof(lc_type, saved_elapsed)==744, "Check STATE_SAVED_ELAPSED offset"); } }
namespace { namespace check_STATE_NEXT_ALPHA { using lc_type=MatchScore::State; static_assert(__builtin_offsetof(lc_type, next_alpha)==720, "Check STATE_NEXT_ALPHA offset"); } }
namespace { namespace check_OBJECTIVES_ALPHAS { using lc_type=MatchScore::Objectives; static_assert(__builtin_offsetof(lc_type, alphas)==432, "Check OBJECTIVES_ALPHAS offset"); } }
namespace { namespace check_LOBBY_SLOT_TEAM_RESERVED { using lc_type=LobbySlot; static_assert(__builtin_offsetof(lc_type, team_reserved)==76, "Check LOBBY_SLOT_TEAM_RESERVED offset"); } }
namespace { namespace check_PLAYER_STATE_LOCAL_INDEX { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, local_index)==8, "Check PLAYER_STATE_LOCAL_INDEX offset"); } }
namespace { namespace check_OBJECTIVE_SITES_GRAPH { using lc_type=MatchScore::ObjectiveSites; static_assert(__builtin_offsetof(lc_type, graph)==0, "Check OBJECTIVE_SITES_GRAPH offset"); } }
namespace { namespace check_SCENE_GRAPH_BULLET_WORLD { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, bullet_world_)==33400, "Check SCENE_GRAPH_BULLET_WORLD offset"); } }
namespace { namespace check_OBJECTIVE_SITES_START { using lc_type=MatchScore::ObjectiveSites; static_assert(__builtin_offsetof(lc_type, start)==16, "Check OBJECTIVE_SITES_START offset"); } }
namespace { namespace check_OBJECTIVE_SITES_NAV { using lc_type=MatchScore::ObjectiveSites; static_assert(__builtin_offsetof(lc_type, nav)==8, "Check OBJECTIVE_SITES_NAV offset"); } }
namespace { namespace check_NAV_PATH_SUCCESS { using lc_type=NavPath; static_assert(__builtin_offsetof(lc_type, success)==48, "Check NAV_PATH_SUCCESS offset"); } }
namespace { namespace check_NAV_PATH_WAYPOINTS { using lc_type=NavPath; static_assert(__builtin_offsetof(lc_type, waypoints)==0, "Check NAV_PATH_WAYPOINTS offset"); } }
namespace { namespace check_OBJECTIVE_SITES_SAMPLES { using lc_type=MatchScore::ObjectiveSites; static_assert(__builtin_offsetof(lc_type, samples)==72, "Check OBJECTIVE_SITES_SAMPLES offset"); } }
namespace { namespace check_OBJECTIVE_SITES_MID { using lc_type=MatchScore::ObjectiveSites; static_assert(__builtin_offsetof(lc_type, mid)==44, "Check OBJECTIVE_SITES_MID offset"); } }
namespace { namespace check_OBJECTIVE_SITES_EXTENT { using lc_type=MatchScore::ObjectiveSites; static_assert(__builtin_offsetof(lc_type, extent)==56, "Check OBJECTIVE_SITES_EXTENT offset"); } }
namespace { namespace check_ZONE_POS { using lc_type=MatchScore::Zone; static_assert(__builtin_offsetof(lc_type, pos)==0, "Check ZONE_POS offset"); } }
namespace { namespace check_ZONE_OWNER { using lc_type=MatchScore::Zone; static_assert(__builtin_offsetof(lc_type, owner)==12, "Check ZONE_OWNER offset"); } }
namespace { namespace check_ZONE_RADIUS { using lc_type=MatchScore::Zone; static_assert(__builtin_offsetof(lc_type, radius)==24, "Check ZONE_RADIUS offset"); } }
namespace { namespace check_PAIR_SECOND_6 { using lc_type=std::pair<float, unsigned long>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_6 offset"); } }
namespace { namespace check_ZONE_CLAIMANT { using lc_type=MatchScore::Zone; static_assert(__builtin_offsetof(lc_type, claimant)==16, "Check ZONE_CLAIMANT offset"); } }
namespace { namespace check_ZONE_PROGRESS { using lc_type=MatchScore::Zone; static_assert(__builtin_offsetof(lc_type, progress)==20, "Check ZONE_PROGRESS offset"); } }
namespace { namespace check_ZONE_LOCKED { using lc_type=MatchScore::Zone; static_assert(__builtin_offsetof(lc_type, locked)==28, "Check ZONE_LOCKED offset"); } }
namespace { namespace check_OBJECTIVE_SITES_ORIGIN { using lc_type=MatchScore::ObjectiveSites; static_assert(__builtin_offsetof(lc_type, origin)==32, "Check OBJECTIVE_SITES_ORIGIN offset"); } }
namespace { namespace check_OBJECT_OBJ_FILE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, obj_file)==144, "Check OBJECT_OBJ_FILE offset"); } }
namespace { namespace check_BLADE_ID { using lc_type=MatchScore::Blade; static_assert(__builtin_offsetof(lc_type, id)==24, "Check BLADE_ID offset"); } }
namespace { namespace check_BLADE_CARRIER { using lc_type=MatchScore::Blade; static_assert(__builtin_offsetof(lc_type, carrier)==32, "Check BLADE_CARRIER offset"); } }
namespace { namespace check_BLADE_POS { using lc_type=MatchScore::Blade; static_assert(__builtin_offsetof(lc_type, pos)==12, "Check BLADE_POS offset"); } }
namespace { namespace check_BLADE_PLANTED_BY { using lc_type=MatchScore::Blade; static_assert(__builtin_offsetof(lc_type, planted_by)==40, "Check BLADE_PLANTED_BY offset"); } }
namespace { namespace check_BLADE_TARGET { using lc_type=MatchScore::Blade; static_assert(__builtin_offsetof(lc_type, target)==36, "Check BLADE_TARGET offset"); } }
namespace { namespace check_BLADE_DISARMING { using lc_type=MatchScore::Blade; static_assert(__builtin_offsetof(lc_type, disarming)==52, "Check BLADE_DISARMING offset"); } }
namespace { namespace check_BLADE_ARMING { using lc_type=MatchScore::Blade; static_assert(__builtin_offsetof(lc_type, arming)==48, "Check BLADE_ARMING offset"); } }
namespace { namespace check_BLADE_TIMER { using lc_type=MatchScore::Blade; static_assert(__builtin_offsetof(lc_type, timer)==44, "Check BLADE_TIMER offset"); } }
namespace { namespace check_BLADE_PLANTED { using lc_type=MatchScore::Blade; static_assert(__builtin_offsetof(lc_type, planted)==56, "Check BLADE_PLANTED offset"); } }
namespace { namespace check_BLADE_HOME { using lc_type=MatchScore::Blade; static_assert(__builtin_offsetof(lc_type, home)==0, "Check BLADE_HOME offset"); } }
namespace { namespace check_BLADE_MOVED { using lc_type=MatchScore::Blade; static_assert(__builtin_offsetof(lc_type, moved)==57, "Check BLADE_MOVED offset"); } }
namespace { namespace check_OBJECT_EXCLUDE_FROM_UNDO { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, exclude_from_undo)==227, "Check OBJECT_EXCLUDE_FROM_UNDO offset"); } }
namespace { namespace check_OBJECTIVES_STARTED { using lc_type=MatchScore::Objectives; static_assert(__builtin_offsetof(lc_type, started)==0, "Check OBJECTIVES_STARTED offset"); } }
namespace { namespace check_OBJECTIVES_LAST { using lc_type=MatchScore::Objectives; static_assert(__builtin_offsetof(lc_type, last)==4, "Check OBJECTIVES_LAST offset"); } }
namespace { namespace check_OBJECTIVES_TICK { using lc_type=MatchScore::Objectives; static_assert(__builtin_offsetof(lc_type, tick)==8, "Check OBJECTIVES_TICK offset"); } }
namespace { namespace check_OBJECTIVES_DEFENDER { using lc_type=MatchScore::Objectives; static_assert(__builtin_offsetof(lc_type, defender)==40, "Check OBJECTIVES_DEFENDER offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_POSITION { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, position)==1492, "Check MOVEMENT_OBJECT_POSITION offset"); } }
namespace { namespace check_OBJECTIVES_BLADES { using lc_type=MatchScore::Objectives; static_assert(__builtin_offsetof(lc_type, blades)==72, "Check OBJECTIVES_BLADES offset"); } }
namespace { namespace check_STATE_BASES { using lc_type=MatchScore::State; static_assert(__builtin_offsetof(lc_type, bases)==992, "Check STATE_BASES offset"); } }
namespace { namespace check_BASE_TEAM { using lc_type=MatchScore::Base; static_assert(__builtin_offsetof(lc_type, team)==0, "Check BASE_TEAM offset"); } }
namespace { namespace check_BASE_POS { using lc_type=MatchScore::Base; static_assert(__builtin_offsetof(lc_type, pos)==4, "Check BASE_POS offset"); } }
namespace { namespace check_BASE_RADIUS { using lc_type=MatchScore::Base; static_assert(__builtin_offsetof(lc_type, radius)==16, "Check BASE_RADIUS offset"); } }
namespace { namespace check_BLADE_TEAM { using lc_type=MatchScore::Blade; static_assert(__builtin_offsetof(lc_type, team)==28, "Check BLADE_TEAM offset"); } }
namespace { namespace check_OBJECTIVES_OVERTIME { using lc_type=MatchScore::Objectives; static_assert(__builtin_offsetof(lc_type, overtime)==16, "Check OBJECTIVES_OVERTIME offset"); } }
namespace { namespace check_OBJECTIVES_PRESSURES { using lc_type=MatchScore::Objectives; static_assert(__builtin_offsetof(lc_type, pressures)==45, "Check OBJECTIVES_PRESSURES offset"); } }
namespace { namespace check_OBJECTIVES_CONTROL { using lc_type=MatchScore::Objectives; static_assert(__builtin_offsetof(lc_type, control)==384, "Check OBJECTIVES_CONTROL offset"); } }
namespace { namespace check_OBJECTIVES_LAST_BONUS { using lc_type=MatchScore::Objectives; static_assert(__builtin_offsetof(lc_type, last_bonus)==480, "Check OBJECTIVES_LAST_BONUS offset"); } }
namespace { namespace check_PAIR_SECOND_7 { using lc_type=std::pair<std::_Rb_tree_const_iterator<int>, bool>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_7 offset"); } }
namespace { namespace check_STATE_PENDING_DEATHS { using lc_type=MatchScore::State; static_assert(__builtin_offsetof(lc_type, pending_deaths)==1040, "Check STATE_PENDING_DEATHS offset"); } }
namespace { namespace check_PAIR_SECOND_8 { using lc_type=std::pair<std::_Rb_tree_const_iterator<unsigned int>, bool>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_8 offset"); } }
namespace { namespace check_LOBBY_SLOT_NEXT_TEAM { using lc_type=LobbySlot; static_assert(__builtin_offsetof(lc_type, next_team)==80, "Check LOBBY_SLOT_NEXT_TEAM offset"); } }
namespace { namespace check_LIFE_AVATAR { using lc_type=MatchScore::Life; static_assert(__builtin_offsetof(lc_type, avatar)==0, "Check LIFE_AVATAR offset"); } }
namespace { namespace check_LIFE_SEARCHES { using lc_type=MatchScore::Life; static_assert(__builtin_offsetof(lc_type, searches)==12, "Check LIFE_SEARCHES offset"); } }
namespace { namespace check_FIELD_POS { using lc_type=CompetitiveSpawn::Field; static_assert(__builtin_offsetof(lc_type, pos)==0, "Check FIELD_POS offset"); } }
namespace { namespace check_FIELD_RADIUS { using lc_type=CompetitiveSpawn::Field; static_assert(__builtin_offsetof(lc_type, radius)==12, "Check FIELD_RADIUS offset"); } }
namespace { namespace check_FIELD_FRIENDLY { using lc_type=CompetitiveSpawn::Field; static_assert(__builtin_offsetof(lc_type, friendly)==16, "Check FIELD_FRIENDLY offset"); } }
namespace { namespace check_FIELD_BASE { using lc_type=CompetitiveSpawn::Field; static_assert(__builtin_offsetof(lc_type, base)==17, "Check FIELD_BASE offset"); } }
namespace { namespace check_FIELD_CONTESTED { using lc_type=CompetitiveSpawn::Field; static_assert(__builtin_offsetof(lc_type, contested)==18, "Check FIELD_CONTESTED offset"); } }
namespace { namespace check_PAIR_SECOND_9 { using lc_type=std::pair<const unsigned int, MatchScore::Life>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_9 offset"); } }
namespace { namespace check_LIFE_HELD { using lc_type=MatchScore::Life; static_assert(__builtin_offsetof(lc_type, held)==9, "Check LIFE_HELD offset"); } }
namespace { namespace check_LIFE_AWAITING_PLACEMENT { using lc_type=MatchScore::Life; static_assert(__builtin_offsetof(lc_type, awaiting_placement)==10, "Check LIFE_AWAITING_PLACEMENT offset"); } }
namespace { namespace check_LIFE_PLACED_AT { using lc_type=MatchScore::Life; static_assert(__builtin_offsetof(lc_type, placed_at)==16, "Check LIFE_PLACED_AT offset"); } }
namespace { namespace check_LIFE_SPAWN { using lc_type=MatchScore::Life; static_assert(__builtin_offsetof(lc_type, spawn)==20, "Check LIFE_SPAWN offset"); } }
namespace { namespace check_STATE_MARKERS { using lc_type=MatchScore::State; static_assert(__builtin_offsetof(lc_type, markers)==1016, "Check STATE_MARKERS offset"); } }
namespace { namespace check_STATE_BASES_READY { using lc_type=MatchScore::State; static_assert(__builtin_offsetof(lc_type, bases_ready)==1073, "Check STATE_BASES_READY offset"); } }
namespace { namespace check_PAIR_FIRST_5 { using lc_type=std::pair<const unsigned int, MatchScore::Life>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_5 offset"); } }
namespace { namespace check_LOBBY_SLOT_UID { using lc_type=LobbySlot; static_assert(__builtin_offsetof(lc_type, uid)==8, "Check LOBBY_SLOT_UID offset"); } }
namespace { namespace check_LIFE_SPAWN_AT { using lc_type=MatchScore::Life; static_assert(__builtin_offsetof(lc_type, spawn_at)==4, "Check LIFE_SPAWN_AT offset"); } }
namespace { namespace check_LOBBY_SLOT_ID { using lc_type=LobbySlot; static_assert(__builtin_offsetof(lc_type, id)==0, "Check LOBBY_SLOT_ID offset"); } }
namespace { namespace check_STATE_NEXT_PUBLISH { using lc_type=MatchScore::State; static_assert(__builtin_offsetof(lc_type, next_publish)==1372, "Check STATE_NEXT_PUBLISH offset"); } }
namespace { namespace check_STATE_NEXT_UPDATE { using lc_type=MatchScore::State; static_assert(__builtin_offsetof(lc_type, next_update)==1376, "Check STATE_NEXT_UPDATE offset"); } }
namespace { namespace check_PLAYER_STATE_PEER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, peer_id)==4, "Check PLAYER_STATE_PEER_ID offset"); } }
namespace { namespace check_ENGINE_WAITING_FOR_INPUT { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, waiting_for_input_)==6648, "Check ENGINE_WAITING_FOR_INPUT offset"); } }
namespace { namespace check_ONLINE_HOST_STARTED_LEVEL { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, host_started_level)==2728, "Check ONLINE_HOST_STARTED_LEVEL offset"); } }
namespace { namespace check_PEER_PEER_ID { using lc_type=Peer; static_assert(__builtin_offsetof(lc_type, peer_id)==0, "Check PEER_PEER_ID offset"); } }
namespace { namespace check_PEER_CURRENT_PING_DELTA { using lc_type=Peer; static_assert(__builtin_offsetof(lc_type, current_ping_delta)==68, "Check PEER_CURRENT_PING_DELTA offset"); } }
namespace { namespace check_IM_VEC2_X { using lc_type=ImVec2; static_assert(__builtin_offsetof(lc_type, x)==0, "Check IM_VEC2_X offset"); } }
namespace { namespace check_IM_VEC2_Y { using lc_type=ImVec2; static_assert(__builtin_offsetof(lc_type, y)==4, "Check IM_VEC2_Y offset"); } }
namespace { namespace check_SCORE_LAYOUT_SCALE { using lc_type=MatchScore::ScoreLayout; static_assert(__builtin_offsetof(lc_type, scale)==0, "Check SCORE_LAYOUT_SCALE offset"); } }
namespace { namespace check_SCORE_LAYOUT_WIDTH { using lc_type=MatchScore::ScoreLayout; static_assert(__builtin_offsetof(lc_type, width)==4, "Check SCORE_LAYOUT_WIDTH offset"); } }
namespace { namespace check_SCORE_LAYOUT_SIDES { using lc_type=MatchScore::ScoreLayout; static_assert(__builtin_offsetof(lc_type, sides)==8, "Check SCORE_LAYOUT_SIDES offset"); } }
namespace { namespace check_SCORE_LAYOUT_COLUMNS { using lc_type=MatchScore::ScoreLayout; static_assert(__builtin_offsetof(lc_type, columns)==12, "Check SCORE_LAYOUT_COLUMNS offset"); } }
namespace { namespace check_IM_GUI_IO_DISPLAY_SIZE { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, DisplaySize)==8, "Check IM_GUI_IO_DISPLAY_SIZE offset"); } }
namespace { namespace check_PAIR_SECOND_10 { using lc_type=std::pair<int, int>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_10 offset"); } }
namespace { namespace check_PAIR_FIRST_6 { using lc_type=std::pair<int, int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_6 offset"); } }
namespace { namespace check_IM_GUI_IO_WANT_TEXT_INPUT { using lc_type=ImGuiIO; static_assert(__builtin_offsetof(lc_type, WantTextInput)==918, "Check IM_GUI_IO_WANT_TEXT_INPUT offset"); } }
namespace { namespace check_ONLINE_LEVEL_NAME { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, level_name)==2624, "Check ONLINE_LEVEL_NAME offset"); } }
static_assert(
    sizeof(MatchScore::Zone)==32 &&
    __builtin_offsetof(MatchScore::Zone,radius)==24 &&
    sizeof(decltype(MatchScore::Zone::radius))==4, "Check objective_zone defaults");
static_assert(
    sizeof(MatchScore::ObjectiveSites)==96 &&
    __builtin_offsetof(MatchScore::ObjectiveSites,samples)==72 &&
    std::is_trivially_destructible<decltype(MatchScore::ObjectiveSites::samples)::value_type>::value &&
    sizeof(decltype(MatchScore::ObjectiveSites::samples))==24 &&
    alignof(decltype(MatchScore::ObjectiveSites::samples)::value_type)<=alignof(long double), "Check MatchScore::ObjectiveSites destruction");
static_assert(
    sizeof(MatchScore::Blade)==60 &&
    __builtin_offsetof(MatchScore::Blade,id)==24 &&
    sizeof(decltype(MatchScore::Blade::id))==4 &&
    __builtin_offsetof(MatchScore::Blade,carrier)==32 &&
    sizeof(decltype(MatchScore::Blade::carrier))==4 &&
    __builtin_offsetof(MatchScore::Blade,target)==36 &&
    sizeof(decltype(MatchScore::Blade::target))==4 &&
    __builtin_offsetof(MatchScore::Blade,planted_by)==40 &&
    sizeof(decltype(MatchScore::Blade::planted_by))==4, "Check blade defaults");

static_assert(sizeof(MatchScore::Stats)==20 && sizeof(MatchScore::Life)==32);
static_assert(sizeof(MatchScore::Base)==20 && sizeof(MatchScore::Zone)==32);
static_assert(sizeof(MatchScore::Blade)==60 && sizeof(MatchScore::Objectives)==720);
static_assert(sizeof(Json::Value)==24 && sizeof(std::pair<float,std::string>)==40);
using StatRow = std::pair<const unsigned, MatchScore::Stats>;
static_assert(offsetof(StatRow,second)==4, "score table offset");

// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<CompetitiveSpawn::Field>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<MatchScore::Base>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<MatchScore::Zone>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<Object *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<std::pair<float, unsigned long>>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<vec3>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::map<int, std::vector<int>>) == 48, "container ABI");
static_assert(sizeof(std::map<unsigned int, MatchScore::Life>) == 48, "container ABI");
static_assert(sizeof(std::map<unsigned int, MatchScore::Stats>) == 48, "container ABI");
static_assert(sizeof(std::vector<CompetitiveSpawn::Field>) == 24, "container ABI");
static_assert(sizeof(std::vector<MatchScore::Base>) == 24, "container ABI");
static_assert(sizeof(std::vector<MatchScore::Blade>) == 24, "container ABI");
static_assert(sizeof(std::vector<MatchScore::Zone>) == 24, "container ABI");
static_assert(sizeof(std::vector<PlayerState>) == 24, "container ABI");
static_assert(sizeof(std::vector<std::pair<float, unsigned long>>) == 24, "container ABI");
static_assert(sizeof(std::vector<vec3>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(CompetitiveSpawn::Field)==20, "Rust element width");
static_assert(sizeof(MatchScore::Base)==20, "Rust element width");
static_assert(sizeof(MatchScore::Blade)==60, "Rust element width");
static_assert(sizeof(MatchScore::Zone)==32, "Rust element width");
static_assert(sizeof(int) == 4, "Element size for int");
static_assert(sizeof(std::pair<float, unsigned long>)==16, "Rust element width");
static_assert(sizeof(std::pair<int, int>)==8, "Rust element width");
static_assert(sizeof(vec3) == 12, "Element size for vec3");
using LcPair0 = std::pair<float, unsigned long>;
static_assert(offsetof(LcPair0, first)==0 && offsetof(LcPair0, second)==8, "pair construction layout");
using LcPair1 = std::pair<int, int>;
static_assert(offsetof(LcPair1, first)==0 && offsetof(LcPair1, second)==4, "pair construction layout");

using LcScore = std::pair<int,int>;
using LcEntry = std::pair<const int,int>;
static_assert(sizeof(LcScore)==8 && offsetof(LcScore,second)==4 && sizeof(LcEntry)==8 && offsetof(LcEntry,second)==4, "score range");

#include "tree_node.h"


static_assert(sizeof(ImVec2) == 8 && std::is_trivially_copyable<ImVec2>::value, "Rust value assignment");
static_assert(sizeof(MatchScore::Stats) == 20 && std::is_trivially_copyable<MatchScore::Stats>::value, "Rust value assignment");

// Rust constructs and releases these objects in place, including tree nodes
// and the timestamp/text pair in the match feed. Guard against SDK drift.
static_assert(sizeof(MatchScore::State)==1384 && alignof(MatchScore::State)==8);
static_assert(sizeof(MatchScore::Objectives)==720 && sizeof(MatchScore::Life)==32);
static_assert(sizeof(MatchScore::Stats)==20 && sizeof(MatchScore::Zone)==32);
static_assert(sizeof(MatchScore::Blade)==60 && sizeof(MatchScore::Base)==20);
static_assert(offsetof(MatchScore::Life, placed_at)==16 && offsetof(MatchScore::Life, avatar)==0);
static_assert(sizeof(std::_Rb_tree_node<std::map<PlayerID, MatchScore::Life>::value_type>)==72);
static_assert(sizeof(std::_Rb_tree_node<std::map<PlayerID, MatchScore::Stats>::value_type>)==56);
static_assert(sizeof(std::_Rb_tree_node<std::map<int, int>::value_type>)==40);
static_assert(sizeof(std::_Rb_tree_node<std::map<int, std::vector<int>>::value_type>)==64);
static_assert(sizeof(std::_Rb_tree_node<int>)==40 && sizeof(PlayerID)==4);
using MatchFeedLine = std::pair<float, std::string>;
static_assert(sizeof(MatchFeedLine)==40 && offsetof(MatchFeedLine, second)==8);
static_assert(std::is_trivially_destructible<MatchScore::Zone>::value &&
              std::is_trivially_destructible<MatchScore::Blade>::value &&
              std::is_trivially_destructible<MatchScore::Base>::value &&
              std::is_trivially_destructible<MatchScore::Life>::value &&
              std::is_trivially_destructible<MatchScore::Stats>::value &&
              std::is_trivially_destructible<vec3>::value);
