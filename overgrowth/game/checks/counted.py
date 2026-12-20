"""Check ownership operations against live Overgrowth counters."""
import os
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
SOURCE = Path(os.getenv("OVERDONE_SOURCE", HERE.parents[2].parent / "overgrowth-online")).resolve() / "Source"


def main():
    with tempfile.TemporaryDirectory() as directory:
        library = Path(directory) / "liboperations.a"
        binary = Path(directory) / "check"
        subprocess.run(["rustc", "--edition=2024", "-O", "--crate-type=staticlib",
                        HERE / "counted.rs", "-o", library], check=True)
        subprocess.run([os.environ.get("CXX", "c++"), "-O2", "-std=c++14", "-I", SOURCE, HERE / "counted.cpp",
                        library, "-lm", "-ldl", "-pthread", "-o", binary], check=True)
        subprocess.run([binary], check=True)


if __name__ == "__main__":
    main()
