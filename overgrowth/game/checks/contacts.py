"""Check real Rust game collision callbacks against the source C++ routines."""
from pathlib import Path
import os
import shlex
import subprocess
import tempfile

from geometry import HERE, SOURCE, game_library

BUILD = Path(os.getenv("OVERDONE_BUILD", SOURCE.parent / "Build")).resolve()
BULLET = BUILD / "bullet3-2.89/src"


def main():
    flags = []
    for row in (BUILD / "CMakeFiles/Overgrowth.dir/flags.make").read_text().splitlines():
        key, _, value = row.partition(" = ")
        if key in ("CXX_INCLUDES", "CXX_DEFINES"):
            flags += shlex.split(value)
    libraries = [BULLET / key / f"lib{key}.a" for key in ("BulletCollision", "LinearMath")]
    source = (SOURCE / "Physics/bulletworld.cpp").read_text()

    def block(start, end):
        first = source.index(start)
        return source[first:source.index(end, first)] + "\n"

    with tempfile.TemporaryDirectory() as folder:
        work = Path(folder)
        # Use the same uninitialized scene in both drivers. The constructor
        # only initializes members. We never allocate or own a dynamics world.
        (work / "fixture.inc").write_text(
            block("BulletWorld::BulletWorld()", "BulletWorld::~BulletWorld()")
            + "\nBulletWorld::~BulletWorld() = default;\n")
        (work / "control.inc").write_text(
            block("inline btScalar calculateCombinedFriction", "extern ContactAddedCallback")
            + block("struct DepthWithID", "vec3 BulletWorld::CheckSphereCollisionSlide")
            + block("static bool SegmentCrossesBox", "const btCollisionObject *BulletWorld::CheckRayCollision"))
        outputs = []
        for name, items in (
                ("control", ["-DORIGINAL", SOURCE / "Physics/bulletcollision.cpp", BUILD / "libOvergrowthLogging.a"]),
                ("game", [HERE / "query_layout.cpp", game_library(work, reference=True)])):
            binary = work / name
            compiler = [os.environ.get("CXX", "c++"), "-O2", "-std=c++17", "-ffp-contract=off",
                            "-fno-fast-math", "-fno-access-control", "-Wno-invalid-offsetof", "-ffunction-sections", "-fdata-sections", "-DNDEBUG",
                            *flags, "-I", work]
            driver = work / (name + ".o")
            if name == "control":
                compiler.append("-DORIGINAL")
            subprocess.run([*compiler, "-c", HERE / "contacts.cpp", "-o", driver], check=True)
            if name == "game":
                subprocess.run([os.environ.get("OBJCOPY", "objcopy"),
                                "--localize-symbol=_ZN11BulletWorldD1Ev",
                                "--localize-symbol=_ZN11BulletWorldD2Ev", driver], check=True)
            subprocess.run([*compiler, driver, SOURCE / "Math/vec3math.cpp",
                            *items, *libraries, "-Wl,--gc-sections", "-ldl", "-pthread", "-lm",
                            "-o", binary], check=True)
            outputs.append(subprocess.check_output([binary]).splitlines())
        control, game = outputs
        assert len(control) == len(game) == 4096 * 7
        different = [(a, b) for a,b in zip(control,game) if a != b]
        assert not different, (len(different), different[:3])
        print("BulletWorld", len(game), "matching slides, rays, sweeps, single-sided contacts and materials")


if __name__ == "__main__":
    main()
