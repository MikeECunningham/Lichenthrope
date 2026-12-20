from hashlib import sha256
from pathlib import Path

SOURCE = "Source/Main/scenegraph.cpp"


def patch(source):
    if sha256(source.encode()).hexdigest() != "4ba7b4f059fdde55f0cac328e43f56abd31ceadbbad7b33289167d5a88ab8dff":
        raise ValueError("Audit scene.rs against the new SceneGraph implementation")
    before = source[:source.index("void SceneGraph::Update(float timestep,")]
    after = source[source.index("static bool RemoveObjFromList("):]
    return before + Path(__file__).with_suffix(".inc").read_text() + "\n" + after
