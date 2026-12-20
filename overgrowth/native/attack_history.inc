// Attack asset access stays at the existing ownership boundary.
extern "C" {
void lich_forget_fighter(void*);
bool lich_attack_recorded(void*);
float lich_attack_history(void*,bool,float,const std::string*,int,int,bool);
}
static float LichAttackMemory(AttackHistory* history, const std::string& path, bool add) {
    AttackScriptGetter getter;
    if(!getter.Load(path) || !getter.attack_ref().valid())return 0.5f;
    auto& asset=*getter.attack_ref();
    return lich_attack_history(history,add,game_timer.game_time,&asset.path_,asset.height,asset.direction,getter.mirror());
}
void AttackHistory::Add(const std::string& path) { LichAttackMemory(this,path,true); }
float AttackHistory::Check(const std::string& path) {
    return lich_attack_recorded(this) ? LichAttackMemory(this,path,false) : 0.5f;
}
void AttackHistory::Clear() { lich_forget_fighter(this); }
