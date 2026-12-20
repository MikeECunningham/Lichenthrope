namespace {
extern "C" {
bool lich_can_block(bool,int,int,bool,float,bool,bool);
void lich_active_block(bool,bool,float,float,float,bool&,float&,float&,float&);
bool lich_active_dodge(bool,bool,bool,bool,bool,float,float);
void lich_flinch(float,float,float,float,float&,float&,float&);
void lich_impact_orientation(const vec3&,const vec3&,vec3&);
void lich_tilt(bool,int,vec3&,const vec3&);
}
void AttachDefense(ASContext* ctx){
#define DEFENSE_FN(desc,fn) ctx->RegisterGlobalFunction(desc,asFUNCTION(fn),asCALL_CDECL)
    DEFENSE_FN("bool LichCanBlock(bool,int,int,bool,float,bool,bool)",lich_can_block);
    DEFENSE_FN("void LichBlockTick(bool,bool,float,float,float,bool &inout,float &inout,float &inout,float &inout)",lich_active_block);
    DEFENSE_FN("bool LichDodgeTick(bool,bool,bool,bool,bool,float,float)",lich_active_dodge);
    DEFENSE_FN("void LichFlinch(float,float,float,float,float &out,float &out,float &out)",lich_flinch);
    DEFENSE_FN("void LichOrientHit(const vec3 &in,const vec3 &in,vec3 &out)",lich_impact_orientation);
    DEFENSE_FN("void LichTilt(bool,int,vec3 &inout,const vec3 &in)",lich_tilt);
#undef DEFENSE_FN
}
}
