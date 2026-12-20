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
inline AITweak TweakForUnit(uint32_t shared_id) { return lich_party_TweakForUnit(shared_id); }

extern "C" float lich_party_HumanAIAmount(int participants);
inline float HumanAIAmount(int participants) { return lich_party_HumanAIAmount(participants); }
extern "C" float lich_party_AIAmount(int humans, double pressure, int rate);
inline float AIAmount(int humans, double pressure, int rate = 2) { return lich_party_AIAmount(humans, pressure, rate); }

extern "C" float lich_party_ExtraPlayers(int participants);
inline float ExtraPlayers(int participants) { return lich_party_ExtraPlayers(participants); }

// Fixed twentieths keep mixed-party stat weights exact. The main
// human is the unchanged baseline; each additional human weighs four bots.
extern "C" int lich_party_PartyAllyUnits(int humans, int bots);
inline int PartyAllyUnits(int humans, int bots) { return lich_party_PartyAllyUnits(humans, bots); }

extern "C" float lich_party_EffectivePartySize(int humans, int bots);
inline float EffectivePartySize(int humans, int bots) { return lich_party_EffectivePartySize(humans, bots); }

extern "C" float lich_party_ExtraPlayersForParty(int humans, int bots);
inline float ExtraPlayersForParty(int humans, int bots) { return lich_party_ExtraPlayersForParty(humans, bots); }

// Preserve authored species, stats and difficulty. These are independent
// multipliers; vitality is effective health, not health bars above 100%.
extern "C" Factors lich_party_ForExtraPlayers(float extra, int ai_humans, bool boss, int strength, bool stats, bool ai_enabled, uint32_t shared_id);
inline Factors ForExtraPlayers(float extra, int ai_humans, bool boss, int strength, bool stats, bool ai_enabled,
                              uint32_t shared_id) { return lich_party_ForExtraPlayers(extra, ai_humans, boss, strength, stats, ai_enabled, shared_id); }

// Legacy callers retain the original unweighted participant model.
extern "C" Factors lich_party_ForPlayers(int participants, bool boss, int strength, bool stats, bool ai_enabled, uint32_t shared_id);
inline Factors ForPlayers(int participants, bool boss, int strength, bool stats, bool ai_enabled,
                          uint32_t shared_id = kUnspecifiedUnit) { return lich_party_ForPlayers(participants, boss, strength, stats, ai_enabled, shared_id); }

extern "C" Factors lich_party_ForParty(int humans, int bots, bool boss, int strength, bool stats, bool ai_enabled, uint32_t shared_id);
inline Factors ForParty(int humans, int bots, bool boss, int strength, bool stats, bool ai_enabled,
                        uint32_t shared_id = kUnspecifiedUnit) { return lich_party_ForParty(humans, bots, boss, strength, stats, ai_enabled, shared_id); }

// Counts grow eagerly, then logarithmically. Unlike stat scaling, another
// human contributes two bots here. Round only after the species/boss factor.
extern "C" int lich_party_ExtraEnemiesForParty(int humans, int bots, int original_count, bool boss, int strength);
inline int ExtraEnemiesForParty(int humans, int bots, int original_count, bool boss, int strength) { return lich_party_ExtraEnemiesForParty(humans, bots, original_count, boss, strength); }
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
inline uint32_t Mix(uint32_t value) { return lich_loadout_Mix(value); }
extern "C" double lich_loadout_Roll(uint32_t seed, uint32_t stream);
inline double Roll(uint32_t seed, uint32_t stream) { return lich_loadout_Roll(seed, stream); }
// Cubic onset, followed by a logarithmically slowing approach to saturation.
extern "C" double lich_loadout_Ease(double amount, double delay, double softness);
inline double Ease(double amount, double delay, double softness) { return lich_loadout_Ease(amount, delay, softness); }
extern "C" double lich_loadout_Intensity(double effective_pressure, float weighted_allies);
inline double Intensity(double effective_pressure, float weighted_allies) { return lich_loadout_Intensity(effective_pressure, weighted_allies); }
extern "C" double lich_loadout_ArmoredFraction(double intensity);
inline double ArmoredFraction(double intensity) { return lich_loadout_ArmoredFraction(intensity); }
// Material ranks follow the same frozen encounter intensity as coverage. Use a
// separate deterministic draw per slot so mixed suits are possible.
extern "C" int lich_loadout_ArmorTier(uint32_t seed, unsigned slot, double intensity);
inline int ArmorTier(uint32_t seed, unsigned slot, double intensity) { return lich_loadout_ArmorTier(seed, slot, intensity); }
extern "C" double lich_loadout_ArmedFraction(double intensity);
inline double ArmedFraction(double intensity) { return lich_loadout_ArmedFraction(intensity); }
// Attach matrices include inverse bind translation but no character scale.
// Retarget offsets around the reference bone anchor, not around model origin.
extern "C" float lich_loadout_RetargetAnchor(float position, float reference_bind, float reference_com, float reference_scale, float target_bind, float target_com, float target_scale, float target_model_scale);
inline float RetargetAnchor(float position, float reference_bind, float reference_com, float reference_scale,
                            float target_bind, float target_com, float target_scale, float target_model_scale) { return lich_loadout_RetargetAnchor(position, reference_bind, reference_com, reference_scale, target_bind, target_com, target_scale, target_model_scale); }
inline float RetargetAnchor(float position, float reference_bind, float reference_com, float reference_scale,
                            float target_bind, float target_com, float target_scale) {
    return RetargetAnchor(position, reference_bind, reference_com, reference_scale, target_bind, target_com, target_scale, target_scale);
}
extern "C" Plan lich_loadout_ForUnit(uint32_t seed, double intensity, bool armor, bool weapons, bool wolf);
inline Plan ForUnit(uint32_t seed, double intensity, bool armor, bool weapons, bool wolf) { return lich_loadout_ForUnit(seed, intensity, armor, weapons, wolf); }
extern "C" int lich_loadout_Pieces(int mask);
inline int Pieces(int mask) { return lich_loadout_Pieces(mask); }
extern "C" uint32_t lich_loadout_ExtraSeed(uint32_t source, uint32_t hotspot, int goal, int slot);
inline uint32_t ExtraSeed(uint32_t source, uint32_t hotspot, int goal, int slot) { return lich_loadout_ExtraSeed(source, hotspot, goal, slot); }
extern "C" int lich_loadout_ArmedCount(int count, double intensity);
inline int ArmedCount(int count, double intensity) { return lich_loadout_ArmedCount(count, intensity); }
extern "C" Weapon lich_loadout_WaveWeapon(uint32_t base, int slot, int count, double intensity, bool wolf);
inline Weapon WaveWeapon(uint32_t base, int slot, int count, double intensity, bool wolf) { return lich_loadout_WaveWeapon(base, slot, count, intensity, wolf); }
}  // namespace CampaignEquipment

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


#include <tut/tut.hpp>

namespace tut {
struct campaign_equipment_data {};
typedef test_group<campaign_equipment_data> campaign_equipment_group;
campaign_equipment_group campaign_equipment_tests("CampaignEquipment");
typedef campaign_equipment_group::object equipment_test;

template<> template<> void equipment_test::test<1>() {
    using namespace CampaignEquipment;
    ensure_equals(ArmoredFraction(0.3), 0.0);
    ensure("delayed onset is cubic", ArmoredFraction(0.32) / ArmoredFraction(0.31) > 7.9);
    ensure("armor approaches full coverage slowly", ArmoredFraction(1000) > ArmoredFraction(3) && ArmoredFraction(1000) < 1);
    ensure("late marginal growth falls away", ArmoredFraction(10) - ArmoredFraction(9) < ArmoredFraction(3) - ArmoredFraction(2));
    for (uint32_t seed = 0; seed < 5000; ++seed) {
        int previous = 0;
        for (double intensity : {0.0, 0.3, 0.5, 1.0, 1.5, 3.0, 1000.0}) {
            const auto plan = ForUnit(seed, intensity, true, true, false);
            ensure("fixed percentiles never reroll/remove pieces as difficulty grows", (plan.armor_regions & previous) == previous);
            ensure("only valid body regions", (plan.armor_regions & ~kAllRegions) == 0);
            previous = plan.armor_regions;
        }
    }
}

template<> template<> void equipment_test::test<2>() {
    using namespace CampaignEquipment;
    constexpr int count = 50000;
    int armored = 0, full = 0, pieces = 0;
    for (uint32_t seed = 0; seed < count; ++seed) {
        const auto plan = ForUnit(seed, 1.5, true, false, false);
        armored += plan.armor_regions != 0; full += plan.armor_regions == kAllRegions; pieces += Pieces(plan.armor_regions);
    }
    const double maturity = ArmoredFraction(1.5);
    ensure("many late enemies have armor", std::fabs(double(armored) / count - maturity) < 0.012);
    ensure("full suits remain rare at ordinary late-game intensity", double(full) / count > 0.003 && double(full) / count < 0.025);
    ensure("coverage follows the planned curve", std::fabs(double(pieces) / count - maturity * (1 + 8 * maturity)) < 0.1);
}

template<> template<> void equipment_test::test<3>() {
    using namespace CampaignEquipment;
    for (uint32_t seed = 0; seed < 10000; ++seed) {
        ensure_equals("wolves never receive weapons", int(ForUnit(seed, 20, true, true, true).weapon), int(Unarmed));
        ensure_equals("weapon checkbox off means unarmed", int(ForUnit(seed, 20, true, false, false).weapon), int(Unarmed));
        for (int slot = 0; slot < 6; ++slot) ensure_equals(int(WaveWeapon(seed, slot, 6, 20, true)), int(Unarmed));
    }
}

template<> template<> void equipment_test::test<4>() {
    using namespace CampaignEquipment;
    for (uint32_t seed = 0; seed < 1000; ++seed) for (int count = 1; count <= 6; ++count) {
        for (double intensity : {0.0, 0.4, 0.8, 1.5, 3.0}) {
            int armed = 0;
            for (int slot = 0; slot < count; ++slot) {
                const auto weapon = WaveWeapon(seed, slot, count, intensity, false);
                armed += weapon != Unarmed;
                if (intensity < 1.15) ensure("early/mid equipment consists of single daggers", weapon == Unarmed || weapon == Dagger);
            }
            ensure_equals("wave allocation obeys its bounded armed-enemy budget", armed, ArmedCount(count, intensity));
            if (intensity == 0.4) ensure_equals("one early-mid extra has a dagger", armed, 1);
            if (intensity == 0.8) ensure("two mid extras can have one dagger each", armed >= std::min(2, count));
        }
    }
}

template<> template<> void equipment_test::test<5>() {
    using namespace CampaignEquipment;
    const auto original = ExtraSeed(363, 14, 2, 1);
    ensure_equals("retry identities do not depend on newly allocated clone object IDs", ExtraSeed(363, 14, 2, 1), original);
    ensure("distinct wave slots receive distinct identities", ExtraSeed(363, 14, 2, 2) != original);
    ensure("different encounters don't repeat a wave plan", ExtraSeed(363, 14, 4, 1) != original);
    for (int humans = 1; humans <= 64; ++humans) {
        ensure_equals("armor never becomes a passive-block multiplier", CampaignDifficulty::ForParty(humans, 7, true, CampaignDifficulty::Wolf, true, false).armor, 1.0f);
    }
    ensure_equals(CampaignDifficulty::AIAmount(1, 0.59), 0.0f);
    ensure_equals(CampaignDifficulty::AIAmount(1, 0.6), 0.01f);
    ensure_equals(CampaignDifficulty::AIAmount(1, 1.1), 0.02f);
    ensure_equals(CampaignDifficulty::AIAmount(1, 1.5), 0.03f);
    ensure_equals(CampaignDifficulty::AIAmount(1,1.5,0),0.f);
    ensure_equals(CampaignDifficulty::AIAmount(1,1.5,1),0.015f);
    ensure_equals(CampaignDifficulty::AIAmount(1,1.5,4),0.06f);
    ensure("AI strength rises between Standard and Nightmare",CampaignDifficulty::AIAmount(1,1.5,3) > CampaignDifficulty::AIAmount(1,1.5,2));
    ensure_equals(CampaignDifficulty::AIAmount(4, 0), 0.01f);
}
template<> template<> void equipment_test::test<6>() {
    using CampaignEquipment::RetargetAnchor;
    ensure("reference fit is unchanged even with a distinct physical COM",std::fabs(RetargetAnchor(.531875f,.535144f,.6f,1.12f,.535144f,.6f,1.12f)-.531875f)<1e-6f);
    const float shifted=RetargetAnchor(.531875f,.535144f,.535144f,1.12f,.618965f,.65f,.9f);
    ensure("scale is applied around physical inverse-bind COM",std::fabs(shifted-(.65f+(.618965f+(.531875f-.535144f)/1.12f-.65f)*.9f))<1e-6f);
    ensure("canonical Turner 1x appearance is unchanged",std::fabs(RetargetAnchor(.626611f,.535144f,.535144f,1,.535144f,.6f,1)-.626611f)<1e-6f);
    const float twice=RetargetAnchor(.626611f,.535144f,.535144f,1,.535144f,.6f,2);
    ensure("animated bone plus attachment produces the doubled point",std::fabs(.6f+twice-2*.626611f)<1e-6f);
    const float wolf=RetargetAnchor(.7f,.5f,.55f,1,.6f,.65f,1.8f,1.8f/1.3f);
    ensure("model-scaled skeleton and character-scaled gear offsets stay separate",std::fabs((1.8f/1.3f-1)*.65f+wolf-(.6f*1.8f/1.3f+(.7f-.5f)*1.8f))<1e-6f);
}
template<> template<> void equipment_test::test<7>() {
    using namespace ArmorProtection;
    ensure_equals(MaterialTier("Data/Objects/Gear/rabbit_gear/large_wood_plate.xml"), int(Wood));
    ensure_equals(MaterialTier("Data/Objects/therium/chitinarmour/armchunk.xml"), int(Chitin));
    ensure_equals(MaterialTier("Data/Objects/Gear/dog_armor/dog_armor_helmet.xml"), int(Dog));
    ensure_equals(MaterialTier("Data/Objects/therium/Gear/dog_armour_grey/dog_armor_helmet.xml"), int(Grey));
    Coverage pieces{};
    ensure_equals(Rating(pieces), 0.f);
    pieces[3] = Wood;
    const float wrist = Rating(pieces);
    pieces[3] = Chitin;
    ensure("chitin guards protect more than wood", Rating(pieces) > wrist);
    pieces[3] = Dog;
    const float plate = Rating(pieces);
    pieces[3] = 0;
    pieces[2] = Dog;
    const float helmet = Rating(pieces);
    ensure("vitals carry greater weight than extremities", helmet > plate);
    pieces[3] = Dog;
    ensure("worn ratings add across regions", std::fabs(Rating(pieces) - (helmet + plate)) < .00001f);
    ensure("weighted damage remains positive with a full suit", 1.f / (1.f + Rating({{3,3,3,3,3,3,3,3,3}})) > 0.f);
    Coverage chitin_chest{}, dog_chest{}, dog_shoulder{};
    chitin_chest[0] = Chitin; dog_chest[0] = Dog; dog_shoulder[5] = Dog;
    ensure("material strengths overlap across body importance", Rating(dog_shoulder) < Rating(chitin_chest) && Rating(chitin_chest) < Rating(dog_chest));
    ensure("grey improves the same slot", Rating({{0,0,0,Grey,0,0,0,0,0}}) > plate);
}

template<> template<> void equipment_test::test<8>() {
    using namespace ArmorProtection;
    for (unsigned slot = 0; slot < 9; ++slot) {
        const int minimum = HasWoodenGuard(slot) ? Wood : Chitin;
        unsigned observed = 0;
        for (unsigned seed = 0; seed < 128; ++seed) {
            int previous = minimum;
            for (double intensity : {0.0, 0.5, 1.0, 1.5, 2.5, 4.0}) {
                const int tier = CampaignEquipment::ArmorTier(seed, slot, intensity);
                ensure("increasing pressure keeps or upgrades the material", previous <= tier && tier <= Grey);
                observed |= 1u << tier;
                previous = tier;
            }
        }
        for (int tier = minimum; tier <= Grey; ++tier)
            ensure("every supported material can be selected for this slot", (observed & (1u << tier)) != 0);
    }
}
}
