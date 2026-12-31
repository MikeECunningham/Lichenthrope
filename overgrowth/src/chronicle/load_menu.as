// SPDX-License-Identifier: Apache-2.0
// The Load Game and Replays pages share the original menu stack.
#include "menu_common.as"
#include "multiplayer_menu_style.as"
#include "session_save_cards.as"
IMGUI@ imGUI;
bool films_open = false;
bool films_from_saves = false;
int film_page = 0;
bool auto_saves = false;
bool kept_run = false;
string history_note;
int deleting_auto = -1;
string auto_key;

void AutoAction(IMContainer@ line, int index, float x, float width, const string &in title, const string &in action, bool remove=false) {
    IMContainer button(action+"_"+index,width,78);
    line.addFloatingElement(button,action,vec2(x,27),5);
    CardRect(button,"bg",vec2(0),vec2(width,78),remove ? vec4(.34f,.10f,.07f,1) : vec4(.13f,.17f,.15f,1));
    IMText text(title,remove ? save_delete_font : card_info_font);
    text.setZOrdering(button.getZOrdering()+2);
    button.setAlignment(CACenter,CACenter);
    button.setElement(text);
    if(deleting_auto < 0) CardAction(button,IMMessage(action,index));
}

string AutoTitle(int index) {
    if(LichFilmLabel(index,8)!="run") return LichFilmLabel(index,0);
    for(int i=0; i<index; ++i)
        if(LichFilmLabel(i,8)=="run") return LichFilmLabel(index,0);
    return "Last game played";
}

void AutoConfirmation() {
    JSONValue data;
    data["mode"] = JSONValue(LichFilmLabel(deleting_auto,6));
    data["map"] = JSONValue(LichFilmLabel(deleting_auto,1));
    data["date"] = JSONValue(LichFilmLabel(deleting_auto,5));
    data["length"] = JSONValue(LichFilmLabel(deleting_auto,9)=="1" ? LichFilmLabel(deleting_auto,2) : "Checkpoint");
    SaveDeletePanel(AutoTitle(deleting_auto),data,false);
    for(uint i=0; i<save_labels.length(); ++i) save_labels[i].Fit();
    save_labels.resize(0);
}
const int films_per_page = 5;

void FilmCaption(IMContainer@ line, string name, string value, FontSetup font, vec2 pos, float limit) {
    IMText text(value,font);
    text.updateEngineTextObject();
    if(text.getSizeX()>limit) {
        font.size=max(18,int(float(font.size)*limit/text.getSizeX()));
        text.setFont(font);
    }
    line.addFloatingElement(text,name,pos,8);
}

void BuildFilms() {
    ClearControllerItems();
    gui_elements.resize(0);
    imGUI.clear();
    imGUI.setup();
    setBackGround();
    const int count = LichFilmCount(false);
    film_page = min(film_page,max(0,(count-1)/films_per_page));
    IMDivider list(DOVertical);
    list.setAlignment(CACenter,CACenter);
    list.append(IMText(auto_saves ? "Autosaves" : kept_run ? "Saved game" : "Replays",button_font));
    list.appendSpacer(30);
    int first = film_page * films_per_page;
    if(count == 0) {
        list.append(IMText(auto_saves ? "No autosaves yet" : "No replays yet",button_font_small));
        list.appendSpacer(25);
        list.append(IMText(auto_saves ? "Checkpoints and complete games appear here. Honour games are never saved." : "Completed games and saves with playback history will appear here.",card_info_font));
    }
    for(int i=first;i<first+films_per_page && i<count;++i) {
        float width = auto_saves ? 1800.0f : 1680.0f;
        IMContainer line(width,132);
        CardRect(line,"replay_background",vec2(0),vec2(width,132),save_panel,1);
        IMDivider row(DOHorizontal);
        row.setZOrdering(4);
        row.setAlignment(CALeft,CACenter);
        string count_text=LichFilmLabel(i,4);
        if(auto_saves) {
            bool current=LichFilmLabel(i,8)=="current";
            bool run=LichFilmLabel(i,8)=="run";
            bool playable=LichFilmLabel(i,9)=="1";
            CardRect(line,"accent",vec2(0),vec2(8,132),run ? save_sage : save_gold,2);
            FilmCaption(line,"name",AutoTitle(i),save_number_font,vec2(30,11),476);
            FilmCaption(line,"map",LichFilmLabel(i,1),card_info_font,vec2(30,70),476);
            string info=LichFilmLabel(i,6);
            if(info=="") info = run ? "Full game" : "Checkpoint";
            if(count_text!="") info += "    " + count_text + (count_text=="1"?" player":" players");
            FilmCaption(line,"mode",info,card_info_font,vec2(526,17),450);
            string detail=LichFilmLabel(i,5);
            if(playable) detail+="    " + LichFilmLabel(i,2);
            FilmCaption(line,"date",detail,save_small_font,vec2(526,75),450);
            if(playable && !Online_IsActive()) {
                AutoAction(line,i,985,143,"Watch","watch_film");
                if(!current) AutoAction(line,i,1140,189,"Take over","play_film");
                if(atoi(count_text)>1) AutoAction(line,i,1341,124,"Host","host_film");
            }
            if(current) AutoAction(line,i,1140,189,"Load","load_current");
            AutoAction(line,i,1477,130,"Keep","keep_auto");
            AutoAction(line,i,1619,157,"Delete","delete_auto",true);
        } else {
            FilmCaption(line,"name",LichFilmLabel(i,0),button_font_small,vec2(32,13),555);
            FilmCaption(line,"map",LichFilmLabel(i,1),card_info_font,vec2(32,74),298);
            FilmCaption(line,"length",LichFilmLabel(i,2),card_date_font,vec2(600,20),120);
            FilmCaption(line,"date",LichFilmLabel(i,5),card_date_font,vec2(345,80),380);
            row.appendSpacer(735);
            AddButton("Watch",row,"null",button_background_diamond,false,295,65,mouseover_scale_button,IMMessage("watch_film",i));
            AddButton("Take over",row,"null",button_background_diamond,false,380,55,mouseover_scale_button,IMMessage("play_film",i));
            if(count_text!="" && count_text!="1") AddButton("Host",row,"null",button_background_diamond,false,245,57,mouseover_scale_button,IMMessage("host_film",i));
            line.setElement(row);
        }
        list.append(line);
        list.appendSpacer(12);
    }
    if(count > 0 || history_note!="") {
        list.appendSpacer(8);
        string tip = "Take over or host from the last recorded tick. Your original stays saved.";
        if(auto_saves) tip = "Up to " + LichFilmLabel(-1,11) + " recent saves. Keep makes a permanent slot. Continue keeps its checkpoint.";
        if(auto_saves && history_note!="") tip=history_note;
        IMContainer footer(1680,66);
        CardRect(footer,"background",vec2(0),vec2(1680,66),save_panel);
        IMText note(tip,card_date_font);
        note.setZOrdering(6);
        footer.setAlignment(CACenter,CACenter);
        footer.setElement(note);
        list.append(footer);
    }
    list.appendSpacer(24);
    IMDivider actions(DOHorizontal);
    if(deleting_auto<0) {
    if(first>0) AddButton("Previous",actions,"null",button_background_diamond,false,420,75,mouseover_scale_button,IMMessage("film_prev"));
    if(first+films_per_page<count) AddButton("Next",actions,"null",button_background_diamond,false,300,81,mouseover_scale_button,IMMessage("film_next"));
    AddButton("Back",actions,"null",button_background_diamond,false,310,75,mouseover_scale_button,IMMessage("save_back"));
    list.append(actions);
    } else list.appendSpacer(100);
    imGUI.getMain().setAlignment(CACenter,CACenter);
    imGUI.getMain().setElement(list);
    controller_wraparound=true;
    if(deleting_auto>=0) AutoConfirmation();
}
bool HasFocus() { return false; }
bool CanGoBack() {
    if(link_panel) { LinkBack(); return false; }
    if(deleting_auto>=0) {
        deleting_auto=-1;
        auto_key="";
        BuildFilms();
        return false;
    }
    if(films_open && films_from_saves) {
        if(auto_saves || kept_run) {
            auto_saves=false;
            kept_run=false;
            history_note="";
            ReadSaveIndex();
            save_first_row=0;
            LichFilmCount(true);
        }
        films_open = false;
        films_from_saves = false;
        LichFilmBrowse(true,false);
        BuildSaveCards();
        return false;
    }
    return films_open || !CancelSaveCardConfirmation();
}
void Initialize() {
    @imGUI = CreateIMGUI();
    films_open = LichFilmBrowse(false,false);
    if(films_open) {
        LichFilmCount(true);
        BuildFilms();
    } else OpenSaveCards(false, Online_IsActive() ? "" : "Replays", true);
}
void Dispose() {
    if(link_panel) LichLink("cancel","");
    ClearControllerItems();
    imGUI.clear();
}
void LinkResume(int index) {
    int seats=atoi(LichFilmLabel(index,4));
    if(seats<2) return;
    LinkOpen(true,"");
    link_resume=index;
    link_party=seats;
    link_seats=1;
}
void Update() {
    if(link_panel) { LinkUpdate(); return; }
    while(imGUI.getMessageQueueSize() > 0) {
        IMMessage@ msg = imGUI.getNextMessage();
        if(msg.name == "save_back") {
            if(CanGoBack()) this_ui.SendCallback("back");
        } else if(deleting_auto>=0) {
            if(msg.name=="cancel_save") CanGoBack();
            else if(msg.name=="confirm_delete") {
                history_note="";
                string result = LichLink("delete_auto",auto_key);
                deleting_auto=-1;
                auto_key="";
                BuildFilms();
                if(result!="ok") QueueBasicPopup("Could not delete this game",LichLink("notice",""));
            }
            return;
        } else if(!films_open && BrowsingSaves() && msg.name=="autosaves") {
            if(LichLink("autosaves","")!="ok") {
                QueueBasicPopup("Autosaves unavailable",LichLink("notice",""));
                return;
            }
            films_from_saves=true;
            films_open=true;
            auto_saves=true;
            history_note="";
            film_page=0;
            BuildFilms();
        } else if(!films_open && BrowsingSaves() && msg.name == "save_extra" && !Online_IsActive()) {
            films_from_saves = true;
            films_open = true;
            film_page = 0;
            LichFilmBrowse(true,true);
            LichFilmCount(true);
            BuildFilms();
        } else if(!films_open && BrowsingSaves() && msg.name=="choose_save_card" && !Online_IsActive()) {
            int slot=msg.getInt(0);
            JSONValue data=SaveCaption(slot);
            if(slot>0 && data.isMember("run") && data["run"].asBool()) {
                if(LichLink("saved_run",""+slot)!="ok") {
                    QueueBasicPopup("Saved game unavailable",LichLink("notice",""));
                    return;
                }
                kept_run=true;
                films_open=true;
                films_from_saves=true;
                film_page=0;
                BuildFilms();
                return;
            }
            SaveCardMessage(msg);
        } else if(!films_open) SaveCardMessage(msg);
        else if(auto_saves && msg.name=="keep_auto") {
            int index=msg.getInt(0);
            if(index<0 || index>=LichFilmCount(false)) return;
            string slot=LichLink("keep_auto",LichFilmLabel(index,7));
            history_note=slot=="" ? LichLink("notice","") : "Kept in Slot "+slot+". Find it under Load game.";
            BuildFilms();
            return;
        } else if(auto_saves && msg.name=="load_current") {
            int index=msg.getInt(0);
            if(index<0 || index>=LichFilmCount(false) || LichFilmLabel(index,8)!="current") return;
            if(SessionSaveCard(0,"image")!=LichFilmLabel(index,10)) {
                LichLink("autosaves","");
                history_note="This checkpoint has changed. Select it again.";
            } else if(SessionLoad(0)) return;
            else history_note=SessionSaveStatus();
            BuildFilms();
            return;
        } else if(auto_saves && msg.name=="delete_auto") {
            int index=msg.getInt(0);
            if(index<0 || index>=LichFilmCount(false)) return;
            deleting_auto=index;
            auto_key=LichFilmLabel(index,7);
            BuildFilms();
            return;
        } else if(msg.name=="host_film") {
            LinkResume(msg.getInt(0));
            return;
        }
        else if(msg.name == "watch_film" || msg.name == "play_film") {
            string level = LichFilmOpen(msg.getInt(0),msg.name=="play_film");
            if(level!="") {
                this_ui.SendCallback(level);
                return;
            }
            QueueBasicPopup("Replay unavailable",LichFilmLabel(-1,3));
        } else if(msg.name=="shift_menu" && msg.getInt(0)!=0) {
            int next = max(0,min(film_page+(msg.getInt(0)>0 ? 1 : -1),(LichFilmCount(false)-1)/films_per_page));
            if(next!=film_page) { film_page=next; BuildFilms(); }
        } else if(msg.name=="film_prev" && film_page>0) {
            --film_page;
            BuildFilms();
        } else if(msg.name=="film_next" && (film_page+1)*films_per_page<LichFilmCount(false)) {
            ++film_page;
            BuildFilms();
        }
    }
    UpdateController();
    imGUI.update();
    if(!films_open) UpdateSaveCards();
    else if(deleting_auto<0 && LichFilmCount(false)>films_per_page) UpdateKeyboardMouse();
}
void Resize() {
    imGUI.doScreenResize();
    if(films_open) BuildFilms();
    else BuildSaveCards();
}
void DrawGUI() { imGUI.render(); if(link_panel) LinkDraw(); }
void Draw() {}
void Init(string str) {}
void ScriptReloaded() { Initialize(); }
