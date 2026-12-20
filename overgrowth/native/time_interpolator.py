"""Port legacy network timestamps and wall-time interpolation."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Online/time_interpolator.cpp"
_UPSTREAM = "54962a97936b85d12315142eef3494e3917a23e5c8450ece665132cfcf3b57ff"


def patch(source):
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review time interpolation before building")
    return source[:source.index("Timestamps::Timestamps()")] + Path(__file__).with_suffix(".inc").read_text()
