
// Kept in the ordinary lobby so local seats, invitations and controller
// navigation work exactly as they do when setting up a match.
bool film_opening = false;
bool film_active = false;

bool ViewingLobby() { return !single_player && LichLink("replay_mode","") == "1"; }

void FilmOpen() {
    if(!LobbyEditing()) return;
    // A pending match countdown cannot travel into the viewing room.
    if(lobby_party["mine"].asBool()) LobbyPartyAction("ready",0,0);
    @selected_launcher = null;
    LichLink("role","ordinary");
    LichFilmCount(true);
    LichLink("replay_mode","on");
    film_active = true;
    LobbyRoot(card_mode);
}

void QueueLastFilm() {
    FilmOpen();
    string index = LichLink("replay_recent_index",last_match["map"].asString());
    if(index == "") {
        FilmClose();
        LobbyOpen(lp_last_match);
        notice = "The replay is no longer available.";
        return;
    }
    LichLink("replay_select",index);
    lobby_focus_card = card_start;
    focus_lobby_form = true;
}

void FilmClose() {
    if(ViewingLobby()) LichLink("replay_mode","off");
    film_active = false;
}

bool FilmUpdate() {
    string joining = LichLink("party_status","");
    if(joining != "") { notice = joining; return true; }
    string path = LichLink("replay_poll","");
    if(path != "") {
        film_opening = true;
        this_ui.SendCallback(path);
        return true;
    }
    bool active = ViewingLobby();
    if(active != film_active) {
        film_active = active;
        if(active && LobbyIsHost()) LichFilmCount(true);
        LobbyRoot(active ? card_mode : card_game);
    }
    return false;
}

void FilmCards() {
    bool host = LobbyEditing();
    bool ready = host && LichLink("replay_ready","") == "1";
    vec2 avail = ImGui_GetContentRegionAvail();
    vec2 card(floor((avail.x-4*lobby_gap)/5.0f),floor(avail.y));
    bool focus = focus_lobby_form && lobby_page == lp_root && host;
    if(LobbyCard("game","Game","Replay",kLobbyArt+"dusk.png",card,
            lobby_page == lp_games,host,focus && lobby_focus_card <= card_game)) LobbyOpen(lp_games);
    LobbyHint("Switch to a playable game.");
    ImGui_SameLine(0,lobby_gap);
    if(LobbyCard("mode","Replay",LichLink("replay_title",""),kLobbyArt+"sea_cliffs.png",card,
            lobby_page == lp_root,true,focus && lobby_focus_card == card_mode)) LobbyRoot(card_mode);
    LobbyHint("Choose the last game, an earlier match or a saved point to watch from the start.");
    ImGui_SameLine(0,lobby_gap);
    if(LobbyCard("options","Remotes","","",card,lobby_page == lp_options,true,
            focus && lobby_focus_card == card_options)) LobbyOpen(lp_options);
    LobbyHint("Manage playback permissions and open the lobby to online viewers.");
    ImGui_SameLine(0,lobby_gap);
    string length = LichLink("replay_time","");
    LobbyCard("map",length == "" ? "Map" : "Map  /  "+length,LichLink("replay_map",""),
            kLobbyArt+"hills.png",card,false,false);
    LobbyHint("Map and game rules come from the replay.");
    ImGui_SameLine(0,lobby_gap);
    if(LobbyCard("start","Watch","","",card,false,ready,focus && lobby_focus_card == card_start))
        LichLink("replay_start","");
    LobbyHint(LichLink("replay_status",""));
}

void FilmBrowser(float scale) {
    bool host = LobbyEditing();
    ImGui_TextWrapped(LichLink("replay_status",""));
    ImGui_Separator();
    if(lobby_page == lp_options) {
        ImGui_BeginChild("##replay_controls",vec2(0),false,ImGuiWindowFlags_NavFlattened);
        ImGui_TextColored(kLobbyTitle,"PLAYBACK REMOTES");
        ImGui_TextWrapped("Each viewer can fly a camera. A remote also controls playback for everyone.");
        for(uint i=0; i<lobby_players.length(); ++i) {
            LobbyPlayer p = lobby_players[i];
            if(p.bot || p.placeholder || !p.connected) continue;
            string id = ""+p.id;
            bool granted = LichLink("replay_remote",id) == "1";
            ImGui_BeginDisabled(!host || p.host);
            if(MPCheckbox(p.name + (p.host ? "   /   Host" : "") + "##remote"+id,granted))
                LichLink("replay_toggle",id);
            ImGui_EndDisabled();
            LobbyHint("Allow this viewer to pause, seek and change playback speed for everyone.");
        }
        ImGui_Separator();
        ImGui_TextColored(kLobbyTitle,"LOBBY");
        LobbyVisibility(scale);
        if(MPButton("Back to replays",vec2(-1,40*scale))) LobbyRoot(card_mode);
        ImGui_EndChild();
        return;
    }

    if(MPButton("Refresh replays",vec2(-1,36*scale))) {
        if(host) LichFilmCount(true);
        LichLink("replay_refresh","");
    }
    LobbyHint(host ? "Scan your saves and Replays folder again." : "Check for a matching copy or retry the automatic download.");
    if(!host) {
        ImGui_TextWrapped("The host chooses a replay. Your computer downloads it automatically if needed.");
        return;
    }
    int count = LichFilmCount(false);
    if(count == 0) {
        ImGui_TextWrapped("No replays yet. Finish a game or make a save to watch it here. Older saves without input history can only be loaded.");
        return;
    }
    ImGui_BeginChild("##replay_recordings",vec2(0),false,ImGuiWindowFlags_NavFlattened);
    float width = ImGui_GetContentRegionAvailWidth();
    for(int i=0;i<count;++i) {
        bool chosen = LichLink("replay_selected",""+i) == "1";
        string title = LichFilmLabel(i,0) + "   /   " + LichFilmLabel(i,5);
        string detail = LichFilmLabel(i,1) + "     /     " + LichFilmLabel(i,2);
        string mode = LichFilmLabel(i,6);
        if(mode != "") detail = mode + "     /     " + detail;
        string players = LichFilmLabel(i,4);
        if(players != "" && players != "1") detail += "     /     " + players + " players";
        if(LobbyCard("film"+i,title,detail,"",vec2(width,65*scale),chosen,true)) {
            LichLink("replay_select",""+i);
            lobby_focus_card = card_start;
            focus_lobby_form = true;
        }
        LobbyHint(title + "   /   " + detail);
    }
    ImGui_EndChild();
}
