"""Check a live ragdoll from launch to recovery, including mid-fall rewinds.

The wall-clock comparison in impact.py intentionally drives Overdone using the
editor bridge. Here the launch and handoff to Bullet run inside the fixed tick.
Use an isolated network namespace. The test mod lives in a fresh profile.
"""
import json
import math
import re
import shutil
import socket
import tempfile
from pathlib import Path

from match_replay import LEVEL
from replay import FORK, PROJECT, drive, instance, pin_client

DROP = """
    if (this_mo.controlled) {
        ++impact_step;
        if (impact_step == 124) {
            UnTether();
            Recover();
            SetState(_movement_state);
            invincible = true;
            this_mo.position += vec3(0, 4, 0);
            last_col_pos = this_mo.position;
            this_mo.velocity = vec3(3, 0, -2);
            SetOnGround(false);
            flip_info.EndFlip();
            jump_info.StartFall();
            jump_info.follow_jump_path = false;
            jump_info.down_jetpack_fuel = 0;
            FixDiscontinuity();
        }
        if (impact_step == 160) {
            Ragdoll(_RGDL_LIMP);
            recovery_time = 1.6f;
        }
        if (impact_step % 8 == 0) {
            vec3 centre = this_mo.rigged_object().skeleton().GetCenterOfMass();
            Log(info, "Drop probe "+impact_step+" "+int(state == _ragdoll_state ? 1 : 0)
                +" "+centre.x+" "+centre.y+" "+centre.z+" "+this_mo.position.y);
        }
    }
"""


def samples(profile):
    # The combined console is buffered independently of checkpoint diagnostics.
    # The game log keeps each script line intact, even while a snapshot is saved.
    text = (profile / "writedir/logfile.txt").read_text(errors="replace")
    rows = {}
    for row in re.findall(r"Drop probe ([^\n\x1b]+)", text):
        step, *state = row.split()
        rows[int(step)] = tuple(map(float, state))
    assert rows and all(len(row) == 5 and all(map(math.isfinite, row)) for row in rows.values())
    return rows


def record(out):
    mod = out / "drop"
    shutil.copytree(FORK / "test/mods/session-rules", mod)
    char = mod / "Data/Scripts/aschar.as"
    char.parent.mkdir(exist_ok=True)
    source = (FORK / "Data/Scripts/aschar.as").read_text()
    function = "void Update(int num_frames)"
    update = "    UpdateState(ts);"
    assert source.count(function) == source.count(update) == 1
    char.write_text(source.replace(function, "int impact_step = 0;\n" + function)
                    .replace(update, update + DROP))
    tape = out / "fall.lct"
    inputs = out / "idle.json"
    inputs.write_text(json.dumps([]))
    checkpoints = ["--checkpoint-every", 48, "--checkpoint-cache", out / "anchors"]
    log = drive("record", ["--record", tape, "--match", "survival", "--bots", 0,
                           "--commands", inputs, "--ticks", 576, "--seed", 157,
                           "--step-batch", 9, *checkpoints], 2, LEVEL, [str(mod)])
    assert "Recorded 576 ticks" in log
    rows = samples(out / "record")
    assert rows[120][0] == rows[152][0] == rows[560][0] == 0
    assert rows[160][0] == rows[288][0] == 1
    assert rows[160][2] > max(rows[120][2], rows[288][2]) + 2, rows[160]
    print("Dropped", rows[160], "landed", rows[288], "recovered", rows[560], flush=True)
    return tape, mod, rows, checkpoints


def run(out):
    tape, mod, rows, checkpoints = record(out)
    for tick in (144, 192, 288, 480, None):
        args = ["--verify", tape, "--step-batch", 23 if tick else 13]
        if tick:
            args.extend(["--seek", tick + 1, *checkpoints])
        else:
            args.extend(["--rollback-check", "112:22:37"])
        name = f"seek-{tick}" if tick else "rewind"
        log = drive(name, args, 4 if tick else 0, mods=[str(mod)])
        assert "matching observations" in log
        assert (f"Restored tick {tick}." if tick else "Verified rollback restored") in log
        # Rollback may also log uncommitted poses. Compare the committed pass.
        restored = samples(out / name)
        assert restored[560] == rows[560]
        if tick:
            for i, row in rows.items():
                if i > tick:
                    assert restored[i] == row, (tick, i, restored[i], row)
        print(f"Restored at {tick}" if tick else "Rollback passed", flush=True)


if __name__ == "__main__":
    if {name for _, name in socket.if_nameindex()} != {"lo"}:
        raise SystemExit("Start in an isolated network namespace with loopback up")
    output = Path(tempfile.mkdtemp(dir=PROJECT / "target", prefix="impact-replay-"))
    pin_client(output)
    instance.RUN_DIR = str(output)
    print("Test directory", output, flush=True)
    run(output)
