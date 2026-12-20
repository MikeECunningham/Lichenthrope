"""Check actual C++ callers against the original CMake objects and the direct Rust exports."""
import argparse
from hashlib import sha256
from pathlib import Path
import os
import shlex
import subprocess
from presentation_units import UNITS

HERE = Path(__file__).resolve().parents[1]
ROOT = Path(os.environ.get("OVERDONE_SOURCE", HERE.parents[1] / "overgrowth-online")).resolve()
BUILD = Path(os.environ.get("OVERDONE_BUILD", ROOT / "Build")).resolve()
TARGET = BUILD / "CMakeFiles/Overgrowth.dir"
OUT = HERE.parent / "target" / "presentation-check"


def exported(path):
    lines = subprocess.check_output(["nm", "-g", "--defined-only", path], text=True)
    return {row[-1] for line in lines.splitlines()
            if len(row := line.split()) == 3 and row[1] in "TDBR"}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sanitize", action="store_true",
                        help="Build the native test caller with ASan and UBSan.")
    args = parser.parse_args()
    instrumentation = ["-fsanitize=address,undefined"] if args.sanitize else []
    OUT.mkdir(parents=True, exist_ok=True)
    objects = shlex.split((TARGET / "link.txt").read_text())
    compiler = shlex.split(os.environ.get("CXX", objects[0]))
    original = []
    for unit, expected in UNITS["presentation"].items():
        source = f"Source/{unit}.cpp"
        if sha256((ROOT / source).read_bytes()).hexdigest() != expected:
            raise ValueError(f"{unit} changed. Review the Rust exports.")
        obj, = [s for s in objects if s.endswith(f"/{source}.o")]
        original.append(BUILD / obj)

    flags = []
    for line in (TARGET / "flags.make").read_text().splitlines():
        key, _, data = line.partition(" = ")
        if key in ("CXX_INCLUDES", "CXX_FLAGS", "CXX_DEFINES"):
            flags += shlex.split(data)
    caller = OUT / "presentation_trace.o"
    subprocess.run([*compiler, *flags, *instrumentation, "-g0", "-UNDEBUG", "-ffp-contract=off",
                    "-ffunction-sections", "-fdata-sections", "-c",
                    HERE / "tests/presentation_trace.cpp", "-o", caller], check=True, cwd=BUILD)
    rust = OUT / "presentation.a"
    obj = OUT / "presentation.o"
    subprocess.run(["rustc", "--edition=2024", "-O", "--crate-type=staticlib", "-Cpanic=abort",
                    "-Ccodegen-units=1", HERE / "tests/fixtures/presentation_trace.rs",
                    f"--emit=link={rust},obj={obj}"], check=True)
    required = set().union(*(exported(path) for path in original))
    missing = required - exported(obj)
    if missing:
        raise AssertionError(f"Missing original symbols: {sorted(missing)}")

    def run(name, inputs):
        exe = OUT / name
        subprocess.run([*compiler, *instrumentation, "-Wl,--gc-sections", caller, *inputs,
                        BUILD / "crnlib/libcrnlib.a", "-ldl", "-lpthread", "-o", exe], check=True)
        return subprocess.check_output([exe], timeout=30)

    reference = run("native", original)
    translated = run("rust", [rust])
    if not reference or reference != translated:
        diff = next((i for i, (a, b) in enumerate(zip(reference, translated)) if a != b),
                    min(len(reference), len(translated)))
        raise AssertionError(f"Mismatch at byte {diff}, original {reference[diff:diff+12].hex()}, "
                             f"Rust {translated[diff:diff+12].hex()}")
    print(f"Verified {len(required)} exports and matched {len(reference):,} bytes of "
          "atlas, colour, texture weight and renderer state traces.")


if __name__ == "__main__":
    main()
