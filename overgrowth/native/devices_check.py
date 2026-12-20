"""Exercise both device layers with the same generated SDL events and timestamps."""
import os
from pathlib import Path
import shlex
import subprocess

import joystick
import keyboard
import mouse
from check_crates import workspace_crate

HERE = Path(__file__).resolve().parents[1]
ROOT = Path(os.environ.get("OVERDONE_SOURCE", HERE.parents[1] / "overgrowth-online")).resolve()
OUT = HERE.parent / "target/device-check"
OUT.mkdir(exist_ok=True, parents=True)
cpp = shlex.split(os.environ.get("CXX", "c++"))
sdl = shlex.split(subprocess.check_output(["pkg-config", "--cflags", "--libs", "sdl2"], text=True))
pre = r"""
#include <UserInput/keyboard.h>
#include <UserInput/joystick.h>
#include <UserInput/mouse.h>
#include <cstring>
#include <cmath>
#include <iostream>
#include <sstream>
#include <random>
#define LOGE std::cerr
static unsigned now;
unsigned SDL_TS_GetTicks() {return now;}
static void emit(uint32_t x){fwrite(&x,sizeof(x),1,stdout);}
static void real(float x){fwrite(&x,sizeof(x),1,stdout);}
"""
post = r"""
int main(){
    SDL_setenv("SDL_VIDEODRIVER","dummy",1);
    if(SDL_Init(SDL_INIT_VIDEO)!=0)return 1;
    std::mt19937 r(179);
    ControllerInput::Input axes[ControllerInput::NONE];
    Joystick j(1);
    for(unsigned i=0;i<ControllerInput::NONE;++i){
        axes[i]=ControllerInput::Input(i);
        j.ProcessBinding(axes[i],"menu_"+std::to_string(i%6));
        j.ProcessBinding(axes[i],"move");
    }
    uint64_t menu=160;
    Keyboard k;
    k.keycode_input_buffer_sequence_counter=65521;
    now=0xfffff100;
    Mouse m;
    m.button_input_buffer_sequence_counter=65529;
    for(unsigned i=0;i<8192;++i){
        SDL_Keysym key{};
        key.scancode=SDL_Scancode(i%5 ? (r()%105+4) : 224+(r()%8));
        key.sym=SDL_GetKeyFromScancode(key.scancode);
        key.mod=r()%256;
        if(i%32==0){
            memset(k.key_queue,0,sizeof(k.key_queue));
            k.key_queue_length=0;
        }
        if(r()%7==0)k.clearBasicKeyPresses();
        if(r()%5==0)k.clearKeyPresses();
        k.SetMode(r()%7);
        if(r()%3){
            k.handleKeyDownFirst(key);
            k.handleKeyDown(key,r()%2);
        } else {
            k.handleKeyUp(key);
        }
        k.Update((r()%100)/100.f);
        real(k.last_key_delay);
        emit(k.key_queue_length);
        fwrite(k.key_queue,1,k.key_queue_length,stdout);
        for(unsigned mask:{1,2,3,0x0fffffff}){
            auto code=i%4==0 ? 1000+int(r()%4) : key.sym;
            int combo=r() & (Keyboard::SHIFT|Keyboard::CTRL|Keyboard::GUI);
            emit(k.isKeycodeDown(code,mask) |
                k.wasKeycodePressed(code,mask)<<1 | k.wasScancodePressed(key.scancode,mask)<<2 |
                k.isScancodeDown(key.scancode,mask)<<3 | k.isKeycodeCombinationDown(combo,code,mask)<<4 |
                k.wasKeycodeCombinationPressed(combo,code,mask)<<5 |
                k.isScancodeCombinationDown(combo,key.scancode,mask)<<6);
        }
        for(const auto& a:k.GetKeyboardInputs()){
            emit(a.s_id);emit(a.scancode);emit(a.keycode);emit(a.mod);
        }
        auto axis=axes[r()%ControllerInput::NONE];
        float v=int(axis)>=19?float(int(r()%65536)-32768):(r()%11)*.1f;
        if(i%80==0)j.deadzone=(r()%101)*.01f;
        emit(j.HandleInputChange(axis,v,i,menu));
        emit(menu);emit(j.LastMenuPress());
        real(j.GetButtonDown("move"));
        for(int n=0;n<6;++n){
            auto key="menu_"+std::to_string(n);
            real(j.GetButtonDown(key));
            emit(j.MenuBindingPredates(key,menu));
        }
        for(const auto& a:j.GetJoystickInputs()){
            emit(a.s_id);emit(a.input);real(a.depth);
        }
        now+=r()%67;
        if(r()%3==0)m.Update();
        int index=(i/4)%Mouse::NUM_BUTTONS+1;
        if(i%2)m.MouseUpEvent(index);
        else m.MouseDownEvent(index);
        int x=r()%8,y=r()%8;
        m.MouseWheelEvent(x,y);
        emit(m.wheel_delta_x_);emit(m.wheel_delta_y_);
        for(int n=0;n<Mouse::NUM_BUTTONS;++n){
            emit(m.mouse_down_[n]);emit(m.mouse_double_click_[n]);
        }
        for(const auto& a:m.GetMouseInputs()){
            emit(a.s_id);emit(a.button);
        }
    }
    SDL_Quit();
}
"""


def run(port):
    exe = OUT / ("port" if port else "native")
    code = pre
    link = []
    if port:
        lib = OUT / "devices.a"
        subprocess.run(["rustc", "--edition=2024", *workspace_crate("lichenthrope-platform"),
                        "--crate-type=staticlib", "-O", HERE / "tests/fixtures/devices_trace.rs",
                        "-o", lib], check=True)
        link.extend([lib, "-ldl", "-pthread", "-ludev", "-lm"])
    for device, start in ((keyboard, "InputModeStackElement::"),
                          (mouse, "Mouse::Mouse()"), (joystick, "Joystick::Joystick")):
        source = (ROOT / device.SOURCE).read_text()
        if port:
            source = device.patch(source)
            # The window API is outside this trace. Keep the declarations
            # of the pointer-free transition adapters with the event driver.
            if device is mouse:
                code += source[source.index("static_assert(sizeof(Mouse::MousePress)"):
                               source.index("bool WindowPointer::MenuPosition")]
        code += source[source.index(start):] + "\n"
    unit = exe.with_suffix(".cpp")
    unit.write_text(code+post)
    subprocess.run([*cpp,"-O3","-std=c++17","-I",ROOT/"Source",unit,"-o",exe,
                    "-Wl,--gc-sections", *link, *sdl],check=True)
    return subprocess.check_output([exe])


original, translated = run(False), run(True)
if original != translated:
    offset = next((i for i,(a,b) in enumerate(zip(original,translated)) if a!=b),min(len(original),len(translated)))
    raise SystemExit(f"First mismatch at {offset}, {original[offset:offset+12].hex()} vs {translated[offset:offset+12].hex()}")
print(f"8,192 keyboard, mouse and controller steps match, {len(original)} bytes")
