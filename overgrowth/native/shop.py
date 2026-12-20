"""Bind the host shop selection policy and every inline armor caller."""
from hashlib import sha256
from pathlib import Path

SOURCES = {
    "shop_draw": "Source/GUI/progression_ui.cpp",
    "shop_attachment": "Source/Online/Message/attach_to_message.cpp",
}
MARKER = "#include <Online/armor_protection.h>"


def header(source, root):
    if MARKER not in source:
        return source
    path = root / "Source/Online/armor_protection.h"
    print(f"cargo:rerun-if-changed={path}")
    if sha256(path.read_bytes()).hexdigest() != "9df9394c88a490a952cac8a11f08e4f84e1609d08b3e5086f4c44e69bf2b6756":
        raise ValueError("Review armor material tiers and coverage")
    return source.replace(MARKER, Path(__file__).with_name("armor.inc").read_text())


class Adapter:
    def __init__(self, name):
        self.SOURCE = SOURCES[name]

    def patch(self, source):
        if MARKER not in source:
            raise ValueError("Expected armor declarations")
        return source


def progression(source):
    def cut(first, last, new):
        nonlocal source
        a = source.index(first)
        b = source.index(last,a)
        source = source[:a] + new + source[b:]

    cut("struct TeamTier {", "std::string TierKey(", """
struct TeamTier;
struct WeaponRecipient;
struct LichMember { ID seat; bool bot; };
extern "C" {
void lich_team_tier(TeamTier*,ID,int);
void lich_team_rotate(LichMember*,size_t,ID);
int lich_team_prefer(const WeaponRecipient*,const WeaponRecipient*,int,bool,bool);
int lich_assignment_fits(int,int,int,bool);
int lich_auto_slot(unsigned,unsigned,int,int,bool);
double lich_floor_share(double,size_t);
}
struct TeamTier {
    int next=0, missing=0, total=0;
    ID recipient=invalid;
    void Add(ID id,int next_tier){lich_team_tier(this,id,next_tier);}
};
static_assert(sizeof(TeamTier)==16&&sizeof(LichMember)==8);
""")
    cut("    if (slot >= 2) return weapon.can_sheathe;", "int AutomaticSocket(", """
    const auto* other=slot>=0&&slot<2?WeaponCategories::Find(build.weapons[1-slot].category):nullptr;
    return lich_assignment_fits(slot,weapon.grip_hands,other?other->grip_hands:-1,weapon.can_sheathe);
}
""")
    cut("    const std::array<int,4> order = weapon.offhand", "std::map<std::string, ID> AvailableWeapons", """
    unsigned allowed=0,occupied=0;
    for(int slot=0;slot<4;++slot){
        if(build.weapons[slot].category.empty()&&AssignmentFits(build,slot,weapon))allowed|=1u<<slot;
        if(inventory.slots[slot])occupied|=1u<<slot;
    }
    return lich_auto_slot(allowed,occupied,inventory.FreeHands(),weapon.grip_hands,weapon.offhand);
}
""")
    cut("    auto Priority(", "struct FloorSale", """
};
static_assert(sizeof(WeaponRecipient)==12&&offsetof(WeaponRecipient,free_hands)==8);
""")
    source=source.replace("recipient.Priority(weapon) < next->Priority(weapon)",
        "lich_team_prefer(&recipient,next,weapon.grip_hands,weapon.can_sheathe,weapon.offhand)")
    source=source.replace("std::min(remaining, std::ceil(remaining / (recipients.size() - i)))",
        "lich_floor_share(remaining,recipients.size()-i)")
    cut("    const auto start = std::upper_bound(list.begin()", "    return list;", """
    std::vector<LichMember> members;
    for(ID id:list)members.push_back({id,Seat(id)->is_bot});
    lich_team_rotate(members.data(),members.size(),run.teams[team].last_recipient);
    for(size_t i=0;i<members.size();++i)list[i]=members[i].seat;
""")
    return source
