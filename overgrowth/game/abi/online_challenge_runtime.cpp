// ABI storage, native library calls and class dispatch for Online/challenge_runtime.
// Game logic lives in ../src/online/challenge_runtime.rs.
#include "support.h"
// Host-owned progression and mode-specific lobby preferences. Apache-2.0.
#include <Online/online.h>
#include <Online/challenge_scaling.h>
// Campaign party scaling. Apache-2.0, like the rest of the engine.

#include <algorithm>
#include <cmath>
#include <cstdint>
#include <limits>

namespace CampaignDifficulty {
// Sampled by the host at a level, checkpoint or Arena match boundary.
struct Sample {
    int humans = 0, bots = 0; // zero humans means the level has not sampled yet
    float pressure = 0, base = -1; // -1 uses the ordinary live base preset
    bool stats = false, ai = false, armor = false, weapons = false;
    int ai_rate = 2;
};

enum Strength { Rat = 0, Rabbit = 1, CatOrDog = 2, BigDog = 3, Wolf = 4 };

constexpr int kRegularExtraCap = 6;
constexpr int kBossExtraCap = 2;
constexpr int kConcurrentExtraCap = 8;
constexpr int kActorCap = 32;
constexpr float kHumanAllyWeight = 1.4f;
constexpr float kBotAllyWeight = 0.35f;

struct Factors {
    float vitality = 1.0f;
    float damage = 1.0f;
    float armor = 1.0f;
    float ai = 0.0f;
};

enum AITweak { NoTweak = 0, AggressionTweak = 1, GroundAggressionTweak = 2, FollowupTweak = 3 };
constexpr uint32_t kUnspecifiedUnit = std::numeric_limits<uint32_t>::max();

// Shared object IDs make this occasional variation identical on every peer.
// No random rolls or party-size changes may turn a unit into a new AI build.
extern "C" AITweak lich_party_TweakForUnit(uint32_t shared_id);

extern "C" float lich_party_HumanAIAmount(int participants);
extern "C" float lich_party_AIAmount(int humans, double pressure, int rate);

extern "C" float lich_party_ExtraPlayers(int participants);

// Fixed twentieths keep mixed-party stat weights exact. The main
// human is the unchanged baseline; each additional human weighs four bots.
extern "C" int lich_party_PartyAllyUnits(int humans, int bots);

extern "C" float lich_party_EffectivePartySize(int humans, int bots);

extern "C" float lich_party_ExtraPlayersForParty(int humans, int bots);

// Preserve authored species, stats and difficulty. These are independent
// multipliers; vitality is effective health, not health bars above 100%.
extern "C" Factors lich_party_ForExtraPlayers(float extra, int ai_humans, bool boss, int strength, bool stats, bool ai_enabled, uint32_t shared_id);

// Legacy callers retain the original unweighted participant model.
extern "C" Factors lich_party_ForPlayers(int participants, bool boss, int strength, bool stats, bool ai_enabled, uint32_t shared_id);

extern "C" Factors lich_party_ForParty(int humans, int bots, bool boss, int strength, bool stats, bool ai_enabled, uint32_t shared_id);

// Counts grow eagerly, then logarithmically. Unlike stat scaling, another
// human contributes two bots here. Round only after the species/boss factor.
extern "C" int lich_party_ExtraEnemiesForParty(int humans, int bots, int original_count, bool boss, int strength);
}  // namespace CampaignDifficulty

#include <Online/friendly_progression.h>
#include <Online/online_utility.h>
#include <Main/engine.h>
#include <Main/scenegraph.h>
#include <Game/level.h>
#include <Editors/map_editor.h>
#include <Objects/movementobject.h>
#include <Objects/hotspot.h>
#include <JSON/json.h>
#include <Internal/config.h>
#include <Internal/modloading.h>
#include <algorithm>
#include <cmath>

struct ChallengeRuntimeState {
    ChallengeScaling::State progress;
    CampaignDifficulty::Sample enemy;
    std::string enemy_level;
    SceneGraph* graph = nullptr;
    std::string level, encounter;
    std::set<ObjectID> foes;
    std::set<CommonObjectID> restored_foes;
    uint64_t wipe_serial = 0, combat_serial = 0;
    unsigned campaign_loop = 0;
    ChallengeScaling::WipeTracker wipe_tracker;
    double last_tick = 0, last_publish = 0;
};
namespace {
}

namespace { namespace check_SETTINGS_FIVE_MINUTE_GAIN { using lc_type=ChallengeScaling::Settings; static_assert(__builtin_offsetof(lc_type, five_minute_gain)==0, "Check SETTINGS_FIVE_MINUTE_GAIN offset"); } }
namespace { namespace check_SETTINGS_COMPLETION_GAIN { using lc_type=ChallengeScaling::Settings; static_assert(__builtin_offsetof(lc_type, completion_gain)==8, "Check SETTINGS_COMPLETION_GAIN offset"); } }
namespace { namespace check_SETTINGS_WIN_GAIN { using lc_type=ChallengeScaling::Settings; static_assert(__builtin_offsetof(lc_type, win_gain)==16, "Check SETTINGS_WIN_GAIN offset"); } }
namespace { namespace check_SETTINGS_WIPE_GAIN { using lc_type=ChallengeScaling::Settings; static_assert(__builtin_offsetof(lc_type, wipe_gain)==24, "Check SETTINGS_WIPE_GAIN offset"); } }
namespace { namespace check_SETTINGS_FORCED_WIN_GAIN { using lc_type=ChallengeScaling::Settings; static_assert(__builtin_offsetof(lc_type, forced_win_gain)==32, "Check SETTINGS_FORCED_WIN_GAIN offset"); } }
namespace { namespace check_SETTINGS_RETRY_RELIEF { using lc_type=ChallengeScaling::Settings; static_assert(__builtin_offsetof(lc_type, retry_relief)==40, "Check SETTINGS_RETRY_RELIEF offset"); } }
namespace { namespace check_SETTINGS_TIME_RATE { using lc_type=ChallengeScaling::Settings; static_assert(__builtin_offsetof(lc_type, time_rate)==48, "Check SETTINGS_TIME_RATE offset"); } }
namespace { namespace check_SETTINGS_ROUND_RATE { using lc_type=ChallengeScaling::Settings; static_assert(__builtin_offsetof(lc_type, round_rate)==52, "Check SETTINGS_ROUND_RATE offset"); } }
namespace { namespace check_SETTINGS_PERFORMANCE_MODE { using lc_type=ChallengeScaling::Settings; static_assert(__builtin_offsetof(lc_type, performance_mode)==56, "Check SETTINGS_PERFORMANCE_MODE offset"); } }
namespace { namespace check_SETTINGS_PERFORMANCE_RATE { using lc_type=ChallengeScaling::Settings; static_assert(__builtin_offsetof(lc_type, performance_rate)==60, "Check SETTINGS_PERFORMANCE_RATE offset"); } }
namespace { namespace check_ONLINE_HOST_STARTED_LEVEL { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, host_started_level)==2728, "Check ONLINE_HOST_STARTED_LEVEL offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level)==40, "Check SCENE_GRAPH_LEVEL offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_MAP_EDITOR_STATE { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, state_)==0, "Check MAP_EDITOR_STATE offset"); } }
namespace { namespace check_ONLINE_MODE_CHALLENGE_STATE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, mode_challenge_state)==5816, "Check ONLINE_MODE_CHALLENGE_STATE offset"); } }
namespace { namespace check_CHALLENGE_RUNTIME_STATE_CAMPAIGN_LOOP { using lc_type=ChallengeRuntimeState; static_assert(__builtin_offsetof(lc_type, campaign_loop)==400, "Check CHALLENGE_RUNTIME_STATE_CAMPAIGN_LOOP offset"); } }
namespace { namespace check_ONLINE_LEVEL_NAME { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, level_name)==2624, "Check ONLINE_LEVEL_NAME offset"); } }
namespace { namespace check_PLAYER_STATE_IS_BOT { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, is_bot)==21, "Check PLAYER_STATE_IS_BOT offset"); } }
namespace { namespace check_PLAYER_STATE_OBJECT_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, object_id)==56, "Check PLAYER_STATE_OBJECT_ID offset"); } }
namespace { namespace check_OBJECT_ENABLED { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, enabled_)==45, "Check OBJECT_ENABLED offset"); } }
namespace { namespace check_CHALLENGE_RUNTIME_STATE_WIPE_TRACKER { using lc_type=ChallengeRuntimeState; static_assert(__builtin_offsetof(lc_type, wipe_tracker)==408, "Check CHALLENGE_RUNTIME_STATE_WIPE_TRACKER offset"); } }
namespace { namespace check_CHALLENGE_RUNTIME_STATE_ENCOUNTER { using lc_type=ChallengeRuntimeState; static_assert(__builtin_offsetof(lc_type, encounter)==256, "Check CHALLENGE_RUNTIME_STATE_ENCOUNTER offset"); } }
namespace { namespace check_CHALLENGE_RUNTIME_STATE_PROGRESS { using lc_type=ChallengeRuntimeState; static_assert(__builtin_offsetof(lc_type, progress)==0, "Check CHALLENGE_RUNTIME_STATE_PROGRESS offset"); } }
namespace { namespace check_CHALLENGE_RUNTIME_STATE_WIPE_SERIAL { using lc_type=ChallengeRuntimeState; static_assert(__builtin_offsetof(lc_type, wipe_serial)==384, "Check CHALLENGE_RUNTIME_STATE_WIPE_SERIAL offset"); } }
namespace { namespace check_CHALLENGE_RUNTIME_STATE_ENEMY_LEVEL { using lc_type=ChallengeRuntimeState; static_assert(__builtin_offsetof(lc_type, enemy_level)==184, "Check CHALLENGE_RUNTIME_STATE_ENEMY_LEVEL offset"); } }
namespace { namespace check_CHALLENGE_RUNTIME_STATE_ENEMY { using lc_type=ChallengeRuntimeState; static_assert(__builtin_offsetof(lc_type, enemy)==160, "Check CHALLENGE_RUNTIME_STATE_ENEMY offset"); } }
namespace { namespace check_SAMPLE_HUMANS { using lc_type=CampaignDifficulty::Sample; static_assert(__builtin_offsetof(lc_type, humans)==0, "Check SAMPLE_HUMANS offset"); } }
namespace { namespace check_SAMPLE_BOTS { using lc_type=CampaignDifficulty::Sample; static_assert(__builtin_offsetof(lc_type, bots)==4, "Check SAMPLE_BOTS offset"); } }
namespace { namespace check_SAMPLE_PRESSURE { using lc_type=CampaignDifficulty::Sample; static_assert(__builtin_offsetof(lc_type, pressure)==8, "Check SAMPLE_PRESSURE offset"); } }
namespace { namespace check_SAMPLE_BASE { using lc_type=CampaignDifficulty::Sample; static_assert(__builtin_offsetof(lc_type, base)==12, "Check SAMPLE_BASE offset"); } }
namespace { namespace check_SAMPLE_STATS { using lc_type=CampaignDifficulty::Sample; static_assert(__builtin_offsetof(lc_type, stats)==16, "Check SAMPLE_STATS offset"); } }
namespace { namespace check_SAMPLE_AI { using lc_type=CampaignDifficulty::Sample; static_assert(__builtin_offsetof(lc_type, ai)==17, "Check SAMPLE_AI offset"); } }
namespace { namespace check_SAMPLE_ARMOR { using lc_type=CampaignDifficulty::Sample; static_assert(__builtin_offsetof(lc_type, armor)==18, "Check SAMPLE_ARMOR offset"); } }
namespace { namespace check_SAMPLE_WEAPONS { using lc_type=CampaignDifficulty::Sample; static_assert(__builtin_offsetof(lc_type, weapons)==19, "Check SAMPLE_WEAPONS offset"); } }
namespace { namespace check_SAMPLE_AI_RATE { using lc_type=CampaignDifficulty::Sample; static_assert(__builtin_offsetof(lc_type, ai_rate)==20, "Check SAMPLE_AI_RATE offset"); } }
namespace { namespace check_ONLINE_ONLINE_SESSION { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, online_session)==2736, "Check ONLINE_ONLINE_SESSION offset"); } }
namespace { namespace check_ONLINE_SESSION_PLAYER_STATES { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, player_states)==448, "Check ONLINE_SESSION_PLAYER_STATES offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const unsigned int, PlayerState>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND offset"); } }
namespace { namespace check_PLAYER_STATE_CONNECTED { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, connected)==20, "Check PLAYER_STATE_CONNECTED offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const unsigned int, PlayerState>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_CHALLENGE_RUNTIME_STATE_GRAPH { using lc_type=ChallengeRuntimeState; static_assert(__builtin_offsetof(lc_type, graph)==216, "Check CHALLENGE_RUNTIME_STATE_GRAPH offset"); } }
namespace { namespace check_CHALLENGE_RUNTIME_STATE_LAST_TICK { using lc_type=ChallengeRuntimeState; static_assert(__builtin_offsetof(lc_type, last_tick)==424, "Check CHALLENGE_RUNTIME_STATE_LAST_TICK offset"); } }
namespace { namespace check_WIPE_TRACKER_ALL_AWAKE_SINCE { using lc_type=ChallengeScaling::WipeTracker; static_assert(__builtin_offsetof(lc_type, all_awake_since)==8, "Check WIPE_TRACKER_ALL_AWAKE_SINCE offset"); } }
namespace { namespace check_CHALLENGE_RUNTIME_STATE_FOES { using lc_type=ChallengeRuntimeState; static_assert(__builtin_offsetof(lc_type, foes)==288, "Check CHALLENGE_RUNTIME_STATE_FOES offset"); } }
namespace { namespace check_CHALLENGE_RUNTIME_STATE_RESTORED_FOES { using lc_type=ChallengeRuntimeState; static_assert(__builtin_offsetof(lc_type, restored_foes)==336, "Check CHALLENGE_RUNTIME_STATE_RESTORED_FOES offset"); } }
namespace { namespace check_SNAPSHOT_PRESSURE { using lc_type=ChallengeScaling::Snapshot; static_assert(__builtin_offsetof(lc_type, pressure)==8, "Check SNAPSHOT_PRESSURE offset"); } }
namespace { namespace check_CHALLENGE_RUNTIME_STATE_LEVEL { using lc_type=ChallengeRuntimeState; static_assert(__builtin_offsetof(lc_type, level)==224, "Check CHALLENGE_RUNTIME_STATE_LEVEL offset"); } }
namespace { namespace check_SNAPSHOT_ENCOUNTERS { using lc_type=ChallengeScaling::Snapshot; static_assert(__builtin_offsetof(lc_type, encounters)==112, "Check SNAPSHOT_ENCOUNTERS offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const std::string, ChallengeScaling::EncounterRecord>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_ENCOUNTER_RECORD_WON { using lc_type=ChallengeScaling::EncounterRecord; static_assert(__builtin_offsetof(lc_type, won)==16, "Check ENCOUNTER_RECORD_WON offset"); } }
namespace { namespace check_WIN_PREVIEW_PRESSURE { using lc_type=ChallengeScaling::WinPreview; static_assert(__builtin_offsetof(lc_type, pressure)==0, "Check WIN_PREVIEW_PRESSURE offset"); } }
namespace { namespace check_WIN_PREVIEW_NEXT_PRESSURE { using lc_type=ChallengeScaling::WinPreview; static_assert(__builtin_offsetof(lc_type, next_pressure)==24, "Check WIN_PREVIEW_NEXT_PRESSURE offset"); } }
namespace { namespace check_WIN_PREVIEW_GENERAL_PRESSURE { using lc_type=ChallengeScaling::WinPreview; static_assert(__builtin_offsetof(lc_type, general_pressure)==8, "Check WIN_PREVIEW_GENERAL_PRESSURE offset"); } }
namespace { namespace check_WIN_PREVIEW_ENCOUNTER_RELIEF { using lc_type=ChallengeScaling::WinPreview; static_assert(__builtin_offsetof(lc_type, encounter_relief)==16, "Check WIN_PREVIEW_ENCOUNTER_RELIEF offset"); } }
namespace { namespace check_SNAPSHOT_ACTIVE_SECONDS { using lc_type=ChallengeScaling::Snapshot; static_assert(__builtin_offsetof(lc_type, active_seconds)==0, "Check SNAPSHOT_ACTIVE_SECONDS offset"); } }
namespace { namespace check_SNAPSHOT_COMPLETIONS { using lc_type=ChallengeScaling::Snapshot; static_assert(__builtin_offsetof(lc_type, completions)==16, "Check SNAPSHOT_COMPLETIONS offset"); } }
namespace { namespace check_SNAPSHOT_WIPES { using lc_type=ChallengeScaling::Snapshot; static_assert(__builtin_offsetof(lc_type, wipes)==64, "Check SNAPSHOT_WIPES offset"); } }
namespace { namespace check_WIN_PREVIEW_ENCOUNTER_WIPES { using lc_type=ChallengeScaling::WinPreview; static_assert(__builtin_offsetof(lc_type, encounter_wipes)==64, "Check WIN_PREVIEW_ENCOUNTER_WIPES offset"); } }
namespace { namespace check_WIN_PREVIEW_PENDING { using lc_type=ChallengeScaling::WinPreview; static_assert(__builtin_offsetof(lc_type, pending)==68, "Check WIN_PREVIEW_PENDING offset"); } }
namespace { namespace check_WIN_PREVIEW_AWARD { using lc_type=ChallengeScaling::WinPreview; static_assert(__builtin_offsetof(lc_type, award)==32, "Check WIN_PREVIEW_AWARD offset"); } }
namespace { namespace check_WIN_PREVIEW_TIME_PER_SECOND { using lc_type=ChallengeScaling::WinPreview; static_assert(__builtin_offsetof(lc_type, time_per_second)==40, "Check WIN_PREVIEW_TIME_PER_SECOND offset"); } }
namespace { namespace check_WIN_PREVIEW_COMPLETION_AWARD { using lc_type=ChallengeScaling::WinPreview; static_assert(__builtin_offsetof(lc_type, completion_award)==48, "Check WIN_PREVIEW_COMPLETION_AWARD offset"); } }
namespace { namespace check_WIN_PREVIEW_WIPE_AWARD { using lc_type=ChallengeScaling::WinPreview; static_assert(__builtin_offsetof(lc_type, wipe_award)==56, "Check WIN_PREVIEW_WIPE_AWARD offset"); } }
namespace { namespace check_ONLINE_LOBBY_MODE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, lobby_mode_)==6824, "Check ONLINE_LOBBY_MODE offset"); } }
namespace { namespace check_ENGINE_PAUSED { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, paused)==47, "Check ENGINE_PAUSED offset"); } }
namespace { namespace check_ENGINE_WAITING_FOR_INPUT { using lc_type=Engine; static_assert(__builtin_offsetof(lc_type, waiting_for_input_)==6648, "Check ENGINE_WAITING_FOR_INPUT offset"); } }
namespace { namespace check_ONLINE_LOADING { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, loading)==4036, "Check ONLINE_LOADING offset"); } }
namespace { namespace check_WIPE_TRACKER_LATCHED { using lc_type=ChallengeScaling::WipeTracker; static_assert(__builtin_offsetof(lc_type, latched)==0, "Check WIPE_TRACKER_LATCHED offset"); } }
namespace { namespace check_SCENE_GRAPH_HOTSPOTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, hotspots_)==13432, "Check SCENE_GRAPH_HOTSPOTS offset"); } }
namespace { namespace check_SCENE_GRAPH_MOVEMENT_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, movement_objects_)==13336, "Check SCENE_GRAPH_MOVEMENT_OBJECTS offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_POSITION { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, position)==1492, "Check MOVEMENT_OBJECT_POSITION offset"); } }
namespace { namespace check_CHALLENGE_RUNTIME_STATE_COMBAT_SERIAL { using lc_type=ChallengeRuntimeState; static_assert(__builtin_offsetof(lc_type, combat_serial)==392, "Check CHALLENGE_RUNTIME_STATE_COMBAT_SERIAL offset"); } }
namespace { namespace check_CHALLENGE_RUNTIME_STATE_LAST_PUBLISH { using lc_type=ChallengeRuntimeState; static_assert(__builtin_offsetof(lc_type, last_publish)==432, "Check CHALLENGE_RUNTIME_STATE_LAST_PUBLISH offset"); } }
namespace { namespace check_PAIR_FIRST_2 { using lc_type=std::pair<const std::string, ChallengeScaling::EncounterRecord>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_2 offset"); } }
namespace { namespace check_ENCOUNTER_RECORD_WIPES { using lc_type=ChallengeScaling::EncounterRecord; static_assert(__builtin_offsetof(lc_type, wipes)==0, "Check ENCOUNTER_RECORD_WIPES offset"); } }
namespace { namespace check_ENCOUNTER_RECORD_RELIEF { using lc_type=ChallengeScaling::EncounterRecord; static_assert(__builtin_offsetof(lc_type, relief)==8, "Check ENCOUNTER_RECORD_RELIEF offset"); } }
namespace { namespace check_ENCOUNTER_RECORD_WIN_AWARD { using lc_type=ChallengeScaling::EncounterRecord; static_assert(__builtin_offsetof(lc_type, win_award)==24, "Check ENCOUNTER_RECORD_WIN_AWARD offset"); } }
static_assert(
    sizeof(ChallengeScaling::Settings)==64 &&
    __builtin_offsetof(ChallengeScaling::Settings,performance_rate)==60 &&
    sizeof(decltype(ChallengeScaling::Settings::performance_rate))==4, "Check settings defaults");
static_assert(
    sizeof(CampaignDifficulty::Sample)==24 &&
    __builtin_offsetof(CampaignDifficulty::Sample,base)==12 &&
    sizeof(decltype(CampaignDifficulty::Sample::base))==4 &&
    __builtin_offsetof(CampaignDifficulty::Sample,ai_rate)==20 &&
    sizeof(decltype(CampaignDifficulty::Sample::ai_rate))==4, "Check sample defaults");
static_assert(
    sizeof(ChallengeScaling::Snapshot)==160 &&
    __builtin_offsetof(ChallengeScaling::Snapshot,completions)==16 &&
    sizeof(decltype(ChallengeScaling::Snapshot::completions))==48 &&
    __builtin_offsetof(ChallengeScaling::Snapshot,wipes)==64 &&
    sizeof(decltype(ChallengeScaling::Snapshot::wipes))==48 &&
    __builtin_offsetof(ChallengeScaling::Snapshot,encounters)==112 &&
    sizeof(decltype(ChallengeScaling::Snapshot::encounters))==48, "Check scaling_snapshot defaults");
static_assert(
    sizeof(ChallengeScaling::State)==160 &&
    __builtin_offsetof(ChallengeScaling::State,snapshot_)==0 &&
    sizeof(decltype(ChallengeScaling::State::snapshot_))==160, "Check scaling_state defaults");

static_assert(sizeof(ChallengeRuntimeState) == 440);
static_assert(sizeof(ChallengeScaling::EncounterRecord) == 32);
static_assert(sizeof(ChallengeScaling::Snapshot) == 160 && sizeof(ChallengeScaling::State) == 160);
static_assert(sizeof(ChallengeScaling::WipeTracker) == 16);
// Native value semantics used by view/vector.rs.

#include "tree_node.h"

static_assert(sizeof(CampaignDifficulty::Sample) == 24 && std::is_trivially_copyable<CampaignDifficulty::Sample>::value, "Rust value assignment");
static_assert(__builtin_offsetof(ChallengeScaling::State, snapshot_)==0, "Borrowed challenge data");

static_assert(sizeof(ChallengeRuntimeState)==440 && alignof(ChallengeRuntimeState)==8);
static_assert(sizeof(ChallengeScaling::State)==160 && sizeof(CampaignDifficulty::Sample)==24);
