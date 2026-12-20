"""Borrow game objects for native scene queries and the existing JSON transport."""
from hashlib import sha256

SOURCE = "Source/Online/player_sight.cpp"
_EXPECTED = "db915b0a2af58d5d52fe3812ecc29b61bb44de74a2cb9362770df3946359e214"

_BRIDGE = """\
struct LichSightSeat {
    int actor, peer;
    bool bot, active, all, share;
};
struct LichSightPair { int viewer, target; };
template <typename T>
struct LichSightSpan { const T *data; size_t len; };
template <typename T>
LichSightSpan<T> SightSpanOf(const std::vector<T>& v) { return {v.data(), v.size()}; }

extern "C" {
static int SightCommon(int actor) { return Online::Instance()->GetOriginalID(actor); }
static int SightAlive(int actor) { return Alive(Actor(actor)); }
static int SightTeam(int a, int b) {
    auto *first = Actor(a);
    auto *second = Actor(b);
    return first && second && first->ASOnSameTeam(second);
}
static int SightDuration(int viewer, bool recognition) {
    return PvPRules::Trait(viewer, recognition ? "recognition" : "memory");
}
static int SightMultiplier(int target, bool recognition) {
    return PvPRules::Trait(target, recognition ? "recognition_mult" : "memory_mult");
}
struct SightWorld {
    decltype(&SightCommon) common;
    decltype(&SightAlive) alive;
    decltype(&SightTeam) team;
    decltype(&SightDuration) duration;
    decltype(&SightMultiplier) multiplier;
};
static const SightWorld world{SightCommon, SightAlive, SightTeam, SightDuration, SightMultiplier};

static void SendView(void *context, size_t index, const LichSightPair *pairs, size_t count) {
    const auto& peer = (*static_cast<const std::vector<Peer> *>(context))[index];
    Json::Value message;
    message["action"] = "player_sight";
    message["rows"] = Json::Value(Json::arrayValue);
    for (size_t i = 0; i < count;) {
        Json::Value row(Json::arrayValue);
        const int viewer = pairs[i].viewer;
        row.append(viewer);
        do { row.append(pairs[i++].target); } while (i < count && pairs[i].viewer == viewer);
        message["rows"].append(row);
    }
    Online::Instance()->SendTo<OnlineMessages::LobbyControl>(peer.conn_id, Json::FastWriter().write(message));
}

void lich_sight_reset();
void lich_sight_forget(int, int, bool);
int lich_sight_due(float);
void lich_sight_bot(const SightWorld *, float, bool, int, int);
int lich_sight_seen(int, int);
void lich_sight_receive(LichSightSpan<LichSightPair>);
void lich_sight_scan(const SightWorld *, float, bool, LichSightSpan<LichSightSeat>, LichSightSpan<LichSightPair>);
void lich_sight_publish(const SightWorld *, float, bool, LichSightSpan<LichSightSeat>, LichSightSpan<int>,
                        void *, decltype(&SendView));
}
"""

_RESET = """\
}

void Reset() {
    state = State{};
    lich_sight_reset();
}

void Forget(int actor) {
    state.loadouts.erase(actor);
    state.health.erase(actor);
    const int common = SightCommon(actor);
    lich_sight_forget(actor, common, Online::Instance()->GetObjectID(common) == actor);
}

"""

_OBSERVE = """\
void ObserveBotTarget(int viewer, int target) {
    if (Online::Instance()->IsHosting())
        lich_sight_bot(&world, game_timer.game_time, PvPRules::Active(), viewer, target);
}

bool HasSeen(int viewer, int target) {
    return lich_sight_seen(SightCommon(viewer), SightCommon(target));
}

"""

_UPDATE = """\
void Update(SceneGraph* graph) {
    auto* net = Online::Instance();
    if (!graph || !net->IsActive() || net->LobbyWaiting() || net->LobbyBuild()) return;
    const float now = game_timer.game_time;
    if (!lich_sight_due(now)) return;
    const bool pvp = PvPRules::Active();
    std::vector<LichSightSeat> seats;
    std::vector<LichSightPair> reports;
    for (const auto& seat : net->GetPlayerStates()) {
        if (!seat.connected || seat.object_id < 0) continue;
        auto* viewer = Actor(seat.object_id);
        const bool active = Alive(viewer) && (!seat.is_bot || pvp || net->LobbyBotUsesPvP(seat.player_id));
        const bool all = active && pvp && PvPRules::Trait(seat.object_id, "see_all");
        const bool share = active && (pvp ? PvPRules::Trait(seat.object_id, "share") != 0
                                          : net->ModeSetting("shared_vision") != 0);
        seats.push_back({seat.object_id, seat.peer_id, seat.is_bot, active, all, share});
        if (!active) continue;
        if (seat.is_bot && !all && (!pvp || (viewer->ASHasVar("asleep") && viewer->ASGetBoolVar("asleep")))) continue;
        for (auto* obj : graph->movement_objects_) {
            auto* target = static_cast<MovementObject*>(obj);
            if (target == viewer || (!all && distance_squared(target->position, viewer->position) > (kRange + 1) * (kRange + 1)))
                continue;
            if (!Alive(target) || viewer->ASOnSameTeam(target) || (!all && !InView(*graph, *viewer, *target))) continue;
            reports.push_back({seat.object_id, target->GetID()});
        }
    }
    lich_sight_scan(&world, now, pvp, SightSpanOf(seats), SightSpanOf(reports));

    const bool reverse = pvp || net->ModeSetting("unseen_chokeholds") != 0;
    auto peers = net->GetPeers();
    std::vector<int> ids;
    for (const auto& peer : peers) ids.push_back(peer.peer_id);
    lich_sight_publish(&world, now, reverse, SightSpanOf(seats), SightSpanOf(ids), &peers, SendView);
}

void Receive(const Json::Value& rows) {
    if (!rows.isArray()) return;
    std::vector<LichSightPair> pairs;
    for (const auto& row : rows) {
        if (!row.isArray() || row.size() < 2 || !row[0].isInt()) return;
        for (Json::ArrayIndex i = 1; i < row.size(); ++i) {
            if (!row[i].isInt()) return;
            pairs.push_back({row[0].asInt(), row[i].asInt()});
        }
    }
    lich_sight_receive(SightSpanOf(pairs));
}

"""


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _EXPECTED:
        raise RuntimeError(f"{SOURCE} has changed. Check the Rust sight port before updating its digest.")

    def span(begin, end, replacement):
        nonlocal source
        left = source.index(begin)
        right = source.index(end, left)
        source = source[:left] + replacement + source[right:]

    span("constexpr float kRecognitionDelay", "struct Loadout", "constexpr float kRange = 34.f;\n")
    span("    // Only firsthand observations", "    std::map<int, Loadout>", "")
    span("    float next_scan = 0;", "} state;", "")
    span("float Delay(", "bool InView(", _BRIDGE + "\n")
    span("void Publish(", "bool Direct(", _RESET)
    span("void ObserveBotTarget(", "bool UnawareOf(", _OBSERVE)
    span("void Update(SceneGraph*", "namespace {\nbool Objective(", _UPDATE)
    return source
