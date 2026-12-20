// SPDX-License-Identifier: Apache-2.0
// Test-only receiver. The Python driver supplies unmodified definitions
// from the user's Overdone checkout. No game process or mod is executed.
#include <tinyxml.h>
#include <map>
#include <set>
#include <string>
#include <utility>
#include <vector>
#include <sstream>
#include <tuple>
#include <cmath>
#include <cstring>
#include <cstdlib>
#include "original.inc"

using Session = ModInstance::SessionContract;
static TiXmlDocument document;
static Session previous;

extern "C" int start_case(const char* id, const char* version, const char* xml, TiXmlElement** node) {
    document.Clear();
    document.ClearError();
    document.Parse(xml);
    if (document.Error()) return -1;
    *node = document.RootElement()->FirstChildElement("Session");
    return *node ? ParseSession(*node, id, version, previous) : -1;
}

extern "C" const void* read_field(const TiXmlElement* element, unsigned op, const char* name) {
    switch (op) {
        case 0: return element->Attribute(name);
        case 1: return element->GetText();
        case 2: return element->FirstChildElement(name);
        case 3: return element->NextSiblingElement(name);
        default: std::abort();
    }
}

static auto fields(const ModInstance::LobbySetting& s) {
    return std::tie(s.key, s.label, s.description, s.modes, s.depends_on, s.placement,
                    s.choices, s.all_mode_choices, s.default_value, s.even_team_default,
                    s.live, s.path, s.trait);
}

extern "C" bool equal_contract(const Session& received) {
    const Session& expected = previous;
    if (expected.network_version != received.network_version ||
        expected.save_version != received.save_version ||
        expected.feature != received.feature ||
        expected.adapters.size() != received.adapters.size() ||
        expected.lobby_settings.size() != received.lobby_settings.size() ||
        expected.rules.size() != received.rules.size()) return false;
    for (size_t i = 0; i < expected.adapters.size(); ++i) {
        const auto& a = expected.adapters[i];
        const auto& b = received.adapters[i];
        if (a.mod_id != b.mod_id || a.version != b.version || a.host_level_hooks != b.host_level_hooks)
            return false;
    }
    for (size_t i = 0; i < expected.lobby_settings.size(); ++i)
        if (fields(expected.lobby_settings[i]) != fields(received.lobby_settings[i])) return false;
    auto it = received.rules.begin();
    for (const auto& entry : expected.rules) {
        if (it == received.rules.end() || it->first != entry.first ||
            std::memcmp(&it->second, &entry.second, sizeof(double))) return false;
        ++it;
    }
    return it == received.rules.end();
}
