// Copyright 2022 Wolfire Games LLC. Apache-2.0. Native input and script handles.
struct LichSlot { int controller, camera; };
struct LichPlayer {
    int actor, screen;
    uint32_t local_index;
    int controller, camera;
    bool bot, local;
};
struct LichView {
    AvatarControlManager* manager;
    LichSlot (*remote)(AvatarControlManager*, int);
    const int* actors;
    size_t count;
    const LichPlayer* players;
    size_t player_count;
    bool online, client, host, editor, split;
};
static_assert(sizeof(LichPlayer)==24 && sizeof(LichSlot)==8 && sizeof(LichView)==56, "avatar.rs ABI");
static MovementObject* lich_actor(int id) {
    auto* graph = Engine::Instance()->GetSceneGraph();
    auto* obj = graph ? graph->GetObjectFromID(id) : nullptr;
    return obj && obj->GetType() == _movement_object ? static_cast<MovementObject*>(obj) : nullptr;
}
extern "C" {
void lich_avatar_control(const LichView*);
LichSlot lich_local_slot(uint32_t index, int camera) {
    int input = Input::Instance()->GetLocalPlayerInputID(index);
    int previous = ActiveCameras::GetID();
    ActiveCameras::Set(camera);
    ActiveCameras::Set(previous);
    return {input, camera};
}
int lich_has_actor(int id) { return lich_actor(id)!=nullptr; }
int lich_is_local(int id) { return Online::Instance()->IsLocalAvatar(id); }
void lich_release_actor(int id) {
    if (auto* avatar = lich_actor(id)) {
        avatar->ChangeControlScript(Engine::Instance()->GetSceneGraph()->level->GetNPCScript(avatar));
        avatar->controlled = false;
        avatar->camera_id = 0;
    }
}
int lich_possess(int id, LichSlot slot, bool local, bool focus_candidate, bool split) {
    auto* avatar = lich_actor(id);
    if (!avatar) return 0;
    avatar->ChangeControlScript(Engine::Instance()->GetSceneGraph()->level->GetPCScript(avatar));
    avatar->controlled = true;
    avatar->controller_id = slot.controller;
    avatar->remote = !local;
    if (local) {
        avatar->focused_character = focus_candidate &&
            (!split || avatar->ASGetIntVar("knocked_out") == MovementObject::_awake);
    }
    avatar->camera_id = slot.camera;
    return local && avatar->focused_character;
}
void lich_editor_control(bool enabled) {
    auto* camera = ActiveCameras::GetCamera(0);
    auto* obj = camera ? camera->getCameraObject() : nullptr;
    if (obj && obj->controlled != enabled) {
        obj->controlled = enabled;
        if (enabled) obj->SetTranslation(camera->GetPos());
    }
}
}
void AvatarControlManager::Update() {
    auto* engine = Engine::Instance();
    auto* online = Online::Instance();
    auto* graph = engine->GetSceneGraph();
    auto refresh = [&] {
        graph->GetPlayerCharacterIDs(engine->avatar_ids);
        engine->num_avatars = int(engine->avatar_ids.size());
    };
    refresh();
    const bool editor = graph->map_editor->state_ != MapEditor::kInGame;
    const bool active = online->IsActive();
    if (!editor) {
        if (!engine->num_avatars && !online->IsClient()) {
            int id = graph->map_editor->CreateObject("Data/Objects/IGF_Characters/IGF_TurnerActor.xml");
            if (auto* actor = lich_actor(id)) {
                auto* camera = ActiveCameras::GetCamera(0);
                auto* obj = camera ? camera->getCameraObject() : nullptr;
                actor->SetTranslation(obj ? obj->GetTranslation() :
                    (camera ? camera->GetPos() : vec3(0.0f, 1.0f, 0.0f)));
                actor->is_player = true;
                refresh();
            }
        }
        if (active) Input::Instance()->SetUpForXPlayers(online->LocalLobbyPlayerCount(), true);
        else Input::Instance()->SetUpForXPlayers(engine->num_avatars);
    }
    std::vector<LichPlayer> roster;
    if (active) {
        for (const auto& p : online->GetPlayerStates())
            roster.push_back({p.object_id, p.screen, p.local_index, p.controller_id, p.camera_id,
                              p.is_bot, p.peer_id == online->LocalPeerID()});
    }
    auto resolve = [](AvatarControlManager* manager, int id) -> LichSlot {
        const auto slot = manager->ClientRemoteSlot(id);
        return {slot.controller_id, slot.camera_id};
    };
    const auto actors = engine->avatar_ids;
    const LichView view{this, resolve, actors.data(), actors.size(), roster.data(), roster.size(),
                        active, online->IsClient(), online->IsHosting(), editor, engine->GetSplitScreen()};
    lich_avatar_control(&view);
}
