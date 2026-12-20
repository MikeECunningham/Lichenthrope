"""Keep networking and game handles native while Rust owns the pending handoff."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Online/lobby_migration.cpp"
_UPSTREAM = "e1f0af2338c0bdd6b70c420c3fce1c419f3ae55f71892af526b33d6429aba223"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review handoff state and transport before building")
    secret = source[source.index("std::string Secret()"):source.index("bool Coordinating()")]
    return source[:source.index("namespace {")] + Path(__file__).with_suffix(".inc").read_text().replace(
        "// Native credential entropy", secret)
