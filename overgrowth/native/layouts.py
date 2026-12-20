from pathlib import Path
import os
import spawn

SOURCE = "Source/XML/lobby_layouts.cpp"
ROOT = Path(os.environ.get("OVERDONE_SOURCE", Path(__file__).resolve().parents[3] / "overgrowth-online")).resolve()


def patch(source):
    return spawn.layout(source, ROOT)
