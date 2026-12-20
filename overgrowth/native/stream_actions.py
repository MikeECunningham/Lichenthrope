"""Translate lag compensation and authority lease times in the online adapter."""


def patch(source):
    def replace(start, end, replacement):
        nonlocal source
        begin = source.index(start)
        source = source[:begin] + replacement + source[source.index(end, begin):]

    replace("const float kHitRangeSlack", "}  // namespace", "")
    replace("    if (target == nullptr || attacker == nullptr || !Finite3(m->dir)",
            "    if (IsHosting() && GetAvatarOwner(attacker_id)", """    if (!target || !attacker || (!m->attack_path.empty() && !OnlineUtility::IsSafeAssetPath(m->attack_path)) ||
        !lich_hit_validate(&m->dir, &m->pos, &m->damage_mult, &m->knockback_mult)) return;

""")
    replace("    const double kMaxHoldMs", "    ResolveHitRequest(m, true);", """    const double wait = lich_hit_wait(attacker->network_proxy, m->src_ms, attacker->net_buffer.RenderSrcMs());
    if (wait > 0.0) {
        held_hits.push_back({ref, from, OnlineClockMs() + wait});
        return;
    }
""")
    replace("    bool expired_pose = false;", "        ++owned_script_depth;  // the defender", """    uint32_t oldest = 0, newest = 0;
    if (attacker->network_proxy && m->src_ms) {
        attacker->net_buffer.SourceTimeRange(oldest, newest);
        attacker->net_buffer.PositionAt(m->src_ms, attacker_position);
    }
    auto impact = lich_hit_resolve(&attacker_position, &target->position, m->max_range, m->type == "attackblocked",
                                   m->src_ms, oldest, newest);
    if (impact != LichImpact::Reach) ++hits_out_of_range;
    if (impact != LichImpact::Miss) {
""")
    replace("    if (pending == pending_hit_requests.end() ||", "        ++stale_hit_results;", """    if (pending == pending_hit_requests.end() ||
        !lich_hit_answer(pending->second, m->request_ms, static_cast<uint32_t>(OnlineClockMs()))) {
""")
    replace("    if (&holder == &victim || !Finite3(delta)", "    return (victim.ASHasVar(\"asleep\")", """    if (&holder == &victim) return false;
    const bool standing = victim.NetworkVitalsSupported() &&
                          victim.ASGetIntVar("state") != 4 && victim.ASGetIntVar("knocked_out") == 0;
    const int species = standing && victim.ASHasVar("species") ? victim.ASGetIntVar("species") : -1;
    const auto grab = lich_remote_grab(&delta, rear_choke, seconds, standing, species);
    if (grab != LichGrab::CheckSight) return grab == LichGrab::Allowed;
    if (!PlayerSight::UnawareOf(victim.GetID(), holder.GetID())) return false;
""")
    replace("    const int kMovementState = 0, kRagdollState = 4, kAwake = 0, kTetheredFree = 0;",
            "    for (ObjectID id : release)", """    const double now = OnlineClockMs();
    vector<ObjectID> release;
    for (auto& entry : owner_overrides) {
        auto& owner = entry.second;
        if (owner.owner != online_session->local_player_id) continue;
        const auto id = GetObjectID(entry.first);
        Object* o = sg->GetObjectFromID(id);
        auto* actor = o && o->GetType() == _movement_object ? static_cast<MovementObject*>(o) : nullptr;
        const double held = now - owner.since_ms;
        const bool free = actor && actor->NetworkVitalsSupported() && actor->ASGetIntVar("tethered") == 0;
        const vec3 velocity = actor ? actor->velocity : vec3();
        if (lich_handoff_due(&owner.settled_ms, now, held, owner.max_ms, actor != nullptr, free,
                             free ? actor->ASGetIntVar("state") : 0,
                             free ? actor->ASGetIntVar("knocked_out") : 0, &velocity))
            release.push_back(id);
    }

""")
    return source
