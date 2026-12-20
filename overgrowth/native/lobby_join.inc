bool Online::EstablishPeerPlayers(PeerID peer, const std::vector<std::string>& names, const std::vector<int>& requested_screens) {
    if (!IsHosting() || !online_session) return false;
    SyncLobbySlotDefinitions();
    const auto screens = peer == LocalPeerID() ? LocalLobbyScreens() : requested_screens;
    std::vector<LobbyText> labels;
    for (const auto& name : names) labels.emplace_back(name);
    const JoinRequest request{labels,screens,peer,LobbyWaiting(),lobby_allow_latecomers_,lobby_auto_admission_,
        lobby_mode_=="com-wolfire-arena" || lobby_campaign_=="com-wolfire-arena",CampaignMainLobbyTeam()};
    std::vector<PlayerState> additions;
    if (!lich_lobby_join(RosterSnapshot(online_session,&lobby_slots_,&lobby_authority_).view(),&request,
                         &next_local_player_id_,&additions,[](void* ctx,PlayerID id,uint32_t index,int team,int screen,LobbyText name) {
        auto& players = *static_cast<std::vector<PlayerState>*>(ctx);
        players.emplace_back();
        auto& p = players.back();
        p.player_id=id; p.local_index=index; p.team=team; p.screen=screen; p.playername=name.str(); p.object_id=-1;
    })) return false;
    for (auto& player : additions) {
        const auto id = player.player_id;
        player.peer_id = peer;
        if (peer == LocalPeerID()) {
            player.controller_id = Input::Instance()->GetLocalPlayerInputID(player.local_index);
            player.camera_id = player.screen-1;
        }
        online_session->player_states[id] = std::move(player);
        if (peer != LocalPeerID()) AssignNewControllerForPlayer(id);
    }
    BroadcastLobby();
    return true;
}
