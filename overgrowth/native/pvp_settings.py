"""Expose Rust competitive schema fields through the existing Option API."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Online/pvp_settings.cpp"
_UPSTREAM = "e1e8ee5d0953335a445aec504f0abd5ee9d19b1661a9d1688722540a1ee9c94a"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review the competitive options before building")
    return (source[:source.index("namespace PvPRules")] +
            Path(__file__).with_suffix(".inc").read_text() +
            source[source.index("string Weapon(int index)"):])
