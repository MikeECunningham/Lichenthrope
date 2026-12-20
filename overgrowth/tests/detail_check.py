"""Compare seeded detail placement and sampling with the fork's exact C++ expressions, headless."""
import argparse
import json
from pathlib import Path
import shlex
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from retarget import motion_source, BUILD, HERE, PROJECT, ROOT, cargo_libm
import detail
import image_sampler

OUT = PROJECT / "target" / "detail-check"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--libm", type=Path, help="Use an existing libm .rlib")
    args = parser.parse_args()
    libm = args.libm.resolve() if args.libm else cargo_libm()
    OUT.mkdir(parents=True, exist_ok=True)
    source = (ROOT / detail.SOURCE).read_text()
    header = (ROOT / detail.SOURCE).with_suffix(".h").read_text()
    (OUT / "patches.inc").write_text(header[header.index("struct DetailInstance"):header.index("namespace std {")])
    sampler = (ROOT / image_sampler.SOURCE).read_text()
    for name, cpp, image in (("stock", source, sampler),
                             ("rust", detail.patch(source), image_sampler.patch(sampler))):
        def section(first, end):
            return cpp[cpp.index(first):cpp.index(end, cpp.index(first))]

        # Keep the very same methods and ABI as the game. Strip GL, debug draw and timer bookkeeping.
        start = "#define USE_SSE" if name == "stock" else "namespace {"
        if name == "rust":
            image_start = 'extern "C" void lich_detail_sample'
        else:
            image_start = "vec4 ImageSampler::GetInterpolatedColorUV"
        methods = image[image.index(image_start):image.index("int ImageSampler::Load(")]
        methods += section(start, "extern char* global_shader_suffix")
        if name == "stock":
            methods += section("#ifdef USE_SSE", "void DetailObjectSurface::PreDrawCamera")
            methods += section("void DetailObjectSurface::AttachTo", "static const bool debug_draw") + "} }\n"
        else:
            methods += section("void DetailObjectSurface::AttachTo", "void DetailObjectSurface::GetTrisInPatches")
        methods += section("void DetailObjectSurface::GetTrisInPatches", "void DetailObjectSurface::LoadDetailModel")
        methods += section("TriInt DetailObjectSurface::GetTriInt", "patch.calculated = true;") + "}\n"
        methods += section("void BatchModel::Create", "BatchModel::BatchModel")
        (OUT / f"{name}.inc").write_text(methods)
    modules = ("rig", "movement", "blend", "ragdoll", "collision", "camera",
               "scalar", "quaternions", "mesh", "detail")
    code = motion_source(modules)
    (OUT / "check.rs").write_text(code)
    compiler = shlex.split((BUILD / "CMakeFiles/Overgrowth.dir/link.txt").read_text())[0]
    sources = [HERE / "tests/detail_check.cpp",
               *(ROOT / "Source/Math" / f"{name}.cpp"
                 for name in ("quaternions", "vec2math", "vec3math", "mat3", "mat4", "enginemath"))]
    flags = [compiler, "-std=c++17", "-I", ROOT / "Source", "-iquote", OUT, "-O2",
             "-fno-strict-aliasing", "-fno-fast-math", "-ffp-contract=off", "-ffunction-sections", "-fdata-sections"]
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
