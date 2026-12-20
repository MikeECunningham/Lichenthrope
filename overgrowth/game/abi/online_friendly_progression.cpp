// ABI storage, native library calls and class dispatch for Online/friendly_progression.
// Game logic lives in ../src/online/friendly_progression.rs.
#include "support.h"
#include "tree_node.h"

// C++ UniformRandomBitGenerator facade. Keep libstdc++'s original choice
// of distributions and shuffling algorithm. Each engine owns its Rust state.
#include <random>
#include <cstdint>
#include <mutex>

// Friendly progression is owned by the host. Combat peers report outcomes only
// for victims they simulate, and shops transact against the host's wallet.
#include <Online/character_races.h>
static_assert(CharacterRaces::Mouse == 0 && CharacterRaces::Rabbit == 1 &&
              CharacterRaces::Cat == 2 && CharacterRaces::Dog == 3 &&
              CharacterRaces::Wolf == 4 && CharacterRaces::Count == 5,
              "Check saved tier order against online/races.rs");
#include <Online/local_profiles.h>
#include <Online/friendly_progression.h>
#include <Online/weapon_categories.h>
#include <Online/weapon_inventory.h>
#include <Online/session_mods.h>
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

// Borrow the original inline API from all three translation units that use it.
// Arithmetic and ordering live in src/economy.rs.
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
inline bool HasWoodenGuard(unsigned i){return lich_armor_guard(i);}
inline int NextShopMaterial(unsigned i,int m){return lich_material_next(i,m);}
inline int RestoredShopMaterial(unsigned i,int m,bool legacy=true){return lich_material_restore(i,m,legacy);}
inline const char* MaterialName(int m){return lich_material_name(m);}
inline float Rating(const Coverage& row){return lich_armor_rating(row.data());}
inline int MaterialTier(const std::string& name,int fallback=Dog){return lich_material(name.data(),name.size(),fallback);}
}
#endif

#include <algorithm>
#include <cmath>
#include <cstddef>
namespace FriendlyProgression {
struct RankGains {
    double first, minimum;
    double Next(int) const;
    double Total(int) const;
};
struct Wallet {
    static constexpr double kMaxExactXP = 9007199254740991.;
    double held = 0., pooled = 0., commit_amount = 0.;
    unsigned commit_serial = 0;
    void Earn(double, bool);
    void Lose(double, bool);
    void Commit();
};
struct LichInjury {unsigned seat; int quote; double missing, cost;};
static_assert(sizeof(RankGains)==16 && sizeof(Wallet)==32 && offsetof(Wallet,commit_serial)==24 &&
              sizeof(LichInjury)==24 && offsetof(LichInjury,missing)==8);
extern "C" {
double lich_gain_next(RankGains,int);
double lich_gain_total(RankGains,int);
float lich_gain_factor(RankGains,int,bool);
float lich_fall_factor(RankGains,int);
int lich_stat_price(int,double,double,double);
int lich_armor_price(unsigned,int);
int lich_recruit_price(int,double,double);
double lich_reward_chance(int);
double lich_reward_budget(int,double);
double lich_reward_ratio(double,double);
double lich_reward(double,double,double,double,double,double);
void lich_earn(Wallet*,double,bool);
void lich_lose(Wallet*,double,bool);
void lich_commit(Wallet*);
int lich_heal_ceiling(unsigned,double,double);
void lich_heal_all(LichInjury*,size_t,double);
}
constexpr int kMaxRank=50, kMinimumGainRank=20;

}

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

#include <Online/online.h>
#include <Online/online_utility.h>
#include <Asset/Asset/actorfile.h>
#include <Asset/Asset/character.h>
#include <Main/engine.h>
#include <Main/scenegraph.h>
#include <Editors/map_editor.h>
#include <Objects/movementobject.h>
#include <Objects/itemobject.h>
#include <Internal/config.h>
#include <Internal/modloading.h>
#include <algorithm>
#include <cmath>
#include <map>
#include <random>
#include <set>
#include <sstream>
#include <tuple>

namespace FriendlyProgression {

namespace {
using ID = uint32_t;
constexpr ID invalid = UINT32_MAX;

struct RewardHand {
    std::vector<std::string> order;
    int team = 0; // A shared hand follows the winning team even if its roller leaves.
    int choices = 4;
};
struct Account {
    Wallet wallet;
    Build build;
    int race = -1;           // Highest owned index, including the starting body.
    int first_race = -1;     // Starting tier when this unit first upgraded.
    int equipped_race = -1;  // Explicit selection, or -1 to wear the highest.
    int unlocked_races = 0;
    std::set<std::string> weapons;
    bool handicap = false;
    // Checkpoints may arrive while this player is choosing an earlier hand.
    std::map<unsigned, RewardHand> reward_hands;
};
struct Team : StatRanks {
    Wallet wallet;
    ID last_recipient = invalid;
    int recruits = 0;
};
struct Run {
    bool restrict_upgrades = false;
    std::set<std::string> map_upgrades;
    // The cursor is saved with the run. Profile claims stay on the host even
    // when an older match save is loaded again.
    std::string profile_run_id, profile_event;
    unsigned profile_completion = 0;
    std::map<ID, Account> players;
    std::map<int, Team> teams;
    unsigned shop_generation = 0, reward_generation = 0, attempt = 0;
    unsigned purchase_serial = 0;
    std::string purchase_key, purchase_label;
    unsigned completed_rounds = 0;
    std::map<int, int> checkpoints;
    bool open = false, final = false, loop = false, competitive_free_only = false;
    bool round_completed = false, match_completed = false;
    int survival_battery = 0;
    std::set<std::pair<int, int>> survival_clears; // (team, wave), with (0, 0) for the final clear
    double deadline_ms = 0;
    std::set<ID> ready;
    std::map<ID, Json::Value> xp_scales;
    std::map<int, std::string> sold_authored;

    void CompleteRound();
};
static_assert(sizeof(Run)==576, "Check progression_run storage");

// A remote owner may already be down or disconnected by the time its heal
// arrives. Reserve the price or hand until that specific body confirms it.
struct PendingRestore {
    ID buyer;
    int team_wallet, object;
    double cost;
    unsigned hand;
    bool phase, rotate;
};
static_assert(sizeof(lc::TreeLayout<std::map<ID, unsigned>>::Node)==40 && sizeof(lc::TreeLayout<std::map<ID, unsigned>>::Value)==8 && __builtin_offsetof(lc::TreeLayout<std::map<ID, unsigned>>::Value,second)==4, "Rust Tree entry");


struct Spawn {
    MovementObject* actor = nullptr;
    double equipment = 0, sample_until = 0;
    bool engaged = false, defeated = false;
};

// The original actor resource survives rig swaps, including on an older
// save that recorded only the highest purchased tier.
// Nightmare bots keep a personal training wallet even when their team shares XP.

struct Offer {
    std::string id, label, description;
    double cost = 0;
    int rarity = 0;
    ID recipient = invalid;
    int armor_material = 0;
    int full_cost = 0;
    int heal_quote = 0;
    int next_race = -1;
    std::vector<ID> stat_recipients;
    int tier_owned = 0, tier_total = 0;
};
// Count the same fighters that determine the next tier. A zero next tier
// means this fighter has completed the track and already owns every tier.

struct TeamTier;
struct WeaponRecipient;
struct LichMember { ID seat; bool bot; };
extern "C" {
void lich_team_tier(TeamTier*,ID,int);
void lich_team_rotate(LichMember*,size_t,ID);
int lich_team_prefer(const WeaponRecipient*,const WeaponRecipient*,int,bool,bool);
int lich_assignment_fits(int,int,int,bool);
int lich_auto_slot(unsigned,unsigned,int,int,bool);
double lich_floor_share(double,size_t);
}
struct TeamTier {
    int next=0, missing=0, total=0;
    ID recipient=invalid;
    void Add(ID id,int next_tier);
};
static_assert(sizeof(TeamTier)==16&&sizeof(LichMember)==8);
// The tier belongs to the purchase even when the same shop card advances
// to another material, race or level of training.
// An inventory action names the item as well as its socket, so a stale click
// cannot sell a replacement after a throw, pickup, or a second sale.
struct CarriedWeapon {
    ItemObject* item = nullptr;
    const WeaponCategories::Category* catalog = nullptr;
    const WeaponCategories::Skin* skin = nullptr;
    std::string key;
};

struct WeaponRecipient {
    ID id;
    bool present, main, dagger, free_belt;
    int free_hands;

};
static_assert(sizeof(WeaponRecipient)==12&&offsetof(WeaponRecipient,free_hands)==8);
struct FloorSale {
    int count = 0;
    double price = 0;
};

// Find the highest common health level the balance can reach. Quoted prices
// are rounded per fighter, so the same health gain can have a different cost.

}

namespace {
}

}

namespace { namespace check_RUN_COMPLETED_ROUNDS { using lc_type=FriendlyProgression::Run; static_assert(__builtin_offsetof(lc_type, completed_rounds)==304, "Check RUN_COMPLETED_ROUNDS offset"); } }
namespace { namespace check_RUN_COMPETITIVE_FREE_ONLY { using lc_type=FriendlyProgression::Run; static_assert(__builtin_offsetof(lc_type, competitive_free_only)==363, "Check RUN_COMPETITIVE_FREE_ONLY offset"); } }
namespace { namespace check_ONLINE_ONLINE_SESSION { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, online_session)==2736, "Check ONLINE_ONLINE_SESSION offset"); } }
namespace { namespace check_ONLINE_SESSION_PLAYER_STATES { using lc_type=OnlineSession; static_assert(__builtin_offsetof(lc_type, player_states)==448, "Check ONLINE_SESSION_PLAYER_STATES offset"); } }
namespace { namespace check_PAIR_SECOND { using lc_type=std::pair<const unsigned int, PlayerState>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_AS_CONTEXT { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, as_context)==1056, "Check MOVEMENT_OBJECT_AS_CONTEXT offset"); } }
namespace { namespace check_RUN_PLAYERS { using lc_type=FriendlyProgression::Run; static_assert(__builtin_offsetof(lc_type, players)==128, "Check RUN_PLAYERS offset"); } }
namespace { namespace check_PLAYER_STATE_PLAYER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, player_id)==0, "Check PLAYER_STATE_PLAYER_ID offset"); } }
namespace { namespace check_PAIR_SECOND_2 { using lc_type=std::pair<const unsigned int, FriendlyProgression::Account>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_2 offset"); } }
namespace { namespace check_ACCOUNT_RACE { using lc_type=FriendlyProgression::Account; static_assert(__builtin_offsetof(lc_type, race)==288, "Check ACCOUNT_RACE offset"); } }
namespace { namespace check_PLAYER_STATE_IS_BOT { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, is_bot)==21, "Check PLAYER_STATE_IS_BOT offset"); } }
namespace { namespace check_PLAYER_STATE_OBJECT_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, object_id)==56, "Check PLAYER_STATE_OBJECT_ID offset"); } }
static_assert(__builtin_offsetof(FriendlyProgression::Account, unlocked_races) == 300, "Check race bitset offset");
static_assert(__builtin_offsetof(FriendlyProgression::RewardHand, choices) == 28, "Check hand size offset");
namespace { namespace check_ACCOUNT_EQUIPPED_RACE { using lc_type=FriendlyProgression::Account; static_assert(__builtin_offsetof(lc_type, equipped_race)==296, "Check ACCOUNT_EQUIPPED_RACE offset"); } }
namespace { namespace check_OBJECT_OBJ_FILE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, obj_file)==144, "Check OBJECT_OBJ_FILE offset"); } }
namespace { namespace check_ACTOR_FILE_CHARACTER { using lc_type=ActorFile; static_assert(__builtin_offsetof(lc_type, character)==88, "Check ACTOR_FILE_CHARACTER offset"); } }
namespace { namespace check_LOBBY_SLOT_ORDER { using lc_type=LobbySlot; static_assert(__builtin_offsetof(lc_type, order)==4, "Check LOBBY_SLOT_ORDER offset"); } }
namespace { namespace check_PLAYER_STATE_TEAM { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, team)==12, "Check PLAYER_STATE_TEAM offset"); } }
namespace { namespace check_PLAYER_STATE_CONNECTED { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, connected)==20, "Check PLAYER_STATE_CONNECTED offset"); } }
namespace { namespace check_PAIR_FIRST { using lc_type=std::pair<const unsigned int, PlayerState>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST offset"); } }
namespace { namespace check_OBJECT_ENABLED { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, enabled_)==45, "Check OBJECT_ENABLED offset"); } }
namespace { namespace check_RUN_TEAMS { using lc_type=FriendlyProgression::Run; static_assert(__builtin_offsetof(lc_type, teams)==176, "Check RUN_TEAMS offset"); } }
namespace { namespace check_TEAM_WALLET { using lc_type=FriendlyProgression::Team; static_assert(__builtin_offsetof(lc_type, wallet)==40, "Check TEAM_WALLET offset"); } }
namespace { namespace check_ACCOUNT_WALLET { using lc_type=FriendlyProgression::Account; static_assert(__builtin_offsetof(lc_type, wallet)==0, "Check ACCOUNT_WALLET offset"); } }
namespace { namespace check_WALLET_HELD { using lc_type=FriendlyProgression::Wallet; static_assert(__builtin_offsetof(lc_type, held)==0, "Check WALLET_HELD offset"); } }
namespace { namespace check_PAIR_SECOND_3 { using lc_type=std::pair<const unsigned int, FriendlyProgression::PendingRestore>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_3 offset"); } }
namespace { namespace check_PENDING_RESTORE_TEAM_WALLET { using lc_type=FriendlyProgression::PendingRestore; static_assert(__builtin_offsetof(lc_type, team_wallet)==4, "Check PENDING_RESTORE_TEAM_WALLET offset"); } }
namespace { namespace check_PENDING_RESTORE_BUYER { using lc_type=FriendlyProgression::PendingRestore; static_assert(__builtin_offsetof(lc_type, buyer)==0, "Check PENDING_RESTORE_BUYER offset"); } }
namespace { namespace check_PENDING_RESTORE_COST { using lc_type=FriendlyProgression::PendingRestore; static_assert(__builtin_offsetof(lc_type, cost)==16, "Check PENDING_RESTORE_COST offset"); } }
namespace { namespace check_RIGGED_OBJECT_ATTACHED_ITEMS { using lc_type=RiggedObject; static_assert(__builtin_offsetof(lc_type, attached_items)==2512, "Check RIGGED_OBJECT_ATTACHED_ITEMS offset"); } }
namespace { namespace check_ATTACHED_ITEMS_ITEMS { using lc_type=AttachedItems; static_assert(__builtin_offsetof(lc_type, items)==0, "Check ATTACHED_ITEMS_ITEMS offset"); } }
namespace { namespace check_ATTACHED_ITEM_ITEM { using lc_type=AttachedItem; static_assert(__builtin_offsetof(lc_type, item)==8, "Check ATTACHED_ITEM_ITEM offset"); } }
namespace { namespace check_PAIR_SECOND_4 { using lc_type=std::pair<std::_Rb_tree_const_iterator<int>, bool>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_4 offset"); } }
namespace { namespace check_SPAWN_ACTOR { using lc_type=FriendlyProgression::Spawn; static_assert(__builtin_offsetof(lc_type, actor)==0, "Check SPAWN_ACTOR offset"); } }
namespace { namespace check_SPAWN_EQUIPMENT { using lc_type=FriendlyProgression::Spawn; static_assert(__builtin_offsetof(lc_type, equipment)==8, "Check SPAWN_EQUIPMENT offset"); } }
namespace { namespace check_SPAWN_SAMPLE_UNTIL { using lc_type=FriendlyProgression::Spawn; static_assert(__builtin_offsetof(lc_type, sample_until)==16, "Check SPAWN_SAMPLE_UNTIL offset"); } }
namespace { namespace check_SPAWN_ENGAGED { using lc_type=FriendlyProgression::Spawn; static_assert(__builtin_offsetof(lc_type, engaged)==24, "Check SPAWN_ENGAGED offset"); } }
namespace { namespace check_SPAWN_DEFEATED { using lc_type=FriendlyProgression::Spawn; static_assert(__builtin_offsetof(lc_type, defeated)==25, "Check SPAWN_DEFEATED offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CHARACTER_PATH { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, character_path)==856, "Check MOVEMENT_OBJECT_CHARACTER_PATH offset"); } }
namespace { namespace check_SAMPLE_BASE { using lc_type=CampaignDifficulty::Sample; static_assert(__builtin_offsetof(lc_type, base)==12, "Check SAMPLE_BASE offset"); } }
namespace { namespace check_SAMPLE_PRESSURE { using lc_type=CampaignDifficulty::Sample; static_assert(__builtin_offsetof(lc_type, pressure)==8, "Check SAMPLE_PRESSURE offset"); } }
namespace { namespace check_SCENE_GRAPH_MOVEMENT_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, movement_objects_)==13336, "Check SCENE_GRAPH_MOVEMENT_OBJECTS offset"); } }
namespace { namespace check_RUN_XP_SCALES { using lc_type=FriendlyProgression::Run; static_assert(__builtin_offsetof(lc_type, xp_scales)==480, "Check RUN_XP_SCALES offset"); } }
namespace { namespace check_PAIR_FIRST_2 { using lc_type=std::pair<double, Json::Value>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_2 offset"); } }
namespace { namespace check_PAIR_SECOND_5 { using lc_type=std::pair<double, Json::Value>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_5 offset"); } }
namespace { namespace check_PLAYER_STATE_PLAYERNAME { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, playername)==24, "Check PLAYER_STATE_PLAYERNAME offset"); } }
namespace { namespace check_STAT_RANKS_DAMAGE { using lc_type=FriendlyProgression::StatRanks; static_assert(__builtin_offsetof(lc_type, damage)==8, "Check STAT_RANKS_DAMAGE offset"); } }
namespace { namespace check_STAT_RANKS_SPEED { using lc_type=FriendlyProgression::StatRanks; static_assert(__builtin_offsetof(lc_type, speed)==12, "Check STAT_RANKS_SPEED offset"); } }
namespace { namespace check_STAT_RANKS_BONE_HEALTH { using lc_type=FriendlyProgression::StatRanks; static_assert(__builtin_offsetof(lc_type, bone_health)==0, "Check STAT_RANKS_BONE_HEALTH offset"); } }
namespace { namespace check_STAT_RANKS_FLESH_HEALTH { using lc_type=FriendlyProgression::StatRanks; static_assert(__builtin_offsetof(lc_type, flesh_health)==4, "Check STAT_RANKS_FLESH_HEALTH offset"); } }
namespace { namespace check_STAT_RANKS_FALL_RESISTANCE { using lc_type=FriendlyProgression::StatRanks; static_assert(__builtin_offsetof(lc_type, fall_resistance)==16, "Check STAT_RANKS_FALL_RESISTANCE offset"); } }
namespace { namespace check_STAT_RANKS_STEALTH_PASSIVE { using lc_type=FriendlyProgression::StatRanks; static_assert(__builtin_offsetof(lc_type, stealth_passive)==28, "Check STAT_RANKS_STEALTH_PASSIVE offset"); } }
namespace { namespace check_STAT_RANKS_STEALTH_ACTIVE { using lc_type=FriendlyProgression::StatRanks; static_assert(__builtin_offsetof(lc_type, stealth_active)==32, "Check STAT_RANKS_STEALTH_ACTIVE offset"); } }
namespace { namespace check_STAT_RANKS_LUCK { using lc_type=FriendlyProgression::StatRanks; static_assert(__builtin_offsetof(lc_type, luck)==36, "Check STAT_RANKS_LUCK offset"); } }
namespace { namespace check_STAT_RANKS_THROW_DISTANCE { using lc_type=FriendlyProgression::StatRanks; static_assert(__builtin_offsetof(lc_type, throw_distance)==20, "Check STAT_RANKS_THROW_DISTANCE offset"); } }
namespace { namespace check_STAT_RANKS_THROW_SPEED { using lc_type=FriendlyProgression::StatRanks; static_assert(__builtin_offsetof(lc_type, throw_speed)==24, "Check STAT_RANKS_THROW_SPEED offset"); } }
namespace { namespace check_RUN_OPEN { using lc_type=FriendlyProgression::Run; static_assert(__builtin_offsetof(lc_type, open)==360, "Check RUN_OPEN offset"); } }
namespace { namespace check_BUILD_ARMOR { using lc_type=FriendlyProgression::Build; static_assert(__builtin_offsetof(lc_type, armor)==40, "Check BUILD_ARMOR offset"); } }
namespace { namespace check_PAIR_SECOND_6 { using lc_type=std::pair<const int, FriendlyProgression::Team>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_6 offset"); } }
namespace { namespace check_ACCOUNT_BUILD { using lc_type=FriendlyProgression::Account; static_assert(__builtin_offsetof(lc_type, build)==32, "Check ACCOUNT_BUILD offset"); } }
namespace { namespace check_BUILD_AI { using lc_type=FriendlyProgression::Build; static_assert(__builtin_offsetof(lc_type, ai)==240, "Check BUILD_AI offset"); } }
namespace { namespace check_OFFER_ARMOR_MATERIAL { using lc_type=FriendlyProgression::Offer; static_assert(__builtin_offsetof(lc_type, armor_material)==112, "Check OFFER_ARMOR_MATERIAL offset"); } }
namespace { namespace check_OFFER_NEXT_RACE { using lc_type=FriendlyProgression::Offer; static_assert(__builtin_offsetof(lc_type, next_race)==124, "Check OFFER_NEXT_RACE offset"); } }
namespace { namespace check_OFFER_ID { using lc_type=FriendlyProgression::Offer; static_assert(__builtin_offsetof(lc_type, id)==0, "Check OFFER_ID offset"); } }
namespace { namespace check_OFFER_RARITY { using lc_type=FriendlyProgression::Offer; static_assert(__builtin_offsetof(lc_type, rarity)==104, "Check OFFER_RARITY offset"); } }
namespace { namespace check_CATEGORY_PRICE_FAMILY { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, price_family)==64, "Check CATEGORY_PRICE_FAMILY offset"); } }
namespace { namespace check_OBJECT_EXCLUDE_FROM_SAVE { using lc_type=Object; static_assert(__builtin_offsetof(lc_type, exclude_from_save)==228, "Check OBJECT_EXCLUDE_FROM_SAVE offset"); } }
namespace { namespace check_RUN_SOLD_AUTHORED { using lc_type=FriendlyProgression::Run; static_assert(__builtin_offsetof(lc_type, sold_authored)==528, "Check RUN_SOLD_AUTHORED offset"); } }
namespace { namespace check_SKIN_ID { using lc_type=WeaponCategories::Skin; static_assert(__builtin_offsetof(lc_type, id)==0, "Check SKIN_ID offset"); } }
namespace { namespace check_SCENE_GRAPH_MAP_EDITOR { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, map_editor)==32, "Check SCENE_GRAPH_MAP_EDITOR offset"); } }
namespace { namespace check_WEAPON_INVENTORY_SLOTS { using lc_type=WeaponInventory; static_assert(__builtin_offsetof(lc_type, slots)==0, "Check WEAPON_INVENTORY_SLOTS offset"); } }
namespace { namespace check_CARRIED_WEAPON_ITEM { using lc_type=FriendlyProgression::CarriedWeapon; static_assert(__builtin_offsetof(lc_type, item)==0, "Check CARRIED_WEAPON_ITEM offset"); } }
namespace { namespace check_CARRIED_WEAPON_CATALOG { using lc_type=FriendlyProgression::CarriedWeapon; static_assert(__builtin_offsetof(lc_type, catalog)==8, "Check CARRIED_WEAPON_CATALOG offset"); } }
namespace { namespace check_CARRIED_WEAPON_SKIN { using lc_type=FriendlyProgression::CarriedWeapon; static_assert(__builtin_offsetof(lc_type, skin)==16, "Check CARRIED_WEAPON_SKIN offset"); } }
namespace { namespace check_CARRIED_WEAPON_KEY { using lc_type=FriendlyProgression::CarriedWeapon; static_assert(__builtin_offsetof(lc_type, key)==24, "Check CARRIED_WEAPON_KEY offset"); } }
namespace { namespace check_CATEGORY_ID { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, id)==0, "Check CATEGORY_ID offset"); } }
namespace { namespace check_BUILD_WEAPONS { using lc_type=FriendlyProgression::Build; static_assert(__builtin_offsetof(lc_type, weapons)==80, "Check BUILD_WEAPONS offset"); } }
namespace { namespace check_ASSIGNED_WEAPON_CATEGORY { using lc_type=FriendlyProgression::AssignedWeapon; static_assert(__builtin_offsetof(lc_type, category)==0, "Check ASSIGNED_WEAPON_CATEGORY offset"); } }
namespace { namespace check_CATEGORY_OFFHAND { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, offhand)==101, "Check CATEGORY_OFFHAND offset"); } }
namespace { namespace check_CATEGORY_GRIP_HANDS { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, grip_hands)==104, "Check CATEGORY_GRIP_HANDS offset"); } }
namespace { namespace check_CATEGORY_CAN_SHEATHE { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, can_sheathe)==108, "Check CATEGORY_CAN_SHEATHE offset"); } }
namespace { namespace check_ASSIGNED_WEAPON_PURCHASE { using lc_type=FriendlyProgression::AssignedWeapon; static_assert(__builtin_offsetof(lc_type, purchase)==32, "Check ASSIGNED_WEAPON_PURCHASE offset"); } }
namespace { namespace check_ACCOUNT_WEAPONS { using lc_type=FriendlyProgression::Account; static_assert(__builtin_offsetof(lc_type, weapons)==304, "Check ACCOUNT_WEAPONS offset"); } }
namespace { namespace check_PAIR_SECOND_7 { using lc_type=std::pair<const std::string, unsigned int>; static_assert(__builtin_offsetof(lc_type, second)==32, "Check PAIR_SECOND_7 offset"); } }
namespace { namespace check_SCENE_GRAPH_ITEM_OBJECTS { using lc_type=SceneGraph; static_assert(__builtin_offsetof(lc_type, item_objects_)==13408, "Check SCENE_GRAPH_ITEM_OBJECTS offset"); } }
namespace { namespace check_FLOOR_SALE_COUNT { using lc_type=FriendlyProgression::FloorSale; static_assert(__builtin_offsetof(lc_type, count)==0, "Check FLOOR_SALE_COUNT offset"); } }
namespace { namespace check_FLOOR_SALE_PRICE { using lc_type=FriendlyProgression::FloorSale; static_assert(__builtin_offsetof(lc_type, price)==8, "Check FLOOR_SALE_PRICE offset"); } }
namespace { namespace check_LICH_MEMBER_SEAT { using lc_type=FriendlyProgression::LichMember; static_assert(__builtin_offsetof(lc_type, seat)==0, "Check LICH_MEMBER_SEAT offset"); } }
namespace { namespace check_LICH_MEMBER_BOT { using lc_type=FriendlyProgression::LichMember; static_assert(__builtin_offsetof(lc_type, bot)==4, "Check LICH_MEMBER_BOT offset"); } }
namespace { namespace check_TEAM_LAST_RECIPIENT { using lc_type=FriendlyProgression::Team; static_assert(__builtin_offsetof(lc_type, last_recipient)==72, "Check TEAM_LAST_RECIPIENT offset"); } }
namespace { namespace check_RUN_RESTRICT_UPGRADES { using lc_type=FriendlyProgression::Run; static_assert(__builtin_offsetof(lc_type, restrict_upgrades)==0, "Check RUN_RESTRICT_UPGRADES offset"); } }
namespace { namespace check_RUN_MAP_UPGRADES { using lc_type=FriendlyProgression::Run; static_assert(__builtin_offsetof(lc_type, map_upgrades)==8, "Check RUN_MAP_UPGRADES offset"); } }
namespace { namespace check_OFFER_LABEL { using lc_type=FriendlyProgression::Offer; static_assert(__builtin_offsetof(lc_type, label)==32, "Check OFFER_LABEL offset"); } }
namespace { namespace check_OFFER_DESCRIPTION { using lc_type=FriendlyProgression::Offer; static_assert(__builtin_offsetof(lc_type, description)==64, "Check OFFER_DESCRIPTION offset"); } }
namespace { namespace check_OFFER_COST { using lc_type=FriendlyProgression::Offer; static_assert(__builtin_offsetof(lc_type, cost)==96, "Check OFFER_COST offset"); } }
namespace { namespace check_OFFER_RECIPIENT { using lc_type=FriendlyProgression::Offer; static_assert(__builtin_offsetof(lc_type, recipient)==108, "Check OFFER_RECIPIENT offset"); } }
namespace { namespace check_OFFER_FULL_COST { using lc_type=FriendlyProgression::Offer; static_assert(__builtin_offsetof(lc_type, full_cost)==116, "Check OFFER_FULL_COST offset"); } }
namespace { namespace check_OFFER_HEAL_QUOTE { using lc_type=FriendlyProgression::Offer; static_assert(__builtin_offsetof(lc_type, heal_quote)==120, "Check OFFER_HEAL_QUOTE offset"); } }
namespace { namespace check_OFFER_STAT_RECIPIENTS { using lc_type=FriendlyProgression::Offer; static_assert(__builtin_offsetof(lc_type, stat_recipients)==128, "Check OFFER_STAT_RECIPIENTS offset"); } }
namespace { namespace check_OFFER_TIER_OWNED { using lc_type=FriendlyProgression::Offer; static_assert(__builtin_offsetof(lc_type, tier_owned)==152, "Check OFFER_TIER_OWNED offset"); } }
namespace { namespace check_OFFER_TIER_TOTAL { using lc_type=FriendlyProgression::Offer; static_assert(__builtin_offsetof(lc_type, tier_total)==156, "Check OFFER_TIER_TOTAL offset"); } }
namespace { namespace check_TEAM_TIER_NEXT { using lc_type=FriendlyProgression::TeamTier; static_assert(__builtin_offsetof(lc_type, next)==0, "Check TEAM_TIER_NEXT offset"); } }
namespace { namespace check_TEAM_TIER_RECIPIENT { using lc_type=FriendlyProgression::TeamTier; static_assert(__builtin_offsetof(lc_type, recipient)==12, "Check TEAM_TIER_RECIPIENT offset"); } }
namespace { namespace check_TEAM_TIER_TOTAL { using lc_type=FriendlyProgression::TeamTier; static_assert(__builtin_offsetof(lc_type, total)==8, "Check TEAM_TIER_TOTAL offset"); } }
namespace { namespace check_TEAM_TIER_MISSING { using lc_type=FriendlyProgression::TeamTier; static_assert(__builtin_offsetof(lc_type, missing)==4, "Check TEAM_TIER_MISSING offset"); } }
namespace { namespace check_WEAPON_RECIPIENT_ID { using lc_type=FriendlyProgression::WeaponRecipient; static_assert(__builtin_offsetof(lc_type, id)==0, "Check WEAPON_RECIPIENT_ID offset"); } }
namespace { namespace check_WEAPON_RECIPIENT_PRESENT { using lc_type=FriendlyProgression::WeaponRecipient; static_assert(__builtin_offsetof(lc_type, present)==4, "Check WEAPON_RECIPIENT_PRESENT offset"); } }
namespace { namespace check_WEAPON_RECIPIENT_MAIN { using lc_type=FriendlyProgression::WeaponRecipient; static_assert(__builtin_offsetof(lc_type, main)==5, "Check WEAPON_RECIPIENT_MAIN offset"); } }
namespace { namespace check_WEAPON_RECIPIENT_DAGGER { using lc_type=FriendlyProgression::WeaponRecipient; static_assert(__builtin_offsetof(lc_type, dagger)==6, "Check WEAPON_RECIPIENT_DAGGER offset"); } }
namespace { namespace check_WEAPON_RECIPIENT_FREE_BELT { using lc_type=FriendlyProgression::WeaponRecipient; static_assert(__builtin_offsetof(lc_type, free_belt)==7, "Check WEAPON_RECIPIENT_FREE_BELT offset"); } }
namespace { namespace check_WEAPON_RECIPIENT_FREE_HANDS { using lc_type=FriendlyProgression::WeaponRecipient; static_assert(__builtin_offsetof(lc_type, free_hands)==8, "Check WEAPON_RECIPIENT_FREE_HANDS offset"); } }
namespace { namespace check_CATEGORY_SHOP { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, shop)==100, "Check CATEGORY_SHOP offset"); } }
namespace { namespace check_CATEGORY_LABEL { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, label)==32, "Check CATEGORY_LABEL offset"); } }
namespace { namespace check_CATEGORY_RARITY { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, rarity)==96, "Check CATEGORY_RARITY offset"); } }
namespace { namespace check_TEAM_RECRUITS { using lc_type=FriendlyProgression::Team; static_assert(__builtin_offsetof(lc_type, recruits)==76, "Check TEAM_RECRUITS offset"); } }
namespace { namespace check_PAIR_FIRST_3 { using lc_type=std::pair<const unsigned int, FriendlyProgression::Account>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_3 offset"); } }
namespace { namespace check_ACCOUNT_REWARD_HANDS { using lc_type=FriendlyProgression::Account; static_assert(__builtin_offsetof(lc_type, reward_hands)==360, "Check ACCOUNT_REWARD_HANDS offset"); } }
namespace { namespace check_PENDING_RESTORE_HAND { using lc_type=FriendlyProgression::PendingRestore; static_assert(__builtin_offsetof(lc_type, hand)==24, "Check PENDING_RESTORE_HAND offset"); } }
namespace { namespace check_RUN_PURCHASE_SERIAL { using lc_type=FriendlyProgression::Run; static_assert(__builtin_offsetof(lc_type, purchase_serial)==236, "Check RUN_PURCHASE_SERIAL offset"); } }
namespace { namespace check_RUN_PURCHASE_KEY { using lc_type=FriendlyProgression::Run; static_assert(__builtin_offsetof(lc_type, purchase_key)==240, "Check RUN_PURCHASE_KEY offset"); } }
namespace { namespace check_RUN_PURCHASE_LABEL { using lc_type=FriendlyProgression::Run; static_assert(__builtin_offsetof(lc_type, purchase_label)==272, "Check RUN_PURCHASE_LABEL offset"); } }
namespace { namespace check_PENDING_RESTORE_ROTATE { using lc_type=FriendlyProgression::PendingRestore; static_assert(__builtin_offsetof(lc_type, rotate)==29, "Check PENDING_RESTORE_ROTATE offset"); } }
namespace { namespace check_PENDING_RESTORE_OBJECT { using lc_type=FriendlyProgression::PendingRestore; static_assert(__builtin_offsetof(lc_type, object)==8, "Check PENDING_RESTORE_OBJECT offset"); } }
namespace { namespace check_PENDING_RESTORE_PHASE { using lc_type=FriendlyProgression::PendingRestore; static_assert(__builtin_offsetof(lc_type, phase)==28, "Check PENDING_RESTORE_PHASE offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NET_RESTORE_PHASE { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, net_restore_phase)==2056, "Check MOVEMENT_OBJECT_NET_RESTORE_PHASE offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NET_RESTORE_PENDING { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, net_restore_pending)==2058, "Check MOVEMENT_OBJECT_NET_RESTORE_PENDING offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_NET_RESTORE_SUCCEEDED { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, net_restore_succeeded)==2057, "Check MOVEMENT_OBJECT_NET_RESTORE_SUCCEEDED offset"); } }
namespace { namespace check_LICH_INJURY_SEAT { using lc_type=FriendlyProgression::LichInjury; static_assert(__builtin_offsetof(lc_type, seat)==0, "Check LICH_INJURY_SEAT offset"); } }
namespace { namespace check_LICH_INJURY_QUOTE { using lc_type=FriendlyProgression::LichInjury; static_assert(__builtin_offsetof(lc_type, quote)==4, "Check LICH_INJURY_QUOTE offset"); } }
namespace { namespace check_LICH_INJURY_MISSING { using lc_type=FriendlyProgression::LichInjury; static_assert(__builtin_offsetof(lc_type, missing)==8, "Check LICH_INJURY_MISSING offset"); } }
namespace { namespace check_LICH_INJURY_COST { using lc_type=FriendlyProgression::LichInjury; static_assert(__builtin_offsetof(lc_type, cost)==16, "Check LICH_INJURY_COST offset"); } }
namespace { namespace check_PAIR_FIRST_4 { using lc_type=std::pair<const unsigned int, FriendlyProgression::PendingRestore>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_4 offset"); } }
namespace { namespace check_ACCOUNT_FIRST_RACE { using lc_type=FriendlyProgression::Account; static_assert(__builtin_offsetof(lc_type, first_race)==292, "Check ACCOUNT_FIRST_RACE offset"); } }
namespace { namespace check_BUILD_OWNER { using lc_type=FriendlyProgression::Build; static_assert(__builtin_offsetof(lc_type, owner)==248, "Check BUILD_OWNER offset"); } }
namespace { namespace check_BUILD_TRAINED { using lc_type=FriendlyProgression::Build; static_assert(__builtin_offsetof(lc_type, trained)==245, "Check BUILD_TRAINED offset"); } }
namespace { namespace check_BUILD_RECRUITED { using lc_type=FriendlyProgression::Build; static_assert(__builtin_offsetof(lc_type, recruited)==244, "Check BUILD_RECRUITED offset"); } }
namespace { namespace check_RUN_REWARD_GENERATION { using lc_type=FriendlyProgression::Run; static_assert(__builtin_offsetof(lc_type, reward_generation)==228, "Check RUN_REWARD_GENERATION offset"); } }
namespace { namespace check_REWARD_HAND_TEAM { using lc_type=FriendlyProgression::RewardHand; static_assert(__builtin_offsetof(lc_type, team)==24, "Check REWARD_HAND_TEAM offset"); } }
namespace { namespace check_REWARD_HAND_ORDER { using lc_type=FriendlyProgression::RewardHand; static_assert(__builtin_offsetof(lc_type, order)==0, "Check REWARD_HAND_ORDER offset"); } }
namespace { namespace check_PAIR_FIRST_5 { using lc_type=std::pair<const unsigned int, FriendlyProgression::RewardHand>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_5 offset"); } }
namespace { namespace check_PAIR_SECOND_8 { using lc_type=std::pair<const unsigned int, FriendlyProgression::RewardHand>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_8 offset"); } }
namespace { namespace check_RUN_DEADLINE_MS { using lc_type=FriendlyProgression::Run; static_assert(__builtin_offsetof(lc_type, deadline_ms)==424, "Check RUN_DEADLINE_MS offset"); } }
namespace { namespace check_UPGRADE_DEFINITION_ID { using lc_type=FriendlyProgression::UpgradeDefinition; static_assert(__builtin_offsetof(lc_type, id)==0, "Check UPGRADE_DEFINITION_ID offset"); } }
namespace { namespace check_UPGRADE_DEFINITION_LABEL { using lc_type=FriendlyProgression::UpgradeDefinition; static_assert(__builtin_offsetof(lc_type, label)==32, "Check UPGRADE_DEFINITION_LABEL offset"); } }
namespace { namespace check_UPGRADE_DEFINITION_ARTWORK { using lc_type=FriendlyProgression::UpgradeDefinition; static_assert(__builtin_offsetof(lc_type, artwork)==64, "Check UPGRADE_DEFINITION_ARTWORK offset"); } }
namespace { namespace check_UPGRADE_DEFINITION_PREREQUISITE { using lc_type=FriendlyProgression::UpgradeDefinition; static_assert(__builtin_offsetof(lc_type, prerequisite)==96, "Check UPGRADE_DEFINITION_PREREQUISITE offset"); } }
namespace { namespace check_UPGRADE_DEFINITION_RARITY { using lc_type=FriendlyProgression::UpgradeDefinition; static_assert(__builtin_offsetof(lc_type, rarity)==128, "Check UPGRADE_DEFINITION_RARITY offset"); } }
namespace { namespace check_CATEGORY_SKINS { using lc_type=WeaponCategories::Category; static_assert(__builtin_offsetof(lc_type, skins)==112, "Check CATEGORY_SKINS offset"); } }
namespace { namespace check_SKIN_ARTWORK { using lc_type=WeaponCategories::Skin; static_assert(__builtin_offsetof(lc_type, artwork)==64, "Check SKIN_ARTWORK offset"); } }
namespace { namespace check_ACCOUNT_HANDICAP { using lc_type=FriendlyProgression::Account; static_assert(__builtin_offsetof(lc_type, handicap)==352, "Check ACCOUNT_HANDICAP offset"); } }
namespace { namespace check_LOBBY_SLOT_IS_BOT { using lc_type=LobbySlot; static_assert(__builtin_offsetof(lc_type, is_bot)==89, "Check LOBBY_SLOT_IS_BOT offset"); } }
namespace { namespace check_PLAYER_STATE_PEER_ID { using lc_type=PlayerState; static_assert(__builtin_offsetof(lc_type, peer_id)==4, "Check PLAYER_STATE_PEER_ID offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_RIG_CHARACTER_PATH { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, rig_character_path)==2120, "Check MOVEMENT_OBJECT_RIG_CHARACTER_PATH offset"); } }
namespace { namespace check_MOVEMENT_OBJECT_CHARACTER_SCRIPT_GETTER { using lc_type=MovementObject; static_assert(__builtin_offsetof(lc_type, character_script_getter)==968, "Check MOVEMENT_OBJECT_CHARACTER_SCRIPT_GETTER offset"); } }
namespace { namespace check_RUN_FINAL { using lc_type=FriendlyProgression::Run; static_assert(__builtin_offsetof(lc_type, final)==361, "Check RUN_FINAL offset"); } }
namespace { namespace check_RUN_LOOP { using lc_type=FriendlyProgression::Run; static_assert(__builtin_offsetof(lc_type, loop)==362, "Check RUN_LOOP offset"); } }
namespace { namespace check_RUN_READY { using lc_type=FriendlyProgression::Run; static_assert(__builtin_offsetof(lc_type, ready)==432, "Check RUN_READY offset"); } }
namespace { namespace check_RUN_PROFILE_RUN_ID { using lc_type=FriendlyProgression::Run; static_assert(__builtin_offsetof(lc_type, profile_run_id)==56, "Check RUN_PROFILE_RUN_ID offset"); } }
namespace { namespace check_RUN_PROFILE_EVENT { using lc_type=FriendlyProgression::Run; static_assert(__builtin_offsetof(lc_type, profile_event)==88, "Check RUN_PROFILE_EVENT offset"); } }
namespace { namespace check_RUN_ROUND_COMPLETED { using lc_type=FriendlyProgression::Run; static_assert(__builtin_offsetof(lc_type, round_completed)==364, "Check RUN_ROUND_COMPLETED offset"); } }
namespace { namespace check_WALLET_POOLED { using lc_type=FriendlyProgression::Wallet; static_assert(__builtin_offsetof(lc_type, pooled)==8, "Check WALLET_POOLED offset"); } }
namespace { namespace check_RUN_MATCH_COMPLETED { using lc_type=FriendlyProgression::Run; static_assert(__builtin_offsetof(lc_type, match_completed)==365, "Check RUN_MATCH_COMPLETED offset"); } }
namespace { namespace check_RUN_ATTEMPT { using lc_type=FriendlyProgression::Run; static_assert(__builtin_offsetof(lc_type, attempt)==232, "Check RUN_ATTEMPT offset"); } }
namespace { namespace check_RUN_CHECKPOINTS { using lc_type=FriendlyProgression::Run; static_assert(__builtin_offsetof(lc_type, checkpoints)==312, "Check RUN_CHECKPOINTS offset"); } }
namespace { namespace check_RUN_SURVIVAL_CLEARS { using lc_type=FriendlyProgression::Run; static_assert(__builtin_offsetof(lc_type, survival_clears)==376, "Check RUN_SURVIVAL_CLEARS offset"); } }
namespace { namespace check_RUN_SURVIVAL_BATTERY { using lc_type=FriendlyProgression::Run; static_assert(__builtin_offsetof(lc_type, survival_battery)==368, "Check RUN_SURVIVAL_BATTERY offset"); } }
namespace { namespace check_RUN_PROFILE_COMPLETION { using lc_type=FriendlyProgression::Run; static_assert(__builtin_offsetof(lc_type, profile_completion)==120, "Check RUN_PROFILE_COMPLETION offset"); } }
namespace { namespace check_PAIR_SECOND_9 { using lc_type=std::pair<int, int>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_9 offset"); } }
namespace { namespace check_PAIR_FIRST_6 { using lc_type=std::pair<const int, std::vector<const PlayerState *>>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_6 offset"); } }
namespace { namespace check_PAIR_SECOND_10 { using lc_type=std::pair<std::_Rb_tree_const_iterator<std::pair<int, int>>, bool>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_10 offset"); } }
namespace { namespace check_PAIR_SECOND_11 { using lc_type=std::pair<const int, std::vector<const PlayerState *>>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_11 offset"); } }
namespace { namespace check_RUN_SHOP_GENERATION { using lc_type=FriendlyProgression::Run; static_assert(__builtin_offsetof(lc_type, shop_generation)==224, "Check RUN_SHOP_GENERATION offset"); } }
namespace { namespace check_ONLINE_HOST_STARTED_LEVEL { using lc_type=Online; static_assert(__builtin_offsetof(lc_type, host_started_level)==2728, "Check ONLINE_HOST_STARTED_LEVEL offset"); } }
namespace { namespace check_PAIR_FIRST_7 { using lc_type=std::pair<const int, std::string>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_7 offset"); } }
namespace { namespace check_PAIR_SECOND_12 { using lc_type=std::pair<const int, std::string>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_12 offset"); } }
namespace { namespace check_PAIR_FIRST_8 { using lc_type=std::pair<const int, FriendlyProgression::Spawn>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_8 offset"); } }
namespace { namespace check_PAIR_FIRST_9 { using lc_type=std::pair<const std::string, unsigned int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_9 offset"); } }
namespace { namespace check_SKIN_LABEL { using lc_type=WeaponCategories::Skin; static_assert(__builtin_offsetof(lc_type, label)==32, "Check SKIN_LABEL offset"); } }
namespace { namespace check_WALLET_COMMIT_AMOUNT { using lc_type=FriendlyProgression::Wallet; static_assert(__builtin_offsetof(lc_type, commit_amount)==16, "Check WALLET_COMMIT_AMOUNT offset"); } }
namespace { namespace check_WALLET_COMMIT_SERIAL { using lc_type=FriendlyProgression::Wallet; static_assert(__builtin_offsetof(lc_type, commit_serial)==24, "Check WALLET_COMMIT_SERIAL offset"); } }
namespace { namespace check_PAIR_SECOND_13 { using lc_type=std::pair<const unsigned int, Json::Value>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_13 offset"); } }
namespace { namespace check_PAIR_SECOND_14 { using lc_type=std::pair<std::_Rb_tree_const_iterator<std::string>, bool>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_14 offset"); } }
namespace { namespace check_PAIR_FIRST_10 { using lc_type=std::pair<const int, int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_10 offset"); } }
namespace { namespace check_PAIR_SECOND_15 { using lc_type=std::pair<const int, int>; static_assert(__builtin_offsetof(lc_type, second)==4, "Check PAIR_SECOND_15 offset"); } }
namespace { namespace check_PAIR_FIRST_11 { using lc_type=std::pair<int, int>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_11 offset"); } }
namespace { namespace check_PAIR_FIRST_12 { using lc_type=std::pair<const unsigned int, Json::Value>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_12 offset"); } }
namespace { namespace check_PAIR_FIRST_13 { using lc_type=std::pair<const int, FriendlyProgression::Team>; static_assert(__builtin_offsetof(lc_type, first)==0, "Check PAIR_FIRST_13 offset"); } }
namespace { namespace check_PAIR_SECOND_16 { using lc_type=std::pair<std::_Rb_tree_iterator<std::pair<const int, int>>, bool>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_16 offset"); } }
namespace { namespace check_PAIR_SECOND_17 { using lc_type=std::pair<std::_Rb_tree_iterator<std::pair<const unsigned int, FriendlyProgression::RewardHand>>, bool>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_17 offset"); } }
namespace { namespace check_PAIR_SECOND_18 { using lc_type=std::pair<std::_Rb_tree_const_iterator<std::pair<unsigned int, std::string>>, bool>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_18 offset"); } }
namespace { namespace check_PAIR_SECOND_19 { using lc_type=std::pair<std::_Rb_tree_iterator<std::pair<const int, std::string>>, bool>; static_assert(__builtin_offsetof(lc_type, second)==8, "Check PAIR_SECOND_19 offset"); } }
static_assert(
    sizeof(FriendlyProgression::Build)==256 &&
    __builtin_offsetof(FriendlyProgression::Build,weapons)==80 &&
    std::is_same<decltype(FriendlyProgression::Build::weapons),std::array<FriendlyProgression::AssignedWeapon,4>>::value, "Check FriendlyProgression::Build destruction");
static_assert(
    sizeof(FriendlyProgression::CarriedWeapon)==56 &&
    __builtin_offsetof(FriendlyProgression::CarriedWeapon,key)==24 &&
    std::is_same<decltype(FriendlyProgression::CarriedWeapon::key),std::string>::value, "Check FriendlyProgression::CarriedWeapon destruction");
static_assert(
    sizeof(FriendlyProgression::CarriedWeapon)==56 &&
    __builtin_offsetof(FriendlyProgression::CarriedWeapon,key)==24 &&
    sizeof(decltype(FriendlyProgression::CarriedWeapon::key))==32, "Check carried_weapon defaults");
static_assert(
    sizeof(FriendlyProgression::AssignedWeapon)==40 &&
    __builtin_offsetof(FriendlyProgression::AssignedWeapon,category)==0 &&
    std::is_same<decltype(FriendlyProgression::AssignedWeapon::category),std::string>::value, "Check FriendlyProgression::AssignedWeapon destruction");
static_assert(
    sizeof(FriendlyProgression::Offer)==160 &&
    __builtin_offsetof(FriendlyProgression::Offer,id)==0 &&
    std::is_same<decltype(FriendlyProgression::Offer::id),std::string>::value &&
    __builtin_offsetof(FriendlyProgression::Offer,label)==32 &&
    std::is_same<decltype(FriendlyProgression::Offer::label),std::string>::value &&
    __builtin_offsetof(FriendlyProgression::Offer,description)==64 &&
    std::is_same<decltype(FriendlyProgression::Offer::description),std::string>::value &&
    __builtin_offsetof(FriendlyProgression::Offer,stat_recipients)==128 &&
    std::is_trivially_destructible<decltype(FriendlyProgression::Offer::stat_recipients)::value_type>::value &&
    sizeof(decltype(FriendlyProgression::Offer::stat_recipients))==24 &&
    alignof(decltype(FriendlyProgression::Offer::stat_recipients)::value_type)<=alignof(long double), "Check FriendlyProgression::Offer destruction");
static_assert(
    sizeof(FriendlyProgression::TeamTier)==16 &&
    __builtin_offsetof(FriendlyProgression::TeamTier,recipient)==12 &&
    sizeof(decltype(FriendlyProgression::TeamTier::recipient))==4, "Check team_tier defaults");
static_assert(
    sizeof(FriendlyProgression::Offer)==160 &&
    __builtin_offsetof(FriendlyProgression::Offer,id)==0 &&
    sizeof(decltype(FriendlyProgression::Offer::id))==32 &&
    __builtin_offsetof(FriendlyProgression::Offer,label)==32 &&
    sizeof(decltype(FriendlyProgression::Offer::label))==32 &&
    __builtin_offsetof(FriendlyProgression::Offer,description)==64 &&
    sizeof(decltype(FriendlyProgression::Offer::description))==32 &&
    __builtin_offsetof(FriendlyProgression::Offer,recipient)==108 &&
    sizeof(decltype(FriendlyProgression::Offer::recipient))==4 &&
    __builtin_offsetof(FriendlyProgression::Offer,next_race)==124 &&
    sizeof(decltype(FriendlyProgression::Offer::next_race))==4, "Check offer defaults");
static_assert(
    sizeof(FriendlyProgression::UpgradeDefinition)==136 &&
    __builtin_offsetof(FriendlyProgression::UpgradeDefinition,id)==0 &&
    std::is_same<decltype(FriendlyProgression::UpgradeDefinition::id),std::string>::value &&
    __builtin_offsetof(FriendlyProgression::UpgradeDefinition,label)==32 &&
    std::is_same<decltype(FriendlyProgression::UpgradeDefinition::label),std::string>::value &&
    __builtin_offsetof(FriendlyProgression::UpgradeDefinition,artwork)==64 &&
    std::is_same<decltype(FriendlyProgression::UpgradeDefinition::artwork),std::string>::value &&
    __builtin_offsetof(FriendlyProgression::UpgradeDefinition,prerequisite)==96 &&
    std::is_same<decltype(FriendlyProgression::UpgradeDefinition::prerequisite),std::string>::value, "Check FriendlyProgression::UpgradeDefinition destruction");
static_assert(
    sizeof(FriendlyProgression::Build)==256 &&
    sizeof(FriendlyProgression::AssignedWeapon)==40 &&
    __builtin_offsetof(FriendlyProgression::AssignedWeapon,purchase)==32 &&
    __builtin_offsetof(FriendlyProgression::Build,weapons)==80 &&
    sizeof(decltype(FriendlyProgression::Build::weapons))==160 &&
    __builtin_offsetof(FriendlyProgression::Build,owner)==248 &&
    sizeof(decltype(FriendlyProgression::Build::owner))==4, "Check build defaults");
static_assert(
    sizeof(FriendlyProgression::Run)==576 &&
    __builtin_offsetof(FriendlyProgression::Run,map_upgrades)==8 &&
    sizeof(decltype(FriendlyProgression::Run::map_upgrades))==48 &&
    __builtin_offsetof(FriendlyProgression::Run,profile_run_id)==56 &&
    sizeof(decltype(FriendlyProgression::Run::profile_run_id))==32 &&
    __builtin_offsetof(FriendlyProgression::Run,profile_event)==88 &&
    sizeof(decltype(FriendlyProgression::Run::profile_event))==32 &&
    __builtin_offsetof(FriendlyProgression::Run,players)==128 &&
    sizeof(decltype(FriendlyProgression::Run::players))==48 &&
    __builtin_offsetof(FriendlyProgression::Run,teams)==176 &&
    sizeof(decltype(FriendlyProgression::Run::teams))==48 &&
    __builtin_offsetof(FriendlyProgression::Run,purchase_key)==240 &&
    sizeof(decltype(FriendlyProgression::Run::purchase_key))==32 &&
    __builtin_offsetof(FriendlyProgression::Run,purchase_label)==272 &&
    sizeof(decltype(FriendlyProgression::Run::purchase_label))==32 &&
    __builtin_offsetof(FriendlyProgression::Run,checkpoints)==312 &&
    sizeof(decltype(FriendlyProgression::Run::checkpoints))==48 &&
    __builtin_offsetof(FriendlyProgression::Run,survival_clears)==376 &&
    sizeof(decltype(FriendlyProgression::Run::survival_clears))==48 &&
    __builtin_offsetof(FriendlyProgression::Run,ready)==432 &&
    sizeof(decltype(FriendlyProgression::Run::ready))==48 &&
    __builtin_offsetof(FriendlyProgression::Run,xp_scales)==480 &&
    sizeof(decltype(FriendlyProgression::Run::xp_scales))==48 &&
    __builtin_offsetof(FriendlyProgression::Run,sold_authored)==528 &&
    sizeof(decltype(FriendlyProgression::Run::sold_authored))==48, "Check run defaults");
static_assert(
    sizeof(FriendlyProgression::RewardHand)==32 &&
    __builtin_offsetof(FriendlyProgression::RewardHand,order)==0 &&
    std::is_same<decltype(FriendlyProgression::RewardHand::order),std::vector<std::string>>::value, "Check FriendlyProgression::RewardHand destruction");

static_assert(sizeof(FriendlyProgression::Wallet)==32 && sizeof(FriendlyProgression::StatRanks)==40);
static_assert(sizeof(FriendlyProgression::AssignedWeapon)==40 && sizeof(FriendlyProgression::Build)==256);
static_assert(sizeof(FriendlyProgression::RewardHand)==32 && sizeof(FriendlyProgression::Account)==408);
static_assert(sizeof(FriendlyProgression::Team)==80 && sizeof(FriendlyProgression::Run)==576);
static_assert(sizeof(FriendlyProgression::PendingRestore)==32 && sizeof(FriendlyProgression::Spawn)==32);
// Storage managed by view/owners.rs.
#include "vector_layout.h"
static_assert(lc::plain_vector<std::vector<FriendlyProgression::LichInjury>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<FriendlyProgression::LichMember>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<FriendlyProgression::WeaponRecipient>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<const FriendlyProgression::Offer *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<const PlayerState *>>(), "vector element requires destruction or custom allocation");
static_assert(lc::plain_vector<std::vector<unsigned long>>(), "vector element requires destruction or custom allocation");
static_assert(sizeof(std::map<int, std::vector<const PlayerState *>>) == 48, "container ABI");
static_assert(sizeof(std::set<std::pair<unsigned int, std::string>>) == 48, "container ABI");
static_assert(sizeof(std::vector<FriendlyProgression::LichInjury>) == 24, "container ABI");
static_assert(sizeof(std::vector<FriendlyProgression::LichMember>) == 24, "container ABI");
static_assert(sizeof(std::vector<FriendlyProgression::Offer>) == 24, "container ABI");
static_assert(sizeof(std::vector<FriendlyProgression::UpgradeDefinition>) == 24, "container ABI");
static_assert(sizeof(std::vector<FriendlyProgression::WeaponRecipient>) == 24, "container ABI");
static_assert(sizeof(std::vector<const FriendlyProgression::Offer *>) == 24, "container ABI");
static_assert(sizeof(std::vector<const PlayerState *>) == 24, "container ABI");
static_assert(sizeof(std::vector<unsigned int>) == 24, "container ABI");

// Native value semantics used by view/vector.rs.
static_assert(sizeof(const FriendlyProgression::Offer *) == 8, "Element size for const FriendlyProgression::Offer *");
static_assert(sizeof(const PlayerState *) == 8, "Element size for const PlayerState *");
static_assert(sizeof(unsigned int) == 4, "Element size for unsigned int");
static_assert(sizeof(unsigned long) == 8, "Element size for unsigned long");

#include "tree_node.h"
static_assert(sizeof(lc::TreeLayout<std::map<int, std::string>>::Node)==72 && sizeof(lc::TreeLayout<std::map<int, std::string>>::Value)==40 && __builtin_offsetof(lc::TreeLayout<std::map<int, std::string>>::Value,second)==8, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::map<int, std::vector<const PlayerState *>>>::Node)==64 && sizeof(lc::TreeLayout<std::map<int, std::vector<const PlayerState *>>>::Value)==32 && __builtin_offsetof(lc::TreeLayout<std::map<int, std::vector<const PlayerState *>>>::Value,second)==8, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::map<unsigned int, unsigned int>>::Node)==40 && sizeof(lc::TreeLayout<std::map<unsigned int, unsigned int>>::Value)==8 && __builtin_offsetof(lc::TreeLayout<std::map<unsigned int, unsigned int>>::Value,second)==4, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::map<std::string, unsigned int>>::Node)==72 && sizeof(lc::TreeLayout<std::map<std::string, unsigned int>>::Value)==40 && __builtin_offsetof(lc::TreeLayout<std::map<std::string, unsigned int>>::Value,second)==32, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::map<int, int>>::Node)==40 && sizeof(lc::TreeLayout<std::map<int, int>>::Value)==8 && __builtin_offsetof(lc::TreeLayout<std::map<int, int>>::Value,second)==4, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::set<std::pair<unsigned int, std::string>>>::Node)==72 && sizeof(lc::TreeLayout<std::set<std::pair<unsigned int, std::string>>>::Value)==40, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::set<std::pair<int, int>>>::Node)==40 && sizeof(lc::TreeLayout<std::set<std::pair<int, int>>>::Value)==8, "Rust Tree node");
static_assert(sizeof(lc::TreeLayout<std::set<int>>::Node)==40 && sizeof(lc::TreeLayout<std::set<int>>::Value)==4, "Rust Tree node");
static_assert(sizeof(std::initializer_list<std::string>)==2*sizeof(void*),"braced range layout");
static_assert(sizeof(std::string)==32,"braced range stride");
static_assert(sizeof(std::unique_ptr<ASContext>)==1*sizeof(void*),"deleter layout");

static_assert(sizeof(std::array<FriendlyProgression::AssignedWeapon, 4>) == 160, "Rust array end");
static_assert(sizeof(std::array<ItemObject *, 4>) == 32, "Rust array end");

static_assert(sizeof(FriendlyProgression::FloorSale) == 16, "Rust construction layout");

static_assert(sizeof(FriendlyProgression::AssignedWeapon)==40, "Assignment for FriendlyProgression::AssignedWeapon");

static_assert(sizeof(FriendlyProgression::Team)==80 && offsetof(FriendlyProgression::Team,last_recipient)==72);
static_assert(sizeof(FriendlyProgression::Offer)==160 && sizeof(FriendlyProgression::UpgradeDefinition)==136 && sizeof(Json::Value)==24);
