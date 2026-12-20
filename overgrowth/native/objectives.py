"""Bind the peer-locked score callback and host objective updates."""
from pathlib import Path


def patch(source):
    def cut(start, stop, body):
        nonlocal source
        a=source.index(start)
        b=source.index(stop,a)
        source=source[:a]+body+source[b:]
    here=Path(__file__).parent
    at=source.index('void ScoreDefeat(')
    source=source[:at]+(here/'objectives.inc').read_text()+source[at:]
    cut('    if (betrayal) {','    for (int id : assists)', '''
    LichDefeat d{k,v,kind,kill?++g.streaks[k]:0,enemy,vip_death,leader==v};
    if(kill){
        if(Net()->IsDeathmatch()){
            d.elimination=Lives()&&std::all_of(teams[team].begin(),teams[team].end(),[](int id){
                return state.round_deaths[id]>=Lives();
            });
        }else if(Mode("blade")){
            d.carrier=g.carriers.count(k);
            d.takedown=g.carriers.count(v);
        }else if(Mode("juggernaut")){
            d.carrier=k==g.jug;
            d.takedown=victim_jug;
        }else if(Mode("vip")){
            d.carrier=g.vip.count(attacker_team)&&g.vip[attacker_team]==k;
            d.takedown=vip_death;
        }else if(Mode("infection")){
            d.zombie=attacker_team==2;
            d.symmetric=Rule("symmetric");
            d.last=std::none_of(teams[team].begin(),teams[team].end(),[&](int id){
                return id!=v&&!g.conversions.count(id);
            });
            d.can_convert=PvPRules::Trait(killer->object_id,"convert");
            d.convertible=PvPRules::Trait(victim.object_id,"convertible");
        }
    }
    auto award=lich_score_defeat(d,Net()->LobbyMode().c_str(),[](const char* k,size_t n){return Rule(std::string(k,n));});
    if(!kill)g.penalties[award.seat]+=award.penalty;
    if(award.betrayal&&!killer->is_bot)g.betrayals.push_back(killer->object_id);
    if(award.convert){
        g.conversions[v]=attacker_team;
        if(g.first_infected<0)g.first_infected=v;
    }
    AddPoints(award.seat,award.seat==v?team:attacker_team,award.points);
    if(award.wake)WakeTeam(attacker_team);
''')
    cut('        if (!area.locked && inside.size()', '        if (area.locked) ++locked;', '''
        const int hold=Rule("hold_points");
        const int event=lich_territory(area,inside.size(),inside.empty()?0:inside.begin()->first,
                                      dt,Rule("capture_time"),Rule("lock"),tick,hold);
        if(event&1)g.pressures=true;
        if(event&2){
            changed=true;
            if(!hold)AddPoints(inside.begin()->second.front(),area.owner,1);
        }
''')
    cut('        if (tick && area.owner && Rule("hold_points"))','        // The claimant', '''
        if(event&4){state.round_points[area.owner]+=hold;changed=true;}
''')
    cut('        float best = 1e15f;', '    }\n}\nvoid Infection(', '''
        int goal=lich_zone_goal(g.zones.data(),g.zones.size(),Group(p),Actor(p.object_id)->position);
        if(goal>=0)OrderBot(p,g.zones[goal].pos);
''')
    cut('void AdvanceBlade(', 'void Blades(', (here/'objective_blade.inc').read_text())
    cut('    const float dt = std::max(0.f,now - g.last);','    // Orders expire', '''
    float dt;
    bool tick=lich_match_tick(now,g.last,g.tick,dt);
''')
    cut('    bool tick = now >= g.tick;', '    if (g.moving', '')
    cut('    int length = Rule("time");','            int winner = Best(state.round_points);', '''
    bool defense_timer=Net()->IsCTF()&&Net()->ModeSetting("og-online-ctf.asymmetric");
    int timer=lich_overtime(now,g.started,Rule("time"),Rule("sudden_death"),defense_timer,g.pressures,g.overtime);
    if(timer<=-2){
        if(timer==-3){
''')
    return source
