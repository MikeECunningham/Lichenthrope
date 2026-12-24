// SPDX-License-Identifier: Apache-2.0
// Force the same large, armed opening wave in every run. Its 24 objects
// cannot be prepared in four seconds at the old five objects per second.
#include "encounter_director.as"

int tick = 0, decisions = 0, previous = 0, previous_tick = -1;
int prepared = 0, peak = 0, gap = 1000;
int extra = -1;

void Init(string level_name) {
    PreloadActorAssets("Data/Objects/queue_probe.xml");
}

void OnDirector(const JSONValue &in request, JSONValue &out edit) {
    JSONValue q = request;
    if (q["task"].asString() != "wave" || q["source"].asString() != "og-online-survival") return;
    if (q["stage"].asString() == "budget") {
        edit["exclusive"] = JSONValue(true);
        edit["budget"] = JSONValue(10000);
        edit["prices"]["count"] = JSONValue(4);
        ++decisions;
    } else {
        edit["units"] = JSONValue(JSONarrayValue);
        for (int i = 0; i < 12; ++i)
            edit["units"].append(DirectorRecruit(i % 5, i % 4));
    }
}

bool Staged(int id) {
    Object@ obj = ReadObjectFromID(id);
    return !obj.GetEnabled() && obj.GetScriptParams().HasParam("Survival Staged") &&
           obj.GetScriptParams().GetInt("Survival Staged") != 0;
}

void Update(int paused) {
    if (paused != 0 || !Online_IsHosting()) return;
    ++tick;
    if (tick <= 490) {
        int count = 0;
        for (int i = 0; i < GetNumCharacters(); ++i)
            if (Staged(ReadCharacter(i).GetID())) ++count;
        array<int>@ items = GetObjectIDsType(_item_object);
        for (uint i = 0; i < items.length(); ++i) if (Staged(items[i])) ++count;
        if (count > previous) {
            peak = max(peak, count - previous);
            if (previous_tick >= 0) gap = min(gap, tick - previous_tick);
            previous_tick = tick;
            prepared = max(prepared, count);
            Log(info, "Wave queue at " + tick + " objects " + count);
        }
        previous = count;
    }
    if (tick == 540)
        Log(info, "Wave queue quotes " + decisions + " prepared " + prepared + " peak " + peak + " gap " + gap);
    // A different actor script must ignore a ready module for the map's
    // default NPC. Follow it with a burst of unannounced ordinary spawns.
    if (tick == 730) {
        extra = CreateObject("Data/Objects/queue_probe.xml", true);
        if (MovementObjectExists(extra)) {
            ReadObjectFromID(extra).SetEnabled(false);
            if (ReadCharacterID(extra).HasVar("custom_spawn_probe") &&
                ReadCharacterID(extra).GetIntVar("custom_spawn_probe") == 1)
                Log(info, "Wave queue custom controller");
        }
    }
    if (tick == 760 && MovementObjectExists(extra)) QueueDeleteObjectID(extra);
    if (tick == 810) {
        for (int i = 0; i < 3; ++i) {
            int id = CreateObject("Data/Objects/characters/wolves/male_wolf_actor.xml", true);
            if (MovementObjectExists(id)) {
                Log(info, "Wave queue immediate " + id);
                ReadObjectFromID(id).SetEnabled(false);
                QueueDeleteObjectID(id);
            }
        }
    }
}
