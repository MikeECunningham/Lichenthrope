"""Replace the box and ray query implementation, preserving the C++ signatures."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Math/overgrowth_geometry.cpp"
_UPSTREAM = "618821c038d9cca4a80012d278e74167a79c2f9774ad4633455195825722218d"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review the Rust box and ray queries before building")
    return (source[:source.index("#include <Math/vec4math.h>")] +
            "#include <Utility/assert.h>\n" +
            Path(__file__).with_suffix(".inc").read_text())
