"""Preserve the PendingConnection field layout and native typed message hooks."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Online/online_connection_states.cpp"
_UPSTREAM = "2b42df98850eaa0031c1f7ac4f2311c67eb07437e8b0fb4e1e78beb01d60c476"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review the connection plan before building")
    return source[:source.index("// ---------------- StateStateSuspended")] + Path(__file__).with_suffix(".inc").read_text()
