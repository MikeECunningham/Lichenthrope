"""Round trip an actual autosave, watch it from the main menu, and play on."""
import argparse
from pathlib import Path
import json
import socket
import tempfile
import time
from replay import pin_client, PROJECT, drive, instance, scenarios
from ogmp.mode_settings_suite import _code, _probe


def load_slot(folder, original):
    """Exercise the real save-card path independently of Watch and Take over."""
    menu = instance.Instance("live", index=61, keys={"jobs": "1"})
    cards = folder / "Data/SessionSaves"
    before = original.read_bytes()
    saved_tick = json.loads((cards / "slot50001.json").read_bytes())["timeline"]["ticks"]
    try:
        menu.start(reuse_profile=True)
        log = Path(menu.dir) / "console.log"

        def wait_for_control(tick):
            marker = f"Control returned at tick {tick}"
            menu.bridge.wait(lambda: marker in log.read_text(errors="replace"),
                             160, what=marker)
            menu.bridge.wait(lambda: menu.bridge.status()["level_loaded"] and
                             menu.bridge.status()["game_time"] > tick / 120 + .25,
                             45, what="live input after loading the card")

        # A broken or swapped recording must not open a freshly generated
        # world or disturb a running session.
        original.write_bytes(before[:16])
        try:
            assert _probe(menu, "SessionLoad(50001)") == "false"
            assert not menu.bridge.status()["level_loaded"]
        finally:
            original.write_bytes(before)
        assert _probe(menu, "SessionLoad(50001)") == "true"
        wait_for_control(saved_tick)
        assert menu.bridge.call("key", key="w")["ok"]
        assert _probe(menu, "SessionSaveNew()", "level") == "1"
        next_card = cards / "slot1.json"
        menu.bridge.wait(next_card.is_file, 35, what="save after resume")
        entry = json.loads(next_card.read_bytes())
        tick = entry["timeline"]["ticks"]
        assert tick > saved_tick
        next_tape = cards / f"slot1-{entry['image_id']}.lct"
        assert next_tape.is_file()
        assert _probe(menu, "SessionLoad(1)", "level") == "true"
        wait_for_control(tick)
        assert not scenarios.script_errors(menu)
    finally:
        menu.stop()
    assert original.read_bytes() == before
    assert "matching observations" in drive("resaved", ["--verify", next_tape, "--step-batch", 7], 0)
    print("Loaded from menu, saved again and reloaded in play at ticks", saved_tick, tick)


def exercise(out, paused=False, slot=False):
    level="Data/Levels/fight_test.xml"
    record=instance.Instance("live",index=61,keys={"jobs":"1"},level=level,extra_args="--seed 157")
    folder=Path(record.writedir)
    try:
        record.start()
        b=record.bridge
        b.wait(lambda:b.status()["level_loaded"] and b.status()["game_time"]>1,50,what="game")
        assert b.call("key",key="w")["ok"]
        if not slot:
            # Exercise real consecutive saves and keep the newer one for Continue.
            current = folder / "Data/SessionSaves/slot0.json"
            for _ in range(2):
                previous = current.read_bytes() if current.is_file() else None
                b.call("exec", target="level", code="SessionAutosave();")
                b.wait(lambda:current.is_file() and current.read_bytes()!=previous, 20, what="autosave")
                time.sleep(.25)
        b.wait(lambda:b.status()["game_time"]>6,30,what="checkpoint")
        b.call("exec",target="level",code="SessionSave(50001);")
        time.sleep(.5)
        assert not scenarios.script_errors(record)
    finally:
        record.stop()
    def check_card():
        card=folder/"Data/SessionSaves/slot50001.json"
        entry=json.loads(card.read_text())
        assert entry["timeline"]["ticks"]>=600,entry.keys()
        path=card.with_name(f"slot50001-{entry['image_id']}.lct")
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
    if slot:
        return load_slot(folder, card)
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
        assert _probe(menu, "save_slots.length() == 1 && save_slots[0] == 50001") == "true"
        # Exercise the archive manager independently of network availability.
        # Another link with the same contents must not delete an ordinary slot.
        last = tape.with_name("Last linked game.lct")
        last.write_bytes(card.read_bytes())
        def labels():
            return [_probe(menu, f"LichFilmLabel({i},0)") for i in range(int(_probe(menu,"LichFilmCount(false)")))]
        message("autosaves")
        rows = labels()
        for title in ["Last local game","Last multiplayer game","Checkpoint","Continue"]:
            assert title in rows, rows
        assert menu.capture(str(out/"autosaves.png"))
        index=rows.index("Last multiplayer game")
        message("delete_auto",index)
        assert menu.capture(str(out/"delete_auto.png"))
        message("cancel_save")
        assert last.is_file()
        message("delete_auto",index)
        message("confirm_delete")
        assert not last.exists() and card.is_file() and tape.is_file()
        assert "Last multiplayer game" not in labels()
        current_bytes=current.read_bytes()
        message("keep_auto",labels().index("Checkpoint"))
        earlier = json.loads((current.parent/"slot1.json").read_bytes())
        assert earlier["timeline"]["ticks"] < json.loads(current_bytes)["timeline"]["ticks"]
        assert (current.parent/f"slot1-{earlier['image_id']}.lct").is_file()
        original_full=tape.read_bytes()
        message("keep_auto",labels().index("Last local game"))
        assert not tape.exists()
        permanent=json.loads((current.parent/"slot2.json").read_bytes())
        assert permanent["timeline"]["ticks"]>earlier["timeline"]["ticks"]
        tape=current.parent/f"slot2-{permanent['image_id']}.lct"
        assert tape.read_bytes()==original_full
        message("save_back")
        message("keep_current")
        assert current.read_bytes()==current_bytes
        assert (current.parent/"slot3.json").read_bytes()==current_bytes
        assert menu.capture(str(out/"kept.png"))
        message("choose_save_card",2)
        assert _probe(menu,"kept_run && films_open")=="true"
        assert labels()==["Slot 2"]
        assert menu.capture(str(out/"run.png"))
        message("save_back")
        message("save_extra")
        count = int(_probe(menu, "LichFilmCount(false)"))
        assert "Slot 50001" in [_probe(menu, f"LichFilmLabel({i},0)") for i in range(count)]
        print("Replays", count)
        assert _probe(menu,"films_open")=="true"
        assert menu.capture(str(out/"library.png"))
        message("watch_film",labels().index("Slot 2"))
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
            message("watch_film", labels().index("Slot 50001"))
            b.wait(lambda: b.status()["level_loaded"] and b.status()["game_time"] > .5,
                   45, what="watch save")
            assert b.call("key", key="escape")["ok"]
            time.sleep(.2)
            assert b.status()["level_loaded"], "Escape bypassed the confirmation"
            assert b.call("key", key="return")["ok"]
            b.wait(lambda: not b.status()["level_loaded"], 35, what="leave replay")
            time.sleep(.6)
            assert _probe(menu, "films_open") == "true"
            message("watch_film", labels().index("Slot 2"))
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
            message("play_film",labels().index("Slot 2"))
            b.wait(lambda:b.status()["level_loaded"] and b.status()["game_time"]>7.7,35,what="takeover")
        assert not scenarios.script_errors(menu)
        assert b.call("key",key="w")["ok"]
        time.sleep(.45)
    finally:
        menu.stop()
    assert original == tape.read_bytes()
    assert check_card() == card
    branch,=list((folder/"Replays").glob("Branch *.lct"))
    print("Branched",branch)
    assert "matching observations" in drive("branch-tape",["--verify",branch,"--step-batch",5],0)
    print("Verified local game, card snapshot, in-process playback and takeover.")

if __name__=="__main__":
    if {n for _,n in socket.if_nameindex()}!={"lo"}:
        raise SystemExit("Requires a network namespace with only loopback enabled.")
    parser = argparse.ArgumentParser(description=__doc__)
    path = parser.add_mutually_exclusive_group()
    path.add_argument("--paused", action="store_true",
                        help="use the paused playback controls to take over")
    path.add_argument("--slot", action="store_true",
                      help="load a standalone save card and save again while playing")
    args = parser.parse_args()
    root=Path(tempfile.mkdtemp(dir=PROJECT/"target",prefix="library-"))
    pin_client(root)
    instance.RUN_DIR=str(root)
    print("Library test",root,flush=True)
    exercise(root, args.paused, args.slot)
