"""Test the replay viewer's Home command across a real campaign transition.

Make a continuous Waterfall Barracks recording, or supply an existing
timeline that transitions to its next level early in the recording.
"""
import argparse
import json
from pathlib import Path
import shlex
import socket
import tempfile

from replay import drive, motion_commands, pin_client, instance, PROJECT, scenarios


def chapter_commands(branch=False):
    # The barracks cutscene ends at the first shop. Taking over at tick 43
    # replaces future commands, so both timelines must ready up to leave.
    actions = motion_commands()
    if branch:
        actions = [a for a in actions if a["key"] == "skip_dialogue"]
        actions.append({"tick": 291, "steps": 90, "key": "left"})
    # Advance before the periodic checkpoint at 120 so the first map's
    # last seek point on the branch is the takeover tick itself.
    actions.append(dict(tick=95, actor=255, target=255, generation=1, shop="ready"))
    return sorted(actions, key=lambda a: a["tick"])


def record(out):
    level = "Data/Levels/og_story/21_Waterfall_Barracks.xml"
    tape = out / "barracks.lct"
    commands = out / "commands.json"
    commands.write_text(json.dumps(chapter_commands()))
    cache = ["--checkpoint-cache", out / "cache", "--checkpoint-every", "120"]
    log = drive("continuous", ["--campaign", "com-wolfire-overgrowth-campaign",
                "--record", tape, "--follow-levels", "--commands", commands,
                "--ticks", 900, "--seed", 157, "--step-batch", 13, *cache], 2, level)
    assert "Recorded 900 ticks" in log and log.count("Load Level:") >= 2, log[-550:]
    print("Recorded 900 ticks across the campaign transition", flush=True)
    log = drive("late-seek", ["--verify", tape, "--seek", 733, "--step-batch", 9,
                "--rollback-check", "760:6:52", *cache], 4)
    assert "Restored tick 720." in log and "matching observations" in log, log[-550:]
    print("Restored the arena checkpoint and verified prediction recovery", flush=True)
    return tape


def fork(tape, out):
    """Take over before the first load and change the second map's actions."""
    before = tape.read_bytes()
    branch = out / "branch.lct"
    changes = out / "branch.json"
    changes.write_text(json.dumps(chapter_commands(branch=True)))
    cache = ["--checkpoint-cache", out / "branch-cache", "--checkpoint-every", "120"]
    log = drive("takeover", ["--resume", tape, "--seek", 43, "--record", branch,
                "--commands", changes, "--ticks", 480, "--step-batch", 9, *cache], 0)
    assert log.count("Load Level:") >= 2 and "Recorded 480 ticks" in log, log[-800:]
    assert before == tape.read_bytes()
    log = drive("takeover-seek", ["--verify", branch, "--seek", 380,
                "--step-batch", 14, *cache], 4)
    assert "Restored tick 43." in log and "Restored tick 360." in log, log[-800:]
    assert "matching observations" in log
    print("Verified branch anchors on both maps", flush=True)


def check(tape, out):
    opts = ["--replay", tape.absolute(), "--trace", out / "events.jsonl",
            "--checkpoint-cache", out / "cache"]
    client = instance.Instance("campaign-viewer", index=65, keys={"jobs": "2"},
                               extra_args=shlex.join(map(str, opts)))
    try:
        client.start()
        b = client.bridge
        console = Path(client.dir) / "console.log"

        def text():
            return console.read_text(errors="replace")

        def current():
            state = b.call("status", timeout=180)
            if client.process.poll() is not None or any(msg in text() for msg in (
                "Desync at tick", "Skipping incompatible checkpoint:", "No seek anchor:",
            )):
                raise AssertionError(text()[-1000:])
            return state["game_time"] if state["level_loaded"] else -1

        b.wait(lambda: text().count("Load Level:") >= 2 and current() > 1.25,
               240, step=.12, what="the second map")
        assert b.call("key", key="k")["ok"]
        print("Paused on the second map", flush=True)
        assert b.call("key", key="home")["ok"]
        b.wait(lambda: text().count("Load Level:") >= 3 and 0 < current() < .05,
               180, what="the beginning of the first map")
        assert "Restored tick 1." in text()
        print("Rewound to the opening tick", flush=True)
        assert b.call("key", key="k")["ok"]
        assert client.process.wait(timeout=240) == 0
        assert not scenarios.script_errors(client)
        log = text()
        assert "Desync at" not in log
        assert log.count("Load Level:") >= 4
        assert "matching observations" in log
        print("Replayed the level transition twice with matching observations")
    finally:
        client.stop()


def main():
    if {n for _, n in socket.if_nameindex()} != {"lo"}:
        raise SystemExit("Run in a private network namespace with loopback only")
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("tape", type=Path, nargs="?")
    p.add_argument("--branch", action="store_true",
                   help="also verify branching and restoring across a map change")
    args = p.parse_args()
    out = Path(tempfile.mkdtemp(dir=PROJECT / "target", prefix="viewer-"))
    pin_client(out)
    instance.RUN_DIR = str(out)
    print("Test directory", out, flush=True)
    tape = args.tape.absolute() if args.tape else record(out)
    if args.branch:
        fork(tape, out)
    check(tape, out)


if __name__ == "__main__":
    main()
