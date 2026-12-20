"""Link the original C++ callers directly to the Rust game ABI under both math paths."""
import argparse
from array import array
import json
import math
from pathlib import Path
import shlex
import subprocess

from retarget import motion_source, BUILD, HERE, PROJECT, ROOT, cargo_libm
import quaternions

OUT = PROJECT / "target" / "quaternion-check"


def run(args):
    subprocess.run(args, cwd=BUILD, check=True)


def symbols(path):
    output = subprocess.check_output(["nm", "-g", "--defined-only", path], text=True)
    return {fields[2] for row in output.splitlines()
            if len(fields := row.split()) == 3 and fields[1] == "T"}


def check(reference, result, exact):
    expected = array("f", reference)
    actual = array("f", result)
    if len(expected) != 242 * 4096 or len(expected) != len(actual):
        raise AssertionError("Unexpected output size")
    count = len(expected) // 4096
    changed = 0
    nan_differences = 0
    worst = 0.0
    for index, (a, b) in enumerate(zip(expected, actual)):
        if math.isnan(a) and math.isnan(b):
            # The original divides by zero for a zero quaternion. Hardware
            # propagation of the NaN sign depends on instruction selection.
            if reference[4 * index:4 * index + 4] != result[4 * index:4 * index + 4]:
                nan_differences += 1
            continue
        if a == b and (a != 0 or math.copysign(1, a) == math.copysign(1, b)):
            continue
        changed += 1
        diff = abs(a - b)
        if not math.isfinite(diff) or exact or diff > 1e-5:
            sample, component = divmod(index, count)
            raise AssertionError(f"sample {sample}, component {component}: {a} != {b}")
        worst = max(diff, worst)
    print(f"{'Native' if exact else 'Portable'} math, {len(actual)} scalars, "
          f"{changed} numerical differences, max absolute error {worst:.9g}, "
          f"{nan_differences} different NaN bit patterns")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--libm", type=Path, help="Use an existing libm .rlib instead of running Cargo")
    args = parser.parse_args()
    libm = args.libm.resolve() if args.libm else cargo_libm()
    OUT.mkdir(parents=True, exist_ok=True)
    modules = ("rig", "movement", "blend", "ragdoll", "collision", "camera",
               "scalar", "quaternions")
    code = motion_source(modules, pose_abi=True)
    code += f'#[path="{HERE}/game/src/math/quaternions.rs"] mod game_abi;\n'
    (OUT / "check.rs").write_text(code)
    source = ROOT / quaternions.SOURCE
    (OUT / "quaternions.cpp").write_text(quaternions.patch(source.read_text()))
    cmake = BUILD / "CMakeFiles/Overgrowth.dir"
    compiler = shlex.split((cmake / "link.txt").read_text())[0]
    flags = [compiler, "-std=c++17", "-I", ROOT / "Source", "-iquote", source.parent,
             "-O2", "-fno-fast-math", "-ffp-contract=off", "-ffunction-sections",
             "-fdata-sections"]
    inputs = {"original": source, "bones": ROOT / "Source/Graphics/bonetransform.cpp", "adapter": OUT / "quaternions.cpp",
              "test": HERE / "tests/quaternion_check.cpp"}
    inputs.update({name: source.parent / f"{name}.cpp" for name in ("vec3math", "mat3", "mat4")})
    for name, path in inputs.items():
        run([*flags, "-c", path, "-o", OUT / f"{name}.o"])
    original = symbols(OUT / "original.o")
    adapter = symbols(OUT / "adapter.o")
    if not original or original != adapter:
        raise AssertionError(f"Different exported symbols {original ^ adapter}")
    print(f"{len(original)} exported C++ functions match")
    original.update(symbols(OUT / "bones.o"))
    print(f"{len(original)} functions including the pose ABI")
    link = [compiler, "-Wl,--gc-sections",
            *(OUT / f"{name}.o" for name in ("test", "vec3math", "mat3", "mat4"))]
    run([*link, OUT / "original.o", OUT / "bones.o", "-o", OUT / "original"])
    reference = subprocess.check_output([OUT / "original"])
    for exact in (True, False):
        run(["rustc", "--edition=2024", "-O", "-Adead_code", "--extern", f"libm={libm}",
             *(["--cfg", "lich_bullet_reference"] if exact else []),
             "--crate-type=staticlib", OUT / "check.rs", "-o", OUT / "libcheck.a"])
        missing = original - symbols(OUT / "libcheck.a")
        if missing:
            raise AssertionError(f"Missing Rust exports {sorted(missing)}")
        run([*link, OUT / "libcheck.a", "-ldl", "-lpthread",
             "-o", OUT / "converted"])
        check(reference, subprocess.check_output([OUT / "converted"]), exact)


if __name__ == "__main__":
    main()
