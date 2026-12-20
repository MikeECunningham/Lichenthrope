"""Replace the complete geometry implementation, retaining the native Collision object."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Internal/collisiondetection.cpp"
_EXPECTED = "58e0411124d2637004af9354420fee2d3550dd5c4e9c86b1f64b99fb7a840612"


def patch(source: str) -> str:
    # Catch changed math or new entry points before discarding any native code.
    if sha256(source.encode()).hexdigest() != _EXPECTED:
        raise RuntimeError(f"{SOURCE} has changed. Check the Rust collision port before updating its digest.")
    begin = source.index("// Functions\n")
    end = source.index("Collision::Collision()")
    return source[:begin] + Path(__file__).with_suffix(".inc").read_text() + "\n" + source[end:]
