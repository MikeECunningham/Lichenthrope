// Adapted from Overgrowth Online, Source/Online/online.cpp.
// Copyright 2022 Wolfire Games LLC. Modified by Overgrowth Online (crxhvrd).
// SPDX-License-Identifier: Apache-2.0
namespace {
struct CheckpointPlan;
struct CheckpointPlayer {
    ObjectID id;
    vec3 position, facing;
    float scale;
    bool main_team, bot, avatar, awake;
};
struct CheckpointBody {
    ObjectID id;
    vec3 position;
    float scale;
};
struct CheckpointPlacement {
    ObjectID member, anchor;
    vec3 position, facing;
};
struct CheckpointScene {
    Online* online;
    SceneGraph* graph;
    bool (*safe)(Online*, const vec3&, const vec3&, int, vec3&, ObjectID);
    bool (*blocked)(SceneGraph*, const vec3&, const vec3&);
};
static_assert(sizeof(vec3) == 3 * sizeof(float) && sizeof(CheckpointPlayer) == 36 &&
              sizeof(CheckpointBody) == 20 && sizeof(CheckpointPlacement) == 32, "regroup ABI changed");
}  // namespace

extern "C" {
    CheckpointPlan* lich_regroup_new();
    void lich_regroup_free(CheckpointPlan*);
    void lich_regroup_reset(CheckpointPlan*, bool);
    bool lich_regroup_pending(const CheckpointPlan*);
    void lich_regroup_begin(CheckpointPlan*, ObjectID, const CheckpointPlayer*, size_t);
    bool lich_regroup_due(CheckpointPlan*, double, bool, SceneGraph*, bool (*)(SceneGraph*, ObjectID));
    size_t lich_regroup_plan(CheckpointPlan*, const CheckpointScene&, const CheckpointPlayer*, size_t,
                             const CheckpointBody*, size_t, CheckpointPlacement*);
}

// Online::Instance() is the engine singleton. Keep the Rust allocation beside
// it without changing Online's class layout in any other translation unit.
static CheckpointPlan* CheckpointParty() {
    static std::unique_ptr<CheckpointPlan, decltype(&lich_regroup_free)> plan(lich_regroup_new(), lich_regroup_free);
    return plan.get();
}

static bool AvatarUp(SceneGraph*, ObjectID);

static std::vector<CheckpointPlayer> CheckpointPlayers(Online* online, SceneGraph* graph) {
    std::vector<CheckpointPlayer> result;
    for (const auto& player : online->GetPlayerStates()) {
        const ObjectID id = player.object_id;
        Object* object = graph && id >= 0 ? graph->GetObjectFromID(id) : nullptr;
        auto* actor = object && object->GetType() == _movement_object ? static_cast<MovementObject*>(object) : nullptr;
        if (actor && !actor->rigged_object()) actor = nullptr;
        result.push_back({id, actor ? actor->position : vec3(), actor ? actor->GetFacing() : vec3(),
                          actor ? actor->rigged_object()->GetCharScale() : 0.0f,
                          online->CampaignPlayerOnMainTeam(player.player_id), player.is_bot,
                          actor && online->IsPlayerCharacter(id) && online->CampaignCharacterOnMainTeam(id),
                          actor && AvatarUp(graph, id)});
    }
    return result;
}

void Online::CoopResetRegroup(SceneGraph* sg) {
    auto* plan = CheckpointParty();
    if (!lich_regroup_pending(plan) || !IsHosting() || !host_started_level || !sg || !sg->level) return;
    if (!lich_regroup_due(plan, OnlineClockMs(), !sg->bullet_world_ || coop_cutscene || sg->level->DialogueCameraControl(), sg, AvatarUp)) return;
    const auto players = CheckpointPlayers(this, sg);
    std::vector<CheckpointBody> bodies;
    for (Object* object : sg->movement_objects_) {
        auto* actor = static_cast<MovementObject*>(object);
        if (actor->enabled_ && actor->rigged_object()) bodies.push_back({actor->GetID(), actor->position, actor->rigged_object()->GetCharScale()});
    }
    CheckpointScene scene{this, sg,
        [](Online* online, const vec3& base, const vec3& facing, int index, vec3& spot, ObjectID anchor) {
            return online->FindSafeSpot(base, facing, index, &spot, anchor);
        },
        [](SceneGraph* graph, const vec3& from, const vec3& to) {
            return graph->bullet_world_->CheckRayCollision(from, to) != nullptr;
        }};
    std::vector<CheckpointPlacement> moves(players.size());
    const size_t count = lich_regroup_plan(plan, scene, players.data(), players.size(),
                                           bodies.data(), bodies.size(), moves.data());
    for (size_t i = 0; i < count; ++i) {
        const auto& move = moves[i];
        PlaceAvatar(move.member, move.position, move.facing, move.anchor);
        LOGI << "Overgrowth Online: checkpoint regroup, player character " << move.member << " beside " << move.anchor << std::endl;
    }
}
