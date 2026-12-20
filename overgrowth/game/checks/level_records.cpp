// Copyright 2022 Wolfire Games LLC
// SPDX-License-Identifier: Apache-2.0
#include <cstdint>
#include <string>
#include <vector>
#include <AI/pathfind.h>
#include <Utility/fixed_string.h>
#include <Internal/modid.h>
#include "catalog.inc"

using Level = ModInstance::Level;
using Parameter = ModInstance::Parameter;
static_assert(sizeof(Level)==824 && sizeof(Parameter)==208 && sizeof(NavPath)==56);

namespace {
void parameters(Parameter& p, unsigned s, unsigned depth) {
    p.name.set(depth % 2 ? "repeated" : std::string(1 + (s * 3) % 42, 'A'+(s%26)));
    if (s % 5) p.type.set(std::to_string(s));
    p.value.set(std::string((s * 29) % 160, 'a' + s%26));
    if (depth) {
        p.parameters.resize(s%4);
        for (unsigned i=0; i<p.parameters.size(); ++i)
            parameters(p.parameters[i], 3*s+i+1,depth-1);
    }
}
bool equal(const Parameter& p, const Parameter& q) {
    if (p.type.str()!=q.type.str() || p.name.str()!=q.name.str() || p.value.str()!=q.value.str() ||
        p.parameters.size()!=q.parameters.size()) return false;
    for (unsigned i=0; i<p.parameters.size(); ++i)
        if (!equal(p.parameters[i],q.parameters[i])) return false;
    return true;
}
void setup(Level& l,NavPath& path,unsigned s) {
    l.id.set(std::to_string(s));
    l.title.set(std::string(s%70,'t'));
    l.path.set("folder/" + std::to_string(11*s));
    l.thumbnail.set(std::string((s*13)%295,'x'));
    l.completion_optional=s&1; l.supports_online=s&2; l.requires_online=s&4;
    parameters(l.parameter,s,s%6);
    path.success=s&4;
    for (unsigned i=0;i<(s%21);++i)
        path.waypoints.emplace_back(float(i),-float(i),s*0.125f);
    for (unsigned i=0;i<(s%27);++i)
        path.flags.push_back(static_cast<uint8_t>(i*3+s));
}
}
extern "C" void populate(void* raw,void* route,unsigned seed) {
    setup(*new(raw) Level(),*new(route) NavPath(),seed);
}
extern "C" unsigned inspect(const Level& l,const NavPath& p,unsigned s) {
    Level ref{}; NavPath route{};
    setup(ref,route,s);
    if (l.id.str()!=ref.id.str() || l.title.str()!=ref.title.str() ||
        l.thumbnail.str()!=ref.thumbnail.str() || l.path.str()!=ref.path.str() ||
        l.completion_optional!=ref.completion_optional || l.supports_online!=ref.supports_online ||
        l.requires_online!=ref.requires_online) return 1;
    if (!equal(l.parameter,ref.parameter)) return 2;
    if (p.success!=route.success || p.flags!=route.flags || p.waypoints.size()!=route.waypoints.size()) return 3;
    for (unsigned i=0;i<p.waypoints.size();++i)
        if (memcmp(&p.waypoints[i],&route.waypoints[i],12)) return 4;
    return 0;
}
extern "C" void retire(Level& l,NavPath& p) { p.~NavPath(); l.~Level(); }
extern "C" int bounded(char* dst,const char* source,size_t len) { return strscpy(dst, source, len); }

using Campaign = ModInstance::Campaign;
static_assert(sizeof(Campaign)==1168 && sizeof(ModInstance::Attribute)==290);
namespace {
void fill(Campaign& c,unsigned s) {
    c.id.set("campaign/" + std::to_string(s));
    c.title.set(std::string((s*23)%80,'t'));
    c.menu_script.set("menu-" + std::to_string(s*13));
    c.main_script.set("main-" + std::to_string(9*s));
    c.thumbnail.set(std::string((s*13)%303,'p'));
    c.supports_online=s&1;
    c.requires_online=s&2;
    c.attributes.resize((s*5)%13);
    for (unsigned i=0; i<c.attributes.size(); ++i) {
        c.attributes[i].id.set("dupe");
        c.attributes[i].value.set(std::to_string(s*17+i));
    }
    c.levels.resize(s%6);
    for (unsigned i=0; i<c.levels.size(); ++i) {
        NavPath route{};
        setup(c.levels[i], route, s*17+i);
    }
    parameters(c.parameter,s,s%5);
}
}
extern "C" void make_campaign(void* raw,unsigned seed) {
    fill(*new(raw) Campaign(),seed);
}
extern "C" unsigned check_campaign(const Campaign& c,unsigned s) {
    Campaign ref{};
    fill(ref,s);
    if(c.id.str()!=ref.id.str() || c.title.str()!=ref.title.str() || c.menu_script.str()!=ref.menu_script.str() ||
       c.main_script.str()!=ref.main_script.str() || c.thumbnail.str()!=ref.thumbnail.str() ||
       c.supports_online!=ref.supports_online || c.requires_online!=ref.requires_online ||
       c.attributes.size()!=ref.attributes.size() || c.levels.size()!=ref.levels.size()) return 1;
    for(unsigned i=0; i<c.attributes.size(); ++i)
        if(c.attributes[i].id.str()!=ref.attributes[i].id.str() ||
           c.attributes[i].value.str()!=ref.attributes[i].value.str()) return 2;
    for(unsigned i=0; i<c.levels.size(); ++i) {
        unsigned n=s*17+i;
        Level dummy{}; NavPath route{};
        setup(dummy,route,n);
        if(inspect(c.levels[i],route,n)) return 3;
    }
    return equal(c.parameter,ref.parameter) ? 0 : 4;
}
extern "C" void drop_campaign(Campaign& c){ c.~Campaign(); }
