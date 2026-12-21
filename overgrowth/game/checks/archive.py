"""Read original navigation and collision archives, then read Rust output with Minizip."""
import os
from pathlib import Path
import subprocess
import tempfile

from geometry import HERE, SOURCE, libraries, links


def compare(work, root):
    files = sorted(p.resolve() for p in root.rglob("*.zip") if p.is_file())
    if not files:
        raise SystemExit(f"No archives in {root}")
    build = Path(os.environ.get("OVERDONE_BUILD", SOURCE.parent / "Build"))
    refs = libraries("lichenthrope-game")
    out = work / "archive"
    subprocess.run(["rustc", "--edition=2024", "-O", *links(refs, "flate2", "crc32fast"),
                    HERE / "archive.rs", "-C", f"link-arg={build / 'minizip/libminizip.a'}",
                    "-C", "link-arg=-lz", "-o", out], check=True)
    subprocess.run([out], input="".join(f"{p}\n" for p in files), cwd=work, text=True,
                   check=True, timeout=600)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        compare(Path(tmp), Path(os.environ.get("OVERGROWTH_DATA",
                        Path.home() / ".local/share/Steam/steamapps/common/Overgrowth/Data")))
