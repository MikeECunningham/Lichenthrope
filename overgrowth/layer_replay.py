"""Exercise an animation script growing the layer vector during LayerRemoved.

Run with only loopback in a private network namespace. Unmodified Steam clips
are driven by a test mod in a throwaway profile. The parent expires while the
children are created. Seek to both sides of that callback and speculate across it.
"""

import json
from pathlib import Path
import re
import shutil
import socket
import tempfile

from match_replay import LEVEL
from replay import FORK, PROJECT, drive, instance, pin_client

STATE = """
int testStep = 0;
int testParent = -1;
int testBatches = 0;
int testDeparted = 0;
array<int> testChildren;
"""

UPDATE = """
    if (this_mo.controlled) {
        ++testStep;
        if (testStep == 60) {
            // Checkpoint 72 contains the delayed cue. At 96 the second
            // effect is running. Both clocks must rewind with the animation.
            TimedSlowMotion(0.35f, 1.2f, 0.15f);
            TimedSlowMotion(0.1f, 0.7f, 0.45f);
        }
        if (testStep == 78) {
            testParent = this_mo.rigged_object().anim_client().AddLayer("Data/Animations/r_painflinch.anm", 8.0f, 0);
            this_mo.rigged_object().anim_client().RemoveLayer(testParent, 1000.0f);
        }
        if (testStep == 108) {
            for (uint i = 0; i < testChildren.size(); ++i) {
                this_mo.rigged_object().anim_client().RemoveLayer(testChildren[i], 200.0f);
            }
        }
        if (testStep % 8 == 0) {
            Log(info, "Layer probe " + testStep + " " + testBatches + " " + testChildren.size() + " " + testDeparted);
        }
    }
"""

REMOVE = """
    if (this_mo.controlled) {
        if (testParent == id) {
            testParent = -1;
            ++testBatches;
            for (int i = 0; i < 16; ++i) {
                int child = this_mo.rigged_object().anim_client().AddLayer("Data/Animations/r_heldweaponswap.anm", 1.0f, 0);
                this_mo.rigged_object().anim_client().SetLayerOpacity(child, 0.015f);
                if (child >= 0 && child != id && testChildren.find(child) < 0) {
                    testChildren.insertLast(child);
                }
            }
        } else {
            int index = testChildren.find(id);
            if (index >= 0) {
                ++testDeparted;
                testChildren.removeAt(index);
            }
        }
    }
"""


def probes(folder):
    text = (folder / "writedir/logfile.txt").read_text(errors="replace")
    states = re.findall(r"Layer probe (\d+) (\d+) (\d+) (\d+)", text)
    return {int(tick): (int(made), int(active), int(gone)) for tick, made, active, gone in states}


def run(out):
    mod = out / "layers"
    shutil.copytree(FORK / "test/mods/session-rules", mod)
    char = mod / "Data/Scripts/aschar.as"
    char.parent.mkdir(exist_ok=True)
    source = (FORK / "Data/Scripts/aschar.as").read_text()
    on_remove = "void LayerRemoved(int id) {"
    update = "    UpdateState(ts);"
    assert source.count(on_remove) == source.count(update) == 1
    char.write_text(STATE + source.replace(on_remove, on_remove + REMOVE)
                    .replace(update, update + UPDATE))
    tape = out / "layers.lct"
    inputs = out / "idle.json"
    inputs.write_text(json.dumps([]))
    cache = ["--checkpoint-every", 24, "--checkpoint-cache", out / "anchors"]
    log = drive("record", ["--record", tape, "--match", "survival", "--bots", 0,
                           "--commands", inputs, "--ticks", 192, "--seed", 157,
                           "--step-batch", 8, *cache], 2, LEVEL, [str(mod)])
    assert "Recorded 192 ticks" in log
    rows = probes(out / "record")
    assert rows[64] == (0, 0, 0) and rows[96] == (1, 16, 0), rows
    assert rows[144] == (1, 0, 16), rows
    for tick in (72, 96, None):
        args = ["--verify", tape, "--step-batch", 19]
        if tick:
            args.extend(["--seek", tick + 1, *cache])
        else:
            args.extend(["--rollback-check", "66:19:31"])
        name = f"seek-{tick}" if tick else "rewind"
        log = drive(name, args, 4 if tick else 0, mods=[str(mod)])
        assert "matching observations" in log
        assert (f"Restored tick {tick}." if tick else "Verified rollback restored") in log
        restored = probes(out / name)
        for step in (104, 120, 144):
            assert restored[step] == rows[step], (step, restored)
        print(f"Restored at {tick}" if tick else "Rollback passed", flush=True)


if __name__ == "__main__":
    if socket.if_nameindex() != [(1, "lo")]:
        raise SystemExit("Requires a private network namespace with loopback up")
    output = Path(tempfile.mkdtemp(dir=PROJECT / "target", prefix="layer-replay-"))
    pin_client(output)
    instance.RUN_DIR = str(output)
    print("Test directory", output, flush=True)
    run(output)
