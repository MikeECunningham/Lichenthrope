"""Move session save validation, card storage, and request gates to Rust."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Online/session_saves.cpp"
_UPSTREAM = "69479db4c83816c6a856d0cc15fb2262f6dc3dcbadf87c6654a446a074585c2f"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review the session save port before building")

    def cut(begin, end, code=""):
        nonlocal source
        left = source.index(begin)
        right = source.index(end, left)
        source = source[:left] + code + source[right:]

    cut("std::set<int> requested;", "std::string status;")
    cut("bool Slot(", "std::string Base()")
    cut("std::string Manifest(", "std::string Image(")
    cut("bool ValidArenaState(", "bool ValidCompetitiveSave(")
    cut("bool ValidWorld(", "vec3 Vec(")
    cut("bool ValidMap(", "bool WorldReady()", Path(__file__).with_suffix(".inc").read_text())
    cut("bool WriteThumbnail(", "void ResetGameRun(")
    cut("bool CanWrite()", "bool Delete(", "bool CanWrite() { return Writable() && WorldReady(); }\n")
    cut("    Json::Value record;\n    if (!Read(slot, record)", "    requested.erase(slot);", """
    const int result = lich_card_delete(Base(), slot, expected_image);
    if (result != 1) {
        status = result == 0 ? "This save has changed. Select it again to delete it." : "The save could not be deleted.";
        return false;
    }
""")
    cut("void Autosave()", "void FinishSurvivalRun()", "void Autosave() { if (Writable()) requested.insert(0); }\n")
    cut("    if (stage != Stage::WaitingForStart || mode", "bool ResumeLobby(", """
    if (stage != Stage::WaitingForStart) return -1;
    return lich_card_match(pending_slot, stage == Stage::WaitingForStart,
                           pending["mode"].asString(), mode, pending["campaign"].asString(), campaign,
                           pending["map"].asString(), MapPath(map), pending["rules"]["build"].asBool(), build,
                           pending.get("layout", 0).asInt(), Online::Instance()->LobbyLayout());
}
""")
    cut('    if (r["single_player"] == true &&', '        status = "The saved roster', """
    const int route = lich_card_route(r["single_player"] == true, r["lobby"].asBool(), PvPRules::IsMode(r["mode"].asString()),
                                      r.isMember("slots"), net->IsActive() && !net->IsLocalOnlySession());
    if (route < 0) { status = "Invalid single-player mode."; return false; }
    if ((route & 1) && !net->ValidateLobbySlots(r["slots"])) {
""")
    cut('    const bool lobby = pending["lobby"]', '        net->ClearSinglePlayer();', '    if (route & 2) {\n')
    cut('    if (r["world"]["arena"].isObject()', '    std::string campaign_id', """
    auto& arena = r["world"]["arena"];
    if (arena.isObject() && arena["phase"].isInt()) {
        int phase = arena["phase"].asInt();
        int migrated = lich_card_phase(phase);
        if (phase != migrated) {
            arena["phase"] = migrated;
            SessionMods::CloseLegacyRoundShop(r["session_mods"]);
        }
    }
""")
    cut("    for (int row = 0; row < kHeight;", "    graph->level->BeforeSessionSave();",
        "    lich_card_pixels(pixels, width, height, rgb.data());\n")
    return source.replace("for (int slot : requested) {", """for (int slot = 0; slot < kSlots; ++slot) {
        if (!(requested.mask & lich_card_bit(slot))) continue;""")
