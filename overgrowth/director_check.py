"""Compare Rust planning with the unmodified C++ headers on the same inputs."""
import os
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent
ROOT = Path(os.environ.get("OVERDONE_SOURCE", HERE.parents[1] / "overgrowth-online")).resolve()
OUT = HERE.parent / "target/director-check"
OUT.mkdir(parents=True,exist_ok=True)
sys.path.insert(0, str(HERE / "native"))
# Avoid importing this test driver as the native module.
import director
from test_libm import pinned_libm


def trace(port):
    name = "rust" if port else "original"
    src = (HERE / "tests/director_trace.cpp").read_text()
    command = ["c++","-std=c++14","-O3","-ffp-contract=off","-I",str(ROOT / "Source")]
    if port:
        src = director.patch(src,ROOT,"test_driver")
        # Use Cargo's libm build with the same feature selection as the client.
        libm = pinned_libm()
        subprocess.run(["rustc","--edition=2024","--crate-type=staticlib","-O","-C","panic=abort",
                        "--extern",f"libm={libm}",str(HERE/"game/src/director.rs"),"-o",str(OUT/"director.a")],check=True)
    path = OUT / (name + ".cpp")
    path.write_text(src)
    command += [str(path)]
    if port:
        command += [str(OUT/"director.a"),"-lpthread","-ldl"]
    executable = OUT / name
    subprocess.run(command+["-o",str(executable)],check=True)
    return subprocess.check_output([str(executable)])


if __name__=="__main__":
    expected,actual=trace(False),trace(True)
    assert len(actual)==len(expected)>0
    if expected!=actual:
        offset=next(i for i,(a,b) in enumerate(zip(expected,actual)) if a!=b)
        raise AssertionError(f"Director drift in sample {offset//(len(actual)//32768)} at byte {offset}")
    print("32,768 campaign and Survival director samples match,",len(actual),"bytes")
