"""Compare the shipping box and ray adapters with Overdone's original geometry."""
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
OUT = PROJECT / "target" / "geometry-check"
sys.path.insert(0, str(HERE / "native"))
import geometry_queries


def comparison():
    original = ROOT / geometry_queries.SOURCE
    source = original.read_text()
    adapter = geometry_queries.patch(source)
    # Supply identical signatures in distinct namespaces. Expose the private
    # face helper only in the comparison to test its rejection and distance.
    header = original.with_suffix(".h").read_text()
    signatures = header[header.index("struct LineSegment"):].replace("private:", "public:")
    body = source[source.index("vec3 Box::GetPlaneNormal"):]
    bridge = adapter[adapter.index("static_assert("):]
    return """
#include <Math/vec3math.h>
#include <Math/vec4.h>
#include <Math/enginemath.h>
#include <cmath>
#include <cfloat>
#include <cassert>
#define LOG_ASSERT(expr) assert(expr)
""" + f"""
namespace original {{
{signatures}
{body}
}}
namespace converted {{
{signatures}
{bridge}
}}
""" + (HERE / "tests/geometry_queries.cpp").read_text()


def compile_rust(libm, reference):
    modules = ("collision", "scalar", "geometry_queries")
    driver = "".join(f'#[path={json.dumps(str(HERE / "src" / (name + ".rs")))}] mod {name};\n'
                     for name in modules)
    (OUT / "queries.rs").write_text(driver + "mod physics { pub(crate) use crate::scalar; }\n")
    args = ["--cfg", "lich_bullet_reference"] if reference else []
    subprocess.run([os.environ.get("RUSTC", "rustc"), "--edition=2024", "-O", "-Adead_code",
                    "--extern", f"libm={libm}", *args, "--crate-type=staticlib",
                    "queries.rs", "-o", "queries.a"], cwd=OUT, check=True)


def compile_test():
    cmake = BUILD / "CMakeFiles" / "Overgrowth.dir"
    compiler = shlex.split((cmake / "link.txt").read_text())[0]
    options = []
    for line in (cmake / "flags.make").read_text().splitlines():
        k, _, values = line.partition(" = ")
        if k in ("CXX_DEFINES", "CXX_INCLUDES", "CXX_FLAGS"):
            options.extend(arg for arg in shlex.split(values) if arg != "-rdynamic")
    subprocess.run([os.environ.get("CXX", compiler), *options, "-fno-fast-math", "-ffp-contract=off",
                    "-ffunction-sections", "-fdata-sections", "-Wl,--gc-sections",
                    OUT / "compare.cpp", ROOT / "Source/Math/vec3math.cpp", OUT / "queries.a",
                    "-ldl", "-lpthread", "-o", OUT / "compare"], cwd=BUILD, check=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--libm", type=Path, help="libm .rlib from the client build")
    args = parser.parse_args()
    if args.libm:
        libm = args.libm.resolve()
    else:
        release = PROJECT / "target/release"
        libs = []
        for lib in (release / "deps").glob("liblibm-*.rlib"):
            stamp = release / ".fingerprint" / lib.stem.removeprefix("lib") / "lib-libm.json"
            if stamp.exists() and "force-soft-floats" in json.loads(stamp.read_text())["features"]:
                libs.append(lib)
        if not libs:
            parser.error("Build the release client first or specify --libm")
        libm = max(libs, key=lambda p: p.stat().st_mtime_ns)
    OUT.mkdir(exist_ok=True, parents=True)
    (OUT / "compare.cpp").write_text(comparison())
    for native in (True, False):
        compile_rust(libm, native)
        compile_test()
        subprocess.run([OUT / "compare", "reference" if native else "pinned"], check=True)


if __name__ == "__main__":
    main()
