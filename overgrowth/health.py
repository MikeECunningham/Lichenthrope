"""Compare owner-side combat, delayed wounds and recovery in one script call.

Single player only. No clock, renderer or network update can occur between
samples. Compare every float as IEEE bits, including small residual wounds.
"""
from pathlib import Path
import os
import json

from airborne import BUILD, PROJECT, FORK, RENDER_KEYS, SANDBOX_MAP, _code, instance, script_errors

OUT = PROJECT / "target/health-check"

def sample():
    fields = ("temp_health", "permanent_health", "blood_health", "block_health", "blood_damage",
              "blood_amount", "last_score_bone", "last_score_flesh",
              "(score_wounds.length()>0 ? score_wounds[0].amount : 0.0f)",
              "(progression_wounds.length()>0 ? progression_wounds[0].remaining : 0.0f)",
              "(progression_wounds.length()>0 ? progression_wounds[0].applied : 0.0f)")
    values = ['fpToIEEE(' + f + ')' for f in fields] + [
        'score_wounds.length()', 'progression_wounds.length()', 'knocked_out', 'ko_shield',
        '(score_wounds.length()>0 ? score_wounds[0].source : -1)']
    return 'level.SendMessage("vital_bits " + ' + ' + " " + '.join(values) + ');'

def exercise():
    # The owner has no other combatants to depend on. Distinct invalid
    # sources verify attribution, grouping and removal without network events.
    actions = [
        'RecoverHealth(); invincible=false; ko_shield=0; time_step=1.0f/120.0f;'
        'fall_death=false; zone_killed=0; p_damage_multiplier=0.83f; equipped_damage_factor=0.92f;'
        'progression_health=2; progression_flesh_health=7; attacked_by_id=-1;',
        'TakeDamage(0.175f,-1);',
        'TakeDamage(0.205f,-1);',
        'ko_shield=1; TakeDamage(1.25f,-4);',
        'TakeBloodDamage(0.12f,-2);',
        'ko_shield=0; TakeDamage(0.15f,-3);',
        'TakeDelayedBloodDamage(0.20f); TakeDelayedBloodDamage(0.03f);',
        'attacked_by_id=-4; TakeDelayedBloodDamage(0.23f);',
        'for(int k=0;k<5;++k){RegenerateHealth(Timestep(time_step,3));'+sample()+'}',
        'RecoverPartialHealth(0.375f); ObserveScoreHealth(false,temp_health); ObserveScoreHealth(true,blood_health);',
        'for(int j=0;j<24;++j){RegenerateHealth(Timestep(time_step,2));'+sample()+'}',
        'invincible=true; TakeBloodDamage(1.0f); TakeDamage(1.0f);',
        'invincible=false; TakeDamage(-0.025f,-5);',
        'TakeDamage(2.0f,-6);',
        'RecoverPartialHealth(0.1f);',
        'TakeBloodDamage(4.0f,-7);',
        'RecoverHealth();',
    ]
    return ''.join(action+sample() for action in actions),len(actions)+29

def trace(reference):
    name = "original" if reference else "rust"
    os.environ["OGMP_WORKDIR"]=str(FORK)
    os.environ["OGMP_EXE"]=str(BUILD / "OvergrowthOnline.bin.x86_64" if reference
                               else PROJECT / "target/release/lichenthrope-client")
    session = instance.Instance(name,index=int(reference),width=640,height=360,keys=RENDER_KEYS)
    try:
        session.start()
        bridge=session.bridge
        bridge.call("load_level",path=SANDBOX_MAP)
        bridge.wait(lambda: bridge.status().get("level_loaded"),140,what="Red Hills")
        bridge.wait(lambda: any(a["controlled"] for a in bridge.state()),15,what="owner")
        actor=next(a for a in bridge.state() if a["controlled"])
        code,count=exercise()
        bridge.call("level_messages")
        _code(session,code,actor["id"])
        rows=[list(map(int,m.split()[1:])) for m in bridge.call("level_messages",prefix="vital_bits ")["messages"]]
        (OUT / (name+".json")).write_text(json.dumps(rows,indent=1)+"\n")
        assert not script_errors(session),script_errors(session)
        assert len(rows)==count,(name,len(rows),count)
        if not reference:
            assert "Rust awareness situationawareness.as bound 4" in session.log()
            assert "Rust defense aschar.as bound 6" in session.log()
            for script,n in (("aschar",15),("combat_credit",3)):
                assert f"Rust combat {script}.as bound {n}" in session.log(),script
        print(name,len(rows),"samples",flush=True)
        return rows
    finally:
        session.stop()

def main():
    instance.RUN_DIR=str(OUT)
    instance.BASE_PORT=45630
    OUT.mkdir(parents=True,exist_ok=True)
    control=trace(True)
    port=trace(False)
    for i,(original,actual) in enumerate(zip(control,port,strict=True)):
        assert original==actual,(i,original,actual)
    assert len({row[-3] for row in port})==3
    print(len(port)*len(port[0]),"health and credit fields match exactly")

if __name__=="__main__":
    main()
