// SPDX-License-Identifier: Apache-2.0
#include <memory>
#include <JSON/json.h>

namespace PvPRules {
namespace {
using std::string;
static_assert(CharacterRaces::Count == 5 && CharacterRaces::Rabbit == 1 && CharacterRaces::Wolf == 4,
              "Competitive option order must follow the playable race list");
struct Text {
    const char* ptr;
    size_t len;
    Text(const string& s) : ptr(s.data()), len(s.size()) {}
    string str() const { return len ? string(ptr, len) : string(); }
};
struct OptionView {
    Text key, label, path, help;
    const Text* choices;
    size_t len;
    int normal;
};
extern "C" {
void* lich_schema_new(Text, Text, void*, void (*)(void*, const OptionView*));
void lich_schema_drop(void*);
int lich_schema_find(const void*, Text);
int lich_schema_choice(const void*, Text, int);
int lich_schema_rule(const void*, Text, bool, bool, int (*)(Text, bool));
void lich_schema_title(Text, void*, void (*)(void*, Text));
int lich_schema_known(Text);
}

// The installed catalog and mod definitions are native handles. Snapshot
// them once when building a menu. Invalidation discards both representations.
string Catalog() {
    Json::Value out(Json::objectValue);
    int index = 0;
    for (const auto& cat : WeaponCategories::Catalog()) {
        ++index;
        if (!cat.shop || cat.skins.empty()) continue;
        Json::Value row;
        row["index"] = index;
        row["label"] = cat.label;
        row["belt"] = cat.can_sheathe;
        out["items"].append(row);
    }
    for (const auto* mod : ModLoading::Instance().GetMods()) {
        if (!mod->IsActive()) continue;
        for (const auto& field : mod->session.lobby_settings) {
            if (!field.trait || field.IsSeed() || field.all_mode_choices > field.choices.size()) continue;
            Json::Value row;
            row["key"] = field.key;
            row["label"] = field.label;
            row["path"] = field.path;
            row["help"] = field.description;
            row["modes"] = field.modes;
            row["default"] = field.default_value;
            for (size_t i = 0; i < field.all_mode_choices; ++i) row["choices"].append(field.choices[i]);
            out["traits"].append(row);
        }
    }
    return Json::FastWriter().write(out);
}

struct Cache {
    string mode;
    std::vector<Option> fields;
    std::unique_ptr<void, decltype(&lich_schema_drop)> schema{nullptr, lich_schema_drop};
};
std::map<string, Cache> forms;
void Append(void* ptr, const OptionView* value) {
    auto& form = *static_cast<Cache*>(ptr);
    Option field;
    field.key = value->key.str();
    field.label = value->label.str();
    field.path = value->path.str();
    field.description = value->help.str();
    field.modes = form.mode;
    field.default_value = value->normal;
    field.all_mode_choices = value->len;
    field.choices.reserve(value->len);
    for (size_t i = 0; i < value->len; ++i) field.choices.push_back(value->choices[i].str());
    form.fields.push_back(std::move(field));
}
Cache& Form(const string& mode) {
    auto& form = forms[mode];
    if (!form.schema && IsMode(mode)) {
        form.mode = mode;
        form.schema.reset(lich_schema_new(mode, Catalog(), &form, Append));
    }
    return form;
}
int Selection(Text field, bool legacy) {
    auto* net = Online::Instance();
    if (legacy) return net->ModeSetting(field.str());
    const auto settings = net->mode_settings_.find(net->LobbyMode());
    if (settings == net->mode_settings_.end()) return -1;
    auto it = settings->second.find(field.str());
    return it == settings->second.end() ? -1 : it->second;
}
}
bool IsMode(const string& id) { return lich_schema_known(id); }
bool Active() {
    auto* net = Online::Instance();
    return net->IsActive() && net->IsCompetitive() && !net->LobbyBuild();
}
string Title(const string& id) {
    string title;
    lich_schema_title(id, &title, [](void* p, Text text) { *static_cast<string*>(p) = text.str(); });
    return title;
}
void Invalidate() { forms.clear(); }
const std::vector<Option>& Fields(const string& mode) { return Form(mode).fields; }
const Option* Find(const string& key) {
    if (key.compare(0,4,"pvp.")) return nullptr;
    auto end = key.find('.',4);
    if (end == string::npos) return nullptr;
    const string mode = key.substr(4,end-4);
    if (!IsMode(mode)) return nullptr;
    auto& form = Form(mode);
    int i = lich_schema_find(form.schema.get(), key.substr(end+1));
    return i < 0 ? nullptr : &form.fields.at(size_t(i));
}
int Index(const string& mode, const string& key, int value) {
    auto& form = Form(mode);
    return form.schema ? lich_schema_choice(form.schema.get(), key, value) : -1;
}
int Rule(const string& key) {
    auto* net = Online::Instance();
    const string& mode = net->LobbyMode();
    if (!IsMode(mode)) return 0;
    auto& form = Form(mode);
    return lich_schema_rule(form.schema.get(), key, net->IsDeathmatch(), net->IsCTF(), Selection);
}
