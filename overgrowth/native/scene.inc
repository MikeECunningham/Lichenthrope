// SceneGraph::Update bindings. Copyright 2022 Wolfire Games LLC, Apache-2.0.
using LichPose = SceneGraph::PosingCharacter;
static_assert(sizeof(void*) == 8 && sizeof(LichPose) == 24 &&
              offsetof(LichPose, rigged) == 16, "scene.rs pose ABI");
extern "C" {
void lich_scene_step(SceneGraph*, float, float, int, void(*)(SceneGraph*));
void lich_reset(SceneGraph* s) {
    Level::CollisionPtrMap blank;
    s->level->HandleCollisions(blank, *s);
    s->SendMessageToAllObjects(OBJECT_MSG::RESET);
    s->level->Message("post_reset");
}
void lich_coop_cutscene(SceneGraph* s) { Online::Instance()->CoopCutsceneUpdate(s); }
void lich_dynamics(SceneGraph* s, float dt) {
    PROFILER_ZONE(g_profiler_ctx, "Bullet world update");
    s->bullet_world_->Update(dt);
}
void lich_plants(SceneGraph* s, float dt) {
    PROFILER_ZONE(g_profiler_ctx, "Plant world update");
    s->plant_bullet_world_->Update(dt);
}
void lich_contacts(SceneGraph* s) {
    s->level->HandleCollisions(s->abstract_bullet_world_->GetCollisions(), *s);
}
bool lich_fixed_simulation();
int lich_pose_jobs() {
    static const bool enabled = !config.HasKey("pose_jobs") || config["pose_jobs"].toBool();
    return lich_fixed_simulation() || (enabled && Jobs::WorkerCount() > 0);
}
Object* lich_update_object_at(SceneGraph* s, size_t i) {
    return i < size_t(s->num_update_objects) ? s->update_objects_[i] : nullptr;
}
MovementObject* lich_as_movement(Object* o) {
    return o->GetType() == _movement_object ? static_cast<MovementObject*>(o) : nullptr;
}
RiggedObject* lich_twist_candidate(MovementObject* mo) {
    auto* r = mo->rigged_object();
    return r && !mo->network_proxy && !r->animated && !r->first_ragdoll_frame ? r : nullptr;
}
void lich_twist_batch(RiggedObject* const* rigs, size_t count) {
    PROFILER_ZONE(g_profiler_ctx, "Ragdoll twist bones");
    Jobs::ParallelFor(int(count), 2, [&](int first, int end) {
        for (int i = first; i < end; ++i) rigs[i]->UpdateRagdollTwistAhead();
    });
}
void lich_object_tick(Object* o, float dt) { o->ReceiveObjectMessage(OBJECT_MSG::UPDATE, dt); }
int lich_before_pose(MovementObject* mo, float dt, LichPose* output) {
    bool due = mo->UpdateBeforePose(dt);
    if (due) *output = {mo, mo->GetID(), mo->rigged_object()};
    mo->walltime_last_update = game_timer.GetWallTime();
    return due;
}
int lich_pose_status(SceneGraph* s, const LichPose* p) {
    if (!s->DoesObjectWithIdExist(p->id) || s->GetObjectFromID(p->id) != p->mo) return 0;
    return p->mo->rigged_object() == p->rigged ? 2 : 1;
}
void lich_pose_batch(const LichPose* jobs, size_t count) {
    PROFILER_ZONE(g_profiler_ctx, "Character poses");
    Jobs::ParallelFor(int(count), 1, [&](int first, int end) {
        for (int i = first; i < end; ++i) if (jobs[i].rigged) jobs[i].rigged->ComputePose();
    });
}
void lich_after_pose(MovementObject* mo, float dt) { mo->UpdateAfterPose(dt); }
size_t lich_scene_count(SceneGraph* s) { return s->objects_.size(); }
void lich_sanity(SceneGraph* s, unsigned index) {
    auto state = s->objects_[index]->GetSanity();
    ObjectSanityState* empty = nullptr;
    for (auto& slot : s->sanity_list) {
        if (slot.GetID() == state.GetID()) {
            slot = state.Ok() ? ObjectSanityState() : state;
            return;
        }
        if (!empty && slot.GetID() == -1) empty = &slot;
    }
    if (empty && !state.Ok()) *empty = state;
}
unsigned lich_cursor(SceneGraph* s, int rare) {
    return rare ? s->infreq_update_index : s->partial_object_loop_counter;
}
void lich_cursor_set(SceneGraph* s, int rare, unsigned cursor) {
    (rare ? s->infreq_update_index : s->partial_object_loop_counter) = cursor;
}
void lich_infrequent(SceneGraph* s, unsigned i) {
    s->objects_[i]->ReceiveObjectMessage(OBJECT_MSG::INFREQUENT_UPDATE);
}
int lich_hotspots_changed(SceneGraph* s) {
    bool modified = s->hotspots_modified_;
    s->hotspots_modified_ = false;
    return modified;
}
Object* lich_hotspot(SceneGraph* s, size_t index) {
    return index < s->hotspots_.size() ? s->hotspots_[index] : nullptr;
}
void lich_particles(SceneGraph* s, float dt, float game_time) {
    s->particle_system->Update(s, dt, game_time);
}
}

void SceneGraph::Update(float timestep, float curr_game_time) {
    bool requested = queued_level_reset_;
    queued_level_reset_ = false;
    lich_scene_step(this, timestep, curr_game_time, requested, [](SceneGraph* s) {
        if (s->nav_mesh_ && (s->nav_mesh_renderer_.IsNavMeshVisible() ||
                              s->nav_mesh_renderer_.IsCollisionMeshVisible()))
            s->nav_mesh_->Update();
    });
}
