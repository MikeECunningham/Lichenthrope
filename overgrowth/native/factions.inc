// Adapted from Overgrowth Online, Source/Online/campaign_factions.cpp.
// SPDX-License-Identifier: Apache-2.0
namespace {
struct CampaignText {
    const char* ptr;
    size_t len;
    CampaignText() : ptr(nullptr), len(0) {}
    CampaignText(const std::string& value) : ptr(value.data()), len(value.size()) {}
};
struct CampaignProfiles {
    const CampaignText* data;
    size_t count;
    CampaignProfiles(const std::vector<CampaignText>& values) : data(values.data()), count(values.size()) {}
};
struct CampaignOutput {
    void* target;
    void (*write)(void*, const char*, size_t);
    CampaignOutput(std::string& text) : target(&text), write([](void* out, const char* ptr, size_t len) {
        if (len) static_cast<std::string*>(out)->assign(ptr, len);
        else static_cast<std::string*>(out)->clear();
    }) {}
    CampaignOutput(std::vector<std::string>& values) : target(&values), write([](void* out, const char* ptr, size_t len) {
        static_cast<std::vector<std::string>*>(out)->emplace_back(ptr, len);
    }) {}
};
struct CampaignRoster {
    const Online* online;
    uint32_t story;
    bool (*lookup)(const Online*, uint32_t, bool, int&);
    CampaignRoster(const Online* owner, uint32_t id)
        : online(owner), story(id), lookup([](const Online* o, uint32_t player, bool humans_only, int& team) {
            if (!o->online_session) return false;
            const auto& players = o->online_session->player_states;
            const auto found = players.find(player);
            if (found == players.end() || (humans_only && found->second.is_bot)) return false;
            team = found->second.team;
            return true;
        }) {}
};
struct CampaignScene {
    const SceneGraph* graph;
    CampaignText level;
    bool client, host, loaded;
};
struct CampaignDiscovery {
    CampaignFactionState* replacement;
    bool scan, need_main;
};
}  // namespace

// The session keeps its existing shared_ptr. The opaque state and its strings
// are allocated and released by the same Rust module.
extern "C" {
    void lich_factions_free(CampaignFactionState*);
    int lich_faction_team(const CampaignFactionState*, CampaignText, const CampaignRoster&);
    uint32_t lich_faction_player(const CampaignFactionState*, CampaignText, uint32_t);
    bool lich_faction_member(const CampaignFactionState*, CampaignText, const CampaignRoster&, uint32_t, bool);
    CampaignDiscovery lich_faction_refresh(CampaignFactionState*, const CampaignScene&, const CampaignRoster&,
                                           CampaignText, bool);
    void lich_faction_discover(CampaignFactionState*, CampaignText, const CampaignProfiles&);
    CampaignFactionState* lich_faction_receive(const SceneGraph*, CampaignText, CampaignText, const CampaignProfiles&,
                                             CampaignText, int, uint32_t);
    void lich_faction_main(const CampaignFactionState*, CampaignText, const CampaignOutput&);
    void lich_faction_prefix(const CampaignFactionState*, CampaignText, const CampaignOutput&);
    void lich_faction_enemies(const CampaignFactionState*, CampaignText, const CampaignOutput&);
    void lich_faction_assignment(const CampaignFactionState*, CampaignText, const SceneGraph*, bool,
                                 int, int, int*, size_t, const CampaignOutput&);
}

int Online::CampaignMainLobbyTeam() const {
    return lich_faction_team(campaign_faction_state.get(), level_name, {this, campaign_main_player_id_});
}
uint32_t Online::CampaignFactionAnchorPlayer() const {
    return lich_faction_player(campaign_faction_state.get(), level_name, campaign_main_player_id_);
}
bool Online::CampaignPlayerOnMainTeam(PlayerID player) const {
    return lich_faction_member(campaign_faction_state.get(), level_name, {this, campaign_main_player_id_},
                              player, lobby_force_teams_);
}
void Online::ResetCampaignFactions() { campaign_faction_state.reset(); }

void Online::RefreshCampaignFactions(const std::string& tags, bool known) {
    if (!online_session) return;
    Engine* engine = Engine::Instance();
    SceneGraph* graph = engine->GetSceneGraph();
    const CampaignScene scene{graph, level_name, IsClient(), IsHosting(), !loading && engine->IsLevelLoaded()};
    const auto plan = lich_faction_refresh(campaign_faction_state.get(), scene,
                                          {this, campaign_main_player_id_}, tags, known);
    if (plan.replacement) campaign_faction_state.reset(plan.replacement, lich_factions_free);
    if (!plan.scan || !CoopCampaign()) return;

    CampaignText main_tags;
    if (plan.need_main) {
        Object* main = graph->GetObjectFromID(CampaignMainAvatarID());
        if (!main || main->GetType() != _movement_object) {
            main = nullptr;
            for (Object* object : graph->movement_objects_) {
                auto* actor = static_cast<MovementObject*>(object);
                if (actor->is_player && !actor->created_on_the_fly) { main = actor; break; }
            }
        }
        if (!main) return;
        const auto* params = main->GetScriptParams();
        if (params->HasParam("Teams")) main_tags = CampaignText(params->GetStringVal("Teams"));
    }
    std::vector<CampaignText> authored;
    for (Object* object : graph->movement_objects_) {
        auto* actor = static_cast<MovementObject*>(object);
        const auto* params = actor->GetScriptParams();
        if (actor->is_player || actor->controlled || actor->created_on_the_fly || IsPlayerCharacter(actor->GetID()) ||
            params->HasParam("Campaign Scaling Source") || !params->HasParam("Teams")) continue;
        authored.emplace_back(params->GetStringVal("Teams"));
    }
    lich_faction_discover(campaign_faction_state.get(), main_tags, authored);
    BroadcastLobby();
}

static std::string CampaignAssignment(const Online& online, int team, bool label, const SceneGraph* graph) {
    std::vector<int> occupied;
    if (online.online_session) {
        for (const auto& entry : online.online_session->player_states) occupied.push_back(entry.second.team);
    }
    std::string text;
    lich_faction_assignment(online.campaign_faction_state.get(), online.level_name, graph, label,
                            online.CampaignMainLobbyTeam(), team, occupied.data(), occupied.size(), text);
    return text;
}
std::string Online::CampaignTeamTags(int team) const {
    return CampaignAssignment(*this, team, false, nullptr);
}
std::string Online::CampaignTeamAffiliation(int team) const {
    if (!lobby_force_teams_ || !campaign_faction_state || !Engine::Instance()->IsLevelLoaded()) return "";
    return CampaignAssignment(*this, team, true, Engine::Instance()->GetSceneGraph());
}
std::string Online::CampaignFactionMainTags() const {
    std::string text;
    lich_faction_main(campaign_faction_state.get(), level_name, text);
    return text;
}
std::vector<std::string> Online::CampaignEnemyFactionProfiles() const {
    std::vector<std::string> profiles;
    lich_faction_enemies(campaign_faction_state.get(), level_name, profiles);
    return profiles;
}
std::string Online::CampaignFactionPrefix() const {
    std::string text;
    lich_faction_prefix(campaign_faction_state.get(), level_name, text);
    return text;
}
void Online::ReceiveCampaignFactions(const std::string& level, const std::string& main_tags,
                                    const std::vector<std::string>& profiles, const std::string& prefix,
                                    int main_team, uint32_t anchor_player) {
    if (!IsClient() || profiles.size() > 256) return;
    std::vector<CampaignText> borrowed(profiles.begin(), profiles.end());
    auto* state = lich_faction_receive(Engine::Instance()->GetSceneGraph(), level, main_tags,
                                       borrowed, prefix, main_team, anchor_player);
    if (state) campaign_faction_state.reset(state, lich_factions_free);
}
