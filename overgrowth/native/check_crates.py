"""Link the workspace crates selected by Cargo into standalone reference drivers."""
import json
from pathlib import Path
import subprocess


def libraries(package, *options, cfg=None):
    """Use Cargo's current compiler and graph, even after a toolchain update.

    rustc also needs the search directories of the transitive dependencies.
    Cargo may build those into separate hashed directories for each crate.
    """
    cmd = ["cargo", "rustc" if cfg else "build", "--locked", "--release", "--offline",
           "-p", package, *options, "--message-format=json-render-diagnostics"]
    if cfg:
        cmd.extend(["--lib", "--", "--cfg", cfg])
    lines = subprocess.check_output(cmd, text=True, cwd=Path(__file__).resolve().parents[1])
    artifacts = {}
    for entry in map(json.loads, lines.splitlines()):
        if entry.get("reason") != "compiler-artifact":
            continue
        target = entry["target"]
        for file in entry["filenames"]:
            if file.endswith(".rlib") or ("proc-macro" in target["kind"]
                                          and file.endswith((".so", ".dylib", ".dll"))):
                # Retain all versions of transitive crates with the same name.
                artifacts.setdefault(target["name"], []).append(Path(file))
    return artifacts


def links(artifacts, *names):
    args = []
    for name in names:
        path, = artifacts[name]
        args.extend(["--extern", f"{name}={path}"])
    for directory in sorted({p.parent for files in artifacts.values() for p in files}):
        args.extend(["-L", f"dependency={directory}"])
    return args


def workspace_crate(package):
    return links(libraries(package), package.partition("@")[0].replace("-", "_"))
