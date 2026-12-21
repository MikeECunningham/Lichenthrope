"""Run with python3 -B overgrowth/native/impulse_regression.py after the reference CMake build.

Compare the reference libraries and the Rust solver under the same portable math.
Exercise reversed, multiworker and malloc-perturbed schedules separately.
"""

import os
from pathlib import Path
import shlex
import subprocess

from test_libm import physics_dependencies
from strict_math import redirect

HERE = Path(__file__).resolve().parent
PROJECT = HERE.parent.parent
ROOT = Path(os.environ.get("OVERDONE_SOURCE", PROJECT.parent / "overgrowth-online")).resolve()
BUILD = Path(os.environ.get("OVERDONE_BUILD", ROOT / "Build")).resolve()
BULLET = BUILD / "bullet3-2.89/src"
OUT = PROJECT / "target" / "solver-check"


def compile_drivers():
    OUT.mkdir(parents=True, exist_ok=True)
    cxx = shlex.split((BUILD / "CMakeFiles/Overgrowth.dir/link.txt").read_text())[0]
    flags = []
    for line in (BULLET / "BulletDynamics/CMakeFiles/BulletDynamics.dir/flags.make").read_text().splitlines():
        name, _, args = line.partition(" = ")
        if name in ("CXX_DEFINES", "CXX_INCLUDES", "CXX_FLAGS"):
            flags.extend(shlex.split(args))

    def run(*args, source=None):
        subprocess.run(args, cwd=BUILD, check=True, text=True, input=source)

    libm, dependencies = physics_dependencies()
    common = ["rustc", "--edition=2024", "--crate-type=staticlib", "-C", "panic=abort",
              "-O", "--extern", f"libm={libm}"]
    libs = []
    for name in ("BulletDynamics", "BulletCollision", "LinearMath"):
        path = OUT / f"lib{name}.a"
        redirect(BULLET / name / path.name, path)
        libs.append(path)
    run(cxx, *flags, "-c", HERE / "impulse_regression.cpp", "-o", OUT / "scene.o")
    redirect(OUT / "scene.o")
    for variant, module, archives in (("reference", "scalar", libs), ("port", "physics", [])):
        lib = OUT / f"{module}.a"
        source = "physics/lib.rs" if module == "physics" else f"src/{module}.rs"
        run(*common, *(dependencies if module == "physics" else []), HERE.parent / source, "-o", lib)
        run(cxx, OUT / "scene.o", *archives, lib, "-ldl", "-lpthread", "-o", OUT / variant)


def trace(variant, workers, large, mode, perturb=0):
    env = os.environ.copy()
    env.pop("MALLOC_PERTURB_", None)
    if perturb:
        env["MALLOC_PERTURB_"] = str(perturb)
    result = subprocess.run([OUT / variant, str(workers), str(large), str(mode)], cwd=OUT,
                            env=env, stdout=subprocess.PIPE, timeout=60)
    if result.returncode == 77 and workers > 1:
        return None
    result.check_returncode()
    expected = 13 * (10986 + bool(mode & 16)) * 4
    if len(result.stdout) != expected:
        raise ValueError(f"Trace size {len(result.stdout)}, expected {expected}")
    return result.stdout


def compare(label, expected, actual):
    if actual == expected:
        return
    index = next(i for i, (a, b) in enumerate(zip(expected, actual)) if a != b) // 4
    step, field = divmod(index, len(expected) // (13 * 4))
    raise AssertionError(f"{label} diverged at step {step}, float {field}")


def main():
    compile_drivers()
    workers = [2, 4, 8]
    for large, kind in enumerate(("island pool", "batched solver")):
        for mode in (0, 3, 4, 7, 20, 23, 36, 55, 64, 67):
            label = f"{kind} mode {mode}"
            expected = trace("port", 1, large, mode)
            # Match stock Bullet where we haven't intentionally changed pool
            # seeds, moving-platform revisions or grid ownership of locked X.
            if not (mode & 16 or (mode & 4 and not large) or (mode & 32 and large)):
                compare(label + " C++ control", expected, trace("reference", 1, large, mode))
            compare(label + " reverse dispatch", expected, trace("port", 0, large, mode, 113))
            for count in workers.copy():
                actual = trace("port", count, large, mode, 255 - count)
                if actual is None:
                    workers.remove(count)
                    continue
                compare(f"{label} with {count} workers", expected, actual)
            print(f"{label} passed with workers {[1, *workers]} and reversed dispatch", flush=True)


if __name__ == "__main__":
    main()
