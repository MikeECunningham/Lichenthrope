// SPDX-License-Identifier: Apache-2.0
// Borrowed snapshots never expose C++ container or PlayerState layouts.
static_assert(LobbyAuthority::kMaxSlots == 4096 && LobbyAuthority::InvalidPlayer == UINT32_MAX, "slot limits changed");
static_assert(int(BotAIStyle::Lobby)==0 && int(BotAIStyle::Mode)==1 && int(BotAIStyle::PvP)==3 &&
              int(BotDifficulty::Lobby)==0 && int(BotDifficulty::Casual)==2 && int(BotDifficulty::Expert)==4, "bot schema changed");
using SlotMap = std::map<PlayerID, LobbySlot>;
using PlayerMap = std::map<PlayerID, PlayerState>;
template<class T> struct LobbySpan {
    const T* ptr;
    size_t len;
    LobbySpan(const std::vector<T>& data) : ptr(data.data()), len(data.size()) {}
};
struct LobbyText {
    const char* ptr;
    size_t len;
    LobbyText(const std::string& s) : ptr(s.data()), len(s.size()) {}
    std::string str() const { return len ? std::string(ptr, len) : std::string(); }
};
struct LobbySink { void* ctx; void (*emit)(void*, LobbyText); };
LobbySink StringSink(std::string& text) {
    return { &text, [](void* p, LobbyText v) { *static_cast<std::string*>(p) = v.str(); } };
}
struct LobbySeat {
    PlayerID id;
    uint32_t local;
    int team, object, screen;
    PeerID peer;
    bool bot, connected, leader;
    LobbyText name;
};
struct SlotView {
    PlayerID id;
    uint32_t order;
    int team, next_team, difficulty, style;
    bool reserved, bot;
    LobbyText uid, name;
};
struct SlotMeta {
    PlayerID host, next;
    int style;
    bool automatic, late;
};
struct LobbyRoster { LobbySpan<SlotView> slots; LobbySpan<LobbySeat> players; };
struct Roles {
    PlayerID host, leaders[256];
    explicit Roles(const LobbyAuthority::State& authority) : host(authority.host) {
        std::fill_n(leaders, 256, LobbyAuthority::InvalidPlayer);
        for (const auto& row : authority.leaders) leaders[row.first] = row.second;
    }
    void apply(LobbyAuthority::State& authority) const {
        authority.host = host;
        authority.leaders.clear();
        for (int i = 0; i < 256; ++i)
            if (leaders[i] != LobbyAuthority::InvalidPlayer) authority.leaders[PeerID(i)] = leaders[i];
    }
};
struct JoinRequest {
    LobbySpan<LobbyText> names;
    LobbySpan<int> screens;
    PeerID peer;
    bool waiting, late, automatic, arena;
    int default_team;
};
struct MemberInfo {
    PlayerID id;
    PeerID peer;
    bool human, bot, open, leader, host;
};
struct AccessInfo {
    MemberInfo actor, target;
    bool active, waiting, migrating, host_teams, team_mode;
    int team_change;
};
enum Permission { PromoteHost, PromoteLeader, RenameMember, RemoveMember, SetTeam };
using EmitSlot = void (*)(void*, const SlotView*, PlayerID);

extern "C" {
void lich_lobby_name(LobbyText, unsigned, LobbySink);
void lich_lobby_uid(PlayerID, LobbySink);
int lich_lobby_team_limit(LobbySpan<SlotView>);
int lich_lobby_decode(LobbyText, PlayerID*, void*, EmitSlot);
int lich_lobby_accepts(LobbyText, size_t);
int lich_lobby_stage(LobbyText, LobbyRoster, Roles*, PlayerID*, void*, EmitSlot);
void lich_lobby_save(LobbyRoster, SlotMeta, LobbySink);
void lich_lobby_sync(LobbyRoster, SlotMeta, bool, void*, EmitSlot);
void lich_lobby_authority(LobbySpan<LobbySeat>, Roles*, PlayerID*, ObjectID*, bool, bool, int);
int lich_lobby_join(LobbyRoster, const JoinRequest*, PlayerID*, void*, void (*)(void*,PlayerID,uint32_t,int,int,LobbyText));
int lich_lobby_local_join(LobbyRoster, bool, bool, bool, bool, bool);
PlayerID lich_lobby_new_slot(LobbyRoster, PlayerID*);
void lich_lobby_bot_name(LobbySpan<LobbySeat>, LobbySink);
void lich_lobby_avatar_order(LobbySpan<LobbySeat>, PeerID, PlayerID, void*, void (*)(void*, PlayerID));
int lich_lobby_choose_avatar(LobbySpan<ObjectID>, bool, ObjectID);
void lich_lobby_counts(LobbyRoster, unsigned*, unsigned*);
int lich_lobby_allowed(const AccessInfo*, int);
int lich_lobby_menu(int, PlayerID, PlayerID, bool, bool);
int lich_lobby_style(bool, int, int, bool);
float lich_lobby_difficulty(int, const double*, float);
void lich_lobby_color(int, float*);
int lich_lobby_teams(LobbyText, LobbyText, bool, bool, bool, bool, bool);
int lich_lobby_assigned_team(LobbyText, int, int, bool, bool, int);
int lich_lobby_respawn(bool, bool, int, bool, bool*);
int lich_lobby_screen(LobbySpan<LobbySeat>, PlayerID, PeerID, int, PlayerID*, int*);
int lich_lobby_swap(PlayerID, PlayerID, bool, bool, Roles*);
}

struct RosterSnapshot {
    std::vector<SlotView> slots;
    std::vector<LobbySeat> players;
    explicit RosterSnapshot(const OnlineSession* session, const SlotMap* definitions = nullptr, const LobbyAuthority::State* roles = nullptr) {
        if (definitions) {
            slots.reserve(definitions->size());
            for (const auto& item : *definitions) {
                const auto& s = item.second;
                slots.push_back({item.first,s.order,s.team,s.next_team,int(s.bot_difficulty),int(s.bot_ai),s.team_reserved,s.is_bot,s.uid,s.name});
            }
        }
        if (!session) return;
        players.reserve(session->player_states.size());
        for (const auto& item : session->player_states) {
            const auto& p = item.second;
            bool leader = roles && roles->leaders.count(p.peer_id) && roles->leaders.at(p.peer_id) == item.first;
            players.push_back({item.first,p.local_index,p.team,p.object_id,p.screen,p.peer_id,p.is_bot,p.connected,leader,p.playername});
        }
    }
    LobbyRoster view() const { return {slots,players}; }
};

MemberInfo Member(const OnlineSession* session, const SlotMap& slots, const LobbyAuthority::State& roles, PlayerID id) {
    MemberInfo info{id,255,false,false,false,false,id==roles.host && id!=LobbyAuthority::InvalidPlayer};
    if (!session) return info;
    const auto it = session->player_states.find(id);
    if (it == session->player_states.end()) {
        info.open = slots.count(id) != 0;
        return info;
    }
    info.peer = it->second.peer_id;
    info.bot = it->second.is_bot;
    info.human = !info.bot;
    info.leader = info.human && roles.leaders.count(info.peer) && roles.leaders.at(info.peer)==id;
    return info;
}
bool Allowed(Permission action, const OnlineSession* session, const SlotMap& slots, const LobbyAuthority::State& roles,
             PlayerID actor, PlayerID target, bool active, bool waiting, bool migrating,
             bool host_teams = false, bool team_mode = false, int team_change = -1) {
    if (!session) return false;
    const AccessInfo info{Member(session,slots,roles,actor),Member(session,slots,roles,target),
                          active,waiting,migrating,host_teams,team_mode,team_change};
    return lich_lobby_allowed(&info,int(action));
}

std::string NameOrDefault(const std::string& name, unsigned index) {
    std::string result;
    lich_lobby_name(name,index,StringSink(result));
    return result;
}
std::string NewSlotUID(PlayerID id) {
    std::string result;
    lich_lobby_uid(id,StringSink(result));
    return result;
}
int TeamChoiceLimit(const SlotMap& slots) {
    return lich_lobby_team_limit(RosterSnapshot(nullptr,&slots).slots);
}
void SetSlot(LobbySlot& slot, const SlotView& v) {
    slot.id = v.id;
    slot.order = v.order;
    slot.uid = v.uid.str();
    slot.name = v.name.str();
    slot.team = v.team;
    slot.next_team = v.next_team;
    slot.is_bot = v.bot;
    slot.team_reserved = v.reserved;
    slot.bot_difficulty = BotDifficulty(v.difficulty);
    slot.bot_ai = BotAIStyle(v.style);
}
void PutSlot(void* ctx, const SlotView* v, PlayerID) {
    SetSlot((*static_cast<SlotMap*>(ctx))[v->id], *v);
}
bool DecodeSlotDefinitions(const Json::Value& data, SlotMap& slots, PlayerID& next) {
    return lich_lobby_decode(Encode(data),&next,&slots,PutSlot);
}
struct StagedLobby {
    const OnlineSession& current;
    SlotMap& slots;
    PlayerMap& players;
};
void PutStaged(void* ctx, const SlotView* v, PlayerID owner) {
    auto& plan = *static_cast<StagedLobby*>(ctx);
    auto& slot = plan.slots[v->id];
    SetSlot(slot,*v);
    if (!slot.is_bot && owner == LobbyAuthority::InvalidPlayer) return;
    PlayerState& player = plan.players[slot.id];
    if (slot.is_bot) {
        player.is_bot = true;
        player.playername = slot.name;
        player.peer_id = 255;
        player.local_index = UINT32_MAX;
        player.screen = 0;
        player.controller_id = player.camera_id = -1;
    } else {
        player = plan.current.player_states.at(owner);
    }
    player.player_id = slot.id;
    player.team = slot.team;
    player.object_id = -1;
}
