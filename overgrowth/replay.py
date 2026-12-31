"""Drive the real campaign and a fight and verify an independent replay at a different
render cadence and Bevy worker count. Start in a private network namespace.
"""
import argparse
import atexit
import errno
import shutil
import json
import math
import os
from pathlib import Path
import shlex
import socket
import struct
import sys
import tempfile

import sdk

PROJECT = Path(__file__).resolve().parents[1]
FORK = sdk.reference().resolve()
LEVEL = "Data/Levels/og_story/01_Slaver_Camp_Landing.xml"
sys.path.insert(0, str(FORK / "Tools"))
# Borrow the Python driver, but run the game with this checkout's lobby
# and replay scripts. The reference lobby uses a different protocol.
content = PROJECT / "content"
os.environ["OGMP_WORKDIR"] = str(content)
os.environ.setdefault("OGMP_BASE_CONFIG", str(content / "Data/defaults.txt"))
CLIENT = Path(os.environ.get("LICH_TEST_CLIENT", PROJECT / "target/release/lichenthrope-client")).resolve()
os.environ["OGMP_EXE"] = str(CLIENT)
from ogmp import instance, scenarios


def pin_executable(source, binary):
    """Keep each peer on one build, even across filesystems or a Cargo rebuild."""
    try:
        os.link(source, binary)
    except OSError as exc:
        if exc.errno != errno.EXDEV:
            raise
        shutil.copy2(source, binary)
    atexit.register(binary.unlink, missing_ok=True)


def pin_client(output):
    binary = output / "lichenthrope-client"
    pin_executable(CLIENT, binary)
    os.environ["OGMP_EXE"] = str(binary)


def drive(name, args, workers, level="", mods=None, *, timeout=180, reuse_profile=False):
    client = instance.Instance(name, index=65, keys={"jobs": str(workers)}, level=level, mods=mods,
                               extra_args=shlex.join(map(str, args)))
    try:
        client.start(reuse_profile=reuse_profile)
        result = client.process.wait(timeout=timeout)
        errors = scenarios.script_errors(client)
        assert not errors, errors
    finally:
        client.stop()
    text = (Path(client.dir) / "console.log").read_text(errors="replace")
    assert result == 0, text[-2000:]
    assert f"Jobs: {workers} Bevy worker threads" in text
    return text


def point(subject):
    return struct.unpack("<3f", struct.pack("<3I", *subject["bits"][:3]))


def motion_commands():
    commands = [{"tick": i, "steps": 10, "key": "skip_dialogue"}
                for i in (5, 40, 80, 130, 180, 230)]
    commands.extend([
        {"tick": 275, "steps": 700, "key": "up"},
        {"tick": 478, "steps": 35, "key": "jump"},
        {"tick": 510, "steps": 40, "key": "crouch"},
        {"tick": 660, "steps": 25, "key": "attack"},
    ])
    return commands


def exercise(output, ticks, fight=False):
    case = "fight" if fight else "campaign"
    level = "Data/Levels/fight_test.xml" if fight else LEVEL
    commands = motion_commands()
    script = output / "input.json"
    script.write_text(json.dumps(commands))
    tape = output / f"{case}.lct"
    trace = output / f"{case}.jsonl"
    cache = ["--checkpoint-cache", output / "checkpoints", "--checkpoint-every", 300]
    result = drive(f"record-{case}", cache + ["--record", tape, "--ticks", ticks, "--commands", script,
                             "--step-batch", 6, "--seed", 157, "--trace", trace], 2, level)
    assert f"Recorded {ticks} ticks" in result
    poses = []
    knockouts = set()
    holders = {}
    with trace.open() as rows:
        for line in rows:
            tick, subjects, *_ = json.loads(line)
            assert tick == len(poses)
            assert any(s["codes"][1] == 1 for s in subjects), "no items in live world"
            actors = [s for s in subjects if s["codes"][1] == 0]
            assert len(actors) >= (2 if fight else 8)
            player = next(s for s in actors if s["codes"][2])
            poses.append(point(player))
            knockouts.add(player["codes"][6])
            for s in subjects:
                if s["codes"][1] == 1:
                    holders.setdefault(s["codes"][0], set()).add(s["codes"][3])
    assert len(poses) == ticks
    if fight:
        assert len(knockouts) > 1, "combat did not reach knockout"
        assert any(len(h) > 1 for h in holders.values()), "no weapon changed hands"
    else:
        assert max(math.dist(poses[275], p) for p in poses[276:]) > 4, "input was never delivered"
    for workers, batch in [(0, 4), (4, 11)]:
        # A no-draw verifier must reach the final checksum and exit normally
        # even though there is no ImGui draw to dismiss a clean save prompt.
        flags = ["--verify", tape, "--step-batch", batch]
        if workers == 0:
            flags.append("--disable-rendering")
        text = drive(f"verify-{case}-{workers}", flags, workers)
        assert f"Replayed {ticks} ticks with matching observations" in text, text[-1300:]
        draw = "without rendering" if workers == 0 else "with rendering"
        print(f"{ticks} matching {case} ticks with {workers} workers, {batch} steps per frame, {draw}")
    # Seek across combat transitions as well as the campaign reset. Starting
    # a new process also exercises asset and VM identity remapping.
    for tick in ([607, 1812, 2403] if fight else [603, 1204]):
        if tick >= ticks:
            continue
        log = drive(f"seek-{case}-{tick}", cache + ["--verify", tape, "--seek", tick,
                    "--step-batch", 9], 3)
        assert f"Restored tick {tick - tick % 300}." in log, log[-1700:]
        assert f"Replayed {ticks} ticks with matching observations" in log, log[-1700:]
        print(f"Verified {case} from tick {tick} through {ticks}")
    if not fight:
        # Return to a point before the jump, leave the old path and save a
        # separate timeline. Independently verify the entire new path.
        at = 326
        end = min(ticks, 800)
        source = tape.read_bytes()
        branch = output / "turn.lct"
        turn = output / "turn.json"
        turn.write_text(json.dumps([dict(tick=at,steps=230,key="right")]))
        log = drive("branch", cache + ["--resume", tape, "--seek", at, "--record", branch,
                    "--commands",turn,"--step-batch",8,"--ticks", end], 1)
        assert f"Control returned at tick {at}" in log and "Restored tick 300." in log
        assert tape.read_bytes() == source
        trace = output / "turn.jsonl"
        log = drive("verify-branch", ["--verify",branch,"--trace",trace,"--step-batch",12], 4)
        assert f"Replayed {end} ticks with matching observations" in log
        paths = [point(next(s for s in json.loads(line)[1] if s["codes"][2]))
                 for line in trace.read_text().splitlines()]
        assert paths[:at] == poses[:at]
        assert max(math.dist(a,b) for a,b in zip(paths[at:],poses[at:])) > 2
        print(f"Independent branch verified. Shared {at} ticks, changed path, preserved source.")
    print(f"Recording size {tape.stat().st_size:,} bytes")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--ticks", type=int, default=1200)
    parser.add_argument("--scenario", choices=["campaign", "fight", "all"], default="all")
    args = parser.parse_args()
    if args.ticks < 700:
        parser.error("Use at least 700 ticks to cover the motion test")
    if {name for _, name in socket.if_nameindex()} != {"lo"}:
        parser.error("Start in an isolated network namespace with loopback up")
    out = Path(tempfile.mkdtemp(dir=PROJECT / "target", prefix="replay-"))
    pin_client(out)
    instance.RUN_DIR = str(out)
    print(f"Test directory {out}", flush=True)
    if args.scenario != "fight":
        exercise(out, args.ticks)
    if args.scenario != "campaign":
        exercise(out, max(3000, args.ticks), fight=True)
