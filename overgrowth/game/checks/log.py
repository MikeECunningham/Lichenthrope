"""Compare logging and truncation with the original stream operators."""
import os
from pathlib import Path
import subprocess
import tempfile
import sys

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
SOURCE = Path(os.getenv("OVERDONE_SOURCE", ROOT.parent / "overgrowth-online")).resolve()


sys.path.insert(0, str(ROOT / "overgrowth/native"))
from game_trace import fixture_deps


def main():
    include = SOURCE / "Source"
    with tempfile.TemporaryDirectory() as directory:
        lib = Path(directory) / "liboperations.a"
        binary = Path(directory) / "check"
        subprocess.run(["rustc", "--edition=2024", "-O", "--crate-type=staticlib",
                        *fixture_deps(), HERE / "log.rs", "-o", lib], check=True)
        subprocess.run([os.environ.get("CXX", "c++"), "-O2", "-std=c++17", "-isystem", include,
                        HERE / "log.cpp", lib, "-lm", "-ldl", "-pthread", "-o", binary], check=True)
        subprocess.run([binary], check=True)


if __name__ == "__main__":
    main()
