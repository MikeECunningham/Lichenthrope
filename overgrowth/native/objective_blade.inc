void AdvanceBlade(SceneGraph* graph, Blade& b, const RosterRows& rows, float dt, bool tick) {
    auto& g=state.game;
    LichFrame input{dt,-1,0,-1,Rule("reset_time"),Rule("arm_time"),Rule("fuse"),Rule("disarm_time"),Mode("blade"),false};
    if(b.planted){
        const auto& area=g.zones[b.target];
        const auto inside=Occupants(rows,area);
        input.defended=inside.size()==1&&inside.count(area.owner);
        g.pressures=true;
        const int event=lich_blade(b,input);
        if(event==5||event==6){
            if(event==6){
                AddPoints(b.planted_by,b.team,1);
                state.feed.emplace_back(game_timer.wall_time,GroupName(b.team)+" detonated the blade");
                if(state.feed.size()>4)state.feed.pop_front();
            }
            if(Rule("bomb_mode")==2)b.team=0;
            SpawnBlade(graph,b,event==6||Rule("reset_disarm")?b.home:area.pos);
        }else{
            Marker(area.pos,"Detonation "+std::to_string(int(std::ceil(b.timer))),b.team,area.radius,
                   input.defended?b.disarming/std::max(1,input.disarm):b.timer/std::max(1,input.fuse),2);
        }
        return;
    }
    auto* item=BladeItem(graph,b.id);
    if(!item){SpawnBlade(graph,b,b.home);return;}
    b.pos=item->GetPhysicsPosition();
    PlayerState holder;
    if(FindSeat(item->HeldByWhom(),holder)&&CompetitiveSeatAlive(holder.player_id)&&item->state()!=ItemObject::kSheathed){
        b.pos=Actor(holder.object_id)->position;
        input.holder=holder.player_id;
        input.team=Group(holder);
        if(!input.carry&&(!b.team||b.team==input.team)){
            for(int i=0;i<int(g.zones.size());++i)
                if(g.zones[i].owner!=input.team&&InZone(holder,g.zones[i])){input.target=i;break;}
        }
    }
    const int event=lich_blade(b,input);
    if(event==1)SpawnBlade(graph,b,b.home);
    if(input.holder<0){
        Marker(b.pos+vec3(0,.5f,0),input.carry?"Heavenly Blade":"Take blade",b.team);
        return;
    }
    if(event==1)return;
    if(input.carry&&tick)AddPoints(b.carrier,input.team,Rule("carry_points"));
    if(event==3||event==4)g.pressures=true;
    if(event==4){
        b.pos=g.zones[b.target].pos;
        RemoveBlade(graph,b);
        if(b.timer<=0)AdvanceBlade(graph,b,rows,0,false);
        return;
    }
    Marker(b.pos+vec3(0,1,0),b.arming>0?"Arming":"Carrier",input.team,0,b.arming/std::max(1,input.arm),0,b.carrier);
    g.carriers.insert(b.carrier);
}
