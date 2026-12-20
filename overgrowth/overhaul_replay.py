"""Check a real Overhaul duel, including the finisher camera and checkpoint restart.

The Overgrowth Online checkout ships the optional mod. Instance copies it to
the test profiles. No test hooks or overrides are injected into its scripts.
"""
import argparse
import json
import os
from pathlib import Path
import socket
import tempfile

from replay import FORK, PROJECT, drive, instance, motion_commands, pin_client


def exercise(out, mod):
    level = "Data/Levels/fight_test.xml"
    ticks = 2400
    commands = out / "input.json"
    commands.write_text(json.dumps(motion_commands()))
    tape = out / "recording.lct"
    cache = ["--checkpoint-cache", out / "checkpoints", "--checkpoint-every", 480]
    # The visual grade and shadows are render-local. Camera facing, eye
    # position and the finisher clock can all feed the next movement command.
    os.environ["LICH_TRACE_ACTOR"] = "0"
    baseline = {}
    for case, workers, batch, args in [
        ("write", 2, 13, ["--record", tape, "--commands", commands, "--ticks", ticks,
                          "--seed", 157, *cache]),
        ("check", 0, 6, ["--verify", tape, "--rollback-check", "450:13:193"]),
        ("seek", 4, 27, ["--verify", tape, "--seek", 495, *cache]),
    ]:
        trace = out / f"{case}.trace"
        result = drive(case, [*args, "--step-batch", batch, "--trace", trace], workers,
                       level if case == "write" else "", [str(mod)])
        if case == "write":
            assert f"Recorded {ticks} ticks" in result
            assert "[AIO]" in result and "aio_brain.as" in result, "no Overhaul AI activity"
            # The controlled actor is knocked down and the authored reset
            # returns control with a held movement command. Checking both
            # prevents a recording with a passive opponent passing by accident.
            knocked = recovered = False
            with trace.open() as events:
                for line in events:
                    _, subjects, *_ = json.loads(line)
                    actor = next(s for s in subjects if s["codes"][1:3] == [0, 1])
                    if actor["codes"][6]:
                        knocked = True
                    elif knocked:
                        recovered = True
            assert recovered, "did not exercise knockout and recovery"
        else:
            assert "matching observations" in result
            if case == "seek":
                assert "Restored tick 480." in result, "missed the finisher checkpoint"
            else:
                assert "Verified rollback restored 643" in result
        active = 0
        observed = set()
        with trace.open() as events:
            for line in events:
                tick, _, fields, *_ = json.loads(line)
                pose = {name: value for name, value in fields.items()
                        if name.startswith(("ofin_", "ocam_", "cam_")) or
                        name in {"eye0", "eye1", "eye2", "view0", "view1", "view2"}}
                active += int(pose["ofin_weight"][1] != 0)
                observed.add(tick)
                if case == "write":
                    baseline[tick] = pose
                else:
                    assert pose == baseline[tick], (case, "view mismatch at", tick)
        assert active, "the finisher camera did not run"
        start = 480 if case == "seek" else 0
        assert set(range(start, ticks)) <= observed
        print(case, "passed", flush=True)


if __name__ == "__main__":
    if {name for _, name in socket.if_nameindex()} != {"lo"}:
        raise SystemExit("Start in an isolated network namespace with loopback up")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--mod", type=Path, default=FORK / "mod/overgrowth-online")
    mod = parser.parse_args().mod.resolve()
    if not (mod / "mod.xml").exists():
        parser.error("supply an unpacked Overhaul directory with --mod")
    output = Path(tempfile.mkdtemp(dir=PROJECT / "target", prefix="overhaul-test-"))
    print("Overhaul checks in", output, flush=True)
    pin_client(output)
    instance.RUN_DIR = str(output)
    exercise(output, mod)
