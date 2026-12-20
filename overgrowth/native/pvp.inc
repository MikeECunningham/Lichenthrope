// Live scene handles, lobby access and the existing network transport.
struct PvPText {
    const char* data; size_t len;
    PvPText(const std::string& s):data(s.data()),len(s.size()){}
    std::string str() const {return std::string(data,len);}
};
struct SeatRef {int actor,player; PvPText slot;};
extern "C" {
void lich_pvp_reset();
void lich_pvp_forget(int);
void lich_pvp_respawn(int,float);
void lich_pvp_roles(int,PvPText);
void lich_pvp_power(int,PvPText,float);
int lich_pvp_betrayal(int);
int lich_pvp_trait(int,float,int,int,void*,int(*)(void*,PvPText));
int lich_pvp_due(float);
int lich_pvp_filter();
int lich_pvp_pad(int,float);
void lich_pvp_pickups(float,void*,float(*)(void*,int,bool));
void lich_pvp_export(float,bool,const SeatRef*,size_t,void*,void(*)(void*,PvPText));
int lich_pvp_import(float,int,PvPText,const SeatRef*,size_t);
int lich_pvp_weapon(int,int,bool);
size_t lich_pvp_pick(LichTwister*,uint32_t);
}

Online* Net() {return Online::Instance();}
int Common(int actor){return Net()->GetOriginalID(actor);}
float Now(){return game_timer.game_time;}
std::vector<SeatRef> Seats(bool wire){
    std::vector<SeatRef> seats;
    static const std::string empty;
    for(const auto& p:Net()->GetPlayerStates()){
        if(p.object_id<0)continue;
        const auto* slot=wire?nullptr:Net()->GetLobbySlot(p.player_id);
        if(wire||slot)seats.push_back({Common(p.object_id),int(p.player_id),PvPText(slot?slot->uid:empty)});
    }
    return seats;
}
std::string Export(bool wire){
    std::string data;
    auto seats=Seats(wire);
    lich_pvp_export(Now(),wire,seats.data(),seats.size(),&data,[](void* out,PvPText text){
        static_cast<std::string*>(out)->assign(text.data,text.len);
    });
    return data;
}

void Toggle(Object* marker,bool enabled){
    marker->SetEnabled(enabled);
    Net()->Send<OnlineMessages::SetObjectEnabledMessage>(marker->GetID(),enabled);
}
float CheckPickup(void* user,int id,bool enable){
    auto& graph=*static_cast<SceneGraph*>(user);
    if(!graph.DoesObjectWithIdExist(id))return -1.f;
    auto* marker=graph.GetObjectFromID(id);
    if(marker->GetType()!=_hotspot_object)return -1.f;
    auto* params=marker->GetScriptParams();
    if(!params->HasParam("PvP powerup"))return -1.f;
    if(enable)Toggle(marker,true);
    if(!marker->enabled_)return 0.f;
    float radius=std::min(20.f,std::max(.5f,params->ASGetFloat("Pickup radius")));
    int type=params->ASGetInt("PvP powerup");
    const string power=type==1?"haste":type==2?"guard":"custom";
    if(Rule(power+"_duration")<=0)return 0.f;
    for(const auto& seat:Net()->GetPlayerStates()){
        if(!MatchScore::CompetitiveSeatAlive(seat.player_id))continue;
        auto* body=static_cast<MovementObject*>(graph.GetObjectFromID(seat.object_id));
        if(!body||distance_squared(body->position,marker->GetTranslation())>radius*radius)continue;
        Powerup(seat.object_id,power);
        Toggle(marker,false);
        return std::max(1.f,params->ASGetFloat("Recharge seconds"));
    }
    return 0.f;
}
