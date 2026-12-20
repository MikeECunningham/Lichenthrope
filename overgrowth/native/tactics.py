"""World queries for the Rust port of the stock AI's combat decisions."""

def response(block):
    mode, prefix = ("BLOCK", "block") if block else ("DODGE", "dodge")
    return f"""bool prepare = ShouldDefend({mode}) && !going_to_{prefix};
    float event_time = -1.0f, predictability = 0.0f;
    if (prepare) {{
        MovementObject@ target = ReadCharacterID(chase_target_id);
        event_time = target.rigged_object().anim_client().GetTimeUntilEvent("blockprepare");
        predictability = target.GetFloatVar("attack_predictability");
    }}
    return LichDefense({prefix}_delay,ts.step(),event_time,p_block_skill,predictability,game_difficulty,
                       {str(block).lower()},going_to_{prefix},prepare,sub_goal == _provoke_attack,group_leader != -1);"""

GROUPS = {
    "enemycontrol.as": ("d7c6bed67f1b9590276cd9c150e85a11dc155698a784e83f975d7508c502574a", [
        (341,378,"""bool incoming = state == _movement_state && attack_getter2.GetFleshUnblockable() != 0;
    bool knife = false;
    if(incoming) {
        int item = GetCharPrimaryWeapon(ReadCharacterID(attacker_id));
        knife = item != -1 && ItemExists(item) && ReadItemID(item).GetLabel() == "knife";
    }
    return LichDodge(incoming,knife,weapon_slots[primary_weapon_slot] != -1,sub_goal == _provoke_attack,
                     game_difficulty,active_dodge_time,time,the_time,last_dodge_time);"""),
        (382,400,"""return LichBlock(g_is_throw_trainer && GetConfigValueBool("tutorials"),species == _cat,
                     num_hit_on_ground,active_blocking,flip_info.IsRolling() || state == _ground_state || state == _ragdoll_state,
                     last_throw_attempt_time,time,kThrowDelay);"""),
        (1278,1382,"""bool has_target = chase_target_id != -1 && ObjectExists(chase_target_id);
    bool down=false, distracted=false, threat=false, push=false, knife=false, reach=false;
    int primary = weapon_slots[primary_weapon_slot];
    float dist_sq = 0.0f;
    if(primary != -1) {
        string label = ReadItemID(primary).GetLabel();
        reach = label == "staff" || label == "spear";
    }
    if(has_target) {
        MovementObject@ target = ReadCharacterID(chase_target_id);
        dist_sq = distance_squared(target.position,this_mo.position);
        down = target.GetIntVar("state")==_ragdoll_state;
        distracted = target.GetIntVar("state")==_attack_state && target.GetIntVar("target_id")!=this_mo.GetID();
        if(!reach && !distracted) {
            int item = GetCharPrimaryWeapon(target);
            knife = item != -1 && ItemExists(item) && ReadItemID(item).GetLabel()=="knife";
            threat = target.GetFloatVar("threat_amount") > 0.5 && target.controlled && !target.GetBoolVar("feinting");
            push = primary == -1 && item != -1 && (last_throw_attempt_time > time-kThrowDelay || last_dodge_time > time-kDodgeDelay);
        }
    }
    return AISubGoal(LichChooseGoal(game_difficulty,p_aggression,p_ground_aggression,the_time,dist_sq,
        target_on_ground_time,ground_punish_decision,species==_wolf,group_leader==-1 && followers.size()>0,
        group_leader!=-1,dont_attack_before>time,state==_ragdoll_state || state==_hit_reaction_state,
        has_target,down,reach,distracted,threat,push,knife));"""),
        (1407,1415,"return LichRangeChange(instant_range_change,ts.frames());"),
        (2159,2249,"""bool reach = false;
        if(sub_goal == _rush_and_attack && weapon_slots[primary_weapon_slot] != -1) {
            string label = ReadItemID(weapon_slots[primary_weapon_slot]).GetLabel();
            reach = label == "staff" || label == "spear";
        }
        LichPosture(sub_goal,ts.frames(),got_hit_by_leg_cannon_count,game_difficulty,p_block_skill,p_aggression,
                    distance_squared(this_mo.position,target.position),reach,combat_allowed,target_attack_range,
                    strafe_vel,instant_range_change,ai_attacking,might_avoid_jump_kick,will_avoid_jump_kick,
                    will_counter_jump_kick,wants_to_roll);"""),
        (2489,2520,"""if(chase_target_id == -1 || (species != _cat && species != _dog)) return false;
    bool eligible=secondary_weapon_id != -1 || (primary_weapon_id != -1 && ReadItemID(primary_weapon_id).GetLabel() == "knife");
    MovementObject@ target=ReadCharacterID(chase_target_id);
    return LichThrowItem(species == _cat,species == _dog,eligible,p_aggression,game_difficulty,
        !target.GetBoolVar("on_ground") && target.GetIntVar("state") != _ragdoll_state,
        distance_squared(this_mo.position,target.position),dot(target.GetFacing(),this_mo.GetFacing()),
        dot(target.position-this_mo.position,target.velocity),dot(target.velocity,target.velocity));"""),
        (2567,2579,"""return LichAttack(LobbyEscortHoldFire(),species==_wolf,block_stunned,ai_attacking,startled,combat_allowed);"""),
        (2587,2595,"""return LichGroundRoll(roll_after_ragdoll_delay,ragdoll_time,CanRoll(),combat_allowed,startled,goal==_attack);"""),
        (2601,2613,"""if(!LichGuardReady(bod==BLOCK,active_block_recharge,active_dodge_recharge_time,time,
        goal==_attack,startled,chase_target_id!=-1,hostile)) return false;"""),
        (2625,2650,"""return goal==_attack && LichDeflect(species==_wolf,species==_cat,followers.size()!=0 || group_leader!=-1,
                                    g_weapon_catch_skill,game_difficulty);"""),
        (2658,2700,response(True)),
        (2704,2738,response(False)),
    ]),
}
