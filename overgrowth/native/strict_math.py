"""Bind only our private physics archives to the Rust math implementation."""
import os
import subprocess

SYMBOLS = ("acosf", "asinf", "atan2f", "ceilf", "cosf", "fmodf", "powf", "sincosf", "sinf", "sqrtf")
REDIRECTS = [f"--redefine-sym={name}=lich_bt_{name}" for name in SYMBOLS]


def redirect(archive, destination=None):
    command = [os.environ.get("OBJCOPY", "objcopy"), *REDIRECTS, archive]
    if destination:
        command.append(destination)
    subprocess.run(command, check=True)
