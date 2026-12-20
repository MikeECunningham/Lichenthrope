#include <UserInput/keyTranslator.h>
#include <iostream>
#include <string>
int main(){
    InitKeyTranslator();
    for(int i=0;i<SDL_NUM_SCANCODES;i++){
        const SDL_Scancode code=SDL_Scancode(i);
        const char* name=SDLScancodeToString(code);
        if(!name)continue;
        std::cout<<i<<" "<<name<<" "<<StringToSDLScancode(name)<<" "
                 <<StringToSDLScancode(SDL_GetScancodeName(code))<<" "
                 <<SDLLocaleAdjustedStringFromScancode(code)<<" "<<StringFromInput(name)<<"\n";
    }
    for(int i=0;i<=ControllerInput::NONE;i++){
        auto input=ControllerInput::Input(i);
        auto label=StringFromControllerInput(input);
        std::cout<<"pad "<<i<<" "<<label<<" "<<SDLStringToController(label.c_str())<<" "
                 <<ControllerToSDLControllerButton(input)<<" "<<ControllerToSDLControllerAxis(input)<<"\n";
    }
    for(int i=-3;i<=29;i++){
        const std::string key="mouse"+std::to_string(i);
        std::cout<<key<<" "<<StringFromMouseButton(i)<<" "<<StringFromMouseString(key)<<" "<<StringFromInput(key)<<"\n";
    }
    for(auto s:{"mousescrollleft","mousescrollright","mousescrollup","mousescrolldown"})
        std::cout<<StringFromMouseString(s)<<"\n";
}
