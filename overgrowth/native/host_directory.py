"""Replace bookmarks, async resolution, status scheduling and hello packets."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Online/host_directory.cpp"
_UPSTREAM = "163e09ac561b9d09a48e1cc99865d01c50a6fe1d3d2b4e76b2b654c044fe0577"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review the host directory port before building")
    return Path(__file__).with_suffix(".inc").read_text()
