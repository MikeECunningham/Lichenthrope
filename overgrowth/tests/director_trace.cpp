// Record inputs and decisions from the current Overdone headers.
// SPDX-License-Identifier: Apache-2.0
#include <Online/director_shop.h>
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
        bool boss=(i&16)!=0;
        int strength=(i/32)%5;
        float pressure=(int(rng()%490)-60)*.01f;
        P::Sample s{int(rng()%70),int(rng()%70),pressure,-1};
        int rates = 0;
        for (int field=0; field<7; ++field) rates |= int(rng()%5) << (field*3);
        s.SetRates(rates);
        int credits=D::Credits(s),options=D::Options(s);
        D::Plan plan=D::Buy(credits,options,seed,s.rates);
        int slot=rng()%9;
        int count=1+rng()%12;
        float extra=P::ExtraPlayersForParty(s.humans,s.bots);
        double quality=.32*D::Rank(plan,D::Protection);
        emit(seed);emit(reserved);emit(pressure);
        emit(s.humans);emit(s.bots);emit(s.rates);emit(slot);emit(count);
        emit(extra);
        emit(P::EffectivePartySize(s.humans,s.bots));
        auto recruitment=D::Recruit(s,count,boss,strength,E::Mix(seed^E::Mix(i)),slot);
        emit(recruitment.recruits);emit(recruitment.remaining);
        emit(credits);emit(options);emit(plan);
        emit(D::Cost(plan,s.rates));
        emit(D::Factors(plan));
        emit(D::Equipment(plan,seed,reserved));
        emit(E::Pieces(reserved));
        emit(E::ArmorTier(seed,slot,quality));
        emit(E::ExtraSeed(seed,reserved,i-2,slot));
        emit(E::RetargetAnchor(.75f,.2f,.1f,1.f,pressure,extra,2.f,.6f));
        if(i%8==i/8%8) {
            int battery=1+rng()%60, wave=1+rng()%D::Waves(battery);
            int total=1+rng()%7, bonus=int(rng()%40)-4;
            emit(battery);emit(wave);emit(total);emit(bonus);
            const int budget=D::Points(D::Budget(battery,wave,total)+bonus);
            emit(budget);
            auto rows=D::Shop(int(seed),battery,wave,budget,options,s.rates);
            emit(int(rows.size()));
            for(const auto& row:rows) {
                emit(row.kind);emit(row.weapon);emit(row.upgrades);emit(row.squad);
            }
        }
    }
}
