"""Verify that a Linux Lichenthrope client contains no native Bullet object.

Check ELF provenance, the reference archive to source mapping, and the
resolved class methods. Inline arithmetic in SDK constructors is a separate
issue from leaving a Bullet method in control of a virtual callback.
"""
from argparse import ArgumentParser
from pathlib import Path
from subprocess import check_output
from collections import defaultdict
import os
import re

from bullet import DIRECT


def output(*args):
    return check_output(args, text=True).splitlines()


def inspect(executable, directory, verbose):
    files, text, weak = set(), set(), set()
    for line in output("readelf", "-Ws", executable):
        cols = line.split()
        if len(cols) < 8 or cols[6] == "UND":
            continue
        # The differential fall test builds the original solver under a
        # different class name, outside the normal archive inventory.
        if cols[7] == "lich_differential_solver" or "LichReferenceSolver" in cols[7]:
            raise SystemExit("The test-only Bullet solver is present in this executable.")
        if cols[3] == "FILE":
            files.add(Path(cols[7]).name)
        elif cols[3] == "FUNC" and cols[4] == "GLOBAL":
            text.add(cols[7])
        elif (cols[3:5] == ["FUNC", "WEAK"] and
              re.match(r"^_ZNK?\d+(?:bt|b3)[A-Z]", cols[7])):
            weak.add(cols[7])
    if not files:
        raise SystemExit("No FILE records. Supply the unstripped executable.")
    if weak:
        raise SystemExit(f"Bullet class methods retained from C++ headers {sorted(weak)[:12]}")
    filters = {f"_ZNK16btCollisionWorld{len(name)}{name}14needsCollisionEP17btBroadphaseProxy"
               for name in ("RayResultCallback", "ConvexResultCallback", "ContactResultCallback")}
    if filters - text:
        raise SystemExit(f"Missing Rust query filters {sorted(filters - text)}")
    print("Resolved Rust ray, convex and contact query filters. No weak Bullet class methods.")
    members, retained = set(), set()
    for group in ["BulletCollision", "BulletDynamics", "LinearMath"]:
        archive = directory / group / f"lib{group}.a"
        direct = {Path(m).name for m in DIRECT if m.startswith(group + "/") and m.endswith(".cpp")}
        labels = defaultdict(set)
        objects = {obj.removesuffix(".o") for obj in output("ar", "t", archive)}
        members.update(objects)
        if direct - objects:
            raise SystemExit(f"Reference archive missing {sorted(direct - objects)}")
        for line in output("nm", "-AP", "--extern-only", "--defined-only", archive):
            unit, symbols = line.split("]: ", 1)
            unit = unit.rsplit("[", 1)[1].removesuffix(".o")
            name, kind, *_ = symbols.split()
            if kind == "T" and name in text:
                labels[unit].add(name)
        if labels.keys() - direct:
            raise SystemExit(f"Unreviewed units {sorted(labels.keys() - direct)}")
        print(f"{group}  {len(direct)} Rust units, {len(labels)} supplying active symbols")
        retained.update(labels.keys())
        if verbose:
            for unit, symbols in sorted(labels.items()):
                print(f"  {unit}  {len(symbols)} strong text symbols")
    if files & members:
        raise SystemExit(f"Native Bullet objects still linked {sorted(files & members)}")
    if not retained:
        raise SystemExit("No Bullet API symbols found in executable.")
    print(f"Native Bullet objects linked  0/{len(members)}")


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    project = Path(__file__).resolve().parents[2]
    source = Path(os.environ.get("OVERDONE_SOURCE", project.parent / "overgrowth-online"))
    build = Path(os.environ.get("OVERDONE_BUILD", source / "Build"))
    parser.add_argument("--exe", type=Path, default=project / "target/release/lichenthrope-client")
    parser.add_argument("--bullet", type=Path, default=build / "bullet3-2.89/src",
                        help="Original reference library directory")
    parser.add_argument("--verbose", action="store_true", help="list retained strong functions per unit")
    opts = parser.parse_args()
    inspect(opts.exe, opts.bullet, opts.verbose)
