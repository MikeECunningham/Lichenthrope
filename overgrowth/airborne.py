"""Compare real Red Hills Survival movement each simulation tick using the test bridge."""
import argparse
import json
import math
import os
from pathlib import Path
import shutil
import sys
import tempfile
import time

import sdk

PROJECT = Path(__file__).resolve().parents[1]
FORK = sdk.reference().resolve()
BUILD = Path(os.environ.get("OVERDONE_BUILD", FORK / "Build")).resolve()
OUTPUT = PROJECT / "target" / "airborne"
sys.path.insert(0, str(FORK / "Tools"))
from ogmp import instance
from ogmp.campaign_scaling_suite import RENDER_KEYS
from ogmp.mode_settings_suite import _code, SANDBOX_MAP
from ogmp.newcampaign_local_suite import _ready
from ogmp.scenarios import script_errors

# Instrument the unchanged game scripts in an isolated work directory. Capture
# on simulation updates so that frame rate and bridge polling cannot alias a flip.
PROBE = """
    if(this_mo.controlled && air_trace > 0){
        vec3 v = this_mo.velocity;
        vec3 p = this_mo.position;
        level.SendMessage("air_sample "+air_trace+" "+v.x+" "+v.y+" "+v.z+
            " "+p.x+" "+p.y+" "+p.z+" "+flip_info.flip_progress+
            " "+flip_info.flip_angle+" "+flip_info.flip_tuck+" "+int(on_ground ? 1 : 0)+
            " "+int(jump_info.hit_wall ? 1 : 0)+" "+int(ledge_info.on_ledge ? 1 : 0)+
            " "+state+" "+ts.frames());
        --air_trace;
    }
"""

def instrument(work):
    data = work / "Data"
    data.mkdir()
    for item in (FORK / "Data").iterdir():
        if item.name != "Scripts":
            (data / item.name).symlink_to(item)
    shutil.copytree(FORK / "Data/Scripts", data / "Scripts")
    char = data / "Scripts/aschar.as"
    original = char.read_text()
    assert original.count("    UpdateState(ts);") == 1
    char.write_text(original.replace("void Update(int num_frames)",
        "int air_trace = 0;\nint air_case = 0;\nvoid Update(int num_frames)").replace(
        "    UpdateState(ts);", "    UpdateState(ts);"+PROBE))
    # Drive the original input queries at specified ticks for reproducible
    # press/release timing. Keep the actual state machine, collisions and pose.
    player = data / "Scripts/playercontrol.as"
    script = player.read_text()
    for query, answer in {
        "WantsToFlip": "air_case != 0 && air_trace == 80",
        "WantsToAccelerateJump": "air_case != 2 || air_trace > 80",
    }.items():
        marker = "bool " + query + "() {"
        assert script.count(marker) == 1, marker
        script = script.replace(marker, marker + "\n    if(air_trace > 0 && air_case < 3) return " + answer + ";")
    for marker, answer in {
        "vec3 GetTargetVelocity() {": "air_trace > 168 ? vec3(0,0,-1) : vec3(0)",
        "bool WantsToJump() {": "air_trace <= 170 && air_trace > 155",
        "bool WantsToAccelerateJump() {": "true",
        "bool WantsToFlip() {": "air_trace == 150",
    }.items():
        assert script.count(marker) == 1
        script = script.replace(marker, marker + "\n    if(air_trace > 0 && air_case == 4) return " + answer + ";")
    for marker, answer in {
        "vec3 GetTargetVelocity() {": "(air_case == 5 && air_trace > 36) ? vec3(0.3,0,0.4) : vec3(0)",
        "bool WantsToAccelerateJump() {": "true",
        "bool WantsToFlip() {": "air_case == 7 ? air_trace == 128 : (air_trace == 80 || (air_case == 6 && air_trace == 26))",
    }.items():
        assert script.count(marker) == 1
        script = script.replace(marker, marker + "\n    if(air_trace > 0 && air_case >= 5) return " + answer + ";")
    player.write_text(script)


def collect(bridge, count):
    rows = []
    def samples():
        for msg in bridge.call("level_messages", prefix="air_sample ")["messages"]:
            rows.append(list(map(float, msg.split()[1:])))
        return len(rows) >= count
    bridge.wait(samples, 8, step=.10, what=f"{count} movement samples")
    return rows


def capture(host, actor, case, start):
    x, y, z = start
    bridge = host.bridge
    bridge.call("level_messages")
    _code(host, "UnTether();Recover();SetState(_movement_state);"
          f"this_mo.position=vec3({x},{y+16},{z});last_col_pos=this_mo.position;"
          "SetOnGround(false);flip_info.EndFlip();"
          "jump_info.StartFall();jump_info.follow_jump_path=false;"
          "jump_info.jetpack_fuel=p_jump_fuel;jump_info.down_jetpack_fuel=p_jump_fuel*0.5f;"
          f"this_mo.velocity=vec3(8,7,-3);air_case={case};air_trace=96;", actor)
    return collect(bridge, 96)


def landing(host, actor, start):
    x, y, z = start
    host.bridge.call("level_messages")
    _code(host, "UnTether();Recover();SetState(_movement_state);"
          f"this_mo.position=vec3({x},{y+3},{z});last_col_pos=this_mo.position;"
          "SetOnGround(false);flip_info.EndFlip();jump_info.StartFall();"
          "jump_info.follow_jump_path=false;jump_info.down_jetpack_fuel=0;"
          "this_mo.velocity=vec3(0,0,-4);air_case=7;air_trace=136;", actor)
    return collect(host.bridge, 136)


def windup(host, actor):
    # Release direction two frames into the 40 ms takeoff anticipation.
    x, y, z = actor["pos"]
    _code(host, f"this_mo.position=vec3({x},{y+.25},{z});last_col_pos=this_mo.position;"
          "this_mo.velocity=vec3(0);flip_info.EndFlip();jump_info.StartFall();"
          "SetOnGround(false);FixDiscontinuity();", actor["id"])
    time.sleep(.65)
    host.bridge.call("level_messages")
    _code(host, "air_case=4;air_trace=210;", actor["id"])
    return collect(host.bridge, 210)


def running_flip(host, actor):
    # Through normal controller bindings on the map floor. Let the body start
    # moving before takeoff. Release movement once airborne, then press crouch.
    bridge = host.bridge
    bridge.call("level_messages")
    bridge.hold(up=1.)
    try:
        time.sleep(.33)
        _code(host, "air_case=3;air_trace=144;", actor)
        bridge.hold(jump=1.)
        bridge.wait(lambda: bridge.me()["vel"][1] > 3, 2, step=.015, what="takeoff")
        bridge.release("up")
        bridge.hold(steps=20, crouch=1.)
        rows = collect(bridge, 144)
    finally:
        bridge.release_all()
    return rows


def run(reference, work):
    name = "original" if reference else "rust"
    os.environ["OGMP_WORKDIR"] = str(work)
    os.environ["OGMP_EXE"] = str(BUILD / "OvergrowthOnline.bin.x86_64" if reference
                                else os.getenv("LICH_TEST_CLIENT", PROJECT / "target/release/lichenthrope-client"))
    host = instance.Instance(name, index=int(reference), width=640, height=360,
                            keys={**RENDER_KEYS, "mp_port": str(29135+int(reference))})
    try:
        host.start()
        _code(host, 'LobbyBeginHost();')
        _code(host, f'LobbySetSelection("survival","","{SANDBOX_MAP}",false);'
                    'LobbySetModeSetting("progression",1);LobbySetModeSetting("progression_free_buffs",1);'
                    'LobbySetModeSetting("survival_seed",1204377605);LobbyStart();')
        _ready(host, SANDBOX_MAP)
        time.sleep(.75)
        actor = host.bridge.me()
        start = [round(v) for v in actor["pos"]]
        print(name, actor["id"], start, flush=True)
        live = running_flip(host, actor["id"])
        (OUTPUT / (name+"-live.json")).write_text(json.dumps(live, indent=1)+"\n")
        during = [r for r in live if 0 < r[7] < 1]
        assert len(during) >= 46, "crouch did not produce a full flip"
        assert all(r[10:13] == [0,0,0] for r in during)
        planar = [math.hypot(r[1],r[3]) for r in during]
        print(name, "running flip speed", min(planar), max(planar), flush=True)
        assert min(planar) > 4 and max(planar) - min(planar) < .001
        early = windup(host, actor)
        (OUTPUT / (name+"-windup.json")).write_text(json.dumps(early, indent=1)+"\n")
        # The reference discards its running speed if the direction is
        # released during pre_jump. A tuck after takeoff is a different case.
        lift = next(i for i,r in enumerate(early) if i > 40 and not r[10])
        flip_speeds = [math.hypot(r[1],r[3]) for r in early if 0 < r[7] < 1]
        before = math.hypot(early[lift-1][1],early[lift-1][3])
        after = math.hypot(early[lift][1],early[lift][3])
        print(name, "released during windup", before, "->", after, flush=True)
        assert 42 < lift < 55 and before > 4.0 and len(flip_speeds) >= 46
        assert after < .01 and max(flip_speeds) < .01
        traces = {}
        for case, label in ((0,"jump"), (1,"flip"), (2,"release"), (5,"steer"), (6,"chain")):
            rows = capture(host, actor["id"], case, start)
            traces[label] = rows
            print(name, label, "final velocity", rows[-1][1:4], flush=True)
        floor = landing(host, actor["id"], start)
        (OUTPUT / (name+"-landing.json")).write_text(json.dumps(floor, indent=1)+"\n")
        landed = next(i for i,r in enumerate(floor) if r[10])
        print(name, "first landing", landed, floor[landed][4:7], flush=True)
        assert landed > 60 and max(row[7] for row in floor[:landed]) >= 1
        assert all(row[3] == -4 for row in floor[:landed-1])
        assert not script_errors(host), script_errors(host)
        if not reference:
            log = host.log()
            for script, count in (("aschar",10), ("aircontrols",5), ("fliproll",9)):
                assert f"Rust traversal {script}.as bound {count}" in log, script
            assert "Rust player playercontrol.as bound 10" in log
        (OUTPUT / (name+".json")).write_text(json.dumps(traces, indent=1)+"\n")
        return traces
    finally:
        host.stop()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reuse-reference", action="store_true")
    args = parser.parse_args()
    OUTPUT.mkdir(parents=True, exist_ok=True)
    instance.RUN_DIR = str(OUTPUT)
    instance.BASE_PORT = 44150
    with tempfile.TemporaryDirectory(dir=OUTPUT) as directory:
        work = Path(directory)
        instrument(work)
        control = json.loads((OUTPUT / "original.json").read_text()) if args.reuse_reference else run(True, work)
        rust = run(False, work)
    ground = [json.loads((OUTPUT / (name+"-landing.json")).read_text()) for name in ("original","rust")]
    touched = [next(i for i,r in enumerate(rows) if r[10]) for rows in ground]
    assert touched[0] == touched[1], touched
    for i in range(touched[0]+1):
        a,b = ground[0][i],ground[1][i]
        assert all(math.isclose(x,y,abs_tol=.00005) for x,y in zip(a,b)), (i,a,b)
    for case, rows in rust.items():
        assert len(rows) == len(control[case]) == 96
        assert (max(row[7] for row in rows) > .95) == (case != "jump")
        for i, (row, native) in enumerate(zip(rows, control[case])):
            assert row[0] == 96-i and row[10:13] == [0,0,0], (case, i, row)
            assert all(math.isclose(x,y,abs_tol=.00005) for x,y in zip(row,native)), (case,i,row,native)
            if case != "steer":
                assert row[1] == 8 and row[3] == -3, (case, i, row)
    assert rust["steer"][59][1] > 8 and rust["steer"][59][3] > -3
    assert rust["steer"][59][1:4:2] == rust["steer"][-1][1:4:2]
    assert rust["chain"][69][7] > 1 and 0 < rust["chain"][70][7] < .1
    assert [row[1:7] for row in rust["jump"]] == [row[1:7] for row in rust["flip"]]
    assert rust["release"][-1][5] < rust["flip"][-1][5]
    print(f"All {sum(map(len, rust.values()))} airborne samples match.")

if __name__ == "__main__":
    main()
