// The engine still owns the scene, JSON values, render target, and JPEG codec.
// Rust receives borrowed bytes. Each output callback runs before its owner drops.
struct CardBytes {
    const void* ptr;
    size_t len;
    CardBytes(const std::string& s) : ptr(s.data()), len(s.size()) {}
    CardBytes(const std::vector<unsigned char>& v) : ptr(v.data()), len(v.size()) {}
};
static_assert(kWidth == 256 && kHeight == 144, "thumbnail dimensions changed");
static_assert(kSlots == 7 && Online::Original == 0 && Online::PvPWeapons == 3, "save schema changed");
static_assert(ChallengeScaling::kRetryReliefCap == .25 && ChallengeScaling::kPressureCap == 1.5 &&
              LobbyAuthority::kMaxSlots == 4096, "save limits changed");
extern "C" {
unsigned lich_card_bit(int);
int lich_card_writable(bool, bool, bool, bool, bool);
int lich_card_map(CardBytes);
int lich_card_route(bool, bool, bool, bool, bool);
int lich_card_match(int, bool, CardBytes, CardBytes, CardBytes, CardBytes, CardBytes, CardBytes, bool, bool, int, int);
int lich_card_phase(int);
void lich_card_pixels(CardBytes, size_t, size_t, unsigned char*);
int lich_card_read(CardBytes, int, void*, int (*)(void*, const char*, size_t));
int lich_card_commit(CardBytes, int, CardBytes, CardBytes);
int lich_card_delete(CardBytes, int, CardBytes);
int lich_card_validate(CardBytes, bool);
}
struct Requests {
    unsigned mask = 0;
    void insert(int slot) { mask |= lich_card_bit(slot); }
    void erase(int slot) { mask &= ~lich_card_bit(slot); }
    void clear() { mask = 0; }
    bool empty() const { return !mask; }
} requested;
bool Writable() {
    auto* net = Online::Instance();
    return lich_card_writable(client_scene, net->IsClient(), net->LobbyHonourMode(), survival_finished, stage == Stage::Idle);
}
bool Slot(int slot) { return lich_card_bit(slot) != 0; }
bool ValidMap(const std::string& path) { return lich_card_map(path); }
bool Read(int slot, Json::Value& record) {
    return lich_card_read(Base(), slot, &record, [](void* dst, const char* bytes, size_t n) -> int {
        return Json::Reader().parse(bytes, bytes + n, *static_cast<Json::Value*>(dst), false);
    });
}
bool Commit(int slot, const Json::Value& record, const std::vector<unsigned char>& rgb) {
    std::vector<unsigned char> jpeg;
    auto sink = [](void* ctx, void* bytes, int n) {
        auto& buffer = *static_cast<std::vector<unsigned char>*>(ctx);
        auto* data = static_cast<unsigned char*>(bytes);
        if (n > 0) buffer.insert(buffer.end(), data, data + n);
    };
    if (!stbi_write_jpg_to_func(sink, &jpeg, kWidth, kHeight, 3, rgb.data(), 80)) return false;
    return lich_card_commit(Base(), slot, Json::FastWriter().write(record), jpeg);
}
bool ValidArenaState(const Json::Value& v) {
    return lich_card_validate(Json::FastWriter().write(v), false);
}
bool ValidWorld(const Json::Value& world) {
    if (!lich_card_validate(Json::FastWriter().write(world), true)) return false;
    // Inventory validation resolves the asset handles against active mods.
    std::set<int> items;
    std::set<std::string> paths;
    for (const auto& actor : world["actors"]) if (actor.isMember("inventory")) {
        if (!WeaponInventory::ValidSave(actor["inventory"], paths)) return false;
        for (const auto& slot : actor["inventory"])
            if (slot.isMember("map_item") && !items.insert(slot["map_item"].asInt()).second) return false;
    }
    return WeaponInventory::ValidFloor(world["survival_floor"], paths, items);
}
