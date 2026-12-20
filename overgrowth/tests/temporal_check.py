"""Compare temporal history and upscaling decisions with the fork's exact C++ expressions, headless."""
import argparse
import json
from pathlib import Path
import shlex
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from retarget import motion_source, BUILD, HERE, PROJECT, ROOT, cargo_libm
import temporal

OUT = PROJECT / "target" / "temporal-check"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--libm", type=Path, help="Use an existing libm .rlib")
    args = parser.parse_args()
    libm = args.libm.resolve() if args.libm else cargo_libm()
    OUT.mkdir(parents=True, exist_ok=True)
    source = (ROOT / temporal.SOURCE).read_text()
    header = (ROOT / temporal.SOURCE).with_suffix(".h").read_text()
    modes = header[header.index("enum Mode"):header.index("// The setting as Graphics")]
    for name, body in (("original", source), ("rust", temporal.patch(source))):
        # Keep every function and branch. Supply the same clock and hardware events.
        excerpt = body[body.index("namespace Temporal {"):]
        excerpt = excerpt.replace("namespace Temporal {", f"namespace {name} {{\n" + modes)
        excerpt = excerpt.replace("std::chrono::steady_clock::now()", "render_time")
        (OUT / f"{name}.inc").write_text(excerpt)
    for adapter, frame in (("ngx", "DlssFrame"), ("ffx", "FsrFrame")):
        vk = (ROOT / f"Source/Graphics/Vulkan/vk_{adapter}.h").read_text()
        start = vk.index(f"struct {frame}")
        (OUT / f"{adapter}.inc").write_text(vk[start:vk.index("\n};", start)+3])
    modules = ("rig", "movement", "blend", "ragdoll", "collision", "camera",
               "scalar", "quaternions", "temporal")
    code = motion_source(modules)
    (OUT / "check.rs").write_text(code)
    compiler = shlex.split((BUILD / "CMakeFiles/Overgrowth.dir/link.txt").read_text())[0]
    sources = [HERE / "tests/temporal_check.cpp",
               *(ROOT / "Source/Math" / f"{name}.cpp"
                 for name in ("quaternions", "vec3math", "mat3", "mat4", "enginemath"))]
    flags = [compiler, "-std=c++17", "-I", ROOT / "Source", "-iquote", OUT, "-O2",
             "-isystem", ROOT / "Libraries/glm-0.9.4.2", "-fno-fast-math", "-ffp-contract=off", "-ffunction-sections", "-fdata-sections"]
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
