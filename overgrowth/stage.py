#!/usr/bin/env python3
"""Invoke the Rust packager. All build and staging logic lives in lichenthrope-stage."""
import os
from pathlib import Path
import re
import subprocess
import sys

from sdk_files import runtime_files

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
BINARY = "lichenthrope-client"
SOFTWARE = "lichenthrope-software"


def readelf(binary):
    table = subprocess.check_output(["readelf", "-d", binary], text=True,
                                    env={**os.environ, "LC_ALL": "C"})
    paths = re.findall(r"\((?:RUNPATH|RPATH)\).*?\[([^\]]*)\]", table)
    if paths != ["$ORIGIN/lib"]:
        raise ValueError(f"Unexpected runtime search path on {binary}: {paths}")
    return re.findall(r"\(NEEDED\).*?\[([^\]]+)\]", table)


def package(*options):
    subprocess.run(["cargo", "run", "--locked", "--quiet",
                    "--manifest-path", HERE / "package/Cargo.toml", "--", *options], check=True)


if __name__ == "__main__":
    try:
        package(*sys.argv[1:])
    except subprocess.CalledProcessError as error:
        sys.exit(error.returncode)
