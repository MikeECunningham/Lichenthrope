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
int lich_heal_price(float,bool,int);
void lich_heal_all(LichInjury*,size_t,double);
}
constexpr int kMaxRank=50, kMinimumGainRank=20;
constexpr RankGains kDurabilityGain{.16, .04}, kDamageGain{.12, .03}, kSpeedGain{.06, .015};
constexpr RankGains kThrowDistanceGain{.035, .01}, kThrowSpeedGain{.025, .0075};
constexpr RankGains kStealthGain{.07, .0025}, kLuckGain{.04, .01};

inline double RankGains::Next(int r) const {return lich_gain_next(*this,r);}
inline double RankGains::Total(int r) const {return lich_gain_total(*this,r);}
inline float DurabilityMultiplier(int r) {return lich_gain_factor(kDurabilityGain,r,false);}
inline float DamageMultiplier(int r) {return lich_gain_factor(kDamageGain,r,false);}
inline float FallDamageMultiplier(int r) {return lich_fall_factor(kDamageGain,r);}
inline float ThrowDistanceMultiplier(int r) {return lich_gain_factor(kThrowDistanceGain,r,false);}
inline float ThrowSpeedMultiplier(int r) {return lich_gain_factor(kThrowSpeedGain,r,false);}
inline float SpeedMultiplier(int r) {return lich_gain_factor(kSpeedGain,r,false);}
inline float StealthRangeMultiplier(int r) {return lich_gain_factor(kStealthGain,r,true);}
inline int StatPrice(int r,double b,double l,double q) {return lich_stat_price(r,b,l,q);}
inline int ArmorPrice(unsigned r,int m) {return lich_armor_price(r,m);}
inline int RecruitPrice(int n,double b,double g) {return lich_recruit_price(n,b,g);}
inline double FreeRewardChance(int luck) {return lich_reward_chance(luck);}
inline double FreeRewardBudget(int luck,double price) {return lich_reward_budget(luck,price);}
inline double FreeRewardTierRatio(double gap,double budget) {return lich_reward_ratio(gap,budget);}
inline double Reward(double b,double d,double e,double h,double a,double p) {return lich_reward(b,d,e,h,a,p);}
inline void Wallet::Earn(double xp,bool bank) {lich_earn(this,xp,bank);}
inline void Wallet::Lose(double xp,bool held) {lich_lose(this,xp,held);}
inline void Wallet::Commit() {lich_commit(this);}
}

#include <Online/friendly_progression.h>
#include <tut/tut.hpp>

namespace tut {
struct xp_economy_data {};
typedef test_group<xp_economy_data> xp_group;
xp_group xp_tests("FriendlyProgression");
typedef xp_group::object xp_test;
template<> template<> void xp_test::test<1>() {
    using namespace FriendlyProgression;
    Wallet wallet;
    wallet.Earn(16, false);
    ensure_equals(wallet.held, 0.);
    wallet.Commit();
    wallet.Commit();
    ensure_equals(wallet.commit_serial, 1u);
    ensure_equals(wallet.held, 16.);
    ensure_equals(wallet.pooled, 0.);
    wallet.Earn(-30, true);
    ensure_equals(wallet.held, 0.);
    wallet.Earn(99999999., true);
    wallet.Earn(16., false);
    wallet.Commit();
    ensure_equals("bank and checkpoint earnings cross 100 million", wallet.held, 100000015.);
    wallet.Earn(4294967296., false);
    wallet.Commit();
    ensure_equals("balances and commit amounts support more than 32 bits", wallet.held, 4394967311.);
}
template<> template<> void xp_test::test<2>() {
    using namespace FriendlyProgression;
    ensure("one ordinary Arena victory affords a starting stat", Reward(16,.5,0,1,1,0) >= StatPrice(0,16,5,2));
    ensure("spawn weapons and physical armor raise the bounty", Reward(16,.5,.5,1,1,0) > Reward(16,.5,0,1,1,0));
    ensure("effective enemy scaling raises the reward", Reward(10,.5,.5,2,1,.25) > Reward(10,.5,.5,1,1,0));
    for (unsigned slot = 0; slot < 9; ++slot) {
        int tier = ArmorProtection::NextShopMaterial(slot, 0);
        ensure_equals(tier, int(slot < 3 ? ArmorProtection::Chitin : ArmorProtection::Wood));
        for (; tier < ArmorProtection::Grey; ++tier)
            ensure_equals(ArmorProtection::NextShopMaterial(slot, tier), tier + 1);
        ensure_equals(ArmorProtection::NextShopMaterial(slot, tier), 0);
    }
    ensure_equals(ArmorProtection::RestoredShopMaterial(3, 2), int(ArmorProtection::Wood));
    ensure_equals(ArmorProtection::RestoredShopMaterial(2, 1), int(ArmorProtection::Dog));
    ensure_equals(ArmorProtection::RestoredShopMaterial(3, 2, false), int(ArmorProtection::Chitin));
    ensure_equals(ArmorPrice(3, ArmorProtection::Wood), 80);
    ensure_equals(ArmorPrice(3, ArmorProtection::Chitin), 160);
    ensure_equals(ArmorPrice(3, ArmorProtection::Dog), 240);
    ensure_equals(ArmorPrice(3, ArmorProtection::Grey), 400);
    ensure("recruit prices more than double for this team", RecruitPrice(2,2400,2.25) > 2 * RecruitPrice(1,2400,2.25));
    ensure("stat marginal price accelerates", StatPrice(5,16,5,2)-StatPrice(4,16,5,2) > StatPrice(1,16,5,2)-StatPrice(0,16,5,2));
}
template<> template<> void xp_test::test<3>() {
    Json::Value snapshot(Json::objectValue);
    snapshot["v"] = 2;
    snapshot["shop"] = Json::UInt(0); snapshot["attempt"] = Json::UInt(0);
    snapshot["open"] = snapshot["final"] = snapshot["loop"] = false;
    snapshot["ms_left"] = -1.0;
    snapshot["ready"] = snapshot["players"] = snapshot["teams"] = Json::Value(Json::arrayValue);
    ensure("older snapshots may omit derived scales", FriendlyProgression::Restore(snapshot, true));
    for (Json::Value invalid : {Json::Value(), Json::Value(1), Json::Value("scale"), Json::Value(Json::objectValue)}) {
        snapshot["xp_scales"] = invalid;
        ensure("present scale containers must be arrays", !FriendlyProgression::Restore(snapshot, true));
    }
    for (Json::Value invalid : {Json::Value(), Json::Value(1), Json::Value("row"), Json::Value(Json::arrayValue)}) {
        snapshot["xp_scales"] = Json::Value(Json::arrayValue);
        snapshot["xp_scales"].append(invalid);
        ensure("scalar scale rows fail without throwing", !FriendlyProgression::Restore(snapshot, true));
    }
    snapshot["xp_scales"] = Json::Value(Json::arrayValue);
    snapshot["xp_scales"].resize(8193);
    ensure("oversized arrays are rejected", !FriendlyProgression::Restore(snapshot, true));
    Json::Value row;
    row["player"] = Json::UInt(3); row["world_remaining"] = 100.0;
    row["encounter_expected"] = 32.0; row["encounter_label"] = "Current encounter";
    snapshot["xp_scales"] = Json::Value(Json::arrayValue);
    snapshot["xp_scales"].append(row);
    ensure("bounded scales pass preflight", FriendlyProgression::Restore(snapshot, true));
    snapshot["xp_scales"].append(row);
    ensure("duplicate player scales are rejected", !FriendlyProgression::Restore(snapshot, true));
    snapshot["xp_scales"].resize(1);
    snapshot["xp_scales"][0]["world_remaining"] = -1;
    ensure("negative reward estimates are rejected", !FriendlyProgression::Restore(snapshot, true));
}
template<> template<> void xp_test::test<4>() {
    using namespace FriendlyProgression;
    ensure_equals("baseline chance", FreeRewardChance(0), .20);
    ensure_equals("maximum Luck guarantees a choice", FreeRewardChance(kMaxRank), 1.);
    ensure_equals("aggregate Luck never exceeds certainty", FreeRewardChance(kMaxRank + 1), 1.);
    const double baseline = FreeRewardBudget(0, 2400);
    ensure_equals("a 50 XP gap quarters tier weight at base Luck", FreeRewardTierRatio(50, baseline), .25);
    ensure_equals("each additional 50 XP halves the odds again", FreeRewardTierRatio(100, baseline), .125);
    ensure("an extreme gap stays bounded", FreeRewardTierRatio(50000000, baseline) >= 0.);
    for (int rank = 1; rank <= kMaxRank; ++rank) {
        ensure("each rank improves the chance to draw", FreeRewardChance(rank) > FreeRewardChance(rank - 1));
        const double ratio = FreeRewardTierRatio(250, FreeRewardBudget(rank, 2400));
        ensure("Luck improves expensive tiers", ratio > FreeRewardTierRatio(250, FreeRewardBudget(rank - 1, 2400)));
        ensure("a higher tier always has less than half the previous tier's weight", ratio < .5);
    }
    ensure_equals("reward values respect modded recruit price", FreeRewardBudget(20, 3600), 3600.);
}

template<> template<> void xp_test::test<5>() {
    using namespace FriendlyProgression;
    Wallet wallet;
    wallet.Earn(40, true);
    wallet.Earn(25.5, false);
    wallet.Lose(16, true);
    ensure_equals("a funded defeat preserves the bank", wallet.held, 40.);
    ensure_equals("unused pool remains until reset or banking", wallet.pooled, 9.5);
    wallet.Lose(16, true);
    ensure_equals("only the unpaid 6.5 XP reaches the bank", wallet.held, 33.5);
    ensure_equals(wallet.pooled, 0.);
    wallet.Earn(16, false);
    wallet.Lose(16, true);
    ensure_equals("an exact pool covers the whole defeat", wallet.held, 33.5);
    ensure_equals(wallet.pooled, 0.);
    wallet.Lose(16, false);
    ensure_equals("damage cannot spill into the bank", wallet.held, 33.5);
    wallet.Lose(16, true);
    ensure_equals("an empty pool leaves the full defeat cost", wallet.held, 17.5);
    wallet.Lose(32, true);
    ensure_equals("the bank cannot go into debt", wallet.held, 0.);
    ensure_equals("losses never produce a checkpoint commit", wallet.commit_serial, 0u);
}
template<> template<> void xp_test::test<6>() {
    using namespace FriendlyProgression;
    for (const RankGains curve : {kDurabilityGain, kDamageGain, kSpeedGain, kThrowDistanceGain, kThrowSpeedGain, kStealthGain, kLuckGain}) {
        ensure_equals("untrained stat", curve.Total(0), 0.);
        ensure("first rank gives the largest advertised gain", std::abs(curve.Next(0) - curve.first) < 1e-12);
        for (int owned = 0; owned < kMaxRank * 2; ++owned) {
            const double gain = curve.Total(owned + 1) - curve.Total(owned);
            ensure("card gain equals the actual increase", std::abs(gain - curve.Next(owned)) < 1e-12);
            if (owned + 1 < kMinimumGainRank)
                ensure("the next gain decreases", curve.Next(owned) > curve.Next(owned + 1));
            else
                ensure_equals("all later ranks give the minimum", curve.Next(owned), curve.minimum);
        }
        ensure("minimum gain stays positive", curve.minimum > 0);
    }
    ensure("rank 20 grants a 70% chance of free upgrades", std::abs(FreeRewardChance(20) - .70) < 1e-12);
    ensure("max personal stealth still allows detection", std::abs(StealthRangeMultiplier(kMaxRank) - .20) < 1e-6);
    ensure("stacked personal and team ranks still allow detection", StealthRangeMultiplier(2 * kMaxRank) > 0.f);
}

}
