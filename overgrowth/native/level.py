"""Keep native world, network and AngelScript access behind the level port."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Game/level.cpp"
_UPSTREAM = "79504605dd833cb5a15f6b1f35ade435a5cacef00b7cf4412979b033175f4303"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review the level port before building")
    lines = source.splitlines(keepends=True)

    def replace(first, last, code):
        lines[first - 1:last] = [code] + [""] * (last - first)

    replace(59, 59, "\n" + Path(__file__).with_name("survival.inc").read_text())
    replace(225, 225, "        AttachASNetwork(ctx);\n        AttachSurvival(ctx);\n")
    replace(298, 352, Path(__file__).with_suffix(".inc").read_text())
    # Object IDs are resolved through the scene on every tick. Do not retain
    # pointers in place of the level's old_col_map_ between collision passes.
    replace(389, 473, """    {
        PROFILER_ZONE(g_profiler_ctx, "B");
        DispatchContacts(old_col_ptr_map, col_map, exit_call_queue, false);
    }
    {
        PROFILER_ZONE(g_profiler_ctx, "C");
        DispatchContacts(col_map, old_col_ptr_map, enter_call_queue, true);
    }
""")
    replace(492, 516, """        Online::Instance()->hotspot_event_depth++;
        lich_level_hotspots(this, exit_call_queue.size(), enter_call_queue.size(),
            [](Level* level, bool enter, size_t i) {
                auto call = (enter ? level->enter_call_queue : level->exit_call_queue)[i];
                call.first->HandleEvent(enter ? "enter" : "exit", call.second);
                ASArglist args;
                args.AddObject((void*)&call.first->GetScriptFile());
                args.AddAddress((void*)call.second);
                for (auto& hook : level->as_contexts_) {
                    hook.ctx->CallScriptFunction(enter ? hook.as_funcs.hotspot_enter : hook.as_funcs.hotspot_exit, &args);
                }
            });
""")
    replace(587, 621, """    LevelMessage message{this, online, msg};
    if (!lich_level_route(msg.data(), msg.size(), {
        &message,
        [](LevelMessage* m) { m->level->SetWeatherSky(m->text.substr(7)); },
        [](LevelMessage* m) { return m->online->IsActive() && !m->online->delivering_network_level_message; },
        [](LevelMessage* m) { return m->online->AllowScriptReset(); },
        [](LevelMessage* m) { return m->online->IsHosting(); },
        [](LevelMessage* m, int by) { m->online->CoopCheckpoint(by); },
        [](LevelMessage* m) { m->online->SendLevelMessage(m->text); },
        [](LevelMessage* m) { return m->online->SendLevelRequest(m->text); },
        [](LevelMessage* m) {
            m->online->ResetCampaignDifficulty();
            if (FriendlyProgression::Enabled()) FriendlyProgression::ResetAttempt();
        },
        [](LevelMessage* m) { m->online->RefreshProgressionLoadouts(false); }
    })) return;
""")
    replace(648, 653, """    const std::string& list = spm_iter->second.GetString();
    return lich_level_field_count(list.data(), list.size());
""")
    replace(666, 673, """        const std::string& list = sp.GetStringVal(name);
        const auto field = lich_level_field(list.data(), list.size(), which);
        if (field.offset != std::string::npos) {
            str.assign(list, field.offset, field.len);
            return;
        }
""")
    replace(1107, 1112, """    level_event_receivers.resize(lich_level_unsubscribe(
        level_event_receivers.data(), level_event_receivers.size(), id));
""")
    return "".join(lines)
