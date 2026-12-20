"""Compare all four scene removal paths with the original engine source."""
from pathlib import Path
import os
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
SOURCE = Path(os.getenv("OVERDONE_SOURCE", HERE.parents[2].parent / "overgrowth-online")).resolve() / "Source"


def main():
    scene = (SOURCE / "Main/scenegraph.cpp").read_text()
    start = scene.index("static bool RemoveObjFromList(")
    end = scene.index("void SceneGraph::UnlinkObject(", start)
    with tempfile.TemporaryDirectory() as work:
        out = Path(work)
        (out / "original.h").write_text(scene[start:end])
        lib = out / "libmembership.a"
        binary = out / "check"
        subprocess.run(["rustc", "--edition=2024", "--crate-type=staticlib", "-O",
                        HERE / "membership.rs", "-o", lib], check=True)
        subprocess.run([os.getenv("CXX", "c++"), "-std=c++14", "-I", out,
                        "-O2", HERE / "membership.cpp", lib, "-lm",
                        "-ldl", "-pthread", "-o", binary], check=True)
        subprocess.run([binary], check=True)


if __name__ == "__main__":
    main()
