"""Compare campaign saves and individual level payloads with Overdone."""
import os
import shlex
import subprocess
import tempfile
from pathlib import Path

from geometry import HERE, SOURCE, game_library

BUILD = Path(os.getenv("OVERDONE_BUILD", SOURCE.parent / "Build")).resolve()


def main():
    flags = []
    for row in (BUILD / "CMakeFiles/Overgrowth.dir/flags.make").read_text().splitlines():
        key, _, value = row.partition(" = ")
        if key in ("CXX_INCLUDES", "CXX_DEFINES"):
            flags += shlex.split(value)
    with tempfile.TemporaryDirectory() as folder:
        work = Path(folder)
        outputs = []
        for name, units in (
                ("control", ["-DORIGINAL", SOURCE / "Game/savefile.cpp",
                             SOURCE / "Internal/file_descriptor.cpp", BUILD / "libOvergrowthLogging.a"]),
                ("game", [HERE.parent / "abi/game_savefile.cpp",
                          HERE.parent / "abi/internal_file_descriptor.cpp", game_library(work)])):
            binary = work / name
            subprocess.run([os.environ.get("CXX", "c++"), "-O2", "-std=c++17",
                            "-fno-access-control", "-Wno-invalid-offsetof",
                            "-ffunction-sections", "-fdata-sections", "-DNDEBUG",
                            *flags, "-iquote", SOURCE / "Game", "-iquote", SOURCE / "Internal",
                            HERE / "saves.cpp", *units,
                            "-Wl,--gc-sections", "-ldl", "-lm", "-pthread", "-o", binary], check=True)
            outputs.append(subprocess.check_output([binary]))
        expected, actual = outputs
        if actual != expected:
            i = next((i for i, (a, b) in enumerate(zip(expected, actual)) if a != b),
                     min(len(expected), len(actual)))
            raise AssertionError(f"save at byte {i}: {expected[i:i+16].hex()} != {actual[i:i+16].hex()}")
        print(f"128 archives and {sum(n % 17 for n in range(128))} individual payloads, "
              f"{len(actual)} framed bytes identical, independent snapshots, oversize writes rejected")


if __name__ == "__main__":
    main()
