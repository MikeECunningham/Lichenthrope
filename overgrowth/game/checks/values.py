"""Run the Rust value operations against the SDK strings and pairs."""
import os
from pathlib import Path
import subprocess
import tempfile

from fixture import staticlib

HERE = Path(__file__).resolve().parent


def main():
    with tempfile.TemporaryDirectory() as directory:
        library = staticlib(directory, "values")
        binary = Path(directory) / "check"
        subprocess.run([os.environ.get("CXX", "c++"), "-O2", "-std=c++14", HERE / "values.cpp",
                        library, "-lm", "-ldl", "-pthread", "-o", binary], check=True)
        subprocess.run([binary], check=True)


if __name__ == "__main__":
    main()
