// SPDX-License-Identifier: Apache-2.0
// The Load Game and Replays pages share the original menu stack.
#include "menu_common.as"
#include "multiplayer_menu_style.as"
#include "session_save_cards.as"
IMGUI@ imGUI;
bool films_open = false;
bool films_from_saves = false;
int film_page = 0;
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
    imGUI.clear();
    imGUI.setup();
    const int count = LichFilmCount(false);
    IMDivider list(DOVertical);
    list.setAlignment(CACenter,CACenter);
    list.append(IMText("Replays",button_font));
    list.appendSpacer(30);
    int first = film_page * films_per_page;
    if(count == 0) {
        list.append(IMText("No recordings yet",button_font_small));
        list.appendSpacer(25);
        list.append(IMText("Saved timelines and recordings in your Replays folder will appear here.",card_info_font));
    }
    for(int i=first;i<first+films_per_page && i<count;++i) {
        IMContainer line(1680,132);
        IMImage shade(white_background);
        shade.setSize(vec2(1680,132));
        shade.setColor(vec4(0.032f,0.026f,0.022f,0.87f));
        line.addFloatingElement(shade,"replay_background",vec2(0),1);
        IMDivider row(DOHorizontal);
        row.setZOrdering(4);
        row.setAlignment(CALeft,CACenter);
        FilmCaption(line,"name",LichFilmLabel(i,0),button_font_small,vec2(32,13),555);
        FilmCaption(line,"map",LichFilmLabel(i,1),card_info_font,vec2(32,74),675);
        string count_text=LichFilmLabel(i,4);
        FilmCaption(line,"length",LichFilmLabel(i,2),card_date_font,vec2(600,20),120);
        row.appendSpacer(735);
        AddButton("Watch",row,"null",button_background_diamond,false,295,65,mouseover_scale_button,IMMessage("watch_film",i));
        AddButton("Take over",row,"null",button_background_diamond,false,380,55,mouseover_scale_button,IMMessage("play_film",i));
        if(count_text!="") AddButton("Host",row,"null",button_background_diamond,false,245,57,mouseover_scale_button,IMMessage("host_film",i));
        line.setElement(row);
        list.append(line);
        list.appendSpacer(12);
    }
    if(count > 0) {
        list.appendSpacer(8);
        list.append(IMText("Take over or host from the last recorded tick. Your original stays saved.",card_date_font));
    }
    list.appendSpacer(24);
    IMDivider actions(DOHorizontal);
    if(first>0) AddButton("Previous",actions,"null",button_background_diamond,false,420,75,mouseover_scale_button,IMMessage("film_prev"));
    if(first+films_per_page<count) AddButton("Next",actions,"null",button_background_diamond,false,300,81,mouseover_scale_button,IMMessage("film_next"));
    AddButton("Back",actions,"null",button_background_diamond,false,310,75,mouseover_scale_button,IMMessage("save_back"));
    list.append(actions);
    imGUI.getMain().setAlignment(CACenter,CACenter);
    imGUI.getMain().setElement(list);
    controller_wraparound=true;
}
bool HasFocus() { return false; }
bool CanGoBack() {
    if(link_panel) { LinkBack(); return false; }
    if(films_open && films_from_saves) {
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
    } else OpenSaveCards(false, Online_IsActive() ? "" : "Replays");
    setBackGround();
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
        } else if(!films_open && msg.name == "save_extra" && !Online_IsActive()) {
            films_from_saves = true;
            films_open = true;
            film_page = 0;
            LichFilmBrowse(true,true);
            LichFilmCount(true);
            BuildFilms();
        } else if(!films_open) SaveCardMessage(msg);
        else if(msg.name=="host_film") {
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
}
void Resize() {
    imGUI.doScreenResize();
    if(films_open) BuildFilms();
    else BuildSaveCards();
    setBackGround();
}
void DrawGUI() { imGUI.render(); if(link_panel) LinkDraw(); }
void Draw() {}
void Init(string str) {}
void ScriptReloaded() { Initialize(); }
