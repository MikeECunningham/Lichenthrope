"""Call Rust through Overgrowth's native script operator signatures."""
import os
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
SOURCE = Path(os.getenv("OVERDONE_SOURCE", HERE.parents[2].parent / "overgrowth-online")).resolve() / "Source"


def main():
    with tempfile.TemporaryDirectory() as directory:
        lib = Path(directory) / "libvectors.a"
        binary = Path(directory) / "check"
        subprocess.run(["rustc", "--edition=2024", "-O", "--crate-type=staticlib",
                        HERE / "vectors.rs", "-o", lib], check=True)
        subprocess.run([os.environ.get("CXX", "c++"), "-std=c++14", "-O2", "-fno-fast-math",
                        "-ffp-contract=off", "-fwrapv", "-I", SOURCE, HERE / "vectors.cpp",
                        SOURCE / "Math/vec2math.cpp", SOURCE / "Math/vec3math.cpp",
                        lib, "-lm", "-ldl", "-pthread", "-o", binary], check=True)
        subprocess.run([binary], check=True)


if __name__ == "__main__":
    main()
