void Online::SyncLobbySlotDefinitions() {
    if (!online_session) return;
    RosterSnapshot current(online_session,&lobby_slots_);
    lich_lobby_sync(current.view(),{},true,&lobby_slots_,PutSlot);
}

const LobbySlot* Online::GetLobbySlot(PlayerID id) const {
    const auto slot = lobby_slots_.find(id);
    return slot == lobby_slots_.end() ? nullptr : &slot->second;
}

std::vector<LobbySlot> Online::GetLobbySlots() const {
    struct Output {
        const SlotMap& current;
        std::vector<LobbySlot> rows;
    } output{lobby_slots_,{}};
    output.rows.reserve(lobby_slots_.size());
    lich_lobby_sync(RosterSnapshot(online_session,&lobby_slots_).view(),{},false,&output,
        [](void* p,const SlotView* view,PlayerID) {
            auto& out = *static_cast<Output*>(p);
            auto old = out.current.find(view->id);
            out.rows.push_back(old == out.current.end() ? LobbySlot{} : old->second);
            SetSlot(out.rows.back(),*view);
        });
    return std::move(output.rows);
}

Json::Value Online::SaveLobbySlots() const {
    const SlotMeta meta{lobby_authority_.host,next_local_player_id_,int(lobby_ai_style_),
                        lobby_auto_admission_,lobby_allow_latecomers_};
    std::string data;
    lich_lobby_save(RosterSnapshot(online_session,&lobby_slots_).view(),meta,StringSink(data));
    Json::Value result;
    if (!Json::Reader().parse(data,result,false)) return {};
    LocalProfiles::SaveSlots(result);
    return result;
}

bool Online::StageLobbySlots(const Json::Value& saved, SlotMap& slots, PlayerMap& players,
                             LobbyAuthority::State& authority, PlayerID& next) const {
    if (!IsHosting() || !online_session) return false;
    StagedLobby staged{*online_session,slots,players};
    Roles roles(lobby_authority_);
    if (!lich_lobby_stage(Encode(saved),RosterSnapshot(online_session,&lobby_slots_).view(),
                          &roles,&next,&staged,PutStaged)) return false;
    roles.apply(authority);
    return true;
}
bool Online::ValidateLobbySlots(const Json::Value& saved) const {
    if (!IsActive()) return lich_lobby_accepts(Encode(saved),local_lobby_profiles_.size());
    SlotMap slots;
    PlayerMap players;
    LobbyAuthority::State roles;
    PlayerID next;
    return StageLobbySlots(saved,slots,players,roles,next);
}
