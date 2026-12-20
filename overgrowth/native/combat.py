"""Bindings for unmodified core character scripts. Keep effects, sound, and
callbacks on the AngelScript stack, in the order in which Overdone emits them.
Only the computations move into combat.rs. Line counts stay stable.
"""

GROUPS = {
    "aschar.as": ("f9fde5f9be63db101d1a4c911640ff12b2e417349cadbb63aefc86ef2520a0de", [
        (185, 190, """bool flush, exhausted;
        float applied = LichBleed(wound.remaining,wound.applied,damage,available_health,
                                  knocked_out == _awake,flush,exhausted);
        if(applied > 0.0f) {"""),
        (195,197,"""if(flush) FlushWoundXP(wound);
        if(exhausted) progression_wounds.removeAt(0);"""),
        (626,629,"""return LichLongFall(downward_speed,fall_damage_mult,_shock_damage_threshold,
                        ProgressionFallDamageMultiplier(progression_fall_resistance));"""),
        (1438,1455,"""int old_knocked_out = knocked_out;
        int new_shield;
        float damage = LichImpactDamage(impulse,fall_damage_mult,LongFallDamageScale(ragdoll_descent_speed),
                       fall_death,this_mo.controlled,game_difficulty,ko_shield,time-ragdoll_air_start,new_shield);
        PossibleHeadBleed(damage);
        ko_shield = new_shield;"""),
        (3436,3443,"""LichPartialHeal(permanent_health,temp_health,blood_health,block_health,blood_damage,
                    blood_amount,_max_blood_amount,fraction);
    for (uint i = 0; i < progression_wounds.length(); ++i)
        progression_wounds[i].remaining *= 1.0f - fraction;"""),
        (5033,5042,"""float damage = LichRecover(block_health,temp_health,permanent_health,blood_damage,ts.step(),time_step);
    if(damage > 0.0f) {"""),
        (5100,5123,"""float damping = LichResting(ragdoll_static_time,ts.step(),length(this_mo.rigged_object().GetAvgVelocity()),
                    no_freeze,in_water && water_id != -1);
    this_mo.rigged_object().SetRagdollDamping(damping);
    if(damping >= 1.0f) frozen=true;"""),
        (6060,6079,"""float force_mult;
    float block_damage = LichGuardDamage(block_health,attack_getter2.GetBlockDamage(),p_damage_multiplier,
        blunt_mult,species,char.GetIntVar("species"),state == _attack_state && blockable_weapon_attack && has_blocking_weapon,
        attack_getter2.GetSpecial() == "legcannon",force_mult);"""),
        (6087,6124,"""bool can_animate_passive_block;
    bool can_passive_block = LichGuard(block_health,blood_health,game_difficulty,dot(dir,this_mo.GetFacing()),
        sharp_damage,this_mo.rigged_object().GetRelativeCharScale(),species,char.GetIntVar("species"),
        flip_info.IsFlipping(),on_ground,state == _ragdoll_state,this_mo.controlled,startled,state == _attack_state,
        blockable_weapon_attack,has_blocking_weapon,armor_at_hit,g_is_throw_trainer && GetConfigValueBool("tutorials"),
        can_animate_passive_block);"""),
        (6187,6199,"""sharp_damage = LichSharp(sharp_damage,species,char.GetIntVar("species"),
                    weapon_slots[primary_weapon_slot] != -1,attacking_weap_label == "big_sword");"""),
        (6256,6264,""),
        (7063,7076,"""if(!invincible) {
        how_much = LichScaleInjury(how_much,p_damage_multiplier,equipped_damage_factor,
            ProgressionDurabilityMultiplier(progression_health),(!fall_death && zone_killed == 0) ? PvPFactor("bone") : 1.0f,ko_shield);
        float remaining = temp_health, permanent = permanent_health;
        float effective_damage = LichHit(remaining,permanent,how_much,false);
        ScoreDamage(score_source,false,effective_damage,temp_health);
        temp_health = remaining;
        permanent_health = permanent;"""),
        (7110,7122,"""how_much = LichScaleInjury(how_much,p_damage_multiplier,equipped_damage_factor,
        ProgressionDurabilityMultiplier(progression_flesh_health),PvPFactor("bleed"),0);
    if(!invincible) {
        float remaining = blood_health, permanent = permanent_health;
        float effective_damage = LichHit(remaining,permanent,how_much,true);
        ScoreDamage(score_source,true,effective_damage,blood_health);
        blood_health = remaining;
        if(knocked_out == _awake && effective_damage > 0.0f)
            ProgressionReportHit(this_mo.GetID(), score_source >= 0 ? score_source : attacked_by_id, effective_damage, false);
        permanent_health = permanent;"""),
        (7134,7138,"""how_much = LichScaleInjury(how_much,p_damage_multiplier,equipped_damage_factor,
        ProgressionDurabilityMultiplier(progression_flesh_health),PvPFactor("bleed"),0);
    blood_damage += how_much;"""),
        (9380,9393,"""float shock_damage = LichLandingDamage(-old_vel.y,fall_death,fall_damage_mult,
                _shock_damage_threshold,_shock_damage_multiplier,ProgressionFallDamageMultiplier(progression_fall_resistance));
            if(fall_death) temp_health=0.0f;
            if(shock_damage >= 0.0f || fall_death) {
                int old_ko_shield = ko_shield;
                ko_shield = 0;
                score_hit_kind = 5;
                TakeDamage(shock_damage);"""),
    ]),
    # Keep ScoreWound and its public array intact. A mod may hold a handle
    # into this array across both a healing tick and a merged hit.
    "combat_credit.as": ("2abaf15dad8eb7e4ede6544d84e68926a987a802e4d2cf78b4b01045e2125616", [
        (18,28,"""if (!(healed > 0) || score_wounds.isEmpty()) return;
    array<LichCredit> rows(score_wounds.length());
    for (uint i = 0; i < rows.length(); ++i) {
        rows[i].amount = score_wounds[i].amount;
        rows[i].flesh = score_wounds[i].flesh;
    }
    array<uint> removed;
    LichRestoreLedger(rows,flesh,healed,removed);
    for (uint i = 0; i < rows.length(); ++i) score_wounds[i].amount = rows[i].amount;
    for (uint i = removed.length(); i > 0; --i) score_wounds.removeAt(removed[i-1]);"""),
        (51,60,"""uint count = score_wounds.length();
    if (count > 0) {
        ScoreWound@ last = score_wounds[count-1];
        if (LichMergeHit(last.source,last.kind,last.amount,last.when,last.flesh,last.enemy,
                         wound.source,wound.kind,wound.amount,wound.when,wound.flesh,wound.enemy)) return;
    }"""),
        (65,82,"""array<int> assists;
    array<LichCredit> rows(score_wounds.length());
    for (uint i = 0; i < rows.length(); ++i) {
        ScoreWound@ wound = score_wounds[i];
        rows[i].source = wound.source;
        rows[i].kind = wound.kind;
        rows[i].amount = wound.amount;
        rows[i].when = wound.when;
        rows[i].flesh = wound.flesh;
        rows[i].enemy = wound.enemy;
    }
    int kind;
    int credited = LichDefeat(rows,the_time,score_hit_kind,assists,kind);"""),
    ]),
}
