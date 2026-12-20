"""Keep per-character arrays, world queries and event dispatch in the VM."""
GROUPS = {
    "situationawareness.as": ("efe71ed4eb89bde5738f44a0c6413ce0be584ea8e3e13d7fb6dec1af29a4975d", [
        (152,153,"known_chars[i].interest = LichInterest(this_mo.position,char_pos);"),
        (173,194,"""array<float> weights(look_targets.length());
        for(uint i=0; i<look_targets.length(); ++i) weights[i]=look_targets[i].interest;
        int chosen=LichPickLook(weights,RangedRandomFloat(0.0f,1.0f));
        lt.type=_none;
        if(chosen!=-1) lt=look_targets[chosen];"""),
        (219,221,"""vec3 from=this_mo.position, forward(0.0f);
        if(this_mo.controlled) { from=camera.GetPos(); forward=camera.GetFacing(); }"""),
        (230,242,"LichFocus(this_mo.controlled,from,forward,char.position,known_chars[i].id,closest_id,closest_dist);"),
    ]),
    "enemycontrol.as": ("27a7ba979d41274e2f265b0a05c9f755b119718bfe01654fbe5ef9472d857e5b", [
        (173,177,'''return LichRecentDamage(character.GetFloatVar("last_damaged_time"),character.GetFloatVar("time"));'''),
        (195,206,'''if(!LichEscortPoll(player_id,time,kLobbyEscortThreatCheckInterval,lobby_escort_last_player_id,
        lobby_escort_aggressor,lobby_escort_combat_until,lobby_escort_threat_check_time)) return;'''),
        (252,261,'''if(LichEscortEngage(fighting,response_target,time,kLobbyEscortCombatGrace,
                        lobby_escort_combat_until,lobby_escort_aggressor)) ReactToNoticedCharacter(response_target);'''),
        (1437,1447,'''for(uint i=0; i<situation.known_chars.size(); ++i) {
        LichThreat(situation.known_chars[i].friendly,situation.known_chars[i].knocked_out==_awake,
            this_mo.position,situation.known_chars[i].last_known_position,situation.known_chars[i].id,
            closest_enemy,closest_dist);
    }'''),
        (1689,1714,'''if(!LobbyEscortHoldFire() && char.GetIntVar("knocked_out")==_awake &&
                LichGuardSight(goal==_patrol,char.GetIntVar("invisible_when_stationary"),char.GetFloatVar("duck_amount"),
                    length_squared(char.velocity),distance_squared(this_mo.position,char.position),fov_focus[2],enemy_seen)) {
                ++num_enemies_visible;
                if(goal==_patrol || goal==_investigate) {
                    ai_look_target=char.position+char.velocity*(next_vision_check_time-time);
                    ai_look_override_time=time+2.0;
                }
            }'''),
        (1722,1749,'''int response=LichThreshold(enemy_seen,num_enemies_visible,kEnemySeenFadeSpeed);
    if(response!=0) {
        array<int> enemies;
        GetMatchingCharactersInArray(visible_characters,enemies,_TC_ENEMY | _TC_CONSCIOUS);
        int closest_id=GetClosestCharacterInArray(this_mo.position,enemies,0.0f);
        if(response==2) {
            if(closest_id!=-1) Notice(closest_id);
            enemy_seen=1.0f;
        } else if(closest_id!=-1 && goal==_patrol) {
            MovementObject@ target=ReadCharacterID(closest_id);
            nav_target=this_mo.position+normalize(target.position-this_mo.position)*3.0f;
            SetGoal(_investigate);
            SetSubGoal(_investigate_slow);
            investigate_target_id=-1;
        }
    }'''),
    ])
}
