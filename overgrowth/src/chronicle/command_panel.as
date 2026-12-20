
// Command party. Host and guest share the same focus and cancellation logic.
bool link_panel = false, link_host = false, link_focus = false, link_copied = false;
string link_address = "", link_level = "", link_key = "";
int link_port = 57123, link_computers = 1, link_seats = 1;
int link_resume = -1, link_party = 0;
int link_delay = 4, link_prediction = 8;

void LinkOpen(bool host, const string &in level) {
    LichLink("cancel","");
    link_host = host;
    link_resume = -1;
    link_party = 0;
    link_level = level;
    link_key = host ? LichLink("code","") : "";
    link_panel = link_focus = true;
    link_copied = false;
}

void LinkBack() {
    bool pending = LichLink("busy","") != "";
    LichLink("cancel","");
    link_focus = true;
    if(!pending) {
        link_panel = false;
        link_key = "";
    }
}

void LinkUpdate() {
    UpdateKeyboardMouse();
    imGUI.update();
    if(GetInputPressed(0,"menu_cancel")) { LinkBack(); return; }
    if(LichLink("busy","") == "") return;
    string level = LichLink("poll","");
    if(level == "" && LichLink("busy","") == "") link_focus = true;
    if(level != "") {
        link_panel = false;
        link_key = "";
        this_ui.SendCallback(level);
    }
}

void LinkConnect() {
    if(link_host && link_resume>=0) {
        LichLink("continue", ""+link_resume+"\n"+link_port+"\n"+link_computers+"\n"+link_seats+"\n"+link_delay+"\n"+link_prediction+"\n"+link_key);
    } else if(link_host) {
        LichLink("host", link_level+"\n"+link_port+"\n"+link_computers+"\n"+link_delay+"\n"+link_prediction+"\n"+link_key);
    } else {
        LichLink("join", link_address+"\n"+link_seats+"\n"+link_prediction+"\n"+link_key);
    }
    link_focus = true;
}

void LinkDraw() {
    MPStyleBegin();
    vec2 display = ImGui_GetDisplaySize();
    float scale = display.y >= 1000 ? 1.2f : 1.0f;
    vec2 size(min(display.x - 32, 712*scale), min(display.y - 32, 568*scale));
    ImGui_SetNextWindowPos((display-size)*.5f, ImGuiSetCond_Always);
    ImGui_SetNextWindowSize(size, ImGuiSetCond_Always);
    ImGui_PushStyleVar(ImGuiStyleVar_WindowPadding,vec2(22,18)*scale);
    ImGui_PushStyleVar(ImGuiStyleVar_ItemSpacing,vec2(12,9)*scale);
    ImGui_Begin("Command Link", ImGuiWindowFlags_NoResize | ImGuiWindowFlags_NoMove |
        ImGuiWindowFlags_NoCollapse | ImGuiWindowFlags_NoSavedSettings | ImGuiWindowFlags_NoTitleBar);
    bool focus = link_focus;
    link_focus = false;
    if(focus) ImGui_SetWindowFocus();
    MPWindowScale(scale);
    MPPanelBackground();
    MPHeading(link_resume>=0 ? "Resume Command Link" : link_host ? "Host Command Link" : "Join Command Link",50);
    bool pending = LichLink("busy","") != "";
    bool submit = false;
    ImGui_BeginChild("##link_controls",vec2(0,-58*scale),false,ImGuiWindowFlags_NavFlattened);
    if(link_host) {
        ImGui_TextWrapped("Share your address, TCP port and invitation code privately. All guests must join before play begins.");
        ImGui_Separator();
        ImGui_TextColored(vec4(.97f,.85f,.53f,1), link_key);
        ImGui_SameLine();
        if(ImGui_Button(link_copied ? "Copied" : "Copy code")) {
            ImGui_SetClipboardText(link_key);
            link_copied = true;
        }
        if(!pending) {
            ImGui_SameLine();
            if(ImGui_Button("New code")) { link_key = LichLink("code",""); link_copied = false; }
            ImGui_PushItemWidth(min(225*scale,ImGui_GetContentRegionAvailWidth()*.44f));
            ImGui_InputInt("TCP port",link_port,1,10);
            if(link_resume>=0) {
                ImGui_SliderInt("Players here",link_seats,1,min(16,link_party-1),"%d");
                link_computers = min(link_computers,link_party-link_seats);
                ImGui_SliderInt("Guest computers",link_computers,1,link_party-link_seats,"%d");
            } else ImGui_SliderInt("Guest computers",link_computers,1,31,"%d");
            ImGui_SliderInt("Input delay",link_delay,1,32,"%d ticks");
            ImGui_PopItemWidth();
        } else ImGui_Text("Listening on TCP port "+link_port);
    } else if(!pending) {
        ImGui_Text("Host name or IP address");
        ImGui_PushItemWidth(-1);
        ImGui_InputText("##link_host",link_address,256);
        if(focus) ImGui_SetKeyboardFocusHere(-1);
        ImGui_Text("Invitation code");
        submit = ImGui_InputText("##link_code",link_key,129,ImGuiInputTextFlags_EnterReturnsTrue);
        ImGui_PopItemWidth();
        ImGui_TextWrapped("The default port is 57123. For another port, enter host:port.");
        ImGui_PushItemWidth(min(225*scale,ImGui_GetContentRegionAvailWidth()*.44f));
        ImGui_SliderInt("Players here",link_seats,1,16,"%d");
        ImGui_PopItemWidth();
    }
    if(!pending) {
        ImGui_PushItemWidth(min(225*scale,ImGui_GetContentRegionAvailWidth()*.44f));
        ImGui_SliderInt("Prediction",link_prediction,0,24,"%d ticks");
        ImGui_PopItemWidth();
        if(link_resume>=0) ImGui_TextWrapped("Resume with "+link_party+" players in total. Guests can download confirmed inputs. Earlier campaign or private mod progress needs a matching local recording.");
        else ImGui_TextWrapped("Each computer simulates the match at 120 ticks per second. Use zero prediction to wait for every input.");
    }
    string status = LichLink("notice","");
    if(status != "") {
        ImGui_Separator();
        ImGui_TextWrapped(status);
    }
    ImGui_EndChild();
    ImGui_Separator();
    if(!pending) {
        if(MPButton(link_host ? "Open invitation" : "Join game",vec2(ImGui_GetContentRegionAvailWidth()*.62f,42*scale),true) || submit)
            LinkConnect();
        if(link_host && focus) ImGui_SetKeyboardFocusHere(-1);
        ImGui_SameLine();
    }
    if(MPButton(pending ? "Cancel connection" : "Back",vec2(-1,42*scale))) LinkBack();
    if(pending && focus) ImGui_SetKeyboardFocusHere(-1);
    ImGui_End();
    ImGui_PopStyleVar(2);
    MPStyleEnd();
}
