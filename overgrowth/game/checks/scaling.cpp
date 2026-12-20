// Trace the public SDK calls, not implementation details or object padding.
#include <Online/challenge_scaling.h>
#include <cmath>
#include <cstdio>
#include <limits>
#include <random>

using namespace ChallengeScaling;

template<typename... T> void emit(const T&... values) {
    (std::fwrite(&values, sizeof(values), 1, stdout), ...);
}

void trace(const State& state, const Settings& rules, const std::string& id) {
    auto& data = state.Data();
    auto now = state.Evaluate();
    auto peek = PreviewWin(data, rules, id);
    emit(data.active_seconds, data.pressure, data.completions.size(), data.wipes.size(),
         data.encounters.size(), now.vitality, now.damage, now.armor, now.ai,
         EffectivePressure(data, rules, id), peek.pressure, peek.general_pressure,
         peek.encounter_relief, peek.next_pressure, peek.award, peek.time_per_second,
         peek.completion_award, peek.wipe_award, peek.encounter_wipes, peek.pending);
}

int main() {
    std::mt19937 rng(789);
    const double nan = std::numeric_limits<double>::quiet_NaN();
    for (double pressure : {nan, -INFINITY * 1., -1., -.25, 0., 1.5, 2., INFINITY * 1.}) {
        auto f = Evaluate(pressure);
        emit(f.vitality, f.damage, f.armor, f.ai);
    }
    for (int mode = PerformanceOff; mode <= Forced50; ++mode) {
        State state;
        WipeTracker wipe;
        Settings rules{.03, .02, .05, .02, .08, .025, Standard, Standard, mode, Standard};
        Snapshot saved;
        for (unsigned i = 0; i < 8192; ++i) {
            if (i % 257 == 0) state.Clear();
            rules.performance_rate = int(rng() % 7) - 1;
            rules.round_rate = int(rng() % 5);
            rules.time_rate = int(rng() % 5);
            std::string id = "story/encounter " + std::to_string(rng() % 12);
            std::string event = "w" + std::to_string(rng() % 50);
            if (i % 19 == 0) id.clear();
            if (i % 31 == 0) event.assign(1024 + (i & 1), 's');
            if (i % 37 == 0) id.assign(1024 + (i & 1), 'r');
            if (i % 43 == 0) event.clear();
            if (i % 53 == 0) event.insert(0, 1, '\0');
            emit(wipe.Observe(3, rng() % 5, i * 100.), wipe.latched, wipe.all_awake_since);
            switch (rng() % 8) {
                case 0: emit(state.Advance(i % 13 ? (rng() % 720) / 120. : nan, rules)); break;
                case 1: emit(state.Completion(event, rules)); break;
                case 2: case 3: emit(state.Wipe(event, id, rules)); break;
                case 4: emit(state.Win(id, rules)); break;
                case 5: saved = state.Capture(); break;
                case 6: emit(state.Restore(saved, rules)); break;
                case 7: {
                    auto bad = saved;
                    switch (rng() % 8) {
                        case 0: bad.active_seconds = -1.; break;
                        case 1: bad.pressure = nan; break;
                        case 2: bad.completions.insert(""); break;
                        case 3: bad.wipes.insert(std::string(1025, 'w')); break;
                        case 4: bad.encounters[id].wipes = 0xffffffff; break;
                        case 5: bad.encounters[id].relief = nan; break;
                        case 6: bad.encounters[id].win_award = 100.; break;
                        case 7: bad.encounters[id].relief = .3; break;
                    }
                    emit(state.Restore(bad, rules));
                    break;
                }
            }
            trace(state, rules, id);
        }
        state.Clear();
        for (int i = 0; i <= 8192; ++i) {
            auto key = std::to_string(i);
            bool wiped = state.Wipe(key, key, rules);
            bool completed = state.Completion(key, rules);
            emit(wiped, completed, state.Win(key, rules));
        }
        trace(state, rules, "8192");
        emit(state.Restore(state.Data(), rules));
        trace(state, rules, "8191");
    }
}
