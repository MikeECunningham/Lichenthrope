static_assert(ControllerInput::A==0 && ControllerInput::L_STICK_X==15 &&
              ControllerInput::L_STICK_XN==22 && ControllerInput::NONE==30 &&
              SDL_CONTROLLER_BUTTON_DPAD_RIGHT==14 && SDL_CONTROLLER_AXIS_TRIGGERRIGHT==5,
              "Check keymap.rs against SDL and ControllerInput");
extern "C" {
void lich_init_keys();
int lich_key_code(const char*,size_t,int);
const char* lich_key_name(int);
int lich_button_to_input(int);
int lich_axis_to_input(int);
int lich_input_to_button(int);
int lich_input_to_axis(int);
int lich_controller_from_name(const char*);
void lich_input_label(int,int,const char*,size_t,void*,void(*)(void*,const char*,size_t));
}
void InitKeyTranslator(){
    lich_init_keys();
}
namespace {
void TakeLabel(void* out,const char* data,size_t len){static_cast<std::string*>(out)->assign(data,len);}
std::string BindingLabel(int kind,int value,const std::string& text={}){
    std::string out;
    lich_input_label(kind,value,text.data(),text.size(),&out,TakeLabel);
    return out;
}
}
SDL_Scancode StringToSDLScancode(const std::string& s){
    return SDL_Scancode(lich_key_code(s.data(),s.size(),SDL_SCANCODE_SYSREQ));
}
const char* SDLScancodeToString(SDL_Scancode key){return lich_key_name(key);}
const char* SDLKeycodeToString(SDL_Keycode keycode){return lich_key_name(SDL_GetScancodeFromKey(keycode));}
std::string StringFromInput(const std::string& s){return BindingLabel(0,0,s);}
std::string SDLLocaleAdjustedStringFromScancode(SDL_Scancode code){return BindingLabel(1,code);}
std::string StringFromMouseButton(int button){return BindingLabel(2,button);}
std::string StringFromMouseString(const std::string& text){return BindingLabel(3,0,text);}
std::string StringFromControllerInput(ControllerInput::Input input){return BindingLabel(4,input);}
ControllerInput::Input SDLControllerButtonToController(SDL_GameControllerButton code){
    return ControllerInput::Input(lich_button_to_input(code));
}
ControllerInput::Input SDLControllerAxisToController(SDL_GameControllerAxis code){
    return ControllerInput::Input(lich_axis_to_input(code));
}
SDL_GameControllerButton ControllerToSDLControllerButton(ControllerInput::Input input){
    return SDL_GameControllerButton(lich_input_to_button(input));
}
SDL_GameControllerAxis ControllerToSDLControllerAxis(ControllerInput::Input input){
    return SDL_GameControllerAxis(lich_input_to_axis(input));
}
ControllerInput::Input SDLStringToController(const char* name){
    return ControllerInput::Input(lich_controller_from_name(name));
}
