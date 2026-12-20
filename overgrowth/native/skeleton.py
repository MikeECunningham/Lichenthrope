"""Keep the original BoneTransform C++ ABI and delegate its math to Rust."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Graphics/bonetransform.cpp"
_UPSTREAM = "7c3922b2fadf809a0b58b503d88a56b0b8eea3ee1b6124b060c01e75c3866ca4"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review the skeletal transform port before building")
    header = source[:source.index("const BoneTransform& BoneTransform::operator=")]
    return header + Path(__file__).with_suffix(".inc").read_text()
