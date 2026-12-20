"""Compare live item kernels with the fork's exact C++ expressions, headless."""
import argparse
import json
from pathlib import Path
import shlex
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from retarget import motion_source, BUILD, HERE, PROJECT, ROOT, cargo_libm
import item_motion

OUT = PROJECT / "target" / "item-motion-check"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--libm", type=Path, help="Use an existing libm .rlib")
    args = parser.parse_args()
    libm = args.libm.resolve() if args.libm else cargo_libm()
    OUT.mkdir(parents=True, exist_ok=True)
    source = (ROOT / item_motion.SOURCE).read_text()
    item_motion.patch(source)  # Reject stale excerpt ranges.
    lines = source.splitlines(keepends=True)

    def excerpt(start, end):
        return "".join(lines[start-1:end])

    # The fixture substitutes native body, camera and audio interfaces. Keep
    # the gameplay expressions and their order untouched.
    code = (excerpt(503, 517) + "} else { active_time_ = 0.f; }\n" + excerpt(538, 550)
            + excerpt(552, 604) + excerpt(1243, 1265))
    (OUT / "original.inc").write_text(code)
    (OUT / "glint.inc").write_text(excerpt(410, 427))
    (OUT / "hit.inc").write_text(excerpt(1164, 1168))
    modules = ("rig", "movement", "blend", "ragdoll", "collision", "camera",
               "scalar", "quaternions", "item_motion")
    code = motion_source(modules)
    (OUT / "check.rs").write_text(code)
    compiler = shlex.split((BUILD / "CMakeFiles/Overgrowth.dir/link.txt").read_text())[0]
    sources = [HERE / "tests/item_motion_check.cpp",
               *(ROOT / "Source/Math" / f"{name}.cpp"
                 for name in ("quaternions", "vec3math", "mat3", "mat4"))]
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
