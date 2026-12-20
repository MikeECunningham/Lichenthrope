"""Compare the Rust terrain reducer to the original at two precision boundaries."""
from pathlib import Path
import os
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
SOURCE = Path(os.getenv("OVERDONE_SOURCE", HERE.parents[3] / "overgrowth-online")) / "Source"


def main():
    with tempfile.TemporaryDirectory() as directory:
        lib = Path(directory) / "libterrain.a"
        exe = Path(directory) / "compare"
        subprocess.run(["rustc", "--edition=2024", "-O", "--crate-type=staticlib",
                        HERE / "terrain.rs", "-o", lib], check=True)
        subprocess.run([os.getenv("CXX", "c++"), "-O2", "-ffp-contract=off", "-std=c++14",
                        "-I", SOURCE, HERE / "terrain.cpp", lib, "-lm", "-ldl", "-pthread",
                        "-o", exe], check=True)
        env = os.environ.copy()
        env.pop("TERRAIN_WORKERS", None)
        subprocess.run([exe], check=True, cwd=directory, env=env)
        env["TERRAIN_WORKERS"] = "4"
        subprocess.run([exe], check=True, cwd=directory, env=env)


if __name__ == "__main__":
    main()
