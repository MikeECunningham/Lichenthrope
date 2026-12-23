
bool LinkHosting() {
    return !single_player && !ViewingLobby() && LobbyIsLocalOnly() && LichLink("role","") == "host";
}

bool LinkStart() {
    if(!LinkHosting()) return StartSelectedLobbyMap();
    if(!LobbyCanStart()) return false;
    string level = LobbyGetMap();
    if(selected_launcher !is null) {
        LichLink("choose_map",level);
        return StartSelectedLobbyMap(true);
    }
    if(level.findFirst(kRandomMapPrefix) == 0) {
        int index = LobbySelectedMode();
        if(index < 0) return false;
        LobbyModeChoice@ mode = lobby_modes[index];
        array<int>@ matches = mode.MatchingMaps(level.substr(kRandomMapPrefix.length()));
        if(matches.length() == 0) return false;
        level = mode.maps[matches[rand() % matches.length()]].path;
    }
    LinkOpen(true,level);
    return true;
}
