// Compare the upstream director and Rust C ABI through the same callers.
// SPDX-License-Identifier: Apache-2.0
#include <Online/difficulty_director.h>
#include <cstdio>
#include <cstdlib>
#include <random>
#include <type_traits>

template<class T> void emit(T value) {
    static_assert(std::is_trivially_copyable<T>::value,"trace only value types");
    if(std::fwrite(&value,sizeof(T),1,stdout)!=1) std::abort();
}
int main(){
    namespace P=CampaignDifficulty;
    namespace E=CampaignEquipment;
    namespace D=DifficultyDirector;
    std::mt19937 rng(87144);
    for(int i=0;i<32768;++i){
        uint32_t seed=i==0?~0u:rng();
        int reserved=rng()&511;
        int mask=i&15;
        bool boss=(i&16)!=0;
        int strength=(i/32)%5;
        float pressure=(int(rng()%490)-60)*.01f;
        P::Sample s{int(rng()%70),int(rng()%70),pressure,-1,
                    bool(mask&1),bool(mask&2),bool(mask&4),bool(mask&8),int(rng()%5)};
        int credits=D::Credits(s),options=D::Options(s);
        int plan=D::Buy(credits,options,seed);
        int slot=rng()%9;
        int count=1+rng()%12;
        float extra=P::ExtraPlayersForParty(s.humans,s.bots);
        double t=E::Intensity(pressure,extra);
        emit(extra);
        emit(P::EffectivePartySize(s.humans,s.bots));
        emit(P::TweakForUnit(seed));
        emit(P::AIAmount(s.humans,pressure,s.ai_rate));
        emit(P::ForParty(s.humans,s.bots,boss,strength,s.stats,s.ai,seed));
        emit(P::ForPlayers(s.humans,boss,strength,s.stats,s.ai,seed));
        emit(P::ExtraEnemiesForParty(s.humans,s.bots,count,boss,strength));
        emit(credits);emit(options);emit(plan);
        emit(D::Cost(plan));
        emit(D::Factors(plan,pressure,s.ai_rate));
        emit(D::Equipment(plan,seed,reserved));
        emit(E::Pieces(reserved));
        emit(E::ArmorTier(seed,slot,t));
        emit(E::ExtraSeed(seed,reserved,i-2,slot));
        emit(E::ForUnit(seed,t,s.armor,s.weapons,strength==P::Wolf));
        emit(E::WaveWeapon(seed,slot,count,t,strength==P::Wolf));
        emit(E::RetargetAnchor(.75f,.2f,.1f,1.f,pressure,extra,2.f,.6f));
    }
}
