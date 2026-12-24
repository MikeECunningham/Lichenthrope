"""Exercise the original and translated Recast mesh paths with identical C++ callers."""
import os
from pathlib import Path
import subprocess
from check_crates import workspace_crate
import shlex
import nav_input
import nav_obj

HERE = Path(__file__).resolve().parents[1]
ROOT = Path(os.environ.get("OVERDONE_SOURCE",HERE.parents[1]/"overgrowth-online")).resolve()
BUILD = Path(os.environ.get("OVERDONE_BUILD",ROOT/"Build")).resolve()
RECAST = ROOT/"Libraries/recastnavigation"
OUT = HERE.parent/"target/nav-geometry"
OUT.mkdir(parents=True,exist_ok=True)
cpp = shlex.split(os.environ.get("CXX","c++"))
rust = "".join(f'#[path="{HERE}/src/{name}.rs"] mod {name};\n'
               for name in ("collision","nav_chunks","nav_input"))
subprocess.run(["rustc", *workspace_crate("lichenthrope-storage"), *workspace_crate("radsort"),
                "--edition=2024","--crate-type=staticlib","-O","-Adead_code",
                "-C","panic=abort","-","-o",OUT/"index.a"],input=rust,text=True,check=True)


def trace(translated):
    exe = OUT/("port" if translated else "original")
    units = []
    for module in (nav_input,nav_obj):
        src = (ROOT/module.SOURCE).read_text()
        if translated:
            src = module.patch(src)
        if module == nav_input:
            src = src.split("void InputGeom::addOffMeshConnection")[0]
            src = src.replace("#include <Logging/logdata.h>","#include <iostream>")
        unit = OUT/(module.__name__+".cpp")
        unit.write_text(src)
        units.append(unit)
    link = [OUT/"index.a","-ldl","-lpthread"] if translated else [ROOT/"Source/AI/chunky_tri_mesh.cpp"]
    subprocess.run([*cpp,"-std=c++14","-I",ROOT/"Source","-I",ROOT/"Source/AI",
                    "-I",RECAST/"Recast/Include","-I",RECAST/"Detour/Include",
                    "-O2","-ffp-contract=off",HERE/"tests/nav_geometry_trace.cpp",
                    *units,*link,BUILD/"recastnavigation/libRecast.a","-o",exe],check=True)
    return subprocess.check_output([exe],cwd=OUT,timeout=30)


original,port = trace(False),trace(True)
if original!=port:
    mismatch = next((i for i,(a,b) in enumerate(zip(original,port)) if a!=b),min(len(original),len(port)))
    raise AssertionError(f"first different byte {mismatch}, sizes {len(original)} and {len(port)}")
print("48 meshes, 144 trees and 110,592 navigation queries match,",len(port),"bytes")
