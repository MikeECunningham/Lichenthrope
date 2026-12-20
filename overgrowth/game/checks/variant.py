"""Compare Rust numeric settings with the game's original stream operators."""
from pathlib import Path
import os
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "native"))
from game_trace import BUILD, build_args


def main():
    command, flags = build_args()
    with tempfile.TemporaryDirectory() as directory:
        library = Path(directory) / "libsettings.a"
        binary = Path(directory) / "check"
        subprocess.run(["rustc", "--edition=2024", "-O", "--crate-type=staticlib",
                        HERE / "variant.rs", "-o", library], check=True)
        subprocess.run([os.environ.get("CXX", command[0]), *flags, "-g0", "-O2",
                        HERE / "variant.cpp", library, "-lm", "-ldl", "-pthread",
                        "-o", binary], check=True, cwd=BUILD)
        subprocess.run([binary], check=True)


if __name__ == "__main__":
    main()
