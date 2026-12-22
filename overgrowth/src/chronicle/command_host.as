
bool LinkHosting() {
    return !single_player && !ViewingLobby() && LobbyIsLocalOnly() && LichLink("role","") == "host";
}

bool LinkStart() {
    if(selected_launcher !is null || !LinkHosting()) return StartSelectedLobbyMap();
    if(!LobbyCanStart()) return false;
    string level = LobbyGetMap();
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
