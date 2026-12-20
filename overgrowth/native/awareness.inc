namespace {
extern "C" {
float lich_interest(const vec3&,const vec3&);
int lich_pick_look(const float*,size_t,float);
void lich_focus(bool,const vec3&,const vec3&,const vec3&,int,int&,float&);
void lich_attack_memory(bool,bool,const vec3&,const vec3&,int,int&,float&);
bool lich_guard_sight(bool,int,float,float,float,float,float&);
int lich_guard_threshold(float&,int,float);
bool lich_recent_damage(float,float);
bool lich_escort_poll(int,float,float,int&,int&,float&,float&);
bool lich_escort_engage(bool,int,float,float,float&,int&);
}
int LichPickLook(const CScriptArray& weights,float draw) {
    const size_t n=weights.GetSize();
    return lich_pick_look(n?static_cast<const float*>(weights.At(0)):nullptr,n,draw);
}
void AttachAwareness(ASContext* ctx){
#define SENSE_FN(desc,fn) ctx->RegisterGlobalFunction(desc,asFUNCTION(fn),asCALL_CDECL)
    SENSE_FN("float LichInterest(const vec3 &in,const vec3 &in)",lich_interest);
    SENSE_FN("int LichPickLook(const array<float> &in,float)",LichPickLook);
    SENSE_FN("void LichFocus(bool,const vec3 &in,const vec3 &in,const vec3 &in,int,int &inout,float &inout)",lich_focus);
    SENSE_FN("void LichThreat(bool,bool,const vec3 &in,const vec3 &in,int,int &inout,float &inout)",lich_attack_memory);
    SENSE_FN("bool LichGuardSight(bool,int,float,float,float,float,float &inout)",lich_guard_sight);
    SENSE_FN("int LichThreshold(float &inout,int,float)",lich_guard_threshold);
    SENSE_FN("bool LichRecentDamage(float,float)",lich_recent_damage);
    SENSE_FN("bool LichEscortPoll(int,float,float,int &inout,int &inout,float &inout,float &inout)",lich_escort_poll);
    SENSE_FN("bool LichEscortEngage(bool,int,float,float,float &inout,int &inout)",lich_escort_engage);
#undef SENSE_FN
}
}
