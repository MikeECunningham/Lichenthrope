"""Compare each stage of the Rust level bake with unmodified Recast."""
import os
from pathlib import Path
import shlex
import subprocess

HERE = Path(__file__).resolve().parent.parent
PROJECT = HERE.parent
ROOT = Path(os.environ.get("OVERDONE_SOURCE", PROJECT.parent / "overgrowth-online")).resolve()
BUILD = Path(os.environ.get("OVERDONE_BUILD", ROOT / "Build")).resolve()
OUT = PROJECT / "target" / "bake-check"


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    subprocess.run(["rustc", "--edition=2024", "--crate-type=staticlib", "-O", "-C", "panic=abort",
                    HERE / "tests/fixtures/recast_trace.rs", "-o", OUT / "recast.a"], check=True)
    cxx = shlex.split(os.environ.get("CXX", "c++"))
    subprocess.run([*cxx, "-std=c++14", "-O2", "-ffp-contract=off",
                    "-I", ROOT / "Libraries/recastnavigation/Recast/Include",
                    HERE / "tests/recast_trace.cpp", OUT / "recast.a",
                    BUILD / "recastnavigation/libRecast.a", "-ldl", "-lpthread",
                    "-o", OUT / "recast"], check=True)
    subprocess.run([OUT / "recast"], check=True, timeout=100)


if __name__ == "__main__":
    main()
