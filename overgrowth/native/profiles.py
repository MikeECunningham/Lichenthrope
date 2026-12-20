"""Keep the engine's profile API, source live mod and item metadata for Rust."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Online/local_profiles.cpp"
_UPSTREAM = "8aacdbe467a6d83fd93fb38f46300bb9da9378f04642df590d13829fc3c9cb61"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review the profile bridge before building")
    return source[:source.index("#include <algorithm>")] + Path(__file__).with_suffix(".inc").read_text()
