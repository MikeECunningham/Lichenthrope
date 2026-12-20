// SPDX-License-Identifier: Apache-2.0
// Only native handles (catalogs, XML, online session and script-visible
// Json::Value objects) cross this boundary. Rust owns the archive and seats.
namespace LocalProfiles {
namespace {
using J = Json::Value;
extern "C" {
unsigned lich_profile_revision();
int lich_profile_call(const char*,const char*,size_t,void*,void(*)(void*,const char*,size_t));
}
Online* Net() { return Online::Instance(); }
struct Result {
    std::string text;
    bool ok;
    J json() const {
        J value;
        if (ok && !text.empty()) Json::Reader().parse(text,value,false);
        return value;
    }
};
Result Call(const char* op,const J& args = {}) {
    Result result{{},false};
    const auto data=Json::FastWriter().write(args);
    result.ok = lich_profile_call(op,data.data(),data.size(),&result.text,
        [](void* ctx,const char* data,size_t n){static_cast<std::string*>(ctx)->assign(data,n);});
    return result;
}
J Context(bool cosmetics=false,bool upgrades=false) {
    J args;
    args["file"] = GetWritePath(CoreGameModID) + "Data/player_profiles.json";
    for (const auto* mod : ModLoading::Instance().GetMods()) {
        if (!mod->IsActive()) continue;
        J row;
        row["sid"] = mod->GetSid().id;
        row["id"] = mod->id.str();
        row["label"] = mod->name.str();
        args["mods"].append(row);
    }
    if (cosmetics) for (const auto& cat : WeaponCategories::Catalog()) {
        J row;
        row["id"]=cat.id;
        row["label"]=cat.label;
        for (const auto& skin:cat.skins) {
            J option;
            option["id"]=skin.id; option["label"]=skin.label;
            option["image"]=skin.artwork; option["rarity"]=skin.rarity;
            row["options"].append(option);
        }
        args["weapons"].append(row);
    }
    if (upgrades) for (const auto& item : FriendlyProgression::UpgradeCatalog()) {
        J row;
        row["id"]=item.id; row["label"]=item.label; row["image"]=item.artwork;
        row["requires"]=item.prerequisite; row["rarity"]=item.rarity;
        args["upgrades"].append(row);
    }
    return args;
}
J Player(const PlayerState& p) {
    J row;
    row["id"]=p.player_id;
    row["bot"]=p.is_bot;
    row["name"]=p.playername;
    row["peer"]=int(p.peer_id);
    row["object"]=p.object_id;
    row["connected"]=p.connected;
    row["host"]=Net()->IsLobbyHost(p.player_id);
    return row;
}
void Members(J& args) {
    for (const auto& p:Net()->GetPlayerStates()) args["players"].append(Player(p));
}
J Permission(uint32_t id,uint32_t actor) {
    J a;
    auto* net=Net();
    a["id"]=id;
    a["hosting"]=net->IsHosting();
    a["active"]=net->IsActive();
    a["waiting"]=net->LobbyWaiting();
    a["migrating"]=net->LobbyMigrationBusy();
    if (net->online_session) {
        const auto& players=net->online_session->player_states;
        if (players.count(id)) a["target"]=Player(players.at(id));
        if (players.count(actor)) a["actor"]=Player(players.at(actor));
        a["leader"]=net->IsLobbyLeader(actor);
    }
    return a;
}
std::string Attr(const TiXmlElement* node,const char* key) {
    const char* text=node->Attribute(key);
    return text?text:"";
}
bool Publish(const char* op,const J& args) {
    const bool ok=Call(op,args).ok;
    if (ok && Net()->IsHosting()) Net()->BroadcastLobby();
    return ok;
}
J ModArgs(const std::string& mod,const std::string& key) {
    J args=Context();
    args["mod"]=mod; args["key"]=key;
    return args;
}
J EditArgs(const std::string& action,const std::string& key,const std::string& value) {
    J args=Context(action=="set" || action=="roll",action=="roll_upgrade");
    args["action"]=action; args["key"]=key; args["value"]=value;
    return args;
}
}
unsigned Revision() {return lich_profile_revision();}
void ModsChanged(){Call("mods_changed");}
std::string NewID(){return Call("id").text;}
bool HasPrimary(){return Call("primary",Context()).ok;}
void UsePrimary(uint32_t id){J a=Context(); a["id"]=id; Call("use_primary",a);}
bool RegisterMod(int sid,const TiXmlElement* settings,const TiXmlElement* profiles) {
    J a; a["sid"]=sid;
    for (auto* s=settings?settings->FirstChildElement("Setting"):nullptr;s;s=s->NextSiblingElement("Setting")) {
        J row;
        row["id"]=Attr(s,"key"); row["type"]=Attr(s,"type"); row["label"]=Attr(s,"label");
        int value=0;
        if (s->Attribute("default") && s->QueryIntAttribute("default",&value)!=TIXML_SUCCESS) a["invalid"]=true;
        row["default"]=value;
        row["options"]=J(Json::arrayValue);
        for (auto* c=s->FirstChildElement("Choice");c;c=c->NextSiblingElement("Choice")) {
            if (c->GetText()) row["options"].append(c->GetText());
            else a["invalid"]=true;
        }
        a["settings"].append(row);
    }
    for (auto* s=profiles?profiles->FirstChildElement("SubProfile"):nullptr;s;s=s->NextSiblingElement("SubProfile")) {
        J row;
        row["id"]=Attr(s,"id"); row["toggle"]=Attr(s,"active_when");
        a["subs"].append(row);
    }
    return Call("register",a).ok;
}
int GetModSetting(const std::string& mod,const std::string& key) {
    return Call("setting",ModArgs(mod,key)).json().asInt();
}
bool SetModSetting(const std::string& mod,const std::string& key,int value) {
    auto a=ModArgs(mod,key); a["value"]=value; return Publish("set_setting",a);
}
std::string GetData(const std::string& name,const std::string& mod,const std::string& sub) {
    auto a=ModArgs(mod,sub); a["name"]=name; return Call("data",a).text;
}
bool SetData(const std::string& name,const std::string& mod,const std::string& sub,const std::string& data) {
    auto a=ModArgs(mod,sub); a["name"]=name; a["value"]=data; return Call("set_data",a).ok;
}
std::string SettingsView(){return Call("settings",Context(true)).text;}
std::string View(const std::string& name){auto a=Context(true,true); a["name"]=name; return Call("view",a).text;}
bool Edit(const std::string& action,const std::string& name,const std::string& key,const std::string& value) {
    auto a=EditArgs(action,key,value); a["name"]=name;
    return action=="primary"?Call("edit",a).ok:Publish("edit",a);
}
void ResetLobby(){Call("reset");}
void SyncRoster() {
    if (!Net()->online_session) return;
    auto a=Context();
    auto& players=Net()->online_session->player_states;
    for (const auto& row:players) a["players"].append(Player(row.second));
    for (const auto& slot:Net()->GetLobbySlots()) a["slots"].append(slot.id);
    auto names=Call("sync",a).json();
    for (auto& row:players) {
        const auto key=std::to_string(row.first);
        if (names.isMember(key)) row.second.playername=names[key].asString();
    }
}
void SetGuestName(uint32_t id,const std::string& name){J a; a["id"]=id;a["name"]=name;Call("guest",a);}
void Swap(uint32_t first,uint32_t second){J a; a["id"]=first;a["other"]=second;Call("swap",a);}
void SaveSlots(J& slots) {
    auto mapped=Call("bindings").json();
    for (auto& row:slots["slots"]) {
        auto id=std::to_string(row["id"].asUInt());
        if (mapped.isMember(id)) row["profile"]=mapped[id];
    }
}
void LoadSlots(const J& slots){J a; a["slots"]=slots["slots"]; Call("load",a);}
J PublicState() {
    const bool waiting=Net()->LobbyWaiting();
    auto a=Context(waiting,waiting);
    a["waiting"]=waiting;
    if (Net()->online_session) for (const auto& row:Net()->online_session->player_states)
        a["occupied"].append(row.first);
    return Call("public",a).json();
}
void Rejected(uint32_t seat){J a; a["id"]=seat; Call("reject",a);}
void Receive(const J& state){J a; a["state"]=state; Call("receive",a);}
bool CanEdit(uint32_t id,uint32_t actor){return Call("can_edit",Permission(id,actor)).ok;}
bool CanAssignGuest(uint32_t id,uint32_t actor){return Call("can_assign",Permission(id,actor)).ok;}
std::string LobbyView(uint32_t id,uint32_t actor) {
    auto a=Context(true);
    a["permission"]=Permission(id,actor);
    a["id"]=id;
    return Call("lobby",a).text;
}
bool Change(uint32_t id,const std::string& action,const std::string& key,const std::string& value) {
    if (!Net()->IsHosting() || !Net()->online_session) return false;
    auto a=EditArgs(action,key,value);
    a["id"]=id;a["waiting"]=Net()->LobbyWaiting();
    if (Net()->online_session) for (const auto& row:Net()->online_session->player_states)
        a["occupied"].append(row.first);
    return Publish("change",a);
}
std::set<std::string> UpgradePool(bool& enabled) {
    auto a=Context(); if (Net()->IsHosting()) Members(a);
    const auto result=Call("pool",a).json();
    enabled=result["enabled"].asBool();
    std::set<std::string> pool;
    for (const auto& key:result["pool"]) pool.insert(key.asString());
    return pool;
}
std::string WeaponSkin(uint32_t slot,const std::string& category) {
    J a; a["id"]=slot;a["key"]=category; return Call("skin",a).text;
}
std::string Outfit(uint32_t slot,const std::string& species) {
    bool solo=Net()->SinglePlayerRun() && !Net()->IsActive();
    J a=solo?Context():J(); a["id"]=slot;a["key"]=species;a["solo"]=solo; return Call("outfit",a).text;
}
void Award(ClearKind kind,const std::string& run,unsigned completion,const std::vector<int>* winners) {
    if (!Net()->IsHosting()) return;
    auto a=Context();Members(a);
    a["kind"]=int(kind); a["run"]=run;a["completion"]=completion;
    if (winners) {
        a["winners"]=J(Json::arrayValue);
        for (int id:*winners) a["winners"].append(id);
    }
    Call("award",a);
}
} // namespace LocalProfiles
