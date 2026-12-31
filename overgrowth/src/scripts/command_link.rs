//! Bind only the original lobby entry points. A different lobby supplied by
//! a mod keeps its original Start action and can use the LichLink API itself.
use super::Group;
use std::path::Path;

const CONTROLS: Group = Group {
    name: b"command_link.as",
    label: "Command Link controls",
    rules: &[
        (
            b"bool CanGoBack() {",
            b"bool CanGoBack() { if(link_panel) { LinkBack(); return false; }",
        ),
        (
            b"void Dispose() {",
            b"void Dispose() { if(link_panel) LinkBack();",
        ),
        (
            b"void Update() {",
            b"void Update() { if(link_panel) { LinkUpdate(); return; }",
        ),
        (
            b"void DrawGUI() {",
            b"void DrawGUI() { if(link_panel) { imGUI.render(); LinkDraw(); return; }",
        ),
    ],
};
const MENU: Group = Group {
    name: b"multiplayer_menu.as",
    label: "Command Link entry",
    rules: &[
        (
            b"if(LobbyBeginHost()) {",
            br#"LichLink("role","ordinary"); if(LobbyBeginHost()) {"#,
        ),
        (
            br#"if(notice != "") {"#,
            br#"LinkButtons(card_width,scale); if(notice != "") {"#,
        ),
        (
            b"focus_host = true;\n    @imGUI",
            br#"focus_host = true;
    notice = LichLink("result","");
    @imGUI"#,
        ),
        (b"sh * 0.22f", b"max(8.0f,min(sh*.22f,(sh-410*scale)*.5f))"),
    ],
};
const SETUP:Group=Group{
    name:b"game_setup.as",label:"Command Link setup",
    rules:&[
        (b"if(!single_player) LobbyUpdate();", b"if(!single_player) { if(film_opening) return; LobbyUpdate(); if(FilmUpdate()) return; }"),
        (b"void LobbyReplayAction(float height, float scale) {}", br#"void LobbyReplayAction(float height, float scale) {
    if(LichLink("replay_recent",last_match["map"].asString()) != "1") return;
    ImGui_SameLine(0,lobby_gap);
    if(MPButton("Watch replay",vec2(158*scale,height))) QueueLastFilm();
    LobbyHint("Choose this game for the lobby. Press Watch when everyone is ready.");
}"#),
        (b"int save_slot = LobbyGetSaveSlot();", br#"int save_slot = LobbyGetSaveSlot();
    if(save_slot >= 0 && notice == "" && LobbyIsHost()) notice = SessionSaveStatus();"#),
        (br#"lobby_voting = lobby_party["voting"].asBool();"#, br#"lobby_voting = lobby_party["voting"].asBool() && !ViewingLobby() && !LinkHosting();"#),
        (b"LobbyCaption(single_player ? subtitle :", br#"LobbyCaption(ViewingLobby() ? "Replay   /   " + LichLink("replay_title","") : single_player ? subtitle :"#),
        (b"if(lobby_page == lp_games || (selected < 0 && lobby_page == lp_root))",
         br#"if(ViewingLobby() && (lobby_page == lp_root || lobby_page == lp_options)) FilmBrowser(scale);
        else if(lobby_page == lp_games || (selected < 0 && lobby_page == lp_root))"#),
        (b"focus_lobby_form = true;\n}",br#"focus_lobby_form = true;
    if(LinkHosting()) {
        notice = LichLink("result","");
        string chosen = LichLink("chosen_map",LobbyGetMap());
        if(chosen != "") LinkOpen(true,chosen);
    }
}"#),
        (b"if(LobbyIsLocalOnly()) {",br#"if(LobbyIsLocalOnly() && !single_player && !ViewingLobby()) {
            bool linked = LinkHosting();
            if(MPCheckbox("Command Link",linked)) LichLink("role",linked?"host":"ordinary");
            LobbyHint("Private deterministic session with an invitation code, prediction and rollback.");
        }
        if(LinkHosting()) { ImGui_TextWrapped("Select Invite players to share a code for this fixed roster."); } else if(LobbyIsLocalOnly()) {"#),
    ]
};
const CARDS: Group = Group {
    name: b"lobby_cards.as",
    label: "Command Link and Replay",
    rules: &[
        (br###"LobbyForm("##lobby_cards", position, size, scale);"###,br###"LobbyForm("##lobby_cards", position, size, scale);
    if(ViewingLobby()) { FilmCards(); LobbyEndForm(); return; }"###),
        (br#"if(!single_player) games.insertLast("PvP");"#,
         br#"if(!single_player) { games.insertLast("PvP"); games.insertLast("Replay"); }"#),
        (b"LobbyQueueMod(menu);",b"{ FilmClose(); LobbyQueueMod(menu); }"),
        (b"int index = LobbyDefaultMode(games[i]);",
         br#"if(games[i]=="Replay") {
            if(LobbyCard("replay","","Replay",kLobbyArt+"dusk.png",vec2(game_width,card_h),ViewingLobby(),can_edit,lobby_focus_choices))
                FilmOpen();
            LobbyHint("Watch a recent match or a save together. Each viewer controls their camera.");
            continue;
        }
        int index = LobbyDefaultMode(games[i]);"#),
        (b"bool active = index >= 0 && index == selected;",b"bool active = !ViewingLobby() && index >= 0 && index == selected;"),
        (b"if(active || LobbyChooseMode(index)) LobbyRoot(0);",
         br#"if(active || LobbyChooseMode(index)) { FilmClose(); LobbyRoot(0); }"#),
        (b"int(i) == selected,can_edit,lobby_focus_choices) && LobbyChooseMode(i)) LobbyRoot(0);",
         b"!ViewingLobby() && int(i) == selected,can_edit,lobby_focus_choices) && LobbyChooseMode(i)) { FilmClose(); LobbyRoot(0); }"),
        (
            br#"continuing ? "Continue Game" : "Start Game""#,
            br#"LinkHosting() && !launcher ? "Invite players" : continuing ? "Continue Game" : "Start Game""#,
        ),
        (
            b"if(!StartSelectedLobbyMap()) notice",
            b"if(!LinkStart()) notice",
        ),
    ],
};

pub(super) fn bind(path: &Path, data: &mut Vec<u8>) -> bool {
    let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    if name == "multiplayer_connect.as" {
        let mut join = data.clone();
        let buttons = Group {
            name: b"multiplayer_connect.as",
            label: "Command Link invite",
            rules: &[
                (b"- 24.0f) / 3;", b"- 36.0f) / 4;"),
                (
                    br#"if(MPButton("Steam friends","#,
                    br#"if(MPButton("Command Link",vec2(button_w,40.0f*scale))) LinkOpen(false,"");
    ImGui_SameLine();
    if(MPButton("Steam friends","#,
                ),
            ],
        };
        if !buttons.bind(&mut join) || !CONTROLS.bind(&mut join) {
            return false;
        }
        join.extend_from_slice(include_bytes!("../chronicle/command_panel.as"));
        *data = join;
        return true;
    }
    if name == "local_player_menu.as" {
        return PERSONAL.bind(data);
    }
    if name == "level.as" {
        let bound = PLAY.bind(data);
        return REQUESTS.bind(data) || bound;
    }
    if !matches!(
        name,
        "game_setup.as" | "multiplayer_menu.as" | "lobby_cards.as"
    ) {
        return false;
    }
    let mut result = Vec::new();
    for (file, group) in [
        ("multiplayer_menu.as", &MENU),
        ("game_setup.as", &SETUP),
        ("lobby_cards.as", &CARDS),
    ] {
        let mut source = if file == name {
            data.clone()
        } else {
            let Ok(bytes) = std::fs::read(path.with_file_name(file)) else {
                return false;
            };
            bytes
        };
        if !group.bind(&mut source) {
            return false;
        }
        if file != "lobby_cards.as" && !CONTROLS.bind(&mut source) {
            return false;
        }
        if file == name {
            result = source;
        }
    }
    if name != "lobby_cards.as" {
        result.extend_from_slice(include_bytes!("../chronicle/command_panel.as"));
    }
    if name == "game_setup.as" {
        result.extend_from_slice(include_bytes!("../chronicle/command_host.as"));
        result.extend_from_slice(include_bytes!("../chronicle/replay_lobby.as"));
    } else if name == "multiplayer_menu.as" {
        result.extend_from_slice(br#"
void LinkHost() {
    LobbyCaptureRoleDevice();
    if(LobbyBeginHost(true)) {
        LichLink("role","host");
        this_ui.SendCallback("multiplayer_lobby.as");
    } else notice = "Unable to start a private lobby.";
}

void LinkJoin() {
    LobbyCaptureRoleDevice();
    LinkOpen(false,"");
}

void LinkButtons(float width, float scale) {
    ImGui_Separator();
    ImGui_TextWrapped("Command Link   /   Private matches with prediction, rollback and local replays");
    if(MPButton("Host Command Link",vec2(width,53*scale))) LinkHost();
    ImGui_SameLine();
    if(MPButton("Join Command Link",vec2(width,53*scale))) LinkJoin();
}
"#);
    }
    *data = result;
    true
}

const PLAY: Group = Group {
    name: b"level.as",
    label: "Command Link pause menu",
    rules: &[
        (
            b"if (local_p1 && !Online_IsClient()) {",
            br#"string command_role = LichLink("session","");
        if (local_p1 && !Online_IsClient() && command_role == "") {"#,
        ),
        (
            b"if(local_p1 && Online_IsHosting()) {",
            br#"if(local_p1 && Online_IsHosting() && command_role != "guest") {"#,
        ),
    ],
};

// These changes to the world used to occur inside an unrecorded UI callback.
// Ordinary legacy rooms retain their original direct dispatch.
const REQUESTS: Group=Group{
    name:b"level.as",label:"recorded pause actions",rules:&[
        (br#"else if(message.name == "Debug: Kill all bots" && !Online_IsClient()) { DebugKillAllBots(); }"#,
         br#"else if(message.name == "Debug: Kill all bots" && !Online_IsClient()) {
            if(LichRequestMenu(2)) toggle_gui = true; else DebugKillAllBots();
        }"#),
        (br#"if(Online_IsHosting()) {
                OnlineRetry();"#,
         br#"if(LichRequestMenu(1)) { continue; } else if(Online_IsHosting()) {
                OnlineRetry();"#),
    ]
};

// The online lobby owns the party and can load another game. A private
// Command Link has no underlying lobby and needs a fresh invitation.
const PERSONAL:Group=Group{
    name:b"local_player_menu.as",label:"Command Link personal controls",rules:&[
        (b"const bool host = LobbyIsHost();",br#"const string link_role = LichLink("session","");
    const bool host = link_role != "guest" && LobbyIsHost();"#),
        (b"if(SessionCanManageSaves()) {",br#"if(link_role!="guest" && SessionCanManageSaves()) {"#),
        (br#"AddButton("Load game", buttons,"null",button_background_diamond"#,br#"if(link_role=="" || LichLink("lobby_match","")=="1") AddButton("Load game", buttons,"null",button_background_diamond"#),
        (b"if(host && LobbyIsLocalOnly()) {",br#"if(link_role=="" && host && LobbyIsLocalOnly() && !LobbyGetHonourMode()) {"#),
        (b"string local_player_notice;", b"string local_player_notice; bool opening_shared_game = false;"),
        (br#"local_player_notice = LobbyOpenToNetwork() ? "Online hosting enabled" : "Could not enable online hosting";"#,
         br#"bool accepted = LobbyOpenToNetwork();
            opening_shared_game = accepted && LobbyIsLocalOnly();
            local_player_notice = !accepted ? "Could not enable online hosting" :
                (opening_shared_game ? "Reopening this game online..." : "Online hosting enabled");"#),
        (b"void Update() {", br#"void Update() {
    if(opening_shared_game) {
        string problem = LichLink("party_status","");
        if(problem != "") {
            opening_shared_game = false;
            local_player_notice = problem.length() > 55 ? "Cannot share this game. See logfile.txt." : problem;
            BuildPlayerPauseMenu();
        }
    }"#),
        (b"if(primary && EditorEnabled()) {",br#"if(link_role=="" && primary && EditorEnabled()) {"#),
        (br#"    if(LobbyIsHost()) {
        AddCheckBox("Allow latecomers", content, "", 0.0f);"#,
        br#"    bool linked = LichLink("session","") != "";
    if(linked) {
        string late = LichLink("late_join","");
        if(late != "" && LobbyIsHost()) {
            AddCheckBox("Allow latecomers", content, "", 0.0f);
            if(late == "0") gui_elements[gui_elements.length()-1].ToggleElement();
        }
        PlayerTeamsNote("Team changes and spectator admissions apply after play resumes.", content);
    } else if(LobbyIsHost()) {
        AddCheckBox("Allow latecomers", content, "", 0.0f);"#),
        (b"LobbySetAllowLatecomers(!LobbyGetAllowLatecomers()); BuildPlayerTeamsMenu();",
          br#"if(LichLink("session","") == "") LobbySetAllowLatecomers(!LobbyGetAllowLatecomers());
        else if(LobbyIsHost()) LichLink("late_join", LichLink("late_join","") == "1" ? "close" : "open");
        BuildPlayerTeamsMenu();"#),
        (br#"        if(!player.bot && !player.placeholder) {
            JSON doc; doc.parseString(LobbyProfileView(player.id));"#,
         br#"        if(!linked && !player.bot && !player.placeholder) {
            JSON doc; doc.parseString(LobbyProfileView(player.id));"#),
        (b"if(watching && LobbyIsHost()) {",
         br#"if(linked && !(watching && LichLink("session","")=="host")) {
            if(player.bot) PlayerTeamsNote("Companion", row_content);
        } else if(watching && LobbyIsHost()) {"#),
    ]
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stock_menu_and_session_bindings_are_complete() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../content");
        let scripts = root.join("Data/Scripts");
        for group in [&MENU, &SETUP, &CARDS, &PERSONAL, &PLAY, &REQUESTS] {
            let name = std::str::from_utf8(group.name).unwrap();
            let mut source = std::fs::read_to_string(scripts.join(name))
                .unwrap()
                .replace("\r\n", "\n")
                .into_bytes();
            assert!(group.bind(&mut source), "{}", group.label);
        }
    }
}
