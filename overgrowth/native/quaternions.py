"""Keep the C++ math ABI and forward quaternion computations to Rust."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Math/quaternions.cpp"
_UPSTREAM = "dc5ce930965999dbf4454c1ca52611b12f17ad9e499c5948cb52ff91a8e17e3a"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review the quaternion port before building")
    header = source[:source.index("quaternion normalize(")]
    return header + Path(__file__).with_suffix(".inc").read_text()
