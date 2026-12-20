"""Compare run state updates and rejected saves against the Overdone SDK."""
import os
from pathlib import Path
import subprocess
import tempfile

from geometry import HERE, SOURCE, game_library


def main():
    with tempfile.TemporaryDirectory() as folder:
        work = Path(folder)
        outputs = []
        for name, sources in [
            ("original", [SOURCE / "Online/challenge_scaling.cpp"]),
            ("game", ["-DTEST_RUST", HERE.parent / "abi/online_challenge_scaling.cpp", game_library(work)]),
        ]:
            binary = work / name
            subprocess.run([os.getenv("CXX", "c++"), "-O2", "-std=c++17", "-ffp-contract=off",
                            "-fno-fast-math", "-Wno-invalid-offsetof", "-fno-access-control", "-ffunction-sections",
                            "-fdata-sections", "-I", SOURCE, HERE / "scaling.cpp", *sources,
                            "-Wl,--gc-sections", "-lm", "-ldl", "-pthread", "-o", binary], check=True)
            outputs.append(subprocess.check_output([binary]))
        expected, actual = outputs
        if expected != actual:
            at = next((i for i, pair in enumerate(zip(expected, actual)) if pair[0] != pair[1]),
                      min(len(expected), len(actual)))
            raise AssertionError(f"Trace mismatch at byte {at}, sizes {len(expected)}, {len(actual)}")
        print(f"4 performance modes, 32768 events plus full tables, {len(actual)} matching bytes")


if __name__ == "__main__":
    main()
