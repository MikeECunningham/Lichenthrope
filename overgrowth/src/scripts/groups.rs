// Portions copyright 2022 Wolfire Games LLC, modified by Overgrowth Online
// contributors and Overdone. SPDX-License-Identifier: Apache-2.0
// Each pair is an exact AngelScript fragment and the binding to the Rust
// implementation. Whitespace is significant, including trailing newlines.
&[
    Group { name: b"aschar.as", label: "motion guard", rules: &[
        (b"void CheckForNANPosAndVel(int num) {\n    if(this_mo.position != this_mo.position) {",
         b"void CheckForNANPosAndVel(int num) { if(LichMotionValid(this_mo)) return;\n    if(this_mo.position != this_mo.position) {"),
    ] },
    Group { name: b"enemycontrol.as", label: "squad search", rules: &[
        (br#"            for(int i = 0, len=GetNumCharacters(); i < len; ++i) {
                MovementObject@ char = ReadCharacter(i);

                if(char.GetID() != my_id &&
                        !char.controlled &&
                        (!target_known || distance_squared(char.position, target_pos) < 9.0) &&"#,
         br#"            for(int i = 0, len=GetNumCharacters(); i < len; ++i) {
                if(target_known) { i = LichNextNearbyAI(i,len,target_pos,9.0f); if(i == len) break; }
                MovementObject@ char = ReadCharacter(i);
                if(char.GetID() != my_id &&
                        !char.controlled &&
                        (!target_known || distance_squared(char.position, target_pos) < 9.0) &&"#),
    ] },
    Group { name: b"aschar.as", label: "sight rays", rules: &[
        (br#"    float length = distance(start, end);
    int num_segments = max(1, min(int(length / 5), 10));
    vec3 hit;

    for(int i = 0; i < num_segments; ++i) {
        vec3 temp_end = mix(start, end, (i + 1) / float(num_segments));
        hit = col.GetRayCollision(mix(start, end, i / float(num_segments)), temp_end);

        if(hit != temp_end) {
            break;
        }
    }

    LeaveTelemetryZone();  // GetRayCollision"#,
         b"    vec3 hit = col.GetSightRayCollision(start, end);\n    LeaveTelemetryZone();  // GetRayCollision\n\n\n\n\n\n\n\n\n\n\n\n"),
    ] },
    Group { name: b"threatcheck.as", label: "threat count", rules: &[
        (br#"    int num = GetNumCharacters();
    int num_threats = 0;
    for(int i=0; i<num; ++i){
        MovementObject@ char = ReadCharacter(i);
        if(ReadObjectFromID(char.GetID()).GetEnabled() && char.GetIntVar("knocked_out") == _awake && !player_char.OnSameTeam(char))
        {
            ++num_threats;
        }
    }
    return num_threats;"#,
         b"    return CountAwakeEnemies(player_char, _awake);\n\n\n\n\n\n\n\n\n"),
    ] },
    // Challenge screens capture gameplay input until a reset. A local knockout
    // while another player is fighting only starts spectating.
    Group { name: b"challengelevel.as", label: "co-op challenge outcome", rules: &[
        (br#"    if(player_char.GetIntVar("knocked_out") != _awake){
        failure = true;"#, br#"    if(player_char.GetIntVar("knocked_out") != _awake && AllPlayersDown()){
        failure = true;"#),
    ] },
    Group { name: b"lobby_pvp_ai.as", label: "squad focus", rules: &[
        (r####"    float radius = min(40.0f, max(2.0f, pvp_engage_radius));
"####.as_bytes(),r####"    if(LichPlanning()) return LichCanPursue(this_mo,enemy,pvp_engage_radius,pvp_leash_radius,vec3(pvp_leash_x,pvp_leash_y,pvp_leash_z)); float radius = min(40.0f, max(2.0f, pvp_engage_radius));
"####.as_bytes()),
        (r####"       enemy.GetIntVar("knocked_out") != _awake || this_mo.OnSameTeam(enemy)) return false;
"####.as_bytes(),r####"       (LichPlanning() ? LichObservedKnockout(enemy,enemy.GetIntVar("knocked_out")) : enemy.GetIntVar("knocked_out")) != _awake || this_mo.OnSameTeam(enemy)) return false;
"####.as_bytes()),
        (r####"        if(!ReadObjectFromID(id).GetEnabled() || actor.GetIntVar("knocked_out") != _awake ||
"####.as_bytes(),r####"        if(!ReadObjectFromID(id).GetEnabled() || (LichPlanning() ? LichObservedKnockout(actor,actor.GetIntVar("knocked_out")) : actor.GetIntVar("knocked_out")) != _awake ||
"####.as_bytes()),
        (r####"        if(!this_mo.OnSameTeam(actor) && actor.GetIntVar("knocked_out") == _awake) {
"####.as_bytes(),r####"        if(!this_mo.OnSameTeam(actor) && (LichPlanning() ? LichObservedKnockout(actor,actor.GetIntVar("knocked_out")) : actor.GetIntVar("knocked_out")) == _awake) {
"####.as_bytes()),
        (r####"           !ReadObjectFromID(id).GetEnabled() || ally.GetIntVar("knocked_out") != _awake) continue;
"####.as_bytes(),r####"           !ReadObjectFromID(id).GetEnabled() || (LichPlanning() ? LichObservedKnockout(ally,ally.GetIntVar("knocked_out")) : ally.GetIntVar("knocked_out")) != _awake) continue;
"####.as_bytes()),
        (r####"    int index = bots.find(this_mo.GetID());
"####.as_bytes(),r####"    if(LichPlanning()) { int lead=LichPatrolLeader(this_mo.GetID(),bots,humans); pvp_dm_leader = lead == this_mo.GetID() ? -1 : lead; pvp_assignment = lead+1; return; } int index = bots.find(this_mo.GetID());
"####.as_bytes()),
        (r####"    for(uint i = 0; i < nearby.length(); ++i) {
"####.as_bytes(),r####"    if(LichPlanning()) nearby.sortAsc(); for(uint i = 0; i < nearby.length(); ++i) {
"####.as_bytes()),
        (r####"        if(id == this_mo.GetID()) continue;
"####.as_bytes(),r####"        if(id == this_mo.GetID() || (LichPlanning() && i > 0 && nearby[i-1] == id)) continue;
"####.as_bytes()),
        (r####"            if(ally.GetIntVar("state") == _attack_state) {
"####.as_bytes(),r####"            if((LichPlanning() ? LichObservedState(ally,ally.GetIntVar("state")) : ally.GetIntVar("state")) == _attack_state) {
"####.as_bytes()),
        (r####"                target = ally.GetIntVar("target_id");
"####.as_bytes(),r####"                target = LichPlanning() ? LichObservedTarget(ally,ally.GetIntVar("target_id")) : ally.GetIntVar("target_id");
"####.as_bytes()),
        (r####"                if(MovementObjectExists(target) && distance_squared(ally.position, ReadCharacterID(target).position) <= 36.0f)
"####.as_bytes(),r####"                if(MovementObjectExists(target) && (LichPlanning() ? LichCloseSupport(ally,ReadCharacterID(target)) : distance_squared(ally.position, ReadCharacterID(target).position) <= 36.0f))
"####.as_bytes()),
        (r####"        int support = 0;
"####.as_bytes(),r####"        if(LichPlanning()){ LichConsider(this_mo,ReadCharacterID(id),pvp_focus,pvp_priority_target,supporting,weight,best,next); continue; } int support = 0;
"####.as_bytes()),
        (r####"            target_history.Update(target.position, target.velocity, time);
"####.as_bytes(),r####"            vec3 pt=target.position, v=target.velocity; if(LichPlanning()) LichObservedMotion(target,pt,v); target_history.Update(pt,v,time);
"####.as_bytes()),
    ]},
    Group { name: b"lobby_pvp_ai.as", label: "squad reports", rules: &[
        (r####"            same_order = pvp_assignment == ally.GetIntVar("pvp_assignment") &&
                         (pvp_assignment != 0 || lobby_escort_player_id == ally.GetIntVar("lobby_escort_player_id"));
            float age = ally.GetFloatVar("time") - ally.GetFloatVar("pvp_sight_time");
            if(!custom_vision && age >= 0.0f && age < 0.75f) {
                int count = ally.GetIntVar("pvp_seen_count");
                for(int j = 0; j < count; ++j) {
                    int opponent = ally.GetArrayIntVar("pvp_seen_ids", j);
                    if(observed.find(opponent) < 0) observed.insertLast(opponent);
                }
            }
            target = ally.GetIntVar("pvp_focus");
"####.as_bytes(),r####"            int assignment, escort; int count = LichReadSquad(ally, assignment, escort, target);
            bool snapshot = count >= 0;
            if(!snapshot) {
                assignment = ally.GetIntVar("pvp_assignment"); escort = ally.GetIntVar("lobby_escort_player_id");
                float age = ally.GetFloatVar("time") - ally.GetFloatVar("pvp_sight_time");
                count = age >= 0.0f && age < 0.75f ? ally.GetIntVar("pvp_seen_count") : 0; target = ally.GetIntVar("pvp_focus");
            }
            same_order = pvp_assignment == assignment && (pvp_assignment != 0 || lobby_escort_player_id == escort);
            for(int j = 0; !custom_vision && j < count; ++j) {
                int opponent = snapshot ? LichDirectContact(ally, j) : ally.GetArrayIntVar("pvp_seen_ids", j);
                if(observed.find(opponent) < 0) observed.insertLast(opponent); }
"####.as_bytes()),
    ]},
    Group { name: b"situationawareness.as", label: "tick posture", rules: &[
        (r####"            known_chars[already_known].knocked_out = char.GetIntVar("knocked_out");
"####.as_bytes(),r####"            known_chars[already_known].knocked_out = LichObservedKnockout(char,char.GetIntVar("knocked_out"));
"####.as_bytes()),
    ]},
    Group { name: b"enemycontrol.as", label: "tick posture", rules: &[
        (r####"        return player.controlled && player.GetBoolVar("on_ground") &&
               player.GetIntVar("state") == _movement_state && player.GetIntVar("pickup_layer") == -1 &&
"####.as_bytes(),r####"        return player.controlled && LichObservedGrounded(player,player.GetBoolVar("on_ground")) &&
               LichObservedState(player,player.GetIntVar("state")) == _movement_state && player.GetIntVar("pickup_layer") == -1 &&
"####.as_bytes()),
        (r####"    int player_target = player !is null && player.GetIntVar("state") == _attack_state ? player.GetIntVar("target_id") : -1;
"####.as_bytes(),r####"    int player_target = player !is null && LichObservedState(player,player.GetIntVar("state")) == _attack_state ? LichObservedTarget(player,player.GetIntVar("target_id")) : -1;
"####.as_bytes()),
        (r####"           enemy.GetIntVar("knocked_out") == _awake &&
"####.as_bytes(),r####"           LichObservedKnockout(enemy,enemy.GetIntVar("knocked_out")) == _awake &&
"####.as_bytes()),
        (r####"           enemy.GetIntVar("knocked_out") != _awake ||
"####.as_bytes(),r####"           LichObservedKnockout(enemy,enemy.GetIntVar("knocked_out")) != _awake ||
"####.as_bytes()),
        (r####"        int target = enemy.GetIntVar("target_id");
        bool incoming = enemy.GetIntVar("state") == _attack_state &&
"####.as_bytes(),r####"        int target = LichObservedTarget(enemy,enemy.GetIntVar("target_id"));
        bool incoming = LichObservedState(enemy,enemy.GetIntVar("state")) == _attack_state &&
"####.as_bytes()),
        (r####"            target = enemy.GetIntVar("chase_target_id");
"####.as_bytes(),r####"            target = LichObservedChase(enemy,enemy.GetIntVar("chase_target_id"));
"####.as_bytes()),
        (r####"            incoming = can_pursue && enemy.GetIntVar("goal") == _attack &&
"####.as_bytes(),r####"            incoming = can_pursue && LichObservedGoal(enemy,enemy.GetIntVar("goal")) == _attack &&
"####.as_bytes()),
        (r####"                if(char.GetIntVar("state") != _attack_state || char.GetIntVar("target_id") == this_mo.GetID()) {
"####.as_bytes(),r####"                if(LichObservedState(char,char.GetIntVar("state")) != _attack_state || LichObservedTarget(char,char.GetIntVar("target_id")) == this_mo.GetID()) {
"####.as_bytes()),
        (r####"        if(!target.GetBoolVar("on_ground") && species != _wolf && target.GetIntVar("state") != _ragdoll_state) {
"####.as_bytes(),r####"        if(!LichObservedGrounded(target,target.GetBoolVar("on_ground")) && species != _wolf && LichObservedState(target,target.GetIntVar("state")) != _ragdoll_state) {
"####.as_bytes()),
        (r####"        MovementObject@ target_char = ReadCharacterID(chase_target_id);
        bool target_in_air = !target_char.GetBoolVar("on_ground") && target_char.GetIntVar("state") != _ragdoll_state;
        float distance_sq_to_target = distance_squared(this_mo.position, target_char.position);
"####.as_bytes(),r####"        MovementObject@ target_char = ReadCharacterID(chase_target_id); vec3 seen_pos = target_char.position, seen_vel = target_char.velocity, seen_look = target_char.GetFacing(); LichObservedPose(target_char, seen_pos, seen_vel, seen_look);
        bool target_in_air = !LichObservedGrounded(target_char,target_char.GetBoolVar("on_ground")) && LichObservedState(target_char,target_char.GetIntVar("state")) != _ragdoll_state;
        float distance_sq_to_target = distance_squared(this_mo.position, seen_pos);
"####.as_bytes()),
        (r####"            return dot(target_char.GetFacing(), this_mo.GetFacing()) >= 0.0 &&
                dot(target_char.position - this_mo.position, target_char.velocity) >= 0.0 &&
                dot(target_char.velocity, target_char.velocity) >= 30.0;
"####.as_bytes(),r####"            return dot(seen_look, this_mo.GetFacing()) >= 0.0 &&
                dot(seen_pos - this_mo.position, seen_vel) >= 0.0 &&
                dot(seen_vel, seen_vel) >= 30.0;
"####.as_bytes()),
    ]},
    Group { name: b"situationawareness.as", label: "tick observations", rules: &[
        (r####"            known_chars[already_known].last_known_position = char.position;
            known_chars[already_known].last_known_velocity = char.velocity;
"####.as_bytes(),r####"            known_chars[already_known].last_known_position = char.position;
            known_chars[already_known].last_known_velocity = char.velocity; LichObservedMotion(char,known_chars[already_known].last_known_position,known_chars[already_known].last_known_velocity);
"####.as_bytes()),
        (r####"            vec3 char_pos = ReadCharacterID(known_chars[i].id).position;
"####.as_bytes(),r####"            vec3 char_pos = ReadCharacterID(known_chars[i].id).position; { vec3 lich_vel; LichObservedMotion(ReadCharacterID(known_chars[i].id),char_pos,lich_vel); }
"####.as_bytes()),
    ]},
    Group { name: b"enemycontrol.as", label: "simultaneous gear claims", rules: &[
        (r####"void MindReceiveMessage(string msg) {
    TokenIterator token_iter;
    token_iter.Init();

    if(!token_iter.FindNextToken(msg)) {
        return;
    }

"####.as_bytes(),r####"void MindReceiveMessage(string msg) {
    if(msg == "lich_gear_assignment") { int award = LichGrantedGear(this_mo);
        if(award >= 0 && survival_intermission && knocked_out == _awake && weapon_slots[primary_weapon_slot] == -1 &&
           (goal == _patrol || goal == _escort || goal == _investigate) && ItemExists(award) && IsItemPickupable(ReadItemID(award))) {
            weapon_target_id = award; scavenging = true; get_weapon_time = 0.0f;
            old_goal = goal; old_sub_goal = sub_goal; SetGoal(_get_weapon); } return; }
    TokenIterator token_iter; token_iter.Init(); if(!token_iter.FindNextToken(msg)) return;

"####.as_bytes()),
        (r####"if(d < nearest && ReachableFloorWeapon(at, has_nav)) { nearest = d; best = id; }"####.as_bytes(),r####"if(d < nearest && ReachableFloorWeapon(at, has_nav)) { if(LichGatherGear()) { LichOfferGear(this_mo,id,d); best = -2; } else { nearest = d; best = id; } }"####.as_bytes()),
        (r####"if(weapon < 0) { get_weapon_delay = kGetWeaponDelay; return; }"####.as_bytes(),r####"if(idle_survival && weapon == -2) return; if(weapon < 0) { get_weapon_delay = kGetWeaponDelay; return; }"####.as_bytes()),
    ]},
    Group { name: b"enemycontrol.as", label: "tick observations", rules: &[
        (r####"            MovementObject@ char = ReadCharacterID(target);
            target_history.Update(char.position, char.velocity, time);
"####.as_bytes(),r####"            MovementObject@ char = ReadCharacterID(target);
            { vec3 lich_pos = char.position, lich_vel = char.velocity; LichObservedMotion(char,lich_pos,lich_vel); target_history.Update(lich_pos,lich_vel,time); }
"####.as_bytes()),
        (r####"            if(char.visible || omniscient) {
                target_history.Update(char.position, char.velocity, time);
            }  else {
                target_history.Update(char.position, vec3(0.0), time);
"####.as_bytes(),r####"            if(char.visible || omniscient) {
                { vec3 lich_pos = char.position, lich_vel = char.velocity; LichObservedMotion(char,lich_pos,lich_vel); target_history.Update(lich_pos,lich_vel,time); }
            }  else {
                { vec3 lich_pos = char.position, lich_vel = char.velocity; LichObservedMotion(char,lich_pos,lich_vel); target_history.Update(lich_pos,vec3(0.0),time); }
"####.as_bytes()),
        (r####"        if(id == chase_target_id) {
            target_history.Update(char.position, char.velocity, time);
"####.as_bytes(),r####"        if(id == chase_target_id) {
            { vec3 lich_pos = char.position, lich_vel = char.velocity; LichObservedMotion(char,lich_pos,lich_vel); target_history.Update(lich_pos,lich_vel,time); }
"####.as_bytes()),
        (r####"        if((omniscient && !lobby_pvp_ai) || SurvivalSight(chase_target) ||
           (chase_target.visible && VisibilityCheck(head_pos, chase_target))) {
            target_history.Update(chase_target.position, chase_target.velocity, time);
"####.as_bytes(),r####"        if((omniscient && !lobby_pvp_ai) || SurvivalSight(chase_target) ||
           (chase_target.visible && VisibilityCheck(head_pos, chase_target))) {
            { vec3 lich_pos = chase_target.position, lich_vel = chase_target.velocity; LichObservedMotion(chase_target,lich_pos,lich_vel); target_history.Update(lich_pos,lich_vel,time); }
"####.as_bytes()),
    ]},
    Group { name: b"aircontrols.as", label: "traversal", rules: &[
        (r####"        return max(0.3f, min(1.0f,max(0.0f,(length(this_mo.velocity)-10.0f)*0.05f)));
"####.as_bytes(), r####"        return LichAirFlail(this_mo.velocity);
"####.as_bytes()),
        (r####"        float up_coord = this_mo.velocity.y/max(0.001f,p_jump_initial_velocity) + 0.5f;
        up_coord = min(1.5f,up_coord)+jump_launch*0.5f;
        up_coord *= -0.5f;
        up_coord += 0.5f;
        float flailing = GetFlailingAmount();
        flailing = min(0.6f+sin(time*2.0f)*0.2f,flailing);
"####.as_bytes(), r####"        float up_coord, flailing; LichAirPose(this_mo.velocity, p_jump_initial_velocity, jump_launch, time, up_coord, flailing);





"####.as_bytes()),
        (r####"            if(WantsToAccelerateJump()){
                // if there's fuel left and character is not moving down, height can still be increased
                if(jetpack_fuel > 0.0 && this_mo.velocity.y > 0.0) {
                    jetpack_fuel -= p_jump_fuel_burn * ts.step();
                    this_mo.velocity.y += p_jump_fuel_burn * ts.step();
                }
            } else {
                jetpack_fuel = 0.0f; // Don't allow releasing jump and then pressing it again
                // the character is pushed downwards to allow for smaller, controlled jumps
                if(down_jetpack_fuel > 0.0){
                    down_jetpack_fuel -= p_jump_fuel_burn * ts.step();
                    this_mo.velocity.y -= p_jump_fuel_burn * ts.step();
                }
            }
"####.as_bytes(), r####"            LichJumpThrust(this_mo.velocity.y, jetpack_fuel, down_jetpack_fuel, WantsToAccelerateJump(), p_jump_fuel_burn, ts.step());













"####.as_bytes()),
        (r####"                this_mo.velocity += target_velocity * p_jump_air_control * ts.step();
"####.as_bytes(), r####"                LichAcceleration(this_mo.velocity, target_velocity, p_jump_air_control, ts.step());
"####.as_bytes()),
        (r####"        vec3 jump_vel = target_velocity * run_speed;
        jump_vel.y = p_jump_initial_velocity;

        vec3 jump_dir = normalize(jump_vel);
        if(dot(jump_dir, temp_ground_normal) < 0.3f){
            vec3 ground_up = temp_ground_normal;
            vec3 ground_front = target_velocity;
            if(length_squared(ground_front) == 0){
                ground_front = vec3(0,0,1);
            }
            vec3 ground_right = normalize(flatten(cross(ground_up, ground_front)));
            ground_front = normalize(cross(ground_right, ground_up));
            ground_up = normalize(cross(ground_front,ground_right));

            vec3 ground_space;
            ground_space.x = dot(ground_right, jump_vel);
            ground_space.y = dot(ground_up, jump_vel);
            ground_space.z = dot(ground_front, jump_vel);

            vec3 corrected_ground_space = vec3(0,p_jump_initial_velocity,length(target_velocity)*run_speed);
            ground_space = corrected_ground_space;

            jump_vel = ground_space.x * ground_right +
                       ground_space.y * ground_up +
                       ground_space.z * ground_front;
        }

        if(jump_vel.y > p_jump_initial_velocity){
            jump_vel.y = p_jump_initial_velocity;
        }

        return jump_vel;
"####.as_bytes(), r####"        vec3 result; LichJumpVelocity(target_velocity, temp_ground_normal, run_speed, p_jump_initial_velocity, result); return result;































"####.as_bytes()),
    ] },
    Group { name: b"fliproll.as", label: "traversal", rules: &[
        (r####"        // Set flip angle to be close to 0.0 so it can target 1.0, and
        // chain smoothly with other flips
        float new_angle = old_angle - floor(old_angle);
        if(new_angle > 0.5f){
            new_angle -= 1.0f;
        }
        return new_angle;
"####.as_bytes(), r####"        return LichFlipStart(old_angle);






"####.as_bytes()),
        (r####"        if(flipping){
            flip_progress += _flip_speed * ts.step();
            if(flip_progress > 0.5f){
                flipped = true;
            }
            if(flip_progress > 1.0f){
                flipping = false;
            }
        }
"####.as_bytes(), r####"        LichFlipProgress(flip_progress, flipping, flipped, false, _flip_speed, ts.step());








"####.as_bytes()),
        (r####"        target_flip_tuck = min(1.0f,max(0.0f,flip_vel));
        if(flipping){
            target_flip_tuck = max(sin(flip_progress*3.1417f),target_flip_tuck);
        }
        flip_tuck = mix(target_flip_tuck,flip_tuck,_flip_tuck_inertia);
"####.as_bytes(), r####"        LichFlipTuck(flip_vel, flip_progress, flipping, flip_tuck, target_flip_tuck, _flip_tuck_inertia);




"####.as_bytes()),
        (r####"        flip_vel += (target_flip_angle - flip_angle) * ts.step() * _flip_accel;
        flip_angle += flip_vel * ts.step() ;
        flip_vel *= pow(_flip_vel_inertia, ts.frames());
"####.as_bytes(), r####"        LichFlipAngle(flip_angle, flip_vel, target_flip_angle, ts.step(), ts.frames(), _flip_accel, _flip_vel_inertia);


"####.as_bytes()),
        (r####"        flip_progress += _roll_speed * ts.step();
        if(flip_progress > 1.0f){
            flipping = false;
        }
"####.as_bytes(), r####"        LichFlipProgress(flip_progress, flipping, flipped, true, _roll_speed, ts.step());



"####.as_bytes()),
        (r####"            this_mo.velocity = mix(adjusted_vel * _roll_ground_speed,
                                this_mo.velocity, 
                                pow(0.95f,ts.frames()));
"####.as_bytes(), r####"            LichRollMotion(this_mo.velocity, adjusted_vel, _roll_ground_speed, ts.frames());


"####.as_bytes()),
        (r####"        if(flip_progress < 0.8f){
            target_duck_amount = 1.0f;
        }
        if(flip_progress < 0.95f){
            duck_vel = 2.5f;
        }
        duck_amount = min(1.25f, duck_amount);
"####.as_bytes(), r####"        LichRollDuck(flip_progress, target_duck_amount, duck_vel, duck_amount);






"####.as_bytes()),
        (r####"        float old_flip_angle = flip_angle;
        flip_angle = mix(target_flip_angle, flip_angle, pow(0.8f,ts.frames()));
        flip_vel = (flip_angle - old_flip_angle)/(ts.step());
"####.as_bytes(), r####"        LichRollAngle(flip_angle, flip_vel, target_flip_angle, ts.step(), ts.frames());


"####.as_bytes()),
        (r####"        return abs(flip_info.flip_angle - 0.5f)<0.3f;
"####.as_bytes(), r####"        return LichBadLanding(flip_info.flip_angle);
"####.as_bytes()),
    ] },
    Group { name: b"aschar.as", label: "traversal", rules: &[
        (r####"                    float speed_mult = max_speed > 0 ? min(1.0f, length(this_mo.velocity) / max_speed + 0.2f) : 0.0f;
                    jump_info.StartJump(target_velocity * speed_mult, false);
"####.as_bytes(), r####"                    vec3 launch; LichTakeoff(target_velocity, this_mo.velocity, max_speed, launch);
                    jump_info.StartJump(launch, false);
"####.as_bytes()),
        (r####"    vec3 right = normalize(cross(ground_normal, vec3(0, 0, 1)));
    vec3 front = normalize(cross(right, ground_normal));
    vec3 ground_space_vec = right * world_space_vec.x +
                            front * world_space_vec.z +
                            ground_normal * world_space_vec.y;

    if(!this_mo.controlled) {
        vec3 flat = normalize(world_space_vec)*
            sqrt(ground_space_vec.x * ground_space_vec.x +
                 ground_space_vec.z * ground_space_vec.z);
        ground_space_vec.x = flat.x;
        ground_space_vec.z = flat.z;
    }

    return ground_space_vec;
"####.as_bytes(), r####"    vec3 result; LichGroundSpace(world_space_vec, ground_normal, this_mo.controlled, result); return result;














"####.as_bytes()),
        (r####"    vec3 flat_ground_normal = ground_normal;
    flat_ground_normal.y = 0.0f;
    float flat_ground_length = length(flat_ground_normal);
    flat_ground_normal = normalize(flat_ground_normal);

    if(flat_ground_length > 0.9f) {
        if(this_mo.controlled && dot(target_velocity, flat_ground_normal) < 0.0f) {
            target_velocity -= dot(target_velocity, flat_ground_normal) * flat_ground_normal;
        }
    }

    if(flat_ground_length > 0.6f) {
        if(this_mo.controlled && dot(this_mo.velocity, flat_ground_normal) > -0.8f) {
            target_velocity -= dot(target_velocity, flat_ground_normal) * flat_ground_normal;
            target_velocity += flat_ground_normal * flat_ground_length;

            if(!sliding) {
                feet_moving = true;
            }
        }

        if(length(target_velocity)>1.0f) {
            target_velocity = normalize(target_velocity);
        }
    }

    if(sliding) {
        this_mo.position += flat_ground_normal * ts.step() * 2.0;
    }
"####.as_bytes(), r####"    LichSteer(target_velocity, this_mo.position, feet_moving, ground_normal, this_mo.velocity, this_mo.controlled, sliding, ts.step());




























"####.as_bytes()),
        (r####"    float curr_speed = length(this_mo.velocity);
"####.as_bytes(), r####"    
"####.as_bytes()),
        (r####"    if(this_mo.controlled) {
        max_speed *= 1.0 - slope_cost;
    } else {
        max_speed *= mix(1.0, 1.0 - slope_cost, 0.7);  // AI characters are less affected by slopes
    }

    max_speed = max(curr_speed * 0.98f, max_speed);
    max_speed = min(max_speed, true_max_speed);

    float accel_mult = 1.0;

    if(species == _wolf) {
        max_speed *= 1.5;
        accel_mult *= 0.8;
    }

    float speed = _walk_accel * run_phase;

    if(character_getter.GetTag("species") == "cat") {
        speed = mix(speed, speed * _duck_speed_mult, duck_amount * 0.5f);
    } else {
        speed = mix(speed, speed * _duck_speed_mult, duck_amount);
    }

    if(in_plant > 0.0f) {
        speed *= mix(1.0f, mix(0.6f, 0.9f, duck_amount), in_plant);
    }

    this_mo.velocity += adjusted_vel * ts.step() * speed * accel_mult;
"####.as_bytes(), r####"    max_speed = LichStride(this_mo.velocity, adjusted_vel, max_speed, true_max_speed,
        slope_cost, _walk_accel, run_phase, _duck_speed_mult, duck_amount, in_plant, ts.step(),
        this_mo.controlled, species == _wolf, character_getter.GetTag("species") == "cat");


























"####.as_bytes()),
        (r####"    if(on_ground) {
        offset = vec3(0.0f, mix(0.3f, 0.15f, duck_amount), 0.0f);
        scale = vec3(1.0f, mix(1.4f, 0.6f, duck_amount), 1.0f);
        size = _bumper_size;
    } else {
        offset = vec3(0.0f, mix(0.2f, 0.35f, flip_info.GetTuck()), 0.0f);
        scale = vec3(1.0f, mix(1.25f, 1.0f, flip_info.GetTuck()), 1.0f);
        size = _leg_sphere_size;
    }
"####.as_bytes(), r####"    LichShape(on_ground, duck_amount, flip_info.GetTuck(), _bumper_size, _leg_sphere_size, offset, scale, size);








"####.as_bytes()),
        (r####"        adjustment.y = min(0.0f, adjustment.y);
        bool old_adjust = true;
        bool ragdoll = false;
        bool death = false;

        if(sphere_col.NumContacts() > 0) {
            hit_anything = true;
        }

        for(int contact_index = 0; contact_index < sphere_col.NumContacts(); ++contact_index) {
            const CollisionPoint contact = sphere_col.GetContact(contact_index);
            int contact_type = int(contact.custom_normal.y);

            if(contact_type == 7) {  // hit ceiling
                old_adjust = false;
                this_mo.velocity.y = min(0.0, this_mo.velocity.y);
                jump_info.jetpack_fuel = 0.0;
            } else if(contact_type == 10 || contact_type == 11) {
                old_adjust = false;
                ragdoll = true;

                if(contact_type == 11) {
                    death = true;
                }
            } else if(contact_type >= 4 && contact_type < 7) {  // Hit wall
                vec3 temp_norm = contact.normal;
                temp_norm[1] *= 0.1;
                temp_norm = normalize(temp_norm);
                this_mo.velocity = this_mo.velocity + temp_norm * max(0.0, -dot(this_mo.velocity, temp_norm));
                old_adjust = false;
            } else if(contact.custom_normal.y >= 1 && contact_type < 4) {  // Hit floor
                old_adjust = false;
            }
        }

        if(old_adjust) {
            this_mo.velocity += adjustment / (ts.step());
        }
"####.as_bytes(), r####"        bool ragdoll, death;
        if(sphere_col.NumContacts() > 0) hit_anything = true;
        LichAirImpact(sphere_col, adjustment, ts.step(), this_mo.velocity, jump_info.jetpack_fuel, ragdoll, death);



































"####.as_bytes()),
        (r####"        bool wallrunnable = false;
        float closest_dist = -1.0f;

        for(int j = 0; j < sphere_col.NumContacts(); j++) {
            const CollisionPoint contact = sphere_col.GetContact(j);

            if(contact.normal.y < _ground_normal_y_threshold) {              // If collision with a surface that can't be walked on, check for wallrun
                float dist = distance_squared(contact.position, adjusted_pos);

                if(closest_dist == -1.0f || dist < closest_dist) {
                    closest_dist = dist;
                    closest_point = contact.position;
                    int contact_type = int(contact.custom_normal.y);

                    if(contact_type == 0 ||
                            contact_type == 4 ||
                            contact_type == 6 ||
                            contact_type == 9) {
                        wallrunnable = true;
                    } else {
                        wallrunnable = false;
                    }
                }
            }
        }

        if(HitGround()) {
            for(int j = 0; j < sphere_col.NumContacts(); j++) {
                if(landing) {
                    break;
                }

                const CollisionPoint contact = sphere_col.GetContact(j);

                if(contact.normal.y > _ground_normal_y_threshold ||
                        (this_mo.velocity.y < 0.0f && contact.normal.y > 0.2f) ||
                        (contact.custom_normal.y >= 1.0 && contact.custom_normal.y < 4.0))
                {                                                               // If collision with a surface that can be walked on, then land
                    if(air_time > 0.1f) {
                        landing = true;
                        landing_normal = contact.normal;
                    }
                }
            }
        }
"####.as_bytes(), r####"        bool wallrunnable = LichAirSupport(sphere_col, adjusted_pos, _ground_normal_y_threshold,
            this_mo.velocity.y, air_time, landing, landing_normal, closest_point);











































"####.as_bytes()),
        (r####"        if(closest_dist != -1.0f && wallrunnable) {
"####.as_bytes(), r####"        if(wallrunnable) {
"####.as_bytes()),
        (r####"    if(!on_ground) {
        this_mo.velocity += physics.gravity_vector * ts.step() * PvPFactor("gravity");
    }

    if(on_ground) {
        // Print("Friction " + friction + "\n");

        if(!feet_moving) {
            this_mo.velocity *= pow(0.95f, ts.frames());
        } else {
            const float e = 2.71828183f;

            if(max_speed == 0.0f) {
                max_speed = true_max_speed;
            }

            float exp = _walk_accel * time_step * -1 / max(.001f, max_speed);
            float current_movement_friction = pow(e, exp);
            this_mo.velocity *= pow(current_movement_friction, ts.frames());
        }
    }
"####.as_bytes(), r####"    if(!on_ground) {
        LichAcceleration(this_mo.velocity, physics.gravity_vector, ts.step(), PvPFactor("gravity"));
    } else {
        max_speed = LichFriction(this_mo.velocity, feet_moving, max_speed, true_max_speed, _walk_accel, time_step, ts.frames());
    }
















"####.as_bytes()),
    ] },
    Group { name: b"aschar.as", label: "combat", rules: &[
        (r####"        float taken = min(damage, wound.remaining);
        float applied = min(taken, available_health);
        wound.remaining -= taken;
        damage -= taken;
        available_health -= applied;
        if(knocked_out == _awake && applied > 0.0f) {
"####.as_bytes(), r####"        bool flush, exhausted;
        float applied = LichBleed(wound.remaining,wound.applied,damage,available_health,
                                  knocked_out == _awake,flush,exhausted);
        if(applied > 0.0f) {


"####.as_bytes()),
        (r####"        // Send a single hit for small wounds, including the final fraction.
        if(wound.remaining <= 0.00001f || wound.applied >= 0.1f || available_health <= 0.0f) FlushWoundXP(wound);
        if(wound.remaining <= 0.00001f) progression_wounds.removeAt(0);
"####.as_bytes(), r####"        if(flush) FlushWoundXP(wound);
        if(exhausted) progression_wounds.removeAt(0);

"####.as_bytes()),
        (r####"    // Ordinary knockdowns receive no protection. A ragdoll landing gains the
    // full reduction at the same descent speed that injures an upright fighter.
    float severity = min(1.0f, max(0.0f, 2.0f * downward_speed * fall_damage_mult / _shock_damage_threshold - 1.0f));
    return mix(1.0f, ProgressionFallDamageMultiplier(progression_fall_resistance) / LevelGrowth(), severity);
"####.as_bytes(), r####"    return LichLongFall(downward_speed,fall_damage_mult,_shock_damage_threshold,
                        ProgressionFallDamageMultiplier(progression_fall_resistance) / LevelGrowth());


"####.as_bytes()),
        (r####"        const float _impact_damage_mult = 0.005f;
        int old_knocked_out = knocked_out;
        float fall_scale = LongFallDamageScale(ragdoll_descent_speed);
        float damage = impulse * _impact_damage_mult * fall_damage_mult * fall_scale;

        if(fall_death) {
            damage *= 4.0f;
        }

        if(this_mo.controlled && !fall_death) {
            damage *= mix(0.2f, 1.0f, game_difficulty);
        }

        PossibleHeadBleed(damage);

        if(!this_mo.controlled || game_difficulty >= 0.5) {
            ko_shield = max(0, ko_shield - int((time - ragdoll_air_start) * 2.0 * fall_damage_mult * fall_scale));
        }
"####.as_bytes(), r####"        int old_knocked_out = knocked_out;
        int new_shield;
        float damage = LichImpactDamage(impulse,fall_damage_mult,LongFallDamageScale(ragdoll_descent_speed),
                       fall_death,this_mo.controlled,game_difficulty,ko_shield,time-ragdoll_air_start,new_shield);
        PossibleHeadBleed(damage);
        ko_shield = new_shield;












"####.as_bytes()),
        (r####"    permanent_health = mix(permanent_health, 1.0f, fraction);
    temp_health = mix(temp_health, 1.0f, fraction);
    blood_health = mix(blood_health, 1.0f, fraction);
    block_health = mix(block_health, 1.0f, fraction);
    blood_damage *= 1.0f - fraction;
    for (uint i = 0; i < progression_wounds.length(); ++i)
        progression_wounds[i].remaining *= 1.0f - fraction;
    blood_amount = mix(blood_amount, _max_blood_amount, fraction);
"####.as_bytes(), r####"    LichPartialHeal(permanent_health,temp_health,blood_health,block_health,blood_damage,
                    blood_amount,_max_blood_amount,fraction);
    for (uint i = 0; i < progression_wounds.length(); ++i)
        progression_wounds[i].remaining *= 1.0f - fraction;




"####.as_bytes()),
        (r####"    const float _block_recover_speed = 0.3f;
    const float _temp_health_recover_speed = 0.05f;
    block_health += _block_recover_speed * ts.step();
    block_health = min(temp_health, block_health);
    temp_health += _temp_health_recover_speed * ts.step();
    temp_health = min(permanent_health, temp_health);

    if(blood_damage > 0.0f) {
        float damage = min(time_step, blood_damage);
        blood_damage -= damage;
"####.as_bytes(), r####"    float damage = LichRecover(block_health,temp_health,permanent_health,blood_damage,ts.step(),time_step);
    if(damage > 0.0f) {








"####.as_bytes()),
        (r####"    const float _ragdoll_static_threshold = 0.4f;  // Velocity below which ragdoll is considered static

    if(length(this_mo.rigged_object().GetAvgVelocity()) < _ragdoll_static_threshold) {
        ragdoll_static_time += ts.step();
    } else {
        ragdoll_static_time = 0.0f;
    }

    if(!no_freeze) {
        const float damping_mult = 0.5f;
        float damping = min(1.0f, ragdoll_static_time * damping_mult);

        if(in_water && water_id != -1) {
            damping = mix(damping, 1.0, 0.99);
        }

        this_mo.rigged_object().SetRagdollDamping(damping);

        if(damping >= 1.0f) {
            frozen = true;
        }
    } else {
        this_mo.rigged_object().SetRagdollDamping(0.0f);
    }
"####.as_bytes(), r####"    float damping = LichResting(ragdoll_static_time,ts.step(),length(this_mo.rigged_object().GetAvgVelocity()),
                    no_freeze,in_water && water_id != -1);
    this_mo.rigged_object().SetRagdollDamping(damping);
    if(damping >= 1.0f) frozen=true;




















"####.as_bytes()),
        (r####"    float block_damage = attack_getter2.GetBlockDamage() * max(1.0, p_damage_multiplier) * max(1.0, blunt_mult);
    block_health -= block_damage;

    if(char.GetIntVar("species") == _dog && (species != _dog && species != _wolf)) {
        block_health -= block_damage * 0.5f;  // Extra block damage if much smaller than attacker
    }

    if(species == _rat && char.GetIntVar("species") != _rat) {
        block_health -= block_damage * 0.5f;  // Extra block damage if much smaller than attacker
    }

    if(state == _attack_state && blockable_weapon_attack && has_blocking_weapon) {
        block_health -= block_damage * 0.5f;  // Extra block damage if attacking when hit
    }

    if(species == _wolf && attack_getter2.GetSpecial() != "legcannon" && attacker_is_wolf == 0) {
        block_health = max(0.1f, block_health);
    } else {
        block_health = max(0.0f, block_health);
    }
"####.as_bytes(), r####"    float force_mult;
    float block_damage = LichGuardDamage(block_health,attack_getter2.GetBlockDamage(),p_damage_multiplier,
        blunt_mult,species,char.GetIntVar("species"),state == _attack_state && blockable_weapon_attack && has_blocking_weapon,
        attack_getter2.GetSpecial() == "legcannon",force_mult);
















"####.as_bytes()),
        (r####"    float defender_difficulty = 1.0;

    if(this_mo.controlled) {
        defender_difficulty = game_difficulty;
    }

    float angle_tolerance = mix(1.1f, 0.0f, defender_difficulty);

    // Check if passive block is possible
    bool can_passive_block = true;
    bool can_animate_passive_block = true;
    bool can_gameplay_passive_block = true;

    if(flip_info.IsFlipping() || !on_ground || block_health <= 0.0f || blood_health <= 0.0f || state == _ragdoll_state) {
        can_animate_passive_block = false;
    }

    if(species != _wolf || attacker_is_wolf == 1) {
        if((startled && !this_mo.controlled && species != _dog) ||
                (state == _attack_state && (!blockable_weapon_attack || (!has_blocking_weapon && !armor_at_hit)) && species != _dog && RangedRandomFloat(0.0, 0.99) < defender_difficulty) ||
                (dot(dir, this_mo.GetFacing()) > angle_tolerance && species != _dog) ||
                (sharp_damage > 0.0f && (!blockable_weapon_attack || (!has_blocking_weapon && !armor_at_hit)))) {
            can_gameplay_passive_block = false;
        }
    }

    if(g_is_throw_trainer && GetConfigValueBool("tutorials")) {
        can_gameplay_passive_block = true;
        block_health = 1.0;
    }

    if(this_mo.rigged_object().GetRelativeCharScale() < 0.8f) {
        can_gameplay_passive_block = false;
    }

    if(!can_animate_passive_block || !can_gameplay_passive_block) {
        can_passive_block = false;
    }
"####.as_bytes(), r####"    bool can_animate_passive_block;
    bool can_passive_block = LichGuard(block_health,blood_health,game_difficulty,dot(dir,this_mo.GetFacing()),
        sharp_damage,this_mo.rigged_object().GetRelativeCharScale(),species,char.GetIntVar("species"),
        flip_info.IsFlipping(),on_ground,state == _ragdoll_state,this_mo.controlled,startled,state == _attack_state,
        blockable_weapon_attack,has_blocking_weapon,armor_at_hit,g_is_throw_trainer && GetConfigValueBool("tutorials"),
        can_animate_passive_block);
































"####.as_bytes()),
        (r####"                if(species == _dog) {
                    sharp_damage *= 0.5;

                    if(attacking_weap_label != "big_sword") {
                        sharp_damage = min(0.5, sharp_damage);
                    }
                } else if((species == _cat && weapon_slots[primary_weapon_slot] != -1) || ReadCharacterID(attacker_id).GetIntVar("species") == _cat) {
                    sharp_damage *= 0.5;

                    if(attacking_weap_label != "big_sword") {
                        sharp_damage = min(0.5, sharp_damage);
                    }
                }
"####.as_bytes(), r####"                sharp_damage = LichSharp(sharp_damage,species,char.GetIntVar("species"),
                    weapon_slots[primary_weapon_slot] != -1,attacking_weap_label == "big_sword");











"####.as_bytes()),
        (r####"            float force_mult = 1.0f;

            if(char.GetIntVar("species") == _dog && (species != _dog && species != _wolf)) {
                force_mult = 2.0f;
            }

            if(species == _rat && char.GetIntVar("species") != _rat) {
                force_mult = 2.0f;
            }
"####.as_bytes(), r####"            








"####.as_bytes()),
        (r####"    const float _permananent_damage_mult = 0.4f;

    if(invincible == false) {
        how_much *= p_damage_multiplier * equipped_damage_factor / ProgressionDurabilityMultiplier(progression_health);
        if(!fall_death && zone_killed == 0) how_much /= max(.01f, PvPFactor("bone"));

        if(ko_shield > 0) {
            how_much = 0.0;
        }

        float effective_damage = min(max(0.0f, temp_health), max(0.0f, how_much));
        ScoreDamage(score_source,false,effective_damage,temp_health);
        temp_health -= how_much;
        permanent_health -= how_much * _permananent_damage_mult;
"####.as_bytes(), r####"    if(!invincible) {
        how_much = LichScaleInjury(how_much,p_damage_multiplier,equipped_damage_factor,
            ProgressionDurabilityMultiplier(progression_health),(!fall_death && zone_killed == 0) ? PvPFactor("bone") : 1.0f,ko_shield);
        float remaining = temp_health, permanent = permanent_health;
        float effective_damage = LichHit(remaining,permanent,how_much,false,this_mo.GetID());
        ScoreDamage(score_source,false,effective_damage,temp_health);
        temp_health = remaining;
        permanent_health = permanent;






"####.as_bytes()),
        (r####"    how_much *= p_damage_multiplier * equipped_damage_factor / ProgressionDurabilityMultiplier(progression_flesh_health);
    how_much /= max(.01f, PvPFactor("bleed"));

    if(invincible == false) {
        float effective_damage = min(max(0.0f, blood_health), max(0.0f, how_much));
        ScoreDamage(score_source,true,effective_damage,blood_health);
        blood_health -= how_much;
        if(knocked_out == _awake && effective_damage > 0.0f)
            ProgressionReportHit(this_mo.GetID(), score_source >= 0 ? score_source : attacked_by_id, effective_damage, false);

        if(permanent_health > blood_health) {
            permanent_health -= how_much * 0.5f;
        }
"####.as_bytes(), r####"    how_much = LichScaleInjury(how_much,p_damage_multiplier,equipped_damage_factor,
        ProgressionDurabilityMultiplier(progression_flesh_health),PvPFactor("bleed"),0);
    if(!invincible) {
        float remaining = blood_health, permanent = permanent_health;
        float effective_damage = LichHit(remaining,permanent,how_much,true,this_mo.GetID());
        ScoreDamage(score_source,true,effective_damage,blood_health);
        blood_health = remaining;
        if(knocked_out == _awake && effective_damage > 0.0f)
            ProgressionReportHit(this_mo.GetID(), score_source >= 0 ? score_source : attacked_by_id, effective_damage, false);
        permanent_health = permanent;



"####.as_bytes()),
        (r####"    // Scale the wound at impact. Later ticks keep the same damage and owner
    // even if the attacker leaves or the victim is struck by someone else.
    how_much *= p_damage_multiplier * equipped_damage_factor / ProgressionDurabilityMultiplier(progression_flesh_health);
    how_much /= max(.01f, PvPFactor("bleed"));
    blood_damage += how_much;
"####.as_bytes(), r####"    how_much = LichScaleInjury(how_much,p_damage_multiplier,equipped_damage_factor,
        ProgressionDurabilityMultiplier(progression_flesh_health),PvPFactor("bleed"),0);
    blood_damage += how_much;


"####.as_bytes()),
        (r####"            float shock = old_vel.y * -1.0f;
            float temp_shock_damage_threshold = _shock_damage_threshold / fall_damage_mult;

            if(fall_death) {
                temp_health = 0.0;
                shock *= 2.0f;
                shock = max(shock, temp_shock_damage_threshold + 0.1);
            }

            if(shock > temp_shock_damage_threshold || fall_death) {
                int old_ko_shield = ko_shield;
                ko_shield = 0;
                score_hit_kind = 5;
                TakeDamage((shock - temp_shock_damage_threshold) * _shock_damage_multiplier * fall_damage_mult * LongFallDamageScale(shock));
"####.as_bytes(), r####"            float shock_damage = LichLandingDamage(-old_vel.y,fall_death,fall_damage_mult,
                _shock_damage_threshold,_shock_damage_multiplier,ProgressionFallDamageMultiplier(progression_fall_resistance) / LevelGrowth());
            if(fall_death) temp_health=0.0f;
            if(shock_damage >= 0.0f || fall_death) {
                int old_ko_shield = ko_shield;
                ko_shield = 0;
                score_hit_kind = 5;
                TakeDamage(shock_damage);






"####.as_bytes()),
    ] },
    Group { name: b"combat_credit.as", label: "combat", rules: &[
        (r####"    for (uint i = 0; i < score_wounds.length() && healed > 0;) {
        if (score_wounds[i].flesh != flesh) {
            ++i;
            continue;
        }
        float restored = min(healed, score_wounds[i].amount);
        healed -= restored;
        score_wounds[i].amount -= restored;
        if (score_wounds[i].amount <= 0.000001f) score_wounds.removeAt(i);
        else ++i;
    }
"####.as_bytes(), r####"    if (!(healed > 0) || score_wounds.isEmpty()) return;
    array<LichCredit> rows(score_wounds.length());
    for (uint i = 0; i < rows.length(); ++i) {
        rows[i].amount = score_wounds[i].amount;
        rows[i].flesh = score_wounds[i].flesh;
    }
    array<uint> removed;
    LichRestoreLedger(rows,flesh,healed,removed);
    for (uint i = 0; i < rows.length(); ++i) score_wounds[i].amount = rows[i].amount;
    for (uint i = removed.length(); i > 0; --i) score_wounds.removeAt(removed[i-1]);

"####.as_bytes()),
        (r####"    uint count = score_wounds.length();
    if (count > 0) {
        ScoreWound@ last = score_wounds[count - 1];
        if (last.source == source && last.flesh == flesh && last.enemy == wound.enemy) {
            last.amount += amount;
            last.when = the_time;
            last.kind = wound.kind;
            return;
        }
    }
"####.as_bytes(), r####"    uint count = score_wounds.length();
    if (count > 0) {
        ScoreWound@ last = score_wounds[count-1];
        if (LichMergeHit(last.source,last.kind,last.amount,last.when,last.flesh,last.enemy,
                         wound.source,wound.kind,wound.amount,wound.when,wound.flesh,wound.enemy)) return;
    }




"####.as_bytes()),
        (r####"    int killer = -1, fallback = -1, kind = 0;
    bool found_fallback = false;
    array<int> assists;
    for (int i = int(score_wounds.length()) - 1; i >= 0; --i) {
        ScoreWound@ wound = score_wounds[i];
        if (wound.enemy && wound.source >= 0) {
            if (killer == -1 && the_time - wound.when <= 10) {
                killer = wound.source;
                kind = wound.kind;
            }
            else if (wound.source != killer && assists.find(wound.source) < 0) assists.insertLast(wound.source);
        } else if (!found_fallback) {
            fallback = wound.source;
            found_fallback = true;
        }
    }
    int credited = killer == -1 ? fallback : killer;
    if (score_hit_kind == 5 || (!score_wounds.isEmpty() && score_wounds[score_wounds.length()-1].kind == 5)) kind = 5;
"####.as_bytes(), r####"    array<int> assists;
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
    int credited = LichDefeat(rows,the_time,score_hit_kind,assists,kind);





"####.as_bytes()),
    ] },
    Group { name: b"enemycontrol.as", label: "tactics", rules: &[
        (r####"    bool dodging = false;
    bool force_dodging = false;

    if(state == _movement_state && attack_getter2.GetFleshUnblockable() != 0) {
        bool knife_attack = false;
        MovementObject@ char = ReadCharacterID(attacker_id);
        int enemy_primary_weapon_id = GetCharPrimaryWeapon(char);

        if(enemy_primary_weapon_id != -1 && ItemExists(enemy_primary_weapon_id)) {
            ItemObject@ weap = ReadItemID(enemy_primary_weapon_id);

            if(weap.GetLabel() == "knife") {
                knife_attack = true;
            }
        }

        if(knife_attack) {
            force_dodging = (rand() % 3 == 0);
        } else if((weapon_slots[primary_weapon_slot] == -1 || (rand() % 10 == 0)) && sub_goal == _provoke_attack) {
            force_dodging = true;
        }
    }

    if(force_dodging && RangedRandomFloat(0.0f, 1.0f) <= AIODifficulty()) {
        dodging = true;
    } else {
        dodging = active_dodge_time > time - 0.2f;
    }

    if(dodging && the_time < last_dodge_time + 0.5f) {
        dodging = false;
    }

    if(dodging) {
        last_dodge_time = the_time;
    }

    return dodging;
"####.as_bytes(), r####"    bool incoming = state == _movement_state && attack_getter2.GetFleshUnblockable() != 0;
    bool knife = false;
    if(incoming) {
        int item = GetCharPrimaryWeapon(ReadCharacterID(attacker_id));
        knife = item != -1 && ItemExists(item) && ReadItemID(item).GetLabel() == "knife";
    }
    return LichDodge(incoming,knife,weapon_slots[primary_weapon_slot] != -1,sub_goal == _provoke_attack,
                     game_difficulty,active_dodge_time,time,the_time,last_dodge_time);






























"####.as_bytes()),
        (r####"    bool going_to_block = false;

    if(g_is_throw_trainer && GetConfigValueBool("tutorials")) {
        going_to_block = true;
    } else if(species == _cat && num_hit_on_ground > 0) {
        going_to_block = true;
    } else {
        if(!active_blocking && num_hit_on_ground > 1) {
            going_to_block = (RangedRandomFloat(0, 1) > pow(0.5, num_hit_on_ground));  // More likely to block after consecutive ground hits
        } else {
            going_to_block = active_blocking;
        }
    }

    if(going_to_block && (flip_info.IsRolling() || state == _ground_state || state == _ragdoll_state)) {
        last_throw_attempt_time = max(last_throw_attempt_time, time - kThrowDelay + 1.0);  // Don't allow follow-up-throw to blocks that seem unfair
    }

    return going_to_block;
"####.as_bytes(), r####"    return LichBlock(g_is_throw_trainer && GetConfigValueBool("tutorials"),species == _cat,
                     num_hit_on_ground,active_blocking,flip_info.IsRolling() || state == _ground_state || state == _ragdoll_state,
                     last_throw_attempt_time,time,kThrowDelay);
















"####.as_bytes()),
        (r####"    AISubGoal target_goal = _defend;
    bool is_currently_agressive = false;

    if(aio_judge_exchange && on_ground && chase_target_id != -1 && MovementObjectExists(chase_target_id) &&
            AIOJudgingGround(ReadCharacterID(chase_target_id))) {
        target_goal = AIOHasExchange() && aio_exchange.hold ? _defend : _rush_and_attack;
    } else if(AIODifficulty() < 0.25 || species == _wolf) {
        target_goal = _rush_and_attack;
    } else {
        bool is_group_leader = group_leader == -1 && followers.size() > 0;
        is_currently_agressive = RangedRandomFloat(0.0f, 1.0f) < (p_aggression + (is_group_leader ? 0.125 : 0.0) + AIOAggressionBonus());
    }

    if(is_currently_agressive) {
        bool is_currently_patient = RangedRandomFloat(0.0f, 1.0f) > 0.5f;
        target_goal = is_currently_patient ? _wait_and_attack : _rush_and_attack;

        string weap_label;

        if(weapon_slots[primary_weapon_slot] != -1) {
            ItemObject @item_obj = ReadItemID(weapon_slots[primary_weapon_slot]);
            weap_label = item_obj.GetLabel();
        }

        if(weap_label == "staff" || weap_label == "spear") {
        } else {
            if(chase_target_id != -1 && ObjectExists(chase_target_id)) {
                MovementObject @char = ReadCharacterID(chase_target_id);

                // Don't defend if target is currently attacking someone else
                if(LichObservedState(char,char.GetIntVar("state")) != _attack_state || LichObservedTarget(char,char.GetIntVar("target_id")) == this_mo.GetID()) {
                    bool enemy_using_knife = false;
                    int enemy_primary_weapon_id = GetCharPrimaryWeapon(char);

                    if(enemy_primary_weapon_id != -1 && ItemExists(enemy_primary_weapon_id)) {
                        ItemObject@ weap = ReadItemID(enemy_primary_weapon_id);

                        if(weap.GetLabel() == "knife") {
                            enemy_using_knife = true;
                        }
                    }

                    // If the target is a player and they're aggressive, close in, but start defending...
                    if(char.GetFloatVar("threat_amount") > 0.5 && char.controlled && !char.GetBoolVar("feinting")) {
                        target_goal = _provoke_attack;
                    }

                    // ...Except, if they're armed and we aren't, try to push them into a dodge/throw
                    if(weapon_slots[primary_weapon_slot] == -1 && enemy_primary_weapon_id != -1 && (last_throw_attempt_time > time - kThrowDelay || last_dodge_time > time - kDodgeDelay)) {
                        target_goal = _rush_and_attack;
                    }

                    // ...Except, if they have a knife, screw it - just attack!
                    if(enemy_using_knife) {
                        target_goal = _rush_and_attack;
                    }
                }
            }
        }
    }

    if(chase_target_id != -1 && ObjectExists(chase_target_id)) {
        // If target is ragdolled, decide whether to ground punish
        MovementObject @target = ReadCharacterID(chase_target_id);

        if(target.GetIntVar("state") == _ragdoll_state) {
            target_on_ground_time = the_time;

            if(ground_punish_decision == -1) {
                if((RangedRandomFloat(0.0f, 1.0f) < AIOGroundPunishChance())) {
                    ground_punish_decision = 1;
                } else {
                    ground_punish_decision = 0;
                }
            }
        } else {
            if(the_time > target_on_ground_time + 0.8) {
                ground_punish_decision = -1;
            }
        }

        // If target is far away, rush in (but don't immediately attack)
        if(distance_squared(target.position, this_mo.position) > 16) {
            target_goal = _provoke_attack;
        }

        // If specifically choosing not to ground punish, and already rushing in, don't attack
        if(ground_punish_decision == 0 && target_goal == _rush_and_attack) {
            target_goal = _provoke_attack;
        }
    }

    // If currently ragdolled or reacting to a hit, just defend
    if(state == _ragdoll_state || state == _hit_reaction_state) {
        target_goal = _defend;
    }

    // If following a group leader, and already rushing in, don't attack
    // (Overhaul group tactics share attack turns instead, see AIOAdjustAttackSubGoal)
    if(!(aio_on && aio_group) && group_leader != -1 && (target_goal == _rush_and_attack || target_goal == _wait_and_attack)) {
        target_goal = _provoke_attack;
    }

    // If recently failed an attack, and already rushing in, don't attack
    if(dont_attack_before > time && (target_goal == _rush_and_attack || target_goal == _wait_and_attack)) {
        target_goal = _provoke_attack;
    }

    return AIOAdjustAttackSubGoal(target_goal);
"####.as_bytes(), r####"    bool has_target = chase_target_id != -1 && ObjectExists(chase_target_id);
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
        has_target,down,reach,distracted,threat,push,knife));





















































































"####.as_bytes()),
        (r####"    bool change = false;

    if(instant_range_change || rand() % (150 / ts.frames()) == 0) {
        change = true;
    }

    instant_range_change = false;

    return change;
"####.as_bytes(), r####"    return LichRangeChange(instant_range_change,ts.frames());








"####.as_bytes()),
        (r####"        switch(sub_goal) {
        case _wait_and_attack:
            if(CheckRangeChange(ts)) {
                target_attack_range = RangedRandomFloat(1.5f, 3.0f);
            }

            ai_attacking = true;
            break;
        case _rush_and_attack:
            if(CheckRangeChange(ts)) {
                string weap_label;

                if(weapon_slots[primary_weapon_slot] != -1) {
                    ItemObject @item_obj = ReadItemID(weapon_slots[primary_weapon_slot]);
                    weap_label = item_obj.GetLabel();
                }

                if(weap_label == "staff" || weap_label == "spear") {
                    target_attack_range = 2.0f;
                } else {
                    target_attack_range = 0.0f;
                }
            }

            ai_attacking = true;
            break;
        case _defend:
            if(AIOHasExchange() && aio_exchange.hold) {
                target_attack_range = aio_exchange.tip;
            } else if(CheckRangeChange(ts)) {
                if(!combat_allowed) {
                    target_attack_range = RangedRandomFloat(3.0f, 5.0f);
                } else {
                    target_attack_range = RangedRandomFloat(1.5f, 3.0f);
                }
            }

            ai_attacking = false;
            break;
        case _provoke_attack:
            if(CheckRangeChange(ts)) {
                target_attack_range = 0.0f;
            }

            ai_attacking = false;
            break;
        case _avoid_jump_kick:
            if(might_avoid_jump_kick) {
                float cureved_game_difficulty = mix(0.1, 1.0, 1.0f - (AIODifficulty() - 1.0f) * (AIODifficulty() - 1.0f));

                float temp_block_skill = p_block_skill * cureved_game_difficulty;
                float jump_kicks_seen = got_hit_by_leg_cannon_count + (aio_on ? aio_jk_lessons * 0.5f : 0.0f);
                will_avoid_jump_kick = RangedRandomFloat(0.0f, 1.0f) < (temp_block_skill + jump_kicks_seen * 0.25);

                float temp_aggression = p_aggression * cureved_game_difficulty;
                will_counter_jump_kick = !will_avoid_jump_kick && RangedRandomFloat(0.0f, 1.0f) < temp_aggression;

                might_avoid_jump_kick = false;
            }

            if(will_avoid_jump_kick) {
                if(!wants_to_roll) {
                    if(distance_squared(this_mo.position, target.position) < 8.0f) {
                        strafe_vel = strafe_vel > 0.0f ? 5.0f : -5.0f;
                        wants_to_roll = true;
                    }
                }

                if(CheckRangeChange(ts)) {
                    target_attack_range = RangedRandomFloat(3.0f, 4.0f);
                }
            }

            if(will_counter_jump_kick) {
                ai_attacking = true;
                target_attack_range = 0.0f;
            } else if(will_avoid_jump_kick) {
                ai_attacking = false;
            }

            break;
        case _knock_off_ledge:
            if(CheckRangeChange(ts)) {
                target_attack_range = 0.0f;
            }

            ai_attacking = true;

            break;
        case _surround_target:  // Overhaul: circling to a flank, see AIOSurroundMovement
        case _escape_surround:  // Overhaul: stepping out of a surround, see AIOEscapeMovement
            ai_attacking = false;
            break;
        }

        if(rand() % (150 / ts.frames()) == 0) {
            strafe_vel = RangedRandomFloat(-0.2f, 0.2f);
        }
"####.as_bytes(), r####"        bool reach = false;
        if(sub_goal == _rush_and_attack && weapon_slots[primary_weapon_slot] != -1) {
            string label = ReadItemID(weapon_slots[primary_weapon_slot]).GetLabel();
            reach = label == "staff" || label == "spear";
        }
        LichPosture(sub_goal,ts.frames(),got_hit_by_leg_cannon_count,game_difficulty,p_block_skill,p_aggression,
                    distance_squared(this_mo.position,target.position),reach,combat_allowed,target_attack_range,
                    strafe_vel,instant_range_change,ai_attacking,might_avoid_jump_kick,will_avoid_jump_kick,
                    will_counter_jump_kick,wants_to_roll);

























































































"####.as_bytes()),
        (r####"    if(species == _cat && chase_target_id != -1 &&
            (secondary_weapon_id != -1 || (primary_weapon_id != -1 && ReadItemID(primary_weapon_id).GetLabel() == "knife"))) {
        if(RangedRandomFloat(0.0f, 1.0f) > p_aggression * AIODifficulty() * 0.04) {
            return false;
        }

        MovementObject@ target_char = ReadCharacterID(chase_target_id); vec3 seen_pos = target_char.position, seen_vel = target_char.velocity, seen_look = target_char.GetFacing(); LichObservedPose(target_char, seen_pos, seen_vel, seen_look);
        bool target_in_air = !LichObservedGrounded(target_char,target_char.GetBoolVar("on_ground")) && LichObservedState(target_char,target_char.GetIntVar("state")) != _ragdoll_state;
        float distance_sq_to_target = distance_squared(this_mo.position, seen_pos);

        if(target_in_air && distance_sq_to_target > 2.5 * 2.5) {
            return true;
        }

        if(distance_sq_to_target > 12.5 * 12.5) {
            return true;
        }

        if(distance_sq_to_target > 5.5 * 5.5) {
            return dot(seen_look, this_mo.GetFacing()) >= 0.0 &&
                dot(seen_pos - this_mo.position, seen_vel) >= 0.0 &&
                dot(seen_vel, seen_vel) >= 30.0;
        }

        return false;
    }

    if(species == _dog && chase_target_id != -1 && distance(this_mo.position, ReadCharacterID(chase_target_id).position) > 10) {
        return true;
    } else {
        return false;
    }
"####.as_bytes(), r####"    if(chase_target_id == -1 || (species != _cat && species != _dog)) return false;
    bool eligible=secondary_weapon_id != -1 || (primary_weapon_id != -1 && ReadItemID(primary_weapon_id).GetLabel() == "knife");
    MovementObject@ target=ReadCharacterID(chase_target_id);
    return LichThrowItem(species == _cat,species == _dog,eligible,p_aggression,game_difficulty,
        !target.GetBoolVar("on_ground") && target.GetIntVar("state") != _ragdoll_state,
        distance_squared(this_mo.position,target.position),dot(target.GetFacing(),this_mo.GetFacing()),
        dot(target.position-this_mo.position,target.velocity),dot(target.velocity,target.velocity));

























"####.as_bytes()),
        (r####"    if(LobbyEscortHoldFire()) {
        return false;
    }

    if(species == _wolf && block_stunned > 0.5) {
        return false;
    }

    if(AIOWantsAirAttack()) {
        return true;
    }

    if(AIOTakeoffPending() || (aio_on && aio_air_judge && !on_ground)) {
        return false;  // (in the air: only the flying kicks above)
    }

    if(ai_attacking && !startled && combat_allowed) {
        return true;
    } else {
        return false;
    }
"####.as_bytes(), r####"    return LichAttack(LobbyEscortHoldFire(),species==_wolf,block_stunned,ai_attacking,startled,combat_allowed);




















"####.as_bytes()),
        (r####"    if(!CanRoll()) {
        roll_after_ragdoll_delay = max(ragdoll_time + 1.0, roll_after_ragdoll_delay);
    }

    if(AIOWantsRollUp()) {
        return true;
    }

    if(ragdoll_time > roll_after_ragdoll_delay && combat_allowed && !startled && goal == _attack) {
        return true;
    } else {
        return false;
    }
"####.as_bytes(), r####"    return LichGroundRoll(roll_after_ragdoll_delay,ragdoll_time,CanRoll(),combat_allowed,startled,goal==_attack);












"####.as_bytes()),
        (r####"    float recharge;

    if(bod == BLOCK) {
        recharge = active_block_recharge;
    } else if(bod == DODGE) {
        recharge = active_dodge_recharge_time - time + 0.2;
    }

    if(goal != _attack || startled || recharge > 0.0f ||
            chase_target_id == -1 || !hostile) {
        return false;
    }

"####.as_bytes(), r####"    if(!LichGuardReady(bod==BLOCK,active_block_recharge,active_dodge_recharge_time,time,
        goal==_attack,startled,chase_target_id!=-1,hostile)) return false;











"####.as_bytes()),
        (r####"    if(goal == _attack) {
        float knife_catch_probability = 0.7f;

        if(species == _wolf) {
            knife_catch_probability = 0.3f;
        }

        if(species == _cat) {
            knife_catch_probability = 1.0f;
        }

        // Much less likely to catch weapons if in a group
        if(followers.size() != 0 || group_leader != -1) {
            knife_catch_probability *= 0.4;
        }

        knife_catch_probability *= g_weapon_catch_skill * mix(0.5, 1.0, AIODifficulty());

        if(RangedRandomFloat(0.0f, 1.0f) > knife_catch_probability) {
            return false;
        } else {
            return true;
        }
    } else {
        return false;
    }
"####.as_bytes(), r####"    return goal==_attack && LichDeflect(species==_wolf,species==_cat,followers.size()!=0 || group_leader!=-1,
                                    g_weapon_catch_skill,game_difficulty);
























"####.as_bytes()),
        (r####"    bool should_block = ShouldDefend(BLOCK);

    if(should_block && !going_to_block) {
        MovementObject @char = ReadCharacterID(aio_defend_id);
        block_delay = char.rigged_object().anim_client().GetTimeUntilEvent("blockprepare");

        if(block_delay != -1.0f) {
            going_to_block = true;
        }

        float temp_block_skill = p_block_skill;
        float temp_block_skill_power = 0.5 * pow(4.0, char.GetFloatVar("attack_predictability"));
        // DebugText("temp_block_skill_power", "temp_block_skill_power: " + temp_block_skill_power, 2.0f);

        if(sub_goal == _provoke_attack) {
            temp_block_skill_power += 1.0;
        }

        temp_block_skill = 1.0 - pow((1.0 - temp_block_skill), temp_block_skill_power);

        if(group_leader != -1) {
            temp_block_skill *= 0.5;
        }

        // DebugText("temp_block_skill", "temp_block_skill: " + temp_block_skill, 2.0f);
        temp_block_skill *= mix(0.1, 1.0, AIODifficulty() * AIODifficulty());

        if(RangedRandomFloat(0.0f, 1.0f) > temp_block_skill) {
            block_delay += 0.4f;
        }
    }

    if(going_to_block) {
        block_delay -= ts.step();
        block_delay = min(1.0f, block_delay);

        if(block_delay <= 0.0f) {
            going_to_block = false;
            return true;
        }
    }

    return false;
"####.as_bytes(), r####"    bool prepare = ShouldDefend(BLOCK) && !going_to_block;
    float event_time = -1.0f, predictability = 0.0f;
    if (prepare) {
        MovementObject@ target = ReadCharacterID(chase_target_id);
        event_time = target.rigged_object().anim_client().GetTimeUntilEvent("blockprepare");
        predictability = target.GetFloatVar("attack_predictability");
    }
    return LichDefense(block_delay,ts.step(),event_time,p_block_skill,predictability,game_difficulty,
                       true,going_to_block,prepare,sub_goal == _provoke_attack,group_leader != -1);


































"####.as_bytes()),
        (r####"    bool should_block = ShouldDefend(DODGE);

    if(should_block && !going_to_dodge) {
        MovementObject @char = ReadCharacterID(aio_defend_id);
        dodge_delay = char.rigged_object().anim_client().GetTimeUntilEvent("blockprepare");

        if(dodge_delay != -1.0f) {
            going_to_dodge = true;
        }

        float temp_block_skill = p_block_skill;
        float temp_block_skill_power = 0.5 * pow(4.0, char.GetFloatVar("attack_predictability"));

        if(sub_goal == _provoke_attack) {
            temp_block_skill_power += 1.0;
        }

        temp_block_skill = 1.0 - pow((1.0 - temp_block_skill), temp_block_skill_power);

        if(aio_on) temp_block_skill *= aio_skill_scale;  // (its own skill: ai/skill.as)

        if(RangedRandomFloat(0.0f, 1.0f) > temp_block_skill) {
            dodge_delay += 0.4f;
        }
    }

    if(going_to_dodge) {
        dodge_delay -= ts.step();
        dodge_delay = min(1.0f, dodge_delay);

        if(dodge_delay <= 0.0f) {
            going_to_dodge = false;
            return true;
        }
    }

    return false;
"####.as_bytes(), r####"    bool prepare = ShouldDefend(DODGE) && !going_to_dodge;
    float event_time = -1.0f, predictability = 0.0f;
    if (prepare) {
        MovementObject@ target = ReadCharacterID(chase_target_id);
        event_time = target.rigged_object().anim_client().GetTimeUntilEvent("blockprepare");
        predictability = target.GetFloatVar("attack_predictability");
    }
    return LichDefense(dodge_delay,ts.step(),event_time,p_block_skill,predictability,game_difficulty,
                       false,going_to_dodge,prepare,sub_goal == _provoke_attack,group_leader != -1);




























"####.as_bytes()),
    ] },
    Group { name: b"ledgegrab.as", label: "ledge", rules: &[
        (r####"            end_pos = _pos + vec3(this_mo.velocity.x,                           // Target grip position leads character movement
                                  0.0f,
                                  this_mo.velocity.z)* 0.1f;
"####.as_bytes(), r####"            LichGripLead(_pos, this_mo.velocity, end_pos);


"####.as_bytes()),
        (r####"        time += speed * ts.step();                                 // Timer increments based on speed
        if(time >= end_time){
            if(id < 2 && distance(start_pos, end_pos)>0.1f){                    // Hands play grip sound at the end of their movements
                if(id==0){
                    this_mo.MaterialEvent("edge_crawl", this_mo.rigged_object().GetIKTargetPosition("leftarm"));
                } else {
                    this_mo.MaterialEvent("edge_crawl", this_mo.rigged_object().GetIKTargetPosition("rightarm"));
                }
            }
            start_pos = end_pos;
            time -= 1.0f;
        }
"####.as_bytes(), r####"        if(LichGripClock(time, speed, ts.step(), end_time)) {
            if(id < 2 && distance(start_pos,end_pos) > 0.1f) {
                if(id == 0) this_mo.MaterialEvent("edge_crawl",this_mo.rigged_object().GetIKTargetPosition("leftarm"));
                else this_mo.MaterialEvent("edge_crawl",this_mo.rigged_object().GetIKTargetPosition("rightarm"));
            }
            start_pos = end_pos;
        }





"####.as_bytes()),
        (r####"        if(time <= start_time){                                                 // Grip is fully weight-bearing when not moving
            return 1.0f;
        }
        if(time >= end_time){
            return 1.0f;
        }
        float progress = (time - start_time)/move_time;                         // Weight-bearing follows a sin valley while moving
        float weight = 1.0f - sin(progress * 3.14f);
        return weight * weight;
"####.as_bytes(), r####"        return LichGripWeight(time, start_time, end_time, move_time);








"####.as_bytes()),
        (r####"        if(time <= start_time){                                                 // If not moving, just return start or end pos
            return start_pos;
        }
        if(time >= end_time){
            return end_pos;
        }
        float progress = (time - start_time)/move_time;                         // If moving, position is straight line from start to end, plus 
        vec3 pos = mix(start_pos, end_pos, progress);                           // offset sin arc
        return pos;
"####.as_bytes(), r####"        vec3 result; LichGripSample(start_pos,end_pos,time,start_time,end_time,move_time,offset,false,result); return result;








"####.as_bytes()),
        (r####"        float progress = (time - start_time)/move_time;
        return offset * sin(progress * 3.14f) * distance(start_pos, end_pos);
"####.as_bytes(), r####"        vec3 result; LichGripSample(start_pos,end_pos,time,start_time,end_time,move_time,offset,true,result); return result;

"####.as_bytes()),
        (r####"        float speed = sqrt(this_mo.velocity.x * this_mo.velocity.x              // Gripper speed is proportional to sqrt of
                          +this_mo.velocity.z * this_mo.velocity.z)*3.0f;       // character's horizontal velocity
        speed = min(3.0f,max(1.0f,speed));
        
        hand_pos[0].SetSpeed(speed);                                            // Update gripper speed
        hand_pos[1].SetSpeed(speed);
        foot_pos[0].SetSpeed(speed);
        foot_pos[1].SetSpeed(speed);

        lag_vel = mix(this_mo.velocity, lag_vel, pow(0.95f,ts.frames()));        // Update lagged velocity clone
"####.as_bytes(), r####"        float speed = LichGripSpeed(this_mo.velocity, lag_vel, ts.frames());
        hand_pos[0].SetSpeed(speed);
        hand_pos[1].SetSpeed(speed);
        foot_pos[0].SetSpeed(speed);
        foot_pos[1].SetSpeed(speed);





"####.as_bytes()),
        (r####"        const float _dist_limit = 0.4f;
        const float _dist_limit_squared = _dist_limit*_dist_limit;

        vec3 transition_offset = pls.ledge_grab_origin - this_mo.position;          // Offset used for transitioning into ledge climb
        vec3[] offset(4);
        offset[0] = hand_pos[0].GetPos() - this_mo.position;                    // Get gripper offsets relative to leg_sphere origin
        offset[1] = hand_pos[1].GetPos() - this_mo.position;
        offset[2] = foot_pos[0].GetPos() - this_mo.position;
        offset[3] = foot_pos[1].GetPos() - this_mo.position;


        offset[2].y *= pls.leg_ik_mult;                                             // Flatten out foot positions if needed
        offset[3].y *= pls.leg_ik_mult;

        vec3[] old_offset(2);
        old_offset[0] = offset[0];
        old_offset[1] = offset[1];

        vec3 check_pos = this_mo.rigged_object().GetIKTargetPosition("leftarm")+offset[0]+ledge_dir*0.1f;    
        vec3 check_dir = normalize(vec3(0.0f,-1.0f,0.0f)+ledge_dir*0.5f);
        col.GetSweptSphereCollision(check_pos-check_dir*0.2f,
                                        check_pos+check_dir*0.4f,
                                        0.05f);
        if(sphere_col.NumContacts() != 0){
            last_grip_pos[0] = sphere_col.position + vec3(0.0f,-0.15f,0.0f);
            offset[0] += sphere_col.position - check_pos;
            offset[0].y -= 0.10f;
        } else {
            if(last_grip_pos[0] != vec3(0.0f)){
                offset[0] = last_grip_pos[0] - this_mo.rigged_object().GetIKTargetPosition("leftarm");   
            }
        }

        check_pos = this_mo.rigged_object().GetIKTargetPosition("rightarm")+offset[1]+ledge_dir*0.1f;    
        col.GetSweptSphereCollision(check_pos-check_dir*0.2f,
                                        check_pos+check_dir*0.4f,
                                        0.05f); 
        if(sphere_col.NumContacts() != 0){
            last_grip_pos[1] = sphere_col.position + vec3(0.0f,-0.15f,0.0f);
            offset[1] += sphere_col.position - check_pos;
            offset[1].y -= 0.10f;
        } else {
            if(last_grip_pos[1] != vec3(0.0f)){
                offset[1] = last_grip_pos[1] - this_mo.rigged_object().GetIKTargetPosition("rightarm");   
            }
        }

        vec3 ik_offset;

        ik_offset = offset[0] - old_offset[0];
        old_ik_offset[0] = mix(ik_offset, old_ik_offset[0], 0.8f);
        offset[0] = old_offset[0] + old_ik_offset[0];

        ik_offset = offset[1] - old_offset[1];
        old_ik_offset[1] = mix(ik_offset, old_ik_offset[1], 0.8f);
        offset[1] = old_offset[1] + old_ik_offset[1];

        vec3 new_ik_shift = (offset[0]-old_offset[0] + offset[1]-old_offset[1])*0.5f;
        ik_shift = mix(new_ik_shift, ik_shift, 0.9f);
        offset[2].y += ik_shift.y;
        offset[3].y += ik_shift.y;
        
        offset[0] += hand_pos[0].GetOffset();
        offset[1] += hand_pos[1].GetOffset();
        offset[0] += foot_pos[0].GetOffset();
        offset[1] += foot_pos[1].GetOffset();

        float[] weight(4);
        weight[0] = hand_pos[0].GetWeight();                                    // Get weight bearing for each gripper
        weight[1] = hand_pos[1].GetWeight();
        weight[2] = foot_pos[0].GetWeight();
        weight[3] = foot_pos[1].GetWeight();
        float total_weight = weight[0] + weight[1] + weight[2] + weight[3];     
        vec3 weight_offset = vec3(0.0f);
        weight_offset += this_mo.rigged_object().GetIKTargetPosition("leftarm") * (weight[0] / total_weight);   // Get weighted average of gripper offsets
        weight_offset += this_mo.rigged_object().GetIKTargetPosition("rightarm") * (weight[1] / total_weight);
        weight_offset += this_mo.rigged_object().GetIKTargetPosition("left_leg") * (weight[2] / total_weight);
        weight_offset += this_mo.rigged_object().GetIKTargetPosition("right_leg") * (weight[3] / total_weight);
        weight_offset -= this_mo.position;
        weight_offset -= dot(ledge_dir,weight_offset) * ledge_dir;              // Flatten weighted offset against ledge plane
        float move_amount = sqrt(this_mo.velocity.x * this_mo.velocity.x
                                +this_mo.velocity.z * this_mo.velocity.z) * 0.4f; // Get constant multiplier for weight_offset based on movement
        weight_offset *= max(0.0f,min(1.0f,move_amount-0.1f))*0.5f;
        weight_offset.y = 0.0f;
        weight_offset += (lag_vel - this_mo.velocity) * 0.1f;                   // Add acceleration lag to weight offset
        //weight_offset += this_mo.velocity * 0.05f;
        weight_offset.y += 0.3f * move_amount;
        weight_offset += ledge_dir * move_amount * 0.3f;
        weight_offset.y += ik_shift.y;
        weight_offset.x += ik_shift.x*0.5f;
        weight_offset.z += ik_shift.z*0.5f;
        weight_offset -= ledge_dir * 0.1f;

        weight_offset *= pls.ik_mult;     
        weight_offset.y += pls.height_offset * (1.0f-pls.ik_mult);
        
        for(int i=0; i<4; i++){
            offset[i] -= weight_offset;
            if(length_squared(offset[i]) > _dist_limit_squared){
                offset[i] = normalize(offset[i])*_dist_limit;
            }
            offset[i] += weight_offset;
        }

        for(int i=0; i<4; ++i){  
            offset[i] *= pls.ik_mult;
            offset[i].y += pls.height_offset * (1.0f-pls.ik_mult);
        }

        body = mix(transition_offset,weight_offset,pls.transition_progress);
        left_hand = mix(transition_offset,offset[0],pls.transition_progress);
        right_hand = mix(transition_offset,offset[1],pls.transition_progress);
        left_foot = mix(transition_offset,offset[2],pls.transition_progress);
        right_foot = mix(transition_offset,offset[3],pls.transition_progress);
"####.as_bytes(), r####"        vec3[] samples(12);
        samples[0] = this_mo.rigged_object().GetIKTargetPosition("leftarm");
        samples[1] = this_mo.rigged_object().GetIKTargetPosition("rightarm");
        samples[2] = this_mo.rigged_object().GetIKTargetPosition("left_leg");
        samples[3] = this_mo.rigged_object().GetIKTargetPosition("right_leg");
        float[] weights(4);
        for(int i=0; i<2; ++i) {
            samples[4+i] = hand_pos[i].GetPos();
            samples[6+i] = foot_pos[i].GetPos();
            samples[8+i] = hand_pos[i].GetOffset();
            samples[10+i] = foot_pos[i].GetOffset();
            weights[i] = hand_pos[i].GetWeight();
            weights[i+2] = foot_pos[i].GetWeight();
        }
        LichLedgeIK(col, samples, weights, this_mo.position, this_mo.velocity, ledge_dir, lag_vel,
            pls.ledge_grab_origin, pls.leg_ik_mult, pls.ik_mult, pls.height_offset, pls.transition_progress,
            last_grip_pos[0], last_grip_pos[1], old_ik_offset[0], old_ik_offset[1], ik_shift,
            body, left_hand, right_hand, left_foot, right_foot);
































































































"####.as_bytes()),
        (r####"    col.GetSlidingSphereCollision(pos, _leg_sphere_size*1.5f);    
    if(sphere_col.NumContacts() == 0){    
        ledge_dir_info.success = false;
        return ledge_dir_info;
    }
    float closest_dist = 0.0f;
    float dist;
    int closest_point = -1;
    float closest_horz_dist = 0.0f;
    int closest_horz_point = -1;
    int num_contacts = sphere_col.NumContacts();
    for(int i=0; i<num_contacts; ++i){
        dist = distance_squared(sphere_col.GetContact(i).position, pos);
        if(closest_point == -1 || dist < closest_dist){
            closest_dist = dist;
            closest_point = i;
        }
        if(closest_horz_point == -1 || dist < closest_horz_dist){
            if(normalize(sphere_col.GetContact(i).position - pos).y >= -0.7f){
                closest_horz_dist = dist;
                closest_horz_point = i;
            }
        }
    }
    if(normalize(sphere_col.GetContact(closest_point).position - pos).y < -0.7f){
        ledge_dir_info.downwards_surface = true;
    } else {
        ledge_dir_info.downwards_surface = false;
    }
    if(closest_horz_point == -1){
        ledge_dir_info.ledge_dir = sphere_col.GetContact(closest_point).position - pos;
    } else {
        ledge_dir_info.ledge_dir = sphere_col.GetContact(closest_horz_point).position - pos;
    }
    closest_contact = sphere_col.GetContact(closest_point).position;
    ledge_dir_info.ledge_dir = normalize(ledge_dir_info.ledge_dir);
    bool _debug_draw_sphere_check = false;
    if(_debug_draw_sphere_check){
        DebugDrawWireSphere(pos, _leg_sphere_size*1.5f, vec3(1.0f), _delete_on_update);
        DebugDrawLine(pos, pos+ledge_dir_info.ledge_dir, vec3(1.0f,0.0f,0.0f), _delete_on_update);
    }
    ledge_dir_info.success = true;
"####.as_bytes(), r####"    ledge_dir_info.success = LichLedgeProbe(col, pos, _leg_sphere_size, ledge_dir_info.ledge_dir,
                                            closest_contact, ledge_dir_info.downwards_surface);








































"####.as_bytes()),
        (r####"    float cyl_height = 1.0f;                                                    // Get ledge height by sweeping a cylinder downwards onto the ledge
    vec3 test_start = pos+vec3(0.0f,2.5f,0.0f)+ledge_dir * 0.5f;
    vec3 test_end = pos+vec3(0.0f,0.5f,0.0f)+ledge_dir * 0.5f;
    
    col.GetSweptCylinderCollision(test_start,
                                  test_end,
                                  _leg_sphere_size,
                                  1.0f);

    bool _debug_draw_sweep_test = false;
    if(_debug_draw_sweep_test){
        DebugDrawWireCylinder(test_start,
                              _leg_sphere_size,
                              1.0f,
                              vec3(1.0f,0.0f,0.0f),
                              _delete_on_update);
        DebugDrawWireCylinder(test_end,
                              _leg_sphere_size,
                              1.0f,
                              vec3(0.0f,1.0f,0.0f),
                              _delete_on_update);
        
        DebugDrawWireCylinder(sphere_col.position,
                              _leg_sphere_size,
                              1.0f,
                              vec3(0.0f,0.0f,1.0f),
                              _delete_on_update);
    }

    if(sphere_col.NumContacts() == 0){
        ledge_height_info.success = false;
        return ledge_height_info;                                               // Return if there is no ledge detected
    }


    ledge_height_info.edge_height = sphere_col.position.y - cyl_height * 0.5f;
    vec3 surface_pos = sphere_col.position;

    col.GetCylinderCollisionDoubleSided(surface_pos + vec3(0.0f,0.07f,0.0f),               // Make sure that top surface is clear, i.e. player could stand on it
                                _leg_sphere_size,
                                1.0f);


    bool _debug_draw_top_surface_clear = false;
    if(sphere_col.NumContacts() != 0){
        if(_debug_draw_top_surface_clear){
            DebugDrawWireCylinder(surface_pos + vec3(0.0f,0.07f,0.0f),
                                  _leg_sphere_size,
                                  1.0f,
                                  vec3(1.0f,0.0f,0.0f),
                                  _delete_on_update);
        }
        ledge_height_info.success = false;
        return ledge_height_info;                                               // Return if surface is obstructed
    }

    if(_debug_draw_top_surface_clear){
        DebugDrawWireCylinder(surface_pos + vec3(0.0f,0.07f,0.0f),
                              _leg_sphere_size,
                              1.0f,
                              vec3(0.0f,1.0f,0.0f),
                              _delete_on_update);
    }
    ledge_height_info.success = true;
"####.as_bytes(), r####"    ledge_height_info.success = LichLedgeHeight(col, pos, ledge_dir, _leg_sphere_size, ledge_height_info.edge_height);































































"####.as_bytes()),
        (r####"    vec3 test_end = pos+ledge_dir;                                              // Use a swept cylinder to detect the distance
    test_end.y = ledge_height;                                                  // of the ledge from the player sphere origin
    vec3 test_start = test_end+ledge_dir*-1.0f;
    col.GetSweptCylinderCollision(test_start,
                                  test_end,
                                  _leg_sphere_size,
                                  1.0f);
    
    bool _debug_draw_depth_test = false;
    if(_debug_draw_depth_test){
        DebugDrawWireCylinder(sphere_col.position,
                              _leg_sphere_size,
                              1.0f,
                              vec3(0.0f,0.0f,1.0f),
                              _delete_on_update);
    }

    if(sphere_col.NumContacts() == 0){
        ledge_grab_info.success = false;
        return ledge_grab_info;                                                 // Return if swept cylinder detects no ledge
    }

    bool grabbable = false;
    int obj_id = -1;
    int tri_id;
    for(int i=0, len=sphere_col.NumContacts(); i<len; ++i){
        CollisionPoint contact = sphere_col.GetContact(i);
        int val = int(contact.custom_normal.y);
        if(val == 0 || val == 6){
            grabbable = true;
            obj_id = contact.id;
            tri_id = contact.tri;
        }
    }

    if(!grabbable){
        ledge_grab_info.success = false;
        return ledge_grab_info;           
    }

    const bool kUseLedgeLines = false;
    if(kUseLedgeLines){
        ledge_obj = -1;
        if(obj_id != -1 && ObjectExists(obj_id) && ReadObjectFromID(obj_id).GetType() == _env_object){
            EnvObject@ eo = ReadEnvObjectID(obj_id);
            Object@ obj = ReadObjectFromID(obj_id);
            int num_ledge_lines = eo.GetNumLedgeLines();
            DebugText("num_ledge_lines", "num_ledge_lines: "+num_ledge_lines, 0.1);
            float closest_dist = 0.0;
            int closest = -1;
            vec3 closest_point;
            float closest_progress = 0.0;
            for(int i=1; i<num_ledge_lines; i+=2){
                vec3 a = obj.GetTransform()*eo.GetCollisionVertex(eo.GetLedgeLine(i-1)/3);
                vec3 b = obj.GetTransform()*eo.GetCollisionVertex(eo.GetLedgeLine(i)/3);
                DebugDrawLine(a+vec3(0,1,0)*0.1,
                              b+vec3(0,1,0)*0.1, 
                              vec4(1.0), vec4(1.0), _delete_on_draw);
                vec3 point = ClosestPointOnSegment(this_mo.position, a, b);
                float dist = distance_squared(point, this_mo.position);
                if(closest == -1 || dist < closest_dist){
                    closest_dist = dist;
                    closest_point = point;
                    closest_progress = distance(a,point) / distance(a,b);
                    closest = i-1;
                }
            }
            if(closest != -1){
                ledge_obj = obj_id;
                ledge_segment = closest;
                ledge_progress = min(1.0, max(0.0, closest_progress));
                if(closest_dist > 1.5 * 1.5){
                    ledge_grab_info.success = false;
                    return ledge_grab_info;                          
                }
            }
        }
    }

    float char_height = pos.y;                                                  // Start checking if the ledge is within vertical
    const float _base_grab_height = 1.0f;                                       // reach of the player. Vertical reach is extended
    float grab_height = _base_grab_height;                                      // to allow one-armed scramble grabs if velocity is
    if(vert_vel < 1.5f){                                                        // below a threshold.
        if(vert_vel > 0.0f){
            grab_height += 1.5f;
        } else {
            grab_height += 0.5f;
        }
    }

    if(char_height > ledge_height - grab_height){                               // If ledge is within reach, grab it
        ledge_grab_info.can_grab = true;
        if(char_height < ledge_height - _base_grab_height){                     
            ledge_grab_info.scramble_grab = true;
        } else {
            ledge_grab_info.scramble_grab = false;
        }
    } else {
        ledge_grab_info.can_grab = false;        
    }
    ledge_grab_info.success = true;
"####.as_bytes(), r####"    int reach = LichLedgeDepth(col, pos, ledge_dir, _leg_sphere_size, ledge_height, vert_vel);
    ledge_grab_info.success = reach > 0;
    ledge_grab_info.can_grab = reach >= 2;
    ledge_grab_info.scramble_grab = reach == 3;

































































































"####.as_bytes()),
        (r####"            float target_height = ledge_height - _height_under_ledge;
            this_mo.velocity.y += (target_height - this_mo.position.y) * 0.8f * ts.frames();      // Move height towards ledge height
            this_mo.velocity.y *= pow(0.92f, ts.frames());
            
            this_mo.position.y = min(this_mo.position.y, target_height + 0.5f);
            this_mo.position.y = max(this_mo.position.y, target_height - 0.1f);
            
            if(!playing_animation){
                pls.leg_ik_mult = min(1.0f, pls.leg_ik_mult + ts.step() * 5.0f);
            }

            vec3 target_velocity = GetTargetVelocity();
            float ledge_dir_dot = dot(target_velocity, ledge_dir);
            vec3 horz_vel = target_velocity - (ledge_dir * ledge_dir_dot);
            vec3 real_velocity = horz_vel;
            if(ledge_dir_dot > 0.0f){                                               // Climb up if moving towards ledge
                real_velocity.y += ledge_dir_dot * time_step * _ledge_move_speed * 70.0f;
            }    

            if(playing_animation){
                real_velocity.y = 0.0f;
            }

            this_mo.velocity += real_velocity * ts.step() * _ledge_move_speed; // Apply target velocity
            this_mo.velocity.x *= pow(_ledge_move_damping, ts.frames());             // Damp horizontal movement
            this_mo.velocity.z *= pow(_ledge_move_damping, ts.frames());
"####.as_bytes(), r####"            float target_height = LichLedgeSpring(this_mo.position, this_mo.velocity, pls.leg_ik_mult, ledge_dir,
            ledge_height, _height_under_ledge, false, playing_animation, ts.step(), ts.frames());
        vec3 target_velocity = GetTargetVelocity();
        
        LichLedgeSteer(this_mo.velocity, target_velocity, ledge_dir, time_step, ts.step(),
                       _ledge_move_speed, _ledge_move_damping, ts.frames(), playing_animation);




















"####.as_bytes()),
        (r####"            float val = dot(ledge_dir, disp_ledge_dir)*0.5f+0.5f;
            float inertia = mix(0.95f,0.8f,pow(val,4.0));
            disp_ledge_dir= InterpDirections(ledge_dir,
                             disp_ledge_dir,
                             pow(inertia,ts.frames()));
            this_mo.SetRotationFromFacing(disp_ledge_dir); 
            if((this_mo.velocity.y >= 0.0f && this_mo.position.y > target_height + 0.4f) || !this_mo.controlled){ // Climb up ledge if above threshold
                this_mo.SetRotationFromFacing(ledge_dir); 
                if(this_mo.velocity.y >= 3.0f + ts.frames() * 0.25f){
"####.as_bytes(), r####"            disp_ledge_dir = InterpDirections(ledge_dir, disp_ledge_dir, LichLedgeInertia(ledge_dir, disp_ledge_dir, ts.frames()));
        this_mo.SetRotationFromFacing(disp_ledge_dir);
        int finish_mode = LichLedgeFinish(this_mo.position.y, this_mo.velocity.y, target_height, this_mo.controlled, ts.frames());
        if(finish_mode != 0) {
            this_mo.SetRotationFromFacing(ledge_dir);
            if(finish_mode == 2) {



"####.as_bytes()),
        (r####"        this_mo.velocity += ledge_dir * 0.1f * ts.frames();                      // Pull towards wall

        float target_height = ledge_height - _height_under_ledge;
        this_mo.velocity.y += (target_height - this_mo.position.y) * 0.8f * ts.frames();      // Move height towards ledge height
        this_mo.velocity.y *= pow(0.92f, ts.frames());
        
        this_mo.position.y = min(this_mo.position.y, target_height + 0.5f);
        this_mo.position.y = max(this_mo.position.y, target_height - 0.1f);
        
        if(!playing_animation){
            pls.leg_ik_mult = min(1.0f, pls.leg_ik_mult + ts.step() * 5.0f);
        }

        vec3 target_velocity = GetTargetVelocity();
        if(WantsToJump()){
            target_velocity = ledge_dir;
        }
        float ledge_dir_dot = dot(target_velocity, ledge_dir);
        vec3 horz_vel = target_velocity - (ledge_dir * ledge_dir_dot);
        vec3 real_velocity = horz_vel;
        if(ledge_dir_dot > 0.0f){                                               // Climb up if moving towards ledge
            real_velocity.y += ledge_dir_dot * time_step * _ledge_move_speed * 70.0f;
        }    

        if(playing_animation){
            real_velocity.y = 0.0f;
        }

        this_mo.velocity += real_velocity * ts.step() * _ledge_move_speed; // Apply target velocity
        this_mo.velocity.x *= pow(_ledge_move_damping, ts.frames());             // Damp horizontal movement
        this_mo.velocity.z *= pow(_ledge_move_damping, ts.frames());
"####.as_bytes(), r####"        float target_height = LichLedgeSpring(this_mo.position, this_mo.velocity, pls.leg_ik_mult, ledge_dir,
            ledge_height, _height_under_ledge, true, playing_animation, ts.step(), ts.frames());
        vec3 target_velocity = GetTargetVelocity();
        if(WantsToJump()) target_velocity = ledge_dir;
        LichLedgeSteer(this_mo.velocity, target_velocity, ledge_dir, time_step, ts.step(),
                       _ledge_move_speed, _ledge_move_damping, ts.frames(), playing_animation);

























"####.as_bytes()),
        (r####"        float val = dot(ledge_dir, disp_ledge_dir)*0.5f+0.5f;
        float inertia = mix(0.95f,0.8f,pow(val,4.0));
        disp_ledge_dir= InterpDirections(ledge_dir,
                         disp_ledge_dir,
                         pow(inertia,ts.frames()));
        this_mo.SetRotationFromFacing(disp_ledge_dir); 
        if((this_mo.velocity.y >= 0.0f && this_mo.position.y > target_height + 0.4f) || !this_mo.controlled){ // Climb up ledge if above threshold
            this_mo.SetRotationFromFacing(ledge_dir); 
            if(this_mo.velocity.y >= 3.0f + ts.frames() * 0.25f){
"####.as_bytes(), r####"        disp_ledge_dir = InterpDirections(ledge_dir, disp_ledge_dir, LichLedgeInertia(ledge_dir, disp_ledge_dir, ts.frames()));
        this_mo.SetRotationFromFacing(disp_ledge_dir);
        int finish_mode = LichLedgeFinish(this_mo.position.y, this_mo.velocity.y, target_height, this_mo.controlled, ts.frames());
        if(finish_mode != 0) {
            this_mo.SetRotationFromFacing(ledge_dir);
            if(finish_mode == 2) {



"####.as_bytes()),
    ] },
    Group { name: b"playercontrol.as", label: "player", rules: &[
        (r####"    if(GetInputDown(this_mo.controller_id, "grab")) {
        grab_key_time += ts.step();
    } else {
        grab_key_time = 0.0f;
    }

    if(ledge_info.on_ledge && !GetInputDown(this_mo.controller_id, "crouch")) {
        crouch_pressable_on_ledge = true;
    } else if(!ledge_info.on_ledge) {
        crouch_pressable_on_ledge = false;
        crouch_pressed_on_ledge = false;
    }

    if(GetInputDown(this_mo.controller_id, "crouch") && crouch_pressable_on_ledge) {
        crouch_pressed_on_ledge = true;
    }
"####.as_bytes(), r####"    LichHold(GetInputDown(this_mo.controller_id,"grab"),ts.step(),ledge_info.on_ledge,
        GetInputDown(this_mo.controller_id,"crouch"),grab_key_time,crouch_pressable_on_ledge,crouch_pressed_on_ledge);














"####.as_bytes()),
        (r####"    if(!GetInputDown(this_mo.controller_id, "drop")) {
        drop_key_state = _dks_nothing;
    } else if (drop_key_state == _dks_nothing) {
        if((weapon_slots[primary_weapon_slot] == -1 || (weapon_slots[secondary_weapon_slot] == -1 && duck_amount < 0.5f)) &&
                GetNearestPickupableWeapon(this_mo.position, _pick_up_range) != -1) {
            drop_key_state = _dks_pick_up;
        } else {
            if(GetInputDown(this_mo.controller_id, "crouch") &&
                    duck_amount > 0.5f &&
                    on_ground &&
                    !flip_info.IsFlipping() &&
                    GetThrowTarget() == -1 &&
                    target_rotation2 < -60.0f) {
                drop_key_state = _dks_drop;
            } else if(GetInputDown(this_mo.controller_id, "grab") && tethered != _TETHERED_REARCHOKE ) {
                drop_key_state = _dks_drop;
            } else {
                drop_key_state = _dks_throw;
            }
        }
    }
"####.as_bytes(), r####"    if(!GetInputDown(this_mo.controller_id,"drop")) {
        drop_key_state=_dks_nothing;
    } else if(drop_key_state==_dks_nothing) {
        bool pick=LichPickupPossible(weapon_slots[primary_weapon_slot],weapon_slots[secondary_weapon_slot],duck_amount)
            && GetNearestPickupableWeapon(this_mo.position,_pick_up_range)!=-1;
        bool low=!pick && GetInputDown(this_mo.controller_id,"crouch") && duck_amount>0.5f && on_ground && !flip_info.IsFlipping();
        bool no_target=low && GetThrowTarget()==-1;
        drop_key_state=DropKeyState(LichDrop(pick,low,no_target,target_rotation2,GetInputDown(this_mo.controller_id,"grab"),
            tethered==_TETHERED_REARCHOKE));
    }











"####.as_bytes()),
        (r####"    if(!GetInputDown(this_mo.controller_id, "item") || label == "spear" || label == "big_sword" || label == "staff") {
        item_key_state = _iks_nothing;
    } else if (item_key_state == _iks_nothing) {
        if(primary_weapon_id == -1 || (weapon_slots[_sheathed_left] != -1 && weapon_slots[_sheathed_right] != -1)) {
            item_key_state = _iks_unsheathe;
        } else {  // if(held_weapon != -1 && sheathed_weapon == -1) {
            item_key_state = _iks_sheathe;
        }
    }
"####.as_bytes(), r####"    item_key_state=ItemKeyState(LichItem(int(item_key_state),GetInputDown(this_mo.controller_id,"item"),
        label=="spear" || label=="big_sword" || label=="staff",primary_weapon_id,
        weapon_slots[_sheathed_left],weapon_slots[_sheathed_right]));






"####.as_bytes()),
        (r####"    if(GetConfigValueBool("auto_ledge_grab")) {
        return !crouch_pressed_on_ledge;
    } else {
        return GetInputDown(this_mo.controller_id, "grab");
    }
"####.as_bytes(), r####"    return LichPlayerLedge(GetConfigValueBool("auto_ledge_grab"),crouch_pressed_on_ledge,
        GetInputDown(this_mo.controller_id,"grab"));



"####.as_bytes()),
        (r####"    if(!this_mo.controlled) {
        return false;
    }

    if(species == _wolf) {
        return false;
    }

    return drop_key_state == _dks_pick_up;
"####.as_bytes(), r####"    return LichItemAction(this_mo.controlled,species==_wolf,int(drop_key_state),int(_dks_pick_up));








"####.as_bytes()),
        (r####"    if(!this_mo.controlled) {
        return false;
    }

    if(species == _wolf) {
        return true;
    }

    return drop_key_state == _dks_drop;
"####.as_bytes(), r####"    return LichItemAction(this_mo.controlled,species==_wolf,int(drop_key_state),int(_dks_drop));








"####.as_bytes()),
        (r####"    if(!this_mo.controlled) {
        return false;
    }

    return drop_key_state == _dks_throw;
"####.as_bytes(), r####"    return LichItemAction(this_mo.controlled,species==_wolf,int(drop_key_state),int(_dks_throw));




"####.as_bytes()),
        (r####"    src = -1;

    if(weapon_slots[_sheathed_left] != -1 && weapon_slots[_sheathed_right] != -1) {
        // If we have two weapons, draw better one
        string label1 = ReadItemID(weapon_slots[_sheathed_left]).GetLabel();
        string label2 = ReadItemID(weapon_slots[_sheathed_right]).GetLabel();

        if((label1 == "sword" || label1 == "rapier") && label2 == "knife") {
            src = _sheathed_left;
        } else {
            src = _sheathed_right;
        }
    } else if(weapon_slots[_sheathed_right] != -1) {
        src = _sheathed_right;
    } else if(weapon_slots[_sheathed_left] != -1) {
        src = _sheathed_left;
    }

    return true;
"####.as_bytes(), r####"    int left_id=weapon_slots[_sheathed_left], right_id=weapon_slots[_sheathed_right];
    bool prefer_left=false;
    if(left_id!=-1 && right_id!=-1) {
        string left_label=ReadItemID(left_id).GetLabel();
        string right_label=ReadItemID(right_id).GetLabel();
        prefer_left=(left_label=="sword" || left_label=="rapier") && right_label=="knife";
    }
    src=LichDraw(left_id!=-1,right_id!=-1,prefer_left,_sheathed_left,_sheathed_right);
    return true;










"####.as_bytes()),
        (r####"    vec3 right;

    {
        right = camera.GetFlatFacing();
        float side = right.x;
        right.x = -right .z;
        right.z = side;
    }

    target_velocity -= GetMoveYAxis(this_mo.controller_id) * camera.GetFlatFacing();
    target_velocity += GetMoveXAxis(this_mo.controller_id) * right;

    if(GetInputDown(this_mo.controller_id, "walk")) {
        if(length_squared(target_velocity)>kWalkSpeed * kWalkSpeed) {
            target_velocity = normalize(target_velocity) * kWalkSpeed;
        }
    } else {
        if(length_squared(target_velocity)>1) {
            target_velocity = normalize(target_velocity);
        }
    }

    if(trying_to_get_weapon > 0) {
        target_velocity = get_weapon_dir;
    }

    return target_velocity;
"####.as_bytes(), r####"    LichTarget(camera.GetFlatFacing(),GetMoveYAxis(this_mo.controller_id),GetMoveXAxis(this_mo.controller_id),
        GetInputDown(this_mo.controller_id,"walk"),kWalkSpeed,trying_to_get_weapon>0,get_weapon_dir,target_velocity);
    return target_velocity;
























"####.as_bytes()),
        (r####"    attack_str = "";

    if(on_ground) {
        if(!WantsToCrouch()) {
            if(front) {
                attack_str = "stationary";
            } else {
                attack_str = "moving";
            }
        } else {
            attack_str = "low";
        }
    } else {
        attack_str = "air";
    }
"####.as_bytes(), r####"    int kind=LichAttackKind(on_ground,on_ground && WantsToCrouch(),front);
    attack_str=kind==0 ? "stationary" : kind==1 ? "moving" : kind==2 ? "low" : "air";













"####.as_bytes()),
    ] },
    Group { name: b"aschar.as", label: "defense", rules: &[
        (r####"    float _tilt_inertia = on_ground ? 0.9f : 0.95f;
    tilt = tilt * pow(_tilt_inertia, ts.frames()) +
        target_tilt * (1.0f - pow(_tilt_inertia, ts.frames()));
"####.as_bytes(), r####"    LichTilt(on_ground,ts.frames(),tilt,target_tilt);


"####.as_bytes()),
        (r####"    if(active_block_time > time - 0.3f) {
        block_flinch_spring.stiffness = 300.0f;
        block_flinch_spring.target_value = 1.0f;
        block_flinch_spring.damping = 0.8f;
    } else {
        block_flinch_spring.stiffness = 150.0f;
        block_flinch_spring.damping = 0.86f;
        block_flinch_spring.target_value = 0.0f;
    }

    float move_speed = length(this_mo.velocity);
    block_flinch_spring.target_value = max(block_flinch_spring.target_value, in_plant * min(1.0, move_speed));
"####.as_bytes(), r####"    LichFlinch(time,active_block_time,in_plant,length(this_mo.velocity),
        block_flinch_spring.stiffness,block_flinch_spring.target_value,block_flinch_spring.damping);










"####.as_bytes()),
        (r####"    if(knocked_out != _awake || knife_layer_id != -1) {
        return false;
    }

    if(state == _movement_state ||
            state == _ragdoll_state ||
            state == _ground_state ||
            (state == _hit_reaction_state && !hit_reaction_thrown) ||
            (state == _attack_state && block_stunned > 0.0f)) {
        if(!on_ground || flip_info.IsFlipping()) {
            return false;
        } else {
            return true;
        }
    } else {
        return false;
    }
"####.as_bytes(), r####"    return LichCanBlock(knocked_out==_awake,knife_layer_id,state,hit_reaction_thrown,block_stunned,
        on_ground,flip_info.IsFlipping());















"####.as_bytes()),
        (r####"    bool can_block = CanBlock();

    if(WantsToStartActiveBlock(ts) && can_block) {
        if(active_block_recharge <= 0.0f) {
            active_block_time = time;
            active_blocking = true;
            active_block_duration = HowLongDoesActiveBlockLast();
        }

        active_block_recharge = 0.2f;
    }

    if(active_blocking) {
        active_block_duration -= ts.step();

        if(active_block_duration <= 0.0f) {
            active_blocking = false;
        }
    } else {
        if(active_block_recharge > 0.0f) {
            active_block_recharge -= ts.step();
        }
    }
"####.as_bytes(), r####"    bool can_block=CanBlock();
    bool wants=WantsToStartActiveBlock(ts);
    float duration=0.0f;
    if(wants && can_block && active_block_recharge<=0.0f) duration=HowLongDoesActiveBlockLast();
    LichBlockTick(can_block,wants,time,ts.step(),duration,active_blocking,active_block_time,
        active_block_duration,active_block_recharge);

















"####.as_bytes()),
        (r####"    bool can_dodge = true;

    if(state != _movement_state || !on_ground || flip_info.IsFlipping() || tethered != _TETHERED_FREE) {
        can_dodge = false;
    }

    bool wants_dodge = WantsToDodge(ts);

    if(wants_dodge && can_dodge && active_dodge_recharge_time <= time - 0.2f) {
        active_dodge_time = time;
        dodge_dir = GetDodgeDirection();
    }

    // (asked twice, an enemy's delay to the dodge ran out twice as fast: once for the Insane AI)
    if(aio_bind_active ? wants_dodge : WantsToDodge(ts)) {
        active_dodge_recharge_time = time;
    }
"####.as_bytes(), r####"    bool moving=state==_movement_state;
    bool grounded=on_ground, flipping=flip_info.IsFlipping(), free_to_move=tethered==_TETHERED_FREE;
    bool wants=WantsToDodge(ts);
    if(LichDodgeTick(moving,grounded,flipping,free_to_move,wants,active_dodge_recharge_time,time)) {
        active_dodge_time=time;
        dodge_dir=GetDodgeDirection();
    }
    if(aio_bind_active ? wants : WantsToDodge(ts)) active_dodge_recharge_time=time;









"####.as_bytes()),
        (r####"    vec3 right;
    right.x = -dir.z;
    right.z = dir.x;
    vec3 impact_dir_adjusted = impact_dir.x * right +
                               impact_dir.z * dir;
    impact_dir_adjusted.y = 0.0f;
    return impact_dir_adjusted;
"####.as_bytes(), r####"    vec3 adjusted; LichOrientHit(impact_dir,dir,adjusted); return adjusted;






"####.as_bytes()),
    ] },
    Group { name: b"situationawareness.as", label: "awareness", rules: &[
        (r####"            known_chars[i].interest = 1.0f / max(0.01f, distance(this_mo.position, char_pos));  // (two characters on one spot)
            known_chars[i].interest = max(0.0f,min(1.0f,known_chars[i].interest));
"####.as_bytes(), r####"            known_chars[i].interest = LichInterest(this_mo.position,char_pos);

"####.as_bytes()),
        (r####"        float pick_val = RangedRandomFloat(0.0f,1.0f);
        {
            float total_interest = 0.0;
            for(uint i=0; i<look_targets.size(); ++i){
                total_interest += look_targets[i].interest;
            }
            total_interest = max(total_interest, 1.0f);
            pick_val *= total_interest;
        }

        lt.type = _none;
        for(uint i=0; i<look_targets.size(); ++i){
            if(pick_val < look_targets[i].interest){
                lt = look_targets[i];
                //Print("Picked char: "+ look_targets[i].interest+"\n");
                return;
            } else {
                //Print("Picked none\n");
                pick_val -= look_targets[i].interest;
            }
        }
        return;
"####.as_bytes(), r####"        array<float> weights(look_targets.length());
        for(uint i=0; i<look_targets.length(); ++i) weights[i]=look_targets[i].interest;
        int chosen=LichPickLook(weights,RangedRandomFloat(0.0f,1.0f));
        lt.type=_none;
        if(chosen!=-1) lt=look_targets[chosen];

















"####.as_bytes()),
        (r####"        const float _target_look_threshold = this_mo.controlled?7.0f:30.0f; // How close target must be to look at it
        const float _target_look_threshold_sqrd = 
            _target_look_threshold * _target_look_threshold;
"####.as_bytes(), r####"        vec3 from=this_mo.position, forward(0.0f);
        if(this_mo.controlled) { from=camera.GetPos(); forward=camera.GetFacing(); }

"####.as_bytes()),
        (r####"                    float dist;
                    if(this_mo.controlled) {
                        vec3 cam_dir = normalize(char.position - camera.GetPos());
                        dist = -dot(cam_dir, camera.GetFacing());
                    } else {
                        dist = distance_squared(char.position, this_mo.position);
                    }
                    if(dist < _target_look_threshold_sqrd){
                        if(closest_id == -1 || dist < closest_dist){
                            closest_id = known_chars[i].id;
                            closest_dist = dist;
                        }
                    }
"####.as_bytes(), r####"                    LichFocus(this_mo.controlled,from,forward,char.position,known_chars[i].id,closest_id,closest_dist);












"####.as_bytes()),
    ] },
    Group { name: b"enemycontrol.as", label: "awareness", rules: &[
        (r####"    float damage_time = character.GetFloatVar("last_damaged_time");
    float age = character.GetFloatVar("time") - damage_time;
    // Each actor (including remote proxies and newly spawned bots) has its own
    // script clock. A zero timestamp is the undamaged initial state.
    return damage_time > 0.0f && age >= 0.0f && age < 1.0f;
"####.as_bytes(), r####"    return LichRecentDamage(character.GetFloatVar("last_damaged_time"),character.GetFloatVar("time"));




"####.as_bytes()),
        (r####"    if(lobby_escort_last_player_id != player_id) {
        lobby_escort_last_player_id = player_id;
        lobby_escort_aggressor = -1;
        lobby_escort_combat_until = -1.0f;
        lobby_escort_threat_check_time = -1.0f;
    }

    if(time < lobby_escort_threat_check_time) {
        return;
    }
    lobby_escort_threat_check_time = time + kLobbyEscortThreatCheckInterval;
    if(time >= lobby_escort_combat_until) lobby_escort_aggressor = -1;
"####.as_bytes(), r####"    if(!LichEscortPoll(player_id,time,kLobbyEscortThreatCheckInterval,lobby_escort_last_player_id,
        lobby_escort_aggressor,lobby_escort_combat_until,lobby_escort_threat_check_time)) return;










"####.as_bytes()),
        (r####"    if(fighting) {
        lobby_escort_combat_until = time + kLobbyEscortCombatGrace;
        // A quiet escort may already remember this enemy while facing away.
        // Assist the buddy's explicit target or an incoming attacker without
        // requiring the vision system to rediscover it first.
        if(response_target != -1) {
            lobby_escort_aggressor = response_target;
            ReactToNoticedCharacter(response_target);
        }
    }
"####.as_bytes(), r####"    if(LichEscortEngage(fighting,response_target,time,kLobbyEscortCombatGrace,
                        lobby_escort_combat_until,lobby_escort_aggressor)) ReactToNoticedCharacter(response_target);








"####.as_bytes()),
        (r####"    uint count = situation.known_chars.size();
    for(uint i = 0; i < count; ++i) {
        if(!situation.known_chars[i].friendly && situation.known_chars[i].knocked_out == _awake) {
            MovementObject@ char = ReadCharacterID(situation.known_chars[i].id);
            float dist = distance_squared(situation.known_chars[i].last_known_position, this_mo.position);

            if(closest_enemy == -1 || dist < closest_dist) {
                closest_dist = dist;
                closest_enemy = situation.known_chars[i].id;
            }
        }
    }
"####.as_bytes(), r####"    uint count = situation.known_chars.size();
    for(uint i=0; i<count; ++i) {
        if(situation.known_chars[i].friendly || situation.known_chars[i].knocked_out != _awake) continue;
        LichThreat(false, true, this_mo.position,
            situation.known_chars[i].last_known_position, situation.known_chars[i].id,
            closest_enemy, closest_dist);
    }





"####.as_bytes()),
        (r####"            if(!LobbyEscortHoldFire() && char.GetIntVar("knocked_out") == _awake && (char.GetIntVar("invisible_when_stationary") == 0 || length_squared(char.velocity) > 0.1 || char.GetFloatVar("duck_amount") < 0.5 || distance_squared(this_mo.position, char.position) < 4.0)) {
                ++num_enemies_visible;

                if(goal == _patrol || goal == _investigate) {
                    ai_look_target = char.position + char.velocity * (next_vision_check_time - time);
                    ai_look_override_time = time + 2.0;
                }

                float amount;

                if(fov_focus[2] != 0.0) {
                    amount = mix(0.5f, 0.1f, distance(this_mo.position, char.position) / fov_focus[2]);
                } else {
                    amount = 0.1f;
                }

                if(goal != _patrol) {
                    amount *= 3.0;
                }

                if(char.GetIntVar("invisible_when_stationary") == 1) {
                    amount *= 0.3;
                }

                enemy_seen += amount;
            }
"####.as_bytes(), r####"            if(!LobbyEscortHoldFire() && char.GetIntVar("knocked_out")==_awake &&
                LichGuardSight(goal==_patrol,char.GetIntVar("invisible_when_stationary"),char.GetFloatVar("duck_amount"),
                    length_squared(char.velocity),distance_squared(this_mo.position,char.position),fov_focus[2],enemy_seen)) {
                ++num_enemies_visible;
                if(goal==_patrol || goal==_investigate) {
                    ai_look_target=char.position+char.velocity*(next_vision_check_time-time);
                    ai_look_override_time=time+2.0;
                }
            }

















"####.as_bytes()),
        (r####"    if(num_enemies_visible == 0) {
        enemy_seen = max(0.0f, enemy_seen - 0.25f * kEnemySeenFadeSpeed);
    }

    // Notice enemy if alerted above threshold
    if(enemy_seen >= 1.0f) {
        array<int> enemies;
        GetMatchingCharactersInArray(visible_characters, enemies, _TC_ENEMY | _TC_CONSCIOUS);
        int closest_id = GetClosestCharacterInArray(this_mo.position, enemies, 0.0f);

        if(closest_id != -1) {
            Notice(closest_id);
        }

        enemy_seen = 1.0f;
    } else if(enemy_seen > 0.5f) {
        array<int> enemies;
        GetMatchingCharactersInArray(visible_characters, enemies, _TC_ENEMY | _TC_CONSCIOUS);
        int closest_id = GetClosestCharacterInArray(this_mo.position, enemies, 0.0f);

        if(closest_id != -1 && goal == _patrol) {
            MovementObject@ target = ReadCharacterID(closest_id);
            nav_target = this_mo.position + normalize(target.position - this_mo.position) * 3.0f;
            SetGoal(_investigate);
            SetSubGoal(_investigate_slow);
            investigate_target_id = -1;
        }
    }
"####.as_bytes(), r####"    int response=LichThreshold(enemy_seen,num_enemies_visible,kEnemySeenFadeSpeed);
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
    }












"####.as_bytes()),
    ] },
]
