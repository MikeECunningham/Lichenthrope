"""Compare live Rust navigation against Overdone's unmodified Detour archive."""
import os
from pathlib import Path
import shlex
import subprocess

HERE = Path(__file__).resolve().parent.parent
PROJECT = HERE.parent
ROOT = Path(os.environ.get("OVERDONE_SOURCE", PROJECT.parent / "overgrowth-online")).resolve()
BUILD = Path(os.environ.get("OVERDONE_BUILD", ROOT / "Build")).resolve()
OUT = PROJECT / "target" / "navigation-check"


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    rust = "".join(f'#[path="{HERE / "src" / name}.rs"] mod {name};\n'
                   for name in ("collision", "navigation"))
    subprocess.run(["rustc", "--edition=2024", "--crate-type=staticlib", "-O", "-C", "panic=abort",
                    "-", "-o", OUT / "navigation.a"], input=rust, text=True, check=True)
    cxx = shlex.split(os.environ.get("CXX", "c++"))
    subprocess.run([*cxx, "-std=c++14", "-O2", "-ffp-contract=off", "-fno-access-control",
                    "-I", ROOT / "Libraries/recastnavigation/Detour/Include",
                    HERE / "tests/navigation_trace.cpp", OUT / "navigation.a",
                    BUILD / "recastnavigation/libDetour.a", "-ldl", "-lpthread",
                    "-o", OUT / "navigation"], check=True)
    subprocess.run([OUT / "navigation"], check=True, timeout=30)


if __name__ == "__main__":
    main()
