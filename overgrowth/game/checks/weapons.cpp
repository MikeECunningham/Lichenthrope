// SPDX-License-Identifier: Apache-2.0
// Two readers of the same original files. The SDK implementation and the
// Rust reader share only file roots and inputs. Each parses its own XML.
#include <Online/weapon_categories.h>
#include <tinyxml.h>
#include <algorithm>
#include <array>
#include <cassert>
#include <cmath>
#include <cstdlib>
#include <cstring>
#include <filesystem>
#include <iostream>
#include <limits>
#include <map>
#include <set>
#include <sstream>
#include <vector>

namespace fs = std::filesystem;
static std::vector<fs::path> roots;
static std::ostringstream old_warnings, new_warnings;
#define LOGW old_warnings

struct Path {
    char data[4108] = {};
    const char* GetFullPath() const;
    std::string GetFullPathStr() const {return data;}
    bool isValid() const;
};
const char* Path::GetFullPath() const {return data;}
bool Path::isValid() const {return data[0] != '\0';}
constexpr int kDataPaths = 1, kAnyPath = 31;
static Path FindFilePath(const std::string& name, int, bool) {
    Path result;
    for (const auto& root : roots) {
        auto file = root / name;
        if (!fs::is_regular_file(file)) continue;
        assert(file.string().size() < sizeof(result.data));
        std::strcpy(result.data, file.c_str());
        break;
    }
    return result;
}
extern "C" bool locate_catalog_asset(const char* name, int flags, char* out, size_t cap) {
    auto path = FindFilePath(name,flags,false);
    if (!path.isValid() || std::strlen(path.data) >= cap) return false;
    std::strcpy(out, path.data);
    return true;
}

namespace OnlineUtility {
#include "asset.inc"
}

struct Name {
    char value[256]{};
    std::string str() const { return value; }
};
struct Mod {
    char unused[264];
    std::string path;
    Name id;
    bool active;
    bool IsActive() const {return active;}
};
static_assert(offsetof(Mod,id)==296);
struct ModLoading {
    std::vector<Mod*> mods;
    static ModLoading& Instance() {static ModLoading storage; return storage;}
    const auto& GetMods() const {return mods;}
};
static std::string AssemblePath(const std::string& folder,const std::string& file) {
    return folder+"/"+file;
}
extern "C" const void* mod_loading_get_mods(void*) {return &ModLoading::Instance().GetMods();}
extern "C" bool mod_instance_is_active(const Mod* m) {return m->IsActive();}
extern "C" void weapon_warning(const char* msg, size_t count) {
    new_warnings.write(msg, count) << '\n';
}

namespace Reference {
using WeaponCategories::Category;
using WeaponCategories::Skin;
using WeaponCategories::kLegacyCount;
}
#define WeaponCategories Reference
#include "reference.inc"
#undef WeaponCategories


namespace Live = WeaponCategories;
static size_t comparisons;
static void aliases(const std::string& key) {
    assert(Reference::OldPurchase(key) == Live::OldPurchase(key));
    assert(Reference::OldItemPath(key) == Live::OldItemPath(key));
    assert(Reference::ToLegacy(key) == Live::ToLegacy(key));
    comparisons += 3;
}
static void compare() {
    const auto& expected = Reference::Catalog();
    const auto& actual = Live::Catalog();
    if (expected.size() != actual.size() || old_warnings.str() != new_warnings.str()) {
        std::cerr << "Original\n" << old_warnings.str() << "Rust\n" << new_warnings.str();
        std::abort();
    }
    size_t count=0;
    for (size_t i=0;i<expected.size();++i) {
        const auto& a = expected[i];
        const auto& b = actual[i];
        assert(a.id == b.id && a.label == b.label && a.price_family == b.price_family);
        assert(a.rarity == b.rarity && a.shop == b.shop && a.offhand == b.offhand);
        assert(a.grip_hands == b.grip_hands && a.can_sheathe == b.can_sheathe);
        assert(a.skins.size() == b.skins.size() && !a.skins.empty());
        assert(Live::Find(a.id) == &b);
        assert(&Live::Appearance(b,"not-a-skin") == &b.skins.front());
        aliases(a.id);
        for (size_t j=0;j<a.skins.size();++j) {
            const auto& s = a.skins[j];
            const auto& t = b.skins[j];
            assert(s.id == t.id && s.label == t.label && s.rarity == t.rarity);
            assert(s.path == t.path && s.artwork == t.artwork);
            assert(&Live::Appearance(b,s.id) == &t);
            const Live::Skin* found = nullptr;
            assert(Live::ForItem(s.path,&found) == &b && found == &t);
            assert(Live::ForItem(s.path) == &b);
            aliases(s.id);
            ++count;
        }
    }
    for (int i=-1;i<=Live::kLegacyCount;++i) {
        auto name=Reference::FromLegacy(i);
        assert(name==Live::FromLegacy(i));
        aliases(name);
    }
    for (auto& p:Reference::registry.old_paths) aliases(p.first);
    aliases("deleted");
    assert(Live::Find("deleted")==nullptr);
    auto& first = actual.at(0).skins.front();
    const Live::Skin* untouched = &first;
    assert(!Live::ForItem("missing",&untouched) && untouched==&first);
    std::cout << actual.size() << " categories, " << count << " skins, "
              << comparisons << " legacy conversions\n";
    assert(actual.size()>=20);
}
int main(int argc,char** argv) {
    assert(argc==4);
    roots={argv[1],argv[2],argv[3]};
    compare();
    Mod example[3]{};
    unsigned i=0;
    for (auto name:{"zred","aqua","disabled"}) {
        auto& mod=example[i++];
        mod.path=(roots[0]/name).string();
        std::strcpy(mod.id.value,name);
        mod.active=i!=3;
        ModLoading::Instance().mods.push_back(&mod);
    }
    auto& borrowed_id=Live::Catalog().at(0).id;
    auto expected=borrowed_id;
    Reference::Invalidate();
    Live::Invalidate();
    assert(Live::Find(borrowed_id)->id==expected);
    compare();
    const auto* extra=Live::Find("zred.test");
    assert(extra && extra->skins.size()==4 && extra->skins[0].id=="base");
    assert(extra->skins[1].id=="early" && extra->skins[2].id=="late");
    assert(extra->skins[3].id=="painted");
    assert(!Live::Find("disabled.hidden"));
    ModLoading::Instance().mods.clear();
    for (int iter=0;iter<4;++iter) {
        auto& path=Live::Catalog().at(0).skins[0].path;
        Live::Invalidate();
        Reference::Invalidate();
        assert(Live::ForItem(path)->id==expected);
        compare();
    }
    assert(!Live::Find("zred.test"));
}
