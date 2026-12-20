// ABI storage, native library calls and class dispatch for Online/campaign_difficulty.
// Game logic lives in ../src/online/campaign_difficulty.rs.
#include "support.h"
// Party-size scaling for authored campaign encounters. Apache-2.0.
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

// Deterministic encounter equipment plans. Apache-2.0.

#include <algorithm>
#include <cmath>
#include <cstdint>

namespace CampaignEquipment {
enum Region { Front = 1, Back = 2, Head = 4, LeftForearm = 8, RightForearm = 16,
              LeftShoulder = 32, RightShoulder = 64, LeftThigh = 128, RightThigh = 256 };
constexpr int kAllRegions = 511;
enum Weapon { Unarmed = 0, Dagger = 1, Sword = 3, Spear = 4 };
struct Plan { int armor_regions = 0; Weapon weapon = Unarmed; };
extern "C" uint32_t lich_loadout_Mix(uint32_t value);
extern "C" double lich_loadout_Roll(uint32_t seed, uint32_t stream);
// Cubic onset, followed by a logarithmically slowing approach to saturation.
extern "C" double lich_loadout_Ease(double amount, double delay, double softness);
extern "C" double lich_loadout_Intensity(double effective_pressure, float weighted_allies);
extern "C" double lich_loadout_ArmoredFraction(double intensity);
// Material ranks follow the same frozen encounter intensity as coverage. Use a
// separate deterministic draw per slot so mixed suits are possible.
extern "C" int lich_loadout_ArmorTier(uint32_t seed, unsigned slot, double intensity);
extern "C" double lich_loadout_ArmedFraction(double intensity);
// Attach matrices include inverse bind translation but no character scale.
// Retarget offsets around the reference bone anchor, not around model origin.
extern "C" float lich_loadout_RetargetAnchor(float position, float reference_bind, float reference_com, float reference_scale, float target_bind, float target_com, float target_scale, float target_model_scale);
extern "C" Plan lich_loadout_ForUnit(uint32_t seed, double intensity, bool armor, bool weapons, bool wolf);
extern "C" int lich_loadout_Pieces(int mask);
extern "C" uint32_t lich_loadout_ExtraSeed(uint32_t source, uint32_t hotspot, int goal, int slot);
extern "C" int lich_loadout_ArmedCount(int count, double intensity);
extern "C" Weapon lich_loadout_WaveWeapon(uint32_t base, int slot, int count, double intensity, bool wolf);
}  // namespace CampaignEquipment

// Shared currency for wave composition, authored encounters and AI loadouts. Apache-2.0.

namespace DifficultyDirector {
// Nibbles store purchased ranks in the save. Preserve their order.
enum Option { Endurance, Power, Training, Protection, Armament, ThrowDistance, ThrowSpeed, OptionCount };
extern "C" int lich_director_Rank(int plan, Option option);
// A dagger costs one point. Replacing it with a sword, then a spear,
// costs four more points at each step.
extern "C" int lich_director_RankPrice(Option option, int rank);
extern "C" int lich_director_Cost(int plan);
extern "C" int lich_director_Options(const CampaignDifficulty::Sample& s);
extern "C" int lich_director_Credits(const CampaignDifficulty::Sample& s);
extern "C" int lich_director_Buy(int credits, int options, uint32_t seed);
extern "C" CampaignDifficulty::Factors lich_director_Factors(int plan, float pressure, int ai_rate);
extern "C" CampaignEquipment::Plan lich_director_Equipment(int plan, uint32_t seed, int reserved);
}

// Preserve every caller's C++ signature and stored slot index.
#ifndef LICH_ARMOR_API
#define LICH_ARMOR_API
#include <array>
#include <string>
class Object;
namespace ArmorProtection {
void ApplyMaterial(Object&,int);
enum Material {Wood=1, Chitin=2, Dog=3, Grey=4, Leather=Wood, Reinforced=Chitin, Metal=Dog};
using Coverage=std::array<int,9>;
extern "C" {
bool lich_armor_guard(unsigned);
int lich_material_next(unsigned,int);
int lich_material_restore(unsigned,int,bool);
const char* lich_material_name(int);
int lich_material(const char*,size_t,int);
float lich_armor_rating(const int*);
}
}
#endif

#include <Online/friendly_progression.h>
#include <Online/weapon_categories.h>
#include <Online/weapon_inventory.h>
#include <Online/session_saves.h>
#include <Online/local_profiles.h>
#include <Online/online.h>
#include <Online/online_utility.h>
#include <AI/navmesh.h>
#include <Main/engine.h>
#include <Main/scenegraph.h>
#include <Game/level.h>
#include <Game/EntityDescription.h>
#include <Editors/actors_editor.h>
#include <Editors/map_editor.h>
#include <Internal/config.h>
#include <Internal/modloading.h>
#include <Objects/hotspot.h>
#include <Objects/itemobject.h>
#include <Objects/movementobject.h>
#include <Objects/riggedobject.h>
#include <Objects/envobject.h>
#include <Objects/attachment_pose.h>
#include <Asset/Asset/attachmentasset.h>
#include <Internal/memwrite.h>
#include <Physics/bulletworld.h>
#include <Logging/logdata.h>
#include <JSON/json.h>
#include <Scripting/angelscript/ascontext.h>
#include <Scripting/angelscript/add_on/scriptarray/scriptarray.h>
#include <Math/vec3math.h>
#include <Graphics/camera.h>
#include <algorithm>
#include <cctype>
#include <cstdlib>
#include <array>
#include <set>
#include <sstream>
#include <iomanip>

namespace {
struct Reinforcement {
    ObjectID actor = -1;
    std::vector<ObjectID> equipment;
    uint32_t seed = 0;
    int slot = 0;
};
struct Encounter {
    ObjectID hotspot = -1;
    int goal = 0;
    std::vector<ObjectID> originals;
    std::set<ObjectID> bosses;
    std::vector<Reinforcement> extras;
    std::set<PlayerID> opposing_seats;
    int spawned = 0;  // dead reinforcements are never replaced
    int reinforcement_target = 0;
    bool reinforcements_deferred = false;
    bool reinforcements_recheck = false;
};

struct EncounterBudget {
    int recruits, remaining, originals;
    int Share(int slot) const;
};
static_assert(sizeof(EncounterBudget)==12 && sizeof(CampaignDifficulty::Sample)==24 &&
              sizeof(CampaignDifficulty::Factors)==16 && sizeof(CampaignEquipment::Plan)==8);
extern "C" EncounterBudget lich_encounter_budget(const CampaignDifficulty::Sample&,int,bool,int,uint32_t,int,int);
extern "C" int lich_encounter_share(const EncounterBudget*,int);
}

struct CampaignDifficultyState {
    struct Equipment {
        CampaignEquipment::Plan plan;
        uint32_t seed = 0;
        double intensity = 0;
        std::vector<ObjectID> armor;
        std::vector<ObjectID> weapons;
        int purchases = -1;
        int reserved_regions = -1;
        int applied_regions = 0;
        int weapons_given = 0;
        bool weapon_done = false;
        bool armor_enabled = false, weapons_enabled = false;
    };
    struct Opponent {
        ObjectID avatar = -1;
        int team = 0;
        uint64_t deployment = 0;
        double notice_until = 0;
        ObjectID target = -1;
        bool placement_pending = false;
        vec3 pending_position;
        vec3 pending_facing;
        double queued_at = 0;
    };
    SceneGraph* graph = nullptr;
    std::map<std::pair<ObjectID, int>, Encounter> encounters;
    struct AppliedScale {
        std::array<float, 5> factors;
        uint8_t throw_ranks;
    };
    std::map<ObjectID, AppliedScale> applied;
    std::map<ObjectID, int> director_credits;
    std::map<ObjectID, Equipment> gear;
    ObjectID gear_cursor = -1;
    uint32_t equipment_epoch = 0;
    bool reset = false;
    double next_update = 0;
    std::map<PlayerID, Opponent> opponents;
    std::set<std::pair<ObjectID, int>> engaged;
    uint64_t deployment = 0;
    ObjectID deployment_target = -1;
    std::set<PlayerID> deployment_seats;
    bool combat = false;
    double last_combat = -100000;
    double last_deployment = -100000;
    std::map<ObjectID, double> member_combat;
    std::pair<ObjectID, int> active_encounter = {-1, -1};
};

namespace {
struct ArmorTemplate {
    int region;
    EntityDescription description;
    AttachedEnvObject attachment = {};
    std::string path;
    vec3 scale = vec3(1.0f);
    const char* wearable_slot = nullptr;
    const char* reference_rig = nullptr;
    float reference_scale = 1.0f;
    bool mirror = false;
};
// The rabbit plate has real item attachment poses for arms, shoulders and
// legs. Reuse them on each rig, including the wearable's authored mirror.

// Authored gear can also be an ItemObject connected to a wearable socket,
// outside the rig's list of attached environment meshes.


}

// Waves overlap. Keep each wave fighter's roll on the actor so a newer wave,
// reconnect or change of host cannot silently retune a fight already underway.

struct DifficultyHUDState {
    SceneGraph* graph = nullptr;
    std::string level, payload;
    double next_update = 0;
};

namespace {
struct HUDContext {
    Online* online;
    SceneGraph* graph;
    int humans = 1, bots = 0, ai_rate = 2;
    bool campaign = false, stats = false, ai_enabled = false;
    double pressure = 0, next_pressure = 0;
};
using HUDFactors = std::array<float, 4>;
}

// Ownership of spawned gear lasts for one attempt. Dropping a purchased
// weapon does not trigger another issue during that fight.
struct ProgressionEquipmentState {
    struct Weapon {
        ObjectID item = -1, issuing_avatar = -1;
        std::string path;
    };
    struct Seat {
        ObjectID avatar = -1;
        int issued = 0, recalling = 0;
        bool prepared = false;
        std::vector<Weapon> replaced; // authored gear restored on the next attempt
    };
    std::map<PlayerID, Seat> seats;
    // One physical object per purchase, even when a new seat or socket is assigned.
    std::map<std::pair<PlayerID, std::string>, Weapon> purchases;
    std::set<ObjectID> suppressed_armor;
    double next_check = 0;
    bool arena_armed = false;
};

namespace {

}

namespace { namespace check_ONLINE_ONLINE_SESSION { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, online_session)==2736, "Check ONLINE_ONLINE_SESSION offset"); } }
namespace { namespace check_ONLINE_SESSION_PLAYER_STATES { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, player_states)==448, "Check ONLINE_SESSION_PLAYER_STATES offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const unsigned int, PlayerState>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND offset"); } }
namespace { namespace check_PLAYER_STATE_OBJECT_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, object_id)==56, "Check PLAYER_STATE_OBJECT_ID offset"); } }
namespace { namespace check_PLAYER_STATE_IS_BOT { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, is_bot)==21, "Check PLAYER_STATE_IS_BOT offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CHARACTER_PATH { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, character_path)==856, "Check MOVEMENT_OBJECT_CHARACTER_PATH offset"); } }
namespace { namespace check_PLAYER_STATE_PLAYER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, player_id)==0, "Check PLAYER_STATE_PLAYER_ID offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CONTROLLED { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, controlled)==792, "Check MOVEMENT_OBJECT_CONTROLLED offset"); } }
namespace { namespace check_OBJECT_ENABLED { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, enabled_)==45, "Check OBJECT_ENABLED offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_POSITION { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, position)==1492, "Check MOVEMENT_OBJECT_POSITION offset"); } }
namespace { namespace check_ENCOUNTER_ORIGINALS { using lc_type=Encounter; static_assert(__builtin_offsetof(lc_type, originals)==8, "Check ENCOUNTER_ORIGINALS offset"); } }
namespace { namespace check_ENCOUNTER_BOSSES { using lc_type=Encounter; static_assert(__builtin_offsetof(lc_type, bosses)==32, "Check ENCOUNTER_BOSSES offset"); } }
namespace { namespace check_ENCOUNTER_HOTSPOT { using lc_type=Encounter; static_assert(__builtin_offsetof(lc_type, hotspot)==0, "Check ENCOUNTER_HOTSPOT offset"); } }
namespace { namespace check_ENCOUNTER_GOAL { using lc_type=Encounter; static_assert(__builtin_offsetof(lc_type, goal)==4, "Check ENCOUNTER_GOAL offset"); } }
namespace { namespace check_ENCOUNTER_SPAWNED { using lc_type=Encounter; static_assert(__builtin_offsetof(lc_type, spawned)==152, "Check ENCOUNTER_SPAWNED offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_STATIC_CHAR { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, static_char)==795, "Check MOVEMENT_OBJECT_STATIC_CHAR offset"); } }
namespace { namespace check_REINFORCEMENT_EQUIPMENT { using lc_type=Reinforcement; static_assert(__builtin_offsetof(lc_type, equipment)==8, "Check REINFORCEMENT_EQUIPMENT offset"); } }
namespace { namespace check_REINFORCEMENT_ACTOR { using lc_type=Reinforcement; static_assert(__builtin_offsetof(lc_type, actor)==0, "Check REINFORCEMENT_ACTOR offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_SCENE_GRAPH_BULLET_WORLD { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, bullet_world_)==33400, "Check SCENE_GRAPH_BULLET_WORLD offset"); } }
namespace { namespace check_SCENE_GRAPH_MOVEMENT_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, movement_objects_)==13336, "Check SCENE_GRAPH_MOVEMENT_OBJECTS offset"); } }
namespace { namespace check_NAV_PATH_SUCCESS { using lc_type=NavPath; static_assert(__builtin_offsetof(lc_type, success)==48, "Check NAV_PATH_SUCCESS offset"); } }
namespace { namespace check_OBJECT_OBJ_FILE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, obj_file)==144, "Check OBJECT_OBJ_FILE offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_CHILDREN { using lc_type=EntityDescription; static_assert(__builtin_offsetof(lc_type, children)==0, "Check ENTITY_DESCRIPTION_CHILDREN offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELDS { using lc_type=EntityDescription; static_assert(__builtin_offsetof(lc_type, fields)==24, "Check ENTITY_DESCRIPTION_FIELDS offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_TYPE { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, type)==0, "Check ENTITY_DESCRIPTION_FIELD_TYPE offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_IS_PLAYER { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, is_player)==1488, "Check MOVEMENT_OBJECT_IS_PLAYER offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CONTROLLER_ID { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, controller_id)==1208, "Check MOVEMENT_OBJECT_CONTROLLER_ID offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CAMERA_ID { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, camera_id)==1212, "Check MOVEMENT_OBJECT_CAMERA_ID offset"); } }
namespace { namespace check_OBJECT_CREATED_ON_THE_FLY { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, created_on_the_fly)==225, "Check OBJECT_CREATED_ON_THE_FLY offset"); } }
namespace { namespace check_OBJECT_EXCLUDE_FROM_SAVE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, exclude_from_save)==228, "Check OBJECT_EXCLUDE_FROM_SAVE offset"); } }
namespace { namespace check_OBJECT_EXCLUDE_FROM_UNDO { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, exclude_from_undo)==227, "Check OBJECT_EXCLUDE_FROM_UNDO offset"); } }
namespace { namespace check_SCENE_GRAPH_LEVEL { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, level)==40, "Check SCENE_GRAPH_LEVEL offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const std::string, ScriptParam>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_LOBBY_SLOT_ORDER { using lc_type=LobbySlot; static_assert(__builtin_offsetof(lc_type, order)==4, "Check LOBBY_SLOT_ORDER offset"); } }
namespace { namespace check_ONLINE_CAMPAIGN_DIFFICULTY_STATE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, campaign_difficulty_state)==5800, "Check ONLINE_CAMPAIGN_DIFFICULTY_STATE offset"); } }
namespace { namespace check_CAMPAIGN_DIFFICULTY_STATE_DIRECTOR_CREDITS { using lc_type=CampaignDifficultyState; static_assert(__builtin_offsetof(lc_type, director_credits)==104, "Check CAMPAIGN_DIFFICULTY_STATE_DIRECTOR_CREDITS offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<const int, int>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_ENTITY_DESCRIPTION_FIELD_DATA { using lc_type=EntityDescriptionField; static_assert(__builtin_offsetof(lc_type, data)==8, "Check ENTITY_DESCRIPTION_FIELD_DATA offset"); } }
namespace { namespace check_ARMOR_TEMPLATE_REGION { using lc_type=ArmorTemplate; static_assert(__builtin_offsetof(lc_type, region)==0, "Check ARMOR_TEMPLATE_REGION offset"); } }
namespace { namespace check_ARMOR_TEMPLATE_DESCRIPTION { using lc_type=ArmorTemplate; static_assert(__builtin_offsetof(lc_type, description)==8, "Check ARMOR_TEMPLATE_DESCRIPTION offset"); } }
namespace { namespace check_ARMOR_TEMPLATE_ATTACHMENT { using lc_type=ArmorTemplate; static_assert(__builtin_offsetof(lc_type, attachment)==56, "Check ARMOR_TEMPLATE_ATTACHMENT offset"); } }
namespace { namespace check_ATTACHED_ENV_OBJECT_DIRECT_PTR { using lc_type=AttachedEnvObject; static_assert(__builtin_offsetof(lc_type, direct_ptr)==8, "Check ATTACHED_ENV_OBJECT_DIRECT_PTR offset"); } }
namespace { namespace check_ARMOR_TEMPLATE_PATH { using lc_type=ArmorTemplate; static_assert(__builtin_offsetof(lc_type, path)==368, "Check ARMOR_TEMPLATE_PATH offset"); } }
namespace { namespace check_ARMOR_TEMPLATE_SCALE { using lc_type=ArmorTemplate; static_assert(__builtin_offsetof(lc_type, scale)==400, "Check ARMOR_TEMPLATE_SCALE offset"); } }
namespace { namespace check_VEC3_ENTRIES { using lc_type=vec3; static_assert(__builtin_offsetof(lc_type, entries)==0, "Check VEC3_ENTRIES offset"); } }
namespace { namespace check_ATTACHED_ENV_OBJECT_BONE_CONNECTS { using lc_type=AttachedEnvObject; static_assert(__builtin_offsetof(lc_type, bone_connects)==20, "Check ATTACHED_ENV_OBJECT_BONE_CONNECTS offset"); } }
namespace { namespace check_BONE_CONNECT_BONE_ID { using lc_type=BoneConnect; static_assert(__builtin_offsetof(lc_type, bone_id)==0, "Check BONE_CONNECT_BONE_ID offset"); } }
namespace { namespace check_BONE_CONNECT_NUM_CONNECTIONS { using lc_type=BoneConnect; static_assert(__builtin_offsetof(lc_type, num_connections)==4, "Check BONE_CONNECT_NUM_CONNECTIONS offset"); } }
namespace { namespace check_BONE_CONNECT_REL_MAT { using lc_type=BoneConnect; static_assert(__builtin_offsetof(lc_type, rel_mat)==8, "Check BONE_CONNECT_REL_MAT offset"); } }
namespace { namespace check_ARMOR_TEMPLATE_WEARABLE_SLOT { using lc_type=ArmorTemplate; static_assert(__builtin_offsetof(lc_type, wearable_slot)==416, "Check ARMOR_TEMPLATE_WEARABLE_SLOT offset"); } }
namespace { namespace check_ARMOR_TEMPLATE_MIRROR { using lc_type=ArmorTemplate; static_assert(__builtin_offsetof(lc_type, mirror)==436, "Check ARMOR_TEMPLATE_MIRROR offset"); } }
namespace { namespace check_ATTACHMENT_MIRROR_ALLOWED { using lc_type=Attachment; static_assert(__builtin_offsetof(lc_type, mirror_allowed)==124, "Check ATTACHMENT_MIRROR_ALLOWED offset"); } }
namespace { namespace check_SKELETON_SIMPLE_IK_BONES { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, simple_ik_bones)==272, "Check SKELETON_SIMPLE_IK_BONES offset"); } }
namespace { namespace check_ATTACHMENT_IK_CHAIN_LABEL { using lc_type=Attachment; static_assert(__builtin_offsetof(lc_type, ik_chain_label)==88, "Check ATTACHMENT_IK_CHAIN_LABEL offset"); } }
namespace { namespace check_PAIR_SECOND_4 { using lc_type=std::pair<std::string, SimpleIKBone>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_4 offset"); } }
namespace { namespace check_SIMPLE_IK_BONE_BONE_ID { using lc_type=SimpleIKBone; static_assert(__builtin_offsetof(lc_type, bone_id)==0, "Check SIMPLE_IK_BONE_BONE_ID offset"); } }
namespace { namespace check_ATTACHMENT_IK_CHAIN_BONE { using lc_type=Attachment; static_assert(__builtin_offsetof(lc_type, ik_chain_bone)==120, "Check ATTACHMENT_IK_CHAIN_BONE offset"); } }
namespace { namespace check_SKELETON_PARENTS { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, parents)==88, "Check SKELETON_PARENTS offset"); } }
namespace { namespace check_SKELETON_SKELETON_ASSET_REF { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, skeleton_asset_ref)==344, "Check SKELETON_SKELETON_ASSET_REF offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_SYMMETRY { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, symmetry)==296, "Check SKELETON_FILE_DATA_SYMMETRY offset"); } }
namespace { namespace check_SKELETON_PHYSICS_BONES { using lc_type=Skeleton; static_assert(__builtin_offsetof(lc_type, physics_bones)==112, "Check SKELETON_PHYSICS_BONES offset"); } }
namespace { namespace check_ATTACHMENT_ANIM { using lc_type=Attachment; static_assert(__builtin_offsetof(lc_type, anim)==56, "Check ATTACHMENT_ANIM offset"); } }
namespace { namespace check_PHYSICS_BONE_INITIAL_ROTATION { using lc_type=PhysicsBone; static_assert(__builtin_offsetof(lc_type, initial_rotation)==40, "Check PHYSICS_BONE_INITIAL_ROTATION offset"); } }
namespace { namespace check_PHYSICS_BONE_INITIAL_POSITION { using lc_type=PhysicsBone; static_assert(__builtin_offsetof(lc_type, initial_position)==28, "Check PHYSICS_BONE_INITIAL_POSITION offset"); } }
namespace { namespace check_ARMOR_TEMPLATE_REFERENCE_RIG { using lc_type=ArmorTemplate; static_assert(__builtin_offsetof(lc_type, reference_rig)==424, "Check ARMOR_TEMPLATE_REFERENCE_RIG offset"); } }
namespace { namespace check_ARMOR_TEMPLATE_REFERENCE_SCALE { using lc_type=ArmorTemplate; static_assert(__builtin_offsetof(lc_type, reference_scale)==432, "Check ARMOR_TEMPLATE_REFERENCE_SCALE offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_BONE_MATS { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, bone_mats)==168, "Check SKELETON_FILE_DATA_BONE_MATS offset"); } }
namespace { namespace check_RIGGED_OBJECT_SKELETON { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, skeleton_)==2744, "Check RIGGED_OBJECT_SKELETON offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CHARACTER_SCRIPT_GETTER { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, character_script_getter)==968, "Check MOVEMENT_OBJECT_CHARACTER_SCRIPT_GETTER offset"); } }
namespace { namespace check_ASSET_PATH { using lc_type=Asset; static_assert(__builtin_offsetof(lc_type, path_)==16, "Check ASSET_PATH offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_HOLDING { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, holding)==89, "Check ITEM_OBJECT_SCRIPT_READER_HOLDING offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, attachment_type)==96, "Check ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_TYPE offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_REF { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, attachment_ref)==104, "Check ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_REF offset"); } }
namespace { namespace check_ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_MIRROR { using lc_type=ItemObjectScriptReader; static_assert(__builtin_offsetof(lc_type, attachment_mirror)==120, "Check ITEM_OBJECT_SCRIPT_READER_ATTACHMENT_MIRROR offset"); } }
namespace { namespace check_RIGGED_OBJECT_ATTACHED_ITEMS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, attached_items)==2512, "Check RIGGED_OBJECT_ATTACHED_ITEMS offset"); } }
namespace { namespace check_ATTACHED_ITEMS_ITEMS { using lc_type=AttachedItems; static_assert(__builtin_offsetof(lc_type, items)==0, "Check ATTACHED_ITEMS_ITEMS offset"); } }
namespace { namespace check_ATTACHED_ITEM_ITEM { using lc_type=AttachedItem; static_assert(__builtin_offsetof(lc_type, item)==8, "Check ATTACHED_ITEM_ITEM offset"); } }
namespace { namespace check_RIGGED_OBJECT_CHILDREN { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, children)==6120, "Check RIGGED_OBJECT_CHILDREN offset"); } }
namespace { namespace check_PAIR_SECOND_5 { using lc_type=std::pair<std::_Rb_tree_const_iterator<int>, bool>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_5 offset"); } }
namespace { namespace check_CAMPAIGN_DIFFICULTY_STATE_APPLIED { using lc_type=CampaignDifficultyState; static_assert(__builtin_offsetof(lc_type, applied)==56, "Check CAMPAIGN_DIFFICULTY_STATE_APPLIED offset"); } }
namespace { namespace check_PAIR_SECOND_6 { using lc_type=std::pair<const int, CampaignDifficultyState::AppliedScale>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_6 offset"); } }
namespace { namespace check_APPLIED_SCALE_THROW_RANKS { using lc_type=CampaignDifficultyState::AppliedScale; static_assert(__builtin_offsetof(lc_type, throw_ranks)==20, "Check APPLIED_SCALE_THROW_RANKS offset"); } }
namespace { namespace check_RIGGED_OBJECT_DISPLAY_BONE_TRANSFORMS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, display_bone_transforms)==2472, "Check RIGGED_OBJECT_DISPLAY_BONE_TRANSFORMS offset"); } }
namespace { namespace check_SKELETON_FILE_DATA_SIMPLE_IK_BONES { using lc_type=SkeletonFileData; static_assert(__builtin_offsetof(lc_type, simple_ik_bones)==216, "Check SKELETON_FILE_DATA_SIMPLE_IK_BONES offset"); } }
namespace { namespace check_ATTACHED_ENV_OBJECT_LEGACY_OBJ_ID { using lc_type=AttachedEnvObject; static_assert(__builtin_offsetof(lc_type, legacy_obj_id)==16, "Check ATTACHED_ENV_OBJECT_LEGACY_OBJ_ID offset"); } }
namespace { namespace check_ATTACHED_ENV_OBJECT_BONE_CONNECTION_DIRTY { using lc_type=AttachedEnvObject; static_assert(__builtin_offsetof(lc_type, bone_connection_dirty)==0, "Check ATTACHED_ENV_OBJECT_BONE_CONNECTION_DIRTY offset"); } }
namespace { namespace check_CAMPAIGN_DIFFICULTY_STATE_GEAR { using lc_type=CampaignDifficultyState; static_assert(__builtin_offsetof(lc_type, gear)==152, "Check CAMPAIGN_DIFFICULTY_STATE_GEAR offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const int, CampaignDifficultyState::Equipment>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_PAIR_SECOND_7 { using lc_type=std::pair<const int, CampaignDifficultyState::Equipment>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_7 offset"); } }
namespace { namespace check_EQUIPMENT_ARMOR { using lc_type=CampaignDifficultyState::Equipment; static_assert(__builtin_offsetof(lc_type, armor)==24, "Check EQUIPMENT_ARMOR offset"); } }
namespace { namespace check_SAMPLE_ARMOR { using lc_type=CampaignDifficulty::Sample; static_assert(__builtin_offsetof(lc_type, armor)==18, "Check SAMPLE_ARMOR offset"); } }
namespace { namespace check_SAMPLE_WEAPONS { using lc_type=CampaignDifficulty::Sample; static_assert(__builtin_offsetof(lc_type, weapons)==19, "Check SAMPLE_WEAPONS offset"); } }
namespace { namespace check_CAMPAIGN_DIFFICULTY_STATE_ENCOUNTERS { using lc_type=CampaignDifficultyState; static_assert(__builtin_offsetof(lc_type, encounters)==8, "Check CAMPAIGN_DIFFICULTY_STATE_ENCOUNTERS offset"); } }
namespace { namespace check_PAIR_SECOND_8 { using lc_type=std::pair<const std::pair<int, int>, Encounter>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_8 offset"); } }
namespace { namespace check_ENCOUNTER_EXTRAS { using lc_type=Encounter; static_assert(__builtin_offsetof(lc_type, extras)==80, "Check ENCOUNTER_EXTRAS offset"); } }
namespace { namespace check_EQUIPMENT_ARMOR_ENABLED { using lc_type=CampaignDifficultyState::Equipment; static_assert(__builtin_offsetof(lc_type, armor_enabled)==89, "Check EQUIPMENT_ARMOR_ENABLED offset"); } }
namespace { namespace check_EQUIPMENT_WEAPONS_ENABLED { using lc_type=CampaignDifficultyState::Equipment; static_assert(__builtin_offsetof(lc_type, weapons_enabled)==90, "Check EQUIPMENT_WEAPONS_ENABLED offset"); } }
namespace { namespace check_EQUIPMENT_SEED { using lc_type=CampaignDifficultyState::Equipment; static_assert(__builtin_offsetof(lc_type, seed)==8, "Check EQUIPMENT_SEED offset"); } }
namespace { namespace check_EQUIPMENT_WEAPONS { using lc_type=CampaignDifficultyState::Equipment; static_assert(__builtin_offsetof(lc_type, weapons)==48, "Check EQUIPMENT_WEAPONS offset"); } }
namespace { namespace check_EQUIPMENT_WEAPONS_GIVEN { using lc_type=CampaignDifficultyState::Equipment; static_assert(__builtin_offsetof(lc_type, weapons_given)==84, "Check EQUIPMENT_WEAPONS_GIVEN offset"); } }
namespace { namespace check_EQUIPMENT_WEAPON_DONE { using lc_type=CampaignDifficultyState::Equipment; static_assert(__builtin_offsetof(lc_type, weapon_done)==88, "Check EQUIPMENT_WEAPON_DONE offset"); } }
namespace { namespace check_EQUIPMENT_PURCHASES { using lc_type=CampaignDifficultyState::Equipment; static_assert(__builtin_offsetof(lc_type, purchases)==72, "Check EQUIPMENT_PURCHASES offset"); } }
namespace { namespace check_EQUIPMENT_RESERVED_REGIONS { using lc_type=CampaignDifficultyState::Equipment; static_assert(__builtin_offsetof(lc_type, reserved_regions)==76, "Check EQUIPMENT_RESERVED_REGIONS offset"); } }
namespace { namespace check_EQUIPMENT_PLAN { using lc_type=CampaignDifficultyState::Equipment; static_assert(__builtin_offsetof(lc_type, plan)==0, "Check EQUIPMENT_PLAN offset"); } }
namespace { namespace check_EQUIPMENT_INTENSITY { using lc_type=CampaignDifficultyState::Equipment; static_assert(__builtin_offsetof(lc_type, intensity)==16, "Check EQUIPMENT_INTENSITY offset"); } }
namespace { namespace check_PLAN_ARMOR_REGIONS { using lc_type=CampaignEquipment::Plan; static_assert(__builtin_offsetof(lc_type, armor_regions)==0, "Check PLAN_ARMOR_REGIONS offset"); } }
namespace { namespace check_PLAN_WEAPON { using lc_type=CampaignEquipment::Plan; static_assert(__builtin_offsetof(lc_type, weapon)==4, "Check PLAN_WEAPON offset"); } }
namespace { namespace check_EQUIPMENT_APPLIED_REGIONS { using lc_type=CampaignDifficultyState::Equipment; static_assert(__builtin_offsetof(lc_type, applied_regions)==80, "Check EQUIPMENT_APPLIED_REGIONS offset"); } }
namespace { namespace check_CAMPAIGN_DIFFICULTY_STATE_GEAR_CURSOR { using lc_type=CampaignDifficultyState; static_assert(__builtin_offsetof(lc_type, gear_cursor)==200, "Check CAMPAIGN_DIFFICULTY_STATE_GEAR_CURSOR offset"); } }
namespace { namespace check_SCENE_GRAPH_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, objects_)==13120, "Check SCENE_GRAPH_OBJECTS offset"); } }
namespace { namespace check_CAMPAIGN_DIFFICULTY_STATE_EQUIPMENT_EPOCH { using lc_type=CampaignDifficultyState; static_assert(__builtin_offsetof(lc_type, equipment_epoch)==204, "Check CAMPAIGN_DIFFICULTY_STATE_EQUIPMENT_EPOCH offset"); } }
namespace { namespace check_REINFORCEMENT_SLOT { using lc_type=Reinforcement; static_assert(__builtin_offsetof(lc_type, slot)==36, "Check REINFORCEMENT_SLOT offset"); } }
namespace { namespace check_REINFORCEMENT_SEED { using lc_type=Reinforcement; static_assert(__builtin_offsetof(lc_type, seed)==32, "Check REINFORCEMENT_SEED offset"); } }
namespace { namespace check_ENCOUNTER_REINFORCEMENT_TARGET { using lc_type=Encounter; static_assert(__builtin_offsetof(lc_type, reinforcement_target)==156, "Check ENCOUNTER_REINFORCEMENT_TARGET offset"); } }
namespace { namespace check_ENCOUNTER_REINFORCEMENTS_RECHECK { using lc_type=Encounter; static_assert(__builtin_offsetof(lc_type, reinforcements_recheck)==161, "Check ENCOUNTER_REINFORCEMENTS_RECHECK offset"); } }
namespace { namespace check_CAMPAIGN_DIFFICULTY_STATE_OPPONENTS { using lc_type=CampaignDifficultyState; static_assert(__builtin_offsetof(lc_type, opponents)==224, "Check CAMPAIGN_DIFFICULTY_STATE_OPPONENTS offset"); } }
namespace { namespace check_OPPONENT_AVATAR { using lc_type=CampaignDifficultyState::Opponent; static_assert(__builtin_offsetof(lc_type, avatar)==0, "Check OPPONENT_AVATAR offset"); } }
namespace { namespace check_OPPONENT_TEAM { using lc_type=CampaignDifficultyState::Opponent; static_assert(__builtin_offsetof(lc_type, team)==4, "Check OPPONENT_TEAM offset"); } }
namespace { namespace check_PLAYER_STATE_TEAM { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, team)==12, "Check PLAYER_STATE_TEAM offset"); } }
namespace { namespace check_OPPONENT_DEPLOYMENT { using lc_type=CampaignDifficultyState::Opponent; static_assert(__builtin_offsetof(lc_type, deployment)==8, "Check OPPONENT_DEPLOYMENT offset"); } }
namespace { namespace check_OPPONENT_PLACEMENT_PENDING { using lc_type=CampaignDifficultyState::Opponent; static_assert(__builtin_offsetof(lc_type, placement_pending)==28, "Check OPPONENT_PLACEMENT_PENDING offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NET_BUFFER { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, net_buffer)==1592, "Check MOVEMENT_OBJECT_NET_BUFFER offset"); } }
namespace { namespace check_OPPONENT_PENDING_POSITION { using lc_type=CampaignDifficultyState::Opponent; static_assert(__builtin_offsetof(lc_type, pending_position)==32, "Check OPPONENT_PENDING_POSITION offset"); } }
namespace { namespace check_OPPONENT_NOTICE_UNTIL { using lc_type=CampaignDifficultyState::Opponent; static_assert(__builtin_offsetof(lc_type, notice_until)==16, "Check OPPONENT_NOTICE_UNTIL offset"); } }
namespace { namespace check_OPPONENT_QUEUED_AT { using lc_type=CampaignDifficultyState::Opponent; static_assert(__builtin_offsetof(lc_type, queued_at)==56, "Check OPPONENT_QUEUED_AT offset"); } }
namespace { namespace check_OPPONENT_PENDING_FACING { using lc_type=CampaignDifficultyState::Opponent; static_assert(__builtin_offsetof(lc_type, pending_facing)==44, "Check OPPONENT_PENDING_FACING offset"); } }
namespace { namespace check_OPPONENT_TARGET { using lc_type=CampaignDifficultyState::Opponent; static_assert(__builtin_offsetof(lc_type, target)==24, "Check OPPONENT_TARGET offset"); } }
namespace { namespace check_PAIR_FIRST_2 { using lc_type=std::pair<const unsigned int, CampaignDifficultyState::Opponent>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_2 offset"); } }
namespace { namespace check_CAMPAIGN_DIFFICULTY_STATE_LAST_COMBAT { using lc_type=CampaignDifficultyState; static_assert(__builtin_offsetof(lc_type, last_combat)==392, "Check CAMPAIGN_DIFFICULTY_STATE_LAST_COMBAT offset"); } }
namespace { namespace check_CAMPAIGN_DIFFICULTY_STATE_COMBAT { using lc_type=CampaignDifficultyState; static_assert(__builtin_offsetof(lc_type, combat)==384, "Check CAMPAIGN_DIFFICULTY_STATE_COMBAT offset"); } }
namespace { namespace check_CAMPAIGN_DIFFICULTY_STATE_DEPLOYMENT_TARGET { using lc_type=CampaignDifficultyState; static_assert(__builtin_offsetof(lc_type, deployment_target)==328, "Check CAMPAIGN_DIFFICULTY_STATE_DEPLOYMENT_TARGET offset"); } }
namespace { namespace check_CAMPAIGN_DIFFICULTY_STATE_MEMBER_COMBAT { using lc_type=CampaignDifficultyState; static_assert(__builtin_offsetof(lc_type, member_combat)==408, "Check CAMPAIGN_DIFFICULTY_STATE_MEMBER_COMBAT offset"); } }
namespace { namespace check_PAIR_SECOND_9 { using lc_type=std::pair<const int, double>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_9 offset"); } }
namespace { namespace check_PAIR_FIRST_3 { using lc_type=std::pair<const std::pair<int, int>, Encounter>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_3 offset"); } }
namespace { namespace check_PAIR_FIRST_4 { using lc_type=std::pair<int, int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_4 offset"); } }
namespace { namespace check_PAIR_SECOND_10 { using lc_type=std::pair<int, int>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_10 offset"); } }
namespace { namespace check_CAMPAIGN_DIFFICULTY_STATE_ACTIVE_ENCOUNTER { using lc_type=CampaignDifficultyState; static_assert(__builtin_offsetof(lc_type, active_encounter)==456, "Check CAMPAIGN_DIFFICULTY_STATE_ACTIVE_ENCOUNTER offset"); } }
namespace { namespace check_CAMPAIGN_DIFFICULTY_STATE_ENGAGED { using lc_type=CampaignDifficultyState; static_assert(__builtin_offsetof(lc_type, engaged)==272, "Check CAMPAIGN_DIFFICULTY_STATE_ENGAGED offset"); } }
namespace { namespace check_PAIR_SECOND_11 { using lc_type=std::pair<std::_Rb_tree_const_iterator<std::pair<int, int>>, bool>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_11 offset"); } }
namespace { namespace check_CAMPAIGN_DIFFICULTY_STATE_LAST_DEPLOYMENT { using lc_type=CampaignDifficultyState; static_assert(__builtin_offsetof(lc_type, last_deployment)==400, "Check CAMPAIGN_DIFFICULTY_STATE_LAST_DEPLOYMENT offset"); } }
namespace { namespace check_CAMPAIGN_DIFFICULTY_STATE_DEPLOYMENT { using lc_type=CampaignDifficultyState; static_assert(__builtin_offsetof(lc_type, deployment)==320, "Check CAMPAIGN_DIFFICULTY_STATE_DEPLOYMENT offset"); } }
namespace { namespace check_CAMPAIGN_DIFFICULTY_STATE_DEPLOYMENT_SEATS { using lc_type=CampaignDifficultyState; static_assert(__builtin_offsetof(lc_type, deployment_seats)==336, "Check CAMPAIGN_DIFFICULTY_STATE_DEPLOYMENT_SEATS offset"); } }
namespace { namespace check_ENCOUNTER_OPPOSING_SEATS { using lc_type=Encounter; static_assert(__builtin_offsetof(lc_type, opposing_seats)==104, "Check ENCOUNTER_OPPOSING_SEATS offset"); } }
namespace { namespace check_PAIR_SECOND_12 { using lc_type=std::pair<const unsigned int, CampaignDifficultyState::Opponent>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_12 offset"); } }
namespace { namespace check_ONLINE_OWNER_OVERRIDES { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, owner_overrides)==2440, "Check ONLINE_OWNER_OVERRIDES offset"); } }
namespace { namespace check_PAIR_FIRST_5 { using lc_type=std::pair<const unsigned int, PlayerState>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_5 offset"); } }
namespace { namespace check_PLAYER_STATE_CAMERA_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, camera_id)==68, "Check PLAYER_STATE_CAMERA_ID offset"); } }
namespace { namespace check_SAMPLE_BOTS { using lc_type=CampaignDifficulty::Sample; static_assert(__builtin_offsetof(lc_type, bots)==4, "Check SAMPLE_BOTS offset"); } }
namespace { namespace check_SAMPLE_HUMANS { using lc_type=CampaignDifficulty::Sample; static_assert(__builtin_offsetof(lc_type, humans)==0, "Check SAMPLE_HUMANS offset"); } }
namespace { namespace check_PLAYER_STATE_CONNECTED { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, connected)==20, "Check PLAYER_STATE_CONNECTED offset"); } }
namespace { namespace check_SAMPLE_PRESSURE { using lc_type=CampaignDifficulty::Sample; static_assert(__builtin_offsetof(lc_type, pressure)==8, "Check SAMPLE_PRESSURE offset"); } }
namespace { namespace check_SAMPLE_AI { using lc_type=CampaignDifficulty::Sample; static_assert(__builtin_offsetof(lc_type, ai)==17, "Check SAMPLE_AI offset"); } }
namespace { namespace check_SAMPLE_AI_RATE { using lc_type=CampaignDifficulty::Sample; static_assert(__builtin_offsetof(lc_type, ai_rate)==20, "Check SAMPLE_AI_RATE offset"); } }
namespace { namespace check_SAMPLE_STATS { using lc_type=CampaignDifficulty::Sample; static_assert(__builtin_offsetof(lc_type, stats)==16, "Check SAMPLE_STATS offset"); } }
namespace { namespace check_SAMPLE_BASE { using lc_type=CampaignDifficulty::Sample; static_assert(__builtin_offsetof(lc_type, base)==12, "Check SAMPLE_BASE offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_AS_CONTEXT { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, as_context)==1056, "Check MOVEMENT_OBJECT_AS_CONTEXT offset"); } }
namespace { namespace check_CAMPAIGN_DIFFICULTY_STATE_RESET { using lc_type=CampaignDifficultyState; static_assert(__builtin_offsetof(lc_type, reset)==208, "Check CAMPAIGN_DIFFICULTY_STATE_RESET offset"); } }
namespace { namespace check_ENCOUNTER_REINFORCEMENTS_DEFERRED { using lc_type=Encounter; static_assert(__builtin_offsetof(lc_type, reinforcements_deferred)==160, "Check ENCOUNTER_REINFORCEMENTS_DEFERRED offset"); } }
namespace { namespace check_ENCOUNTER_BUDGET_RECRUITS { using lc_type=EncounterBudget; static_assert(__builtin_offsetof(lc_type, recruits)==0, "Check ENCOUNTER_BUDGET_RECRUITS offset"); } }
namespace { namespace check_LEVEL_AS_CONTEXTS { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, as_contexts_)==24, "Check LEVEL_AS_CONTEXTS offset"); } }
namespace { namespace check_HOOKED_AS_CONTEXT_CTX { using lc_type=Level::HookedASContext; static_assert(__builtin_offsetof(lc_type, ctx)==4224, "Check HOOKED_AS_CONTEXT_CTX offset"); } }
namespace { namespace check_AS_CONTEXT_MODULE { using lc_type=ASContext; static_assert(__builtin_offsetof(lc_type, module)==4488, "Check AS_CONTEXT_MODULE offset"); } }
namespace { namespace check_CAMPAIGN_DIFFICULTY_STATE_GRAPH { using lc_type=CampaignDifficultyState; static_assert(__builtin_offsetof(lc_type, graph)==0, "Check CAMPAIGN_DIFFICULTY_STATE_GRAPH offset"); } }
namespace { namespace check_ENCOUNTER_BUDGET_ORIGINALS { using lc_type=EncounterBudget; static_assert(__builtin_offsetof(lc_type, originals)==8, "Check ENCOUNTER_BUDGET_ORIGINALS offset"); } }
namespace { namespace check_FACTORS_VITALITY { using lc_type=CampaignDifficulty::Factors; static_assert(__builtin_offsetof(lc_type, vitality)==0, "Check FACTORS_VITALITY offset"); } }
namespace { namespace check_FACTORS_DAMAGE { using lc_type=CampaignDifficulty::Factors; static_assert(__builtin_offsetof(lc_type, damage)==4, "Check FACTORS_DAMAGE offset"); } }
namespace { namespace check_ONLINE_HOST_STARTED_LEVEL { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, host_started_level)==2728, "Check ONLINE_HOST_STARTED_LEVEL offset"); } }
namespace { namespace check_ONLINE_LOADING { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, loading)==4036, "Check ONLINE_LOADING offset"); } }
namespace { namespace check_PAIR_FIRST_6 { using lc_type=std::pair<const int, CampaignDifficultyState::AppliedScale>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_6 offset"); } }
namespace { namespace check_CAMPAIGN_DIFFICULTY_STATE_NEXT_UPDATE { using lc_type=CampaignDifficultyState; static_assert(__builtin_offsetof(lc_type, next_update)==216, "Check CAMPAIGN_DIFFICULTY_STATE_NEXT_UPDATE offset"); } }
namespace { namespace check_ONLINE_COOP_CUTSCENE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, coop_cutscene)==6041, "Check ONLINE_COOP_CUTSCENE offset"); } }
namespace { namespace check_SCENE_GRAPH_HOTSPOTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, hotspots_)==13432, "Check SCENE_GRAPH_HOTSPOTS offset"); } }
namespace { namespace check_PAIR_FIRST_7 { using lc_type=std::pair<const std::string, ScriptParam>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_7 offset"); } }
namespace { namespace check_ARRAY_M_ELEMS { using lc_type=std::array<float, 5>; static_assert(__builtin_offsetof(lc_type, _M_elems)==0, "Check ARRAY_M_ELEMS offset"); } }
namespace { namespace check_FACTORS_ARMOR { using lc_type=CampaignDifficulty::Factors; static_assert(__builtin_offsetof(lc_type, armor)==8, "Check FACTORS_ARMOR offset"); } }
namespace { namespace check_FACTORS_AI { using lc_type=CampaignDifficulty::Factors; static_assert(__builtin_offsetof(lc_type, ai)==12, "Check FACTORS_AI offset"); } }
namespace { namespace check_APPLIED_SCALE_FACTORS { using lc_type=CampaignDifficultyState::AppliedScale; static_assert(__builtin_offsetof(lc_type, factors)==0, "Check APPLIED_SCALE_FACTORS offset"); } }
namespace { namespace check_ARRAY_M_ELEMS_2 { using lc_type=std::array<float, 4>; static_assert(__builtin_offsetof(lc_type, _M_elems)==0, "Check ARRAY_M_ELEMS_2 offset"); } }
namespace { namespace check_HUD_CONTEXT_ONLINE { using lc_type=HUDContext; static_assert(__builtin_offsetof(lc_type, online)==0, "Check HUD_CONTEXT_ONLINE offset"); } }
namespace { namespace check_HUD_CONTEXT_HUMANS { using lc_type=HUDContext; static_assert(__builtin_offsetof(lc_type, humans)==16, "Check HUD_CONTEXT_HUMANS offset"); } }
namespace { namespace check_HUD_CONTEXT_BOTS { using lc_type=HUDContext; static_assert(__builtin_offsetof(lc_type, bots)==20, "Check HUD_CONTEXT_BOTS offset"); } }
namespace { namespace check_HUD_CONTEXT_NEXT_PRESSURE { using lc_type=HUDContext; static_assert(__builtin_offsetof(lc_type, next_pressure)==40, "Check HUD_CONTEXT_NEXT_PRESSURE offset"); } }
namespace { namespace check_HUD_CONTEXT_STATS { using lc_type=HUDContext; static_assert(__builtin_offsetof(lc_type, stats)==29, "Check HUD_CONTEXT_STATS offset"); } }
namespace { namespace check_HUD_CONTEXT_AI_ENABLED { using lc_type=HUDContext; static_assert(__builtin_offsetof(lc_type, ai_enabled)==30, "Check HUD_CONTEXT_AI_ENABLED offset"); } }
namespace { namespace check_HUD_CONTEXT_AI_RATE { using lc_type=HUDContext; static_assert(__builtin_offsetof(lc_type, ai_rate)==24, "Check HUD_CONTEXT_AI_RATE offset"); } }
namespace { namespace check_HUD_CONTEXT_GRAPH { using lc_type=HUDContext; static_assert(__builtin_offsetof(lc_type, graph)==8, "Check HUD_CONTEXT_GRAPH offset"); } }
namespace { namespace check_ONLINE_DIFFICULTY_HUD_STATE { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, difficulty_hud_state)==5944, "Check ONLINE_DIFFICULTY_HUD_STATE offset"); } }
namespace { namespace check_DIFFICULTY_HUD_STATE_GRAPH { using lc_type=DifficultyHUDState; static_assert(__builtin_offsetof(lc_type, graph)==0, "Check DIFFICULTY_HUD_STATE_GRAPH offset"); } }
namespace { namespace check_DIFFICULTY_HUD_STATE_LEVEL { using lc_type=DifficultyHUDState; static_assert(__builtin_offsetof(lc_type, level)==8, "Check DIFFICULTY_HUD_STATE_LEVEL offset"); } }
namespace { namespace check_ONLINE_LEVEL_NAME { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, level_name)==2624, "Check ONLINE_LEVEL_NAME offset"); } }
namespace { namespace check_DIFFICULTY_HUD_STATE_NEXT_UPDATE { using lc_type=DifficultyHUDState; static_assert(__builtin_offsetof(lc_type, next_update)==72, "Check DIFFICULTY_HUD_STATE_NEXT_UPDATE offset"); } }
namespace { namespace check_DIFFICULTY_HUD_STATE_PAYLOAD { using lc_type=DifficultyHUDState; static_assert(__builtin_offsetof(lc_type, payload)==40, "Check DIFFICULTY_HUD_STATE_PAYLOAD offset"); } }
namespace { namespace check_MAP_EDITOR_STATE { using lc_type=MapEditor; static_assert(__builtin_offsetof(lc_type, state_)==0, "Check MAP_EDITOR_STATE offset"); } }
namespace { namespace check_HUD_CONTEXT_CAMPAIGN { using lc_type=HUDContext; static_assert(__builtin_offsetof(lc_type, campaign)==28, "Check HUD_CONTEXT_CAMPAIGN offset"); } }
namespace { namespace check_HUD_CONTEXT_PRESSURE { using lc_type=HUDContext; static_assert(__builtin_offsetof(lc_type, pressure)==32, "Check HUD_CONTEXT_PRESSURE offset"); } }
namespace { namespace check_LEVEL_SHOWING_RESULTS { using lc_type=Level; static_assert(__builtin_offsetof(lc_type, showing_results)==48, "Check LEVEL_SHOWING_RESULTS offset"); } }
namespace { namespace check_WEAPON_ITEM { using lc_type=ProgressionEquipmentState::Weapon; static_assert(__builtin_offsetof(lc_type, item)==0, "Check WEAPON_ITEM offset"); } }
namespace { namespace check_WEAPON_PATH { using lc_type=ProgressionEquipmentState::Weapon; static_assert(__builtin_offsetof(lc_type, path)==8, "Check WEAPON_PATH offset"); } }
namespace { namespace check_WEAPON_ISSUING_AVATAR { using lc_type=ProgressionEquipmentState::Weapon; static_assert(__builtin_offsetof(lc_type, issuing_avatar)==4, "Check WEAPON_ISSUING_AVATAR offset"); } }
namespace { namespace check_ATTACHMENT_SLOT_TYPE { using lc_type=AttachmentSlot; static_assert(__builtin_offsetof(lc_type, type)==12, "Check ATTACHMENT_SLOT_TYPE offset"); } }
namespace { namespace check_ATTACHMENT_SLOT_MIRRORED { using lc_type=AttachmentSlot; static_assert(__builtin_offsetof(lc_type, mirrored)==32, "Check ATTACHMENT_SLOT_MIRRORED offset"); } }
namespace { namespace check_SEAT_PREPARED { using lc_type=ProgressionEquipmentState::Seat; static_assert(__builtin_offsetof(lc_type, prepared)==12, "Check SEAT_PREPARED offset"); } }
namespace { namespace check_BUILD_WEAPONS { using lc_type=FriendlyProgression::Build; static_assert(__builtin_offsetof(lc_type, weapons)==80, "Check BUILD_WEAPONS offset"); } }
namespace { namespace check_ASSIGNED_WEAPON_CATEGORY { using lc_type=FriendlyProgression::AssignedWeapon; static_assert(__builtin_offsetof(lc_type, category)==0, "Check ASSIGNED_WEAPON_CATEGORY offset"); } }
namespace { namespace check_CATEGORY_OFFHAND { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, offhand)==101, "Check CATEGORY_OFFHAND offset"); } }
namespace { namespace check_CATEGORY_GRIP_HANDS { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, grip_hands)==104, "Check CATEGORY_GRIP_HANDS offset"); } }
namespace { namespace check_SEAT_REPLACED { using lc_type=ProgressionEquipmentState::Seat; static_assert(__builtin_offsetof(lc_type, replaced)==16, "Check SEAT_REPLACED offset"); } }
namespace { namespace check_WEAPON_INVENTORY_SLOTS { using lc_type=WeaponInventory; static_assert(__builtin_offsetof(lc_type, slots)==0, "Check WEAPON_INVENTORY_SLOTS offset"); } }
namespace { namespace check_CATEGORY_SHOP { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, shop)==100, "Check CATEGORY_SHOP offset"); } }
namespace { namespace check_PROGRESSION_EQUIPMENT_STATE_PURCHASES { using lc_type=ProgressionEquipmentState; static_assert(__builtin_offsetof(lc_type, purchases)==48, "Check PROGRESSION_EQUIPMENT_STATE_PURCHASES offset"); } }
namespace { namespace check_ASSIGNED_WEAPON_PURCHASE { using lc_type=FriendlyProgression::AssignedWeapon; static_assert(__builtin_offsetof(lc_type, purchase)==32, "Check ASSIGNED_WEAPON_PURCHASE offset"); } }
namespace { namespace check_CATEGORY_ID { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, id)==0, "Check CATEGORY_ID offset"); } }
namespace { namespace check_SKIN_PATH { using lc_type=WeaponCategories::Skin; static_assert(__builtin_offsetof(lc_type, path)==96, "Check SKIN_PATH offset"); } }
namespace { namespace check_ONLINE_PROGRESSION_EQUIPMENT { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, progression_equipment)==5928, "Check ONLINE_PROGRESSION_EQUIPMENT offset"); } }
namespace { namespace check_PROGRESSION_EQUIPMENT_STATE_SEATS { using lc_type=ProgressionEquipmentState; static_assert(__builtin_offsetof(lc_type, seats)==0, "Check PROGRESSION_EQUIPMENT_STATE_SEATS offset"); } }
namespace { namespace check_SEAT_ISSUED { using lc_type=ProgressionEquipmentState::Seat; static_assert(__builtin_offsetof(lc_type, issued)==4, "Check SEAT_ISSUED offset"); } }
namespace { namespace check_SEAT_RECALLING { using lc_type=ProgressionEquipmentState::Seat; static_assert(__builtin_offsetof(lc_type, recalling)==8, "Check SEAT_RECALLING offset"); } }
namespace { namespace check_PAIR_SECOND_13 { using lc_type=std::pair<const std::pair<unsigned int, std::string>, ProgressionEquipmentState::Weapon>; static_assert(__builtin_offsetof(lc_type, second)==40, "Check PAIR_SECOND_13 offset"); } }
namespace { namespace check_SEAT_AVATAR { using lc_type=ProgressionEquipmentState::Seat; static_assert(__builtin_offsetof(lc_type, avatar)==0, "Check SEAT_AVATAR offset"); } }
namespace { namespace check_PROGRESSION_EQUIPMENT_STATE_NEXT_CHECK { using lc_type=ProgressionEquipmentState; static_assert(__builtin_offsetof(lc_type, next_check)==144, "Check PROGRESSION_EQUIPMENT_STATE_NEXT_CHECK offset"); } }
namespace { namespace check_PAIR_SECOND_14 { using lc_type=std::pair<const unsigned int, ProgressionEquipmentState::Seat>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_14 offset"); } }
namespace { namespace check_PROGRESSION_EQUIPMENT_STATE_ARENA_ARMED { using lc_type=ProgressionEquipmentState; static_assert(__builtin_offsetof(lc_type, arena_armed)==152, "Check PROGRESSION_EQUIPMENT_STATE_ARENA_ARMED offset"); } }
namespace { namespace check_BUILD_TRAINED { using lc_type=FriendlyProgression::Build; static_assert(__builtin_offsetof(lc_type, trained)==245, "Check BUILD_TRAINED offset"); } }
namespace { namespace check_BUILD_AI { using lc_type=FriendlyProgression::Build; static_assert(__builtin_offsetof(lc_type, ai)==240, "Check BUILD_AI offset"); } }
namespace { namespace check_STAT_RANKS_THROW_DISTANCE { using lc_type=FriendlyProgression::StatRanks; static_assert(__builtin_offsetof(lc_type, throw_distance)==20, "Check STAT_RANKS_THROW_DISTANCE offset"); } }
namespace { namespace check_STAT_RANKS_THROW_SPEED { using lc_type=FriendlyProgression::StatRanks; static_assert(__builtin_offsetof(lc_type, throw_speed)==24, "Check STAT_RANKS_THROW_SPEED offset"); } }
namespace { namespace check_STAT_RANKS_BONE_HEALTH { using lc_type=FriendlyProgression::StatRanks; static_assert(__builtin_offsetof(lc_type, bone_health)==0, "Check STAT_RANKS_BONE_HEALTH offset"); } }
namespace { namespace check_STAT_RANKS_FLESH_HEALTH { using lc_type=FriendlyProgression::StatRanks; static_assert(__builtin_offsetof(lc_type, flesh_health)==4, "Check STAT_RANKS_FLESH_HEALTH offset"); } }
namespace { namespace check_STAT_RANKS_DAMAGE { using lc_type=FriendlyProgression::StatRanks; static_assert(__builtin_offsetof(lc_type, damage)==8, "Check STAT_RANKS_DAMAGE offset"); } }
namespace { namespace check_STAT_RANKS_FALL_RESISTANCE { using lc_type=FriendlyProgression::StatRanks; static_assert(__builtin_offsetof(lc_type, fall_resistance)==16, "Check STAT_RANKS_FALL_RESISTANCE offset"); } }
namespace { namespace check_STAT_RANKS_SPEED { using lc_type=FriendlyProgression::StatRanks; static_assert(__builtin_offsetof(lc_type, speed)==12, "Check STAT_RANKS_SPEED offset"); } }
namespace { namespace check_STAT_RANKS_STEALTH_PASSIVE { using lc_type=FriendlyProgression::StatRanks; static_assert(__builtin_offsetof(lc_type, stealth_passive)==28, "Check STAT_RANKS_STEALTH_PASSIVE offset"); } }
namespace { namespace check_STAT_RANKS_STEALTH_ACTIVE { using lc_type=FriendlyProgression::StatRanks; static_assert(__builtin_offsetof(lc_type, stealth_active)==32, "Check STAT_RANKS_STEALTH_ACTIVE offset"); } }
namespace { namespace check_BUILD_ARMOR { using lc_type=FriendlyProgression::Build; static_assert(__builtin_offsetof(lc_type, armor)==40, "Check BUILD_ARMOR offset"); } }
namespace { namespace check_PROGRESSION_EQUIPMENT_STATE_SUPPRESSED_ARMOR { using lc_type=ProgressionEquipmentState; static_assert(__builtin_offsetof(lc_type, suppressed_armor)==96, "Check PROGRESSION_EQUIPMENT_STATE_SUPPRESSED_ARMOR offset"); } }
static_assert(
    sizeof(NavPath)==56 &&
    __builtin_offsetof(NavPath,waypoints)==0 &&
    std::is_trivially_destructible<decltype(NavPath::waypoints)::value_type>::value &&
    sizeof(decltype(NavPath::waypoints))==24 &&
    alignof(decltype(NavPath::waypoints)::value_type)<=alignof(long double) &&
    __builtin_offsetof(NavPath,flags)==24 &&
    std::is_trivially_destructible<decltype(NavPath::flags)::value_type>::value &&
    sizeof(decltype(NavPath::flags))==24 &&
    alignof(decltype(NavPath::flags)::value_type)<=alignof(long double), "Check NavPath destruction");
static_assert(
    sizeof(Reinforcement)==40 &&
    __builtin_offsetof(Reinforcement,equipment)==8 &&
    std::is_trivially_destructible<decltype(Reinforcement::equipment)::value_type>::value &&
    sizeof(decltype(Reinforcement::equipment))==24 &&
    alignof(decltype(Reinforcement::equipment)::value_type)<=alignof(long double), "Check Reinforcement destruction");
static_assert(sizeof(Reinforcement)==40 && __builtin_offsetof(Reinforcement,actor)==0 && sizeof(decltype(Reinforcement::actor))==4, "Check reinforcement defaults");
static_assert(sizeof(BoneConnect)==72, "Check BoneConnect destruction");
static_assert(sizeof(AttachedEnvObject)==312, "Check AttachedEnvObject destruction");
static_assert(
    sizeof(CampaignDifficultyState::Opponent)==64 &&
    __builtin_offsetof(CampaignDifficultyState::Opponent,avatar)==0 &&
    sizeof(decltype(CampaignDifficultyState::Opponent::avatar))==4 &&
    __builtin_offsetof(CampaignDifficultyState::Opponent,target)==24 &&
    sizeof(decltype(CampaignDifficultyState::Opponent::target))==4, "Check opponent defaults");
static_assert(
    sizeof(CampaignDifficulty::Sample)==24 &&
    __builtin_offsetof(CampaignDifficulty::Sample,base)==12 &&
    sizeof(decltype(CampaignDifficulty::Sample::base))==4 &&
    __builtin_offsetof(CampaignDifficulty::Sample,ai_rate)==20 &&
    sizeof(decltype(CampaignDifficulty::Sample::ai_rate))==4, "Check sample defaults");
static_assert(
    sizeof(CampaignDifficulty::Factors)==16 &&
    __builtin_offsetof(CampaignDifficulty::Factors,vitality)==0 &&
    sizeof(decltype(CampaignDifficulty::Factors::vitality))==4 &&
    __builtin_offsetof(CampaignDifficulty::Factors,damage)==4 &&
    sizeof(decltype(CampaignDifficulty::Factors::damage))==4 &&
    __builtin_offsetof(CampaignDifficulty::Factors,armor)==8 &&
    sizeof(decltype(CampaignDifficulty::Factors::armor))==4, "Check factors defaults");
static_assert(
    sizeof(HUDContext)==48 &&
    __builtin_offsetof(HUDContext,humans)==16 &&
    sizeof(decltype(HUDContext::humans))==4 &&
    __builtin_offsetof(HUDContext,ai_rate)==24 &&
    sizeof(decltype(HUDContext::ai_rate))==4, "Check hud_context defaults");
static_assert(
    sizeof(ProgressionEquipmentState::Weapon)==40 &&
    __builtin_offsetof(ProgressionEquipmentState::Weapon,path)==8 &&
    std::is_same<decltype(ProgressionEquipmentState::Weapon::path),std::string>::value, "Check ProgressionEquipmentState::Weapon destruction");
static_assert(
    sizeof(FriendlyProgression::AssignedWeapon)==40 &&
    __builtin_offsetof(FriendlyProgression::AssignedWeapon,category)==0 &&
    std::is_same<decltype(FriendlyProgression::AssignedWeapon::category),std::string>::value, "Check FriendlyProgression::AssignedWeapon destruction");
static_assert(
    sizeof(FriendlyProgression::Build)==256 &&
    __builtin_offsetof(FriendlyProgression::Build,weapons)==80 &&
    std::is_same<decltype(FriendlyProgression::Build::weapons),std::array<FriendlyProgression::AssignedWeapon,4>>::value, "Check FriendlyProgression::Build destruction");
static_assert(
    sizeof(FriendlyProgression::Build)==256 &&
    sizeof(FriendlyProgression::AssignedWeapon)==40 &&
    __builtin_offsetof(FriendlyProgression::AssignedWeapon,purchase)==32 &&
    __builtin_offsetof(FriendlyProgression::Build,weapons)==80 &&
    sizeof(decltype(FriendlyProgression::Build::weapons))==160 &&
    __builtin_offsetof(FriendlyProgression::Build,owner)==248 &&
    sizeof(decltype(FriendlyProgression::Build::owner))==4, "Check build defaults");

static_assert(sizeof(CampaignDifficultyState)==464 && sizeof(CampaignDifficultyState::AppliedScale)==24);
static_assert(sizeof(Reinforcement)==40 && sizeof(Encounter)==168);
static_assert(sizeof(CampaignDifficultyState::Equipment)==96 && sizeof(CampaignDifficultyState::Opponent)==64);
static_assert(sizeof(ProgressionEquipmentState)==160 && sizeof(ProgressionEquipmentState::Weapon)==40);
static_assert(sizeof(ProgressionEquipmentState::Seat)==40 && sizeof(CampaignEquipment::Plan)==8);
// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<ItemObject *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<MovementObject *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<Object *>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::vector<ArmorTemplate>) == 24, "container ABI");
static_assert(sizeof(std::vector<AttachedEnvObject>) == 24, "container ABI");
static_assert(sizeof(std::vector<EntityDescription>) == 24, "container ABI");
static_assert(sizeof(std::vector<ItemObject *>) == 24, "container ABI");
static_assert(sizeof(std::vector<MovementObject *>) == 24, "container ABI");
static_assert(sizeof(std::vector<Object *>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(EntityDescription) == 48, "Element size for EntityDescription");
static_assert(sizeof(EntityDescriptionField) == 32, "Element size for EntityDescriptionField");
static_assert(sizeof(ItemObject *) == 8, "Element size for ItemObject *");
static_assert(sizeof(MovementObject *) == 8, "Element size for MovementObject *");

#include "tree_node.h"

#include "hash_node.h"
static_assert(sizeof(Online::OwnerOverrideEntry)==32 && alignof(Online::OwnerOverrideEntry)==8,"Session record layout");
static_assert(sizeof(std::unique_ptr<ASContext>)==1*sizeof(void*),"deleter layout");

#include "method.h"
using LichField = lich_method::Field;
LICH_SLOT(world, movement_object_update_script_params, MovementObject, &MovementObject::UpdateScriptParams, LichField::none);

static_assert(sizeof(std::array<ItemObject *, 4>) == 32, "Rust array end");

static_assert(sizeof(CampaignDifficulty::Sample) == 24 && std::is_trivially_copyable<CampaignDifficulty::Sample>::value, "Rust value assignment");
static_assert(sizeof(CampaignDifficultyState::AppliedScale) == 24 && std::is_trivially_copyable<CampaignDifficultyState::AppliedScale>::value, "Rust value assignment");
static_assert(sizeof(CampaignEquipment::Plan) == 8 && std::is_trivially_copyable<CampaignEquipment::Plan>::value, "Rust value assignment");

// Equipment and deployment records are constructed and moved by Rust.
static_assert(sizeof(ArmorTemplate)==440 && sizeof(BoneConnect)==72 &&
              sizeof(AttachedEnvObject)==312 && kMaxBoneConnects==4);
static_assert(sizeof(FriendlyProgression::AssignedWeapon)==40);
using OpponentRow = std::map<PlayerID, CampaignDifficultyState::Opponent>::value_type;
static_assert(offsetof(OpponentRow, second)==8 && sizeof(std::_Rb_tree_node<OpponentRow>)==104);
using PurchaseRow = decltype(ProgressionEquipmentState::purchases)::value_type;
static_assert(offsetof(PurchaseRow, second)==40 && sizeof(std::_Rb_tree_node<PurchaseRow>)==112);

static_assert(sizeof(CampaignDifficultyState)==464 && sizeof(DifficultyHUDState)==80);
static_assert(alignof(CampaignDifficultyState)<=8 && alignof(ProgressionEquipmentState)<=8);
static_assert(sizeof(ProgressionEquipmentState::Seat)==40);
static_assert(sizeof(std::_Rb_tree_node<decltype(CampaignDifficultyState::encounters)::value_type>)==208);
static_assert(sizeof(std::_Rb_tree_node<decltype(CampaignDifficultyState::gear)::value_type>)==136);
static_assert(sizeof(std::_Rb_tree_node<decltype(CampaignDifficultyState::applied)::value_type>)==64);
static_assert(sizeof(std::_Rb_tree_node<decltype(CampaignDifficultyState::member_combat)::value_type>)==48);
static_assert(sizeof(std::_Rb_tree_node<decltype(ProgressionEquipmentState::seats)::value_type>)==80);
static_assert(sizeof(std::_Rb_tree_node<std::pair<int,int>>)==40 && sizeof(std::_Rb_tree_node<PlayerID>)==40);
