// Synchronous value marshaling for ai.rs. Actors and their alert histories
// remain script-owned so the stock AI and mod overrides see the same state.
namespace {
struct LichIntent {
    float difficulty, aggression, ground_aggression, now, distance_sq, ground_time;
    int punish;
    bool wolf, leader, follower, cooldown, stunned, has_target, down, reach, distracted, threat, push, knife;
};
struct LichChoice {int goal, punish; float ground_time;};
struct LichPosture {
    int goal, frames, hits;
    float difficulty, skill, aggression, distance_sq;
    bool reach, combat;
};
struct LichMotion {float range, strafe; bool instant, attacking, consider, avoid, counter, roll;};
struct LichDefense {
    float delay, step, event, skill, predictability, difficulty;
    bool block, pending, prepare, bait, follower;
};
struct LichResponse {float delay; bool pending, trigger;};
static_assert(sizeof(LichIntent)==40 && sizeof(LichChoice)==12 && sizeof(LichPosture)==32 &&
              sizeof(LichMotion)==16 && sizeof(LichDefense)==32 && sizeof(LichResponse)==8);
extern "C" {
LichChoice lich_ai_choose(LichIntent);
void lich_ai_posture(LichPosture,LichMotion*);
LichResponse lich_ai_defend(LichDefense);
bool lich_ai_range_change(bool*,int);
bool lich_ai_attack(bool,bool,float,bool,bool,bool);
bool lich_ai_ground_roll(float*,float,bool,bool,bool,bool);
bool lich_ai_item_throw(bool,bool,bool,float,float,bool,float,float,float,float);
bool lich_ai_dodge(bool,bool,bool,bool,float,float,float,float,float*);
bool lich_ai_block(bool,bool,int,bool,bool,float*,float,float);
bool lich_ai_guard_ready(bool,float,float,float,bool,bool,bool,bool);
bool lich_ai_deflect(bool,bool,bool,float,float);
}
int ChooseIntent(float difficulty,float aggression,float ground_aggression,float now,float distance_sq,
                 float& ground_time,int& punish,bool wolf,bool leader,bool follower,bool cooldown,bool stunned,
                 bool has_target,bool down,bool reach,bool distracted,bool threat,bool push,bool knife) {
    auto choice=lich_ai_choose({difficulty,aggression,ground_aggression,now,distance_sq,ground_time,punish,
                    wolf,leader,follower,cooldown,stunned,has_target,down,reach,distracted,threat,push,knife});
    ground_time=choice.ground_time;
    punish=choice.punish;
    return choice.goal;
}
void AIPosition(int goal,int frames,int hits,float difficulty,float skill,float aggression,float distance_sq,
                bool reach,bool combat,float& range,float& strafe,bool& instant,bool& attacking,bool& consider,
                bool& avoid,bool& counter,bool& roll) {
    LichMotion motion{range,strafe,instant,attacking,consider,avoid,counter,roll};
    lich_ai_posture({goal,frames,hits,difficulty,skill,aggression,distance_sq,reach,combat},&motion);
    range=motion.range; strafe=motion.strafe;
    instant=motion.instant; attacking=motion.attacking;
    consider=motion.consider; avoid=motion.avoid; counter=motion.counter; roll=motion.roll;
}
bool AIDefense(float& delay,float step,float event,float skill,float predictability,float difficulty,
               bool block,bool& pending,bool prepare,bool bait,bool follower) {
    auto r=lich_ai_defend({delay,step,event,skill,predictability,difficulty,block,pending,prepare,bait,follower});
    delay=r.delay;
    pending=r.pending;
    return r.trigger;
}
void AttachTactics(ASContext* ctx) {
    #define AI_BIND(decl,fn) ctx->RegisterGlobalFunction(decl,asFUNCTION(fn),asCALL_CDECL)
    AI_BIND("int LichChooseGoal(float,float,float,float,float,float &inout,int &inout,bool,bool,bool,bool,bool,bool,bool,bool,bool,bool,bool,bool)",ChooseIntent);
    AI_BIND("void LichPosture(int,int,int,float,float,float,float,bool,bool,float &inout,float &inout,bool &inout,bool &inout,bool &inout,bool &inout,bool &inout,bool &inout)",AIPosition);
    AI_BIND("bool LichDefense(float &inout,float,float,float,float,float,bool,bool &inout,bool,bool,bool)",AIDefense);
    AI_BIND("bool LichRangeChange(bool &inout,int)",lich_ai_range_change);
    AI_BIND("bool LichAttack(bool,bool,float,bool,bool,bool)",lich_ai_attack);
    AI_BIND("bool LichGroundRoll(float &inout,float,bool,bool,bool,bool)",lich_ai_ground_roll);
    AI_BIND("bool LichThrowItem(bool,bool,bool,float,float,bool,float,float,float,float)",lich_ai_item_throw);
    AI_BIND("bool LichDodge(bool,bool,bool,bool,float,float,float,float,float &inout)",lich_ai_dodge);
    AI_BIND("bool LichBlock(bool,bool,int,bool,bool,float &inout,float,float)",lich_ai_block);
    AI_BIND("bool LichGuardReady(bool,float,float,float,bool,bool,bool,bool)",lich_ai_guard_ready);
    AI_BIND("bool LichDeflect(bool,bool,bool,float,float)",lich_ai_deflect);
    #undef AI_BIND
}
}
