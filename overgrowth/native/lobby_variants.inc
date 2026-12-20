// SPDX-License-Identifier: Apache-2.0
#include <memory>
namespace PvPRules {
namespace {
using std::string;
struct Text {
    const char* data;
    size_t size;
    Text(const string& s) : data(s.data()), size(s.size()) {}
    string str() const { return size ? string(data,size) : string(); }
};
struct Sink {
    void* ctx;
    void (*emit)(void*, Text);
    void put(const string& value) const { emit(ctx, value); }
};
Sink StringOut(string& dest) {
    return {&dest, [](void* ctx, Text value) { *static_cast<string*>(ctx) = value.str(); }};
}
extern "C" {
void* lich_variants_new(Text);
void lich_variants_delete_lib(void*);
int lich_variants_editable(bool, bool, bool, bool, bool, Text);
int lich_variants_count(Text);
void lich_variants_list(void*, Text, bool, Sink);
void lich_variants_selected(Text, Text, bool, Sink);
void lich_variants_description(void*, Text, Text, bool, Text, Text, Sink);
int lich_variants_custom(void*, Text, Text);
int lich_variants_save(void*, Text, Text, Text, Text);
int lich_variants_remove(void*, Text, Text);
int lich_variants_prepare(void*, Text, Text, int (*)(Text, Text, int), int (*)(Text), Sink);
void lich_variants_map_name(Text, Sink);
void lich_variants_parent(Text, Text, void (*)(Text, Sink), Sink);
}
void* Library() {
    static std::unique_ptr<void, decltype(&lich_variants_delete_lib)> library(
        lich_variants_new(string(GetWritePath(CoreGameModID))), lich_variants_delete_lib);
    return library.get();
}
Online* Net() { return Online::Instance(); }
string Mode() { return Net()->ModeSettingsKey(); }
bool Host() { return Net()->IsHosting() || Net()->SinglePlayerSetup(); }
bool Editable() {
    auto* net = Net();
    return lich_variants_editable(net->SinglePlayerSetup(), net->IsHosting(), net->LobbyWaiting(),
                                  net->LobbyMigrationBusy(), net->IsLobbyHost(net->LocalLobbyLeaderPlayerID()), Mode());
}
void Select(const string& name) {
    Net()->lobby_variants_[Mode()] = {name, IsCustom(name) ? Description(Mode(), name) : ""};
    Net()->BroadcastLobby();
}
int Choice(Text mode, Text key, int value) { return Index(mode.str(), key.str(), value); }
int Category(Text key) {
    const auto id = key.str();
    int i = 0;
    for (const auto& item : WeaponCategories::Catalog()) {
        ++i;
        if (item.id == id) return i;
    }
    return 0;
}
}
int BuiltinCount(const string& mode) { return lich_variants_count(mode.empty() ? Mode() : mode); }
std::vector<string> Variants(const string& mode) {
    std::vector<string> names;
    lich_variants_list(Library(), mode.empty() ? Mode() : mode, Host(),
        {&names, [](void* p, Text name){ static_cast<std::vector<string>*>(p)->push_back(name.str()); }});
    return names;
}
string Description(const string& id, const string& requested) {
    const auto mode = id.empty() ? Mode() : id;
    const auto& chosen = Net()->lobby_variants_;
    auto it = chosen.find(mode);
    string result;
    lich_variants_description(Library(), mode, requested, Host(), it == chosen.end() ? "" : it->second.name,
                              it == chosen.end() ? "" : it->second.description, StringOut(result));
    return result;
}
string Selected() {
    const auto mode = Mode();
    const auto& chosen = Net()->lobby_variants_;
    auto it = chosen.find(mode);
    string result;
    lich_variants_selected(mode, it == chosen.end() ? "" : it->second.name, it != chosen.end(), StringOut(result));
    return result;
}
bool IsCustom(const string& name) { return lich_variants_custom(Library(), Mode(), name); }
bool Apply(const string& requested) {
    if (!Editable()) return false;
    const auto mode = Mode();
    string data;
    if (!lich_variants_prepare(Library(), mode, requested, Choice, Category, StringOut(data))) return false;
    Json::Value change;
    if (!Json::Reader().parse(data, change, false)) return false;
    const auto& settings = change["settings"];
    if (change["custom"].asBool()) {
        Json::Value group;
        group[mode] = settings;
        if (!Net()->ReceiveLobbyModeSettings(group, true)) return false;
        if (!IsMode(mode) && !RestoreMatchOptions(change["match"])) return false;
    }
    Options next;
    for (const auto& key : settings.getMemberNames()) next[key] = settings[key].asInt();
    Net()->mode_settings_[mode].swap(next);
    Net()->InitializeLobbySeeds();
    Select(change["name"].asString());
    return true;
}
bool Save(const string& name) { return SaveWithDescription(name, Description(Mode(), name)); }
bool SaveWithDescription(const string& name, const string& description) {
    if (!Editable()) return false;
    const auto mode = Mode();
    Json::Value options(Json::objectValue);
    for (const auto& setting : Net()->mode_settings_[mode]) options[setting.first] = setting.second;
    if (!IsMode(mode)) options["@match"] = CaptureMatchOptions();
    if (!lich_variants_save(Library(), mode, name, description, Json::FastWriter().write(options))) return false;
    Select(name);
    return true;
}
bool Delete(const string& name) {
    if (!Editable() || !lich_variants_remove(Library(), Mode(), name)) return false;
    if (Selected() == name) Select("Custom");
    return true;
}
string MapName(const string& path) {
    string name;
    lich_variants_map_name(path, StringOut(name));
    return name;
}
string MapParent(const string& path) {
    string parent;
    lich_variants_parent(string(GetWritePath(CoreGameModID)), path, [](Text xml, Sink decoded) {
        TiXmlDocument doc;
        const auto data = xml.str();
        doc.Parse(data.c_str());
        auto* element = doc.FirstChildElement("VariantOf");
        if (element && element->GetText()) decoded.put(element->GetText());
    }, StringOut(parent));
    return parent;
}
}
