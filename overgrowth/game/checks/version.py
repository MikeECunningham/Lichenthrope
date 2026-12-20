"""Compare release precedence against the unmodified Overdone parser."""
from pathlib import Path
import os
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
SOURCE = Path(os.getenv("OVERDONE_SOURCE", HERE.parents[2].parent / "overgrowth-online")).resolve() / "Source"


def main():
    with tempfile.TemporaryDirectory() as out:
        tmp = Path(out)
        # The parser is independent of the current checkout and release tags.
        (tmp / "overgrowth_version.h").write_text(
            '#define OVERGROWTH_FORK_VERSION "1.0.0"\n'
            '#define OVERGROWTH_SOURCE_REVISION "0"\n'
            '#define OVERGROWTH_ASSET_COMPATIBILITY_VERSION "1.0.0"\n'
        )
        lib = tmp / "libsemantic.a"
        subprocess.run(["rustc", "--edition=2024", "--crate-type=staticlib", "-O",
                        HERE / "version.rs", "-o", lib], check=True)
        binary = tmp / "check"
        subprocess.run([os.environ.get("CXX", "c++"), "-O2", "-std=c++14",
                        "-I", SOURCE, "-I", tmp, HERE / "version.cpp",
                        SOURCE / "Version/version.cpp", lib, "-ldl", "-lm",
                        "-pthread", "-o", binary], check=True)
        subprocess.run([binary], check=True)


if __name__ == "__main__":
    main()
