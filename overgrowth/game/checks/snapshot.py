"""Compare production Rust SDK entry points and Overdone character streams."""
import os
from pathlib import Path
import subprocess
import tempfile

from geometry import HERE, SOURCE, libraries, links


def main():
    with tempfile.TemporaryDirectory() as folder:
        work = Path(folder)
        lib = work / "stream.a"
        crates = libraries("lichenthrope-game", cfg="lich_snapshot_fixture")
        pinned = work / "math.a"
        wrappers = b"""
#[unsafe(no_mangle)]
pub extern "C" fn __wrap_acosf(x:f32)->f32 {libm::acos(x as f64) as f32}
#[unsafe(no_mangle)]
pub extern "C" fn __wrap_sinf(x:f32)->f32 {libm::sin(x as f64) as f32}
#[unsafe(no_mangle)]
pub extern "C" fn __wrap_exp(x:f64)->f64 {libm::exp(x)}
"""
        subprocess.run(["rustc", "--edition=2024", "-O", "--crate-type=staticlib",
                        *links(crates, "libm"), "--crate-name", "test_math", "-", "-o", pinned],
                       input=wrappers, check=True)
        subprocess.run(["rustc", "--edition=2024", "-O", "--crate-type=staticlib",
                        *links(crates, "lichenthrope_game"), "--crate-name", "test_stream",
                        "-", "-o", lib], input=b"extern crate lichenthrope_game;", check=True)
        flags = [os.environ.get("CXX", "c++"), "-O2", "-std=c++17", "-ffp-contract=off",
                 "-fno-fast-math", "-ffunction-sections", "-fdata-sections", "-I", SOURCE,
                 HERE / "snapshot.cpp"]
        sources = [SOURCE / "Online/char_snapshot.cpp",
                   *(SOURCE / "Math" / f"{src}.cpp" for src in ("quaternions", "mat3", "mat4", "vec3math"))]
        outputs = []
        reference = ["-DAUTHORITY_HEALTH", *sources]
        portable = [*reference, "-fno-builtin-sinf", "-fno-builtin-acosf", "-fno-builtin-exp",
                    "-Wl,--wrap=acosf,--wrap=sinf,--wrap=exp", pinned]
        for name, files in (("game", [lib]), ("pinned", portable), ("original", reference)):
            binary = work / name
            subprocess.run([*flags, *files, "-Wl,--gc-sections", "-lm", "-ldl", "-pthread",
                            "-o", binary], check=True)
            outputs.append(subprocess.check_output([binary]).splitlines())
        game, control, original = outputs
        assert len(game) == len(original) == len(control) and game
        for n, (found, expected) in enumerate(zip(game, control)):
            if found != expected:
                index = next((i for i, (a, b) in enumerate(zip(found, expected)) if a != b),
                             min(len(found), len(expected)))
                raise AssertionError((n, found[:30], index, found[index:index+56], expected[index:index+56]))
        # Packet bytes, validity, clocks and roots must match even against
        # native libm. Only the final four floats of an interpolated bone
        # use single-precision native trigonometry in the original.
        count, peak = 0, 0.
        for n, (found, expected) in enumerate(zip(game, original)):
            if found != expected:
                a, b = found.split(), expected.split()
                assert a[0] == b"sample.bone" and a[:-4] == b[:-4], (n, found, expected)
                for x, y in zip(a[-4:], b[-4:]):
                    error = abs(float.fromhex(x.decode()) - float.fromhex(y.decode()))
                    assert error <= 5e-7, (n, x, y, error)
                    count += int(x != y)
                    peak = max(peak, error)
        print(f"{flags[0]} matched {len(game)} character stream checks with pinned math. "
              f"Native math differed on {count} interpolated components, peak {peak:.3g}.")


if __name__ == "__main__":
    main()
