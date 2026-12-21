"""Compare clipped image geometry and exercise both UI tessellators without a display."""
import os
from pathlib import Path
import shlex
import subprocess
import sys

HERE = Path(__file__).resolve().parent.parent
ROOT = Path(os.environ.get("OVERDONE_SOURCE", HERE.parent.parent / "overgrowth-online")).resolve()
BUILD = Path(os.environ.get("OVERDONE_BUILD", ROOT / "Build")).resolve()
OUT = HERE.parent / "target" / "draw-check"


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    sys.path.insert(0, str(HERE / "game/checks"))
    from geometry import game_library
    library = game_library(OUT, reference=True)
    cxx = shlex.split(os.environ.get("CXX", "c++"))
    subprocess.run([*cxx, "-std=c++17", "-O2", "-ffp-contract=off",
                    "-I", ROOT / "Libraries/imgui-1.85", HERE / "tests/draw_trace.cpp",
                    library, "-Wl,--gc-sections", BUILD / "libimgui.a", "-lfreetype", "-ldl", "-lpthread",
                    "-o", OUT / "compare"], check=True)
    subprocess.run([OUT / "compare"], cwd=OUT, check=True)


if __name__ == "__main__":
    main()
