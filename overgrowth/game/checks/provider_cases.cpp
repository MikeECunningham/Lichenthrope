// Test-only loader surface. Compile the original queries without pulling
// in any part of the renderer, Workshop, or actual mod discovery.
#include <algorithm>
#include <cstddef>
#include <cstring>
#include <memory>
#include <random>
#include <string>
#include <vector>
#include <map>
#include <set>

namespace fixture {
using ModID = int;
template<size_t N> struct Token {
    char bytes[N]{};
    std::string str() const { return bytes; }
    operator const char*() const { return bytes; }
    void set(const std::string& s) { s.copy(bytes, N - 1); }
};
static bool strmtch(const char* a, const char* b) { return std::strcmp(a, b)==0; }
class ModInstance {
public:
#include "session.inc"
    char pre[209 - sizeof(SessionContract)]{};
    bool active = false;
    char padding[6]{};
    ModID sid = 0;
    char header[296 - 220]{};
    Token<65> id;
    char title[555 - 296 - 65]{};
    Token<33> version;
    char common[9064 - 555 - 33]{};
    struct Campaign { Token<65> id; char data[1168-65]; };
    std::vector<Campaign> campaigns;
    char menu[9136 - 9064 - 24]{};
    std::vector<std::string> manifest;
    bool IsActive() const { return active; }
    int GetSid() const { return sid; }
    static std::vector<std::string> GetFileCollisions(const ModInstance*, const ModInstance*);
    std::vector<ModID> GetIDCollisionsWithActiveMods() const;
    std::vector<ModID> GetCollisionsWithActiveMods() const;
};
class ModLoading {
public:
    std::vector<ModInstance*> mods;
    static ModLoading& Instance() { static ModLoading loader; return loader; }
    bool IsActive(ModID);
    bool IsActive(std::string);
    const ModInstance::OnlineAdapter* OnlineAdapterFor(const ModInstance&) const;
    const ModInstance::SessionContract* GetSessionFeature(const std::string&) const;
};
#include "queries.inc"
static_assert(sizeof(ModInstance::SessionContract) == 192 && sizeof(ModID)==4);
static_assert(sizeof(ModInstance::OnlineAdapter) == 72 && sizeof(ModInstance::Campaign)==1168);


extern "C" ModLoading* catalog_case(unsigned seed) {
    static std::vector<ModInstance> records;
    auto& loader = ModLoading::Instance();
    loader.mods.clear();
    std::mt19937 random(seed);
    records.clear();
    records.resize(random()%9 + 2);
    auto name = [&]() { return "mod" + std::to_string(random()%3); };
    auto version = [&]() { return "1." + std::to_string(random()%2); };
    const std::string paths[] = {"mod.xml","Mod.xml","A",std::string("A\0z",3),"A/a","a","z","mod.xml",
        "\xff","Textures/character/coat/spring.dds","Music/bell.ogg","",".svn","mod.xml"};
    for (auto& item: records) {
        loader.mods.push_back(&item);
        item.active = random()%4 != 0;
        item.sid = int(random()%13)-2;
        item.id.set(name());
        item.version.set(version());
        item.session.feature = name();
        item.campaigns.resize(random()%5);
        for(auto& campaign: item.campaigns) campaign.id.set("c"+std::to_string(random()%9));
        item.session.adapters.resize(random()%6);
        for(auto& descriptor: item.session.adapters)
            descriptor = {name(),version(),random()%3==0};
        item.manifest.resize(random()%18);
        for(auto& entry: item.manifest) entry=paths[random()%std::size(paths)];
        std::sort(item.manifest.begin(),item.manifest.end());
    }
    std::shuffle(loader.mods.begin(),loader.mods.end(),random);
    return &loader;
}

extern "C" unsigned catalog_expect(ModInstance* item, ModInstance* other,
                                 const int* by_name, size_t names, const int* by_path, size_t paths,
                                 const ModInstance::OnlineAdapter* adapter,
                                 const ModInstance::SessionContract* provider,
                                 bool active_id, bool active_sid, const char* const* files,
                                 const size_t* sizes, size_t count) {
    auto& loader = ModLoading::Instance();
    const auto ids = item->GetIDCollisionsWithActiveMods();
    if(ids.size()!=names || !std::equal(ids.begin(),ids.end(),by_name)) return 1;
    const auto overlaps = item->GetCollisionsWithActiveMods();
    if(overlaps.size()!=paths || !std::equal(overlaps.begin(),overlaps.end(),by_path)) return 2;
    if(loader.OnlineAdapterFor(*item)!=adapter) return 3;
    if(loader.GetSessionFeature(item->session.feature)!=provider) return 4;
    if(loader.IsActive(item->id.str())!=active_id) return 5;
    if(loader.IsActive(item->sid)!=active_sid) return 6;
    const auto intersection = ModInstance::GetFileCollisions(item, other);
    if(intersection.size()!=count) return 7;
    for(size_t i=0;i<count;++i) {
        if(intersection[i].size()!=sizes[i] ||
           (sizes[i] && std::memcmp(intersection[i].data(), files[i], sizes[i]))) return 8;
    }
    return 0;
}
}
