"""Exercise simultaneous idle bot decisions using temporary test content."""
import os
from pathlib import Path
import re
import shlex
import shutil
import socket
import tempfile

from match_replay import LEVEL
from replay import FORK, PROJECT, instance, pin_client, scenarios

FIXTURE = """
int trial_step=0;
void CompanionTrial(){
    array<PlayerState>@ players=GetPlayerStates();
    array<int> bots;
    for(uint i=0; i<players.length(); ++i){
        if(players[i].is_bot && MovementObjectExists(players[i].avatar_id))
            bots.insertLast(players[i].avatar_id);
    }
    if(bots.length()!=2)return;
    ++trial_step;
    for(uint i=0; i<2; ++i) {
        MovementObject@ actor=ReadCharacterID(bots[i]);
        actor.SetScriptUpdatePeriod(1);
        actor.SetBoolVar("combat_allowed",false); // keep the trial idle even if a wave spawns
        // A short blade, then a better one-handed weapon, then a
        // two-hander. Each step requires keeping the previous weapons.
        if(trial_step==10 || trial_step==185 || trial_step==448) {
            string path = trial_step==10 ? "flint_knife" : trial_step==185 ? "DogWeapons/DogSword" : "DogWeapons/DogSpear";
            int id=CreateObject("Data/Items/"+path+".xml",true);
            ReadObjectFromID(id).SetTranslation(actor.position+vec3(0,0.2f,0.6f));
            Log(info,"Fixture spawn "+id+" by "+bots[i]);
        }
        bool scan=trial_step==90 || trial_step==255 || trial_step==512;
        actor.SetFloatVar("next_idle_weapon_check",scan ? 0.0f : 10000.0f);
        if(trial_step==94 || trial_step==170 || trial_step==259 || trial_step==420 ||
           trial_step==516 || trial_step==745) {
            int hand=actor.GetIntVar("primary_weapon_slot");
            string slots="";
            for(int j=0;j<4;++j) {
                int item=actor.GetArrayIntVar("weapon_slots",j==0 ? hand : j==1 ? 1-hand : j);
                slots+=" "+(item>=0 && ObjectExists(item) && ReadItemID(item).HeldByWhom()==bots[i] ? ReadItemID(item).GetLabel() : "-");
            }
            Log(info,"Fixture at "+trial_step+" bot "+bots[i]+" goal "+actor.GetIntVar("goal")+" target "+actor.GetIntVar("weapon_target_id")+" gear"+slots);
        }
    }
}
"""


def run(out):
    mod = out/"session-rules"
    shutil.copytree(FORK/"test/mods/session-rules", mod)
    level = mod/"Data/Scripts/level.as"
    level.parent.mkdir(exist_ok=True)
    source = (FORK/"Data/Scripts/level.as").read_text()
    begin = "void Update(int paused) {"
    assert source.count(begin)==1
    # The level normally overrides each character's script cadence at
    # the end of Update. Make both real actors evaluate in the same tick.
    assert source.count("char.SetScriptUpdatePeriod(4);") == 1
    source = source.replace("char.SetScriptUpdatePeriod(4);", "char.SetScriptUpdatePeriod(1);")
    level.write_text(source.replace(begin, FIXTURE + "\n" + begin + "\n    CompanionTrial();"))
    tape = out/"round.lct"
    os.environ["LICH_TRACE_GEAR"]="1"
    for case, threads, cadence in (("record",1,4),("correct",5,9),("resume",2,12)):
        args = ["--checkpoint-cache",out/"cache","--checkpoint-every",64,"--step-batch",cadence,"--ticks",770]
        if case=="record":
            args.extend(["--record",tape,"--seed",157,"--match","survival","--bots",2,"--players",1])
        else:
            args.extend(["--verify",tape])
            if case=="resume":
                # Restore after the sword allocation, during the sheathe.
                args.extend(["--seek",260])
            else:
                args.extend(["--rollback-check","270:20:42"])
        client = instance.Instance(case,index=65,keys={"jobs":str(threads)},level=LEVEL if case=="record" else "",
                                   mods=[str(mod)],extra_args=shlex.join(map(str,args)))
        try:
            client.start(60)
            code=client.process.wait(timeout=100)
            log=(Path(client.dir)/"console.log").read_text(errors="replace")
            assert code==0 and not scenarios.script_errors(client),log[-1000:]
            assert "Recorded 770 ticks" in log if case=="record" else "Replayed 770 ticks" in log
            if case=="resume":
                assert "Restored tick 256" in log
            if case=="correct":
                assert "Verified rollback restored" in log
            for step,primary,belt in ((170,"knife",[]),(420,"sword",["knife"]),(745,"spear",["knife","sword"])):
                if case=="resume" and step<=256:
                    continue
                rows = re.findall(rf"Fixture at {step} bot (\d+) .*? gear (\S+) (\S+) (\S+) (\S+)",log)
                assert len({row[0] for row in rows}) == 2, (case,step,rows)
                for actor,main,other,left,right in rows:
                    assert main==primary and other=="-" and sorted(x for x in (left,right) if x!="-")==belt, (step,rows)
            assert log.count("4 choices, assignments") >= (1 if case=="resume" else 3)
            print(case,"passed",rows)
        finally:
            client.stop()


if __name__=="__main__":
    if {name for _,name in socket.if_nameindex()}!={"lo"}:
        raise SystemExit("Start in an isolated network namespace with loopback up")
    out=Path(tempfile.mkdtemp(dir=PROJECT/"target",prefix="companions-"))
    pin_client(out)
    instance.RUN_DIR=str(out)
    print("Test directory",out,flush=True)
    run(out)
