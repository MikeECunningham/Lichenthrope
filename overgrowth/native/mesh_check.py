"""Run the original Model geometry and its replacement on the same input."""
from pathlib import Path
import os
import shlex
import subprocess
import mesh

HERE = Path(__file__).resolve().parents[1]
ROOT = Path(os.environ.get("OVERDONE_SOURCE", HERE.parents[1] / "overgrowth-online")).resolve()
BUILD = Path(os.environ.get("OVERDONE_BUILD", ROOT / "Build")).resolve()
OUT = HERE.parent / "target/mesh-check"
OUT.mkdir(exist_ok=True, parents=True)
cpp = shlex.split(os.environ.get("CXX", "c++"))
def module(name):
    src = HERE / ("game/src" if name in ("mesh", "terrain", "diagnostics") else "src")
    return f'#[path="{src}/{name}.rs"] mod {name};\n'


modules = "".join(module(name) for name in ('mesh', 'collision'))
subprocess.run(["rustc", "--edition=2024", "--crate-type=staticlib", "-O", "-C", "panic=abort",
                "-Adead_code", "-", "-o", OUT/"mesh.a"], check=True, text=True, input=modules)
source = (ROOT / mesh.SOURCE).read_text()
mesh.patch(source)
link = shlex.split((BUILD/"CMakeFiles/Overgrowth.dir/link.txt").read_text())


def run(rust):
    exe = OUT/("rust" if rust else "native")
    if rust:
        impl = Path(mesh.__file__).with_suffix(".inc").read_text()
        objects = [OUT/"mesh.a", "-ldl", "-lpthread"]
    else:
        impl = "\n".join(source[source.index(a):source.index(b) if b else None]
                         for a, b in [("struct TriData {", "const unsigned _vertex_cache_size"),
                                      ("class TriScoreSorter", "void Model::SortTrianglesBackToFront("),
                                      *mesh.BLOCKS])
        objects = [BUILD/arg for arg in link if arg.endswith(("/Internal/collisiondetection.cpp.o",
                                                            "/Math/vec3math.cpp.o"))]
    (OUT/"implementation.inc").write_text(impl)
    subprocess.run([*cpp, "-std=c++14", "-I", ROOT/"Source", "-I", OUT, "-O3", "-ffp-contract=off",
                    HERE/"tests/mesh_trace.cpp", *objects, "-o", exe], check=True)
    return subprocess.check_output([exe],timeout=30)


native, rust = run(False), run(True)
assert len(native)==len(rust)>0
if native != rust:
    i=next(i for i,(x,y) in enumerate(zip(native,rust)) if x!=y)
    raise AssertionError(f"First difference at byte {i}: {native[i:i+8].hex()} vs {rust[i:i+8].hex()}")
print("2,048 mesh cases and 32,768 ray tests match,", len(rust), "bytes")
