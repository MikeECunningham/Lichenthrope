// Borrow the original inline API from all three translation units that use it.
// Arithmetic and ordering live in src/economy.rs.
#include <Online/armor_protection.h>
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
