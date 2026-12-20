"""Retain the Model vector lifetime and GPU interface around Rust geometry."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Graphics/model.cpp"
_DIGEST = "dd3c583dcd81367f3d9e9006c351bd76c8c40b4481b050a45f2043621abb2107"
# Boundaries used for the independent original-source differential test too.
BLOCKS = [
    ("float StaticCalcTexelDensity(", "void Model::CalcTexelDensity()"),
    ("void Model::calcBoundingBox()", "void Model::ResizeVertices("),
    ("void Model::calcFaceNormals()", "void Model::createVBO()"),
    ("int Model::lineCheck(", "int Model::lineCheckNoBackface("),
    ("float StaticCalcAverageTriangleEdge(", "void Model::CalcAverageTriangleEdge()"),
    ("void Model::RemoveDegenerateTriangles()", "void Model::CopyVertCollapse("),
    ("void Model::SortTrianglesBackToFront(", None),
]


def patch(source):
    if sha256(source.encode()).hexdigest() != _DIGEST:
        raise ValueError("Review geometry operations against mesh.rs")
    for start, end in reversed(BLOCKS):
        i = source.index(start)
        source = source[:i] + (source[source.index(end, i):] if end else "")
    return source.replace("void Model::CalcTexelDensity()",
                          Path(__file__).with_suffix(".inc").read_text() + "\nvoid Model::CalcTexelDensity()")
