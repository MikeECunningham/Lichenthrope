"""Drive the game collision symbols from the same C++ caller as Overdone."""
import json
import os
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
SOURCE = Path(os.getenv("OVERDONE_SOURCE", ROOT.parent / "overgrowth-online")).resolve() / "Source"


def game_library(work, *, graphics=False):
    cmd = ["cargo", "rustc" if graphics else "build", "--release", "--locked", "--offline",
           "--message-format=json-render-diagnostics", "-p", "lichenthrope-game"]
    if graphics:
        cmd.extend(["--lib", "--", "--cfg", "lich_reference"])
    cargo = subprocess.check_output(cmd, cwd=ROOT, text=True)
    game = next(Path(file) for event in map(json.loads, cargo.splitlines())
                if event["reason"] == "compiler-artifact"
                and event["target"]["name"] == "lichenthrope_game"
                for file in event["filenames"] if file.endswith(".rlib"))
    lib = work / "game.a"
    subprocess.run(["rustc", "--edition=2024", "-O", "--crate-type=staticlib",
                    "--extern", f"lichenthrope_game={game}", "-L",
                    f"dependency={game.parent / 'deps'}", "--crate-name", "test_geometry",
                    "-", "-o", lib], input=b"extern crate lichenthrope_game;", check=True)
    return lib


def main():
    with tempfile.TemporaryDirectory() as folder:
        work = Path(folder)
        expected = [SOURCE / "Internal/collisiondetection.cpp"]
        outputs = []
        for name, sources in [("original", expected), ("game", [game_library(work)])]:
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
