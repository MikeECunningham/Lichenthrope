"""Compare full Bullet steps with the CMake reference and the live Rust implementation."""
import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import shlex
import struct
import subprocess
import sys

HERE = Path(__file__).resolve().parent
PROJECT = HERE.parent
ROOT = Path(os.environ.get("OVERDONE_SOURCE", PROJECT.parent / "overgrowth-online")).resolve()
BUILD = Path(os.environ.get("OVERDONE_BUILD", ROOT / "Build")).resolve()
OUT = PROJECT / "target" / "physics-check"
BULLET = BUILD / "bullet3-2.89/src"
LIBRARIES = ("BulletDynamics", "BulletCollision", "LinearMath")
sys.path.insert(0, str(HERE / "native"))
import strict_math
from solver_pool import patch_pool


def compile_flags(group):
    flags = []
    flag_file = BULLET / group / f"CMakeFiles/{group}.dir/flags.make"
    for line in flag_file.read_text().splitlines():
        key, _, options = line.partition(" = ")
        if key in ("CXX_DEFINES", "CXX_INCLUDES", "CXX_FLAGS"):
            flags.extend(shlex.split(options))
    return flags


def secondary_build(compiler):
    """Check C++ ABI, inlines and input construction with a second toolchain."""
    subprocess.run([compiler, *compile_flags("BulletDynamics"), "-fno-fast-math", "-ffp-contract=off",
                    "-c", HERE / "tests/bullet_trace.cpp", "-o", "second.o"], cwd=OUT, check=True)
    strict_math.redirect(OUT / "second.o")
    subprocess.run([compiler, "second.o", "-o", "independent", "libported.a", "-ldl", "-lpthread"],
                   cwd=OUT, check=True)


def prepare(compiler, integer=False):
    OUT.mkdir(parents=True, exist_ok=True)
    report = subprocess.check_output(
        ["cargo", "build", "--locked", "--release", "-p", "overgrowth-port",
         "--message-format=json-render-diagnostics"],
        cwd=PROJECT, text=True,
    )
    cargo = [json.loads(line) for line in report.splitlines()]
    cxx = shlex.split((BUILD / "CMakeFiles/Overgrowth.dir/link.txt").read_text())[0]
    flags = compile_flags("BulletDynamics")
    subprocess.run([cxx, *flags, "-c", HERE / "tests/bullet_trace.cpp", "-o", "trace.o"],
                   cwd=OUT, check=True)
    # Use the same pinned trigonometry to construct portable inputs. This
    # matters before the first step, e.g. when rotating a sweep shape.
    strict_math.redirect(OUT / "trace.o", OUT / "input.o")
    def library(name):
        return next(Path(f) for r in cargo if r["reason"] == "compiler-artifact"
                    and r["target"]["name"] == name for f in r["filenames"] if f.endswith(".rlib"))
    libm = library("libm")
    storage = library("lichenthrope_storage")
    native = [BULLET / name / f"lib{name}.a" for name in LIBRARIES]
    portable = [OUT / library.name for library in native]
    for src, dst in zip(native, portable):
        strict_math.redirect(src, dst)
    port = []
    # A stock shuffled solver carries random state across unrelated batches.
    # Use its historical policy for the exact native control and give the C++
    # portable reference just the same seed reset as the live Rust game.
    world = ROOT / "Projects/bullet3-2.89/src/BulletDynamics/Dynamics/btDiscreteDynamicsWorldMt.cpp"
    obj = OUT / "portable.o"
    subprocess.run([cxx, *flags, "-iquote", world.parent, "-x", "c++", "-c", "-", "-o", obj],
                   input=patch_pool(world.read_text()), cwd=OUT, text=True, check=True)
    strict_math.redirect(obj)
    for variant, libs, module, options in (
        ("native", native, None, []),
        ("control", port, "physics", ["--cfg", "lich_bullet_reference"]),
        ("portable", portable, "scalar", []),
        ("ported", port, "physics", []),
        *([("integer", port, "physics", ["-Clinker-plugin-lto=yes"])] if integer else []),
        ("optimized", port, "physics", ["-C", "target-cpu=native"]),
        ("checked", port, "physics", ["-C","opt-level=0", "-C","overflow-checks=on",
                                      "-C","debug-assertions=on"]),
    ):
        extras = []
        if module:
            extras = [f"lib{variant}.a"]
            # Compile the real workspace crate without the optional game
            # adapter. physics.rs is a module, no longer the crate root.
            source = HERE / ("physics/lib.rs" if module == "physics" else f"src/{module}.rs")
            if module == "physics":
                options.extend(["--extern", f"lichenthrope_storage={storage}",
                                "-L", f"dependency={storage.parent}"])
            subprocess.run(["rustc", "--crate-type=staticlib", "--edition=2024", "-C", "opt-level=3",
                            "-C", "panic=abort", "--extern", f"libm={libm}", *options,
                            "-o", *extras, source], cwd=OUT, check=True)
        if variant == "integer":
            tools = OUT / "arithmetic"
            subprocess.run(["cargo", "run", "--locked", "--offline", "-p", "lichenthrope-verify",
                            "--", "--archive", OUT / extras[0], "--tools", tools],
                           cwd=PROJECT, check=True)
            extras.insert(0, tools / "ops.o")
        overrides = [f"{variant}.o"] if variant == "portable" else []
        driver = "trace.o" if variant in ("native", "control") else "input.o"
        subprocess.run([cxx, driver, *overrides, "-o", variant, "-Wl,--start-group", *libs, *extras,
                        "-Wl,--end-group", "-ldl", "-lpthread"], cwd=OUT, check=True)

    if compiler:
        secondary_build(compiler)


def compare(name, parallel, mode, reference, binary, records=None):
    expected, actual = [
        subprocess.check_output([OUT / program, str(parallel), str(mode)], cwd=OUT)
        for program in (reference, binary)
    ]
    if records is not None and binary == "ported":
        records[name] = sha256(actual).hexdigest()
    return check(name, expected, actual)


def check(name, expected, actual):
    if not expected or len(expected) % 4:
        raise ValueError(f"Invalid reference output for {name}")
    if expected == actual:
        count = len(expected) // 4
        print(f"{name}  {count:,} values identical", flush=True)
        return count

    for suffix, data in (("original", expected), ("rust", actual)):
        (OUT / f"{name}-{suffix}.bin").write_bytes(data)
    first = next((i for i, (x, y) in enumerate(zip(expected, actual)) if x != y),
                 min(len(actual), len(expected)))
    index = first // 4

    def sample(data):
        if (index + 1) * 4 > len(data):
            return "end"
        return struct.unpack_from("f", data, index * 4)[0]

    print(f"{name}  first mismatch at value {index}: {sample(expected)} / {sample(actual)}",
          flush=True)
    return 0


def stress(compiler, records, integer=False):
    for mode, label in ((6, "ordinary"), (10, "sweeps"), (11, "shuffle"), (12, "reduction"),
                        (14, "jointed")):
        command = ["1", str(mode)]
        expected = subprocess.check_output([OUT / "ported", *command, "1"], cwd=OUT)
        records[f"stress-{label}"] = sha256(expected).hexdigest()
        configurations = [("ported", 2, False), ("ported", 4, True), ("ported", -1, True),
                          ("optimized", 4, True), ("checked", 2, True)]
        if compiler:
            configurations.append(("independent", 4, True))
        if integer:
            configurations.append(("integer", 4, True))
        for binary, threads, dirty in configurations:
            env = os.environ.copy()
            if dirty:
                env["LICH_TRACE_DIRTY"] = "1"
            name = f"stress-{label}-{binary}-{threads}"
            actual = subprocess.check_output([OUT / binary, *command, str(threads)], cwd=OUT, env=env)
            yield check(name, expected, actual)


def run():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--second-cxx", help="Also compile the trace harness with e.g. clang++")
    parser.add_argument("--verify", type=Path, help="Check portable trace hashes from another run or machine")
    parser.add_argument("--software", action="store_true",
                        help="Compare hardware arithmetic with the integer implementation")
    args = parser.parse_args()
    compiler = args.second_cxx
    known = json.loads(args.verify.read_text()) if args.verify else None
    records = {}
    prepare(compiler, args.software)
    arithmetic = []
    counts = []
    extra = []
    for parallel in (0, 1):
        cases = {0: "overdone", 1: "substeps", 2: "variable", 4: "compound", 7: "reports", 23: "gyro-contact"}
        cases.update({6: "four-workers"} if parallel else {
            3: "convex", 8: "queries", 9: "dynamic-meshes", 13: "strided-meshes",
            17: "feature-casts", 18: "batch-layout", 19: "tree-rebuilds",
            21: "six-axes", 22: "child-queries", 24: "gimpact-rebuilds", 25: "tree-roundtrip",
        })
        for mode, label in cases.items():
            name = ("mt-" if parallel else "serial-") + label
            for reference, binary in (("native", "control"), ("portable", "ported")):
                counts.append(compare(f"{name}-{binary}", parallel, mode, reference, binary, records))

            if args.software:
                arithmetic.append(compare(f"{name}-integer", parallel, mode, "ported", "integer"))
            if compiler:
                extra.append(compare(f"{name}-second-cxx", parallel, mode, "ported", "independent"))

    # Bullet 2.89 drops contacts from the linear compound fallback when its
    # parallel dispatcher rebuilds the list. Teardown can then segfault. Only
    # run the corrected path here, checking every index and the final count.
    subprocess.run([OUT / "ported", "1", "5"], cwd=OUT, stdout=subprocess.DEVNULL, check=True)
    print("mt-compound-fallback  teardown passed", flush=True)
    subprocess.run([OUT / "ported", "0", "15"], cwd=OUT, check=True)
    print("world registration and stale object indices passed", flush=True)
    for backend in ("ported", "checked", *(["independent"] if compiler else [])):
        subprocess.run([OUT / backend, "0", "20"], cwd=OUT, check=True)
    print("degenerate polyhedra, empty trees and cloning passed", flush=True)
    for backend in ("optimized", "checked", *(["independent"] if compiler else [])):
        counts.append(compare(f"collapsed-cone-{backend}", 0, 16, "ported", backend))
    print(f"{sum(counts):,} reference values matched in passing scenarios")
    checks = list(stress(compiler, records, args.software))
    if args.software:
        arithmetic.append(compare("collapsed-cone-integer", 0, 16, "ported", "integer"))
        print(f"{sum(arithmetic):,} integer arithmetic comparisons passed")
        counts.extend(arithmetic)
    print(f"{sum(checks):,} schedule and codegen comparisons passed")
    if compiler:
        print(f"{sum(extra):,} second compiler reference comparisons passed")
    counts.extend(checks)
    counts.extend(extra)
    if not all(counts):
        return 1
    if known is not None and records != known:
        for key in sorted(set(records) | set(known)):
            if known.get(key) != records.get(key):
                print(f"Trace mismatch in {key}  {known.get(key)} / {records.get(key)}")
        return 1
    output = OUT / "traces.json"
    output.write_text(json.dumps(records, indent=2, sort_keys=True) + "\n")
    print(f"{len(records)} portable SHA-256 traces in {output}")
    return 0


if __name__ == "__main__":
    sys.exit(run())
