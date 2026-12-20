"""Compare the mesh simplifier's live handles and collapse order with Overdone."""
import os
from pathlib import Path
import subprocess
import tempfile

from geometry import HERE, ROOT, SOURCE


def build(work):
    source = (SOURCE / "Graphics/halfedge.cpp").read_text()
    functions = []
    for signature in ("bool operator<(const HalfEdgeNode", "void CollapseHalfEdge("):
        start = source.index(signature)
        functions.append(source[start:source.index("\n}", start)+2])
    (work / "collapse.inc").write_text("\n".join(functions))
    so = work / "costs.so"
    subprocess.run([os.getenv("CXX", "c++"), "-std=c++14", "-O2", "-fno-fast-math",
                    "-ffp-contract=off", "-shared", "-fPIC", "-Wl,-z,defs",
                    "-I", SOURCE, "-I", SOURCE.parent / "Libraries/glm-0.9.4.2",
                    "-I", work, HERE / "mesh_cost.cpp", "-o", so], check=True)
    return so


def main():
    with tempfile.TemporaryDirectory() as folder:
        so = build(Path(folder))
        case = "graphics::halfedge::cost::tests::original_collapse_order"
        result = subprocess.run(["cargo", "test", "--release", "--locked", "--offline", "-p",
                                 "lichenthrope-game", "--lib", "--", "--exact", case, "--nocapture"],
                                cwd=ROOT, env={**os.environ, "LICH_EDGE_REFERENCE": str(so)},
                                capture_output=True, text=True)
        if result.returncode or "1 passed" not in result.stdout:
            raise RuntimeError(result.stderr[-2500:] + result.stdout[-1800:])
        print(next(line for line in result.stdout.splitlines() if line.startswith("Compared ")))


if __name__ == "__main__":
    main()
