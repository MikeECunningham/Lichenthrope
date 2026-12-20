"""Select exactly the math features used by the release client."""
from pathlib import Path
import json


def pinned_libm():
    release = Path(__file__).resolve().parents[2] / "target/release"
    for metadata in sorted((release / ".fingerprint").glob("libm-*/lib-libm.json"),
                           key=lambda p:p.stat().st_mtime_ns, reverse=True):
        archive = release / "deps" / ("lib" + metadata.parent.name + ".rlib")
        if archive.exists() and json.loads(json.loads(metadata.read_text())["features"]) == ["force-soft-floats"]:
            return archive
    raise RuntimeError("First run cargo build --release --locked -p overgrowth-port")
