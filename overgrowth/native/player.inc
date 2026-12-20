namespace {
extern "C" {
void lich_player_hold(bool,float,bool,bool,float&,bool&,bool&);
bool lich_player_pickup(int,int,float);
int lich_player_drop(bool,bool,bool,float,bool,bool);
int lich_player_item(int,bool,bool,int,int,int);
int lich_player_draw(bool,bool,bool,int,int);
void lich_player_velocity(const vec3&,float,float,bool,float,bool,const vec3&,vec3&);
int lich_player_attack(bool,bool,bool);
bool lich_ledge_assist(int,bool);
bool lich_player_ledge(bool,bool,bool);
bool lich_player_item_action(bool,bool,int,int);
}
void AttachPlayerDecisions(ASContext* ctx) {
#define PLAYER_FN(desc,fn) ctx->RegisterGlobalFunction(desc, asFUNCTION(fn), asCALL_CDECL)
    PLAYER_FN("void LichHold(bool,float,bool,bool,float &inout,bool &inout,bool &inout)",lich_player_hold);
    PLAYER_FN("bool LichPickupPossible(int,int,float)",lich_player_pickup);
    PLAYER_FN("int LichDrop(bool,bool,bool,float,bool,bool)",lich_player_drop);
    PLAYER_FN("int LichItem(int,bool,bool,int,int,int)",lich_player_item);
    PLAYER_FN("int LichDraw(bool,bool,bool,int,int)",lich_player_draw);
    PLAYER_FN("void LichTarget(const vec3 &in,float,float,bool,float,bool,const vec3 &in,vec3 &out)",lich_player_velocity);
    PLAYER_FN("int LichAttackKind(bool,bool,bool)",lich_player_attack);
    PLAYER_FN("bool LichLedgeAssist(int,bool)",lich_ledge_assist);
    PLAYER_FN("bool LichPlayerLedge(bool,bool,bool)",lich_player_ledge);
    PLAYER_FN("bool LichItemAction(bool,bool,int,int)",lich_player_item_action);
#undef PLAYER_FN
}
}
