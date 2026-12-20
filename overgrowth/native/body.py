"""Bind Overgrowth's Bullet objects to the Rust rigid-body and display math."""
from hashlib import sha256
from pathlib import Path
import re

SOURCE = "Source/Physics/bulletobject.cpp"
_EXPECTED = "33f99fff24105da99902f7cdf5c10b6acdaa523e01258c5e7ad7ce6584782fd6"


def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _EXPECTED:
        raise RuntimeError(f"{SOURCE} has changed. Check the Rust body port before updating its digest.")
    adapter = Path(__file__).with_suffix(".inc").read_text()
    # Remove each ported overload by exact signature. Keep Bullet ownership,
    # shape lifetimes, solver calls and unported methods in their original TU.
    signature = re.compile(r"^\w+ BulletObject::\w+\([^)]*\)(?: const)?", re.M)
    signatures = {" ".join(m[0].split()) for m in signature.finditer(adapter)}
    for match in reversed(list(signature.finditer(source))):
        key = " ".join(match[0].split())
        if key in signatures:
            end = source.index("\n}\n", match.end()) + 3
            source = source[:match.start()] + source[end:]
            signatures.remove(key)
    if signatures:
        raise RuntimeError(f"Unmatched BulletObject methods: {sorted(signatures)}")
    start = source.index("mat4 SafeGetOpenGLMatrix(")
    end = source.index("void ValidateTransform", start)
    source = source[:start] + """
extern "C" void lich_game_to_gl(const btTransform*,float*);
mat4 SafeGetOpenGLMatrix(const btTransform &t) {
    mat4 out;
    lich_game_to_gl(&t,out.entries);
    return out;
}

""" + source[end:]
    return source + "\n" + adapter
