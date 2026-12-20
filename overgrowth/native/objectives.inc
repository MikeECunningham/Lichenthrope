// Borrow match rows. Defer scene mutations until Rust has finished evaluating
// a defeat or objective tick, as scene edits can run additional scripts.
struct LichDefeat {
    int killer,victim,kind,spree;
    bool enemy,vip,leader,carrier,takedown,elimination,zombie,symmetric,last,can_convert,convertible;
};
struct LichAward {int seat,points,penalty;bool convert,betrayal,wake;};
struct LichFrame {
    float dt;
    int holder,team,target,reset,arm,fuse,disarm;
    bool carry,defended;
};
static_assert(sizeof(Zone)==32&&sizeof(Blade)==60&&sizeof(LichFrame)==36&&sizeof(LichAward)==16&&sizeof(LichDefeat)==28);
extern "C" {
LichAward lich_score_defeat(const LichDefeat&,const char*,int(*)(const char*,size_t));
int lich_territory(Zone&,size_t,int,float,int,bool,bool,int);
int lich_zone_goal(const Zone*,size_t,int,const vec3&);
int lich_blade(Blade&,const LichFrame&);
int lich_overtime(float,float,int,int,bool,bool,float&);
int lich_match_tick(float,float&,float&,float&);
}
