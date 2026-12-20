// SPDX-License-Identifier: Apache-2.0
// The same fake provider handles and real JsonCpp codec drive both builds.
// No session is launched. Sent messages are captured in the trace.
#include <Online/session_mods.h>
#include <iostream>
#include <string>
#include <vector>
#include <cstdlib>

void* og_malloc(size_t size, unsigned char) { return std::malloc(size); }
void og_free(void* p) { std::free(p); }
using Value = Json::Value;
struct Identifier {
    std::string name;
    std::string str() const { return name; }
};
struct ModInstance {
    Identifier id;
    struct { std::string network_version, save_version, feature; } session;
    bool active=true;
    bool IsActive() const { return active; }
    const std::string& SessionVersion(bool network) const {
        return network?session.network_version:session.save_version;
    }
};
struct ModLoading {
    std::vector<ModInstance*> mods;
    static ModLoading& Instance(){static ModLoading m;return m;}
    const auto& GetMods(){return mods;}
};
namespace OnlineMessages { struct LobbyControl {}; }
struct Online {
    bool hosting=true;
    static Online* Instance(){static Online n;return &n;}
    bool IsHosting(){return hosting;}
    bool IsSurvivalMode(){return true;}
    bool IsCTF(){return false;}
    bool CanAdoptLocalSession(){return false;}
    std::string ModeChallengePayload(){return "{\"difficulty\":2}";}
    bool ReceiveModeChallenge(const std::string& json,bool check){std::cout<<"challenge "<<check<<" "<<json;return true;}
    void ResetModeChallenge(){std::cout<<"reset challenge\n";}
    template<class Message> void Send(const std::string& json){std::cout<<"send "<<json;}
};
namespace FriendlyProgression{
    Value Snapshot(bool network=false){Value v;v["network"]=network;v["ms_left"]=273;return v;}
    bool Restore(const Value& v,bool check){std::cout<<"progression "<<check<<" "<<Json::FastWriter().write(v);return v.isObject();}
    void SetSavedProfileRun(const std::string& name){std::cout<<"resume "<<name<<"\n";}
    void NewSession(){std::cout<<"new progression\n";}
}
struct Engine{
    static Engine* Instance(){static Engine e;return &e;}
    bool IsLevelLoaded(){return true;}
};
#include "session_impl.inc"

int main(){
    using namespace SessionMods;
    ModInstance a{{"stats"},{"2","1","scaling"}},b{{"og-online-progression"},{"1","4","progression"}},
        c{{"private"},{"","3",""}},d{{"ctf"},{"1","2","ctf"}},e{{"waves"},{"7","8","survival"}};
    ModLoading::Instance().mods={&a,&b,&c,&d,&e};
    Json::FastWriter writer;
    for (const char* s : {"{}","{\"q\":1.1755,\"i\":-2}","{\"i\":-2,\"q\":1.1755}","[]","null","{"}){
        bool ok=SetData("stats",s);
        std::cout<<"set "<<ok<<" "<<GetData("stats")<<"\n";
    }
    SetData("private","{\"p\":true}");
    PublishFeature("progression");
    for (Scope scope:{Scope::Save,Scope::Network,Scope::Handoff}){
        const auto mods=Snapshot(scope);
        std::cout<<"snapshot "<<writer.write(mods);
        std::string error;
        bool ok=Validate(mods,scope,error);
        std::cout<<"validate "<<ok<<" "<<error<<"\n";
        Clear(); Restore(mods,scope);
        std::cout<<"read "<<GetData("stats")<<" "<<GetData("private")<<"\n";
    }
    Value mods=Snapshot(Scope::Network);
    auto bad=mods;
    for (int trial=0;trial<4;++trial) {
        bad=mods;
        if (trial==0) bad["stats"]["version"]="0";
        if (trial==1) bad["waves"]["runtime"]=false;
        if (trial==2) bad.removeMember("ctf");
        if (trial==3) bad["missing"]=false;
        std::string error;
        std::cout<<"invalid "<<Validate(bad,Scope::Network,error)<<" "<<error<<"\n";
    }
    Value tail;
    tail["stats"]=mods["stats"];
    tail["stats"]["data"]["value"]=3;
    std::cout<<ReceiveUpdate(tail)<<" "<<GetData("stats")<<"\n";
    Value card;
    card["session_mods"]=tail;
    card["image_id"]="456";
    Restore(tail,Scope::Save);
    RestoreGameplay(card);
    mods["og-online-progression"]["runtime"]["ms_left"]=987;
    KeepLobbyEdits(mods);
    std::cout<<writer.write(mods);
    CloseLegacyRoundShop(mods);
    std::cout<<writer.write(mods);
}
