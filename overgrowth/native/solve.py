"""Route character contact and sweep callbacks through the Rust solver."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Physics/bulletcollision.cpp"
_EXPECTED = "ea84522376666858094de08d39deb147c3f307ea93573b0e444c3bcb06ae2aec"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _EXPECTED:
        raise RuntimeError(f"{SOURCE} has changed. Check the Rust slide callbacks before updating their digest.")
    first = source.index("btScalar ContactSlideCallback::addSingleResult(")
    end = source.index("btScalar ContactInfoCallback::addSingleResult(", first)
    rays = source.index("btScalar SimpleRayTriResultCallback::addSingleResult(", end)
    accessor = source.index("const vec3& SimpleRayResultCallback::GetHitNormal()", rays)
    return (source[:first] + Path(__file__).with_suffix(".inc").read_text() + "\n"
            + source[end:rays] + source[accessor:])
