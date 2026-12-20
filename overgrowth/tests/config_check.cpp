// SPDX-License-Identifier: Apache-2.0
// Compiled twice by config_check.py. Only the platform file helpers are
// replaced. Inputs are existing saves, outputs live in a temporary directory.
#include <algorithm>
#include <cassert>
#include <cstdint>
#include <cstring>
#include <fstream>
#include <iostream>
#include <map>
#include <sstream>
#include <string>
#include <vector>

#include "config_header.inc"
Config config;
Resolution::Resolution(int width,int height):w(width),h(height){}
bool strmtch(const char* a,const char* b){return std::strcmp(a,b)==0;}
int64_t GetDateModifiedInt64(const char*){return 1;}
bool AreSame(const char* a,const char* b){return strmtch(a,b);}
void CreateParentDirs(const char*){}
void my_ifstream_open(std::ifstream& f,const char* path,std::ios_base::openmode mode){f.open(path,mode);}
void my_ofstream_open(std::ofstream& f,const std::string& path){f.open(path);}
#define LOGI if(false) std::cerr
#include "config_impl.inc"

static void field(const std::string& value){
    std::cout<<value.size()<<":"<<value;
}
static void state(Config& cfg){
    std::cout<<"state "<<cfg.HasChangedSinceLastSave()<<" "<<cfg.map_.size()<<" "<<cfg.shadow_map_.size()<<"\n";
    for (const auto* table:{&cfg.map_,&cfg.shadow_map_}){
        for (const auto& entry:*table){
            field(entry.first);
            field(entry.second.data.raw());
            field(cfg[entry.first].raw());
            std::cout<<entry.second.order<<"\n";
        }
    }
}
static void defaults(Config& cfg,const std::string& text,bool fill,bool shadow){
    std::istringstream stream(text);
    assert(cfg.Load(stream,fill,shadow));
    std::cout<<"stream "<<stream.rdstate()<<"\n";
    state(cfg);
}
static void save(Config& cfg,const std::string& path){
    assert(cfg.Save(path));
    assert(!cfg.HasChangedSinceLastSave());
    Config readback;
    assert(readback.Load(path));
    state(readback);
}
static void presets(){
    for (const auto& label:config.GetSettingsPresets()) field(label);
    for (const auto& label:config.GetDifficultyPresets()) field(label);
    auto* graphics=Config::GetPresets();
    for (int i=0;i<4;++i) state(graphics[i]);
    Config local;
    for (const char* name:{"Custom","Low","Reduced","Medium","High","Invalid"}){
        local.SetSettingsToPreset(name);
        field(local.GetSettingsPreset());
        state(config);
        config.has_changed_since_save=false;
        local.SetSettingsToPreset(name);
        state(config);
    }
    // A preset can be externally edited through the game's public map.
    graphics[2].GetRef("simple_fog")="03";
    config.SetSettingsToPreset("Medium");
    field(config.GetSettingsPreset());
    defaults(config,"simple_fog: 0",false,true);
    config.SetSettingsToPreset("Medium");
    field(config.GetSettingsPreset());
    for (bool ledge:{false,true}) {
        for (const char* name:{"invalid","Casual","Hardcore","Expert","Nightmare","Casual"}){
            local.SetDifficultyPreset(name,ledge);
            field(local.GetDifficultyPreset(false));
            field(local.GetDifficultyPreset(true));
            field(local.GetClosestDifficulty());
            state(local);
        }
    }
    for (const char* level:{"-1","0","0.499","0.5 suffix","0.999","1","1.5","yes","true","no"}){
        for (const char* speed:{"0.79","0.8","0.99","1.0","2","invalid"}){
            local.GetRef("game_difficulty")=level;
            local.GetRef("global_time_scale_mult")=speed;
            field(local.GetDifficultyPreset());
            field(local.GetClosestDifficulty());
        }
    }
}
int main(int argc,char** argv){
    presets();
    for (int i=1;i<argc;++i){
        Config cfg;
        assert(cfg.Load(argv[i]));
        const std::string prefix=std::to_string(i);
        state(cfg);
        save(cfg,prefix+"-loaded");
        defaults(cfg,"foo: default\nkey: first\nkey: second\nx:\n",true,false);
        defaults(cfg,"foo: skip\nnew: value\nnew: second\n",true,true);
        defaults(cfg,"foo: override\nkey: other\n",false,true);
        cfg.RemoveConfig("x");
        save(cfg,prefix+"-overlay");
        for (int k=0;k<90;++k) cfg.GetRef("sample"+std::to_string(k))=k;
        cfg.SetDifficultyPreset("Nightmare",false);
        save(cfg,prefix+"-updated");
    }
}
