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
array<int> trial_items;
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
        if(trial_step==10) {
            int id=CreateObject("Data/Items/flint_knife.xml",true);
            ReadObjectFromID(id).SetTranslation(actor.position+vec3(0,0.2f,0.6f));
            trial_items.insertLast(id);
            Log(info,"Fixture spawn "+id+" by "+bots[i]);
        }
        if(trial_step<90)actor.SetFloatVar("next_idle_weapon_check",10000.0f);
        if(trial_step==90)actor.SetFloatVar("next_idle_weapon_check",0.0f);
        if((trial_step==94 || trial_step==150 || trial_step==275 || trial_step==400) && ObjectExists(trial_items[i])) {
            Log(info,"Fixture at "+trial_step+" bot "+bots[i]+" goal "+actor.GetIntVar("goal")+" target "+actor.GetIntVar("weapon_target_id")+" item "+trial_items[i]+" holder "+ReadItemID(trial_items[i]).HeldByWhom());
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
        args = ["--checkpoint-cache",out/"cache","--checkpoint-every",64,"--step-batch",cadence,"--ticks",475]
        if case=="record":
            args.extend(["--record",tape,"--seed",157,"--match","survival","--bots",2,"--players",1])
        else:
            args.extend(["--verify",tape])
            if case=="resume":
                args.extend(["--seek",70])
            else:
                args.extend(["--rollback-check","100:20:42"])
        client = instance.Instance(case,index=65,keys={"jobs":str(threads)},level=LEVEL if case=="record" else "",
                                   mods=[str(mod)],extra_args=shlex.join(map(str,args)))
        try:
            client.start(60)
            code=client.process.wait(timeout=100)
            log=(Path(client.dir)/"console.log").read_text(errors="replace")
            assert code==0 and not scenarios.script_errors(client),log[-1000:]
            assert "Recorded 475 ticks" in log if case=="record" else "Replayed 475 ticks" in log
            if case=="resume":
                assert "Restored tick 64" in log
            if case=="correct":
                assert "Verified rollback restored" in log
            assert "Idle gear tick" in log
            assert "4 choices, assignments" in log
            holders=re.findall(r"Fixture at 400 bot (\d+) .*?holder (-?\d+)",log)
            assert len(holders)>=2 and {a for a,_ in holders}=={b for _,b in holders},holders
            print(case,"passed",holders)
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
