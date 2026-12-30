"""Compare the playback path ownership with the original audio descriptors."""
import os
from pathlib import Path
import subprocess
import tempfile

from fixture import staticlib

HERE = Path(__file__).resolve().parent
SOURCE = Path(os.getenv("OVERDONE_SOURCE", HERE.parents[3] / "overgrowth-online")) / "Source"


def main():
    with tempfile.TemporaryDirectory() as directory:
        play = (SOURCE / "Sound/soundplayinfo.h").read_text()
        (Path(directory) / "play.h").write_text(play[play.index("enum FilterType"):])
        library = staticlib(directory, "audio")
        binary = Path(directory) / "check"
        subprocess.run([os.environ.get("CXX", "c++"), "-std=c++14", "-O2", "-I", SOURCE,
                        "-I", SOURCE / "Asset", "-Wno-invalid-offsetof", "-fno-access-control",
                        "-I", directory, HERE / "audio.cpp",
                        library, "-lm", "-ldl", "-pthread", "-o", binary], check=True)
        subprocess.run([binary], check=True)


if __name__ == "__main__":
    main()
