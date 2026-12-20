"""Record primary-device pause interactions, then verify with no UI."""
import argparse
from pathlib import Path
import shlex
import socket
import tempfile

from replay import PROJECT, drive, instance, pin_client, scenarios


def exercise(out, action, level):
    tape = out / f"{action}.lct"
    trace = out / f"{action}.trace"
    options = ["--record",tape,"--trace",trace,"--ticks",1080,"--step-batch",2,"--seed",173]
    client = instance.Instance(action, index=65, keys={"jobs":"2"}, level=level,
                               extra_args=shlex.join(map(str,options)))
    try:
        client.start()
        bridge = client.bridge
        bridge.wait(lambda:bridge.status()["game_time"]>2.0,60,what="running game")
        bridge.call("input",controller=0,hold={"quit":1},steps=1)
        bridge.wait(lambda:bridge.status()["paused"] and bridge.status()["open_menu_players"] == [0],
                    15,what="personal pause")
        tick = bridge.status()["game_time"]
        print("paused", action, tick)
        bridge.call("exec",target="player_menu", local_player=0,
                    code=f'imGUI.receiveMessage(IMMessage("{action}"));')
        bridge.wait(lambda:not bridge.status()["paused"] and not bridge.status()["open_menu_players"],
                    10,what="resume")
        code=client.process.wait(timeout=95)
        log=(Path(client.dir)/"console.log").read_text(errors="replace")
        assert code==0 and not scenarios.script_errors(client),log[-1200:]
        assert "Recorded 1080 ticks" in log
    finally:
        client.stop()
    marker = b"\x00I\x01\x00"
    data = tape.read_bytes()
    if action!="Continue":
        assert marker+bytes([1 if action=="Retry" else 2]) in data,action
    log=drive(action+"-verify",["--verify",tape,"--step-batch",11,"--trace",out/f"{action}.verify.trace"],4)
    assert "Replayed 1080 ticks with matching observations" in log,log[-1200:]
    print(action,"verified")


if __name__=="__main__":
    if {name for _,name in socket.if_nameindex()}!={"lo"}:
        raise SystemExit("Start in an isolated network namespace with loopback up")
    parser=argparse.ArgumentParser()
    parser.add_argument("actions",nargs="*",default=["Continue","debug_kill_bots","Retry"])
    parser.add_argument("--level",default="Data/Levels/fight_test.xml")
    args=parser.parse_args()
    out=Path(tempfile.mkdtemp(prefix="pause-",dir=PROJECT/"target"))
    instance.RUN_DIR=str(out)
    pin_client(out)
    print("Test directory",out)
    for op in args.actions:
        exercise(out,op,args.level)
