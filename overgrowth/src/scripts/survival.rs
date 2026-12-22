// Portions copyright 2022 Wolfire Games LLC, modified by Overgrowth Online
// contributors and Overdone. SPDX-License-Identifier: Apache-2.0
// Each pair is an exact AngelScript fragment and the binding to the Rust
// implementation. Whitespace is significant, including trailing newlines.
Group {
    name: b"survival.as",
    label: "survival",
    rules: &[
    // Canvas textures are local GPU resources, deliberately excluded from
    // checkpoints. Repaint the restored text without ticking the director.
    (b"void UpdateScoreboard() {", b"void UpdateScoreboard(bool force = false) {"),
    (b"if (score_text == next) return;", b"if (!force && score_text == next) return;"),
    (b"    if (line != status_text) {", concat!(
        "    PaintStatusText(line, false); } ",
        "void PaintStatusText(const string &in line, bool force) { ",
        "if (force || line != status_text) {"
    ).as_bytes()),
    (b"        if (height != status_canvas_height) {", b"        if (force || height != status_canvas_height) {"),
    (b"void DrawGUI() {", concat!(
        "void DrawGUI() { if (LichRefreshSurvivalHUD()) { ",
        r#"if (score_id >= 0 && score_text != "") UpdateScoreboard(true); "#,
        r#"else if (text_id >= 0 && status_text != "") PaintStatusText(status_text, true); }"#
    ).as_bytes()),
    (r###"    int count = 1;
    for (int threshold = 2; count < 7 && number >= threshold; threshold *= 2) ++count;
    return count;
"###.as_bytes(), r###"    return LichWaves(number);


"###.as_bytes()),
    (r###"    int base = max(1, number);
    int step = 1 + min(3, (base - 1) / 10);
    int extra_waves = (total_waves > 0 ? total_waves : WavesForBattery(number)) - 1;
    // Keep the opening intact, then fund both more bodies and equipment.
    int64 growth = int64(4) * max(0, base - 11);
    return BudgetPoints(int64(base) + growth - extra_waves + (int64(wave) - 1) * step
        + int64(max(1, members) - 1) * min(4, base));
"###.as_bytes(), r###"    return LichWaveBudget(number,wave,members,total_waves);






"###.as_bytes()),
    (r###"    // A doubling per fighter early on becomes a doubling per four fighters
    // by battery 34. Interpolate the powers in integers, then share the cost.
    int width = 23 + 3 * (min(34, max(11, number)) - 11);
    int64 exponent = int64(max(0, already_planned)) * 23;
    if (exponent / width >= 62) return 2147483647;
    int64 power = int64(1) << int(exponent / width);
    int rest = int(exponent % width);
    int64 portion = (power / width) * rest + ((power % width) * rest + width - 1) / width;
    int64 price = power - 1 + portion;
    int64 share = (price + max(1, members) - 1) / max(1, members);
    return share > 2147483647 ? 2147483647 : int(share);
"###.as_bytes(), r###"    return LichCrowding(already_planned,members,number);










"###.as_bytes()),
    (r###"    return MixSeed(MixSeed(MixSeed(uint(seed)) + uint(number)) + uint(wave));
"###.as_bytes(), r###"    return LichWaveSeed(seed,number,wave);
"###.as_bytes()),
    (r###"    members = max(1, members);
    int budget = BudgetPoints(int64(WaveBudget(number, wave, members, total_waves)) + credits);
    WaveRandom random;
    // Equally sized teams face the same draw regardless of roster iteration order.
    random.state = WaveSeed(seed, number, wave) + uint(members);
    array<WaveOffer> offers;
    array<int> costs;
    const array<int> training_budgets = {1, 2, 4, 7, 12};
    for (int kind = 0; kind < int(actors.length()); ++kind) {
        if (kind == 2 || (kind == 3 && number < first_armed_battery) ||
            (kind == 4 && number < 8) || (kind == 5 && number < 16)) continue;
        for (int item = -1; item < int(weapons.length()); ++item) {
            if (item >= 0 && (number < first_armed_battery || kind == 5)) break;
            WaveOffer offer;
            offer.kind = kind; offer.weapon = item;
            offer.cost = species_cost[kind] + (item < 0 ? 0 : weapon_cost[item]);
            offer.weight = item < 0 ? 6 : 1;
            if (offer.cost > budget) continue;
            offers.insertLast(offer);
            if (costs.find(offer.cost) == -1) costs.insertLast(offer.cost);
            int mask = options;
            // Armament is the director's alternative to a stock wave weapon.
            if (item >= 0 || kind == 5 || number < first_armed_battery) mask &= ~(1 << 4);
            int base_cost = offer.cost;
            int remaining = budget - base_cost;
            array<int64> seen = {0};
            for (uint b = 0; mask != 0 && remaining > 0 && b < training_budgets.length(); ++b) {
                // A five-point sword is affordable even when the next sampled budget is seven.
                int allowance = min(remaining, training_budgets[b]);
                int64 plan = Online_BuyEnemyUpgrades(allowance, mask,
                    MixSeed(random.state + uint(kind * 31 + item + 1) + b));
                if (seen.find(plan) < 0) {
                    seen.insertLast(plan);
                    offer.upgrades = plan;
                    offer.cost = base_cost + Online_EnemyUpgradeCost(plan);
                    offer.weight = item < 0 ? 3 : 1;
                    offers.insertLast(offer);
                    if (costs.find(offer.cost) == -1) costs.insertLast(offer.cost);
                }
                if (allowance == remaining) break;
            }
        }
    }
    WavePrices prices;
    prices.Build(costs, budget, number, members);
    array<Raider@> plan;
    while (budget > 0 && plan.length() < prices.extra.length()) {
        int n = int(plan.length());
        int extra = prices.extra[n];
        int spend = prices.Spend(n, budget);
        if (spend == 0) break;
        int join = -1;
        if (number >= 6 && n > 0 && budget > escort_cost) {
            int after = prices.Spend(n, budget - escort_cost);
            if (after > 0 && after + escort_cost >= spend && random.Next() % 3 == 0) {
                join = plan[n-1].squad < 0 ? n-1 : plan[n-1].squad;
                budget -= escort_cost;
                spend = after;
            }
        }
        int weight = 0;
        array<WaveOffer@> choices;
        for (uint i = 0; i < offers.length(); ++i) {
            int left = budget - offers[i].cost - extra;
            if (left >= 0 && budget - left + prices.Spend(n+1, left) == spend) {
                choices.insertLast(offers[i]);
                weight += offers[i].weight;
            }
        }
        if (weight == 0) break;
        int draw = int(random.Next() % uint(weight));
        for (uint i = 0; i < choices.length(); ++i) {
            WaveOffer@ offer = choices[i];
            int left = budget - offer.cost - extra;
            draw -= offer.weight;
            if (draw >= 0) continue;
            Raider@ r = Raider();
            r.team = team; r.slot = int(plan.length());
            r.kind = offer.kind == 0 && (random.Next() & 1) != 0 ? 2 : offer.kind;
            r.weapon = offer.weapon; r.upgrades = offer.upgrades;
            if (join >= 0) {
                plan[n-1].squad = join;
                r.squad = join;
            }
            plan.insertLast(r);
            budget = left;
            break;
        }
    }
    return plan;
"###.as_bytes(), r###"    array<int> rows;
    LichPlanWave(seed,number,wave,members,credits,options,total_waves,rows);
    array<Raider@> result;
    for (uint i=0;i<rows.length();i+=5) {
        Raider@ r=Raider();
        r.team=team; r.slot=int(result.length());
        r.kind=rows[i]; r.weapon=rows[i+1]; r.upgrades=int64(rows[i+2])|(int64(rows[i+4])<<32); r.squad=rows[i+3];
        result.insertLast(r);
    }
    return result;
}

// Snapshot each eliminated team's outstanding rows before despawn removes
// them. A pending spawn or living opponent prevents a free wave credit.
void CreditFinalClears(Wave@ w) {
    for (uint i=0;i<eliminated.length();++i) {
        int team=eliminated[i];
        uint remaining=0, down=0;
        for (uint j=0;j<w.remaining.length();++j) {
            Raider@ r=w.remaining[j];
            if (r.team!=team) continue;
            ++remaining;
            if (r.id>=0 && MovementObjectExists(r.id) &&
                ReadCharacterID(r.id).GetIntVar("knocked_out")!=0) ++down;
        }
        if (LichDefeatedClear(remaining,down)) ++ScoreFor(team).waves;
    }































































"###.as_bytes()),
    (r###"        Wave@ w = waves[i];
        for (int j = int(w.remaining.length()) - 1; j >= 0; --j) {
            Raider@ r = w.remaining[j];
            if (Up(r.id)) continue;
"###.as_bytes(), r###"        Wave@ w = waves[i]; CreditFinalClears(w);
        for (int j = int(w.remaining.length()) - 1; j >= 0; --j) {
            Raider@ r = w.remaining[j];
            if (Up(r.id)) continue;
"###.as_bytes()),
    (r###"        Wave@ w = waves[i];
        for (int j = int(w.remaining.length()) - 1; j >= 0; --j) {
            Raider@ r = w.remaining[j];
            if (eliminated.find(r.team) >= 0) {
"###.as_bytes(), r###"        Wave@ w = waves[i]; CreditFinalClears(w);
        for (int j = int(w.remaining.length()) - 1; j >= 0; --j) {
            Raider@ r = w.remaining[j];
            if (eliminated.find(r.team) >= 0) {
"###.as_bytes()),
    ],
}
