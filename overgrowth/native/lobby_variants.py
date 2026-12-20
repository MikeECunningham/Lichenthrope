"""Bind the Online menu and native option catalog to the Rust ruleset library."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Online/lobby_variants.cpp"
_UPSTREAM = "db5e489105f487f37c5e9a1965138d6e7a085926d254202d3542dcfb19dae2e7"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review the ruleset port before building")
    return source[:source.index("namespace PvPRules")] + Path(__file__).with_suffix(".inc").read_text()
