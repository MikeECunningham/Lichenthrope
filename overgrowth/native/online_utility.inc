#include <deque>

namespace {
struct WireText {
    const char* data;
    size_t length;
    WireText(const std::string& s):data(s.data()),length(s.size()){}
    std::string str() const {return length?std::string(data,length):std::string();}
};
struct WireMod {
    WireText id,name,version;
    bool active,supported;
};
struct WireMods {
    const WireMod* data;
    size_t length;
};
struct WireSink {
    void* ctx;
    void (*put)(void*,int,WireText);
};
enum ListMode {Identity, Digest, Incompatible, Browser, Difference};
extern "C" {
int lich_online_valid(int,WireText);
void lich_online_mods(int,WireMods,WireText,size_t,WireSink);
void lich_online_tokens(WireText,WireSink);
}
struct Mods {
    std::deque<std::string> fields;
    std::vector<WireMod> rows;
    WireText hold(std::string text){fields.emplace_back(std::move(text));return fields.back();}
    explicit Mods(const std::vector<OnlineUtility::LocalMod>& local){
        for (const auto& m:local) rows.push_back({m.id,m.name,m.network_version,m.active,true});
    }
    Mods(){
        for (const auto* mod:ModLoading::Instance().GetAllMods()){
            if (mod->IsCore() || !lich_online_valid(4,mod->id.str())) continue;
            rows.push_back({hold(mod->id.str()),hold(mod->name.str()),hold(mod->SessionVersion(true)),mod->IsActive(),mod->SupportsOnline()});
        }
    }
    WireMods view() const { return {rows.data(),rows.size()}; }
    std::string formatted(ListMode mode,size_t max_bytes=0) const {
        std::string result;
        lich_online_mods(int(mode),view(),result,max_bytes,
            {&result,[](void* ctx,int,WireText v){*static_cast<std::string*>(ctx)=v.str();}});
        return result;
    }
};
}
bool OnlineUtility::IsSafeAssetPath(const std::string& p){return lich_online_valid(0,p);}
bool OnlineUtility::IsSafeCharacterPath(const std::string& p){return lich_online_valid(1,p) && FileExists(p,kAnyPath);}
bool OnlineUtility::IsValidPlayerName(const std::string& p){return lich_online_valid(2,p);}
bool OnlineUtility::IsCommand(const std::string& message){return lich_online_valid(3,message);}
std::string OnlineUtility::GetActiveModsString(){return Mods().formatted(Identity);}
std::string OnlineUtility::GetActiveModsDigest(){return Mods().formatted(Digest);}
std::string OnlineUtility::GetActiveIncompatibleModsString(){return Mods().formatted(Incompatible);}
bool OnlineUtility::HasActiveIncompatibleMods(){return !GetActiveIncompatibleModsString().empty();}
std::vector<OnlineUtility::LocalMod> OnlineUtility::GetLocalMods(){
    Mods catalog;
    std::vector<LocalMod> result;
    for (const auto& m:catalog.rows) result.push_back({m.id.str(),m.name.str(),m.active,m.version.str()});
    return result;
}
std::string OnlineUtility::MakeModsList(std::vector<LocalMod> mods,size_t max_bytes){return Mods(mods).formatted(Browser,max_bytes);}
std::string OnlineUtility::GetActiveModsList(){return Mods().formatted(Browser,kModsListMaxBytes);}
OnlineUtility::ModDifference OnlineUtility::CompareMods(const std::string& list,const std::vector<LocalMod>& mine){
    ModDifference result;
    lich_online_mods(Difference,Mods(mine).view(),list,0,
        {&result,[](void* ctx,int column,WireText value){
            auto& diff=*static_cast<ModDifference*>(ctx);
            std::string* columns[]={&diff.theirs,&diff.change_version,&diff.install,&diff.enable,&diff.disable};
            *columns[column]=value.str();
        }});
    return result;
}
std::vector<std::string> OnlineUtility::CommandFromString(const std::string& text){
    std::vector<std::string> words;
    lich_online_tokens(text,{&words,[](void* ctx,int,WireText v){static_cast<std::vector<std::string>*>(ctx)->push_back(v.str());}});
    return words;
}
void OnlineUtility::HandleCommand(PlayerID,const std::string& message){CommandFromString(message);}
