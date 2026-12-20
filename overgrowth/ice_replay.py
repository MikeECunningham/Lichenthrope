"""Run a real Ice Cliff Landing fall, checkpoint retry and deterministic replay.

Use a private network namespace. Only the temporary test mod is changed.
The fixture moves one character through the authored checkpoints and out
over the gap. Collision, death and the retry must all happen in game code.
"""
from pathlib import Path
import hashlib
import json
import math
import shutil
import socket
import tempfile

from replay import FORK, PROJECT, drive, instance, motion_commands, pin_client, point

LEVEL = "Data/Levels/og_story/08_Ice_Cliff_Landing.xml"
CAMPAIGN = "com-wolfire-overgrowth-campaign"
PROBE = """
int ice_probe = 0;
bool ice_seen_fall = false;
bool ice_seen_death = false;

void IceStart(vec3 at, float speed) {
    UnTether();
    Recover();
    SetState(_movement_state);
    this_mo.position = at;
    last_col_pos = at;
    SetOnGround(false);
    flip_info.EndFlip();
    jump_info.StartFall();
    jump_info.follow_jump_path = false;
    this_mo.velocity = vec3(0, speed, 0);
    FixDiscontinuity();
}

void IceSample(int frames) {
    if (!this_mo.controlled || frames <= 0) return;
    int old = ice_probe;
    ice_probe += frames;
    if (old < 360 && ice_probe >= 360) IceStart(vec3(78.9843f,12.102f,-3.17239f),0);
    if (old < 480 && ice_probe >= 480) IceStart(vec3(115.991f,38.4541f,-65.2755f),0);
    if (old < 600 && ice_probe >= 600) IceStart(vec3(135,33,-80),-18);
    if (ice_probe >= 600 && fall_death && !ice_seen_fall) {
        ice_seen_fall = true;
        Log(info,"Ice entered fall zone "+ice_probe);
    }
    if (ice_seen_fall && knocked_out != _awake && !ice_seen_death) {
        ice_seen_death = true;
        Log(info,"Ice incapacitated "+ice_probe);
    }
}
"""


def generated_geometry(folder):
    """Each instance builds the level in an independent, empty profile."""
    data = folder / "writedir/Data"
    base = data / "LevelNavmeshes/og_story/08_Ice_Cliff_Landing.nav"
    files = [data / "Temp/terrainlow.obj", *(base.with_name(f"{base.name}.{ext}")
                                            for ext in ("obj", "xml", "zip"))]
    # A prebuilt map can supply a valid cache. Compare the paths the
    # engine actually regenerated, including their presence in each run.
    return {p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in files if p.is_file()}


def exercise(out):
    mod = out / "session-rules"
    shutil.copytree(FORK / "test/mods/session-rules", mod)
    script = mod / "Data/Scripts/aschar.as"
    script.parent.mkdir(exist_ok=True)
    source = (FORK / "Data/Scripts/aschar.as").read_text()
    update = "void Update(int num_frames) {"
    assert source.count(update) == 1
    script.write_text(source.replace(update, PROBE + update + "\n    IceSample(num_frames);"))
    commands = out / "commands.json"
    keys = [c for c in motion_commands() if c["key"] == "skip_dialogue"]
    keys.append({"tick": 1130, "steps": 6, "key": "attack"})
    commands.write_text(json.dumps(keys))
    tape = out / "ice.lct"
    cache = ["--checkpoint-cache", out / "anchors", "--checkpoint-every", 240]
    geometry = None
    for case, workers, batch, args in [
        ("write", 2, 13, ["--record", tape, "--seed", 157, "--ticks", 1440,
                          "--campaign", CAMPAIGN, "--commands", commands, *cache]),
        ("seek", 4, 21, ["--verify", tape, "--seek", 740, *cache]),
        ("rollback", 0, 9, ["--verify", tape, "--rollback-check", "591:16:178"]),
    ]:
        result = drive(case, [*args, "--step-batch", batch, "--trace", out / f"{case}.trace"],
                       workers, LEVEL if case == "write" else "", [str(mod)])
        current = generated_geometry(out / case)
        if case == "write":
            geometry = current
            print("Generated map data", sorted(current), flush=True)
            for marker in ("Player entered checkpoint: 0", "Ice entered fall zone", "Ice incapacitated"):
                assert marker in result, marker
            assert "Recorded 1440 ticks" in result
            # The retry resets the avatar's script globals. Observe the
            # controlled character, not the held item beside it in the trace.
            observations = {}
            for line in (out / "write.trace").read_text().splitlines():
                tick, rows, *_ = json.loads(line)
                player, = [r for r in rows if r["codes"][1:3] == [0, 1]]
                observations[tick] = (player["codes"][0], player["codes"][6], point(player))
            actor, state, position = observations[840]
            assert state == 2 and position[1] < -5, (state, position)
            for tick in (1210, 1439):
                current, state, position = observations[tick]
                assert actor == current and state == 0 and math.dist(
                    position, (78.2, 10.7, -2.7)) < 1.5, (tick, state, position)
            print("Death, checkpoint retry and recovery verified", flush=True)
        else:
            assert geometry == current, (case, geometry, current)
            assert "matching observations" in result
            if case == "seek":
                assert "Restored tick 720." in result
            else:
                assert "Verified rollback restored" in result
        print(case, "passed", flush=True)


if __name__ == "__main__":
    if {name for _, name in socket.if_nameindex()} != {"lo"}:
        raise SystemExit("Start in an isolated network namespace with loopback up")
    output = Path(tempfile.mkdtemp(dir=PROJECT / "target", prefix="campaign-ice-"))
    print("Ice checks in", output, flush=True)
    pin_client(output)
    instance.RUN_DIR = str(output)
    exercise(output)
