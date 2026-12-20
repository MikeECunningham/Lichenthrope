"""All callers of the old inline economy now use the same Rust definitions."""
from hashlib import sha256
from pathlib import Path

SOURCES = {
    "economy_scripts": "Source/Scripting/angelscript/asfuncs.cpp",
    "economy_tests": "Source/UnitTests/progression_economy_test.cpp",
}


def header(source, root):
    path = root / "Source/Online/progression_economy.h"
    print(f"cargo:rerun-if-changed={path}")
    if sha256(path.read_bytes()).hexdigest() != "9b94028c8688fc12c41095503b4f7033b61f846c5ccd1423da7a596417566775":
        raise ValueError("Review progression_economy.h against economy.rs")
    marker = '#include <Online/progression_economy.h>'
    if source.count(marker) != 1:
        raise ValueError("Progression API include changed")
    return source.replace(marker, Path(__file__).with_suffix(".inc").read_text())


class Adapter:
    def __init__(self, name, root):
        self.SOURCE, self.root = SOURCES[name], root

    def patch(self, source):
        return header(source, self.root)


# The parent generator verifies the complete friendly_progression.cpp.
def progression(source, root):
    source = header(source, root)
    start = source.index("int HealCeiling(")
    end = source.index("int HealPrice(", start)
    source = source[:start] + """
int HealCeiling(unsigned rounds) {
    return lich_heal_ceiling(rounds, Rule("restore_base"), Rule("restore_per_round"));
}
int InjuryPrice(const MovementObject::HealthRestoreState& injury, int ceiling) {
    return lich_heal_price(injury.damage, injury.ongoing_injury, ceiling);
}
""" + source[end:]
    start = source.index("    struct Injury { Offer heal;")
    end = source.index("    return healed;", start)
    source = source[:start] + """
    std::vector<LichInjury> injuries;
    const int ceiling = HealCeiling(run.completed_rounds);
    for (ID id : team) {
        if ((target != invalid && target != id) || pending_restores.count(id)) continue;
        auto* character = Actor(Seat(id)->object_id);
        if (!character) continue;
        const auto state = character->GetHealthRestoreState();
        if (state.Injured()) injuries.push_back({id,InjuryPrice(state,ceiling),state.damage,0.});
    }
    lich_heal_all(injuries.data(), injuries.size(), Spendable(payer));
    bool healed = false;
    for (const auto& injury : injuries) {
        Offer heal;
        heal.recipient = injury.seat;
        heal.heal_quote = injury.quote;
        // A prior grant may now be pending on another machine.
        heal.cost = std::min(Spendable(payer),injury.cost);
        if (heal.cost > 0 && GrantRestore(payer,*Seat(heal.recipient),heal,0)) healed = true;
    }
""" + source[end:]
    start = source.index("    std::map<double, std::vector<std::string>> tiers;")
    end = source.index("    if (automatic) {", start)
    source = source[:start] + """
    std::vector<const Offer*> cards;
    std::vector<double> prices;
    for (const auto& offer : pool) {
        if (automatic && !Stat(offer.id)) continue;
        cards.push_back(&offer);
        prices.push_back(offer.cost);
    }
    std::vector<size_t> indices(prices.size());
    size_t count = random.use([&](LichTwister* state) {
        return lich_deal(prices.data(),prices.size(),budget,automatic,state,indices.data());
    });
    if (!count) return;
    std::vector<std::string> order;
    for (size_t i = 0; i < count; ++i) order.push_back(RewardKey(*cards[indices[i]]));
""" + source[end:]
    source = source.replace('std::bernoulli_distribution(FreeRewardChance(GetBuild(seat.player_id).luck))(random)',
        'random.use([&](LichTwister* state) { return lich_reward_roll(GetBuild(seat.player_id).luck,state); })')
    source = source.replace('std::uniform_int_distribution<size_t>(0, winners.size() - 1)(random)',
        'random.use([&](LichTwister* state) { return lich_reward_winner(winners.size(),state); })')
    return source
