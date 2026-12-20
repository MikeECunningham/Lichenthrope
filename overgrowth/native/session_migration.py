"""Retain legacy mod discovery and validation, and route upgrades through Rust."""
from hashlib import sha256

SOURCE = "Source/Online/session_mods.cpp"
_UPSTREAM = "b6d21a286e24a3393f9bfc2135114b10e0c1c2077dca5efca24bb5e97f7324ce"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review the session mod migration before building")
    return source[:source.index("// Version 1 predated mod descriptors.")] + """
struct MigrationBytes { const char* ptr; size_t len; };
struct LegacyMods { bool scaling, progression, challenge_valid, ledger_valid; };
extern "C" int lich_card_migrate(MigrationBytes, LegacyMods, void*, int (*)(void*, const char*, size_t));
void MigrateSave(Json::Value& save) {
    LegacyMods legacy{};
    if (save["version"] == 1) {
        auto challenge = save["rules"]["challenge"];
        challenge.removeMember("modes");
        legacy.scaling = ActiveMod("og-online-scaling") != nullptr;
        legacy.progression = ActiveMod("og-online-progression") != nullptr;
        legacy.challenge_valid = Online::Instance()->ReceiveModeChallenge(Json::FastWriter().write(challenge), true);
        legacy.ledger_valid = FriendlyProgression::Restore(save["progression"], true);
    }
    // Do not transcode the saved physics state or player roster.
    auto world = save.removeMember("world");
    auto slots = save.removeMember("slots");
    const auto json = Json::FastWriter().write(save);
    Json::Value migrated;
    if (lich_card_migrate({json.data(), json.size()}, legacy, &migrated, [](void* dst, const char* p, size_t n) -> int {
            return Json::Reader().parse(p, p+n, *static_cast<Json::Value*>(dst), false);
        })) save = std::move(migrated);
    else save["session_mods"] = Json::Value();
    save["world"] = std::move(world);
    if (!slots.isNull()) save["slots"] = std::move(slots);
}

""" + source[source.index("void KeepLobbyEdits("):]
