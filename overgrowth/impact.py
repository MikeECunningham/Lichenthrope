"""Drop a live character mid-flight and follow the physical skeleton through impact."""
import argparse
import json
import math
import os
import tempfile
import time
from pathlib import Path

from airborne import (BUILD, PROJECT, PROBE, RENDER_KEYS, SANDBOX_MAP, _code,
                      _ready, collect, instance, instrument, script_errors)

OUT = PROJECT / "target/impact"
# Allow the jump animation and its physics bodies to catch up with the
# repositioned character before switching to the physical skeleton.
TRACE = """
    if (this_mo.controlled && air_case == 8 && air_trace > 0) {
        if (air_trace > 210) {
            vec3 now = this_mo.rigged_object().skeleton().GetCenterOfMass();
            // Begin the measured run immediately after a fresh physics pose.
            // Avoid starting from a stale pose while the bridge is polling.
            if (air_trace < 214 && now.x != impact_last_x) {
                this_mo.position = impact_start;
                last_col_pos = this_mo.position;
                this_mo.velocity = vec3(3,0,-2);
                FixDiscontinuity();
                air_trace = 210;
            } else {
                impact_last_x = now.x;
                if (air_trace > 211) --air_trace;
            }
        } else {
            if (air_trace == 180) {
                Ragdoll(_RGDL_LIMP);
                recovery_time = 4.0f;
            }
            vec3 centre = this_mo.rigged_object().skeleton().GetCenterOfMass();
            vec3 pos = this_mo.position;
            level.SendMessage("air_sample "+air_trace+" "+int(state == _ragdoll_state ? 1 : 0)
                              +" "+centre.x+" "+centre.y+" "+centre.z
                              +" "+pos.x+" "+pos.y+" "+pos.z+" "+ts.frames());
            --air_trace;
        }
    }
"""


def drop(work, name):
    reference = name != "rust"
    os.environ["OGMP_WORKDIR"] = str(work)
    os.environ["OGMP_EXE"] = str(BUILD / "OvergrowthOnline.bin.x86_64" if reference
                                else os.getenv("LICH_TEST_CLIENT", PROJECT / "target/release/lichenthrope-client"))
    host = instance.Instance(name, index=int(reference), width=640, height=360,
                             keys={**RENDER_KEYS, "mp_port": str(29143 + int(reference))})
    try:
        host.start()
        _code(host, "LobbyBeginHost();")
        _code(host, f'LobbySetSelection("survival","","{SANDBOX_MAP}",false);'
                    'LobbySetModeSetting("survival_seed",1204377605);LobbyStart();')
        _ready(host, SANDBOX_MAP)
        time.sleep(.75)
        actor = host.bridge.me()
        x, y, z = [round(v) for v in actor["pos"]]
        host.bridge.call("level_messages")
        _code(host, "UnTether();Recover();SetState(_movement_state);invincible=true;"
              f"this_mo.position=vec3({x},{y+4},{z});last_col_pos=this_mo.position;"
              "this_mo.velocity=vec3(3,0,-2);SetOnGround(false);flip_info.EndFlip();"
              "jump_info.StartFall();jump_info.follow_jump_path=false;"
              "jump_info.down_jetpack_fuel=0;FixDiscontinuity();impact_start=this_mo.position;air_case=8;air_trace=225;", actor["id"])
        samples = collect(host.bridge, 210)
        (OUT / (name + ".json")).write_text(json.dumps(samples, indent=1) + "\n")
        assert not script_errors(host), script_errors(host)
        assert len(samples) == 210
        for i, row in enumerate(samples):
            assert row[0] == 210-i and all(map(math.isfinite, row)), (name,i,row)
        print(name, "physical skeleton", samples[30], samples[120], samples[-1], flush=True)
        return samples
    finally:
        host.stop()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--steady", action="store_true",
                        help="isolate flight by avoiding a second camera-dependent character reset")
    options = parser.parse_args()
    # The usual probe also tests teleport recovery. Original Overgrowth runs
    # an extra Update(1) in PreDraw after FixDiscontinuity. Its sample index
    # depends on frame cadence. Keep the initial recovery in both cases.
    trace = TRACE.replace("FixDiscontinuity();", "") if options.steady else TRACE
    OUT.mkdir(parents=True, exist_ok=True)
    instance.RUN_DIR = str(OUT)
    instance.BASE_PORT = 44290
    with tempfile.TemporaryDirectory(dir=OUT) as directory:
        work = Path(directory)
        instrument(work)
        script = work / "Data/Scripts/aschar.as"
        script.write_text(script.read_text().replace(PROBE, trace).replace(
            "int air_trace = 0;", "vec3 impact_start; float impact_last_x; int air_trace = 0;"))
        samples = {name: drop(work, name) for name in ("control", "original", "rust")}

    # The live renderer updates animation on alternating ticks. Two fresh
    # native runs can hand off different poses to the ragdoll. Check physical
    # outcomes through landing and report run-to-run separation separately.
    for name, rows in samples.items():
        assert all(s[1] == 1 for s in rows[30:]), name
        assert rows[30][3] - rows[-1][3] > 2, name
        assert all(math.dist(s[2:5],s[5:8]) < 1.5 for s in rows[30:]), name
        assert all(math.dist(a[2:5], b[2:5]) < .5 for a,b in zip(rows[30:],rows[31:])), name
    if options.steady:
        root_delta = max(math.dist(a[5:8], b[5:8]) for a, b in
                         zip(samples["original"][:31], samples["rust"][:31]))
        print(f"Animated root separation in metres {root_delta:.5f}")
        assert root_delta < .0001, root_delta

    def separation(a, b, start, stop):
        return max(math.dist(x[2:5],y[2:5]) for x,y in
                   zip(samples[a][start:stop],samples[b][start:stop]))
    for part, start, end, allowance in [("flight",30,105,.2),("landing",105,210,.6)]:
        variation = separation("control","original",start,end)
        delta = separation("rust","original",start,end)
        print(f"{part} maximum separation in metres, native runs {variation:.4f}, Rust vs original {delta:.4f}")
        assert delta < variation + allowance, part


if __name__ == "__main__":
    main()
