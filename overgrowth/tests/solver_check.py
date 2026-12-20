"""Compare Rust and original Bullet contact solvers inside the same recorded fall.

Run from the workspace after a normal release build. This is an optional
differential test and needs the original checkout and a private network namespace.
"""
import argparse
import os
from pathlib import Path
import shlex
import socket
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import impact_replay
from replay import FORK, PROJECT, drive, instance, pin_client


def control(folder, jobs):
    # Do not install alternate symbols or Cargo artifacts in the game build.
    obj = folder / "solver.o"
    include = FORK / "Projects/bullet3-2.89/src"
    subprocess.run([*shlex.split(os.getenv("CXX", "c++")), "-std=c++14", "-O3", "-DNDEBUG",
                    "-DBT_THREADSAFE=1", "-ffp-contract=off", "-fno-fast-math", "-fPIC",
                    "-I", include, "-c", HERE / "reference_solver.cpp", "-o", obj], check=True)
    env = os.environ.copy()
    flags = env.get("CARGO_ENCODED_RUSTFLAGS")
    if flags is None:
        flags = "\x1f".join(shlex.split(env.get("RUSTFLAGS", "")))
    env["CARGO_ENCODED_RUSTFLAGS"] = (flags + "\x1f" if flags else "") + "--cfg=lich_solver_control"
    build = folder / "build"
    subprocess.run(["cargo", "rustc", "--offline", "--release", "--locked", "--target-dir", build,
                    "-p", "overgrowth-port", "--bin", "lichenthrope-client", "-j", str(jobs),
                    "--", "-C", f"link-arg={obj}"], env=env, cwd=PROJECT, check=True)
    return build / "release/lichenthrope-client"


def compare(out, jobs):
    pin_client(out)
    instance.RUN_DIR = str(out)
    tape, mod, samples, _ = impact_replay.record(out)
    os.environ["LICH_TRACE_BODIES"] = "full"
    reference = None
    with tempfile.TemporaryDirectory(dir=out) as temp:
        alternate = control(Path(temp), jobs)
        for name, workers in (("rust", 1), ("original", 4), ("original-inline", 0)):
            if name != "rust":
                os.environ["OGMP_EXE"] = str(alternate)
            trace = out / (name + ".trace")
            log = drive(name, ["--verify", tape, "--disable-rendering", "--step-batch", 13,
                               "--trace", trace], workers, mods=[str(mod)], timeout=300)
            assert "Replayed 576 ticks with matching observations" in log, log[-1000:]
            assert impact_replay.samples(out / name) == samples, name
            # A missing control would compare Rust against itself.
            for phase in ("flight", "touching"):
                assert (f"Reference solver {phase}:" in log) == (name != "rust"), (name, phase)
            data = trace.read_bytes()
            assert len(data.splitlines()) == 576
            if reference is None:
                reference = data
            else:
                assert data == reference, f"Body traces differ, compare rust.trace with {trace}"
            print(f"{name} with {workers} workers matched all 576 ticks and poses", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("-j", "--jobs", type=int, default=3)
    args = parser.parse_args()
    if {name for _, name in socket.if_nameindex()} != {"lo"}:
        parser.error("Start in a private network namespace with only loopback up")
    if args.jobs < 1:
        parser.error("Use a positive job count")
    output = Path(tempfile.mkdtemp(dir=PROJECT / "target", prefix="solver-check-"))
    print("Test directory", output, flush=True)
    compare(output, args.jobs)
