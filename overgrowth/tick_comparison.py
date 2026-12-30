"""Compare simulation costs by replaying identical recordings without rendering.

Each executable gets a private profile. Each run must verify all recorded
observations before any timings count. Use a private network namespace.
"""
import argparse
import json
import os
from pathlib import Path
import re
import socket
from statistics import mean, median
import tempfile

from replay import CLIENT, PROJECT, drive, instance, pin_executable


SAMPLE = re.compile(
    r"Simulation playback (\d+) (\d+) us inputs=(\d+) scene=(\d+) scripts=(\d+) "
    r"retire=(\d+) observe=(\d+) reduce=(\d+) commit=(\d+)"
)
STAGES = "tick inputs scene scripts retire observe reduce commit".split()
CAPTURE = re.compile(r"Checkpoint capture (\d+) bytes (\d+) us(.*)")
MOUNTED = re.compile(r"Mounted scenery (\d+) placement pages, (\d+) collider pages, (\d+) bytes in (\d+) us")


def summarize(values):
    ordered = sorted(values)
    return {"mean": round(mean(ordered), 2),
            **{f"p{p}": ordered[(len(ordered) - 1) * p // 100] for p in (50, 95, 99)}}


def measure(log, warmup):
    match = re.search(r"Replayed (\d+) ticks with matching observations", log)
    if not match:
        raise RuntimeError(f"Replay did not verify\n{log[-1200:]}")
    ticks = int(match[1])
    rows = [list(map(int, m.groups())) for m in SAMPLE.finditer(log)]
    if len(rows) != ticks or any(row[0] != i for i, row in enumerate(rows, 1)):
        raise RuntimeError(f"Expected {ticks} consecutive playback samples, found {len(rows)}")
    if ticks <= warmup:
        raise ValueError(f"Recording has only {ticks} ticks. Reduce --warmup")
    columns = zip(*(row[1:] for row in rows[warmup:]))
    return ticks, {key: summarize(col) for key, col in zip(STAGES, columns, strict=True)}


def measure_cache(log, directory, expected):
    captures = CAPTURE.findall(log)
    indexes = list(directory.glob("*.lcx"))
    if len(captures) != expected or expected < 2 or len(indexes) != 1:
        raise RuntimeError(f"Expected {expected} captures (at least two) and one index. "
                           f"Found {len(captures)} captures and {len(indexes)} indexes.")
    subsequent = [int(us) for _, us, _ in captures[1:]]
    mounted = MOUNTED.findall(log)
    reused = [int(n) for n in re.findall(r"Checkpoint capture .*? mounted=(\d+)", log)]
    return dict(count=expected, index_bytes=indexes[0].stat().st_size,
                load_us=sum(int(m[3]) for m in mounted),
                mounted_bytes=sum(int(m[2]) for m in mounted),
                reused_pages=median(reused) if reused else 0,
                raw_bytes=sum(int(size) for size, _, _ in captures),
                first_us=int(captures[0][1]), subsequent_median_us=median(subsequent),
                subsequent_max_us=max(subsequent),
                stationary_hits=sum(" shared=" in parts for _, _, parts in captures),
                tree_updates=sum(" rebalanced=" in parts for _, _, parts in captures))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("recordings", type=Path, nargs="+")
    parser.add_argument("--baseline", type=Path, required=True, help="Earlier Lichenthrope executable")
    parser.add_argument("--mod", dest="mods", action="append", default=[], type=Path, metavar="DIR",
                        help="Mount a local mod directory for both executables. Repeat in load order.")
    parser.add_argument("--passes", type=int, default=2)
    parser.add_argument("--workers", type=int, default=3)
    parser.add_argument("--warmup", type=int, default=100, help="Ignore the first N verified ticks")
    parser.add_argument("--batch", type=int, default=16)
    policy = parser.add_mutually_exclusive_group()
    policy.add_argument("--checkpoint-every", type=int, metavar="N",
                        help="Measure local checkpoint time and size every N ticks")
    policy.add_argument("--no-checkpoints", action="store_true",
                        help="Exclude checkpoint captures. By default each client uses its usual interval.")
    parser.add_argument("--seek", type=int, metavar="TICK",
                        help="Reopen each measured cache and require a direct seek before verifying the rest")
    args = parser.parse_args()
    if {name for _, name in socket.if_nameindex()} != {"lo"}:
        parser.error("Run with only the loopback interface visible")
    if not (args.passes > 0 and 0 <= args.workers <= 63 and 1 <= args.batch <= 1024 and args.warmup >= 0):
        parser.error("Invalid pass count, worker count, batch size or warmup")
    if args.checkpoint_every is not None and args.checkpoint_every < 1:
        parser.error("Checkpoint interval must be positive")
    if args.seek is not None and (not args.checkpoint_every or args.seek < args.checkpoint_every):
        parser.error("--seek requires --checkpoint-every and a target at or after the first checkpoint")
    # The replay harness copies each mod into the profile by directory name.
    # Check all inputs before starting either client. Never infer mods from a tape.
    mods = [directory.resolve() for directory in args.mods]
    if len({p.name for p in mods}) != len(mods):
        parser.error("Mod directories must have distinct names")
    for file in [CLIENT, args.baseline, *args.recordings, *(p / "mod.xml" for p in mods)]:
        if not file.is_file():
            parser.error(f"Missing file {file}")
    if CLIENT.samefile(args.baseline):
        parser.error("Choose two distinct executables")
    root = Path(os.environ.get("LICH_TEST_RUN_DIR", PROJECT / "target"))
    root.mkdir(parents=True, exist_ok=True)
    out = Path(tempfile.mkdtemp(dir=root, prefix="tick-comparison-"))
    print("Comparing clients in", out, flush=True)
    instance.RUN_DIR = str(out)
    os.environ["LICH_TRACE_TICK_TIME"] = "1"
    if args.checkpoint_every or args.no_checkpoints:
        os.environ["LICH_TRACE_CHECKPOINT_TIME"] = "1"
    os.environ.pop("LICH_CHECK_PLACEMENTS", None)
    clients = {"baseline": args.baseline.resolve(), "current": CLIENT}
    for name, binary in clients.items():
        pin_executable(binary, out / name)
    bundles = [str(directory) for directory in mods]
    runs = []
    for index, recording in enumerate(args.recordings):
        tape = recording.resolve()
        command = ["--disable-rendering", "--step-batch", args.batch, "--verify", tape]
        for i in range(args.passes):
            for name in (list(clients) if i % 2 == 0 else list(reversed(clients))):
                os.environ["OGMP_EXE"] = str(out / name)
                interval = args.checkpoint_every
                flags = command.copy()
                if interval or args.no_checkpoints:
                    cache = out / f"cache-{index}-{name}-{i}"
                    # Omitting the interval enables the normal ten-second
                    # captures. Use the same CLI for older and newer builds
                    # and check that no snapshot actually slipped through.
                    flags += ["--checkpoint-cache", cache, "--checkpoint-every",
                              interval if interval else 2**64 - 1]
                log = drive(f"{index}-{name}", flags, args.workers, mods=bundles,
                            timeout=1800, reuse_profile=i > 0)
                if args.no_checkpoints and ("Checkpoint capture " in log or any(cache.glob("*.lcx"))):
                    raise RuntimeError(f"{name} captured a checkpoint while timing {tape.name}")
                ticks, costs = measure(log, args.warmup)
                runs.append(dict(client=name, recording=str(tape), run=i + 1, ticks=ticks, us=costs))
                print(tape.name, name, ticks, "ticks verified, µs/tick", costs["tick"], flush=True)
                if interval:
                    result = measure_cache(log, cache, ticks // interval)
                    runs[-1]["checkpoints"] = result
                    print("Checkpoints", result, flush=True)
                    if args.seek is not None:
                        if args.seek >= ticks:
                            parser.error(f"Seek target must precede the end of {tape.name}")
                        at = args.seek // interval * interval
                        log = drive(f"{index}-{name}", flags + ["--seek", args.seek],
                                    args.workers, mods=bundles, timeout=1800, reuse_profile=True)
                        if (f"Restored tick {at}." not in log or
                                f"Replayed {ticks} ticks with matching observations" not in log):
                            raise RuntimeError(f"Seek from tick {at} did not verify\n{log[-1200:]}")
                        result["restored"] = at
                        print("Verified seek from", at, flush=True)
    report = dict(clients=clients, workers=args.workers, batch=args.batch, warmup=args.warmup,
                  checkpoint_every=args.checkpoint_every, no_checkpoints=args.no_checkpoints,
                  seek=args.seek, mods=bundles, runs=runs)
    (out / "timing.json").write_text(json.dumps(report, default=str, indent=2))


if __name__ == "__main__":
    main()
