"""Preserve public C++ types and defaults, replace inline logic in every user."""
from hashlib import sha256
import view_fixture
import re

SOURCES = {
    "director_campaign": "Source/Online/campaign_difficulty.cpp",
    "director_runtime": "Source/Online/challenge_runtime.cpp",
    "director_test": "Source/UnitTests/campaign_difficulty_test.cpp",
    "director_loadout_test": "Source/UnitTests/campaign_equipment_test.cpp",
    "director_bridge": "Source/Testing/test_bridge.cpp",
}

HEADERS = {
    "campaign_difficulty": ("party", "f6ed4e4871170a83534fdd099316ac24ac9c8662f4150cdc53cd59bb943613b2"),
    "campaign_equipment": ("loadout", "39f9f89698e4d5c8f4b5d4be8d36cab8c62e9434d6ba922181bdac6be1deb024"),
    "difficulty_director": ("director", "7f03de90072a582bfc315a90e849de38d07a3eabbfcee2f4d80152bed72f7e15"),
}
INCLUDE = re.compile(r'#include <Online/(campaign_difficulty|campaign_equipment|difficulty_director)\.h>')
FUNCTION = re.compile(r'^(?:inline|constexpr) ([\w:]+) (\w+)\(([^)]*)\) \{',re.M)


def bindings(root, name):
    prefix, digest = HEADERS[name]
    path = root / "Source/Online" / (name + ".h")
    print(f"cargo:rerun-if-changed={path}")
    source = path.read_text()
    if sha256(source.encode()).hexdigest() != digest:
        raise ValueError(f"Review {name} against director.rs")
    source = INCLUDE.sub("", source.replace("#pragma once", ""))
    # Only trivial arithmetic types, fixed-layout structs and const references
    # cross this ABI. Both languages assert the sizes of the borrowed structs.
    for fn in reversed(list(FUNCTION.finditer(source))):
        ret, method, args = fn.groups()
        params = [arg.split("=")[0].strip() for arg in args.split(",")]
        # C++ overload only forwards the omitted last argument.
        if method == "RetargetAnchor" and len(params)==7:
            continue
        symbol = f"lich_{prefix}_{method}"
        names = ", ".join(arg.split()[-1] for arg in params)
        end = fn.end()
        depth = 1
        while depth:
            depth += (source[end] == "{") - (source[end] == "}")
            end += 1
        body = f'extern "C" {ret} {symbol}({", ".join(params)});\n'
        body += f'inline {ret} {method}({args}) {{ return {symbol}({names}); }}'
        source = source[:fn.start()] + body + source[end:]
    return source


def patch(source, root, name):
    if name == "director_bridge":
        source = view_fixture.patch(source)
    headers = set(INCLUDE.findall(source))
    if not headers:
        raise ValueError(f"Missing campaign bindings in {name}")
    if "difficulty_director" in headers:
        headers.update(HEADERS)
    if name == "director_campaign":
        if sha256(source.encode()).hexdigest() != "b184b978ad0fe46620d88047b3e116bc14163ed9d382f096aa75003c2b3ed2cd":
            raise ValueError("Review BudgetEncounter against director.rs")
        begin = source.index("struct EncounterBudget {")
        end = source.index("bool ReadyForReinforcements",begin)
        source = source[:begin]+"""
struct EncounterBudget {
    int recruits, remaining, originals;
    int Share(int slot) const;
};
static_assert(sizeof(EncounterBudget)==12 && sizeof(CampaignDifficulty::Sample)==24 &&
              sizeof(CampaignDifficulty::Factors)==16 && sizeof(CampaignEquipment::Plan)==8);
extern "C" EncounterBudget lich_encounter_budget(const CampaignDifficulty::Sample&,int,bool,int,uint32_t,int,int);
extern "C" int lich_encounter_share(const EncounterBudget*,int);
int EncounterBudget::Share(int slot) const {return lich_encounter_share(this,slot);}
EncounterBudget BudgetEncounter(SceneGraph* graph, const Encounter& encounter, const CampaignDifficulty::Sample& sample) {
    int rank = 0;
    for (ObjectID id : encounter.originals) rank = std::max(rank, Strength(Actor(graph, id)));
    return lich_encounter_budget(sample,encounter.originals.size(),!encounter.bosses.empty(),rank,
            Online::Instance()->GetOriginalID(encounter.hotspot),encounter.goal,encounter.spawned);
}
""" + source[end:]
    first = INCLUDE.search(source).start()
    bound = "\n".join(bindings(root, h) for h in HEADERS if h in headers)
    return source[:first]+bound+INCLUDE.sub("",source[first:])


class Adapter:
    def __init__(self, name, root):
        self.SOURCE, self.root, self.name = SOURCES[name], root, name

    def patch(self, source):
        return patch(source,self.root,self.name)
