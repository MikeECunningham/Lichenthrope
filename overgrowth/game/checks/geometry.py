"""Drive the game collision symbols from the same C++ caller as Overdone."""
import sys
import os
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(ROOT / "overgrowth/native"))
from check_crates import libraries, links
SOURCE = Path(os.getenv("OVERDONE_SOURCE", ROOT.parent / "overgrowth-online")).resolve() / "Source"


def game_library(work, *, reference=False):
    crates = libraries("lichenthrope-game", cfg="lich_reference" if reference else None)
    lib = work / "game.a"
    subprocess.run(["rustc", "--edition=2024", "-O", "--crate-type=staticlib",
                    *links(crates, "lichenthrope_game"), "--crate-name", "test_geometry",
                    "-", "-o", lib], input=b"extern crate lichenthrope_game;", check=True)
    return lib


def main():
    with tempfile.TemporaryDirectory() as folder:
        work = Path(folder)
        expected = [SOURCE / "Internal/collisiondetection.cpp"]
        outputs = []
        for name, sources in [("original", expected), ("game", [game_library(work, reference=True)])]:
            binary = work / name
            subprocess.run([os.environ.get("CXX", "c++"), "-O2", "-std=c++17", "-ffp-contract=off",
                            "-fno-fast-math", "-ffunction-sections", "-fdata-sections", "-I", SOURCE,
                            HERE / "geometry.cpp", SOURCE / "Math/vec3math.cpp", *sources, "-Wl,--gc-sections", "-lm", "-ldl",
                            "-pthread", "-o", binary], check=True)
            outputs.append(subprocess.check_output([binary]).strip().splitlines())
        original, game = outputs
        assert len(original) == len(game) == 4096 * 18
        for a, b in zip(original, game):
            if a != b:
                raise AssertionError(f"Original {a!r}, game {b!r}")
        print(f"{len(original)} matching collision queries")


if __name__ == "__main__":
    main()
