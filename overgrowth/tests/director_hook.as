// Live mod fixture for match_replay.py. No state outside the recorded hooks
// and the session services. Redoing a purchase on seek must fail the test.
#include "encounter_director.as"

const string owner = "session-rules";
int frames = 0;
int bought = 0;
int target = -1;
uint slot = 0;

void Init(string level_name) {}

void OnDirector(const JSONValue &in request, JSONValue &out edit) {
    JSONValue q = request;
    if (q["task"].asString() != "wave" || q["source"].asString() != "og-online-survival") return;
    if (q["stage"].asString() == "budget") {
        edit["exclusive"] = JSONValue(true);
        edit["budget"] = JSONValue(2);
        edit["options"] = JSONValue(1 << DirectorPower);
    } else {
        edit["units"] = JSONValue(JSONarrayValue);
        edit["units"].append(DirectorRecruit(1, -1, DirectorWithRank(0, DirectorPower, 1)));
    }
}

void Update(int paused) {
    if (paused != 0 || !Online_IsHosting()) return;
    ++frames;
    if (frames == 160) {
        array<PlayerState>@ party = GetPlayerStates();
        if (party.length() != 1) return;
        slot = party[0].id;
        if (SessionWalletCredit(owner, "silver", "party", 3.5, true) &&
            SessionSetStatModifier(owner, slot, "speed", 2))
            Log(info, "Director test deposited");
    }
    if (frames >= 600 && bought == 0) {
        for (int n = 0; n < GetNumCharacters(); ++n) {
            int id = ReadCharacter(n).GetID();
            if (!DirectorTarget(id) || DirectorCurrentOrder(id) != DirectorWithRank(0, DirectorPower, 1)) continue;
            array<int> group = {id};
            if (SessionWalletBalance(owner, "silver", "party", true) != 3.5 ||
                SessionStatModifier(owner, slot, "speed") != 2 ||
                !DirectorRefit(owner, group, 4, 1 << DirectorEndurance, 123) ||
                !SessionWalletCommit(owner, "silver", "party") ||
                !SessionWalletSpend(owner, "silver", "party", 1.5)) return;
            target = id;
            bought = frames;
            Log(info, "Director test purchased at " + bought);
            break;
        }
    }
    if (bought > 0 && frames == bought + 320 &&
        SessionWalletBalance(owner, "silver", "party") == 2.0 &&
        SessionWalletBalance(owner, "silver", "party", true) == 0.0 &&
        SessionStatRank(slot, "speed") == 2 &&
        DirectorCurrentOrder(target) == DirectorWithRank(0, DirectorEndurance, 3) &&
        SessionSetStatModifier(owner, slot, "speed", 0))
        Log(info, "Director test settled");
}
