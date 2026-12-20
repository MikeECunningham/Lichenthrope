"""Compare PHXBN versions 5-11 and optional trusted installed rigs with C++."""
import argparse
import json
from pathlib import Path
import shlex
import struct
import subprocess
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from retarget import motion_source, BUILD, HERE, PROJECT, ROOT, cargo_libm
import rig_file

OUT = PROJECT / "target" / "rig-file-check"


def fixture(version, asymmetric=False):
    data = bytearray()

    def emit(fmt, *args):
        data.extend(struct.pack("<" + fmt, *args))

    if version >= 6:
        emit("i", version)
    emit("ii", 2, 6)  # old animate stage, point count
    emit("18f", -1, 0, 0, -1, 1, 0, 1, 0, 0, 1, 1.1 if asymmetric else 1, 0,
         0, 0, 0, 0, 0, 1)
    if version >= 8:
        emit("6i", -1, 0, -1, 2, -1, 4)
    emit("7i", 3, 0, 1, 2, 3, 4, 5)
    if version >= 8:
        emit("3i", 2, 2, -1)
    if version >= 6:
        emit("3f", 3, 4, 5)
    if version >= 7:
        emit("9f", *range(9))
    if version >= 9:
        emit("48f", *range(48))
    if version >= 11:
        emit("i", 20)
    for i in range(20):
        emit("4f", 0.125 if i % 3 else 0.75, 0.25, 0., 0.)
    for _ in range(20):
        emit("4f", 0., 1., 0., 0.)
    emit("4i", 2, 2, -1, 3)
    emit("i2f2i3f", 0, -.2, .4, 0, 2, .3, .2, .1)
    emit("i6f2i", 1, -1, 1, -2, 2, -3, 4, 1, 2)
    emit("3i", 2, 0, 1)
    if version >= 10:
        emit("4i4s", 2, 0, 2, 4, b"foot")
        emit("3i4s", 1, 2, 4, b"foot")
    path = OUT / f"version-{version}-{int(asymmetric)}.phxbn"
    path.write_bytes(data)
    return path, 20


def installed(root):
    # Legacy files store the original face-corner count only in their OBJ.
    # Values measured on the matching stock meshes.
    old = {"basic": 0, "basic-attached-guard-joints": 15444, "fancy": 15444,
           "r_dog_soldier": 17502, "r_wolf": 14058}
    for path in sorted(root.rglob("*.phxbn")):
        data = path.read_bytes()
        version, stage, points = struct.unpack_from("<iii", data)
        if version < 11:
            n = old[path.stem]
        else:
            offset = 12 + points * 16
            bones, = struct.unpack_from("<i", data, offset)
            n, = struct.unpack_from("<i", data, offset + 4 + bones * 92)
        yield path, n


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--libm", type=Path)
    parser.add_argument("--rigs", type=Path, help="Trusted stock Data folder for the unchecked legacy reader")
    args = parser.parse_args()
    libm = args.libm.resolve() if args.libm else cargo_libm()
    OUT.mkdir(parents=True, exist_ok=True)
    source = (ROOT / rig_file.SOURCE).read_text()
    rig_file.patch(source)
    lines = source.splitlines(keepends=True)
    (OUT / "stock_distance.inc").write_text("".join(lines[51:83]))
    (OUT / "stock_decoder.inc").write_text("".join(lines[125:335]))
    world = (ROOT / "Source/Physics/bulletworld.cpp").read_text()
    (OUT / "stock_frame.inc").write_text(world[world.index("mat4 GetBoneMat("):
                                                 world.index("mat4 BulletWorld::GetCapsuleTransform")])
    modules = ("rig", "movement", "blend", "ragdoll", "collision", "camera",
               "scalar", "mesh", "rig_file")
    code = motion_source(modules)
    code += f'#[path={json.dumps(str(HERE / "tests/fixtures/rig_file.rs"))}] mod rig_control;\n'
    (OUT / "check.rs").write_text(code)
    subprocess.run(["rustc", "--edition=2024", "-O", "-Adead_code", "--extern", f"libm={libm}",
                    "--crate-type=staticlib", OUT / "check.rs", "-o", OUT / "rig.a"], check=True)
    cmake = BUILD / "CMakeFiles/Overgrowth.dir"
    compiler = shlex.split((cmake / "link.txt").read_text())[0]
    flags = []
    for line in (cmake / "flags.make").read_text().splitlines():
        k, _, v = line.partition(" = ")
        if k in ("CXX_DEFINES", "CXX_INCLUDES"):
            flags += shlex.split(v)
    subprocess.run([compiler, "-std=c++17", *flags, "-iquote", OUT, "-O2", "-fno-fast-math",
                    "-ffp-contract=off", "-ffunction-sections", "-fdata-sections", "-Wl,--gc-sections",
                    HERE / "tests/rig_file_check.cpp", ROOT / "Source/Math/vec3math.cpp",
                    ROOT / "Source/Math/mat4.cpp", OUT / "rig.a", "-ldl", "-lpthread",
                    "-o", OUT / "check"], cwd=BUILD, check=True)
    fixtures = [fixture(v) for v in range(5, 12)] + [fixture(11, True)]
    if args.rigs:
        stock = list(installed(args.rigs.resolve()))
        if not stock:
            raise ValueError("No PHXBN rigs found")
        fixtures.extend(stock)
    subprocess.run([OUT / "check", *(v for path, n in fixtures for v in (path, str(n)))], check=True)


if __name__ == "__main__":
    main()
