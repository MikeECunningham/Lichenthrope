"""Exercise the shipped menu and campaign with real SDL + GL in a hidden window."""
import math
import os
from pathlib import Path
import sys
import time

import sdk

PROJECT = Path(__file__).resolve().parents[1]
FORK = sdk.reference().resolve()
GAME = (Path(sys.argv[1]) if len(sys.argv) > 1 else PROJECT / "target/debug/lichenthrope-client").resolve()
OUTPUT = PROJECT / "target" / "campaign-test"
sys.path.insert(0, str(FORK / "Tools"))
os.environ["OGMP_EXE"] = str(GAME)
os.environ["OGMP_WORKDIR"] = str(FORK)
from ogmp import instance, scenarios

instance.RUN_DIR = str(OUTPUT)
session = instance.Instance("landing", index=72, width=1280, height=720,
                            keys={"frame_timers": "1", "frame_timers_cpu": "0",
                                  "jobs": "3", "pose_jobs": "1"})
try:
    session.start()
    bridge = session.bridge
    time.sleep(2)
    def capture(name):
        dest = OUTPUT / (name + ".png")
        dest.unlink(missing_ok=True)
        assert session.capture(str(dest)), f"{name} screenshot failed"

    capture("menu")
    # Use the real VM and calling convention, including the hidden string
    # result pointer and incoming handles owned by multiple actions.
    bridge.call("exec", target="menu", code="""
        IMMessage@ m = IMMessage("travel", "first string over the inline capacity");
        IMMessage@ n = IMMessage("steps", int(17));
        IMMessage@ z = IMMessage("offset", -3.5f);
        m.addInt(-7);
        m.addFloat(12.25f);
        m.addString("last");
        CItem@ actions = CItem();
        bool ok = !actions.isActive();
        actions.setMessages(m, m, n, n, z, m);
        actions.setMessages(m, null, null, z, null, null);
        ok = ok && actions.isActive() && actions.getMessage() is m
             && actions.getMessageOnSelect() is m;
        actions.setMessage(null);
        actions.setMessageOnSelect(null);
        @m = null;
        @n = null;
        @z = null;
        IMMessage@ survivor = actions.getMessageDown();
        ok = ok && actions.getMessage() is null && actions.getMessageOnSelect() is null
            && actions.getMessageLeft().getInt(0) == 17
            && actions.getMessageRight().getFloat(0) == -3.5f
            && actions.getMessageRight() is actions.getMessageUp();
        @actions = null;
        ok = ok && survivor.numStrings() == 2 && survivor.numInts() == 1
            && survivor.numFloats() == 1 && survivor.getFloat(0) == 12.25f
            && survivor.getInt(0) == -7 && survivor.getString(0) == "first string over the inline capacity"
            && survivor.getString(1) == "last" && survivor.getString(-1) == ""
            && survivor.getFloat(-2) == 0 && survivor.getInt(-1) == 0 && survivor.getString(2) == "";
        Log(info, ok ? "Controller actions verified" : "Controller actions failed");
    """)
    bridge.call("load_level", path="Data/Levels/og_story/01_Slaver_Camp_Landing.xml")
    # The first RPC can wait on synchronous terrain and character loading.
    bridge.wait(lambda: bridge.call("status", timeout=140).get("level_loaded"),
                140, what="Slaver Camp Landing")
    time.sleep(2)
    bridge.call("perf", cpu_zones=True)
    for _ in range(6):
        bridge.hold(steps=10, skip_dialogue=1.0)
        time.sleep(.55)

    def player():
        return next(c for c in bridge.state() if c["controlled"])

    print("Characters", len(bridge.state()), "player", player()["id"], flush=True)
    capture("landing")
    before = player()["pos"]
    bridge.hold(steps=165, up=1.0)
    time.sleep(.43)
    takeoff = player()["pos"]
    bridge.hold(steps=30, jump=1.0)
    time.sleep(.32)
    capture("jump")
    after = player()["pos"]
    print("Moved", before, "to", after, flush=True)
    assert math.dist(before[::2], after[::2]) > .5, "player did not move forward"
    assert after[1] > takeoff[1] + 0.35, "player did not jump"
    errors = scenarios.script_errors(session)
    assert not errors, errors
    perf = bridge.call("perf")
    print("Workers", perf["workers"], "thread affinity violations", perf["job_violations"])
    assert not perf["job_violations"], "a worker called a main-thread API"
    paths = {row["path"] for row in perf["zones"] if row["calls"] > 0}
    print("Active profiling zones", len(paths))
    for name in ("Bullet world update", "Character poses", "Looping through all particles"):
        assert any(name in path for path in paths), (name, sorted(paths)[:20])
    bridge.call("perf", cpu_zones=False)
    bridge.release_all()
    time.sleep(1)
finally:
    session.stop()
assert session.process.returncode == 0, f"game exited with {session.process.returncode}"
assert "Controller actions verified" in session.log(), "controller message ownership test failed"
print("Clean shutdown", OUTPUT)
