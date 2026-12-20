"""Check the exact libstdc++ shuffle and MT cursor under a second compiler."""
import os
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent


def main():
    with tempfile.TemporaryDirectory() as directory:
        library = Path(directory) / "libshuffle.a"
        binary = Path(directory) / "check"
        subprocess.run(["rustc", "--edition=2024", "-O", "--crate-type=staticlib",
                        HERE / "support/shuffle.rs", "-o", library], check=True)
        subprocess.run([os.environ.get("CXX", "c++"), "-std=c++14", "-O2",
                        HERE / "shuffle.cpp", library, "-Wl,--gc-sections",
                        "-lm", "-ldl", "-pthread", "-o", binary], check=True)
        subprocess.run([binary], check=True)


if __name__ == "__main__":
    main()
