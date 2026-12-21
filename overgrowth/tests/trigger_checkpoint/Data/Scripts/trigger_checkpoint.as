int near_id = -1, far_id = -1, actor_id = -1;
void Init(string name) {}
void Update(int paused) {
    if (!LichInTick() || paused != 0) return;
    uint64 tick = LichTick();
    if (tick == 25) {
        near_id = CreateObject("Data/Objects/test_volume.xml");
        far_id = DuplicateObject(ReadObjectFromID(near_id));
        vec3 player = ReadCharacter(0).position;
        // Move in reverse creation order to make insertion order significant.
        ReadObjectFromID(far_id).SetTranslation(player + vec3(48.0f, 25.0f, 0.0f));
        ReadObjectFromID(near_id).SetTranslation(player);
    }
    if (tick == 39) {
        actor_id = CreateObject("Data/Characters/Campaign/rat_bones.xml");
        ReadObjectFromID(actor_id).SetTranslation(ReadCharacter(0).position + vec3(1.0f, 0.1f, 0.0f));
    }
    // A ten-tick rollback crosses both reactivation and character deletion.
    if (tick == 89) QueueDeleteObjectID(actor_id);
    if (tick == 96) {
        int close = ReadObjectFromID(near_id).GetScriptParams().GetInt("entries");
        int distant = ReadObjectFromID(far_id).GetScriptParams().GetInt("entries");
        if (close == 4 && distant == 0 && !ObjectExists(actor_id))
            Log(info, "Trigger contacts verified");
        else
            Log(error, "Unexpected trigger contacts " + close + " / " + distant);
        QueueDeleteObjectID(near_id);
        QueueDeleteObjectID(far_id);
    }
}
