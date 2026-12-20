// SPDX-License-Identifier: Apache-2.0
// The config maps are also used directly by the console and settings GUI.
// All text below is borrowed from those maps or from a live stream line.
namespace {
struct ConfigText {
    const char* ptr;
    size_t len;
    ConfigText(const std::string& s):ptr(s.data()),len(s.size()){}
    ConfigText():ptr(nullptr),len(0){}
    std::string str() const {return len?std::string(ptr,len):std::string();}
};
struct ConfigLine { ConfigText key,value; int order; };
struct Setting { ConfigText key,expected,current; int preset; };
struct ConfigReader {
    Config& config;
    std::istream& file;
    std::string line;
};
struct Difficulty {float level,time_scale; bool tutorials,ledge;};
struct ConfigSink {void* ctx; void (*put)(void*,ConfigText);};
using ConfigWrite=void (*)(void*,int,ConfigText,ConfigText);
extern "C" {
void lich_config_parse(ConfigReader*,bool,bool,int (*)(ConfigReader*,ConfigText*),
                       int (*)(ConfigReader*,ConfigText),void (*)(ConfigReader*,bool,ConfigText,ConfigText,int));
void lich_config_save(ConfigLine*,size_t,void (*)(ConfigLine*,size_t),ConfigSink);
void lich_config_defaults(void*,ConfigWrite);
void lich_config_names(bool,ConfigSink);
void lich_config_graphics(const Setting*,size_t,ConfigSink);
void lich_config_set_graphics(const Setting*,size_t,ConfigText,void*,ConfigWrite);
void lich_config_difficulty(Difficulty,bool,bool,ConfigSink);
void lich_config_set_difficulty(ConfigText,bool,void*,ConfigWrite);
}
void ApplySetting(void* ctx,int slot,ConfigText key,ConfigText value) {
    static_cast<Config*>(ctx)[slot].GetRef(key.str())=value.str();
}
ConfigSink ToText(std::string& out) {
    return {&out,[](void* ctx,ConfigText s){*static_cast<std::string*>(ctx)=s.str();}};
}
std::vector<std::string> PresetNames(bool difficulty) {
    std::vector<std::string> result;
    lich_config_names(difficulty,{&result,[](void* ctx,ConfigText name){
        static_cast<std::vector<std::string>*>(ctx)->push_back(name.str());
    }});
    return result;
}
std::vector<Setting> GraphicsRows() {
    // The retail API exposes mutable preset maps and uses the global
    // config for graphics, including any active shadow values.
    auto* presets=Config::GetPresets();
    std::vector<Setting> rows;
    for (int i=0;i<4;++i) for (const auto& entry:presets[i].map_)
        rows.push_back({entry.first,entry.second.data.raw(),config[entry.first].raw(),i});
    return rows;
}
std::string DifficultyName(const Config& cfg,bool ledge,bool floor) {
    Difficulty d{cfg["game_difficulty"].toNumber<float>(),cfg["global_time_scale_mult"].toNumber<float>(),
        !floor && cfg["tutorials"].toBool(),!floor && ledge && cfg["auto_ledge_grab"].toBool()};
    std::string result;
    lich_config_difficulty(d,ledge,floor,ToText(result));
    return result;
}
}

bool Config::Load(std::istream& stream,bool fill,bool shadow) {
    if (shadow) LOGI << "Shadow loading" << std::endl;
    ConfigReader reader{*this,stream,{}};
    lich_config_parse(&reader,fill,shadow,
        [](ConfigReader* r,ConfigText* out)->int {
            if (!r->file.good()) return 0;
            std::getline(r->file,r->line);
            *out=ConfigText(r->line);
            return 1;
        },
        [](ConfigReader* r,ConfigText key)->int {
            return r->config.map_.count(key.str())!=0;
        },
        [](ConfigReader* r,bool hidden,ConfigText key,ConfigText value,int order){
            auto& target=hidden?r->config.shadow_map_:r->config.map_;
            auto& row=target[key.str()];
            row.data=value.str();
            row.order=order;
        });
    return true;
}

bool Config::Save(const std::string& filename) {
    LOGI << "Saving config to: " << filename << std::endl;
    CreateParentDirs(filename.c_str());
    std::ofstream file;
    my_ofstream_open(file,filename);
    if (!file.is_open()) return false;
    std::vector<ConfigLine> lines;
    lines.reserve(map_.size());
    for (const auto& entry:map_)
        lines.push_back({entry.first,entry.second.data.raw(),entry.second.order});
    lich_config_save(lines.data(),lines.size(),
        [](ConfigLine* p,size_t n){
            // Preserve this platform's existing permutation of equal tags.
            std::sort(p,p+n,[](const ConfigLine& a,const ConfigLine& b){return a.order<b.order;});
        },
        {&file,[](void* ctx,ConfigText value){
            static_cast<std::ofstream*>(ctx)->write(value.ptr,std::streamsize(value.len));
        }});
    file.close();
    has_changed_since_save=false;
    if (AreSame(filename.c_str(),primary_path_.c_str()))
        date_modified_=GetDateModifiedInt64(primary_path_.c_str());
    return true;
}

Config* Config::GetPresets() {
    static Config presets[4];
    if (presets[0].map_.empty()) lich_config_defaults(presets,ApplySetting);
    return presets;
}
std::vector<std::string> Config::GetSettingsPresets(){return PresetNames(false);}
void Config::SetSettingsToPreset(std::string name) {
    auto rows=GraphicsRows();
    lich_config_set_graphics(rows.data(),rows.size(),name,&config,ApplySetting);
}
std::string Config::GetSettingsPreset() {
    auto rows=GraphicsRows();
    std::string result;
    lich_config_graphics(rows.data(),rows.size(),ToText(result));
    return result;
}
std::vector<std::string> Config::GetDifficultyPresets(){return PresetNames(true);}
std::string Config::GetDifficultyPreset(bool ledge){return DifficultyName(*this,ledge,false);}
std::string Config::GetClosestDifficulty(){return DifficultyName(*this,false,true);}
void Config::SetDifficultyPreset(std::string name,bool ledge){
    lich_config_set_difficulty(name,ledge,this,ApplySetting);
}
