"""Replace live roster decisions with the Rust lobby, retaining engine side effects."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Online/lobby.cpp"
_UPSTREAM = "a02370f0844b42229963144c6843e807eaba554b2789553b5932e1edde5e9b71"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review the lobby port before building")

    def inc(name):
        return Path(__file__).with_name(name + ".inc").read_text() + "\n"

    def cut(begin, end, code):
        nonlocal source
        left = source.index(begin)
        right = source.index(end, left)
        source = source[:left] + code + source[right:]

    def body(name, code):
        nonlocal source
        left = source.index("{",source.index("Online::"+name+"("))+1
        right = source.index("\n}",left)
        source = source[:left]+"\n"+code+source[right:]

    cut("std::string NameOrDefault(", "std::map<PlayerID, ObjectID> initialized_appearances;",inc("lobby"))
    cut("bool Online::EstablishPeerPlayers(", "void Online::AssignPeerAvatars(",inc("lobby_join"))
    cut("void Online::SyncLobbySlotDefinitions(", "bool Online::RestoreLobbySlots(",inc("lobby_slots"))
    # Profiles belong to the original host's archive. Reuse them on a
    # rollback only. A promoted host may have unrelated records with the
    # same local ID. The new lobby keeps the seat's public display name.
    source = source.replace('    LocalProfiles::LoadSlots(message["slot_definitions"]);', """
    if (origin_local_peer != 255) {
        for (auto& slot : message["slot_definitions"]["slots"])
            slot.removeMember("profile");
    }
    LocalProfiles::LoadSlots(message["slot_definitions"]);""")
    body("RefreshLobbyAuthorities", """    if (!IsHosting() || !online_session) return;
    Roles roles(lobby_authority_);
    const bool reserved = LobbyMigrationBusy() && migration_saved_players_.count(campaign_main_player_id_);
    const int team = CampaignMainLobbyTeam();
    const bool affiliation = lobby_force_teams_ && !CampaignTeamAffiliation(team).empty();
    lich_lobby_authority(RosterSnapshot(online_session).players,&roles,&campaign_main_player_id_,
                         &campaign_main_avatar_id_,reserved,affiliation,team);
    roles.apply(lobby_authority_);""")
    body("CanDriveLobbyMenu", """    const auto id = LobbyPlayerIDForLocalIndex(static_cast<unsigned>(local_index));
    return lich_lobby_menu(local_index,id,LocalLobbyLeaderPlayerID(),IsClient(),IsLobbyHost(id));""")
    for name, action, target in (
            ("CanPromoteLobbyHost","PromoteHost","target"),
            ("CanPromoteLobbyLeader","PromoteLeader","target"),
            ("CanRenameLobbyPlayer","RenameMember","id"),
            ("CanRemoveLobbyPlayer","RemoveMember","id"),
            ("CanSetLobbyTeam","SetTeam","id")):
        extra = ',lobby_host_controls_teams_,UsesLobbyTeams(),IsCompetitive()?PvPRules::Rule("team_change"):-1' if action == "SetTeam" else ""
        body(name, f"""    return Allowed({action},online_session,lobby_slots_,lobby_authority_,ResolveLobbyActor(actor),
                   {target},IsActive(),LobbyWaiting(),LobbyMigrationBusy(){extra});""")
    cut('    if (LobbyMigrationBusy() || (IsActive() && !LobbyWaiting() && !lobby_allow_latecomers_)',
        '    Engine* engine = Engine::Instance();',
        """    if (!lich_lobby_local_join(RosterSnapshot(online_session,&lobby_slots_).view(),IsActive(),lobby_auto_admission_,
                               LobbyWaiting(),lobby_allow_latecomers_,LobbyMigrationBusy())) return LobbyAuthority::InvalidPlayer;
""")
    source = source.replace("LobbyAuthority::AllocatePlayerID(LobbySeats(true), 255, 1, next_local_player_id_);",
                            "lich_lobby_new_slot(RosterSnapshot(online_session,&lobby_slots_).view(),&next_local_player_id_);")
    source = source.replace("    slot.uid = NewSlotUID(slot.id);","    if (slot.id==LobbyAuthority::InvalidPlayer) return false;\n    slot.uid = NewSlotUID(slot.id);")
    source = source.replace("    bot.peer_id = 255;","    if (bot.player_id==LobbyAuthority::InvalidPlayer) return LobbyAuthority::InvalidPlayer;\n    bot.peer_id = 255;")
    cut('    if (bot.playername.empty()) {','    bot.team = lobby_mode_',
        '    if (bot.playername.empty()) lich_lobby_bot_name(RosterSnapshot(online_session).players,StringSink(bot.playername));\n')
    cut("    std::vector<PlayerID> ids;\n    for (const auto& entry : online_session->player_states) if (!entry.second.is_bot && entry.second.peer_id == peer)",
        "    for (PlayerID id : ids)", """    std::vector<PlayerID> ids;
    lich_lobby_avatar_order(RosterSnapshot(online_session).players,peer,campaign_main_player_id_,&ids,
        [](void* ctx,PlayerID id){static_cast<std::vector<PlayerID>*>(ctx)->push_back(id);});
""")
    cut("        auto chosen = std::find_if(available.begin()", "        if (avatar == static_cast<ObjectID>(-1)) avatar = CreateCharacter();",
        """        const int index = lich_lobby_choose_avatar(available,id==campaign_main_player_id_,campaign_main_avatar_id_);
        if (index>=0) {
            avatar=available[index];
            available.erase(available.begin()+index);
            online_session->taken_avatars.push_back(avatar);
        }
""")
    body("LobbyBotUsesPvP", """    const auto* slot=GetLobbySlot(id);
    return slot && lich_lobby_style(slot->is_bot,int(slot->bot_ai),int(lobby_ai_style_),
                                    IsCompetitive()||IsSurvivalMode()||IsCampaignPlayMode());""")
    body("LobbyBotBaseDifficulty", """    const auto* slot=GetLobbySlot(id);
    const auto choice = slot ? slot->bot_difficulty : BotDifficulty::Lobby;
    const double* mode_default=nullptr;
    if (choice==BotDifficulty::Mode) {
        if (const auto* mode=ModLoading::Instance().GetSessionFeature(lobby_mode_)) {
            auto setting=mode->rules.find("bot_base_difficulty");
            if (setting!=mode->rules.end()) mode_default=&setting->second;
        }
    }
    return lich_lobby_difficulty(int(choice),mode_default,config["game_difficulty"].toNumber<float>());""")
    body("LobbyTeamColor", "    vec3 result; lich_lobby_color(team,result.entries); return result;")
    body("UsesLobbyTeams", """    return lich_lobby_teams(lobby_mode_,lobby_campaign_,IsCompetitive(),lobby_force_teams_,
                             lobby_build_,IsSurvivalMode(),!campaign_id.empty());""")
    cut('            if ((lobby_force_teams_ || (slot && slot->team_reserved)) &&', '        }\n        next[GetOriginalID(assignment.first)]',
        """            team = lich_lobby_assigned_team(LobbyMode(),team,player.team,lobby_force_teams_ || (slot && slot->team_reserved),
                                             IsCompetitive(),IsCompetitive()?PvPRules::Rule("teams"):0);
""")
    source = source.replace("    if (occupants.empty()) return false;", """    Roles roles(lobby_authority_);
    if (!lich_lobby_swap(first,second,occupants.count(first),occupants.count(second),&roles)) return false;""")
    cut("    auto moved = [first, second]", "    ApplyLocalLobbyScreens();", "    roles.apply(lobby_authority_);\n")
    cut("    unsigned humans = 0, openings = 0;", "    HostDirectory::Publish",
        """    unsigned humans, openings;
    lich_lobby_counts(RosterSnapshot(online_session,&lobby_slots_).view(),&humans,&openings);
""")
    cut("        size_t count = 0;\n        for (const auto& seat : online_session->player_states) if (!seat.second.is_bot && seat.second.peer_id == from)",
        "        found->second.screen = screen;", """        PlayerID other; int old;
        if (!lich_lobby_screen(RosterSnapshot(online_session).players,id,from,screen,&other,&old)) return;
        if (other!=LobbyAuthority::InvalidPlayer) online_session->player_states.at(other).screen=old;
""")
    cut("        if (seat == online_session->player_states.end() || LobbyWaiting()) { CommitRespawnTeam", "    }\n}",
        """        const bool occupied=seat!=online_session->player_states.end();
        auto* body=occupied && !LobbyWaiting() ? TeamBody(graph,seat->second.object_id):nullptr;
        int ko=body && body->ASHasVar("knocked_out") ? body->ASGetIntVar("knocked_out"):-1;
        if (lich_lobby_respawn(occupied,LobbyWaiting(),ko,occupied && slot.switching_body==seat->second.object_id,
                               &slot.observed_down)) CommitRespawnTeam(entry.first);
""")
    return source
