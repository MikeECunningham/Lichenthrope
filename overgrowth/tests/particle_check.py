"""Compare live particle kernels with the fork's exact C++ expressions, headless."""
import argparse
import json
from pathlib import Path
import shlex
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from retarget import motion_source, BUILD, HERE, PROJECT, ROOT
from test_libm import pinned_libm
import particles

OUT = PROJECT / "target" / "particle-check"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--libm", type=Path, help="Use an existing libm .rlib")
    args = parser.parse_args()
    libm = args.libm.resolve() if args.libm else pinned_libm()
    OUT.mkdir(parents=True, exist_ok=True)
    source = (ROOT / particles.SOURCE).read_text()
    particles.patch(source)  # Reject stale excerpt ranges.
    lines = source.splitlines(keepends=True)

    def excerpt(start, end):
        return "".join(lines[start-1:end])

    # Substitute native services (texture readers, scene and camera), keeping
    # unmodified spawn, step, interpolation and draw logic as the oracle.
    for name, first, last in (("spawn",1343,1370), ("step",678,758), ("interp",950,953),
                              ("instance",1131,1203), ("quad",426,547), ("ribbon",568,646),
                              ("normal",785,805), ("decal",809,838)):
        (OUT / f"stock_{name}.inc").write_text(excerpt(first,last))
    wind = (ROOT / "Source/Physics/physics.cpp").read_text()
    start = wind.index("vec3 Physics::GetWind(")
    (OUT / "wind.inc").write_text(wind[start:wind.index("\n}", start) + 2])
    code = motion_source(("movement", "scalar", "quaternions"))
    # The game uses native Rust layouts. Only the standalone ABI fixture
    # needs stable field offsets for the C++ driver. Use the live functions.
    model = (HERE / "game/src/graphics/particles/model.rs").read_text()
    (OUT / "model.rs").write_text(model.replace("pub(super) struct ", "#[repr(C)]\npub(super) struct "))
    code += 'extern crate self as lichenthrope_physics;\nmod model;\n'
    code += (HERE / "tests/fixtures/particles.rs").read_text()
    (OUT / "check.rs").write_text(code)
    compiler = shlex.split((BUILD / "CMakeFiles/Overgrowth.dir/link.txt").read_text())[0]
    sources = [HERE / "tests/particle_check.cpp",
               *(ROOT / "Source/Math" / f"{name}.cpp"
                 for name in ("quaternions", "vec3math", "mat3", "mat4", "enginemath"))]
    flags = [compiler, "-std=c++17", "-I", ROOT / "Source", "-iquote", OUT, "-O2",
             "-fno-fast-math", "-ffp-contract=off", "-ffunction-sections", "-fdata-sections"]
    for path in sources:
        subprocess.run([*flags, "-c", path, "-o", OUT / path.with_suffix(".o").name], check=True)
    for exact in (True, False):
        subprocess.run(["rustc", "--edition=2024", "-O", "-Adead_code", "--extern", f"libm={libm}",
                        *(["--cfg", "lich_bullet_reference"] if exact else []),
                        "--crate-type=staticlib", OUT / "check.rs", "-o", OUT / "libcheck.a"], check=True)
        subprocess.run([compiler, "-Wl,--gc-sections",
                        *(OUT / path.with_suffix(".o").name for path in sources),
                        OUT / "libcheck.a", "-ldl", "-lpthread", "-o", OUT / "check"], check=True)
        subprocess.run([OUT / "check", "native" if exact else "portable"], check=True)


if __name__ == "__main__":
    main()
