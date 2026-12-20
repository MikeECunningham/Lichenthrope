"""Bridge the physical skeleton's ownership to its Rust solver."""
from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Graphics/skeleton.cpp"
_UPSTREAM = "d4e6e37fbe2b40cabe5d0b17e09cb95df01904df691b2daf28dcb44721c95118"

def patch(source: str) -> str:
    if sha256(source.encode()).hexdigest() != _UPSTREAM:
        raise ValueError(f"{SOURCE} changed, review the physical skeleton port before building")
    lines = source.splitlines(keepends=True)
    def replace(first, last, code=""):
        lines[first - 1:last] = [code + "\n"] + [""] * (last - first)
    replace(152,672,Path(__file__).with_suffix(".inc").read_text())
    replace(902,941)
    replace(964,978)
    replace(1096,1121)
    replace(1131,1144)
    replace(1236,1296)
    replace(1341,1424)
    replace(725,787, "        loadRigLayout(this, data);")
    replace(827,889, "    pruneRig(this, bullet_world);")
    replace(89,89,'extern "C" int lich_rig_anchor(const int*,const int*,const int*,size_t);')
    for start,end in ((91,117),(980,1006),(1030,1056)):
        replace(start,end,"""    const int shared_point=lich_rig_anchor(bones.at(selected_joint.bones[0]).points,
        bones.at(selected_joint.bones[1]).points,parents.data(),parents.size());""")
    return "".join(lines)
