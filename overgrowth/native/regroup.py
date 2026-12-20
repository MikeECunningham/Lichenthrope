"""Replace the host's co-op checkpoint regroup lifecycle and search."""
from hashlib import sha256
from pathlib import Path

import streaming

SOURCE = "Source/Online/online.cpp"
_UPSTREAM = "eda8ccdaef51f270a1b1e17d8b6408a87600e8c1983fecb303773da09d07a4cf"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review the checkpoint port before building")

    clear = """    coop_regroup_pending = coop_regroup_ready = false;
    coop_regroup_anchor = -1; coop_regroup_waiting.clear(); coop_regroup_next_ms = 0.0;"""
    if source.count(clear) != 2:
        raise ValueError("Expected both level teardown paths")
    source = source.replace(clear, "    lich_regroup_reset(CheckpointParty(), false);")
    start = source.index("void Online::ClearIDTranslations()")
    source = source[:start] + Path(__file__).with_suffix(".inc").read_text() + "\n" + source[start:]

    start = source.index('    if (msg.compare(0, 24, "coop_checkpoint_regroup ")')
    end = source.index("        pending_revives.clear();", start)
    source = source[:start] + """    if (msg.compare(0, 24, "coop_checkpoint_regroup ") == 0) {
        // Only the host's authored CheckReset may publish a checkpoint roster.
        int anchor = -1;
        if (IsHosting() && !delivering_network_level_message && lich_regroup_pending(CheckpointParty()) &&
            CoopCampaign() && sscanf(msg.c_str() + 24, "%d", &anchor) == 1 && CampaignCharacterOnMainTeam(anchor)) {
            const auto players = CheckpointPlayers(this, Engine::Instance()->GetSceneGraph());
            lich_regroup_begin(CheckpointParty(), anchor, players.data(), players.size());
        }
        return;
    }
    if (msg == "reset" && IsHosting() && !delivering_network_level_message) {
        coop_restart_avatar = -1;
        lich_regroup_reset(CheckpointParty(), host_started_level && CoopCampaign() && CampaignPartySize() > 1);
""" + source[end:]

    start = source.index("static float CoopPlacementRadius(")
    end = source.index("bool Online::AllowScriptReset()", start)
    source = source[:start] + source[end:]
    if "coop_regroup_" in source:
        raise ValueError("Untranslated native checkpoint state remains in online.cpp")
    return streaming.patch(source)
