"""Round trip an actual autosave, watch it from the main menu, and play on."""
import argparse
from pathlib import Path
import json
import socket
import tempfile
import time
from replay import pin_client, PROJECT, drive, instance, scenarios
from ogmp.mode_settings_suite import _code, _probe

def exercise(out, paused=False):
    level="Data/Levels/fight_test.xml"
    record=instance.Instance("live",index=61,keys={"jobs":"1"},level=level,extra_args="--seed 157")
    folder=Path(record.writedir)
    try:
        record.start()
        b=record.bridge
        b.wait(lambda:b.status()["level_loaded"] and b.status()["game_time"]>1,50,what="game")
        assert b.call("key",key="w")["ok"]
        b.wait(lambda:b.status()["game_time"]>6,30,what="checkpoint")
        b.call("exec",target="level",code="SessionSave(2);")
        time.sleep(.5)
        assert not scenarios.script_errors(record)
    finally:
        record.stop()
    def check_card():
        card=folder/"Data/SessionSaves/slot2.json"
        entry=json.loads(card.read_text())
        assert entry["timeline"]["ticks"]>=600,entry.keys()
        path=card.with_name(f"slot2-{entry['image_id']}.lct")
        assert path.exists()
        return path
    tape=folder/"Replays/Last game.lct"
    assert tape.is_file(),tape
    print("Campaign-free local recording",tape)
    card=check_card()
    print("Save snapshot",card)
    for name,path in [("live_tape",tape),("save_tape",card)]:
        message=drive(name,["--verify",path,"--step-batch",7],4)
        assert "matching observations" in message
    menu=instance.Instance("live",index=61,keys={"jobs":"1"},width=1280,height=720)
    try:
        # Keep the profile and the recordings, return to the main menu.
        menu.start(reuse_profile=True)
        b=menu.bridge
        time.sleep(.8)
        def message(name,n=-1):
            extra=f",{n}" if n>=0 else ""
            _code(menu,f'imGUI.receiveMessage(IMMessage("{name}"{extra}));')
            time.sleep(.5)
        assert menu.capture(str(out/"home.png"))
        message("Load game")
        assert menu.capture(str(out/"load.png"))
        message("browse_films")
        print("Replays",_probe(menu,"LichFilmCount(false)"))
        assert _probe(menu,"films_open")=="true"
        assert menu.capture(str(out/"library.png"))
        message("watch_film",0)
        b.wait(lambda:b.status()["level_loaded"] and b.status()["game_time"]>1,40,what="watch")
        time.sleep(.15)
        assert menu.capture(str(out/"watch.png"))
        b.wait(lambda:not b.status()["level_loaded"],30,what="automatic return")
        time.sleep(.6)
        mt=(Path(menu.dir)/"console.log").read_text(errors="replace")
        assert "matching observations" in mt, mt[-1400:]
        assert _probe(menu,"films_open")=="true"
        assert check_card()==card
        original = tape.read_bytes()
        if paused:
            # Close a different recording early. Menu viewers used to keep
            # the old replay's session alive and reject every later watch.
            assert int(_probe(menu, "LichFilmCount(false)")) >= 2
            message("watch_film", 1)
            b.wait(lambda: b.status()["level_loaded"] and b.status()["game_time"] > .5,
                   45, what="watch save")
            assert b.call("key", key="escape")["ok"]
            time.sleep(.2)
            assert b.status()["level_loaded"], "Escape bypassed the confirmation"
            assert b.call("key", key="return")["ok"]
            b.wait(lambda: not b.status()["level_loaded"], 35, what="leave replay")
            time.sleep(.6)
            assert _probe(menu, "films_open") == "true"
            message("watch_film", 0)
            b.wait(lambda: b.status()["level_loaded"] and b.status()["game_time"] > 1,
                   45, what="second viewing")
            assert b.call("key", key="k")["ok"]
            time.sleep(.25)
            frozen = b.status()["game_time"]
            time.sleep(.25)
            assert frozen == b.status()["game_time"]
            assert menu.capture(str(out / "takeover.png"))
            assert b.call("key", key="t")["ok"]
            b.wait(lambda: b.status()["game_time"] > frozen + .4, 30, what="live play")
            assert "from paused replay" in (Path(menu.dir) / "console.log").read_text(errors="replace")
        else:
            message("play_film",0)
            b.wait(lambda:b.status()["level_loaded"] and b.status()["game_time"]>7.7,35,what="takeover")
        assert not scenarios.script_errors(menu)
        assert b.call("key",key="w")["ok"]
        time.sleep(.45)
    finally:
        menu.stop()
    assert original == tape.read_bytes()
    assert check_card() == card
    branch,=list(tape.parent.glob("Branch *.lct"))
    print("Branched",branch)
    assert "matching observations" in drive("branch-tape",["--verify",branch,"--step-batch",5],0)
    print("Verified local game, card snapshot, in-process playback and takeover.")

if __name__=="__main__":
    if {n for _,n in socket.if_nameindex()}!={"lo"}:
        raise SystemExit("Requires a network namespace with only loopback enabled.")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--paused", action="store_true",
                        help="use the paused playback controls to take over")
    args = parser.parse_args()
    root=Path(tempfile.mkdtemp(dir=PROJECT/"target",prefix="library-"))
    pin_client(root)
    instance.RUN_DIR=str(root)
    print("Library test",root,flush=True)
    exercise(root, args.paused)
