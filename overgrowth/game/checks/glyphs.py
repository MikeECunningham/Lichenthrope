"""Compare atlas placement and bitmap sampling with the SDK and installed fonts."""
import os
from pathlib import Path
import shlex
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
SOURCE = Path(os.getenv("OVERDONE_SOURCE", ROOT.parent / "overgrowth-online")).resolve()
STEAM = Path.home() / ".local/share/Steam/steamapps/common/Overgrowth/Data/Fonts"


def main():
    flags = shlex.split(subprocess.check_output(
        ["pkg-config", "--cflags", "--libs", "freetype2"], text=True))
    with tempfile.TemporaryDirectory() as directory:
        work = Path(directory)
        lib = work / "glyphs.a"
        binary = work / "compare"
        subprocess.run(["rustc", "--edition=2024", "-O", "--crate-type=staticlib",
                        HERE / "glyphs.rs", "-o", lib], check=True)
        subprocess.run([os.environ.get("CXX", "c++"), "-O2", "-std=c++17",
                        "-I", SOURCE / "Source", HERE / "glyphs.cpp", lib, *flags,
                        "-lm", "-ldl", "-pthread", "-o", binary], check=True)
        fonts = sys.argv[1:] or sorted(STEAM.glob("*.ttf")) + sorted(STEAM.glob("*.otf"))
        if not fonts:
            raise SystemExit("Pass paths to the installed Overgrowth fonts.")
        subprocess.run([binary, *fonts], check=True)


if __name__ == "__main__":
    main()
