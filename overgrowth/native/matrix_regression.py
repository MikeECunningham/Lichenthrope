"""Compare Overdone's unmodified mat3/mat4 with both Rust math paths.

Requires the normal workspace build's pinned libm artifact, no game or assets.
"""
import json
import math
import os
from pathlib import Path
import shlex
from struct import iter_unpack
import subprocess

import mat3
import mat4

HERE = Path(__file__).resolve().parent.parent
ROOT = Path(os.environ.get("OVERDONE_SOURCE", HERE.parent.parent / "overgrowth-online")).resolve()
TARGET = Path(os.environ.get("CARGO_TARGET_DIR", HERE.parent / "target")).resolve()
OUT = TARGET / "matrix-check"


def libm():
    for profile in ("release", "debug"):
        for path in sorted((TARGET / profile / "deps").glob("liblibm-*.rlib")):
            metadata = path.parents[1] / ".fingerprint" / path.stem[3:] / "lib-libm.json"
            if metadata.exists() and "force-soft-floats" in json.loads(metadata.read_text())["features"]:
                return path
    raise FileNotFoundError("Build lichenthrope-client before running the matrix comparison")


def run(*cmd, source=None):
    subprocess.run(cmd, cwd=OUT, text=True, input=source, check=True)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    cxx = shlex.split(os.environ.get("CXX", "c++"))
    source = ROOT / "Source"
    flags = ["-std=c++17", "-I", source, "-I", source / "Math", "-O2", "-ffp-contract=off",
             "-ffunction-sections", "-fdata-sections"]
    run(*cxx, *flags, "-c", HERE / "tests/matrix_trace.cpp", "-o", "trace.o")
    for adapter in (mat3, mat4):
        path = ROOT / adapter.SOURCE
        run(*cxx, *flags, "-x", "c++", "-c", "-", "-o", adapter.__name__ + ".o",
            source=adapter.patch(path.read_text()))
    run(*cxx, *flags, "trace.o", *(source / "Math" / f"{file}.cpp"
        for file in ("mat3", "mat4", "enginemath", "vec3math")), "-Wl,--gc-sections", "-o", "original")
    rust = f'''mod physics {{ #[path="{HERE}/src/scalar.rs"] pub mod scalar; }}
               mod job {{ pub fn presenting()->bool {{cfg!(lich_bullet_reference)}} }}
               mod graphics {{ #[path="{HERE}/game/src/graphics/transform.rs"] pub mod transform; }}
               #[path="{HERE}/game/src/math/matrix.rs"] mod matrix;
               #[path="{HERE}/native/matrix_bridge.rs"] mod matrix_bridge;
               #[path="{HERE}/tests/cluster/bridge.rs"] mod cluster_bridge;'''
    for tag, options in [("host", ["--cfg", "lich_bullet_reference"]), ("pinned", [])]:
        run("rustc", "--edition=2024", "--crate-type=staticlib", "-O", "-C", "panic=abort",
            "--extern", f"libm={libm()}", *options, "-", "-o", "matrix.a", source=rust)
        run(*cxx, "trace.o", "mat3.o", "mat4.o", "matrix.a", "-ldl", "-lpthread", "-o", tag)

    run(*cxx, *flags, HERE / "tests/cluster_trace.cpp", source / "Math/mat4.cpp",
        "matrix.a", "-Wl,--gc-sections", "-ldl", "-lpthread", "-o", "cluster")
    run(OUT / "cluster")

    def trace(name):
        return subprocess.check_output([OUT / name], timeout=30)

    expected = trace("original")
    host = trace("host")
    pinned = trace("pinned")
    assert len(expected) == len(host) == len(pinned) and len(expected) > 0
    if host != expected:
        index = next(i for i, (a, b) in enumerate(zip(host, expected)) if a != b) // 4
        raise AssertionError(f"Host math mismatch at float {index}, case {index * 4 * 2048 // len(host)}")
    assert trace("pinned") == pinned
    drift = 0
    for index, ((x,), (y,)) in enumerate(zip(iter_unpack("f", expected), iter_unpack("f", pinned))):
        if x == y or (math.isnan(x) and math.isnan(y)):
            continue
        if not math.isclose(x, y, rel_tol=1e-6, abs_tol=1e-6):
            raise AssertionError(f"Pinned math mismatch at float {index}: {x} vs {y}")
        drift += 1
    print(f"{len(expected)//4} float results matched C++ bitwise with host math. "
          f"Pinned math repeatable with {drift} rounding differences within tolerance.")


if __name__ == "__main__":
    main()
