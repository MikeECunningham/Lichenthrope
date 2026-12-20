#!/usr/bin/env python3
"""Optional reference-only ABI and C++ differential tests. Not needed to build or play."""

import argparse
import os
from pathlib import Path
import shlex
import subprocess

import sdk_files

HERE = Path(__file__).resolve().parent
WORKSPACE = HERE.parent
PROJECT = HERE / "native/sdk"
DEFAULT_BUILD = WORKSPACE / "target/lich-sdk"
GNS = "GameNetworkingSockets-c26ff7cb0780a7fc4fec86a94675cbf14c13b8ff"


def reference():
    if root := os.getenv("OVERDONE_SOURCE"):
        return Path(root)
    detached = WORKSPACE / "sdk/overdone"
    if (detached / sdk_files.INDEX).is_file():
        return detached
    for name in ("Overdone", "overdone", "overgrowth-online"):
        path = WORKSPACE.parent / name
        if (path / "Source/Version/overgrowth_version.h.in").is_file():
            return path
    return WORKSPACE.parent / "overgrowth-online"


def first(*paths):
    return next((p for p in paths if p.exists()), None)


def option(name, *candidates):
    if name in os.environ:
        return os.environ[name]
    return first(*candidates) or ""


def configure(args):
    root = args.source.resolve()
    output = args.build.resolve()
    for data in ("Source/Version/overgrowth_version.h.in", "Projects/cmake", "Libraries", "Data"):
        if not (root / data).exists():
            raise SystemExit(f"Missing {root / data}. Pass --source pointing to the Overdone checkout.")
    if output.is_relative_to(root):
        raise SystemExit("Use a build path outside the Overdone checkout.")
    if args.jobs < 1:
        raise SystemExit("A positive job count is required.")
    old = root / "Build"
    cached = old / "Dependencies"
    local = output / "Dependencies"
    gns = option("OVERGROWTH_GNS_SOURCE_DIR", local / "sources" / GNS,
                 cached / "sources" / GNS, old / "_deps/overgrowth_gns-src")
    if args.offline and not gns:
        if (output / "_deps/overgrowth_gns-src/CMakeLists.txt").is_file():
            gns = output / "_deps/overgrowth_gns-src"
        else:
            raise SystemExit("Set OVERGROWTH_GNS_SOURCE_DIR to the local v1.4.0 source directory "
                             "or omit --offline on first use.")
    if args.snapshot:
        root = sdk_files.snapshot(root, args.snapshot, reference_scripts=args.reference_scripts)
    elif (root / sdk_files.INDEX).is_file():
        list(sdk_files.recorded(root))
    if output.is_relative_to(root):
        raise SystemExit("Keep the SDK build tree separate from the snapshot.")
    settings = {
        "CMAKE_BUILD_TYPE": "Release",
        "LICH_REFERENCE_SCRIPTS": "ON" if args.reference_scripts else "OFF",
        "OVERDONE_SOURCE": root,
        "OVERGROWTH_GNS_SOURCE_DIR": gns,
        "OVERGROWTH_DEPENDENCY_ROOT": option("OVERGROWTH_DEPENDENCY_ROOT",
                                            local / "sysroot", cached / "sysroot"),
        "NRD_SDK": option("NRD_SDK", local / "NRD", cached / "NRD"),
        "OVERGROWTH_SHADER_RUNTIME_DIR": option("OVERGROWTH_SHADER_RUNTIME_DIR",
                                               local / "gpu/runtime", cached / "gpu/runtime"),
    }
    subprocess.run(["cmake", "-S", PROJECT, "-B", output, "-G", "Unix Makefiles",
                    *(f"-D{k}={v}" for k, v in settings.items())], check=True)
    targets = ["LichSdk"]
    if args.reference_scripts:
        targets.append("angelscript")
    subprocess.run(["cmake", "--build", output, "--target", *targets, "--parallel",
                    str(args.jobs)], check=True)
    subprocess.run([output / "LichSdk"], check=True)
    prefix = "" if output == DEFAULT_BUILD else "OVERDONE_BUILD=" + shlex.quote(str(output)) + " "
    print(f"SDK checks passed. Build the game with\n{prefix}cargo build --release --locked")


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--source", type=Path, default=reference(), help="Overdone source checkout")
    cli.add_argument("--snapshot", type=Path, metavar="NEW_DIRECTORY",
                     help="Stage tracked headers, scripts and external sources without the original game .cpp files")
    cli.add_argument("--build", type=Path, default=DEFAULT_BUILD, help="SDK output directory")
    cli.add_argument("--reference-scripts", action="store_true",
                     help="Also build the original AngelScript compiler for differential tests")
    cli.add_argument("--offline", action="store_true", help="Use a local GameNetworkingSockets tree")
    cli.add_argument("-j", "--jobs", type=int, default=min(os.cpu_count() or 2, 6))
    try:
        configure(cli.parse_args())
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        cli.exit(1, f"{error}\n")
