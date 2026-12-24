"""Compare cold, repeated and unscheduled fighter creation on one verified tape.

Run with only loopback visible. The default headless run intentionally races
the background workers. Use --render to run one step per rendered frame.
Times include the whole simulation tick and exclude graphics submission.
"""
import argparse
import json
import os
import re
import socket
import tempfile
from pathlib import Path
from unittest.mock import patch

from match_replay import LEVEL, queue_mod
from replay import PROJECT, drive, instance, pin_client
from tick_comparison import SAMPLE, summarize

NO_VM = "LICH_DISABLE_SPAWN_RESERVE"
NO_MESH = "LICH_DISABLE_ACTOR_PREFETCH"
NO_LOAD = "LICH_DISABLE_LEVEL_PREFETCH"
CONFIGS = {"inline": {NO_VM: "1", NO_MESH: "1"}, "reserve": {NO_MESH: "1"},
           "deferred": {NO_LOAD: "1"}, "loading": {}}


def measure(log):
    ticks = {int(i): int(us) for i, us, *_ in SAMPLE.findall(log)}
    if "Replayed 950 ticks with matching observations" not in log or sorted(ticks) != list(range(1, 951)):
        raise RuntimeError(f"Wave simulation did not verify\n{log[-1200:]}")
    schedule = [(int(i), int(n)) for i, n in re.findall(r"Wave queue at (\d+) objects (\d+)", log)]
    if [n for _, n in schedule] != list(range(1, 25)) or "Wave queue quotes 1 prepared 24 peak 1" not in log:
        raise RuntimeError(f"Missed or combined preparation steps: {schedule}")
    if log.count("Wave queue immediate ") != 3 or "Wave queue custom controller" not in log:
        raise RuntimeError("Expected a custom controller and three unannounced actors")
    # The script observes a spawn during the level update or one tick later.
    def peak(first, last):
        return max(ticks[i] for i in range(first, last + 1))
    windows = [peak(i - 1, i + 1) for i, n in schedule if n % 2 == 1]
    loading = re.search(r"Spawn level prepared 7/7 bodies 4 items in (\d+) us", log)
    return dict(staged_at=[i for i, _ in schedule], fighters_us=windows,
                loading_us=int(loading[1]) if loading else 0,
                first_five_max=max(windows[:5]), repeated=summarize(windows[5:]),
                countdown_max=peak(2, 479), deployment_max=peak(480, 589),
                custom=peak(729, 731), burst=peak(809, 811),
                reserve_hits=log.count("Spawn reserve activated true"),
                body_hints=log.count("Spawn mesh preloading "),
                reduction_hits=log.count("Spawn mesh using advance reduction"))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--passes", type=int, default=2)
    parser.add_argument("--render", action="store_true")
    parser.add_argument("--workers", type=int, default=3)
    args = parser.parse_args()
    if {name for _, name in socket.if_nameindex()} != {"lo"}:
        parser.error("Run with only the loopback interface visible")
    if args.passes <= 0 or not 0 <= args.workers <= 63:
        parser.error("Use a positive pass count and 0–63 workers")
    out = Path(tempfile.mkdtemp(dir=PROJECT / "target", prefix="spawn-comparison-"))
    print("Spawn profiles in", out, flush=True)
    instance.RUN_DIR = str(out)
    pin_client(out)
    for var in (NO_VM, NO_MESH, NO_LOAD, "LICH_DISABLE_WAVE_CACHE", "LICH_DISABLE_INSTRUCTION_CACHE"):
        os.environ.pop(var, None)
    os.environ.update(LICH_TRACE_TICK_TIME="1", LICH_TRACE_SPAWN="1")
    mods = queue_mod(out)
    tape = out / "queue.lct"
    flags = ["--checkpoint-every", 2**64 - 1, "--step-batch", 1 if args.render else 13]
    if not args.render:
        flags.append("--disable-rendering")
    log = drive("source", flags + ["--match", "survival", "--players", 1, "--bots", 0,
                                 "--seed", 157, "--record", tape, "--ticks", 950], args.workers, LEVEL, mods)
    if "Recorded 950 ticks" not in log:
        raise RuntimeError(log[-1200:])
    runs = []
    for n in range(args.passes):
        for name in (CONFIGS if n % 2 == 0 else reversed(CONFIGS)):
            with patch.dict(os.environ, CONFIGS[name]):
                result = drive(f"{name}-{n}", flags + ["--verify", tape], args.workers, mods=mods)
            row = measure(result)
            if runs and row["staged_at"] != runs[0]["staged_at"]:
                raise RuntimeError("Preload timing affected the schedule")
            if (name in ("deferred", "loading")) != (row["body_hints"] > 0):
                raise RuntimeError(f"Mesh hints differed from requested settings: {row}")
            if (name == "loading") != (row["loading_us"] > 0):
                raise RuntimeError(f"Level preparation differed from requested settings: {row}")
            runs.append(dict(config=name, run=n + 1, **row))
            print(n + 1, name, "µs. Countdown peak", row["countdown_max"], "repeat p50",
                  row["repeated"]["p50"], "burst", row["burst"], "advance mesh jobs", row["reduction_hits"],
                  flush=True)
    (out / "timing.json").write_text(json.dumps(dict(render=args.render, workers=args.workers, runs=runs), indent=2))


if __name__ == "__main__":
    main()
