"""Compare deformed surface trails, drop events and decal projection headlessly."""
from pathlib import Path
import os
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from retarget import HERE, PROJECT, ROOT
sys.path.insert(0, str(HERE / "game/checks"))
from geometry import game_library
import blood

OUT = PROJECT / "target" / "blood-check"


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    source = (ROOT / blood.SOURCE).read_text()
    adapted = blood.patch(source)
    lines = source.splitlines(keepends=True)

    def excerpt(start, end):
        return "".join(lines[start - 1:end])

    for name, first, last in (("direction", 468, 486), ("nearest", 528, 543), ("tex", 155, 165),
                              ("lines", 293, 335), ("step", 172, 259)):
        (OUT / f"stock_{name}.inc").write_text(excerpt(first, last))
    decal = excerpt(646, 651) + excerpt(655, 673) + excerpt(677, 687)
    (OUT / "stock_decal.inc").write_text(decal)
    step = adapted[adapted.index("    if (lich_blood_due"):adapted.index("    glm::mat4 proj")]
    (OUT / "converted_step.inc").write_text(step)
    original = (ROOT / "Source/Graphics/modelsurfacewalker.cpp").read_text()
    (OUT / "walker.cpp").write_text((HERE / "game/abi/graphics_modelsurfacewalker.cpp").read_text())
    original = original.replace("#include <Logging/logdata.h>", "#include <iostream>\n#define LOGI if(false) std::cerr")
    (OUT / "stock.cpp").write_text(original)
    lib = game_library(OUT)
    # GCC's right-to-left draws in the unmodified stock decal and line
    # functions define the Linux compatibility target. Changing CXX should
    # change the compiler of the port, never the comparison baseline.
    reference = os.environ.get("LICH_REFERENCE_CXX", "g++")
    sources = [ROOT / "Source/Math" / f"{name}.cpp"
               for name in ("vec2math", "vec3math", "enginemath")]
    flags = ["-std=c++17", "-fno-access-control", "-Wno-invalid-offsetof", "-I", ROOT / "Source", "-iquote", OUT, "-iquote",
             ROOT / "Source/Graphics", "-iquote", HERE / "game/abi", "-O2", "-fno-fast-math", "-ffp-contract=off",
             "-ffunction-sections", "-fdata-sections"]
    results = []
    for walker in ("stock", "walker"):
        # The full game archive exports the original class names. Give the
        # control its own names, including the matching test caller's types.
        names = ("SurfaceWalker", "MSWTriInfo", "SWresults", "WalkLine", "ModelSurfaceWalker", "bary_coords")
        defines = [f"-D{key}=Original_{key}" for key in names] if walker == "stock" else []
        compiler = reference if walker == "stock" else os.environ.get("CXX", "c++")
        for path in sources:
            subprocess.run([compiler, *flags, "-c", path, "-o", OUT / path.with_suffix(".o").name], check=True)
        for path in (HERE / "tests/blood_check.cpp", OUT / f"{walker}.cpp"):
            subprocess.run([compiler, *flags, *defines, "-c", path, "-o", OUT / path.with_suffix(".o").name],
                           check=True)
        subprocess.run([compiler, "-Wl,--gc-sections", OUT / f"{walker}.o", OUT / "blood_check.o",
                        OUT / "vec3math.o", OUT / "vec2math.o", OUT / "enginemath.o",
                        lib, "-ldl", "-lpthread", "-o", OUT / "check"], check=True)
        results.append(subprocess.check_output([OUT / "check", walker]))
    if results[0] != results[1] or len(results[0]) < 100000:
        left, right = results
        offset = next((i for i, pair in enumerate(zip(left, right)) if pair[0] != pair[1]),
                      min(len(left), len(right)))
        for name, data in zip(("reference", "rust"), results):
            (OUT / (name + ".trace")).write_bytes(data)
        raise AssertionError(f"Surface traces differ at byte {offset} of {len(left)}, {len(right)}. "
                             f"Inspect {OUT}")
    print(f"{len(results[0])} identical bytes of recorded surface state and geometry")


if __name__ == "__main__":
    main()
