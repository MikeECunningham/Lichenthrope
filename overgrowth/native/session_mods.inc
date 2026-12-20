// SPDX-License-Identifier: Apache-2.0
// JsonCpp retains ownership of native feature payloads. Only the script
// object is serialized, in the format used for the original byte quotas.
#include <deque>
#include <vector>

namespace SessionMods {
namespace {
using J = Json::Value;
struct Text {
    const char* ptr;
    size_t len;
    Text(const std::string& s) : ptr(s.data()), len(s.size()) {}
    Text() : ptr(nullptr), len(0) {}
    std::string str() const {return len ? std::string(ptr,len) : std::string();}
};
struct Sink {
    void* ctx;
    void (*emit)(void*,Text);
};
Sink Output(std::string& text) {
    return {&text,[](void* ctx,Text value){*static_cast<std::string*>(ctx)=value.str();}};
}
struct Provider {
    Text id, feature, network, save;
    bool sends;
};
struct Row {
    Text id, version, data;
    bool has_runtime;
};
struct Bundle {
    const Provider* providers;
    size_t provider_count;
    const Row* rows;
    size_t row_count;
    bool object;
};
enum Action {
    CheckProgression, CheckScaling, LoadProgression, LoadScaling, ResetProgression,
    ResetScaling, ProfileRun, RefreshShop, CloseShop
};
struct Hooks {
    void* ctx;
    int (*run)(void*,int,Text);
};
using Emit = void (*)(void*,Text,Text,Text,int,bool);
extern "C" {
void lich_mod_snapshot(Bundle,int,bool,bool,void*,Emit);
int lich_mod_validate(Bundle,int,bool,Hooks,Sink);
void lich_mod_restore(Bundle,int,Hooks);
void lich_mod_resume(Bundle,Text,Hooks);
void lich_mod_shop(Bundle,bool,Hooks);
void lich_mod_clear();
void lich_mod_publish(Bundle,Text,bool,bool,void*,Emit);
void lich_mod_data(Text,bool,Sink);
int lich_mod_write(Text,bool,bool,bool,size_t,Text);
}
static_assert(int(Scope::Network)==0 && int(Scope::Save)==1 && int(Scope::Handoff)==2,"session scope changed");

ModInstance* ActiveMod(const std::string& id) {
    for (auto* mod : ModLoading::Instance().GetMods())
        if (mod->IsActive() && mod->id.str()==id) return mod;
    return nullptr;
}
struct SnapshotData {
    std::deque<std::string> storage;
    std::vector<Provider> providers;
    std::vector<Row> rows;
    const J* source;
    J* editing=nullptr;
    Text hold(std::string value) {
        storage.emplace_back(std::move(value));
        return storage.back();
    }
    explicit SnapshotData(const J* sections=nullptr,bool include_data=true) : source(sections) {
        for (const auto* mod:ModLoading::Instance().GetMods()) {
            if (!mod->IsActive()) continue;
            providers.push_back({hold(mod->id.str()),hold(mod->session.feature),hold(mod->SessionVersion(true)),
                hold(mod->SessionVersion(false)),!mod->session.network_version.empty()});
        }
        if (!source || !source->isObject()) return;
        for (const auto& id:source->getMemberNames()) {
            const J& v=(*source)[id];
            const bool object=v.isObject();
            rows.push_back({hold(id),object && v["version"].isString()?hold(v["version"].asString()):Text{},
                include_data && object && v["data"].isObject()?hold(Json::FastWriter().write(v["data"])):Text{},
                object && v.isMember("runtime")});
        }
    }
    Bundle view() const {
        return {providers.data(),providers.size(),rows.data(),rows.size(),source && source->isObject()};
    }
    Hooks hooks() {
        return {this,[](void* ctx,int command,Text key)->int {
            auto& self=*static_cast<SnapshotData*>(ctx);
            auto id=key.str();
            switch(command) {
                case CheckProgression:
                case LoadProgression:
                    return FriendlyProgression::Restore((*self.source)[id]["runtime"],command==CheckProgression);
                case CheckScaling:
                case LoadScaling:
                    return Online::Instance()->ReceiveModeChallenge(
                        Json::FastWriter().write((*self.source)[id]["runtime"]),command==CheckScaling);
                case ResetProgression: FriendlyProgression::NewSession();break;
                case ResetScaling: Online::Instance()->ResetModeChallenge();break;
                case ProfileRun: FriendlyProgression::SetSavedProfileRun(id);break;
                case RefreshShop: {
                    auto& runtime=(*self.editing)[id]["runtime"];
                    const auto timer=runtime["ms_left"];
                    runtime=FriendlyProgression::Snapshot();
                    runtime["ms_left"]=timer;
                    break;
                }
                case CloseShop: {
                    auto& runtime=(*self.editing)[id]["runtime"];
                    runtime["open"]=false;
                    runtime["ms_left"]=-1.0;
                    runtime["ready"]=J(Json::arrayValue);
                    break;
                }
                default:return 0;
            }
            return 1;
        }};
    }
};
void Section(void* output,Text key,Text version,Text data,int provider,bool network) {
    auto& section=(*static_cast<J*>(output))[key.str()];
    section["version"]=version.str();
    Json::Reader().parse(data.ptr,data.ptr+data.len,section["data"],false);
    if (provider==1) section["runtime"]=FriendlyProgression::Snapshot(network);
    if (provider==2) Json::Reader().parse(Online::Instance()->ModeChallengePayload(),section["runtime"],false);
}
void Send(void*,Text key,Text version,Text data,int provider,bool network) {
    J message;
    message["action"]="mod_state";
    Section(&message["session_mods"],key,version,data,provider,network);
    Online::Instance()->Send<OnlineMessages::LobbyControl>(Json::FastWriter().write(message));
}
void Publish(const std::string& key,bool feature) {
    SnapshotData mods;
    lich_mod_publish(mods.view(),key,feature,Online::Instance()->IsHosting(),nullptr,Send);
}
void Shop(J& sections,bool close) {
    SnapshotData data(&sections,false);
    data.editing=&sections;
    lich_mod_shop(data.view(),close,data.hooks());
}
bool ScriptProvider(const std::string& id) {
    const auto* mod=ActiveMod(id);
    return mod && (!mod->session.network_version.empty() || !mod->session.save_version.empty());
}
}

J Snapshot(Scope scope) {
    SnapshotData data;
    J result(Json::objectValue);
    auto* net=Online::Instance();
    lich_mod_snapshot(data.view(),int(scope),net->IsSurvivalMode(),net->IsCTF(),&result,Section);
    return result;
}
bool Validate(const J& mods,Scope scope,std::string& error) {
    SnapshotData data(&mods);
    return lich_mod_validate(data.view(),int(scope),false,data.hooks(),Output(error));
}
void Restore(const J& mods,Scope scope) {
    SnapshotData data(&mods);
    lich_mod_restore(data.view(),int(scope),data.hooks());
}
void RestoreGameplay(const J& save) {
    SnapshotData data(&save["session_mods"],false);
    lich_mod_resume(data.view(),save["image_id"].asString(),data.hooks());
}
bool ReceiveUpdate(const J& mods) {
    SnapshotData data(&mods);
    std::string error;
    if (!lich_mod_validate(data.view(),int(Scope::Network),true,data.hooks(),Output(error))) return false;
    lich_mod_restore(data.view(),int(Scope::Network),data.hooks());
    return true;
}
void PublishFeature(const std::string& feature) {Publish(feature,true);}
void Clear() {lich_mod_clear();}
std::string GetData(const std::string& id) {
    std::string result;
    lich_mod_data(id,ScriptProvider(id),Output(result));
    return result;
}
bool SetData(const std::string& id,const std::string& json) {
    auto* net=Online::Instance();
    const bool hosting=net->IsHosting();
    const bool local=!hosting && net->CanAdoptLocalSession() && Engine::Instance()->IsLevelLoaded();
    J value;
    if (json.size()>65536 || !Json::Reader().parse(json,value,false) || !value.isObject()) return false;
    const int outcome=lich_mod_write(id,ScriptProvider(id),hosting,local,json.size(),Json::FastWriter().write(value));
    if (outcome==2) Publish(id,false);
    return outcome!=0;
}
void KeepLobbyEdits(J& mods) {Shop(mods,false);}
void CloseLegacyRoundShop(J& mods) {Shop(mods,true);}
