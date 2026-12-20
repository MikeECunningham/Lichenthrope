struct LichCommand {
    float depth;
    uint16_t depth_count, count;
    uint8_t binding;
    PlayerID player;
};
static_assert(sizeof(LichCommand)==16 && offsetof(LichCommand,player)==12, "Check remote input layout");
extern "C" {
    binn* lich_command_write(const LichCommand*);
    bool lich_command_read(binn*, LichCommand*);
    bool lich_command_allowed(bool, int, PeerID, bool, uint8_t, uint8_t, float);
}
binn* PlayerInputMessage::Serialize(void* object) {
    const auto& m = *static_cast<PlayerInputMessage*>(object);
    const LichCommand value{m.depth, m.depth_count, m.count, m.id, m.player_id};
    return lich_command_write(&value);
}
void PlayerInputMessage::Deserialize(void* object, binn* l) {
    auto& m = *static_cast<PlayerInputMessage*>(object);
    LichCommand value{};
    if (!lich_command_read(l, &value)) {
        m.depth = std::numeric_limits<float>::quiet_NaN();
        return;
    }
    m.depth = value.depth;
    m.depth_count = value.depth_count;
    m.count = value.count;
    m.id = value.binding;
    m.player_id = value.player;
}
void PlayerInputMessage::Execute(const OnlineMessageRef& ref, void* object, PeerID from) {
    const auto& m = *static_cast<PlayerInputMessage*>(object);
    auto* online = Online::Instance();
    auto* session = online->online_session;
    auto found = session->player_states.find(m.player_id);
    int owner = found == session->player_states.end() ? -1 : found->second.peer_id;
    if (lich_command_allowed(online->IsHosting(), owner, from, session->binding_name_map_.count(m.id) != 0,
                             m.id, online->GetBindID("quit"), m.depth))
        session->player_inputs[m.player_id].push_back(ref);
}
