"""Compare the installed game's mesh walker against the Rust game crate."""
import os
from pathlib import Path
import shlex
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(HERE / "game/checks"))
from geometry import SOURCE, game_library

BUILD = Path(os.getenv("OVERDONE_BUILD", SOURCE.parent / "Build")).resolve()


def main():
    with tempfile.TemporaryDirectory() as folder:
        out = Path(folder)
        outputs = []
        for name, sources in (
                ("control", [SOURCE / "Graphics/modelsurfacewalker.cpp",
                             SOURCE / "Math/vec2math.cpp", SOURCE / "Math/vec3math.cpp",
                             BUILD / "libOvergrowthLogging.a"]),
                ("game", [HERE / "game/abi/graphics_modelsurfacewalker.cpp", "-DLICH_COMPARE_SURFACE", game_library(out, reference=True)])):
            binary = out / name
            subprocess.run([*shlex.split(os.getenv("CXX", "c++")), "-std=c++17", "-I", SOURCE,
                            "-iquote", SOURCE / "Graphics", "-O3", "-ffp-contract=off",
                            "-ffunction-sections", "-fdata-sections", "-fno-access-control",
                            "-Wno-invalid-offsetof", HERE / "tests/surface_trace.cpp", *sources,
                            "-Wl,--gc-sections", "-ldl", "-lm", "-lpthread", "-o", binary],
                           check=True)
            outputs.append(subprocess.check_output([binary], timeout=30))
        native, rust = outputs
        assert len(native) == len(rust) > 0, (len(native), len(rust))
        if native != rust:
            i = next(i for i, (x, y) in enumerate(zip(native, rust)) if x != y)
            raise AssertionError(f"First difference at byte {i}: {native[i:i+8].hex()} vs {rust[i:i+8].hex()}")
        print("256 meshes and 196,608 surface steps match,", len(rust), "bytes")


if __name__ == "__main__":
    main()
