void Reset(){lich_pvp_reset();}
void Forget(int actor){lich_pvp_forget(Common(actor));}
Json::Value SaveTimers(){
    Json::Value data;
    Json::Reader().parse(Export(false),data,false);
    return data;
}
bool ValidTimers(const Json::Value& v){
    return lich_pvp_import(0,0,Json::FastWriter().write(v),nullptr,0);
}
void RestoreTimers(const Json::Value& v){
    auto seats=Seats(false);
    lich_pvp_import(Now(),1,Json::FastWriter().write(v),seats.data(),seats.size());
}
void Receive(const Json::Value& v){
    lich_pvp_import(Now(),2,Json::FastWriter().write(v),nullptr,0);
}
void Respawn(int actor){
    if(Net()->IsHosting()&&actor>=0)lich_pvp_respawn(Common(actor),Now()+Rule("spawn_duration"));
}
void Powerup(int actor,const string& type){
    if(Active()&&Net()->IsHosting()&&actor>=0)lich_pvp_power(Common(actor),type,Now()+Rule(type+"_duration"));
}
void SetRoles(int actor,const string& names){
    if(Net()->IsHosting()&&actor>=0)lich_pvp_roles(Common(actor),names);
}
int Trait(int actor,const string& key){
    if(!Active())return 0;
    int policy=0;
    if(Net()->LobbyMode()=="infection"&&(key=="convertible"||key=="convert")){
        int team=Net()->AssignedModeTeam(actor);
        PlayerState p;
        if(team<=0&&Net()->TryGetPlayerState(p,actor))team=p.team;
        if(team>0)policy=Net()->ModeSetting("og-online-deathmatch."+key+"@"+std::to_string(team));
    }
    struct Field {const string& key;} field{key};
    return lich_pvp_trait(Common(actor),Now(),Rule("base."+key),policy,&field,[](void* user,PvPText name){
        const auto suffix=name.str()+"."+static_cast<Field*>(user)->key;
        return Find("pvp."+Net()->LobbyMode()+"."+suffix)?Rule(suffix):std::numeric_limits<int>::min();
    });
}
void Betrayal(int actor){
    PlayerState p;
    if(!Rule("boot")||!Net()->IsHosting()||!Net()->TryGetPlayerState(p,actor)||p.is_bot||
       p.peer_id==Net()->LocalPeerID()||!lich_pvp_betrayal(p.player_id))return;
    for(const auto& peer:Net()->GetPeers())
        if(peer.peer_id==p.peer_id)Net()->CloseConnection(peer.conn_id,ConnectionClosedReason::DISCONNECTED);
}
void Update(SceneGraph* graph){
    if(!graph||!Net()->IsHosting()||Net()->LobbyWaiting())return;
    if(graph->map_editor&&MatchScore::CompetitiveRoundLive()&&lich_pvp_filter()){
        FilterMapWeapons(*graph);
        for(auto* marker:graph->GetObjectsOfType(_hotspot_object)){
            if(marker->GetScriptParams()->HasParam("PvP powerup")&&lich_pvp_pad(marker->GetID(),Now()))
                Toggle(marker,false);
        }
    }
    if(MatchScore::CompetitiveRoundLive())lich_pvp_pickups(Now(),graph,CheckPickup);
    if(lich_pvp_due(Now()))Net()->Send<OnlineMessages::LobbyControl>(Export(true));
}
} // namespace PvPRules
