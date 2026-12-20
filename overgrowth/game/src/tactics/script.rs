// SPDX-License-Identifier: Apache-2.0
//! Tactics run on one actor's observed state and consume the active
//! character's script random stream. Keep the decision and its outputs
//! together so script-owned fields can't change during evaluation.
use super::*;
use crate::Ptr;

unsafe extern "C" fn choose_intent(
    difficulty: f32,
    aggression: f32,
    ground_aggression: f32,
    now: f32,
    distance_sq: f32,
    ground_time: Ptr,
    punish: Ptr,
    wolf: bool,
    leader: bool,
    follower: bool,
    cooldown: bool,
    stunned: bool,
    has_target: bool,
    down: bool,
    reach: bool,
    distracted: bool,
    threat: bool,
    push: bool,
    knife: bool,
) -> i32 {
    unsafe {
        let state = Intent {
            difficulty,
            aggression,
            ground_aggression,
            now,
            distance_sq,
            ground_time: *ground_time.cast(),
            punish: *punish.cast(),
            wolf,
            leader,
            follower,
            cooldown,
            stunned,
            has_target,
            down,
            reach,
            distracted,
            threat,
            push,
            knife,
        };
        let choice = state.pick(draw);
        *ground_time.cast() = choice.ground_time;
        *punish.cast() = choice.punish;
        choice.goal
    }
}

unsafe extern "C" fn ai_position(
    goal: i32,
    frames: i32,
    hits: i32,
    difficulty: f32,
    skill: f32,
    aggression: f32,
    distance_sq: f32,
    reach: bool,
    combat: bool,
    range: Ptr,
    strafe: Ptr,
    instant: Ptr,
    attacking: Ptr,
    consider: Ptr,
    avoid: Ptr,
    counter: Ptr,
    roll: Ptr,
) {
    unsafe {
        let posture = Posture {
            goal,
            frames,
            hits,
            difficulty,
            skill,
            aggression,
            distance_sq,
            reach,
            combat,
        };
        let mut motion = Motion {
            range: *range.cast(),
            strafe: *strafe.cast(),
            instant: *instant.cast(),
            attacking: *attacking.cast(),
            consider: *consider.cast(),
            avoid: *avoid.cast(),
            counter: *counter.cast(),
            roll: *roll.cast(),
        };
        posture.advance(&mut motion, random_word);
        *range.cast() = motion.range;
        *strafe.cast() = motion.strafe;
        *instant.cast() = motion.instant;
        *attacking.cast() = motion.attacking;
        *consider.cast() = motion.consider;
        *avoid.cast() = motion.avoid;
        *counter.cast() = motion.counter;
        *roll.cast() = motion.roll;
    }
}

unsafe extern "C" fn ai_defense(
    delay: Ptr,
    step: f32,
    event: f32,
    skill: f32,
    predictability: f32,
    difficulty: f32,
    block: bool,
    pending: Ptr,
    prepare: bool,
    bait: bool,
    follower: bool,
) -> bool {
    unsafe {
        let defense = Defense {
            delay: *delay.cast(),
            step,
            event,
            skill,
            predictability,
            difficulty,
            block,
            pending: *pending.cast(),
            prepare,
            bait,
            follower,
        };
        let response = defense.respond(draw);
        *delay.cast() = response.delay;
        *pending.cast() = response.pending;
        response.trigger
    }
}

pub(crate) unsafe fn attach(context: Ptr) {
    unsafe {
        crate::scripting::angelscript::registration::c_functions(context,&[
        (c"int LichChooseGoal(float,float,float,float,float,float &inout,int &inout,bool,bool,bool,bool,bool,bool,bool,bool,bool,bool,bool,bool)", choose_intent as *const ()),
        (c"void LichPosture(int,int,int,float,float,float,float,bool,bool,float &inout,float &inout,bool &inout,bool &inout,bool &inout,bool &inout,bool &inout,bool &inout)", ai_position as *const ()),
        (c"bool LichDefense(float &inout,float,float,float,float,float,bool,bool &inout,bool,bool,bool)", ai_defense as *const ()),
        (c"bool LichRangeChange(bool &inout,int)", lich_ai_range_change as *const ()),
        (c"bool LichAttack(bool,bool,float,bool,bool,bool)", lich_ai_attack as *const ()),
        (c"bool LichGroundRoll(float &inout,float,bool,bool,bool,bool)", lich_ai_ground_roll as *const ()),
        (c"bool LichThrowItem(bool,bool,bool,float,float,bool,float,float,float,float)", lich_ai_item_throw as *const ()),
        (c"bool LichDodge(bool,bool,bool,bool,float,float,float,float,float &inout)", lich_ai_dodge as *const ()),
        (c"bool LichBlock(bool,bool,int,bool,bool,float &inout,float,float)", lich_ai_block as *const ()),
        (c"bool LichGuardReady(bool,float,float,float,bool,bool,bool,bool)", lich_ai_guard_ready as *const ()),
        (c"bool LichDeflect(bool,bool,bool,float,float)", lich_ai_deflect as *const ()),
    ])
    }
}
