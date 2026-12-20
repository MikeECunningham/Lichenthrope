"""Check the editor voxel preview against the source game on identical meshes."""
import os
from pathlib import Path
import shlex
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
PROJECT = HERE.parent.parent
SOURCE = Path(os.environ.get("OVERDONE_SOURCE", PROJECT.parent / "overgrowth-online")) / "Source"


def main():
    cpp = (SOURCE / "AI/navmesh.cpp").read_text()
    preview = cpp[cpp.index("bool Convex2DCollide"):cpp.index("void NavMesh::CalcNavMesh")]
    draw = "DebugDraw::Instance()->AddLines(debug_line_vertices, debug_line_indices, vec4(1.0f), _persistent, _DD_NO_FLAG);"
    if preview.count(draw) != 1:
        raise ValueError("the reference renderer call has changed")
    preview = "namespace {\n" + preview.replace(
        draw, "coordinates.swap(debug_line_vertices); indices.swap(debug_line_indices);")
    target = PROJECT / "target" / "voxel-preview"
    target.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=target) as tmp:
        directory = Path(tmp)
        (directory / "preview.inc").write_text(preview)
        subprocess.run(["rustc", "--edition=2024", "--crate-type=staticlib", "-O", "-C", "panic=abort",
                        HERE / "fixtures/voxel_preview.rs", "-o", directory / "preview.a"], check=True)
        subprocess.run([*shlex.split(os.environ.get("CXX", "c++")), "-O2", "-ffp-contract=off",
                        "-std=c++17", "-I", SOURCE, "-I", directory, HERE / "voxel_preview.cpp",
                        directory / "preview.a", "-lpthread", "-ldl", "-o", directory / "compare"], check=True)
        subprocess.run([directory / "compare"], check=True)


if __name__ == "__main__":
    main()
