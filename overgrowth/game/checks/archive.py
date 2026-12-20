"""Read original navigation and collision archives, then read Rust output with Minizip."""
import json
import os
from pathlib import Path
import subprocess
import tempfile

from geometry import HERE, ROOT, SOURCE


def compare(work, root):
    files = sorted(p.resolve() for p in root.rglob("*.zip") if p.is_file())
    if not files:
        raise SystemExit(f"No archives in {root}")
    build = Path(os.environ.get("OVERDONE_BUILD", SOURCE.parent / "Build"))
    args = ["cargo", "build", "--release", "--locked", "--offline", "-p", "lichenthrope-game",
            "--message-format=json"]
    refs = {}
    for line in subprocess.check_output(args, cwd=ROOT).splitlines():
        event = json.loads(line)
        if event["reason"] != "compiler-artifact":
            continue
        name = event["target"]["name"]
        if name in ("flate2", "crc32fast"):
            refs[name] = next(Path(f) for f in event["filenames"] if f.endswith(".rlib"))
    out = work / "archive"
    subprocess.run(["rustc", "--edition=2024", "-O", "-L", f"dependency={refs['flate2'].parent}",
                    *[v for name, path in refs.items() for v in ("--extern", f"{name}={path}")],
                    HERE / "archive.rs", "-C", f"link-arg={build / 'minizip/libminizip.a'}",
                    "-C", "link-arg=-lz", "-o", out], check=True)
    subprocess.run([out], input="".join(f"{p}\n" for p in files), cwd=work, text=True,
                   check=True, timeout=600)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        compare(Path(tmp), Path(os.environ.get("OVERGROWTH_DATA",
                        Path.home() / ".local/share/Steam/steamapps/common/Overgrowth/Data")))
