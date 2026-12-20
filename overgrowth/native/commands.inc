static_assert(kMaxKeyEvents==4 && kDisplayTextBufSize==32 && sizeof(KeyEvent)==12 && sizeof(Command)==88 &&
              kPressed==0 && kDown==1 && kUp==2 && SDL_SCANCODE_LCTRL==224 && SDL_SCANCODE_RCTRL==228 &&
              SDL_SCANCODE_LSHIFT==225 && SDL_SCANCODE_RSHIFT==229 && SDL_SCANCODE_LALT==226 && SDL_SCANCODE_RALT==230,
              "Key command ABI changed");
namespace {
extern "C" {
using DownKey=bool(*)(const Keyboard*,int);
static bool Down(const Keyboard* keys,int sc){return keys->isScancodeDown(SDL_Scancode(sc),KIMF_ANY);}
static int KeyCode(const char* s,size_t n) {
    const auto key=StringToSDLScancode(std::string(s,n));
    return key==SDL_SCANCODE_SYSREQ?-1:int(key);
}
int lich_chord_bind(const char*,int(*)(const char*,size_t));
void lich_chord_order();
void lich_chord_press(int,const Keyboard*,DownKey);
bool lich_chord_check(int,bool,uint32_t,uint32_t,const Keyboard*,DownKey);
void lich_chord_clear(bool);
const char* lich_chord_display(int);
}
}
Command::Command(): display_text{},key_events{},num_key_events(0),state(kUp){}
void KeyCommand::Initialize(){lich_chord_clear(true);}
void KeyCommand::FinalizeBindings(){lich_chord_order();}
void KeyCommand::BindString(const char* bind){
    const int status=lich_chord_bind(bind,KeyCode);
    if(status<0) FatalError("Error","Invalid key binding: %s",bind);
    if(status==0) LOGW << "Unrecognized binding " << bind << std::endl;
}
void KeyCommand::HandleKeyDownEvent(const Keyboard& keyboard, SDL_Keysym key) {
    lich_chord_press(key.scancode,&keyboard,Down);
}
bool KeyCommand::CheckPressed(const Keyboard& keyboard,int label,const uint32_t modes){
    return label>=0 && label<kNumLabels && lich_chord_check(label,true,keyboard.GetModes(),modes,&keyboard,Down);
}
bool KeyCommand::CheckDown(const Keyboard& keyboard,int label,const uint32_t modes){
    return label>=0 && label<kNumLabels && lich_chord_check(label,false,keyboard.GetModes(),modes,&keyboard,Down);
}
const char* KeyCommand::GetDisplayText(int label){return label>=0 && label<kNumLabels?lich_chord_display(label):"";}
void KeyCommand::ClearKeyPresses(){lich_chord_clear(false);}
