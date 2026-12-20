"""Exercise the same body and matrix operations through Rust and the SDK."""
import json
import os
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
SOURCE = Path(os.getenv("OVERDONE_SOURCE", ROOT.parent / "overgrowth-online")).resolve()


def main():
    with tempfile.TemporaryDirectory() as directory:
        lib = Path(directory) / "liboperations.a"
        binary = Path(directory) / "check"
        cargo = subprocess.check_output(["cargo", "build", "--offline", "--locked", "--release",
                                         "--message-format=json", "-p", "lichenthrope-physics"],
                                        cwd=ROOT, text=True)
        physics = next(Path(file) for event in map(json.loads, cargo.splitlines())
                       if event["reason"] == "compiler-artifact"
                       and event["target"]["name"] == "lichenthrope_physics"
                       for file in event["filenames"] if file.endswith(".rlib"))
        subprocess.run(["rustc", "--edition=2024", "-O", "--crate-type=staticlib",
                        "--extern", f"lichenthrope_physics={physics}", "-L",
                        f"dependency={physics.parent / 'deps'}", HERE / "body.rs", "-o", lib], check=True)
        subprocess.run([os.environ.get("CXX", "c++"), "-O2", "-std=c++17", "-ffp-contract=off",
                        "-fno-fast-math", "-isystem", SOURCE / "Projects/bullet3-2.89/src",
                        HERE / "body.cpp", HERE / "world.cpp", HERE / "shapes.cpp", HERE / "surface.cpp", lib, "-lm", "-ldl", "-pthread", "-o", binary], check=True)
        subprocess.run([binary], check=True)


if __name__ == "__main__":
    main()
