#!/usr/bin/env python3
"""Export the Rust workspace and its game overrides using lichenthrope-stage."""
import subprocess
import sys

import stage


if __name__ == "__main__":
    try:
        stage.package("--sources", *sys.argv[1:])
    except subprocess.CalledProcessError as error:
        sys.exit(error.returncode)
