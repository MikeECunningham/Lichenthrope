"""Use the same C++ callers for the native reference and Rust ABI."""
from pathlib import Path
import os
import shlex
import subprocess
from direct_units import UNITS
from test_libm import pinned_libm
from check_crates import workspace_crate

HERE=Path(__file__).resolve().parents[1]
ROOT=Path(os.environ.get("OVERDONE_SOURCE",HERE.parents[1]/"overgrowth-online")).resolve()
BUILD=Path(os.environ.get("OVERDONE_BUILD",ROOT/"Build")).resolve()
OUT=HERE.parent/"target/engine-math"
OUT.mkdir(parents=True,exist_ok=True)
cpp=shlex.split(os.environ.get("CXX","c++"))
subprocess.run(["rustc","--edition=2024","--crate-type=staticlib","--cfg","lich_bullet_reference",
                "-O","-C","panic=abort","-Adead_code","--extern","libm="+str(pinned_libm()),
                *workspace_crate("getrandom@0.3.4"),
                HERE/"tests/support/engine_math.rs", "-o", OUT/"math.a"],check=True)
objects=shlex.split((BUILD/"CMakeFiles/Overgrowth.dir/link.txt").read_text())
originals=[]
for module in ("engine_math", "pcg", "flags"):
    for unit in UNITS[module]:
        obj,=[arg for arg in objects if arg.endswith(f"/Source/{unit}.cpp.o")]
        originals.append(BUILD/obj)


def run(rust):
    exe=OUT/("rust" if rust else "native")
    link=[OUT/"math.a","-Wl,--wrap=srand","-Wl,--wrap=rand","-ldl","-lpthread"] if rust else originals
    subprocess.run([*cpp,"-std=c++14","-I",ROOT/"Source","-ffunction-sections","-Wl,--gc-sections",
                    "-O3","-ffp-contract=off",HERE/"tests/engine_math_trace.cpp",
                    ROOT/"Source/Math/quaternions.cpp",*link,"-o",exe],check=True)
    return subprocess.check_output([exe],timeout=20)


native, rust=run(False),run(True)
assert len(native)==len(rust)>0
if native!=rust:
    i=next(i for i,(x,y) in enumerate(zip(native,rust)) if x!=y)
    raise AssertionError(f"first difference at (case, byte) {divmod(i,len(rust)//8192)}")
print("8,192 vector, rotation, wind, flag and random stream cases match,",len(rust),"bytes")
