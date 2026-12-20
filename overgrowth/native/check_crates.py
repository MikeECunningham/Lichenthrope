"""Link the workspace crates selected by Cargo into standalone reference drivers."""
import json
from pathlib import Path
import subprocess


def workspace_crate(package):
    lines = subprocess.check_output(
        ["cargo", "build", "--locked", "--release", "--offline", "-p", package,
         "--message-format=json-render-diagnostics"],
        text=True, cwd=Path(__file__).resolve().parents[1])
    name = package.replace("-", "_")
    lib = next(Path(file) for entry in map(json.loads, lines.splitlines())
               if entry.get("reason") == "compiler-artifact" and entry["target"]["name"] == name
               for file in entry["filenames"] if file.endswith(".rlib"))
    deps = lib.parent if lib.parent.name == "deps" else lib.parent / "deps"
    return ["--extern", f"{name}={lib}", "-L", f"dependency={deps}"]
