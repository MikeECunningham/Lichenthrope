"""Replace game joint setup bodies after contacts.py checks the source digest."""
from pathlib import Path


def patch_joints(source: str) -> str:
    adapter = Path(__file__).with_suffix(".inc").read_text()
    declarations, *methods = adapter.split("// METHOD ")
    if len(methods) != 14:
        raise RuntimeError("Incomplete BulletWorld joint adapter")
    for method in methods:
        name, body = method.split("\n", 1)
        signature = "BulletWorld::" + name + "("
        if source.count(signature) != 1:
            raise RuntimeError(f"Unexpected definition of {signature}")
        start = source.index("{", source.index(signature)) + 1
        end = source.index("\n}", start)
        source = source[:start] + "\n" + body.rstrip() + source[end:]
    insertion = source.index("btTypedConstraint *BulletWorld::AddBallJoint(")
    return source[:insertion] + declarations + source[insertion:]
