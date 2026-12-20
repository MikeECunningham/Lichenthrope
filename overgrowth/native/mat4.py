"""C++ ABI adapters for the Rust transform, projection and basis kernels."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Math/mat4.cpp"
_EXPECTED = "a2c4b916bbf49d25d3e3909312ea349bec3eefc3e50bdd6ead2ef9c212983949"


def patch(source):
    if sha256(source.encode()).hexdigest() != _EXPECTED:
        raise ValueError("Reconcile matrix.rs with updated mat4.cpp")
    # Preserve the three trivial value/pointer/copy constructors.
    return (source[:source.index("mat4::mat4(float val")] +
            source[source.index("mat4::mat4(float e0"):source.index("vec4 mat4::GetRow")] +
            Path(__file__).with_suffix(".inc").read_text())
