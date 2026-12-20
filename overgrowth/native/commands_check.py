"""Run both key command dispatchers against the same sampled SDL events."""
from pathlib import Path
import os
import re
import shlex
import subprocess
import commands

HERE=Path(__file__).resolve().parents[1]
ROOT=Path(os.environ.get("OVERDONE_SOURCE",HERE.parents[1]/"overgrowth-online")).resolve()
OUT=HERE.parent/"target/chords"
OUT.mkdir(parents=True,exist_ok=True)
cpp=shlex.split(os.environ.get("CXX","c++"))
sdl=shlex.split(subprocess.check_output(["pkg-config","--cflags","--libs","sdl2"],text=True))
src=(ROOT/commands.SOURCE).read_text()
subprocess.run(["rustc","--edition=2024","-O","--crate-type=staticlib",HERE/"src/commands.rs",
                "-o",OUT/"chord.a"],check=True)
pre=r"""
#include <UserInput/keycommands.h>
#include <cstdlib>
#include <cstdio>
#include <cstring>
#include <iostream>
#include <random>
#include <algorithm>
#define LOGW std::cerr
#define FatalError(...) abort()
#define FormatString snprintf
const uint32_t KIMF_ANY=0x0fffffff;
struct Keyboard {
    enum {CTRL};
    bool down[SDL_NUM_SCANCODES];
    uint32_t modes;
    uint32_t GetModes()const{return modes;}
    bool isScancodeDown(SDL_Scancode code,uint32_t mode)const{return (mode&modes) && down[code];}
};
SDL_Scancode StringToSDLScancode(std::string s){return SDL_GetScancodeFromName(s.c_str());}
unsigned long djb2_string_hash(const char* s){
    unsigned long h=5381;
    while(*s)h=h*33+*s++;
    return h;
}
using namespace KeyCommand;
"""
names=re.findall('AddPairToHash\\("([^"]+)"',src)
post=r"""
int main(){
    std::mt19937 rng(5317);
    Keyboard state{};
    const char* groups[]={"","ctrl + ","cmd+","shift + ","alt+","ctrl+shift+","alt + ctrl + shift + "};
    const char* names[]={ /*NAMES*/ };
    Initialize();
    for(int n=0;n<12;++n){
        for(auto name:names){
            std::string line=std::string(groups[rng()%7])+char('a'+rng()%12)+" : "+name+"  ";
            BindString(line.c_str());
        }
        FinalizeBindings();
        for(int i=0;i<kNumLabels;++i)puts(GetDisplayText(i));
        for(int k=0;k<512;++k){
            if(k%3==0)ClearKeyPresses();
            state.modes=rng()%16;
            SDL_Keysym key{};
            key.scancode=SDL_Scancode(SDL_SCANCODE_A+rng()%12);
            for(auto& d:state.down)d=rng()%3==0;
            HandleKeyDownEvent(state,key);
            for(int i=0;i<kNumLabels;++i){
                auto mask=rng()%16;
                fputc('0'+CheckDown(state,i,mask)+2*CheckPressed(state,i,mask),stdout);
            }
            fputc('\n',stdout);
        }
    }
}
""".replace("/*NAMES*/",",".join(f'"{name}"' for name in names))


def run(rust):
    unit=commands.patch(src) if rust else src
    code=pre+unit[unit.index("using namespace KeyCommand;"):]+post
    exe=OUT/("port" if rust else "native")
    link=[OUT/"chord.a","-ldl","-lpthread"] if rust else []
    subprocess.run([*cpp,"-std=c++17","-O2","-I",ROOT/"Source","-x","c++","-","-x","none",*link,*sdl,"-o",exe],
                   check=True,text=True,input=code)
    return subprocess.check_output([exe],timeout=20)


native,rust=run(False),run(True)
assert native==rust
assert len(names)>40
print(len(names),"command labels, 6,144 keyboard states match,",len(rust),"bytes")
