"""Keep trace ownership in the native vector, solve each crossing in Rust."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Graphics/modelsurfacewalker.cpp"
_DIGEST = "65c9631e2c426c0e4494a367337599c4373ce672cd5b748be3d5d0338dc677d0"


def patch(source):
    if sha256(source.encode()).hexdigest() != _DIGEST:
        raise ValueError("Review surface.rs against modelsurfacewalker.cpp")
    return source[:source.index("#include <Math/vec2math.h>")] + Path(__file__).with_suffix(".inc").read_text()
