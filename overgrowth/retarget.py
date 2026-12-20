"""Compare the shipping Rust retargeter to the fork's C++ code without a window."""
import argparse
import json
import os
from pathlib import Path
import shlex
import subprocess
import sys

HERE = Path(__file__).resolve().parent
PROJECT = HERE.parent
ROOT = Path(os.environ.get("OVERDONE_SOURCE", PROJECT.parent / "overgrowth-online")).resolve()
BUILD = Path(os.environ.get("OVERDONE_BUILD", ROOT / "Build")).resolve()
OUT = PROJECT / "target" / "retarget-check"
sys.path.insert(0, str(HERE / "native"))
import blend


def cargo_libm():
    report = subprocess.check_output(
        ["cargo", "build", "--locked", "--release", "-p", "overgrowth-port",
         "--message-format=json-render-diagnostics"],
        cwd=PROJECT, text=True,
    )
    return next(path for msg in map(json.loads, report.splitlines())
                if msg["reason"] == "compiler-artifact" and msg["target"]["name"] == "libm"
                for path in msg["filenames"] if path.endswith(".rlib"))


def control():
    src = (ROOT / blend.SOURCE).read_text()
    blend.patch(src)  # Verify the expected source revision before taking excerpts.
    lines = src.splitlines(keepends=True)

    def excerpt(start, end):
        return "".join(lines[start - 1:end])

    # Keep both paths in one executable so the comparisons use precisely
    # the same synthetic models and animation vectors. Substitute the cache
    # lookup only, with no file, scene or profiler initialization.
    source = excerpt(1, 65) + """
#include <random>
#undef LOGD
#define LOGD if(false) std::cerr
#undef PROFILER_ZONE
#define PROFILER_ZONE(...)
#undef LOG_ASSERT
#define LOG_ASSERT(a) assert(a)
#define FatalError(...) abort()
static SkeletonFileData source, target;
static const SkeletonFileData& RetargetSkeleton(const string& path) {
    return path == "source" ? source : target;
}
"""
    source += excerpt(74, 137) + excerpt(1623, 1639)
    source += excerpt(408, 668).replace("void Retarget(", "void Original(")
    source = source.replace("MirrorBT(", "NativeMirrorBT(")
    source += (HERE / "native/blend.inc").read_text().split('extern "C" {', 1)[0] + (HERE / "native/retarget.inc").read_text()
    for name in ("anim_input.retarget_new", "in.retarget_new"):
        source = source.replace(f"AnimationRetargeter::Instance()->GetSkeletonFile({name})", name)
    source += (HERE / "tests/clip_check.cpp").read_text()
    reader = (excerpt(138, 150) + excerpt(172, 363) + excerpt(670, 857) +
              excerpt(1529, 1532) + excerpt(1594, 1614))
    source += '#pragma GCC diagnostic push\n#pragma GCC diagnostic ignored "-Wunused-result"\n'
    source += reader.replace("Animation::", "ReferenceClip::")
    source += '#pragma GCC diagnostic pop\n'
    source += (HERE / "native/clip_file.inc").read_text().replace("Animation::", "ConvertedClip::")
    return source + (HERE / "tests/retarget_check.cpp").read_text()


def motion_source(modules, *, pose_abi=False):
    """Use the same pose, vector and quaternion operations as the game binary."""
    game = HERE / "game/src"
    paths = {name: HERE / "src" / (name + ".rs") for name in modules}
    for name in ("mesh","detail","terrain","blood"):
        if name in paths:
            paths[name] = game / (name + ".rs")
    if "item_motion" in paths:
        paths.update(item_motion=game / "item_motion.rs", diagnostics=game / "diagnostics.rs",
                     motion_oracle=HERE / "tests/fixtures/item_motion.rs")
    if "rig_file" in paths:
        paths["rig_file"] = game / "asset/asset/skeletonasset/decoder.rs"
    if "blend" in paths:
        paths["blend"] = game / "blend/sampling.rs"
    # No native ragdoll callbacks are needed by these isolated controls.
    paths.pop("ragdoll", None)
    paths.pop("rig", None)
    paths["movement_blend"] = game / "movement_blend.rs"
    # Retargeting links stock BoneTransform into the C++ control, so only
    # export the SDK symbols in the separate binary ABI comparison.
    if pose_abi:
        paths.update(view=game / "view/contiguous.rs", diagnostics=game / "diagnostics.rs",
                     bones=game / "graphics/bonetransform.rs")
    return ("#![allow(dead_code,unused_imports)]\ntype Ptr = *mut u8;\n"
            + "".join(f'#[path={json.dumps(str(path))}] mod {name};\n' for name, path in paths.items())
            + "mod physics { pub(crate) use crate::scalar;"
            + (" pub(crate) use crate::abi_bool;" if "abi_bool" in paths else "")
            + " }\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--libm", type=Path, help="Use an existing libm .rlib instead of running Cargo")
    parser.add_argument("--animations", type=Path, help="Compare trusted installed .anm assets under this folder")
    parser.add_argument("--native-math", action="store_true", help="Use reference trigonometry to isolate rounding differences")
    args = parser.parse_args()
    OUT.mkdir(parents=True, exist_ok=True)
    modules = ("rig", "movement", "blend", "ragdoll", "collision", "camera", "scalar")
    code = motion_source(modules)
    for module, source in (("clip_control", "clip.rs"), ("control", "retarget.rs")):
        code += f'#[path={json.dumps(str(HERE / "tests/fixtures" / source))}] mod {module};\n'
    (OUT / "check.rs").write_text(code)
    (OUT / "diff.cpp").write_text(control())
    libm = args.libm.resolve() if args.libm else cargo_libm()
    math_flags = ["--cfg", "lich_bullet_reference"] if args.native_math else []
    subprocess.run(["rustc", "--edition=2024", "-O", "-Adead_code", *math_flags, "--extern", f"libm={libm}",
                    "--crate-type=staticlib", "check.rs", "-o", "libcheck.a"], cwd=OUT, check=True)

    cmake = BUILD / "CMakeFiles/Overgrowth.dir"
    compiler = shlex.split((cmake / "link.txt").read_text())[0]
    flags = []
    for line in (cmake / "flags.make").read_text().splitlines():
        key, _, value = line.partition(" = ")
        if key in ("CXX_DEFINES", "CXX_INCLUDES", "CXX_FLAGS"):
            flags.extend(arg for arg in shlex.split(value) if arg != "-rdynamic")
    math = [ROOT / f"Source/{unit}.cpp" for unit in (
        "Math/vec3math", "Math/mat4", "Math/quaternions", "Graphics/bonetransform")]
    subprocess.run([compiler, *flags, "-iquote", (ROOT / blend.SOURCE).parent,
                    "-fno-fast-math", "-ffp-contract=off", "-ffunction-sections", "-fdata-sections",
                    "-Wl,--gc-sections", "-o", OUT / "diff", OUT / "diff.cpp", *math,
                    OUT / "libcheck.a", "-ldl", "-lpthread"], cwd=BUILD, check=True)
    clips = []
    if args.animations:
        clips = sorted(path.resolve() for path in args.animations.rglob("*.anm"))
        if not clips:
            parser.error("No installed animation clips found")
    subprocess.run([OUT / "diff", *(["--clips"] if clips else [])], cwd=OUT, check=True,
                   input="".join(f"{path}\n" for path in clips), text=True)


if __name__ == "__main__":
    main()
